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
//! A project's folders and files, for a tool that has to look at every one of them, as the
//! `secret-scan` tool of the `security-reviewer` agent does.
//!
//! A [`RelPath`](super::RelPath) holds only the characters that Agenticforge writes in a path, so
//! [`Project::list`] leaves out a name with a space, for example. A [`Folder`] gives every entry,
//! each under the name the operating system gives it. It still can't lead out of the project: it is
//! the project's root, or a folder that another `Folder` found in its own listing. So its path
//! holds only names that were found on the way down, none of which is `..` or a symbolic link.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;

use super::Project;
use super::check::{self, Entry};

/// A folder in a project, reached from its root without following a symbolic link.
#[derive(Clone, Debug)]
pub(crate) struct Folder {
    path: PathBuf,
}

/// A regular file in a project, reached from its root as a [`Folder`] is.
#[derive(Clone, Debug)]
pub(crate) struct RegularFile {
    path: PathBuf,
}

/// What is at a name in a [`Folder`].
#[derive(Clone, Debug)]
pub(crate) enum Item {
    /// A folder.
    Folder(Folder),
    /// A regular file.
    File(RegularFile),
    /// A symbolic link, or on Windows any link that redirects a path, such as a junction. It
    /// isn't followed, and nothing here opens it.
    SymbolicLink,
    /// Something else, such as a socket, a named pipe, or a device.
    Other,
}

/// An entry of a [`Folder`].
#[derive(Debug)]
pub(crate) struct Listed {
    /// Its name, as the operating system gives it, which may not be valid Unicode.
    pub(crate) name: OsString,
    /// What it is, or why it couldn't be looked at.
    pub(crate) item: io::Result<Item>,
}

impl Project {
    /// The project's root, to look through every folder and file under it. As for a write, the
    /// root itself isn't checked: the user chose it.
    pub(crate) fn folder(&self) -> Folder {
        Folder {
            path: self.root().to_path_buf(),
        }
    }
}

impl Folder {
    /// Every entry of the folder, sorted by name, or `None` when it has more than `most`. An
    /// entry that is gone by the time it is looked at is left out.
    ///
    /// # Errors
    ///
    /// Returns the error of listing the folder. An entry that can't be looked at doesn't stop the
    /// others: its [`Listed::item`] holds the error.
    pub(crate) fn items(&self, most: usize) -> io::Result<Option<Vec<Listed>>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.path)? {
            if names.len() == most {
                return Ok(None);
            }
            names.push(entry?.file_name());
        }
        names.sort_unstable();
        let items = names.into_iter().filter_map(|name| {
            let item = item_at(self.path.join(&name)).transpose()?;
            Some(Listed { name, item })
        });
        Ok(Some(items.collect()))
    }

    /// The entry named exactly `name`, in the same case, or `None` when the folder has none. The
    /// name is looked for in the folder's own listing, so one that means another place, such as
    /// `..`, is never found.
    ///
    /// # Errors
    ///
    /// Returns the error of listing the folder or of looking at the entry.
    pub(crate) fn child(&self, name: &OsStr) -> io::Result<Option<Item>> {
        for entry in fs::read_dir(&self.path)? {
            if entry?.file_name() == name {
                return item_at(self.path.join(name));
            }
        }
        Ok(None)
    }
}

impl RegularFile {
    /// Opens the file, to read it only.
    ///
    /// # Errors
    ///
    /// Returns the error of opening it.
    pub(crate) fn open(&self) -> io::Result<File> {
        File::open(&self.path)
    }
}

/// Looks at what is at `path`, without following a symbolic link. Returns `None` when nothing is
/// there.
fn item_at(path: PathBuf) -> io::Result<Option<Item>> {
    Ok(match check::inspect(&path)? {
        Entry::Missing => None,
        Entry::Folder => Some(Item::Folder(Folder { path })),
        Entry::File => Some(Item::File(RegularFile { path })),
        Entry::SymbolicLink => Some(Item::SymbolicLink),
        Entry::Other => Some(Item::Other),
    })
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;
    use crate::temp_project::TempProject;

    /// The project's root, as a [`Folder`].
    fn root(project: &TempProject) -> Folder {
        Project::new(project.root()).folder()
    }

    /// Each entry of `folder` as text: its name, then what it is.
    fn listing(folder: &Folder) -> Vec<String> {
        let items = folder.items(usize::MAX).unwrap().unwrap();
        items
            .into_iter()
            .map(|Listed { name, item }| {
                let kind = match item {
                    Ok(Item::Folder(_)) => "folder",
                    Ok(Item::File(_)) => "file",
                    Ok(Item::SymbolicLink) => "link",
                    Ok(Item::Other) => "other",
                    Err(_) => "error",
                };
                format!("{}: {kind}", name.display())
            })
            .collect()
    }

    /// The text of `file`.
    fn text(file: &RegularFile) -> String {
        let mut text = String::new();
        file.open().unwrap().read_to_string(&mut text).unwrap();
        text
    }

    #[test]
    fn tree_lists_every_entry_by_name_whatever_the_name_holds() {
        let project = TempProject::new();
        project.write("b c.txt", "");
        project.write("[id].ts", "");
        project.write("é.md", "");
        project.write(".env", "");
        project.folder("a");
        assert_eq!(
            listing(&root(&project)),
            [
                ".env: file",
                "[id].ts: file",
                "a: folder",
                "b c.txt: file",
                "é.md: file"
            ]
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn tree_lists_a_name_that_is_not_unicode() {
        use std::os::unix::ffi::OsStrExt;

        let project = TempProject::new();
        let name = OsStr::from_bytes(b"caf\xe9");
        fs::write(project.root().join(name), "latin\n").unwrap();
        let items = root(&project).items(usize::MAX).unwrap().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, name);
        let Ok(Some(Item::File(file))) = root(&project).child(name) else {
            panic!("no file of that name");
        };
        assert_eq!(text(&file), "latin\n");
    }

    #[test]
    fn tree_goes_down_to_a_file_one_name_at_a_time() {
        let project = TempProject::new();
        project.write("src/web app/main.rs", "fn main() {}\n");
        let mut folder = root(&project);
        for name in ["src", "web app"] {
            let Ok(Some(Item::Folder(next))) = folder.child(OsStr::new(name)) else {
                panic!("no folder {name}");
            };
            folder = next;
        }
        assert_eq!(listing(&folder), ["main.rs: file"]);
        let Ok(Some(Item::File(file))) = folder.child(OsStr::new("main.rs")) else {
            panic!("no file main.rs");
        };
        assert_eq!(text(&file), "fn main() {}\n");
    }

    #[test]
    fn tree_never_follows_a_symbolic_link() {
        let outside = TempProject::new();
        outside.write("secret.txt", "secret\n");
        let project = TempProject::new();
        project.link_folder("folder", outside.root());
        project.link_file("file", &outside.path("secret.txt"));
        project.link_file("nowhere", &outside.path("missing"));
        let root = root(&project);
        assert_eq!(
            listing(&root),
            ["file: link", "folder: link", "nowhere: link"]
        );
        for name in ["file", "folder", "nowhere"] {
            let item = root.child(OsStr::new(name)).unwrap();
            assert!(matches!(item, Some(Item::SymbolicLink)), "{name}: {item:?}");
        }
    }

    #[test]
    fn tree_finds_only_a_name_the_folder_lists() {
        let project = TempProject::new();
        project.write("src/main.rs", "");
        let root = root(&project);
        for name in ["..", ".", "", "src/main.rs", "SRC", "src ", "/", "missing"] {
            let item = root.child(OsStr::new(name)).unwrap();
            assert!(item.is_none(), "{name:?}: {item:?}");
        }
    }

    #[test]
    fn tree_gives_no_listing_of_a_folder_with_more_entries_than_asked_for() {
        let project = TempProject::new();
        for name in ["a", "b", "c"] {
            project.write(name, "");
        }
        assert!(root(&project).items(2).unwrap().is_none());
        assert_eq!(root(&project).items(3).unwrap().unwrap().len(), 3);
        project.folder("empty");
        let Ok(Some(Item::Folder(empty))) = root(&project).child(OsStr::new("empty")) else {
            panic!("no folder");
        };
        assert_eq!(empty.items(0).unwrap().unwrap().len(), 0);
    }

    #[test]
    fn tree_leaves_out_an_entry_that_is_gone_when_it_is_looked_at() {
        let project = TempProject::new();
        assert!(item_at(project.path("gone")).unwrap().is_none());
    }

    #[test]
    fn tree_reports_a_folder_or_a_file_that_cannot_be_read() {
        let project = TempProject::new();
        let missing = Project::new(project.path("missing")).folder();
        assert_eq!(
            missing.items(1).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(
            missing.child(OsStr::new("a")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        let gone = RegularFile {
            path: project.path("gone"),
        };
        assert_eq!(gone.open().unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    #[cfg(unix)]
    #[test]
    fn tree_lists_what_it_cannot_look_at_with_its_error() {
        let project = TempProject::new();
        project.write("locked/a.txt", "");
        // Without the permission to search the folder, its names can be read, but not what is at
        // each one.
        project.set_mode("locked", 0o444);
        let Ok(Some(Item::Folder(locked))) = root(&project).child(OsStr::new("locked")) else {
            panic!("no folder");
        };
        let listed = listing(&locked);
        let child = locked.child(OsStr::new("a.txt")).map(|_| ());
        project.set_mode("locked", 0o755);
        assert_eq!(listed, ["a.txt: error"]);
        assert_eq!(child.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    }

    #[cfg(unix)]
    #[test]
    fn tree_lists_a_socket_as_something_else() {
        let project = TempProject::new();
        let _socket = std::os::unix::net::UnixListener::bind(project.path("socket")).unwrap();
        assert_eq!(listing(&root(&project)), ["socket: other"]);
    }
}
