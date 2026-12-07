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

//! Helpers for the integration tests: temporary projects copied from the fixture projects in
//! `tests/fixtures/projects/`, and snapshots in `tests/snapshots/` ("First-party test tools" in
//! `docs/04-quality.md`).
//!
//! The library's `TempProject` is compiled only for the library's own tests, so the integration
//! tests have this one, which copies a fixture instead of building hostile links.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// How many names [`TempProject::new`] tries before it gives up.
const ATTEMPTS: u32 = 1000;

/// A folder that exists for one test. Dropping it removes the folder and everything in it.
pub(crate) struct TempProject {
    root: PathBuf,
}

impl TempProject {
    /// Creates a new, empty folder, named after this process and a counter, so tests that run at
    /// the same time, in this process or another, never share one. Its name differs from the
    /// library's `TempProject` folders, so the two never meet either.
    ///
    /// # Panics
    ///
    /// Panics when the folder can't be created.
    pub(crate) fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let base = std::env::temp_dir();
        for _ in 0..ATTEMPTS {
            // Relaxed is enough: each call only needs a number no other call gets, which
            // `fetch_add` gives in any ordering.
            let number = NEXT.fetch_add(1, Ordering::Relaxed);
            let root = base.join(format!(
                "agenticforge-cli-test-{}-{number}",
                std::process::id()
            ));
            match fs::create_dir(&root) {
                Ok(()) => return Self { root },
                // Left by an earlier run whose process had the same ID; try the next number.
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => panic!("couldn't create {}: {error}", root.display()),
            }
        }
        panic!(
            "every temporary project name in {} is taken",
            base.display()
        );
    }

    /// Creates a new folder holding a copy of the fixture project `tests/fixtures/projects/<name>`.
    ///
    /// # Panics
    ///
    /// Panics when the fixture can't be read or copied, or holds anything but files and folders.
    pub(crate) fn from_fixture(name: &str) -> Self {
        let project = Self::new();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/projects")
            .join(name);
        copy(&fixture, &project.root);
        project
    }

    /// The project's root.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// The path to `relative`, whose parts are separated by `/`.
    pub(crate) fn path(&self, relative: &str) -> PathBuf {
        let mut path = self.root.clone();
        path.extend(relative.split('/'));
        path
    }

    /// Writes `content` to the file `relative`, creating its folders first.
    pub(crate) fn write(&self, relative: &str, content: &str) {
        let path = self.path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }

    /// The text of the file `relative`.
    pub(crate) fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).unwrap()
    }

    /// Every file in the project, with its parts separated by `/`, sorted. Folders aren't listed,
    /// and a test fails on anything that is neither a file nor a folder.
    pub(crate) fn files(&self) -> Vec<String> {
        let mut files = Vec::new();
        list(&self.root, "", &mut files);
        files.sort();
        files
    }

    /// Every file in the project, sorted, each with its text.
    pub(crate) fn contents(&self) -> Vec<(String, String)> {
        self.files()
            .into_iter()
            .map(|file| {
                let text = self.read(&file);
                (file, text)
            })
            .collect()
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        // Ignoring a failure is correct: a folder left in the temporary folder doesn't change any
        // test's result, and panicking in `drop` would hide the test's own failure.
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Copies the files and folders in `from` into the folder `to`.
fn copy(from: &Path, to: &Path) {
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let kind = fs::symlink_metadata(entry.path()).unwrap().file_type();
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            fs::create_dir(&target).unwrap();
            copy(&entry.path(), &target);
        } else {
            assert!(kind.is_file(), "{} isn't a file", entry.path().display());
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Adds the path of each file in `folder`, and in the folders inside it, to `files`.
fn list(folder: &Path, prefix: &str, files: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let kind = fs::symlink_metadata(entry.path()).unwrap().file_type();
        if kind.is_dir() {
            list(&entry.path(), &relative, files);
        } else {
            assert!(kind.is_file(), "{relative} isn't a file");
            files.push(relative);
        }
    }
}

/// Checks that `actual` is the text of the snapshot `tests/snapshots/<name>`.
///
/// When it isn't, or the snapshot doesn't exist yet, this writes `actual` to
/// `tests/snapshots/<name>.new` and fails. Read the difference between the two files before you
/// replace the snapshot with the new file, as `.claude/rules/testing.md` requires; nothing
/// replaces it automatically. A passing test removes a `.new` file left by an earlier run.
///
/// # Panics
///
/// Panics when `actual` differs from the snapshot, or a file can't be read or written.
pub(crate) fn assert_snapshot(name: &str, actual: &str) {
    let snapshots = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots");
    if let Err(message) = compare(&snapshots, name, actual) {
        panic!("{message}");
    }
}

/// Compares `actual` with the snapshot `<folder>/<name>`, as [`assert_snapshot`] describes, and
/// returns the message to fail with.
///
/// # Panics
///
/// Panics when the folder or the `.new` file can't be written.
fn compare(folder: &Path, name: &str, actual: &str) -> Result<(), String> {
    let stored = folder.join(name);
    let new = folder.join(format!("{name}.new"));
    let expected = match fs::read_to_string(&stored) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(format!("couldn't read {}: {error}", stored.display())),
    };
    if expected.as_deref() == Some(actual) {
        return match fs::remove_file(&new) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                Err(format!("couldn't remove {}: {error}", new.display()))
            }
            _ => Ok(()),
        };
    }
    fs::create_dir_all(folder).unwrap();
    fs::write(&new, actual).unwrap();
    Err(if expected.is_some() {
        format!(
            "the output differs from the snapshot {}; the new output is in {}. Read the \
             difference, and replace the snapshot with it only if the change is intended",
            stored.display(),
            new.display()
        )
    } else {
        format!(
            "the snapshot {} doesn't exist; the output is in {}. Read it, and rename it to the \
             snapshot only if it is right",
            stored.display(),
            new.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_passes_when_the_output_matches_and_removes_an_old_new_file() {
        let folder = TempProject::new();
        folder.write("out.txt", "text\n");
        folder.write("out.txt.new", "old\n");
        assert_eq!(compare(folder.root(), "out.txt", "text\n"), Ok(()));
        assert_eq!(folder.files(), ["out.txt"]);
        assert_eq!(compare(folder.root(), "out.txt", "text\n"), Ok(()));
    }

    #[test]
    fn snapshot_fails_and_writes_the_new_output_beside_a_different_one() {
        let folder = TempProject::new();
        folder.write("out.txt", "text\n");
        let stored = folder.path("out.txt");
        let new = folder.path("out.txt.new");
        assert_eq!(
            compare(folder.root(), "out.txt", "other\n"),
            Err(format!(
                "the output differs from the snapshot {}; the new output is in {}. Read the \
                 difference, and replace the snapshot with it only if the change is intended",
                stored.display(),
                new.display()
            ))
        );
        assert_eq!(
            folder.contents(),
            [
                ("out.txt".to_owned(), "text\n".to_owned()),
                ("out.txt.new".to_owned(), "other\n".to_owned()),
            ]
        );
    }

    #[test]
    fn snapshot_fails_and_writes_the_output_when_there_is_no_snapshot() {
        let folder = TempProject::new();
        let snapshots = folder.path("snapshots");
        assert_eq!(
            compare(&snapshots, "out.txt", "text\n"),
            Err(format!(
                "the snapshot {} doesn't exist; the output is in {}. Read it, and rename it to \
                 the snapshot only if it is right",
                folder.path("snapshots/out.txt").display(),
                folder.path("snapshots/out.txt.new").display()
            ))
        );
        assert_eq!(
            folder.contents(),
            [("snapshots/out.txt.new".to_owned(), "text\n".to_owned())]
        );
    }

    #[test]
    fn snapshot_fails_when_the_snapshot_cannot_be_read() {
        let folder = TempProject::new();
        fs::create_dir(folder.path("out.txt")).unwrap();
        let message = compare(folder.root(), "out.txt", "text\n").unwrap_err();
        let start = format!("couldn't read {}: ", folder.path("out.txt").display());
        assert!(message.starts_with(&start), "{message}");
        assert_eq!(folder.files(), Vec::<String>::new());
    }

    #[test]
    fn snapshot_fails_when_an_old_new_file_cannot_be_removed() {
        let folder = TempProject::new();
        folder.write("out.txt", "text\n");
        fs::create_dir(folder.path("out.txt.new")).unwrap();
        let message = compare(folder.root(), "out.txt", "text\n").unwrap_err();
        let start = format!("couldn't remove {}: ", folder.path("out.txt.new").display());
        assert!(message.starts_with(&start), "{message}");
    }
}
