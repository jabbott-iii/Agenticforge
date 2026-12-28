// Copyright 2026 Joseph Anthony Abbott III
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Everything Agenticforge does to a user's project, and the only module that touches it.
//!
//! A project is hostile input: it may come from someone else, and a symbolic link in it could
//! send a write anywhere. So every path written is a [`RelPath`], checked when it is made; every
//! command's changes are listed in a [`Plan`] before any is made; and [`Project::apply`] checks
//! the whole plan against the project, then writes each file through a temporary file and a
//! rename. `docs/subsystems/install.md` is the design, and ADR-0010 the decision that writes stay
//! inside the project root.
//!
//! Most changes create, replace, or remove a whole file. A file that the user shares with
//! Agenticforge, such as `AGENTS.md`, gets a [`Change::UpdateBlock`] instead: Agenticforge owns
//! only the lines between its two marker lines, and every byte outside them stays as it was.
//!
//! # Example
//!
//! ```no_run
//! use agenticforge::install::{Change, Plan, Project, RelPath};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let path = RelPath::fixed(".claude/rules")?.join_name("rust", ".md")?;
//! let plan = Plan {
//!     changes: vec![Change::CreateFile {
//!         path,
//!         content: "# Rust standards\n".to_owned(),
//!     }],
//! };
//! Project::new(std::env::current_dir()?).apply(&plan)?;
//! # Ok(())
//! # }
//! ```
//!
//! # The remaining race
//!
//! The checks and the writes aren't one step. A process that swaps a folder for a symbolic link
//! between them can still redirect a write; such a process can already change any file in the
//! project. Closing the gap needs a safe way to open a file relative to a folder, which Rust's
//! standard library doesn't have ("The remaining race" in the design).

mod block;
mod check;
mod config;
mod hash;
mod merge;
mod path;
mod plan;
mod record;
mod tree;
mod write;

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) use check::MAX_SHARED_FILE;
pub use config::{
    Config, ConfigEdit, ConfigError, ConfigFormat, ConfigKey, EntryProblem, Field, Fields, Holds,
};
pub use hash::fnv1a;
pub use merge::{Dropped, MergeError, Merged, RuleText, general_hash, merge_rule};
pub use path::{PathError, PathProblem, RelPath};
pub use plan::{Change, Expected, Plan};
pub use record::{Installed, RECORD, Record, RecordError, RecordProblem, Written};
pub(crate) use tree::{Folder, Item, Listed, RegularFile};

/// The project in one folder, its root, which Agenticforge reads and writes only through this
/// type.
#[derive(Clone, Debug)]
pub struct Project {
    root: PathBuf,
}

impl Project {
    /// The project whose root is `root`, normally the current folder.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The project's root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Checks `plan` against the project, without writing anything.
    ///
    /// For each change, from the root down, every part of its path must have no other entry in
    /// its folder with the same name in another case, and must not be a symbolic link. Every part
    /// but the last must be a folder, or missing. The last part must be missing for
    /// [`Change::CreateFile`], and a regular file that holds what [`Expected`] says for
    /// [`Change::ReplaceFile`] and [`Change::RemoveFile`].
    ///
    /// # Errors
    ///
    /// Returns the first reason to refuse the plan: [`Error::Overlap`] for two changes to one
    /// path, then for each change in order [`Error::CaseClash`], [`Error::SymbolicLink`],
    /// [`Error::NotAFolder`], [`Error::NotAFile`], [`Error::Exists`], [`Error::Missing`], or
    /// [`Error::Changed`], and for a block edit [`Error::TooLarge`], [`Error::NotUtf8`], or
    /// [`Error::Markers`]. Returns [`Error::Io`] when a folder or a file can't be read.
    pub fn check(&self, plan: &Plan) -> Result<(), Error> {
        check::check(&self.root, plan)
    }

    /// Checks `plan` as [`Project::check`] does, then makes its changes in order.
    ///
    /// A refused plan writes nothing. Each file is written whole or not at all: to a new
    /// temporary file in its folder, then renamed over the target. A file is removed with the
    /// folders it was in left as they are. If a change fails, the changes before it stay, and the
    /// error names the file that failed.
    ///
    /// # Errors
    ///
    /// Returns what [`Project::check`] returns. While writing, returns [`Error::SymbolicLink`] or
    /// [`Error::NotAFolder`] for one that appeared after the checks, and, for a file to remove,
    /// [`Error::NotAFile`] or [`Error::Missing`] too; [`Error::TemporaryNamesTaken`] when every
    /// temporary name beside a file is taken; and [`Error::Io`] when a folder or file can't be
    /// created, written, renamed, or removed.
    pub fn apply(&self, plan: &Plan) -> Result<(), Error> {
        self.check(plan)?;
        plan.changes
            .iter()
            .try_for_each(|change| write::write(&self.root, change))
    }

    /// Whether the project has an entry at `path` under its exact name, in the same case: a
    /// file, a folder, or a symbolic link, which isn't followed. Each folder on the way must be a
    /// folder under its exact name too; when one is a symbolic link or a file, the entry doesn't
    /// count. Nothing is written.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Io`] when a folder on the way can't be listed, or an entry in it can't be
    /// looked at.
    pub fn contains(&self, path: &RelPath) -> Result<bool, Error> {
        check::contains(&self.root, path)
    }

    /// Reads the text file at `path`, such as the [record of installed entries](RECORD), or
    /// returns `None` when nothing is there. Each part of `path` is checked first, as
    /// [`Project::check`] checks a path it writes, and at most 1 MiB is read. Nothing is written.
    ///
    /// # Errors
    ///
    /// Returns [`Error::CaseClash`], [`Error::SymbolicLink`], [`Error::NotAFolder`], or
    /// [`Error::NotAFile`] for a part of `path`, [`Error::TooLarge`] for a file larger than 1
    /// MiB, [`Error::NotUtf8`] for one that isn't UTF-8 text, and [`Error::Io`] when a folder or
    /// the file can't be read.
    pub fn read(&self, path: &RelPath) -> Result<Option<String>, Error> {
        check::read(&self.root, path)
    }

    /// Reads the client's configuration file at `path`, as [`Project::read`] reads a file, in the
    /// format its extension gives ([`ConfigFormat::of`]). A missing file reads as an empty one.
    /// Nothing is written.
    ///
    /// # Errors
    ///
    /// Returns what [`Project::read`] returns, and [`Error::Config`] when the file's name ends
    /// with neither `.json` nor `.toml`, or the file isn't in that format.
    pub fn read_config(&self, path: &RelPath) -> Result<Config, Error> {
        check::read_config(&self.root, path)
    }

    /// The paths of the entries in the folder at `folder` whose names `keep` accepts, sorted, or
    /// `None` when nothing is there. Each part of `folder` is checked first, as
    /// [`Project::read`] checks the folders of a file, and the last part must be a folder too.
    /// An entry may be anything, a symbolic link included, which [`Project::read`] then refuses.
    /// A name that a [`RelPath`] can't hold, such as one with a space or one that isn't valid
    /// Unicode, is left out without being given to `keep`. Nothing is written.
    ///
    /// # Errors
    ///
    /// Returns [`Error::CaseClash`], [`Error::SymbolicLink`], or [`Error::NotAFolder`] for a part
    /// of `folder`, and [`Error::Io`] when a folder can't be listed or an entry looked at.
    pub fn list(
        &self,
        folder: &RelPath,
        keep: impl FnMut(&str) -> bool,
    ) -> Result<Option<Vec<RelPath>>, Error> {
        check::list(&self.root, folder, keep)
    }
}

/// Why a plan was refused, or why applying it failed.
///
/// [`Project::check`] returns every variant but [`Error::TemporaryNamesTaken`], and returns it
/// before anything is written. While [`Project::apply`] writes, it can also return
/// [`Error::SymbolicLink`] or [`Error::NotAFolder`], for one that appeared after the checks,
/// [`Error::NotAFile`] or [`Error::Missing`] for a file to remove,
/// [`Error::TemporaryNamesTaken`], or [`Error::Io`]; the changes before the one that failed are
/// made by then.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// A part of a planned path is a symbolic link.
    SymbolicLink(RelPath),
    /// Something other than a folder, such as a file, is where a planned path needs a folder.
    NotAFolder(RelPath),
    /// Something other than a regular file, such as a folder, is where a planned file goes.
    NotAFile(RelPath),
    /// A part of a planned path has the same name as an existing entry in another case.
    CaseClash {
        /// The planned path, up to the part that clashes.
        planned: RelPath,
        /// The name of the existing entry.
        existing: String,
    },
    /// A file exists where the plan creates one.
    Exists(RelPath),
    /// The file the plan replaces or removes doesn't exist anymore.
    Missing(RelPath),
    /// The file the plan replaces or removes doesn't hold what Agenticforge wrote anymore.
    Changed(RelPath),
    /// A file that Agenticforge reads whole is larger than 1 MiB, the most it reads: the shared
    /// file whose block the plan edits, or the record of installed entries.
    TooLarge(RelPath),
    /// A file that Agenticforge reads whole isn't UTF-8 text.
    NotUtf8(RelPath),
    /// The shared file whose block the plan edits has its marker lines out of order, only one of
    /// them, or either one more than once, so Agenticforge can't tell which lines are its own.
    Markers(RelPath),
    /// A client's configuration file that the plan reads or edits can't be read in its format.
    Config {
        /// The file.
        path: RelPath,
        /// Why it can't be read.
        source: ConfigError,
    },
    /// An entry in a client's configuration file isn't what the plan's edit expects.
    Entry {
        /// The file.
        path: RelPath,
        /// The entry's key.
        key: ConfigKey,
        /// What is wrong with it.
        problem: EntryProblem,
    },
    /// Two changes in the plan write the same path, or one writes a file where the other needs a
    /// folder, compared without regard to case.
    Overlap(RelPath, RelPath),
    /// Every temporary name beside the file is taken.
    TemporaryNamesTaken(RelPath),
    /// Reading or writing the project failed.
    Io {
        /// What was being done.
        action: Action,
        /// The path it was done to, relative to the root, with its parts separated by `/`, or
        /// `.` for the root.
        path: String,
        /// What went wrong.
        source: io::Error,
    },
}

impl Error {
    fn io(action: Action, path: &str, source: io::Error) -> Self {
        Self::Io {
            action,
            path: path.to_owned(),
            source,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SymbolicLink(path) => write!(
                f,
                "\"{path}\" is a symbolic link, and Agenticforge never writes through one"
            ),
            Self::NotAFolder(path) => write!(f, "\"{path}\" isn't a folder"),
            Self::NotAFile(path) => write!(f, "\"{path}\" isn't a regular file"),
            Self::CaseClash { planned, existing } => write!(
                f,
                "\"{planned}\" has the same name as {existing:?} in another case"
            ),
            Self::Exists(path) => write!(f, "\"{path}\" already exists"),
            Self::Missing(path) => write!(f, "\"{path}\" doesn't exist anymore"),
            Self::Changed(path) => write!(f, "\"{path}\" changed since Agenticforge wrote it"),
            Self::TooLarge(path) => write!(
                f,
                "\"{path}\" is larger than {MAX_SHARED_FILE} bytes, the most Agenticforge reads of a \
                 file it edits"
            ),
            Self::NotUtf8(path) => write!(
                f,
                "\"{path}\" isn't UTF-8 text, so Agenticforge can't edit it"
            ),
            Self::Markers(path) => write!(
                f,
                "\"{path}\" has the lines `{}` and `{}` out of order, or more than once; keep \
                 one of each, in that order, or neither",
                block::BEGIN,
                block::END
            ),
            Self::Config { path, .. } => write!(f, "couldn't read \"{path}\""),
            Self::Entry { path, key, problem } => {
                write!(f, "the entry {key} in \"{path}\" {problem}")
            }
            Self::Overlap(first, second) => write!(
                f,
                "the plan writes both \"{first}\" and \"{second}\", which can't both be written"
            ),
            Self::TemporaryNamesTaken(path) => write!(
                f,
                "every temporary name beside \"{path}\" is taken, from {:?} to {:?}",
                write::temporary_name(path.file_name(), 0),
                write::temporary_name(path.file_name(), write::TEMPORARY_NAMES.saturating_sub(1)),
            ),
            Self::Io { action, path, .. } => write!(f, "couldn't {action} \"{path}\""),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Config { source, .. } => Some(source),
            Self::Entry { problem, .. } => problem.source(),
            Self::SymbolicLink(_)
            | Self::NotAFolder(_)
            | Self::NotAFile(_)
            | Self::CaseClash { .. }
            | Self::Exists(_)
            | Self::Missing(_)
            | Self::Changed(_)
            | Self::TooLarge(_)
            | Self::NotUtf8(_)
            | Self::Markers(_)
            | Self::Overlap(..)
            | Self::TemporaryNamesTaken(_) => None,
        }
    }
}

/// What Agenticforge was doing to a path when reading or writing it failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Action {
    /// Listing the names in a folder.
    ReadFolder,
    /// Looking at what is at a path.
    Inspect,
    /// Reading a file, to hash it.
    ReadFile,
    /// Creating a folder.
    CreateFolder,
    /// Creating a temporary file.
    CreateTemporary,
    /// Writing a temporary file and syncing it to the disk.
    WriteTemporary,
    /// Renaming a temporary file over its target.
    Replace,
    /// Removing a file.
    Remove,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ReadFolder => "list the folder",
            Self::Inspect => "look at",
            Self::ReadFile => "read",
            Self::CreateFolder => "create the folder",
            Self::CreateTemporary => "create the temporary file",
            Self::WriteTemporary => "write the temporary file",
            Self::Replace => "replace",
            Self::Remove => "remove",
        })
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;
    use std::fs;

    use super::*;
    use crate::temp_project::TempProject;

    fn path(text: &'static str) -> RelPath {
        RelPath::fixed(text).unwrap()
    }

    fn create(text: &'static str, content: &str) -> Change {
        Change::CreateFile {
            path: path(text),
            content: content.to_owned(),
        }
    }

    fn replace(text: &'static str, content: &str, expected: Expected) -> Change {
        Change::ReplaceFile {
            path: path(text),
            content: content.to_owned(),
            expected,
        }
    }

    fn update_block(text: &'static str, block: &str) -> Change {
        Change::UpdateBlock {
            path: path(text),
            block: block.to_owned(),
        }
    }

    /// The block `rules` between its markers, as an [`Change::UpdateBlock`] writes it.
    const BLOCK: &str = "<!-- agenticforge:begin -->\nrules\n<!-- agenticforge:end -->\n";

    /// A plan whose first change is fine, so a refusal shows that nothing at all was written.
    fn plan_after_a_good_change(change: Change) -> Plan {
        Plan {
            changes: vec![create("AGENTS.md", "first\n"), change],
        }
    }

    /// Checks and applies `plan`, expecting both to refuse it, and checks that neither the
    /// project nor `outside` changed. Returns the error from applying it.
    fn refuse(project: &TempProject, outside: &TempProject, plan: &Plan) -> Error {
        let before = (project.tree(), outside.tree());
        let checked = Project::new(project.root()).check(plan).unwrap_err();
        let applied = Project::new(project.root()).apply(plan).unwrap_err();
        assert_eq!(checked.to_string(), applied.to_string());
        assert_eq!((project.tree(), outside.tree()), before);
        applied
    }

    #[test]
    fn install_applies_a_plan_to_an_empty_project() {
        let project = TempProject::new();
        let plan = Plan {
            changes: vec![
                create(".claude/rules/rust.md", "rule\n"),
                create(".agents/skills/next-task/SKILL.md", "skill\n"),
                create("AGENTS.md", "block\n"),
            ],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            project.tree(),
            [
                ".agents/",
                ".agents/skills/",
                ".agents/skills/next-task/",
                ".agents/skills/next-task/SKILL.md: skill\n",
                ".claude/",
                ".claude/rules/",
                ".claude/rules/rust.md: rule\n",
                "AGENTS.md: block\n",
            ]
        );
    }

    #[test]
    fn install_applies_an_empty_plan() {
        let project = TempProject::new();
        Project::new(project.root())
            .apply(&Plan::default())
            .unwrap();
        assert_eq!(project.tree(), Vec::<String>::new());
    }

    #[test]
    fn install_replaces_a_file_that_still_holds_what_it_wrote() {
        let project = TempProject::new();
        project.write(".claude/rules/rust.md", "old\n");
        let expected = Expected::Hash(fnv1a(b"old\n"));
        let plan = Plan {
            changes: vec![replace(".claude/rules/rust.md", "new\n", expected)],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            project.tree(),
            [".claude/", ".claude/rules/", ".claude/rules/rust.md: new\n"]
        );
    }

    #[test]
    fn install_replaces_any_content_when_the_user_agreed() {
        let project = TempProject::new();
        project.write("AGENTS.md", "the user's own\n");
        let plan = Plan {
            changes: vec![replace("AGENTS.md", "new\n", Expected::Anything)],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(project.tree(), ["AGENTS.md: new\n"]);
    }

    #[test]
    fn install_refuses_a_symbolic_link_to_a_folder_at_each_folder_of_the_path() {
        for link in [".claude", ".claude/rules"] {
            let project = TempProject::new();
            let outside = TempProject::new();
            if let Some((parent, _)) = link.rsplit_once('/') {
                project.folder(parent);
            }
            project.link_folder(link, outside.root());
            let plan = plan_after_a_good_change(create(".claude/rules/rust.md", "rule\n"));
            let error = refuse(&project, &outside, &plan);
            assert!(
                matches!(&error, Error::SymbolicLink(path) if path.as_str() == link),
                "{link}: {error:?}"
            );
        }
    }

    #[test]
    fn install_refuses_a_symbolic_link_to_a_file_at_the_file() {
        for change in [
            create(".claude/rules/rust.md", "rule\n"),
            replace(".claude/rules/rust.md", "rule\n", Expected::Anything),
        ] {
            let project = TempProject::new();
            let outside = TempProject::new();
            outside.write("secret.md", "secret\n");
            project.folder(".claude/rules");
            project.link_file(".claude/rules/rust.md", &outside.path("secret.md"));
            let error = refuse(&project, &outside, &plan_after_a_good_change(change));
            assert!(
                matches!(&error, Error::SymbolicLink(path) if path.as_str() == ".claude/rules/rust.md"),
                "{error:?}"
            );
        }
    }

    #[test]
    fn install_refuses_a_symbolic_link_that_leads_nowhere() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.folder(".claude/rules");
        project.link_file(".claude/rules/rust.md", &outside.path("missing.md"));
        let plan = plan_after_a_good_change(create(".claude/rules/rust.md", "rule\n"));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == ".claude/rules/rust.md"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_a_file_where_a_folder_should_be() {
        for file in [".claude", ".claude/rules"] {
            let project = TempProject::new();
            let outside = TempProject::new();
            project.write(file, "");
            let plan = plan_after_a_good_change(create(".claude/rules/rust.md", "rule\n"));
            let error = refuse(&project, &outside, &plan);
            assert!(
                matches!(&error, Error::NotAFolder(path) if path.as_str() == file),
                "{file}: {error:?}"
            );
        }
    }

    #[test]
    fn install_refuses_a_folder_where_the_file_should_be() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.folder(".claude/rules/rust.md");
        let plan = plan_after_a_good_change(replace(
            ".claude/rules/rust.md",
            "rule\n",
            Expected::Anything,
        ));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::NotAFile(path) if path.as_str() == ".claude/rules/rust.md"),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn install_refuses_a_socket_where_a_folder_or_the_file_should_be() {
        let project = TempProject::new();
        let _socket = std::os::unix::net::UnixListener::bind(project.path("a")).unwrap();
        assert_eq!(project.tree(), ["a (neither a file nor a folder)"]);
        let outside = TempProject::new();
        let into = refuse(
            &project,
            &outside,
            &plan_after_a_good_change(create("a/b.md", "")),
        );
        assert!(
            matches!(&into, Error::NotAFolder(path) if path.as_str() == "a"),
            "{into:?}"
        );
        let over = refuse(
            &project,
            &outside,
            &plan_after_a_good_change(create("a", "")),
        );
        assert!(
            matches!(&over, Error::NotAFile(path) if path.as_str() == "a"),
            "{over:?}"
        );
    }

    #[test]
    fn install_refuses_a_name_that_differs_only_in_case() {
        for (existing, planned, clash) in [
            (".Claude/", ".claude", ".Claude"),
            (".claude/Rules/", ".claude/rules", "Rules"),
            (".claude/rules/Rust.md", ".claude/rules/rust.md", "Rust.md"),
        ] {
            let project = TempProject::new();
            let outside = TempProject::new();
            match existing.strip_suffix('/') {
                Some(folder) => project.folder(folder),
                None => project.write(existing, ""),
            }
            let plan = plan_after_a_good_change(create(".claude/rules/rust.md", "rule\n"));
            let error = refuse(&project, &outside, &plan);
            assert!(
                matches!(
                    &error,
                    Error::CaseClash { planned: path, existing: name }
                        if path.as_str() == planned && name == clash
                ),
                "{existing}: {error:?}"
            );
        }
    }

    #[test]
    fn install_refuses_a_name_whose_unicode_case_matches() {
        for (existing, planned) in [
            ("\u{212a}otlin.md", "kotlin.md"),
            ("\u{17f}KILL.md", "SKILL.md"),
        ] {
            let project = TempProject::new();
            let outside = TempProject::new();
            project.write(existing, "");
            let plan = plan_after_a_good_change(create(planned, ""));
            let error = refuse(&project, &outside, &plan);
            assert!(
                matches!(
                    &error,
                    Error::CaseClash { planned: path, existing: name }
                        if path.as_str() == planned && name == existing
                ),
                "{existing}: {error:?}"
            );
        }
    }

    #[test]
    fn install_refuses_to_create_a_file_that_exists() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.write(".claude/rules/rust.md", "the user's own\n");
        let plan = plan_after_a_good_change(create(".claude/rules/rust.md", "rule\n"));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::Exists(path) if path.as_str() == ".claude/rules/rust.md"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_to_replace_a_file_someone_edited() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.write(".claude/rules/rust.md", "edited\n");
        let expected = Expected::Hash(fnv1a(b"as written\n"));
        let plan = plan_after_a_good_change(replace(".claude/rules/rust.md", "new\n", expected));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::Changed(path) if path.as_str() == ".claude/rules/rust.md"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_to_replace_a_file_that_is_gone() {
        for missing in [".claude", ".claude/rules/rust.md"] {
            let project = TempProject::new();
            let outside = TempProject::new();
            if missing != ".claude" {
                project.folder(".claude/rules");
            }
            let plan = plan_after_a_good_change(replace(
                ".claude/rules/rust.md",
                "new\n",
                Expected::Anything,
            ));
            let error = refuse(&project, &outside, &plan);
            assert!(
                matches!(&error, Error::Missing(path) if path.as_str() == ".claude/rules/rust.md"),
                "{missing}: {error:?}"
            );
        }
    }

    fn remove(text: &'static str, expected: Expected) -> Change {
        Change::RemoveFile {
            path: path(text),
            expected,
        }
    }

    #[test]
    fn install_removes_a_file_that_still_holds_what_it_wrote_and_leaves_its_folders() {
        let project = TempProject::new();
        project.write(".agents/skills/next-task/SKILL.md", "skill\n");
        let expected = Expected::Hash(fnv1a(b"skill\n"));
        let plan = Plan {
            changes: vec![remove(".agents/skills/next-task/SKILL.md", expected)],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            project.tree(),
            [".agents/", ".agents/skills/", ".agents/skills/next-task/"]
        );
    }

    #[test]
    fn install_removes_any_content_when_the_user_agreed() {
        let project = TempProject::new();
        project.write(".claude/rules/rust.md", "the user's own\n");
        let plan = Plan {
            changes: vec![remove(".claude/rules/rust.md", Expected::Anything)],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(project.tree(), [".claude/", ".claude/rules/"]);
    }

    #[test]
    fn install_refuses_to_remove_a_file_someone_edited() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.write(".claude/rules/rust.md", "edited\n");
        let expected = Expected::Hash(fnv1a(b"as written\n"));
        let plan = plan_after_a_good_change(remove(".claude/rules/rust.md", expected));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::Changed(path) if path.as_str() == ".claude/rules/rust.md"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_to_remove_a_file_that_is_gone() {
        for missing in [".claude", ".claude/rules/rust.md"] {
            let project = TempProject::new();
            let outside = TempProject::new();
            if missing != ".claude" {
                project.folder(".claude/rules");
            }
            let plan =
                plan_after_a_good_change(remove(".claude/rules/rust.md", Expected::Anything));
            let error = refuse(&project, &outside, &plan);
            assert!(
                matches!(&error, Error::Missing(path) if path.as_str() == ".claude/rules/rust.md"),
                "{missing}: {error:?}"
            );
        }
    }

    #[test]
    fn install_refuses_to_remove_through_a_symbolic_link_or_a_folder() {
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("rules/rust.md", "theirs\n");
        project.folder(".claude");
        project.link_folder(".claude/rules", &outside.path("rules"));
        let plan = plan_after_a_good_change(remove(".claude/rules/rust.md", Expected::Anything));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == ".claude/rules"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.folder(".claude/rules");
        project.link_file(".claude/rules/rust.md", &outside.path("rules/rust.md"));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == ".claude/rules/rust.md"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.folder(".claude/rules/rust.md");
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::NotAFile(path) if path.as_str() == ".claude/rules/rust.md"),
            "{error:?}"
        );
        assert_eq!(outside.tree(), ["rules/", "rules/rust.md: theirs\n"]);
    }

    #[test]
    fn install_refuses_two_changes_to_one_path() {
        let project = TempProject::new();
        let outside = TempProject::new();
        let plan = plan_after_a_good_change(create("agents.md", "second\n"));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(
                &error,
                Error::Overlap(first, second)
                    if first.as_str() == "AGENTS.md" && second.as_str() == "agents.md"
            ),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn install_keeps_the_old_file_when_its_folder_is_read_only() {
        let project = TempProject::new();
        project.write(".claude/rules/rust.md", "old\n");
        let expected = Expected::Hash(fnv1a(b"old\n"));
        let plan = Plan {
            changes: vec![replace(".claude/rules/rust.md", "new\n", expected)],
        };
        // The checks only read, so they pass; the write is what fails.
        project.set_mode(".claude/rules", 0o555);
        Project::new(project.root()).check(&plan).unwrap();
        let error = Project::new(project.root()).apply(&plan).unwrap_err();
        project.set_mode(".claude/rules", 0o755);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::CreateTemporary, path, source }
                    if path == ".claude/rules/.rust.md.agenticforge-0.tmp"
                        && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
        assert_eq!(
            project.tree(),
            [".claude/", ".claude/rules/", ".claude/rules/rust.md: old\n"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn install_reports_a_folder_it_can_not_list() {
        let project = TempProject::new();
        project.folder(".claude/rules");
        project.set_mode(".claude", 0o311);
        let plan = Plan {
            changes: vec![create(".claude/rules/rust.md", "rule\n")],
        };
        let error = Project::new(project.root()).check(&plan).unwrap_err();
        project.set_mode(".claude", 0o755);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::ReadFolder, path, source }
                    if path == ".claude" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn install_reports_a_file_it_can_not_read() {
        let project = TempProject::new();
        project.write("AGENTS.md", "old\n");
        project.set_mode("AGENTS.md", 0o200);
        let plan = Plan {
            changes: vec![replace(
                "AGENTS.md",
                "new\n",
                Expected::Hash(fnv1a(b"old\n")),
            )],
        };
        let error = Project::new(project.root()).check(&plan).unwrap_err();
        project.set_mode("AGENTS.md", 0o644);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::ReadFile, path, source }
                    if path == "AGENTS.md" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn install_reports_a_root_it_can_not_list() {
        let project = TempProject::new();
        project.set_mode(".", 0o311);
        let plan = Plan {
            changes: vec![create("AGENTS.md", "")],
        };
        let error = Project::new(project.root()).check(&plan).unwrap_err();
        project.set_mode(".", 0o755);
        assert!(
            matches!(&error, Error::Io { action: Action::ReadFolder, path, .. } if path == "."),
            "{error:?}"
        );
    }

    #[test]
    fn install_creates_a_shared_file_with_the_block_alone() {
        let project = TempProject::new();
        let plan = Plan {
            changes: vec![
                create(".claude/rules/rust.md", "rule\n"),
                update_block("AGENTS.md", "rules\n"),
            ],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            project.tree(),
            [
                ".claude/".to_owned(),
                ".claude/rules/".to_owned(),
                ".claude/rules/rust.md: rule\n".to_owned(),
                format!("AGENTS.md: {BLOCK}"),
            ]
        );
    }

    #[test]
    fn install_adds_the_block_after_the_user_s_text() {
        let project = TempProject::new();
        project.write("docs/AGENTS.md", "# Docs\n\nThe user's own.");
        let plan = Plan {
            changes: vec![update_block("docs/AGENTS.md", "rules\n")],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            fs::read_to_string(project.path("docs/AGENTS.md")).unwrap(),
            format!("# Docs\n\nThe user's own.\n\n{BLOCK}")
        );
    }

    #[test]
    fn install_replaces_the_block_and_keeps_every_byte_outside_it() {
        let project = TempProject::new();
        let before = "# Project\r\n\r\nCaf\u{e9}.\r\n";
        let after = "\r\n## Notes\r\n\r\nKeep this.";
        let old = "<!-- agenticforge:begin -->\r\nold\r\n<!-- agenticforge:end -->\r\n";
        project.write("AGENTS.md", &format!("{before}{old}{after}"));
        let plan = Plan {
            changes: vec![update_block("AGENTS.md", "rules\n")],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            fs::read(project.path("AGENTS.md")).unwrap(),
            format!("{before}{BLOCK}{after}").into_bytes()
        );
    }

    #[test]
    fn install_refuses_a_shared_file_with_misplaced_markers() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.write(
            "AGENTS.md",
            "<!-- agenticforge:end -->\n<!-- agenticforge:begin -->\n",
        );
        let plan = Plan {
            changes: vec![
                create(".claude/rules/rust.md", "rule\n"),
                update_block("AGENTS.md", "rules\n"),
            ],
        };
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::Markers(path) if path.as_str() == "AGENTS.md"),
            "{error:?}"
        );
    }

    #[test]
    fn install_edits_a_shared_file_at_the_size_limit_and_refuses_one_byte_more() {
        let limit = usize::try_from(MAX_SHARED_FILE).unwrap();
        let plan = Plan {
            changes: vec![update_block("AGENTS.md", "rules\n")],
        };
        let project = TempProject::new();
        let text = format!("{}\n", "a".repeat(limit - 1));
        project.write("AGENTS.md", &text);
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            fs::read_to_string(project.path("AGENTS.md")).unwrap(),
            format!("{text}\n{BLOCK}")
        );

        let project = TempProject::new();
        let outside = TempProject::new();
        project.write("AGENTS.md", &"a".repeat(limit + 1));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::TooLarge(path) if path.as_str() == "AGENTS.md"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_a_shared_file_that_is_not_utf8() {
        let project = TempProject::new();
        let outside = TempProject::new();
        fs::write(project.path("AGENTS.md"), b"caf\xe9\n").unwrap();
        let plan = Plan {
            changes: vec![update_block("AGENTS.md", "rules\n")],
        };
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::NotUtf8(path) if path.as_str() == "AGENTS.md"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_a_symbolic_link_or_a_folder_at_a_shared_file() {
        let plan = Plan {
            changes: vec![
                create(".claude/rules/rust.md", "rule\n"),
                update_block("AGENTS.md", "rules\n"),
            ],
        };
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("AGENTS.md", "theirs\n");
        project.link_file("AGENTS.md", &outside.path("AGENTS.md"));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == "AGENTS.md"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.folder("AGENTS.md");
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::NotAFile(path) if path.as_str() == "AGENTS.md"),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn install_reports_a_shared_file_it_can_not_read() {
        let project = TempProject::new();
        project.write("AGENTS.md", "text\n");
        project.set_mode("AGENTS.md", 0o200);
        let plan = Plan {
            changes: vec![update_block("AGENTS.md", "rules\n")],
        };
        let error = Project::new(project.root()).check(&plan).unwrap_err();
        project.set_mode("AGENTS.md", 0o644);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::ReadFile, path, source }
                    if path == "AGENTS.md" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
    }

    /// The edit that adds the server `name`, which runs `agenticforge mcp <name>`, under
    /// `mcpServers`, if the entry there holds what `holds` says.
    /// The fields of the entry that starts the MCP server `name`.
    fn server_fields(name: &str) -> Fields {
        Fields::new(vec![
            ("command", Field::Text("agenticforge".to_owned())),
            ("args", Field::List(vec!["mcp".to_owned(), name.to_owned()])),
        ])
    }

    fn set_server(name: &str, holds: Holds) -> ConfigEdit {
        ConfigEdit::Set {
            key: ConfigKey::new(&["mcpServers", name]).unwrap(),
            fields: server_fields(name),
            holds,
        }
    }

    fn edit_config(text: &'static str, edits: Vec<ConfigEdit>) -> Change {
        Change::EditConfig {
            path: path(text),
            edits,
        }
    }

    /// `.cursor/mcp.json` with the server `docs` alone, as [`set_server`] writes it.
    const DOCS_JSON: &str = "{\n  \"mcpServers\": {\n    \"docs\": {\n      \
                             \"command\": \"agenticforge\",\n      \"args\": [\n        \
                             \"mcp\",\n        \"docs\"\n      ]\n    }\n  }\n}\n";

    #[test]
    fn install_creates_a_configuration_file_and_its_folders_for_an_edit() {
        let project = TempProject::new();
        let plan = Plan {
            changes: vec![edit_config(
                ".cursor/mcp.json",
                vec![set_server("docs", Holds::Nothing)],
            )],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            project.tree(),
            [
                ".cursor/".to_owned(),
                format!(".cursor/mcp.json: {DOCS_JSON}")
            ]
        );
    }

    #[test]
    fn install_makes_each_edit_in_order_and_keeps_the_rest_of_a_toml_file() {
        let project = TempProject::new();
        let before = "# Settings\nmodel = \"x\" # kept\n";
        project.write(".codex/config.toml", before);
        let key = |name| ConfigKey::new(&["mcp_servers", name]).unwrap();
        let fields =
            |command: &str| Fields::new(vec![("command", Field::Text(command.to_owned()))]);
        let first = fields("one").hash();
        let plan = Plan {
            changes: vec![edit_config(
                ".codex/config.toml",
                vec![
                    ConfigEdit::Set {
                        key: key("a"),
                        fields: fields("one"),
                        holds: Holds::Nothing,
                    },
                    ConfigEdit::Set {
                        key: key("a"),
                        fields: fields("two"),
                        holds: Holds::Hash(first),
                    },
                ],
            )],
        };
        Project::new(project.root()).apply(&plan).unwrap();
        assert_eq!(
            fs::read_to_string(project.path(".codex/config.toml")).unwrap(),
            format!("{before}\n[mcp_servers.a]\ncommand = \"two\"\n")
        );
    }

    #[test]
    fn install_refuses_an_edit_to_an_entry_that_is_not_what_it_expects() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.write(".cursor/mcp.json", DOCS_JSON);
        for (holds, expected) in [
            (Holds::Nothing, EntryProblem::Exists),
            (Holds::Hash(1), EntryProblem::Changed),
        ] {
            let plan = plan_after_a_good_change(edit_config(
                ".cursor/mcp.json",
                vec![set_server("docs", holds)],
            ));
            let error = refuse(&project, &outside, &plan);
            assert!(
                matches!(
                    &error,
                    Error::Entry { path, key, problem }
                        if path.as_str() == ".cursor/mcp.json"
                            && key.to_string() == "mcpServers.docs"
                            && *problem == expected
                ),
                "{error:?}"
            );
        }
        let plan = plan_after_a_good_change(edit_config(
            ".cursor/mcp.json",
            vec![set_server("docs", Holds::Nothing)],
        ));
        let error = refuse(&project, &outside, &plan);
        assert_eq!(
            error.to_string(),
            "the entry mcpServers.docs in \".cursor/mcp.json\" is there already, and Agenticforge \
             didn't write it"
        );
        assert!(error.source().is_none());
    }

    #[test]
    fn install_refuses_a_configuration_file_it_can_not_read_as_its_format() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.write(".mcp.json", "{ // a comment\n}\n");
        project.write("settings.yaml", "a: 1\n");
        let plan = plan_after_a_good_change(edit_config(
            ".mcp.json",
            vec![set_server("docs", Holds::Nothing)],
        ));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(
                &error,
                Error::Config { path, source: ConfigError::Json(_) } if path.as_str() == ".mcp.json"
            ),
            "{error:?}"
        );
        assert_eq!(error.to_string(), "couldn't read \".mcp.json\"");
        assert_eq!(
            error.source().unwrap().to_string(),
            "it isn't JSON that Agenticforge can edit"
        );
        let plan = plan_after_a_good_change(edit_config(
            "settings.yaml",
            vec![set_server("docs", Holds::Nothing)],
        ));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(
                &error,
                Error::Config { path, source: ConfigError::UnknownFormat }
                    if path.as_str() == "settings.yaml"
            ),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_an_edit_through_a_symbolic_link_or_at_a_folder() {
        let plan = plan_after_a_good_change(edit_config(
            ".cursor/mcp.json",
            vec![set_server("docs", Holds::Nothing)],
        ));
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("mcp.json", "{}");
        project.folder(".cursor");
        project.link_file(".cursor/mcp.json", &outside.path("mcp.json"));
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == ".cursor/mcp.json"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.link_folder(".cursor", outside.root());
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == ".cursor"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.folder(".cursor/mcp.json");
        let error = refuse(&project, &outside, &plan);
        assert!(
            matches!(&error, Error::NotAFile(path) if path.as_str() == ".cursor/mcp.json"),
            "{error:?}"
        );
    }

    #[test]
    fn install_reads_a_configuration_file_and_a_missing_one_as_empty() {
        let project = TempProject::new();
        project.write(".cursor/mcp.json", DOCS_JSON);
        let key = ConfigKey::new(&["mcpServers", "docs"]).unwrap();
        let read = |text| Project::new(project.root()).read_config(&path(text));
        assert_eq!(
            read(".cursor/mcp.json").unwrap().hash_at(&key),
            Some(server_fields("docs").hash())
        );
        assert_eq!(read(".agents/mcp_config.json").unwrap().into_text(), "{}\n");
        let outside = TempProject::new();
        outside.write("mcp_config.json", "{}");
        project.folder(".agents");
        project.link_file(".agents/mcp_config.json", &outside.path("mcp_config.json"));
        assert!(matches!(
            read(".agents/mcp_config.json"),
            Err(Error::SymbolicLink(path)) if path.as_str() == ".agents/mcp_config.json"
        ));
    }

    #[test]
    fn install_finds_an_entry_under_its_exact_name() {
        let project = TempProject::new();
        project.write("CLAUDE.md", "");
        project.write(".claude/settings.json", "{}");
        project.folder(".codex");
        project.write("gemini.md", "");
        project.write(".Github/copilot-instructions.md", "");
        let contains = |text| Project::new(project.root()).contains(&path(text)).unwrap();
        assert!(contains("CLAUDE.md"));
        assert!(contains(".claude/settings.json"));
        assert!(contains(".codex"), "a folder counts");
        assert!(!contains("AGENTS.md"));
        assert!(!contains(".claude/settings.local.json"));
        assert!(!contains(".cursor/mcp.json"), "a missing folder");
        assert!(
            !contains("GEMINI.md"),
            "another case, even where case is ignored"
        );
        assert!(!contains(".github/copilot-instructions.md"));
    }

    #[test]
    fn install_counts_a_symbolic_link_but_never_looks_through_one() {
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("settings.json", "{}");
        project.write("AGENTS.md", "");
        project.link_file("CLAUDE.md", &project.path("AGENTS.md"));
        project.link_file("GEMINI.md", &outside.path("missing.md"));
        project.link_folder(".claude", outside.root());
        project.write(".agents", "");
        let contains = |text| Project::new(project.root()).contains(&path(text)).unwrap();
        assert!(contains("CLAUDE.md"));
        assert!(
            contains("GEMINI.md"),
            "a link that leads nowhere counts too"
        );
        assert!(contains(".claude"));
        assert!(!contains(".claude/settings.json"), "inside a linked folder");
        assert!(!contains(".agents/mcp_config.json"), "inside a file");
    }

    #[cfg(unix)]
    #[test]
    fn install_reports_a_folder_it_can_not_list_or_look_into_when_it_looks_for_an_entry() {
        // The project is a folder in the temporary one, so its mode can be restored without
        // searching it.
        let temporary = TempProject::new();
        temporary.write("p/.claude/settings.json", "{}");
        let project = Project::new(temporary.path("p"));
        temporary.set_mode("p", 0o311);
        let unlisted = project.contains(&path("CLAUDE.md"));
        let unlisted_on_the_way = project.contains(&path(".claude/settings.json"));
        temporary.set_mode("p", 0o644);
        let unsearched = project.contains(&path(".claude/settings.json"));
        temporary.set_mode("p", 0o755);
        for result in [unlisted, unlisted_on_the_way] {
            let error = result.unwrap_err();
            assert!(
                matches!(&error, Error::Io { action: Action::ReadFolder, path, .. } if path == "."),
                "{error:?}"
            );
        }
        let error = unsearched.unwrap_err();
        assert!(
            matches!(&error, Error::Io { action: Action::Inspect, path, .. } if path == ".claude"),
            "{error:?}"
        );
    }

    #[test]
    fn install_errors_name_the_path_and_the_problem() {
        let rule = || path(".claude/rules/rust.md");
        let cases = [
            (
                Error::SymbolicLink(path(".claude")),
                "\".claude\" is a symbolic link, and Agenticforge never writes through one",
            ),
            (
                Error::NotAFolder(path(".claude")),
                "\".claude\" isn't a folder",
            ),
            (
                Error::NotAFile(rule()),
                "\".claude/rules/rust.md\" isn't a regular file",
            ),
            (
                Error::CaseClash {
                    planned: path(".claude"),
                    existing: ".Claude\n".to_owned(),
                },
                "\".claude\" has the same name as \".Claude\\n\" in another case",
            ),
            (
                Error::Exists(rule()),
                "\".claude/rules/rust.md\" already exists",
            ),
            (
                Error::Missing(rule()),
                "\".claude/rules/rust.md\" doesn't exist anymore",
            ),
            (
                Error::Changed(rule()),
                "\".claude/rules/rust.md\" changed since Agenticforge wrote it",
            ),
            (
                Error::TooLarge(path("AGENTS.md")),
                "\"AGENTS.md\" is larger than 1048576 bytes, the most Agenticforge reads of a file \
                 it edits",
            ),
            (
                Error::NotUtf8(path("AGENTS.md")),
                "\"AGENTS.md\" isn't UTF-8 text, so Agenticforge can't edit it",
            ),
            (
                Error::Markers(path("AGENTS.md")),
                "\"AGENTS.md\" has the lines `<!-- agenticforge:begin -->` and \
                 `<!-- agenticforge:end -->` out of order, or more than once; keep one of each, \
                 in that order, or neither",
            ),
            (
                Error::Overlap(path("a"), path("A/b")),
                "the plan writes both \"a\" and \"A/b\", which can't both be written",
            ),
            (
                Error::TemporaryNamesTaken(rule()),
                "every temporary name beside \".claude/rules/rust.md\" is taken, from \
                 \".rust.md.agenticforge-0.tmp\" to \".rust.md.agenticforge-15.tmp\"",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
            assert!(error.source().is_none(), "{error:?}");
        }
    }

    #[test]
    fn install_io_errors_name_the_action_and_keep_the_source() {
        let actions = [
            (Action::ReadFolder, "couldn't list the folder \".\""),
            (Action::Inspect, "couldn't look at \".\""),
            (Action::ReadFile, "couldn't read \".\""),
            (Action::CreateFolder, "couldn't create the folder \".\""),
            (
                Action::CreateTemporary,
                "couldn't create the temporary file \".\"",
            ),
            (
                Action::WriteTemporary,
                "couldn't write the temporary file \".\"",
            ),
            (Action::Replace, "couldn't replace \".\""),
            (Action::Remove, "couldn't remove \".\""),
        ];
        for (action, message) in actions {
            let error = Error::io(action, ".", io::Error::other("disk full"));
            assert_eq!(error.to_string(), message);
            assert_eq!(error.source().unwrap().to_string(), "disk full");
        }
    }

    #[test]
    fn install_reads_a_text_file_and_nothing_where_none_is() {
        let project = TempProject::new();
        project.write(".agenticforge/installed", "clients\n");
        let read = |text| Project::new(project.root()).read(&path(text)).unwrap();
        assert_eq!(
            read(".agenticforge/installed").as_deref(),
            Some("clients\n")
        );
        assert_eq!(read(".agenticforge/missing"), None);
        assert_eq!(read(".missing/installed"), None, "a missing folder");
    }

    #[test]
    fn install_reads_a_file_at_the_size_limit_and_refuses_one_byte_more() {
        let limit = usize::try_from(MAX_SHARED_FILE).unwrap();
        let project = TempProject::new();
        project.write("at-limit", &"a".repeat(limit));
        project.write("over-limit", &"a".repeat(limit + 1));
        let read = |text| Project::new(project.root()).read(&path(text));
        assert_eq!(
            read("at-limit").unwrap().map(|text| text.len()),
            Some(limit)
        );
        let error = read("over-limit").unwrap_err();
        assert!(
            matches!(&error, Error::TooLarge(path) if path.as_str() == "over-limit"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_to_read_a_file_that_is_not_utf8() {
        let project = TempProject::new();
        fs::write(project.path("installed"), b"caf\xe9\n").unwrap();
        let error = Project::new(project.root())
            .read(&path("installed"))
            .unwrap_err();
        assert!(
            matches!(&error, Error::NotUtf8(path) if path.as_str() == "installed"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_to_read_through_a_symbolic_link_or_a_case_clash() {
        let outside = TempProject::new();
        outside.write("installed", "clients\n");
        let record = path(".agenticforge/installed");

        let project = TempProject::new();
        project.link_folder(".agenticforge", outside.root());
        let error = Project::new(project.root()).read(&record).unwrap_err();
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == ".agenticforge"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.folder(".agenticforge");
        project.link_file(".agenticforge/installed", &outside.path("installed"));
        let error = Project::new(project.root()).read(&record).unwrap_err();
        assert!(
            matches!(&error, Error::SymbolicLink(path) if *path == record),
            "{error:?}"
        );

        let project = TempProject::new();
        project.write(".Agenticforge/installed", "clients\n");
        let error = Project::new(project.root()).read(&record).unwrap_err();
        assert!(
            matches!(&error, Error::CaseClash { existing, .. } if existing == ".Agenticforge"),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_to_read_a_folder_or_through_a_file() {
        let project = TempProject::new();
        project.folder(".agenticforge/installed");
        project.write("file", "");
        let read = |text| Project::new(project.root()).read(&path(text)).unwrap_err();
        let error = read(".agenticforge/installed");
        assert!(
            matches!(&error, Error::NotAFile(path) if path.as_str() == ".agenticforge/installed"),
            "{error:?}"
        );
        let error = read("file/installed");
        assert!(
            matches!(&error, Error::NotAFolder(path) if path.as_str() == "file"),
            "{error:?}"
        );
    }

    #[test]
    fn install_lists_the_entries_a_folder_holds_that_keep_accepts_sorted() {
        let project = TempProject::new();
        project.write("docs/adr/0002-b.md", "");
        project.write("docs/adr/0001-a.md", "");
        project.write("docs/adr/README.md", "");
        project.folder("docs/adr/0003-folder.md");
        project.write("docs/adr/with space.md", "");
        let mut offered = Vec::new();
        let listed = Project::new(project.root())
            .list(&path("docs/adr"), |name| {
                offered.push(name.to_owned());
                name.starts_with('0')
            })
            .unwrap();
        assert_eq!(
            listed,
            Some(vec![
                path("docs/adr/0001-a.md"),
                path("docs/adr/0002-b.md"),
                path("docs/adr/0003-folder.md"),
            ])
        );
        offered.sort();
        assert_eq!(
            offered,
            ["0001-a.md", "0002-b.md", "0003-folder.md", "README.md"],
            "a name a path can't hold isn't offered"
        );
    }

    #[test]
    fn install_lists_nothing_where_no_folder_is_and_an_empty_folder_as_empty() {
        let project = TempProject::new();
        project.folder("docs/adr");
        let list = |text| {
            Project::new(project.root())
                .list(&path(text), |_| true)
                .unwrap()
        };
        assert_eq!(list("docs/adr"), Some(Vec::new()));
        assert_eq!(list("docs/decisions"), None);
        assert_eq!(list("missing/adr"), None, "a missing folder on the way");
    }

    #[test]
    fn install_lists_a_symbolic_link_in_a_folder_without_following_it() {
        let outside = TempProject::new();
        outside.write("secret.md", "");
        let project = TempProject::new();
        project.folder("docs/adr");
        project.link_file("docs/adr/0001-link.md", &outside.path("secret.md"));
        let paths = Project::new(project.root())
            .list(&path("docs/adr"), |_| true)
            .unwrap();
        assert_eq!(paths, Some(vec![path("docs/adr/0001-link.md")]));
        let error = Project::new(project.root())
            .read(&path("docs/adr/0001-link.md"))
            .unwrap_err();
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == "docs/adr/0001-link.md"),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn install_reports_a_folder_it_can_not_inspect_on_the_way_to_a_listing() {
        let project = TempProject::new();
        project.folder("docs/adr");
        // Reading the names in `docs` needs only its read permission, and looking at
        // `docs/adr` needs its search permission, so the names are read and the look fails.
        project.set_mode("docs", 0o444);
        let error = Project::new(project.root())
            .list(&path("docs/adr"), |_| true)
            .unwrap_err();
        project.set_mode("docs", 0o755);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::Inspect, path, source }
                    if path == "docs/adr" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
    }

    #[test]
    fn install_refuses_to_list_through_a_symbolic_link_a_file_or_a_case_clash() {
        let outside = TempProject::new();
        outside.write("adr/0001-a.md", "");
        let adr = path("docs/adr");
        let list = |project: &TempProject| {
            Project::new(project.root())
                .list(&adr, |_| true)
                .unwrap_err()
        };

        let project = TempProject::new();
        project.folder("docs");
        project.link_folder("docs/adr", &outside.path("adr"));
        let error = list(&project);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if *path == adr),
            "{error:?}"
        );

        let project = TempProject::new();
        project.link_folder("docs", outside.root());
        let error = list(&project);
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == "docs"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.write("docs/adr", "");
        let error = list(&project);
        assert!(
            matches!(&error, Error::NotAFolder(path) if *path == adr),
            "{error:?}"
        );

        let project = TempProject::new();
        project.write("docs", "");
        let error = list(&project);
        assert!(
            matches!(&error, Error::NotAFolder(path) if path.as_str() == "docs"),
            "{error:?}"
        );

        let project = TempProject::new();
        project.folder("Docs/adr");
        let error = list(&project);
        assert!(
            matches!(&error, Error::CaseClash { existing, .. } if existing == "Docs"),
            "{error:?}"
        );
    }

    #[test]
    fn install_project_gives_its_root() {
        assert_eq!(Project::new("project").root(), Path::new("project"));
    }
}
