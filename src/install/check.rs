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

//! The checks before writing, which refuse a whole plan before anything is written.
//!
//! For each change, from the root down, each part of its path is compared with the names in its
//! folder, then looked at with [`fs::symlink_metadata`], which never follows a symbolic link. The
//! root itself, and the folders above it, aren't checked: the user chose to run there.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use super::block::{self, Misplaced};
use super::hash::Fnv1a;
use super::{
    Action, Change, Config, ConfigEdit, ConfigError, ConfigFormat, Error, Expected, Plan, RelPath,
};

/// The largest file that Agenticforge reads whole: 1 MiB. That is a shared file, such as
/// `AGENTS.md`, whose block it edits, and the record of installed entries. A larger one is
/// refused after reading one byte more than this.
pub(crate) const MAX_SHARED_FILE: u64 = 1024 * 1024;

/// What is at a path, looked at without following a symbolic link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Entry {
    /// Nothing.
    Missing,
    /// A folder.
    Folder,
    /// A regular file.
    File,
    /// A symbolic link, or on Windows any link that redirects a path, such as a junction.
    SymbolicLink,
    /// Something else, such as a socket, a named pipe, or a device.
    Other,
}

/// Looks at what is at `path`, without following a symbolic link.
pub(crate) fn inspect(path: &Path) -> io::Result<Entry> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            let kind = metadata.file_type();
            Ok(if kind.is_symlink() {
                Entry::SymbolicLink
            } else if kind.is_dir() {
                Entry::Folder
            } else if kind.is_file() {
                Entry::File
            } else {
                Entry::Other
            })
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Entry::Missing),
        Err(error) => Err(error),
    }
}

/// Checks every change in `plan` against the project at `root`, and returns the first reason to
/// refuse it.
pub(crate) fn check(root: &Path, plan: &Plan) -> Result<(), Error> {
    if let Some((first, second)) = plan.overlap() {
        return Err(Error::Overlap(first.clone(), second.clone()));
    }
    plan.changes
        .iter()
        .try_for_each(|change| check_change(root, change))
}

fn check_change(root: &Path, change: &Change) -> Result<(), Error> {
    match change {
        Change::CreateFile { path, .. } => match walk(root, path)? {
            Found::Nothing => Ok(()),
            Found::File => Err(Error::Exists(path.clone())),
        },
        Change::ReplaceFile { path, expected, .. } | Change::RemoveFile { path, expected } => {
            check_expected(root, path, *expected)
        }
        Change::UpdateBlock { path, block } => {
            walk(root, path)?;
            spliced(root, path, block).map(drop)
        }
        Change::EditConfig { path, edits } => {
            walk(root, path)?;
            edited(root, path, edits).map(drop)
        }
    }
}

/// Checks that the file at `path`, which the plan replaces or removes, is there and holds what
/// `expected` says.
fn check_expected(root: &Path, path: &RelPath, expected: Expected) -> Result<(), Error> {
    match (walk(root, path)?, expected) {
        (Found::Nothing, _) => Err(Error::Missing(path.clone())),
        (Found::File, Expected::Anything) => Ok(()),
        (Found::File, Expected::Hash(hash)) => {
            let found = hash_file(&path.to_path(root))
                .map_err(|source| Error::io(Action::ReadFile, path.as_str(), source))?;
            if found == hash {
                Ok(())
            } else {
                Err(Error::Changed(path.clone()))
            }
        }
    }
}

/// Returns the text of the shared file at `path` with `block` put in it, as
/// [`block::splice`] does, reading the file again first.
///
/// The checks call it after walking `path`, and the writer after making its folders, so only the
/// last part is looked at here: a symbolic link or a folder there appeared after the walk.
pub(crate) fn spliced(root: &Path, path: &RelPath, block: &str) -> Result<String, Error> {
    let text = read_text(root, path)?;
    block::splice(text.as_deref(), block).map_err(|Misplaced| Error::Markers(path.clone()))
}

/// Returns the text of the configuration file at `path` with `edits` made to it, reading the file
/// again first, as [`spliced`] does for a block.
pub(crate) fn edited(root: &Path, path: &RelPath, edits: &[ConfigEdit]) -> Result<String, Error> {
    let mut config = parse_config(path, read_text(root, path)?.as_deref())?;
    for edit in edits {
        config.edit(edit).map_err(|problem| Error::Entry {
            path: path.clone(),
            key: edit.key().clone(),
            problem,
        })?;
    }
    Ok(config.into_text())
}

/// Reads the configuration file at `path`, after checking each part of its path as the checks
/// before writing do. A missing file reads as an empty one.
pub(crate) fn read_config(root: &Path, path: &RelPath) -> Result<Config, Error> {
    parse_config(path, read(root, path)?.as_deref())
}

/// Reads `text`, the configuration file at `path`, in the format its extension gives.
fn parse_config(path: &RelPath, text: Option<&str>) -> Result<Config, Error> {
    let config_error = |source| Error::Config {
        path: path.clone(),
        source,
    };
    let format = ConfigFormat::of(path).ok_or_else(|| config_error(ConfigError::UnknownFormat))?;
    Config::parse(format, text).map_err(config_error)
}

/// Reads the text file at `path`, such as `AGENTS.md` or the record of installed entries, after
/// checking each part of its path as the checks before writing do. Returns `None` when nothing
/// is there.
pub(crate) fn read(root: &Path, path: &RelPath) -> Result<Option<String>, Error> {
    walk(root, path)?;
    read_text(root, path)
}

/// Reads the file at `path` as text, at most [`MAX_SHARED_FILE`] bytes of it, or returns `None`
/// when nothing is there. Only the last part of `path` is looked at.
fn read_text(root: &Path, path: &RelPath) -> Result<Option<String>, Error> {
    let full = path.to_path(root);
    match inspect(&full).map_err(|source| Error::io(Action::Inspect, path.as_str(), source))? {
        Entry::Missing => return Ok(None),
        Entry::File => {}
        Entry::SymbolicLink => return Err(Error::SymbolicLink(path.clone())),
        Entry::Folder | Entry::Other => return Err(Error::NotAFile(path.clone())),
    }
    let mut bytes = Vec::new();
    File::open(&full)
        .and_then(|file| file.take(MAX_SHARED_FILE + 1).read_to_end(&mut bytes))
        .map_err(|source| Error::io(Action::ReadFile, path.as_str(), source))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_SHARED_FILE {
        return Err(Error::TooLarge(path.clone()));
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| Error::NotUtf8(path.clone()))
}

/// The paths of the entries in the folder at `folder` whose names `keep` accepts, sorted, or
/// `None` when nothing is there. Each part of `folder` is checked as [`walk`] checks the folders
/// of a file. A name that a [`RelPath`] can't hold is left out.
pub(crate) fn list(
    root: &Path,
    folder: &RelPath,
    mut keep: impl FnMut(&str) -> bool,
) -> Result<Option<Vec<RelPath>>, Error> {
    let mut parent = root.to_path_buf();
    let mut parent_shown = ".".to_owned();
    for part in folder.prefixes() {
        check_case(&parent, part.file_name(), &part, &parent_shown)?;
        let current = part.to_path(root);
        match inspect(&current)
            .map_err(|source| Error::io(Action::Inspect, part.as_str(), source))?
        {
            Entry::Missing => return Ok(None),
            Entry::Folder => {}
            Entry::SymbolicLink => return Err(Error::SymbolicLink(part)),
            Entry::File | Entry::Other => return Err(Error::NotAFolder(part)),
        }
        parent = current;
        parent_shown = part.to_string();
    }
    let read_error = |source| Error::io(Action::ReadFolder, folder.as_str(), source);
    let mut paths = Vec::new();
    for entry in fs::read_dir(&parent).map_err(read_error)? {
        let name = entry.map_err(read_error)?.file_name();
        if let Some(path) = name.to_str().and_then(|name| folder.child(name).ok())
            && keep(path.file_name())
        {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(Some(paths))
}

/// Whether the project at `root` has an entry at `path` under its exact name: a file, a folder,
/// or a symbolic link, which isn't followed. Each folder on the way must be a folder under its
/// exact name too; a symbolic link or a file there means the entry isn't counted.
pub(crate) fn contains(root: &Path, path: &RelPath) -> Result<bool, Error> {
    let mut folder = root.to_path_buf();
    let mut folder_shown = ".".to_owned();
    for part in path.folders() {
        if !has_name(&folder, part.file_name(), &folder_shown)? {
            return Ok(false);
        }
        let current = part.to_path(root);
        let entry = inspect(&current)
            .map_err(|source| Error::io(Action::Inspect, part.as_str(), source))?;
        if entry != Entry::Folder {
            return Ok(false);
        }
        folder = current;
        folder_shown = part.to_string();
    }
    has_name(&folder, path.file_name(), &folder_shown)
}

/// Whether `folder`, which errors name `shown`, has an entry named exactly `name`.
fn has_name(folder: &Path, name: &str, shown: &str) -> Result<bool, Error> {
    let read_error = |source| Error::io(Action::ReadFolder, shown, source);
    for entry in fs::read_dir(folder).map_err(read_error)? {
        if entry.map_err(read_error)?.file_name() == name {
            return Ok(true);
        }
    }
    Ok(false)
}

/// What a planned path leads to, once every part of it passed the checks.
enum Found {
    /// The path, or one of its folders, doesn't exist yet.
    Nothing,
    /// A regular file.
    File,
}

/// Checks each part of `path` from the root down: its name against the others in its folder,
/// then what it is. Every part but the last must be a folder, and the last a regular file.
fn walk(root: &Path, path: &RelPath) -> Result<Found, Error> {
    let mut folder = root.to_path_buf();
    let mut folder_shown = ".".to_owned();
    for planned in path.prefixes() {
        check_case(&folder, planned.file_name(), &planned, &folder_shown)?;
        let current = planned.to_path(root);
        let entry = inspect(&current)
            .map_err(|source| Error::io(Action::Inspect, planned.as_str(), source))?;
        let last = planned == *path;
        match (entry, last) {
            (Entry::Missing, _) => return Ok(Found::Nothing),
            (Entry::SymbolicLink, _) => return Err(Error::SymbolicLink(planned)),
            (Entry::Folder, false) | (Entry::File, true) => {}
            (Entry::File | Entry::Other, false) => return Err(Error::NotAFolder(planned)),
            (Entry::Folder | Entry::Other, true) => return Err(Error::NotAFile(planned)),
        }
        folder = current;
        folder_shown = planned.to_string();
    }
    Ok(Found::File)
}

/// Refuses `part` when an entry in `folder` has the same name in another case, such as `Rules`
/// for `rules`. macOS and Windows usually ignore case, so the two would be one entry there, and
/// on Linux a project with both would break when it is checked out on either.
///
/// `planned` is the path up to `part`, and `shown` is how errors name `folder`.
fn check_case(folder: &Path, part: &str, planned: &RelPath, shown: &str) -> Result<(), Error> {
    let read_error = |source| Error::io(Action::ReadFolder, shown, source);
    for entry in fs::read_dir(folder).map_err(read_error)? {
        let name = entry.map_err(read_error)?.file_name();
        if name == part {
            continue;
        }
        // A name that isn't valid Unicode can't match `part`, whose characters are all ASCII.
        if let Some(name) = name.to_str()
            && same_ignoring_case(name, part)
        {
            return Err(Error::CaseClash {
                planned: planned.clone(),
                existing: name.to_owned(),
            });
        }
    }
    Ok(())
}

/// Whether `a` and `b` are the same text in different cases. Comparing both the lowercase and the
/// uppercase forms also catches the letters whose case maps to an ASCII letter, such as the
/// Kelvin sign, U+212A, whose lowercase is `k`, and the long s, U+017F, whose uppercase is `S`.
fn same_ignoring_case(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase() || a.to_uppercase() == b.to_uppercase()
}

/// The FNV-1a hash of the file at `path`, read in pieces so a large file isn't held in memory.
fn hash_file(path: &Path) -> io::Result<u64> {
    let mut hasher = Fnv1a::new();
    io::copy(&mut File::open(path)?, &mut hasher)?;
    Ok(hasher.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::temp_project::TempProject;

    #[test]
    fn inspects_each_kind_of_entry() {
        let project = TempProject::new();
        project.write("file", "");
        project.folder("folder");
        assert_eq!(inspect(&project.path("missing")).unwrap(), Entry::Missing);
        assert_eq!(inspect(&project.path("file")).unwrap(), Entry::File);
        assert_eq!(inspect(&project.path("folder")).unwrap(), Entry::Folder);
        project.link_folder("link", &project.path("folder"));
        assert_eq!(inspect(&project.path("link")).unwrap(), Entry::SymbolicLink);
    }

    #[cfg(unix)]
    #[test]
    fn inspects_a_socket_as_something_else() {
        let project = TempProject::new();
        let _socket = std::os::unix::net::UnixListener::bind(project.path("socket")).unwrap();
        assert_eq!(inspect(&project.path("socket")).unwrap(), Entry::Other);
    }

    #[test]
    fn same_ignoring_case_compares_unicode_case() {
        assert!(same_ignoring_case("Rules", "rules"));
        assert!(same_ignoring_case("\u{212a}otlin.md", "kotlin.md"));
        assert!(same_ignoring_case("\u{17f}KILL.md", "SKILL.md"));
        assert!(!same_ignoring_case("rules", "rule"));
        assert!(!same_ignoring_case("rul\u{e9}s", "rules"));
    }

    #[test]
    fn hashes_a_file_larger_than_one_read() {
        let project = TempProject::new();
        let content = "0123456789abcdef".repeat(4096);
        project.write("large", &content);
        assert_eq!(
            hash_file(&project.path("large")).unwrap(),
            super::super::fnv1a(content.as_bytes())
        );
    }
}
