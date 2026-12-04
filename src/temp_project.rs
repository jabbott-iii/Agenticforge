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

//! Temporary projects for tests: a fresh folder under the system's temporary folder for each
//! test, removed when the test ends ("First-party test tools" in `docs/04-quality.md`).
//!
//! Hostile projects, with symbolic links in them, are built here while a test runs, because a
//! symbolic link checked into Git becomes a plain file on a Windows checkout.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// How many names [`TempProject::new`] tries before it gives up.
const ATTEMPTS: u32 = 1000;

/// A folder that exists for one test. Dropping it removes the folder and everything in it,
/// without following the symbolic links inside it.
pub(crate) struct TempProject {
    root: PathBuf,
}

impl TempProject {
    /// Creates a new, empty folder, named after this process and a counter, so tests that run at
    /// the same time, in this process or another, never share one.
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
            let root = base.join(format!("agenticforge-test-{}-{number}", std::process::id()));
            match fs::create_dir(&root) {
                Ok(()) => return Self { root },
                // Left by an earlier run whose process had the same ID; try the next number.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("couldn't create {}: {error}", root.display()),
            }
        }
        panic!(
            "every temporary project name in {} is taken",
            base.display()
        );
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

    /// Creates the folder `relative` and the folders above it.
    pub(crate) fn folder(&self, relative: &str) {
        fs::create_dir_all(self.path(relative)).unwrap();
    }

    /// Creates a symbolic link at `relative` to the folder `target`.
    pub(crate) fn link_folder(&self, relative: &str, target: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, self.path(relative)).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_dir(target, self.path(relative)).unwrap();
    }

    /// Creates a symbolic link at `relative` to the file `target`, which need not exist.
    pub(crate) fn link_file(&self, relative: &str, target: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(target, self.path(relative)).unwrap();
        #[cfg(windows)]
        std::os::windows::fs::symlink_file(target, self.path(relative)).unwrap();
    }

    /// Sets the Unix permissions of `relative`, such as `0o555` for a read-only folder.
    #[cfg(unix)]
    pub(crate) fn set_mode(&self, relative: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(self.path(relative), fs::Permissions::from_mode(mode)).unwrap();
    }

    /// Everything in the project, sorted, one line each: `name/` for a folder, `name: content`
    /// for a file, `name -> target` for a symbolic link, which isn't followed, and
    /// `name (neither a file nor a folder)` for anything else, such as a socket.
    pub(crate) fn tree(&self) -> Vec<String> {
        let mut lines = Vec::new();
        list(&self.root, "", &mut lines);
        lines.sort();
        lines
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        // Ignoring a failure is correct: a folder left in the temporary folder doesn't change any
        // test's result, and panicking in `drop` would hide the test's own failure.
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Adds a line for each entry in `folder`, and in the folders inside it, to `lines`.
fn list(folder: &Path, prefix: &str, lines: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let path = entry.path();
        let kind = fs::symlink_metadata(&path).unwrap().file_type();
        if kind.is_symlink() {
            let target = fs::read_link(&path).unwrap();
            lines.push(format!("{relative} -> {}", target.display()));
        } else if kind.is_dir() {
            lines.push(format!("{relative}/"));
            list(&path, &relative, lines);
        } else if kind.is_file() {
            let content = fs::read(&path).unwrap();
            lines.push(format!("{relative}: {}", String::from_utf8_lossy(&content)));
        } else {
            lines.push(format!("{relative} (neither a file nor a folder)"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_project_gives_each_test_its_own_empty_folder() {
        let first = TempProject::new();
        let second = TempProject::new();
        assert_ne!(first.root(), second.root());
        assert_eq!(first.tree(), Vec::<String>::new());
    }

    #[test]
    fn temp_project_is_removed_when_dropped() {
        let project = TempProject::new();
        project.write("a/b.md", "text\n");
        let root = project.root().to_path_buf();
        drop(project);
        assert!(!root.exists());
    }

    #[test]
    fn temp_project_removal_leaves_link_targets_alone() {
        let outside = TempProject::new();
        outside.write("kept.md", "kept\n");
        let project = TempProject::new();
        project.link_folder("folder", outside.root());
        project.link_file("file", &outside.path("kept.md"));
        drop(project);
        assert_eq!(outside.tree(), ["kept.md: kept\n"]);
    }

    #[test]
    fn temp_project_tree_lists_folders_files_and_links() {
        let project = TempProject::new();
        project.write("b/c.md", "text\n");
        project.folder("a");
        project.link_file("d", Path::new("nowhere"));
        assert_eq!(
            project.tree(),
            ["a/", "b/", "b/c.md: text\n", "d -> nowhere"]
        );
    }
}
