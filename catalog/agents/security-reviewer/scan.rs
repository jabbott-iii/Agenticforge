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
//! The walk of `secret-scan`: which files it searches, and what it leaves out.
//!
//! [`scan`] goes through a folder level by level, each folder's files first. So when a project is
//! too large for one call, what it did search is what is nearest the project's root, such as
//! `.env` and the configuration files. It reads only through `install`'s
//! [`Folder`], which never follows a symbolic link and can't lead out of the project.
//!
//! Whatever isn't searched is in the [`Report`] with its [`Reason`], so an agent never takes a
//! file that was left out for a clean one.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsStr;
use std::io::{self, Read};

use super::credentials::{self, Credential};
use crate::install::{Folder, Item, Listed, RegularFile};

/// The name [`scan`] gives the folder it starts from when that is the project's root.
pub(super) const ROOT: &str = ".";

/// The folders that a search leaves out unless it starts from one, by name: Git's own data, and
/// the packages and build output that npm, Cargo, and Python's `venv` put in a project. They hold
/// other people's files or copies of the project's, often more of them than all the rest.
pub(super) const TOOL_FOLDERS: [&str; 4] = [".git", ".venv", "node_modules", "target"];

/// How many bytes from the start of a file have to be free of zero bytes for it to be text. Git
/// tells a binary file the same way.
const TEXT_START: u64 = 8000;

/// How many credentials of one file the report gives. It counts the others.
const MAX_PER_FILE: usize = 10;

/// How many files with credentials the report gives. It counts the others.
const MAX_FILES: usize = 20;

/// How many names the report gives for each reason that something wasn't searched. It counts the
/// others.
const MAX_NAMES: usize = 10;

/// The most that one search looks at, so that a client gets its answer in seconds whatever the
/// project's size.
#[derive(Debug)]
pub(super) struct Limits {
    /// How many entries of folders. One folder with more than that isn't searched.
    pub(super) entries: usize,
    /// How many bytes of one file. A longer file isn't searched.
    pub(super) file: u64,
    /// How many bytes of all the files together.
    pub(super) total: usize,
}

/// What a search found, and what it left out.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Report {
    /// How many files it searched.
    pub(super) searched: usize,
    /// How many of them have a credential.
    pub(super) files: usize,
    /// How many credentials they have together.
    pub(super) credentials: usize,
    /// The first [`MAX_FILES`] files with a credential, in the order they were searched.
    pub(super) found: Vec<Found>,
    /// What wasn't searched, and why.
    pub(super) left_out: BTreeMap<Reason, Names>,
    /// The folders that weren't searched, or not in full, because the search reached one of its
    /// [`Limits`] first.
    pub(super) unfinished: Names,
}

/// A file with a credential.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Found {
    /// The file's path in the project.
    pub(super) path: String,
    /// Its first [`MAX_PER_FILE`] credentials, each with the number of the line it starts on.
    pub(super) credentials: Vec<(usize, Credential)>,
    /// How many more it has.
    pub(super) more: usize,
}

/// Why a file or a folder wasn't searched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Reason {
    /// It is one of the [`TOOL_FOLDERS`].
    ToolFolder,
    /// It is a symbolic link.
    SymbolicLink,
    /// It is a file that isn't text.
    Binary,
    /// It is a file longer than [`Limits::file`].
    TooLong,
    /// It is a folder with more entries than [`Limits::entries`].
    TooManyEntries,
    /// It is neither a file nor a folder.
    Other,
    /// It couldn't be read.
    Unreadable(io::ErrorKind),
}

/// Paths in the project: the first [`MAX_NAMES`], and how many there are.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Names {
    /// The first of them.
    pub(super) first: Vec<String>,
    /// How many more there are.
    pub(super) more: usize,
}

impl From<io::Error> for Reason {
    fn from(error: io::Error) -> Self {
        Self::Unreadable(error.kind())
    }
}

impl Names {
    /// Adds `path`.
    fn add(&mut self, path: String) {
        if self.first.len() < MAX_NAMES {
            self.first.push(path);
        } else {
            self.more += 1;
        }
    }
}

/// Searches `item`, which is at `path` in the project: a file, or a folder and everything under
/// it.
pub(super) fn scan(path: &str, item: Item, limits: &Limits) -> Report {
    let mut scan = Scan {
        limits,
        report: Report::default(),
        folders: VecDeque::new(),
        entries: 0,
        bytes: 0,
    };
    scan.look_at(path.to_owned(), item);
    while let Some((path, folder)) = scan.folders.pop_front() {
        if scan.entries >= limits.entries || scan.bytes >= limits.total {
            scan.report.unfinished.add(path);
        } else if let Err(reason) = scan.search_folder(&path, &folder) {
            scan.leave_out(reason, path);
        }
    }
    scan.report
}

/// A search on its way.
struct Scan<'a> {
    limits: &'a Limits,
    report: Report,
    /// The folders to search next, in order, each with its path.
    folders: VecDeque<(String, Folder)>,
    /// How many entries of folders it has looked at.
    entries: usize,
    /// How many bytes it has searched.
    bytes: usize,
}

impl Scan<'_> {
    /// Searches the files in `folder`, which is at `path`, and puts the folders in it at the end
    /// of the list.
    fn search_folder(&mut self, path: &str, folder: &Folder) -> Result<(), Reason> {
        let items = folder
            .items(self.limits.entries)?
            .ok_or(Reason::TooManyEntries)?;
        self.entries += items.len();
        let (folders, files): (Vec<Listed>, Vec<Listed>) = items
            .into_iter()
            .partition(|listed| matches!(listed.item, Ok(Item::Folder(_))));
        for Listed { name, item } in files.into_iter().chain(folders) {
            if self.bytes >= self.limits.total {
                self.report.unfinished.add(path.to_owned());
                break;
            }
            let path = join(path, &name);
            match item {
                Ok(Item::Folder(_)) if TOOL_FOLDERS.iter().any(|folder| name == *folder) => {
                    self.leave_out(Reason::ToolFolder, path);
                }
                Ok(item) => self.look_at(path, item),
                Err(error) => self.leave_out(error.into(), path),
            }
        }
        Ok(())
    }

    /// Searches `item`, which is at `path`, when it is a file, and puts it at the end of the list
    /// when it is a folder.
    fn look_at(&mut self, path: String, item: Item) {
        match item {
            Item::Folder(folder) => self.folders.push_back((path, folder)),
            Item::File(file) => match read(&file, self.limits.file) {
                Ok(text) => self.search(path, &text),
                Err(reason) => self.leave_out(reason, path),
            },
            Item::SymbolicLink => self.leave_out(Reason::SymbolicLink, path),
            Item::Other => self.leave_out(Reason::Other, path),
        }
    }

    /// Searches `text`, which the file at `path` holds.
    fn search(&mut self, path: String, text: &[u8]) {
        self.report.searched += 1;
        self.bytes += text.len();
        let mut found = credentials::find(text);
        let credentials: Vec<_> = found
            .by_ref()
            .take(MAX_PER_FILE)
            .map(|credential| (line_at(text, credential.span.start), credential))
            .collect();
        if credentials.is_empty() {
            return;
        }
        let more = found.count();
        self.report.files += 1;
        self.report.credentials += credentials.len() + more;
        if self.report.found.len() < MAX_FILES {
            self.report.found.push(Found {
                path,
                credentials,
                more,
            });
        }
    }

    /// Adds what is at `path` to what wasn't searched for `reason`.
    fn leave_out(&mut self, reason: Reason, path: String) {
        self.report.left_out.entry(reason).or_default().add(path);
    }
}

/// The path of the entry `name` in the folder at `path`. A character of the name that isn't
/// Unicode becomes U+FFFD.
pub(super) fn join(path: &str, name: &OsStr) -> String {
    if path == ROOT {
        name.display().to_string()
    } else {
        format!("{path}/{}", name.display())
    }
}

/// The number of the line that the byte at `at` in `text` is on, from 1.
fn line_at(text: &[u8], at: usize) -> usize {
    1 + text.iter().take(at).filter(|byte| **byte == b'\n').count()
}

/// The text of `file`, when it is text of at most `most` bytes.
fn read(file: &RegularFile, most: u64) -> Result<Vec<u8>, Reason> {
    let file = file.open()?;
    let length = file.metadata()?.len();
    read_text(file, length, most)
}

/// The text that `reader` gives, when it is text of at most `most` bytes. `length` is how long it
/// says it is, so that a longer one isn't read at all. UTF-16 text that starts with a byte order
/// mark, which Windows PowerShell writes, becomes UTF-8.
fn read_text(mut reader: impl Read, length: u64, most: u64) -> Result<Vec<u8>, Reason> {
    let mut bytes = Vec::new();
    reader.by_ref().take(TEXT_START).read_to_end(&mut bytes)?;
    let unit: Option<fn([u8; 2]) -> u16> = match bytes.as_slice() {
        [0xff, 0xfe, ..] => Some(u16::from_le_bytes),
        [0xfe, 0xff, ..] => Some(u16::from_be_bytes),
        start if start.contains(&0) => return Err(Reason::Binary),
        _ => None,
    };
    if length <= most {
        // One byte more than the most shows a file that is longer than it said.
        let left = most.saturating_add(1).saturating_sub(TEXT_START);
        reader.take(left).read_to_end(&mut bytes)?;
    }
    if length > most || u64::try_from(bytes.len()).unwrap_or(u64::MAX) > most {
        return Err(Reason::TooLong);
    }
    Ok(match unit {
        Some(unit) => utf16(&bytes, unit).into_bytes(),
        None => bytes,
    })
}

/// The text of `bytes`, which are UTF-16 in the byte order that `unit` reads. What isn't a
/// character becomes U+FFFD.
fn utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> String {
    let units = bytes.as_chunks::<2>().0.iter().map(|pair| unit(*pair));
    char::decode_utf16(units)
        .map(|character| character.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::credentials::samples::{github, private_key};
    use super::*;
    use crate::install::Project;
    use crate::temp_project::TempProject;

    /// Limits that no test reaches by accident.
    const ROOMY: Limits = Limits {
        entries: 100,
        file: 100_000,
        total: 1_000_000,
    };

    /// What a search of the whole `project` finds within `limits`.
    fn scan_within(project: &TempProject, limits: &Limits) -> Report {
        let root = Item::Folder(Project::new(project.root()).folder());
        scan(ROOT, root, limits)
    }

    /// What a search of the whole `project` finds.
    fn scan_all(project: &TempProject) -> Report {
        scan_within(project, &ROOMY)
    }

    /// Each credential in `report` as `path:line: kind, masked`.
    fn found(report: &Report) -> Vec<String> {
        report
            .found
            .iter()
            .flat_map(|file| {
                file.credentials
                    .iter()
                    .map(|(line, credential)| format!("{}:{line}: {credential}", file.path))
            })
            .collect()
    }

    /// `paths` as [`Names`] with no more than those.
    fn names<const N: usize>(paths: [&str; N]) -> Names {
        Names {
            first: paths.map(str::to_owned).to_vec(),
            more: 0,
        }
    }

    #[test]
    fn scan_gives_the_file_and_the_line_of_each_credential() {
        let project = TempProject::new();
        project.write(".env", &format!("A=1\nTOKEN={}\n", github(1)));
        project.write("src/main.rs", "fn main() {}\n");
        project.write(
            "src/web app/keys.js",
            &format!("{}\n\nkey('{}');", github(2), github(3)),
        );
        let report = scan_all(&project);
        assert_eq!(
            found(&report),
            [
                ".env:2: GitHub token, ghp_[REDACTED]",
                "src/web app/keys.js:1: GitHub token, ghp_[REDACTED]",
                "src/web app/keys.js:3: GitHub token, ghp_[REDACTED]",
            ]
        );
        assert_eq!(
            (report.searched, report.files, report.credentials),
            (3, 2, 3)
        );
        assert_eq!(report.left_out, BTreeMap::new());
        assert_eq!(report.unfinished, Names::default());
    }

    #[test]
    fn scan_finds_nothing_in_an_empty_project() {
        assert_eq!(scan_all(&TempProject::new()), Report::default());
    }

    #[test]
    fn scan_goes_level_by_level_with_the_files_of_a_folder_first() {
        let project = TempProject::new();
        for path in ["a/a/a.txt", "a/b.txt", "b/a.txt", "c.txt"] {
            project.write(path, &github(1));
        }
        assert_eq!(
            found(&scan_all(&project)),
            ["c.txt", "a/b.txt", "b/a.txt", "a/a/a.txt"]
                .map(|path| format!("{path}:1: GitHub token, ghp_[REDACTED]"))
        );
    }

    #[test]
    fn scan_searches_one_file_or_one_folder() {
        let project = TempProject::new();
        project.write("a/one.txt", &github(1));
        project.write("a/two.txt", &github(2));
        let root = Project::new(project.root()).folder();
        let Ok(Some(Item::Folder(folder))) = root.child(OsStr::new("a")) else {
            panic!("no folder");
        };
        let Ok(Some(file)) = folder.child(OsStr::new("two.txt")) else {
            panic!("no file");
        };
        let report = scan("a/two.txt", file, &ROOMY);
        assert_eq!(
            found(&report),
            ["a/two.txt:1: GitHub token, ghp_[REDACTED]"]
        );
        assert_eq!(report.searched, 1);
        let report = scan("a", Item::Folder(folder), &ROOMY);
        assert_eq!(
            found(&report),
            ["a/one.txt", "a/two.txt"]
                .map(|path| format!("{path}:1: GitHub token, ghp_[REDACTED]"))
        );
    }

    #[test]
    fn scan_leaves_out_the_folders_that_tools_fill_and_says_so() {
        let project = TempProject::new();
        for folder in [
            ".git",
            ".venv",
            "node_modules",
            "target",
            "web/node_modules",
        ] {
            project.write(&format!("{folder}/config"), &github(1));
        }
        // Only the whole name counts, and only of a folder.
        project.write("target.txt", "");
        project.write("targets/a.txt", "");
        project.write("web/target", "");
        let report = scan_all(&project);
        assert_eq!(found(&report), [""; 0]);
        assert_eq!(report.searched, 3);
        assert_eq!(
            report.left_out,
            BTreeMap::from([(
                Reason::ToolFolder,
                names([
                    ".git",
                    ".venv",
                    "node_modules",
                    "target",
                    "web/node_modules"
                ])
            )])
        );
    }

    #[test]
    fn scan_searches_a_folder_that_a_tool_fills_when_it_starts_there() {
        let project = TempProject::new();
        project.write("target/a.txt", &github(1));
        project.write("target/target/b.txt", &github(2));
        let root = Project::new(project.root()).folder();
        let Ok(Some(target)) = root.child(OsStr::new("target")) else {
            panic!("no folder");
        };
        let report = scan("target", target, &ROOMY);
        assert_eq!(
            found(&report),
            ["target/a.txt:1: GitHub token, ghp_[REDACTED]"]
        );
        assert_eq!(
            report.left_out,
            BTreeMap::from([(Reason::ToolFolder, names(["target/target"]))])
        );
    }

    #[test]
    fn scan_never_follows_a_symbolic_link_and_says_so() {
        let outside = TempProject::new();
        outside.write("secret.txt", &github(1));
        let project = TempProject::new();
        project.link_folder("folder", outside.root());
        project.link_file("file.txt", &outside.path("secret.txt"));
        let report = scan_all(&project);
        assert_eq!(report.searched, 0);
        assert_eq!(found(&report), [""; 0]);
        assert_eq!(
            report.left_out,
            BTreeMap::from([(Reason::SymbolicLink, names(["file.txt", "folder"]))])
        );
    }

    #[cfg(unix)]
    #[test]
    fn scan_leaves_out_what_it_cannot_read_and_what_is_no_file_and_says_so() {
        let project = TempProject::new();
        let _socket = std::os::unix::net::UnixListener::bind(project.path("socket")).unwrap();
        project.write("file.txt", &github(1));
        project.set_mode("file.txt", 0o000);
        project.write("folder/a.txt", &github(2));
        project.set_mode("folder", 0o000);
        // Its names can be read, but not what is at each one.
        project.write("names/b.txt", &github(3));
        project.set_mode("names", 0o444);
        let report = scan_all(&project);
        project.set_mode("folder", 0o755);
        project.set_mode("names", 0o755);
        assert_eq!(report.searched, 0);
        assert_eq!(
            report.left_out,
            BTreeMap::from([
                (Reason::Other, names(["socket"])),
                (
                    Reason::Unreadable(io::ErrorKind::PermissionDenied),
                    names(["file.txt", "folder", "names/b.txt"])
                ),
            ])
        );
    }

    #[test]
    fn scan_leaves_out_a_binary_file_and_one_that_is_too_long_and_says_so() {
        let project = TempProject::new();
        project.write("image.png", &format!("PNG\0{}", github(1)));
        project.write("long.txt", &format!("{:100}", github(2)));
        project.write("longer.txt", &format!("{:101}", github(3)));
        let report = scan_within(&project, &Limits { file: 100, ..ROOMY });
        assert_eq!(found(&report), ["long.txt:1: GitHub token, ghp_[REDACTED]"]);
        assert_eq!(report.searched, 1);
        assert_eq!(
            report.left_out,
            BTreeMap::from([
                (Reason::Binary, names(["image.png"])),
                (Reason::TooLong, names(["longer.txt"])),
            ])
        );
    }

    #[test]
    fn scan_leaves_out_a_folder_with_too_many_entries_and_goes_on() {
        let project = TempProject::new();
        for name in ["a", "b", "c", "d"] {
            project.write(&format!("many/{name}.txt"), &github(1));
        }
        project.write("one/a.txt", &github(2));
        // The two folders are the first two entries it looks at. The four files of `many` are one
        // too many for a folder, and the file of `one` is the third entry.
        let report = scan_within(
            &project,
            &Limits {
                entries: 3,
                ..ROOMY
            },
        );
        assert_eq!(
            report.left_out,
            BTreeMap::from([(Reason::TooManyEntries, names(["many"]))])
        );
        assert_eq!(report.searched, 1);
        assert_eq!(
            found(&report),
            ["one/a.txt:1: GitHub token, ghp_[REDACTED]"]
        );
        assert_eq!(report.unfinished, Names::default());
    }

    #[test]
    fn scan_stops_at_the_most_entries_and_names_the_folders_that_are_left() {
        let project = TempProject::new();
        for folder in ["a", "b", "c"] {
            project.write(&format!("{folder}/one.txt"), &github(1));
            project.write(&format!("{folder}/two.txt"), "");
        }
        // Three folders, then the two files of `a`, are the five entries.
        let report = scan_within(
            &project,
            &Limits {
                entries: 5,
                ..ROOMY
            },
        );
        assert_eq!(report.searched, 2);
        assert_eq!(
            found(&report),
            ["a/one.txt:1: GitHub token, ghp_[REDACTED]"]
        );
        assert_eq!(report.unfinished, names(["b", "c"]));
        assert_eq!(report.left_out, BTreeMap::new());
    }

    #[test]
    fn scan_stops_at_the_most_bytes_and_names_the_folders_that_are_left() {
        let project = TempProject::new();
        project.write("a/deep/one.txt", "x");
        project.write("a/one.txt", &"x".repeat(60));
        project.write("a/three.txt", &github(1));
        project.write("a/two.txt", &"x".repeat(60));
        project.write("b/one.txt", &github(2));
        let report = scan_within(
            &project,
            &Limits {
                total: 100,
                ..ROOMY
            },
        );
        // `three.txt` takes it to 100 bytes, so `two.txt` and the folder in `a` aren't searched.
        assert_eq!(report.searched, 2);
        assert_eq!(
            found(&report),
            ["a/three.txt:1: GitHub token, ghp_[REDACTED]"]
        );
        assert_eq!(report.unfinished, names(["a", "b"]));
        let report = scan_within(
            &project,
            &Limits {
                total: 101,
                ..ROOMY
            },
        );
        assert_eq!(report.searched, 3);
        assert_eq!(report.unfinished, names(["a", "b"]));
    }

    #[test]
    fn scan_gives_ten_credentials_of_a_file_and_counts_the_rest() {
        let project = TempProject::new();
        let lines = |count| (0..count).map(github).collect::<Vec<_>>().join("\n");
        project.write("ten.txt", &lines(10));
        project.write("twelve.txt", &lines(12));
        let report = scan_all(&project);
        assert_eq!((report.files, report.credentials), (2, 22));
        let counts: Vec<_> = report
            .found
            .iter()
            .map(|file| (file.path.as_str(), file.credentials.len(), file.more))
            .collect();
        assert_eq!(counts, [("ten.txt", 10, 0), ("twelve.txt", 10, 2)]);
        let last = &report.found[1].credentials[9];
        assert_eq!(last.0, 10);
    }

    #[test]
    fn scan_gives_twenty_files_with_credentials_and_counts_the_rest() {
        let project = TempProject::new();
        for index in 0..22 {
            project.write(&format!("{index:02}.txt"), &github(index));
        }
        let report = scan_all(&project);
        assert_eq!(
            (report.searched, report.files, report.credentials),
            (22, 22, 22)
        );
        assert_eq!(report.found.len(), 20);
        assert_eq!(report.found[19].path, "19.txt");
    }

    #[test]
    fn scan_gives_ten_names_for_a_reason_and_counts_the_rest() {
        let project = TempProject::new();
        for index in 0..12 {
            project.write(&format!("{index:02}.bin"), "\0");
        }
        let report = scan_all(&project);
        let binary = &report.left_out[&Reason::Binary];
        assert_eq!((binary.first.len(), binary.more), (10, 2));
        assert_eq!(binary.first[9], "09.bin");
    }

    #[test]
    fn line_at_counts_line_feeds_from_the_start() {
        let text = b"a\nb\r\n\nc";
        let lines: Vec<_> = (0..=text.len()).map(|at| line_at(text, at)).collect();
        assert_eq!(lines, [1, 1, 2, 2, 2, 3, 4, 4]);
    }

    #[test]
    fn read_text_gives_the_text_up_to_the_most_bytes() {
        for length in [0, 1, 7999, 8000, 8001, 20_000] {
            let text = "x".repeat(length);
            let most = length as u64;
            assert_eq!(
                read_text(text.as_bytes(), most, most),
                Ok(text.clone().into_bytes()),
                "{length}"
            );
            if most > 0 {
                assert_eq!(
                    read_text(text.as_bytes(), most, most - 1),
                    Err(Reason::TooLong),
                    "{length}"
                );
                // A file that says it is shorter, or that grows while it is read.
                assert_eq!(
                    read_text(text.as_bytes(), 0, most - 1),
                    Err(Reason::TooLong),
                    "{length}"
                );
            }
        }
    }

    #[test]
    fn read_text_does_not_read_a_file_that_says_it_is_too_long() {
        /// A reader that gives text for ever, and counts it.
        struct Endless(usize);

        impl Read for Endless {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                buffer.fill(b'x');
                self.0 += buffer.len();
                Ok(buffer.len())
            }
        }

        let mut long = Endless(0);
        assert_eq!(
            read_text(&mut long, 1_000_000, 999_999),
            Err(Reason::TooLong)
        );
        assert_eq!(long.0, 8000);
        // One that says it isn't stops one byte after the most.
        let mut longer = Endless(0);
        assert_eq!(read_text(&mut longer, 0, 999_999), Err(Reason::TooLong));
        assert_eq!(longer.0, 1_000_000);
    }

    #[test]
    fn read_text_tells_a_binary_file_by_a_zero_byte_near_its_start() {
        let at = |index: usize| {
            let mut bytes = vec![b'x'; 9000];
            bytes[index] = 0;
            read_text(bytes.as_slice(), 9000, 9000)
        };
        assert_eq!(at(0), Err(Reason::Binary));
        assert_eq!(at(7999), Err(Reason::Binary));
        assert_eq!(at(8000).map(|text| text.len()), Ok(9000));
    }

    #[test]
    fn read_text_reports_an_error_of_the_reader() {
        /// A reader that gives this many bytes, then an error.
        struct Broken(usize);

        impl Read for Broken {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                let count = buffer.len().min(self.0);
                if count == 0 {
                    return Err(io::ErrorKind::PermissionDenied.into());
                }
                buffer[..count].fill(b'x');
                self.0 -= count;
                Ok(count)
            }
        }

        // At the start, and past the first bytes, which are read on their own.
        for length in [0, 8500] {
            assert_eq!(
                read_text(Broken(length), 9000, 9000),
                Err(Reason::Unreadable(io::ErrorKind::PermissionDenied)),
                "{length}"
            );
        }
    }

    #[test]
    fn scan_reads_utf_16_text_with_a_byte_order_mark() {
        let text = format!("é\r\nTOKEN={}\r\n", github(1));
        for unit in [u16::to_le_bytes, u16::to_be_bytes] {
            let bytes: Vec<u8> = std::iter::once(0xfeff)
                .chain(text.encode_utf16())
                .flat_map(unit)
                .collect();
            let project = TempProject::new();
            std::fs::write(project.path(".env"), &bytes).unwrap();
            assert_eq!(
                found(&scan_all(&project)),
                [".env:2: GitHub token, ghp_[REDACTED]"]
            );
            // Without the mark, nothing says that the zero bytes are text.
            std::fs::write(project.path(".env"), &bytes[2..]).unwrap();
            assert_eq!(
                scan_all(&project).left_out,
                BTreeMap::from([(Reason::Binary, names([".env"]))])
            );
        }
    }

    #[test]
    fn utf16_replaces_what_is_no_character() {
        // Half of a pair of surrogates, a letter, and an odd byte at the end.
        assert_eq!(
            utf16(&[0x00, 0xd8, b'a', 0, b'b'], u16::from_le_bytes),
            "\u{fffd}a"
        );
    }

    #[test]
    fn scan_reads_text_that_is_not_unicode() {
        let project = TempProject::new();
        let key = private_key(1, "PRIVATE KEY", "\n");
        let bytes = [b"caf\xe9\n".as_slice(), key.as_bytes()].concat();
        std::fs::write(project.path("latin.txt"), bytes).unwrap();
        assert_eq!(
            found(&scan_all(&project)),
            ["latin.txt:2: private key, -----BEGIN PRIVATE KEY-----[REDACTED]"]
        );
    }

    #[test]
    fn join_gives_a_path_from_the_root() {
        assert_eq!(join(ROOT, OsStr::new("src")), "src");
        assert_eq!(join("src", OsStr::new("a b.rs")), "src/a b.rs");
    }
}
