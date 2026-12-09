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

//! `cargo xtask sync-doctrina`: copies Doctrina's rules and skills from a local checkout into
//! `catalog/doctrina/`, or checks the copy, as "The Doctrina copy" in
//! `docs/subsystems/catalog.md` describes (ADR-0006, Doctrina is embedded from a pinned commit).
//!
//! - `cargo xtask sync-doctrina --from <checkout>` reads the commit at the checkout's `HEAD`
//!   through Git ([`checkout`]), refuses anything the catalog can't hold, reports each rule,
//!   skill, or other file it adds, removes, or changes, and replaces `catalog/doctrina/` with the
//!   new copy. When nothing differs, it writes nothing.
//! - `cargo xtask sync-doctrina --check --from <checkout>` compares the copy with the checkout,
//!   which must be at the commit that `SOURCE` records. It writes nothing, and fails on any
//!   difference.
//!
//! The copy holds `SOURCE`, one line with Doctrina's URL and the commit's hash; Doctrina's
//! `LICENSE` and `README.md`; `rules/<name>.md`; and `skills/<name>/`. Each file is the commit's,
//! byte for byte, except that the README's links to files the copy leaves out point to them on
//! GitHub ([`readme`]).

pub(crate) mod checkout;
pub(crate) mod compare;
mod readme;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::catalog;
use crate::front_matter;
use crate::repo::{self, CommandError};
use compare::{Copy, Difference, Item, Rename};

/// The folder of the copy, from the repository root.
pub(crate) const COPY: &str = "catalog/doctrina";

/// Doctrina's repository, which `SOURCE` names and the README's rewritten links point to.
pub(crate) const DOCTRINA: &str = "https://github.com/jabbott-iii/Doctrina";

/// The file in the copy that records where it came from.
pub(crate) const SOURCE: &str = "SOURCE";

/// The largest file the copy takes, 1 MiB, the limit that `docs/subsystems/catalog.md` sets for
/// every embedded file.
pub(crate) const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// The most files the copy takes. Doctrina had 40 such files on 2026-12-06; the limit bounds the
/// memory and the Git commands that a hostile checkout could cost.
const MAX_FILES: usize = 256;

/// The exit code for a command line that `sync-doctrina` can't use.
const USAGE_ERROR: u8 = 2;

/// Whether a run writes the copy or only checks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Sync,
    Check,
}

/// Why `sync-doctrina` couldn't copy or check Doctrina.
#[derive(Debug)]
pub(crate) enum Error {
    /// A Git command on the checkout failed.
    Command(CommandError),
    /// `git rev-parse` printed something other than a commit hash.
    Commit(String),
    /// `git ls-tree` printed an entry that this module can't read.
    Tree(String),
    /// The checkout's working tree differs from its commit in these paths, all of which the copy
    /// would take.
    Uncommitted(Vec<String>),
    /// The commit has more files to copy than [`MAX_FILES`].
    TooMany(usize),
    /// A path to copy is a symbolic link.
    SymbolicLink(String),
    /// A path to copy is a submodule, or anything else that isn't a file.
    NotAFile(String),
    /// A file to copy is larger than [`MAX_FILE_BYTES`].
    TooLarge { file: String, bytes: u64 },
    /// A path in `rules/` or `skills/` that the catalog can't hold.
    BadName(String),
    /// A file the copy needs isn't in the commit: `LICENSE`, `README.md`, or a skill's `SKILL.md`.
    Missing(String),
    /// A rule's copy in Cursor's format, `rules/<name>.mdc`, which the copy leaves out, has no
    /// `rules/<name>.md` beside it.
    CursorCopyWithoutRule(String),
    /// A file to copy isn't UTF-8 text.
    NotUtf8(String),
    /// A rule's or a skill's front matter is outside the subset that [`front_matter`] reads.
    FrontMatter {
        file: String,
        source: front_matter::Error,
    },
    /// A skill's `name` isn't the name of its folder, `skill`. `name` is `None` when the front
    /// matter has no `name` text.
    SkillName { skill: String, name: Option<String> },
    /// A skill's front matter has no `description` text, or an empty one.
    SkillDescription(String),
    /// A link in Doctrina's README leads outside the copy, and can't be rewritten.
    ReadmeLink { line: usize, link: String },
    /// `--check` was given a checkout at a commit other than the one `SOURCE` records.
    WrongCommit { recorded: String, checkout: String },
    /// `catalog/` or `catalog/doctrina/` is something other than a folder, such as a symbolic
    /// link, so the copy can't be read or written safely.
    NotAFolder(String),
    /// A file in the copy couldn't be read.
    Read { file: String, source: io::Error },
    /// A file in the copy couldn't be written, or the old copy removed.
    Write { file: String, source: io::Error },
    /// The generated index couldn't be kept in step with the new copy. It is boxed because
    /// [`catalog::Error`] can hold an error of this module's.
    Index(Box<catalog::Error>),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Command(error) => error.fmt(f),
            Error::Commit(text) => {
                write!(
                    f,
                    "`git rev-parse` printed `{text}`, which isn't a commit hash"
                )
            }
            Error::Tree(entry) => write!(f, "couldn't read the `git ls-tree` entry `{entry}`"),
            Error::Uncommitted(paths) => write!(
                f,
                "the checkout has uncommitted changes in {}; commit or stash them, then sync again",
                paths.join(", ")
            ),
            Error::TooMany(count) => write!(
                f,
                "the checkout has {count} files to copy, over the limit of {MAX_FILES}"
            ),
            Error::SymbolicLink(path) => {
                write!(f, "{path} is a symbolic link, which the copy never holds")
            }
            Error::NotAFile(path) => {
                write!(f, "{path} isn't a file; it may be a submodule")
            }
            Error::TooLarge { file, bytes } => write!(
                f,
                "{file} is {bytes} bytes, over the limit of 1 MiB (1,048,576 bytes)"
            ),
            Error::BadName(path) => write!(
                f,
                "the catalog can't hold {path}: it holds rules/<name>.md and skills/<name>/ with \
                 its SKILL.md, where every folder and file name is lowercase ASCII letters, \
                 digits, and `-`, with an optional extension"
            ),
            Error::Missing(path) => write!(f, "the commit has no {path}"),
            Error::CursorCopyWithoutRule(path) => write!(
                f,
                "{path} is a rule in Cursor's format with no rule of the same name beside it; the \
                 copy leaves out rules/<name>.mdc only when rules/<name>.md is in the commit"
            ),
            Error::NotUtf8(path) => write!(f, "{path} isn't UTF-8 text"),
            Error::FrontMatter { file, .. } => {
                write!(f, "couldn't read the front matter of {file}")
            }
            Error::SkillName {
                skill,
                name: Some(name),
            } => write!(
                f,
                "skills/{skill}/SKILL.md gives the name `{name}`; Agent Skills requires the name \
                 of its folder, `{skill}`"
            ),
            Error::SkillName { skill, name: None } => write!(
                f,
                "skills/{skill}/SKILL.md has no `name` in its front matter; Agent Skills requires \
                 the name of its folder, `{skill}`"
            ),
            Error::SkillDescription(skill) => write!(
                f,
                "skills/{skill}/SKILL.md has no `description` in its front matter; Agent Skills \
                 requires one"
            ),
            Error::ReadmeLink { line, link } => write!(
                f,
                "README.md:{line}: `{link}` leads outside the copy, and sync-doctrina can't point \
                 it at GitHub: it leads above Doctrina's root, isn't UTF-8 once decoded, or isn't \
                 written once on its line as the link reads"
            ),
            Error::WrongCommit { recorded, checkout } => write!(
                f,
                "the checkout is at {checkout}, but {COPY}/{SOURCE} records {recorded}; check out \
                 that commit to check the copy, or sync to copy the checkout"
            ),
            Error::NotAFolder(path) => write!(
                f,
                "{path} isn't a folder; it may be a symbolic link. Replace it with a folder, then \
                 sync again"
            ),
            Error::Read { file, .. } => write!(f, "couldn't read {file}"),
            Error::Write { file, .. } => write!(f, "couldn't write {file}"),
            Error::Index(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // `Command` and `Index` show the inner error as their own, so its cause comes next.
            Error::Command(error) => error.source(),
            Error::Index(error) => error.source(),
            Error::FrontMatter { source, .. } => Some(source),
            Error::Read { source, .. } | Error::Write { source, .. } => Some(source),
            Error::Commit(_)
            | Error::Tree(_)
            | Error::Uncommitted(_)
            | Error::TooMany(_)
            | Error::SymbolicLink(_)
            | Error::NotAFile(_)
            | Error::TooLarge { .. }
            | Error::BadName(_)
            | Error::Missing(_)
            | Error::CursorCopyWithoutRule(_)
            | Error::NotUtf8(_)
            | Error::SkillName { .. }
            | Error::SkillDescription(_)
            | Error::ReadmeLink { .. }
            | Error::WrongCommit { .. }
            | Error::NotAFolder(_) => None,
        }
    }
}

impl From<CommandError> for Error {
    fn from(error: CommandError) -> Self {
        Error::Command(error)
    }
}

/// Lets the tests compare an error with the one they expect, whole. `io::Error` and
/// `CommandError` have no `PartialEq`, so two errors are equal when their debug forms are.
#[cfg(test)]
impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

/// What a run found: the commit it copied or checked, how many rules and skills that commit has,
/// how the copy differed from it, and whether the sync rewrote the generated index.
#[derive(Debug, PartialEq, Eq)]
struct Report {
    commit: String,
    rules: usize,
    skills: usize,
    differences: Vec<Difference>,
    renames: Vec<Rename>,
    index: Index,
}

/// What a sync did to the generated index, `src/catalog/index.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Index {
    /// The index matches the copy, or there is none to keep in step, or the run wrote nothing.
    Kept,
    /// The sync rewrote the index for the new copy, with the register as it is.
    Rewritten,
}

/// Copies or checks Doctrina as the command line `args` asks, writes the result, and returns the
/// exit code: 0 when the copy was written or matches, 1 when it differs or the run failed, and 2
/// for a command line it can't use.
pub(crate) fn run(
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    run_in(repo::root(), args, stdout, stderr)
}

/// Runs `sync-doctrina` for the repository at `root`.
fn run_in(
    root: &Path,
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let (mode, checkout) = match parse_args(args) {
        Ok(parsed) => parsed,
        Err(problem) => {
            let _ = writeln!(
                stderr,
                "cargo xtask sync-doctrina: {problem}\n\
                 usage: cargo xtask sync-doctrina [--check] --from <checkout>"
            );
            return USAGE_ERROR;
        }
    };
    let report = match sync(root, &checkout, mode) {
        Ok(report) => report,
        Err(error) => {
            let _ = writeln!(
                stderr,
                "cargo xtask sync-doctrina: {}",
                repo::describe(&error)
            );
            return 1;
        }
    };
    let counts = format!("rules: {}, skills: {}", report.rules, report.skills);
    let commit = &report.commit;
    let changes = report.differences.len();
    match (mode, changes) {
        (Mode::Check, 0) => {
            let _ = writeln!(
                stdout,
                "cargo xtask sync-doctrina: passed; {COPY}/ matches Doctrina at {commit}, {counts}"
            );
            0
        }
        (Mode::Check, _) => {
            write_lines(stderr, &report);
            let _ = writeln!(
                stderr,
                "cargo xtask sync-doctrina: failed; differences: {changes}. \
                 `cargo xtask sync-doctrina --from {}` copies Doctrina at {commit}",
                checkout.display()
            );
            1
        }
        (Mode::Sync, 0) => {
            let _ = writeln!(
                stdout,
                "cargo xtask sync-doctrina: {COPY}/ already matches Doctrina at {commit}, {counts}"
            );
            0
        }
        (Mode::Sync, _) => {
            write_lines(stdout, &report);
            if report.index == Index::Rewritten {
                let _ = writeln!(
                    stdout,
                    "cargo xtask sync-doctrina: rewrote src/catalog/index.rs for the new copy; \
                     `cargo xtask catalog` numbers each new entry and retires each one that left"
                );
            }
            let _ = writeln!(
                stdout,
                "cargo xtask sync-doctrina: copied Doctrina at {commit} into {COPY}/, {counts}, \
                 changes: {changes}"
            );
            0
        }
    }
}

/// Writes a line for each difference and each rename in `report`.
fn write_lines(out: &mut impl Write, report: &Report) {
    let lines = report
        .differences
        .iter()
        .map(ToString::to_string)
        .chain(report.renames.iter().map(ToString::to_string));
    for line in lines {
        // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
        let _ = writeln!(out, "cargo xtask sync-doctrina: {line}");
    }
}

/// Reads the command line: `--from <checkout>`, and `--check`, in either order.
fn parse_args(mut args: impl Iterator<Item = OsString>) -> Result<(Mode, PathBuf), String> {
    let (mut mode, mut from) = (Mode::Sync, None);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--check") if mode == Mode::Sync => mode = Mode::Check,
            Some("--from") if from.is_none() => {
                from = Some(
                    args.next()
                        .ok_or("`--from` needs the path of a Doctrina checkout")?,
                );
            }
            Some(flag @ ("--check" | "--from")) => return Err(format!("`{flag}` is given twice")),
            _ => return Err(format!("unexpected argument `{}`", arg.display())),
        }
    }
    let from = from.ok_or("`--from <checkout>` is missing")?;
    Ok((mode, PathBuf::from(from)))
}

/// Copies Doctrina from `checkout` into the copy under `root`, or checks the copy, as `mode`
/// says.
fn sync(root: &Path, checkout: &Path, mode: Mode) -> Result<Report, Error> {
    let doctrina = checkout::read(checkout)?;
    let current = compare::read_copy(root)?;
    if mode == Mode::Check {
        check_source(&current, &doctrina.commit)?;
    }
    let commit = doctrina.commit.clone();
    let items: BTreeSet<Item> = doctrina.entries.keys().map(|path| Item::of(path)).collect();
    let rules = items
        .iter()
        .filter(|item| matches!(item, Item::Rule(_)))
        .count();
    let skills = items.len() - rules;
    let expected = expected_copy(doctrina)?;
    let (differences, renames) = compare::compare(&expected, &current);
    let mut index = Index::Kept;
    if mode == Mode::Sync && !differences.is_empty() {
        // The index embeds the copy's files. Working it out first means a register that can't be
        // read stops the sync before it writes anything.
        let refreshed = catalog::refreshed_index(root, &expected)
            .map_err(|error| Error::Index(Box::new(error)))?;
        write_copy(root, &expected)?;
        if let Some(text) = refreshed {
            catalog::write_refreshed_index(root, &text)
                .map_err(|error| Error::Index(Box::new(error)))?;
            index = Index::Rewritten;
        }
    }
    Ok(Report {
        commit,
        rules,
        skills,
        differences,
        renames,
        index,
    })
}

/// Returns the files of the copy for `doctrina`, by their path in the copy: `SOURCE`, the
/// license, the README with its outside links rewritten, and the rules and skills.
fn expected_copy(doctrina: checkout::Doctrina) -> Result<BTreeMap<String, String>, Error> {
    let copied = ["LICENSE", "README.md"]
        .into_iter()
        .chain(doctrina.entries.keys().map(String::as_str));
    let readme = readme::rewrite(&doctrina.readme, &doctrina.commit, copied)?;
    let mut files = doctrina.entries;
    files.insert(
        SOURCE.to_owned(),
        format!("{DOCTRINA} {}\n", doctrina.commit),
    );
    files.insert("LICENSE".to_owned(), doctrina.license);
    files.insert("README.md".to_owned(), readme);
    Ok(files)
}

/// Checks that `commit`, the checkout's, is the one that the copy's `SOURCE` records, when it
/// records one. A missing or unreadable `SOURCE` shows up as a difference instead.
fn check_source(current: &Copy, commit: &str) -> Result<(), Error> {
    let recorded = current
        .get(SOURCE)
        .and_then(Option::as_deref)
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(|text| text.strip_prefix(DOCTRINA)?.strip_prefix(' '))
        .map(str::trim_end);
    match recorded {
        Some(recorded) if recorded != commit => Err(Error::WrongCommit {
            recorded: recorded.to_owned(),
            checkout: commit.to_owned(),
        }),
        _ => Ok(()),
    }
}

/// Replaces the copy under `root` with `files`. Removing the old copy first removes the files
/// that Doctrina dropped; `remove_dir_all` removes a symbolic link inside the copy without
/// following it, and [`compare::read_copy`] has already refused a link at `catalog/` or at the
/// copy itself.
fn write_copy(root: &Path, files: &BTreeMap<String, String>) -> Result<(), Error> {
    let copy = root.join(COPY);
    match fs::remove_dir_all(&copy) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            return Err(Error::Write {
                file: COPY.to_owned(),
                source: error,
            });
        }
        _ => {}
    }
    for (file, text) in files {
        let path = copy.join(file);
        fs::create_dir_all(path.parent().unwrap_or(&copy))
            .and_then(|()| fs::write(&path, text))
            .map_err(|source| Error::Write {
                file: format!("{COPY}/{file}"),
                source,
            })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::TempDir;
    use compare::Change::{Added, Changed, Removed};
    use std::process::Command;

    /// A Doctrina checkout with a commit, in `doctrina/`, and a repository root for the copy, in
    /// `agenticforge/`, both in a temporary folder of the test's own.
    struct Fixture {
        dir: TempDir,
    }

    /// The files of the fixture's first commit. The README links into the copy, to an anchor, to
    /// a file the copy leaves out, and to an image it leaves out.
    const FILES: [(&str, &str); 8] = [
        ("LICENSE", "MIT License\n"),
        (
            "README.md",
            "<p><img src=\"site/banner.png\" alt=\"Doctrina\"></p>\n\n\
             # Doctrina\n\n\
             - [`writing.md`](rules/writing.md): how to write.\n\
             - [`rust.md`](rules/rust.md): how to write Rust.\n\
             - [`next-task`](skills/next-task/SKILL.md): work the next task.\n\n\
             The [site workflow](.github/workflows/site.yml) builds the [site](#doctrina).\n",
        ),
        ("rules/writing.md", "# Writing\n\nWrite plainly.\n"),
        (
            "rules/rust.md",
            "---\npaths:\n  - \"**/*.rs\"\n  - \"Cargo.toml\"\n---\n\n# Rust\n\nWrite Rust.\n",
        ),
        (
            "skills/next-task/SKILL.md",
            "---\nname: next-task\ndescription: \"Work the next task.\"\nlicense: MIT\n\
             metadata:\n  author: \"Fixture\"\n  version: \"1.0.0\"\n---\n\n# Next task\n",
        ),
        ("AGENTS.md", "# Agents\n"),
        ("site/banner.png", "not an image\n"),
        (".github/workflows/site.yml", "name: Site\n"),
    ];

    impl Fixture {
        fn new(test: &str) -> Fixture {
            let fixture = Fixture {
                dir: TempDir::new(&format!("sync-{test}")),
            };
            fs::create_dir_all(fixture.checkout()).unwrap();
            fixture.git(&["init", "-q"]);
            // Lets a test commit a symbolic link as a plain file that holds its target, on every
            // system, as Git for Windows does.
            fixture.git(&["config", "core.symlinks", "false"]);
            for (file, text) in FILES {
                fixture.write(file, text);
            }
            fixture.commit();
            fixture
        }

        fn checkout(&self) -> PathBuf {
            self.dir.0.join("doctrina")
        }

        fn root(&self) -> PathBuf {
            self.dir.0.join("agenticforge")
        }

        fn write(&self, file: &str, text: impl AsRef<[u8]>) {
            self.dir.write(&format!("doctrina/{file}"), text);
        }

        /// Runs `git` in the checkout, away from the user's and the system's settings, and
        /// returns what it printed.
        fn git(&self, args: &[&str]) -> String {
            let output = Command::new("git")
                .arg("-C")
                .arg(self.checkout())
                .args([
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.com",
                ])
                .args(["-c", "commit.gpgsign=false"])
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", self.dir.0.join("no-gitconfig"))
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8(output.stdout).unwrap()
        }

        fn commit(&self) {
            self.git(&["add", "-A"]);
            self.git(&[
                "commit",
                "-q",
                "--no-verify",
                "--allow-empty",
                "-m",
                "fixture",
            ]);
        }

        fn head(&self) -> String {
            self.git(&["rev-parse", "HEAD"]).trim_end().to_owned()
        }

        fn sync(&self, mode: Mode) -> Result<Report, Error> {
            sync(&self.root(), &self.checkout(), mode)
        }

        /// Returns the copy's files, by their path in the copy.
        fn copy(&self) -> Copy {
            compare::read_copy(&self.root()).unwrap()
        }

        /// Writes `text` to `file`, from the repository root.
        fn write_in_root(&self, file: &str, text: &str) {
            self.dir.write(&format!("agenticforge/{file}"), text);
        }

        /// Returns `file`, from the repository root.
        fn read_in_root(&self, file: &str) -> String {
            fs::read_to_string(self.root().join(file)).unwrap()
        }

        /// Returns the name of each entry in the generated index's `ENTRIES`, in order.
        fn indexed(&self) -> Vec<String> {
            let index = self.read_in_root(INDEX);
            let (_, entries) = index.split_once("pub static ENTRIES").unwrap();
            let (entries, _) = entries.split_once("pub static RETIRED").unwrap();
            entries
                .lines()
                .filter_map(|line| line.trim_start().strip_prefix("name: \""))
                .map(|name| name.trim_end_matches("\","))
                .map(str::to_owned)
                .collect()
        }

        /// Runs the command line `args` on the fixture, and returns the exit code and what was
        /// written to standard output and standard error.
        fn run(&self, args: &[&str]) -> (u8, String, String) {
            let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
            let code = run_in(
                &self.root(),
                args.iter().map(OsString::from),
                &mut stdout,
                &mut stderr,
            );
            (
                code,
                String::from_utf8(stdout).unwrap(),
                String::from_utf8(stderr).unwrap(),
            )
        }
    }

    fn differences(changes: &[(compare::Change, Item)]) -> Vec<Difference> {
        changes
            .iter()
            .map(|(change, item)| Difference {
                change: *change,
                item: item.clone(),
            })
            .collect()
    }

    fn rule(name: &str) -> Item {
        Item::Rule(name.to_owned())
    }

    fn skill(name: &str) -> Item {
        Item::Skill(name.to_owned())
    }

    fn file(path: &str) -> Item {
        Item::File(path.to_owned())
    }

    #[test]
    fn copies_the_commit_and_rewrites_the_readme_links_that_leave_the_copy() {
        let fixture = Fixture::new("copies");
        let head = fixture.head();
        let report = fixture.sync(Mode::Sync).unwrap();
        assert_eq!(
            report,
            Report {
                commit: head.clone(),
                rules: 2,
                skills: 1,
                differences: differences(&[
                    (Added, rule("rust")),
                    (Added, rule("writing")),
                    (Added, skill("next-task")),
                    (Added, file("LICENSE")),
                    (Added, file("README.md")),
                    (Added, file("SOURCE")),
                ]),
                renames: vec![],
                index: Index::Kept,
            }
        );
        let mut expected: Copy = FILES[..5]
            .iter()
            .map(|(path, text)| ((*path).to_owned(), Some(text.as_bytes().to_vec())))
            .collect();
        let readme = FILES[1]
            .1
            .replace(
                "\"site/banner.png\"",
                &format!("\"{DOCTRINA}/raw/{head}/site/banner.png\""),
            )
            .replace(
                "(.github/workflows/site.yml)",
                &format!("({DOCTRINA}/blob/{head}/.github/workflows/site.yml)"),
            );
        expected.insert("README.md".to_owned(), Some(readme.into_bytes()));
        expected.insert(
            "SOURCE".to_owned(),
            Some(format!("{DOCTRINA} {head}\n").into_bytes()),
        );
        assert_eq!(fixture.copy(), expected);
    }

    #[test]
    fn checks_a_copy_that_matches_and_syncs_it_without_writing() {
        let fixture = Fixture::new("matches");
        fixture.sync(Mode::Sync).unwrap();
        let unchanged = Report {
            commit: fixture.head(),
            rules: 2,
            skills: 1,
            differences: vec![],
            renames: vec![],
            index: Index::Kept,
        };
        assert_eq!(fixture.sync(Mode::Check).unwrap(), unchanged);
        // An empty folder isn't a difference, and a sync that writes replaces the whole copy, so
        // the folder staying shows that a sync with nothing to change writes nothing.
        let empty = fixture.root().join(COPY).join("empty");
        fs::create_dir(&empty).unwrap();
        assert_eq!(fixture.sync(Mode::Sync).unwrap(), unchanged);
        assert!(empty.is_dir());
    }

    #[test]
    fn reports_each_change_in_a_new_commit_and_replaces_the_copy() {
        let fixture = Fixture::new("changes");
        fixture.sync(Mode::Sync).unwrap();
        fixture.git(&["rm", "-q", "rules/writing.md"]);
        fixture.write(
            "rules/prose.md",
            "# Writing\n\nWrite plainly.\nAnd briefly.\n",
        );
        fixture.write("rules/rust.md", "# Rust\n");
        fixture.write("skills/next-task/notes.md", "Notes.\n");
        fixture.write("LICENSE", "MIT License, 2026\n");
        fixture.commit();
        let head = fixture.head();
        let report = fixture.sync(Mode::Sync).unwrap();
        assert_eq!(
            report,
            Report {
                commit: head.clone(),
                rules: 2,
                skills: 1,
                differences: differences(&[
                    (Added, rule("prose")),
                    (Changed, rule("rust")),
                    (Removed, rule("writing")),
                    (Changed, skill("next-task")),
                    (Changed, file("LICENSE")),
                    // Its rewritten links name the commit, so a new commit changes them.
                    (Changed, file("README.md")),
                    (Changed, file("SOURCE")),
                ]),
                renames: vec![Rename {
                    removed: rule("writing"),
                    added: rule("prose"),
                }],
                index: Index::Kept,
            }
        );
        let copy = fixture.copy();
        let paths: Vec<&str> = copy.keys().map(String::as_str).collect();
        assert_eq!(
            paths,
            [
                "LICENSE",
                "README.md",
                "SOURCE",
                "rules/prose.md",
                "rules/rust.md",
                "skills/next-task/SKILL.md",
                "skills/next-task/notes.md"
            ]
        );
        assert_eq!(copy["rules/rust.md"].as_deref(), Some(&b"# Rust\n"[..]));
        assert_eq!(fixture.sync(Mode::Check).unwrap().differences, vec![]);
    }

    /// The generated index, from the repository root.
    const INDEX: &str = "src/catalog/index.rs";

    /// The register, from the repository root.
    const NUMBERS: &str = "catalog/numbers.txt";

    #[test]
    fn rewrites_the_index_for_the_new_copy_with_the_register_as_it_is() {
        let fixture = Fixture::new("index");
        // The register numbers the rules but not the skill yet, and the index is out of date.
        let register = "1 rule rust\n2 rule writing\n";
        fixture.write_in_root(NUMBERS, register);
        fixture.write_in_root(INDEX, "stale\n");
        assert_eq!(fixture.sync(Mode::Sync).unwrap().index, Index::Rewritten);
        assert_eq!(fixture.indexed(), ["rust", "writing"]);
        fixture.git(&["rm", "-q", "rules/writing.md"]);
        fixture.commit();
        let head = fixture.head();
        let checkout = fixture.checkout().display().to_string();
        let (code, stdout, stderr) = fixture.run(&["--from", &checkout]);
        assert_eq!(
            (code, stdout.as_str(), stderr.as_str()),
            (
                0,
                format!(
                    "cargo xtask sync-doctrina: removed rule writing\n\
                     cargo xtask sync-doctrina: changed README.md\n\
                     cargo xtask sync-doctrina: changed SOURCE\n\
                     cargo xtask sync-doctrina: rewrote src/catalog/index.rs for the new copy; \
                     `cargo xtask catalog` numbers each new entry and retires each one that left\n\
                     cargo xtask sync-doctrina: copied Doctrina at {head} into catalog/doctrina/, \
                     rules: 1, skills: 1, changes: 3\n"
                )
                .as_str(),
                ""
            )
        );
        // The index names no file that the copy dropped, and the register is as it was.
        assert_eq!(fixture.indexed(), ["rust"]);
        assert!(
            fixture
                .read_in_root(INDEX)
                .contains(&format!("pub const DOCTRINA_COMMIT: &str = \"{head}\";\n"))
        );
        assert_eq!(fixture.read_in_root(NUMBERS), register);
        // With nothing to copy, nothing is rewritten.
        assert_eq!(fixture.sync(Mode::Sync).unwrap().index, Index::Kept);
    }

    #[test]
    fn a_register_it_cannot_read_stops_the_sync_before_it_writes() {
        let fixture = Fixture::new("index-bad-register");
        fixture.write_in_root(NUMBERS, "2 rule rust\n");
        fixture.write_in_root(INDEX, "stale\n");
        let error = fixture.sync(Mode::Sync).unwrap_err();
        assert_eq!(
            format!("{error:?}"),
            "Index(Register { file: \"catalog/numbers.txt\", source: ParseError { line: 1, \
             problem: Number { expected: 1 } } })"
        );
        assert_eq!(fixture.copy(), Copy::new());
        assert_eq!(fixture.read_in_root(INDEX), "stale\n");
    }

    #[test]
    fn check_reports_each_difference_and_writes_nothing() {
        let fixture = Fixture::new("check");
        fixture.sync(Mode::Sync).unwrap();
        let copy = fixture.root().join(COPY);
        fs::write(copy.join("rules/rust.md"), "# Rust, edited\n").unwrap();
        fs::remove_dir_all(copy.join("skills/next-task")).unwrap();
        fs::write(copy.join("rules/extra.md"), "# Extra\n").unwrap();
        let before = fixture.copy();
        let report = fixture.sync(Mode::Check).unwrap();
        assert_eq!(
            report.differences,
            differences(&[
                (Removed, rule("extra")),
                (Changed, rule("rust")),
                (Added, skill("next-task")),
            ])
        );
        assert_eq!(fixture.copy(), before);
    }

    #[cfg(unix)]
    #[test]
    fn replaces_a_symbolic_link_inside_the_copy_without_following_it() {
        let fixture = Fixture::new("copy-link");
        fixture.sync(Mode::Sync).unwrap();
        let outside = fixture.dir.0.join("outside.md");
        fs::write(&outside, "# Outside\n").unwrap();
        let link = fixture.root().join(COPY).join("rules/rust.md");
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        assert_eq!(
            fixture.sync(Mode::Check).unwrap().differences,
            differences(&[(Changed, rule("rust"))])
        );
        fixture.sync(Mode::Sync).unwrap();
        assert!(!fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "# Outside\n");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_catalog_folder_that_is_a_symbolic_link() {
        let fixture = Fixture::new("catalog-link");
        let elsewhere = fixture.dir.0.join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        fs::create_dir_all(fixture.root()).unwrap();
        std::os::unix::fs::symlink(&elsewhere, fixture.root().join("catalog")).unwrap();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::NotAFolder("catalog".to_owned())
        );
        assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
    }

    #[test]
    fn refuses_a_copy_that_is_a_file() {
        let fixture = Fixture::new("copy-file");
        fs::create_dir_all(fixture.root().join("catalog")).unwrap();
        fs::write(fixture.root().join(COPY), "not a folder\n").unwrap();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::NotAFolder(COPY.to_owned())
        );
    }

    #[test]
    fn reports_a_file_that_cannot_be_written() {
        let fixture = Fixture::new("unwritable");
        // The file `rules` is written first, so the folder that `rules/rust.md` needs can't be
        // made.
        let files = BTreeMap::from([
            ("rules".to_owned(), "a file\n".to_owned()),
            ("rules/rust.md".to_owned(), "# Rust\n".to_owned()),
        ]);
        let error = write_copy(&fixture.root(), &files).unwrap_err();
        let Error::Write { file, .. } = &error else {
            panic!("expected `Error::Write`, got {error:?}");
        };
        assert_eq!(file, "catalog/doctrina/rules/rust.md");
    }

    #[cfg(unix)]
    #[test]
    fn reports_an_old_copy_that_cannot_be_removed() {
        let fixture = Fixture::new("unremovable");
        // A file named `catalog` makes removing `catalog/doctrina` fail with "not a directory".
        fs::create_dir_all(fixture.root()).unwrap();
        fs::write(fixture.root().join("catalog"), "a file\n").unwrap();
        let files = BTreeMap::from([("rules/rust.md".to_owned(), "# Rust\n".to_owned())]);
        let error = write_copy(&fixture.root(), &files).unwrap_err();
        let Error::Write { file, .. } = &error else {
            panic!("expected `Error::Write`, got {error:?}");
        };
        assert_eq!(file, COPY);
    }

    #[test]
    fn check_refuses_a_checkout_at_another_commit() {
        let fixture = Fixture::new("other-commit");
        fixture.sync(Mode::Sync).unwrap();
        let recorded = fixture.head();
        fixture.write("rules/go.md", "# Go\n");
        fixture.commit();
        assert_eq!(
            fixture.sync(Mode::Check).unwrap_err(),
            Error::WrongCommit {
                recorded,
                checkout: fixture.head(),
            }
        );
    }

    #[test]
    fn check_reports_a_missing_or_unreadable_source_as_a_difference() {
        let fixture = Fixture::new("source");
        fixture.sync(Mode::Sync).unwrap();
        let source = fixture.root().join(COPY).join(SOURCE);
        for text in [&b"elsewhere\n"[..], &[0xFF][..]] {
            fs::write(&source, text).unwrap();
            assert_eq!(
                fixture.sync(Mode::Check).unwrap().differences,
                differences(&[(Changed, file("SOURCE"))])
            );
        }
        fs::remove_file(&source).unwrap();
        assert_eq!(
            fixture.sync(Mode::Check).unwrap().differences,
            differences(&[(Added, file("SOURCE"))])
        );
    }

    #[test]
    fn refuses_a_checkout_with_uncommitted_changes_in_what_it_copies() {
        let fixture = Fixture::new("uncommitted");
        fixture.write("AGENTS.md", "# Agents, edited\n");
        fixture.write("site/new.md", "# New\n");
        fixture.sync(Mode::Sync).unwrap();
        fixture.write("rules/rust.md", "# Rust, edited\n");
        fixture.write("skills/new/SKILL.md", "---\nname: new\n---\n");
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::Uncommitted(vec![
                "rules/rust.md".to_owned(),
                "skills/new/SKILL.md".to_owned()
            ])
        );
    }

    #[test]
    fn refuses_a_symbolic_link_in_the_commit() {
        let fixture = Fixture::new("link");
        // With `core.symlinks` off, the working tree holds the link's target as text.
        fixture.write("rules/link.md", "writing.md");
        let object = fixture.git(&["hash-object", "-w", "rules/link.md"]);
        let cacheinfo = format!("120000,{},rules/link.md", object.trim_end());
        fixture.git(&["update-index", "--add", "--cacheinfo", &cacheinfo]);
        fixture.git(&["commit", "-q", "--no-verify", "-m", "link"]);
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::SymbolicLink("rules/link.md".to_owned())
        );
        assert!(!fixture.root().exists());
    }

    #[test]
    fn refuses_a_submodule_in_the_commit() {
        let fixture = Fixture::new("submodule");
        let cacheinfo = format!("160000,{},skills/sub", fixture.head());
        fixture.git(&["update-index", "--add", "--cacheinfo", &cacheinfo]);
        fixture.git(&["commit", "-q", "--no-verify", "-m", "submodule"]);
        fs::create_dir_all(fixture.checkout().join("skills/sub")).unwrap();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::NotAFile("skills/sub".to_owned())
        );
    }

    #[test]
    fn takes_a_file_at_the_size_limit_and_refuses_one_byte_more() {
        let fixture = Fixture::new("size");
        let at_limit = "a".repeat(1024 * 1024);
        fixture.write("rules/big.md", &at_limit);
        fixture.commit();
        fixture.sync(Mode::Sync).unwrap();
        assert_eq!(
            fixture.copy()["rules/big.md"].as_deref(),
            Some(at_limit.as_bytes())
        );
        fixture.write("rules/big.md", format!("{at_limit}a"));
        fixture.commit();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::TooLarge {
                file: "rules/big.md".to_owned(),
                bytes: 1024 * 1024 + 1,
            }
        );
    }

    #[test]
    fn refuses_text_that_is_not_utf8() {
        let fixture = Fixture::new("not-utf8");
        fixture.write("rules/latin1.md", b"# Caf\xE9\n");
        fixture.commit();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::NotUtf8("rules/latin1.md".to_owned())
        );
    }

    #[test]
    fn refuses_a_bad_name() {
        let fixture = Fixture::new("bad-name");
        // Not `rules/Rust.md`: on a file system that ignores case, as macOS's and Windows's do by
        // default, that would replace the fixture's `rules/rust.md` instead.
        fixture.write("rules/Go.md", "# Go\n");
        fixture.commit();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::BadName("rules/Go.md".to_owned())
        );
    }

    #[test]
    fn leaves_out_the_cursor_copy_of_a_rule_without_reading_it() {
        let fixture = Fixture::new("cursor-copy");
        // Front matter like the copies Doctrina writes, then a byte that isn't UTF-8, 0xff, which
        // would fail the sync if the file were read.
        fixture.write(
            "rules/rust.mdc",
            b"---\ntitle: \"Rust standards\"\nalwaysApply: false\nglobs:\n  - \"**/*.rs\"\n\
              ---\n\n# Rust\n\xff",
        );
        fixture.commit();
        let report = fixture.sync(Mode::Sync).unwrap();
        assert_eq!((report.rules, report.skills), (2, 1));
        let copied: Vec<String> = fixture.copy().into_keys().collect();
        assert_eq!(
            copied,
            [
                "LICENSE",
                "README.md",
                "SOURCE",
                "rules/rust.md",
                "rules/writing.md",
                "skills/next-task/SKILL.md"
            ]
        );
        assert_eq!(fixture.sync(Mode::Check).unwrap().differences, vec![]);
    }

    #[test]
    fn refuses_a_cursor_copy_without_its_rule() {
        let fixture = Fixture::new("cursor-copy-alone");
        fixture.write("rules/go.mdc", "---\ntitle: \"Go\"\n---\n\n# Go\n");
        fixture.commit();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::CursorCopyWithoutRule("rules/go.mdc".to_owned())
        );
        assert!(!fixture.root().join(COPY).exists());
    }

    #[test]
    fn refuses_a_skill_without_its_name_in_the_front_matter() {
        let fixture = Fixture::new("skill-name");
        fixture.write(
            "skills/next-task/SKILL.md",
            "---\nname: next\ndescription: Next.\n---\n",
        );
        fixture.commit();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::SkillName {
                skill: "next-task".to_owned(),
                name: Some("next".to_owned()),
            }
        );
    }

    #[test]
    fn refuses_front_matter_outside_the_subset() {
        let fixture = Fixture::new("front-matter");
        fixture.write("rules/rust.md", "---\npaths: \"**/*.rs\" # Rust\n---\n");
        fixture.commit();
        assert_eq!(
            fixture.sync(Mode::Sync).unwrap_err(),
            Error::FrontMatter {
                file: "rules/rust.md".to_owned(),
                source: front_matter::Error {
                    line: 2,
                    problem: front_matter::Problem::AfterQuote,
                },
            }
        );
    }

    #[test]
    fn refuses_a_folder_that_is_not_a_git_checkout() {
        let fixture = Fixture::new("not-git");
        let error = sync(&fixture.root(), &fixture.dir.0, Mode::Sync).unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Command(CommandError::Failed {
                    command: "git rev-parse",
                    ..
                })
            ),
            "{error:?}"
        );
    }

    #[test]
    fn prints_what_a_sync_copied() {
        let fixture = Fixture::new("print-sync");
        let head = fixture.head();
        let checkout = fixture.checkout().display().to_string();
        let (code, stdout, stderr) = fixture.run(&["--from", &checkout]);
        assert_eq!(
            (code, stdout.as_str(), stderr.as_str()),
            (
                0,
                format!(
                    "cargo xtask sync-doctrina: added rule rust\n\
                     cargo xtask sync-doctrina: added rule writing\n\
                     cargo xtask sync-doctrina: added skill next-task\n\
                     cargo xtask sync-doctrina: added LICENSE\n\
                     cargo xtask sync-doctrina: added README.md\n\
                     cargo xtask sync-doctrina: added SOURCE\n\
                     cargo xtask sync-doctrina: copied Doctrina at {head} into catalog/doctrina/, \
                     rules: 2, skills: 1, changes: 6\n"
                )
                .as_str(),
                ""
            )
        );
        let (code, stdout, stderr) = fixture.run(&["--from", &checkout]);
        assert_eq!(
            (code, stdout, stderr),
            (
                0,
                format!(
                    "cargo xtask sync-doctrina: catalog/doctrina/ already matches Doctrina at \
                     {head}, rules: 2, skills: 1\n"
                ),
                String::new()
            )
        );
    }

    #[test]
    fn prints_what_a_check_found() {
        let fixture = Fixture::new("print-check");
        let head = fixture.head();
        let checkout = fixture.checkout().display().to_string();
        fixture.run(&["--from", &checkout]);
        let (code, stdout, stderr) = fixture.run(&["--from", &checkout, "--check"]);
        assert_eq!(
            (code, stdout, stderr),
            (
                0,
                format!(
                    "cargo xtask sync-doctrina: passed; catalog/doctrina/ matches Doctrina at \
                     {head}, rules: 2, skills: 1\n"
                ),
                String::new()
            )
        );
        fs::remove_file(fixture.root().join(COPY).join("rules/writing.md")).unwrap();
        fs::write(
            fixture.root().join(COPY).join("rules/prose.md"),
            "# Writing\n\nWrite plainly.\n",
        )
        .unwrap();
        let (code, stdout, stderr) = fixture.run(&["--check", "--from", &checkout]);
        assert_eq!(
            (code, stdout, stderr),
            (
                1,
                String::new(),
                format!(
                    "cargo xtask sync-doctrina: removed rule prose\n\
                     cargo xtask sync-doctrina: added rule writing\n\
                     cargo xtask sync-doctrina: rule prose looks renamed to rule writing, which \
                     holds most of its lines\n\
                     cargo xtask sync-doctrina: failed; differences: 2. `cargo xtask \
                     sync-doctrina --from {checkout}` copies Doctrina at {head}\n"
                )
            )
        );
    }

    #[test]
    fn prints_why_a_run_failed() {
        let fixture = Fixture::new("print-error");
        fixture.write("rules/Go.md", "# Go\n");
        fixture.commit();
        let checkout = fixture.checkout().display().to_string();
        let (code, stdout, stderr) = fixture.run(&["--from", &checkout]);
        assert_eq!(
            (code, stdout, stderr),
            (
                1,
                String::new(),
                "cargo xtask sync-doctrina: the catalog can't hold rules/Go.md: it holds \
                 rules/<name>.md and skills/<name>/ with its SKILL.md, where every folder and \
                 file name is lowercase ASCII letters, digits, and `-`, with an optional \
                 extension\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn rejects_a_command_line_it_cannot_use() {
        let fixture = Fixture::new("usage");
        let cases: [(&[&str], &str); 6] = [
            (&[], "`--from <checkout>` is missing"),
            (&["--check"], "`--from <checkout>` is missing"),
            (
                &["--from"],
                "`--from` needs the path of a Doctrina checkout",
            ),
            (&["--check", "--check"], "`--check` is given twice"),
            (&["--from", "a", "--from", "b"], "`--from` is given twice"),
            (&["--from", "a", "--force"], "unexpected argument `--force`"),
        ];
        for (args, problem) in cases {
            assert_eq!(
                fixture.run(args),
                (
                    2,
                    String::new(),
                    format!(
                        "cargo xtask sync-doctrina: {problem}\n\
                         usage: cargo xtask sync-doctrina [--check] --from <checkout>\n"
                    )
                ),
                "{args:?}"
            );
        }
    }

    /// Checks each error's message, and whether it has a source.
    fn assert_describes<const N: usize>(cases: [(Error, &str, bool); N]) {
        for (error, message, has_source) in cases {
            assert_eq!(error.to_string(), message);
            assert_eq!(
                std::error::Error::source(&error).is_some(),
                has_source,
                "{message}"
            );
        }
    }

    #[test]
    fn describes_each_error_about_the_checkout() {
        assert_describes([
            (
                Error::Commit("HEAD".to_owned()),
                "`git rev-parse` printed `HEAD`, which isn't a commit hash",
                false,
            ),
            (
                Error::Tree("x".to_owned()),
                "couldn't read the `git ls-tree` entry `x`",
                false,
            ),
            (
                Error::Uncommitted(vec!["LICENSE".to_owned(), "rules/a.md".to_owned()]),
                "the checkout has uncommitted changes in LICENSE, rules/a.md; commit or stash \
                 them, then sync again",
                false,
            ),
            (
                Error::TooMany(257),
                "the checkout has 257 files to copy, over the limit of 256",
                false,
            ),
            (
                Error::SymbolicLink("rules/a.md".to_owned()),
                "rules/a.md is a symbolic link, which the copy never holds",
                false,
            ),
            (
                Error::NotAFile("skills/a".to_owned()),
                "skills/a isn't a file; it may be a submodule",
                false,
            ),
            (
                Error::TooLarge {
                    file: "rules/a.md".to_owned(),
                    bytes: 1_048_577,
                },
                "rules/a.md is 1048577 bytes, over the limit of 1 MiB (1,048,576 bytes)",
                false,
            ),
            (
                Error::Missing("LICENSE".to_owned()),
                "the commit has no LICENSE",
                false,
            ),
            (
                Error::CursorCopyWithoutRule("rules/go.mdc".to_owned()),
                "rules/go.mdc is a rule in Cursor's format with no rule of the same name beside \
                 it; the copy leaves out rules/<name>.mdc only when rules/<name>.md is in the \
                 commit",
                false,
            ),
            (
                Error::NotUtf8("rules/a.md".to_owned()),
                "rules/a.md isn't UTF-8 text",
                false,
            ),
        ]);
        let command = Error::from(CommandError::NotUtf8 {
            command: "git status",
        });
        assert_eq!(
            command.to_string(),
            "`git status` printed text that isn't UTF-8"
        );
        assert!(std::error::Error::source(&command).is_none());
    }

    #[test]
    fn describes_each_error_about_the_content_and_the_copy() {
        let io_error = || io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        assert_describes([
            (
                Error::FrontMatter {
                    file: "rules/a.md".to_owned(),
                    source: front_matter::Error {
                        line: 2,
                        problem: front_matter::Problem::Tab,
                    },
                },
                "couldn't read the front matter of rules/a.md",
                true,
            ),
            (
                Error::SkillName {
                    skill: "a".to_owned(),
                    name: Some("b".to_owned()),
                },
                "skills/a/SKILL.md gives the name `b`; Agent Skills requires the name of its \
                 folder, `a`",
                false,
            ),
            (
                Error::SkillName {
                    skill: "a".to_owned(),
                    name: None,
                },
                "skills/a/SKILL.md has no `name` in its front matter; Agent Skills requires the \
                 name of its folder, `a`",
                false,
            ),
            (
                Error::SkillDescription("a".to_owned()),
                "skills/a/SKILL.md has no `description` in its front matter; Agent Skills \
                 requires one",
                false,
            ),
            (
                Error::ReadmeLink {
                    line: 3,
                    link: "../x.md".to_owned(),
                },
                "README.md:3: `../x.md` leads outside the copy, and sync-doctrina can't point it \
                 at GitHub: it leads above Doctrina's root, isn't UTF-8 once decoded, or isn't \
                 written once on its line as the link reads",
                false,
            ),
            (
                Error::WrongCommit {
                    recorded: "aaa".to_owned(),
                    checkout: "bbb".to_owned(),
                },
                "the checkout is at bbb, but catalog/doctrina/SOURCE records aaa; check out that \
                 commit to check the copy, or sync to copy the checkout",
                false,
            ),
            (
                Error::NotAFolder("catalog".to_owned()),
                "catalog isn't a folder; it may be a symbolic link. Replace it with a folder, then \
                 sync again",
                false,
            ),
            (
                Error::Read {
                    file: "catalog/doctrina".to_owned(),
                    source: io_error(),
                },
                "couldn't read catalog/doctrina",
                true,
            ),
            (
                Error::Write {
                    file: "catalog/doctrina".to_owned(),
                    source: io_error(),
                },
                "couldn't write catalog/doctrina",
                true,
            ),
            (
                Error::Index(Box::new(catalog::Error::Read {
                    file: "catalog/numbers.txt".to_owned(),
                    source: io_error(),
                })),
                "couldn't read catalog/numbers.txt",
                true,
            ),
            (
                Error::Index(Box::new(catalog::Error::NotAFile(
                    "src/catalog/index.rs".to_owned(),
                ))),
                "src/catalog/index.rs isn't a file; it may be a symbolic link, which the catalog \
                 never reads",
                false,
            ),
        ]);
    }
}
