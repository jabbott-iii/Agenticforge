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

//! The writer, which applies one change after the checks passed.
//!
//! Each file is written to a new temporary file in its folder, synced to the disk, and renamed
//! over the target, so a reader sees the old file or the new one, never half of one. Folders are
//! created one at a time, and each existing one is looked at again first. A file is removed after
//! each folder on its way, and the file itself, are looked at again; its folders stay.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::check::{Entry, edited, inspect, spliced};
use super::{Action, Change, Error, RelPath};

/// How many temporary names the writer tries for one file before it gives up. A name is taken
/// only by a run that was stopped before it could clean up, or by another run at the same time.
pub(crate) const TEMPORARY_NAMES: u32 = 16;

/// Applies `change` to the project at `root`. A block edit reads the shared file again, so the
/// block goes into the text the file holds now.
pub(crate) fn write(root: &Path, change: &Change) -> Result<(), Error> {
    match change {
        Change::CreateFile { path, content } | Change::ReplaceFile { path, content, .. } => {
            let folder = make_folders(root, path)?;
            replace(&folder, path, content.as_bytes())
        }
        Change::UpdateBlock { path, block } => {
            let folder = make_folders(root, path)?;
            let content = spliced(root, path, block)?;
            replace(&folder, path, content.as_bytes())
        }
        Change::RemoveFile { path, .. } => remove(root, path),
        Change::EditConfig { path, edits } => {
            let folder = make_folders(root, path)?;
            let content = edited(root, path, edits)?;
            replace(&folder, path, content.as_bytes())
        }
    }
}

/// Removes the file `path` names, and leaves its folders. The checks already refused a symbolic
/// link or a file on the way, and a file that is missing; looking again here leaves less time for
/// one to appear.
fn remove(root: &Path, path: &RelPath) -> Result<(), Error> {
    for folder in path.folders() {
        match inspect(&folder.to_path(root))
            .map_err(|source| Error::io(Action::Inspect, folder.as_str(), source))?
        {
            Entry::Folder => {}
            Entry::Missing => return Err(Error::Missing(path.clone())),
            Entry::SymbolicLink => return Err(Error::SymbolicLink(folder)),
            Entry::File | Entry::Other => return Err(Error::NotAFolder(folder)),
        }
    }
    let full = path.to_path(root);
    match inspect(&full).map_err(|source| Error::io(Action::Inspect, path.as_str(), source))? {
        Entry::File => {}
        Entry::Missing => return Err(Error::Missing(path.clone())),
        Entry::SymbolicLink => return Err(Error::SymbolicLink(path.clone())),
        Entry::Folder | Entry::Other => return Err(Error::NotAFile(path.clone())),
    }
    fs::remove_file(&full).map_err(|source| Error::io(Action::Remove, path.as_str(), source))
}

/// Creates each folder of `path` that is missing, from the root down, and returns the last one.
/// The checks already refused a symbolic link or a file in the way; looking again here leaves
/// less time for one to appear.
fn make_folders(root: &Path, path: &RelPath) -> Result<PathBuf, Error> {
    let mut current = root.to_path_buf();
    for folder in path.folders() {
        current = folder.to_path(root);
        match inspect(&current)
            .map_err(|source| Error::io(Action::Inspect, folder.as_str(), source))?
        {
            Entry::Folder => {}
            Entry::Missing => fs::create_dir(&current)
                .map_err(|source| Error::io(Action::CreateFolder, folder.as_str(), source))?,
            Entry::SymbolicLink => return Err(Error::SymbolicLink(folder)),
            Entry::File | Entry::Other => return Err(Error::NotAFolder(folder)),
        }
    }
    Ok(current)
}

/// Writes `content` to a new temporary file in `folder`, then renames it over the file `path`
/// names. If anything fails, the temporary file is removed and the target is left as it was.
fn replace(folder: &Path, path: &RelPath, content: &[u8]) -> Result<(), Error> {
    let (name, mut file) = create_temporary(folder, path)?;
    let temporary = folder.join(&name);
    let written = file.write_all(content).and_then(|()| file.sync_all());
    // Closed before the rename, which Windows may refuse for a file that is still open.
    drop(file);
    let result = written
        .map_err(|source| Error::io(Action::WriteTemporary, &path.sibling(&name), source))
        .and_then(|()| {
            fs::rename(&temporary, folder.join(path.file_name()))
                .map_err(|source| Error::io(Action::Replace, path.as_str(), source))
        });
    if result.is_err() {
        // Ignoring a failed removal is correct: the temporary file holds nothing the user needs,
        // and the error that got here says more than one about cleaning up.
        let _ = fs::remove_file(&temporary);
    }
    result
}

/// Creates the first free temporary name beside the file `path` names, such as
/// `.rust.md.agenticforge-0.tmp`, and returns the name and the open file.
///
/// `create_new` fails when anything already has the name, a symbolic link included, so the file
/// it opens is always a new one, never something planted there.
fn create_temporary(folder: &Path, path: &RelPath) -> Result<(String, File), Error> {
    for attempt in 0..TEMPORARY_NAMES {
        let name = temporary_name(path.file_name(), attempt);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(folder.join(&name))
        {
            Ok(file) => return Ok((name, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(source) => {
                return Err(Error::io(
                    Action::CreateTemporary,
                    &path.sibling(&name),
                    source,
                ));
            }
        }
    }
    Err(Error::TemporaryNamesTaken(path.clone()))
}

/// The temporary name for `file_name` on the given attempt.
pub(crate) fn temporary_name(file_name: &str, attempt: u32) -> String {
    format!(".{file_name}.agenticforge-{attempt}.tmp")
}

#[cfg(test)]
mod tests {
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

    #[test]
    fn writes_a_file_and_its_folders() {
        let project = TempProject::new();
        write(project.root(), &create("a/b/c.md", "text\n")).unwrap();
        assert_eq!(project.tree(), ["a/", "a/b/", "a/b/c.md: text\n"]);
    }

    #[test]
    fn replaces_a_file_with_its_new_content() {
        let project = TempProject::new();
        project.write("a/b.md", "old\n");
        write(project.root(), &create("a/b.md", "new\n")).unwrap();
        assert_eq!(project.tree(), ["a/", "a/b.md: new\n"]);
    }

    #[test]
    fn writes_the_bytes_it_is_given() {
        let project = TempProject::new();
        write(project.root(), &create("a.md", "one\r\ntwo\n\u{e9}")).unwrap();
        assert_eq!(
            fs::read(project.path("a.md")).unwrap(),
            b"one\r\ntwo\n\xc3\xa9"
        );
    }

    #[test]
    fn refuses_a_symbolic_link_that_appears_where_a_folder_goes() {
        let project = TempProject::new();
        let outside = TempProject::new();
        project.folder("a");
        project.link_folder("a/b", outside.root());
        let error = write(project.root(), &create("a/b/c.md", "text\n")).unwrap_err();
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == "a/b"),
            "{error:?}"
        );
        assert_eq!(outside.tree(), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_file_that_appears_where_a_folder_goes() {
        let project = TempProject::new();
        project.write("a", "");
        let error = write(project.root(), &create("a/b.md", "text\n")).unwrap_err();
        assert!(
            matches!(&error, Error::NotAFolder(path) if path.as_str() == "a"),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["a: "]);
    }

    #[test]
    fn edits_the_block_in_the_text_the_shared_file_holds_when_it_writes() {
        let project = TempProject::new();
        project.write("AGENTS.md", "# Changed after the checks\n");
        let change = Change::UpdateBlock {
            path: path("AGENTS.md"),
            block: "rules\n".to_owned(),
        };
        write(project.root(), &change).unwrap();
        assert_eq!(
            project.tree(),
            [
                "AGENTS.md: # Changed after the checks\n\n<!-- agenticforge:begin -->\nrules\n\
              <!-- agenticforge:end -->\n"
            ]
        );
    }

    #[test]
    fn refuses_a_link_or_a_folder_that_appears_at_a_shared_file() {
        let change = Change::UpdateBlock {
            path: path("a/AGENTS.md"),
            block: "rules\n".to_owned(),
        };
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("AGENTS.md", "theirs\n");
        project.folder("a");
        project.link_file("a/AGENTS.md", &outside.path("AGENTS.md"));
        let error = write(project.root(), &change).unwrap_err();
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == "a/AGENTS.md"),
            "{error:?}"
        );
        assert_eq!(outside.tree(), ["AGENTS.md: theirs\n"]);

        let project = TempProject::new();
        project.folder("a/AGENTS.md");
        let error = write(project.root(), &change).unwrap_err();
        assert!(
            matches!(&error, Error::NotAFile(path) if path.as_str() == "a/AGENTS.md"),
            "{error:?}"
        );
    }

    #[test]
    fn refuses_misplaced_markers_that_appear_after_the_checks() {
        let project = TempProject::new();
        project.write("AGENTS.md", "<!-- agenticforge:begin -->\n");
        let change = Change::UpdateBlock {
            path: path("AGENTS.md"),
            block: "rules\n".to_owned(),
        };
        let error = write(project.root(), &change).unwrap_err();
        assert!(
            matches!(&error, Error::Markers(path) if path.as_str() == "AGENTS.md"),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["AGENTS.md: <!-- agenticforge:begin -->\n"]);
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_shared_file_it_can_not_look_at() {
        let project = TempProject::new();
        project.folder("a");
        project.set_mode("a", 0o644);
        let change = Change::UpdateBlock {
            path: path("a/AGENTS.md"),
            block: "rules\n".to_owned(),
        };
        let error = write(project.root(), &change).unwrap_err();
        project.set_mode("a", 0o755);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::Inspect, path, source }
                    if path == "a/AGENTS.md" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
    }

    #[test]
    fn skips_a_temporary_name_that_is_taken() {
        let project = TempProject::new();
        project.write(".a.md.agenticforge-0.tmp", "planted\n");
        write(project.root(), &create("a.md", "text\n")).unwrap();
        assert_eq!(
            project.tree(),
            [".a.md.agenticforge-0.tmp: planted\n", "a.md: text\n"]
        );
    }

    #[test]
    fn never_writes_through_a_symbolic_link_at_a_temporary_name() {
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("secret.md", "secret\n");
        let target = outside.path("secret.md");
        project.link_file(".a.md.agenticforge-0.tmp", &target);
        // The link's line is compared with itself, because Windows may show an absolute target
        // in another form than the one it was created with.
        let mut expected = project.tree();
        expected.push("a.md: text\n".to_owned());
        write(project.root(), &create("a.md", "text\n")).unwrap();
        assert_eq!(fs::read_to_string(&target).unwrap(), "secret\n");
        assert_eq!(project.tree(), expected);
        assert_eq!(
            inspect(&project.path(".a.md.agenticforge-0.tmp")).unwrap(),
            Entry::SymbolicLink
        );
    }

    #[test]
    fn gives_up_when_every_temporary_name_is_taken() {
        let project = TempProject::new();
        for attempt in 0..TEMPORARY_NAMES {
            project.write(&temporary_name("a.md", attempt), "");
        }
        let before = project.tree();
        let error = write(project.root(), &create("a.md", "text\n")).unwrap_err();
        assert!(
            matches!(&error, Error::TemporaryNamesTaken(path) if path.as_str() == "a.md"),
            "{error:?}"
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn removes_the_temporary_file_when_the_rename_fails() {
        let project = TempProject::new();
        // A folder that isn't empty can't be replaced by a file, so the rename fails.
        project.write("a.md/kept", "kept\n");
        let error = replace(project.root(), &path("a.md"), b"text\n").unwrap_err();
        assert!(
            matches!(&error, Error::Io { action: Action::Replace, path, .. } if path == "a.md"),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["a.md/", "a.md/kept: kept\n"]);
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_folder_it_can_not_create() {
        let project = TempProject::new();
        project.folder("a");
        project.set_mode("a", 0o555);
        let error = write(project.root(), &create("a/b/c.md", "text\n")).unwrap_err();
        project.set_mode("a", 0o755);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::CreateFolder, path, source }
                    if path == "a/b" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["a/"]);
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_folder_it_can_not_look_into() {
        let project = TempProject::new();
        project.folder("a/b");
        project.set_mode("a", 0o644);
        let error = write(project.root(), &create("a/b/c.md", "text\n")).unwrap_err();
        project.set_mode("a", 0o755);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::Inspect, path, source }
                    if path == "a/b" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["a/", "a/b/"]);
    }

    fn remove_file(text: &'static str) -> Change {
        Change::RemoveFile {
            path: path(text),
            expected: crate::install::Expected::Anything,
        }
    }

    #[test]
    fn removes_a_file_and_leaves_its_folders() {
        let project = TempProject::new();
        project.write("a/b/c.md", "text\n");
        project.write("a/d.md", "kept\n");
        write(project.root(), &remove_file("a/b/c.md")).unwrap();
        assert_eq!(project.tree(), ["a/", "a/b/", "a/d.md: kept\n"]);
    }

    #[test]
    fn refuses_to_remove_through_a_symbolic_link_that_appears_where_a_folder_goes() {
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("c.md", "theirs\n");
        project.folder("a");
        project.link_folder("a/b", outside.root());
        let error = write(project.root(), &remove_file("a/b/c.md")).unwrap_err();
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == "a/b"),
            "{error:?}"
        );
        assert_eq!(outside.tree(), ["c.md: theirs\n"]);
    }

    #[test]
    fn refuses_to_remove_a_symbolic_link_that_appears_at_the_file() {
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("c.md", "theirs\n");
        project.folder("a");
        project.link_file("a/c.md", &outside.path("c.md"));
        let error = write(project.root(), &remove_file("a/c.md")).unwrap_err();
        assert!(
            matches!(&error, Error::SymbolicLink(path) if path.as_str() == "a/c.md"),
            "{error:?}"
        );
        assert_eq!(outside.tree(), ["c.md: theirs\n"]);
        assert_eq!(
            inspect(&project.path("a/c.md")).unwrap(),
            Entry::SymbolicLink
        );
    }

    #[test]
    fn refuses_to_remove_through_a_file_or_a_folder_that_appears_after_the_checks() {
        let project = TempProject::new();
        project.write("a", "");
        let error = write(project.root(), &remove_file("a/c.md")).unwrap_err();
        assert!(
            matches!(&error, Error::NotAFolder(path) if path.as_str() == "a"),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["a: "]);

        let project = TempProject::new();
        project.folder("a/c.md");
        let error = write(project.root(), &remove_file("a/c.md")).unwrap_err();
        assert!(
            matches!(&error, Error::NotAFile(path) if path.as_str() == "a/c.md"),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["a/", "a/c.md/"]);
    }

    #[test]
    fn reports_a_file_to_remove_that_is_gone_or_whose_folder_is_gone() {
        let project = TempProject::new();
        for (text, folders) in [("a/b/c.md", vec![]), ("a/c.md", vec!["a/"])] {
            if !folders.is_empty() {
                project.folder("a");
            }
            let error = write(project.root(), &remove_file(text)).unwrap_err();
            assert!(
                matches!(&error, Error::Missing(path) if path.as_str() == text),
                "{error:?}"
            );
            assert_eq!(project.tree(), folders);
        }
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_file_it_can_not_remove_and_keeps_it() {
        let project = TempProject::new();
        project.write("a/c.md", "text\n");
        project.set_mode("a", 0o555);
        let error = write(project.root(), &remove_file("a/c.md")).unwrap_err();
        project.set_mode("a", 0o755);
        assert!(
            matches!(
                &error,
                Error::Io { action: Action::Remove, path, source }
                    if path == "a/c.md" && source.kind() == io::ErrorKind::PermissionDenied
            ),
            "{error:?}"
        );
        assert_eq!(project.tree(), ["a/", "a/c.md: text\n"]);
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_folder_or_a_file_to_remove_that_it_can_not_look_at() {
        let project = TempProject::new();
        project.write("a/b/c.md", "text\n");
        project.set_mode("a", 0o644);
        let error = write(project.root(), &remove_file("a/b/c.md")).unwrap_err();
        let error_at_file = write(project.root(), &remove_file("a/c.md")).unwrap_err();
        project.set_mode("a", 0o755);
        for (error, at) in [(&error, "a/b"), (&error_at_file, "a/c.md")] {
            assert!(
                matches!(
                    error,
                    Error::Io { action: Action::Inspect, path, source }
                        if path == at && source.kind() == io::ErrorKind::PermissionDenied
                ),
                "{error:?}"
            );
        }
        assert_eq!(project.tree(), ["a/", "a/b/", "a/b/c.md: text\n"]);
    }
}
