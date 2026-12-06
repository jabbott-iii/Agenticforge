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

//! Reads the copy as it is in `catalog/doctrina/`, and compares it with the copy a sync would
//! write: each rule, skill, or other file added, removed, or changed, and each removal that looks
//! like a rename.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

use super::{COPY, Error};

/// The files of the copy as it is, by their path in the copy with `/` between folders. A
/// symbolic link, or anything else that isn't a file or a folder, has no contents, so it always
/// differs.
pub(super) type Copy = BTreeMap<String, Option<Vec<u8>>>;

/// What a difference is about: a rule or a skill by its name, or another file by its path in the
/// copy.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Item {
    Rule(String),
    Skill(String),
    File(String),
}

impl Item {
    /// Returns the item that the file at `path`, in the copy, belongs to.
    pub(super) fn of(path: &str) -> Item {
        let mut parts = path.splitn(3, '/');
        match (parts.next(), parts.next(), parts.next()) {
            (Some("rules"), Some(file), None) => file.strip_suffix(".md").map_or_else(
                || Item::File(path.to_owned()),
                |name| Item::Rule(name.to_owned()),
            ),
            (Some("skills"), Some(skill), Some(_)) => Item::Skill(skill.to_owned()),
            _ => Item::File(path.to_owned()),
        }
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Item::Rule(name) => write!(f, "rule {name}"),
            Item::Skill(name) => write!(f, "skill {name}"),
            Item::File(path) => write!(f, "{path}"),
        }
    }
}

/// How a sync would change an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Change {
    Added,
    Removed,
    Changed,
}

/// An item that a sync would add, remove, or change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Difference {
    pub(super) change: Change,
    pub(super) item: Item,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let change = match self.change {
            Change::Added => "added",
            Change::Removed => "removed",
            Change::Changed => "changed",
        };
        write!(f, "{change} {}", self.item)
    }
}

/// A removed rule or skill whose lines are mostly in an added one of the same kind, so the two
/// may be one entry under a new name, which should keep its number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Rename {
    pub(super) removed: Item,
    pub(super) added: Item,
}

impl fmt::Display for Rename {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} looks renamed to {}, which holds most of its lines",
            self.removed, self.added
        )
    }
}

/// Reads the copy in `catalog/doctrina/` under `root`, without following symbolic links. A copy
/// that doesn't exist yet has no files.
pub(super) fn read_copy(root: &Path) -> Result<Copy, Error> {
    for folder in ["catalog", COPY] {
        match fs::symlink_metadata(root.join(folder)) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Err(Error::NotAFolder(folder.to_owned())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Copy::new()),
            Err(source) => return Err(read_error(folder)(source)),
        }
    }
    let mut copy = Copy::new();
    let mut folders = vec![String::new()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(root.join(COPY).join(&folder))
            .and_then(Iterator::collect::<io::Result<Vec<_>>>)
            .map_err(read_error(&format!("{COPY}/{folder}")))?;
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = if folder.is_empty() {
                name
            } else {
                format!("{folder}/{name}")
            };
            let file_type = entry.file_type().map_err(read_error(&path))?;
            if file_type.is_dir() {
                folders.push(path);
            } else if file_type.is_file() {
                let bytes =
                    fs::read(entry.path()).map_err(read_error(&format!("{COPY}/{path}")))?;
                copy.insert(path, Some(bytes));
            } else {
                copy.insert(path, None);
            }
        }
    }
    Ok(copy)
}

/// Returns a function that turns a failure to read `file` into an [`Error`].
fn read_error(file: &str) -> impl FnOnce(io::Error) -> Error + use<> {
    let file = file.to_owned();
    move |source| Error::Read { file, source }
}

/// Which side of a comparison holds an item, and whether its files differ.
#[derive(Default)]
struct Sides {
    expected: bool,
    current: bool,
    differs: bool,
}

/// Compares `expected`, the copy a sync would write, with `current`, the copy as it is. Returns
/// each item that differs, in order, and each removed item that looks renamed.
pub(super) fn compare(
    expected: &BTreeMap<String, String>,
    current: &Copy,
) -> (Vec<Difference>, Vec<Rename>) {
    let mut items: BTreeMap<Item, Sides> = BTreeMap::new();
    for (path, text) in expected {
        let sides = items.entry(Item::of(path)).or_default();
        sides.expected = true;
        if current.get(path).and_then(Option::as_deref) != Some(text.as_bytes()) {
            sides.differs = true;
        }
    }
    for path in current.keys() {
        let sides = items.entry(Item::of(path)).or_default();
        sides.current = true;
        if !expected.contains_key(path) {
            sides.differs = true;
        }
    }
    let differences: Vec<Difference> = items
        .into_iter()
        .filter(|(_, sides)| sides.differs)
        .map(|(item, sides)| {
            let change = match (sides.expected, sides.current) {
                (true, false) => Change::Added,
                (false, _) => Change::Removed,
                (true, true) => Change::Changed,
            };
            Difference { change, item }
        })
        .collect();
    let renames = renames(&differences, expected, current);
    (differences, renames)
}

/// Finds each removed rule or skill whose lines are mostly in an added one of the same kind.
fn renames(
    differences: &[Difference],
    expected: &BTreeMap<String, String>,
    current: &Copy,
) -> Vec<Rename> {
    let of_change = |change| {
        differences
            .iter()
            .filter(move |difference| difference.change == change)
            .map(|difference| &difference.item)
    };
    let mut renames = Vec::new();
    for removed in of_change(Change::Removed) {
        let old = text_of(
            removed,
            current.iter().map(|(path, bytes)| {
                (
                    path,
                    String::from_utf8_lossy(bytes.as_deref().unwrap_or_default()),
                )
            }),
        );
        for added in of_change(Change::Added) {
            let same_kind = matches!(
                (removed, added),
                (Item::Rule(_), Item::Rule(_)) | (Item::Skill(_), Item::Skill(_))
            );
            let new = text_of(
                added,
                expected.iter().map(|(path, text)| (path, text.into())),
            );
            if same_kind && mostly_in(&old, &new) {
                renames.push(Rename {
                    removed: removed.clone(),
                    added: added.clone(),
                });
            }
        }
    }
    renames
}

/// Returns the text of `item`'s files among `files`, in the order of their paths.
fn text_of<'a>(item: &Item, files: impl Iterator<Item = (&'a String, Cow<'a, str>)>) -> String {
    files
        .filter(|(path, _)| Item::of(path) == *item)
        .map(|(_, text)| text)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Says whether more than half of the lines of `old` that aren't blank are also in `new`, each
/// line of `new` counting once.
fn mostly_in(old: &str, new: &str) -> bool {
    let mut available: BTreeMap<&str, usize> = BTreeMap::new();
    for line in new.lines() {
        *available.entry(line).or_default() += 1;
    }
    let (mut total, mut found) = (0_usize, 0_usize);
    for line in old.lines().filter(|line| !line.trim().is_empty()) {
        total += 1;
        if let Some(count) = available.get_mut(line).filter(|count| **count > 0) {
            *count -= 1;
            found += 1;
        }
    }
    found * 2 > total
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expected(files: &[(&str, &str)]) -> BTreeMap<String, String> {
        files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
    }

    fn current(files: &[(&str, Option<&str>)]) -> Copy {
        files
            .iter()
            .map(|(path, text)| {
                (
                    (*path).to_owned(),
                    text.map(|text| text.as_bytes().to_vec()),
                )
            })
            .collect()
    }

    fn difference(change: Change, item: Item) -> Difference {
        Difference { change, item }
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_copy_it_cannot_look_up() {
        // With a file where the repository's root belongs, looking up `catalog` fails with "not a
        // directory" instead of "not found", so the copy can't be read.
        let dir = crate::repo::TempDir::new("compare-root-is-a-file");
        dir.write("root", "a file\n");
        let root = dir.0.join("root");
        let source = fs::symlink_metadata(root.join("catalog")).unwrap_err();
        assert_eq!(source.kind(), io::ErrorKind::NotADirectory);
        assert_eq!(
            read_copy(&root).unwrap_err(),
            Error::Read {
                file: "catalog".to_owned(),
                source,
            }
        );
    }

    #[test]
    fn sorts_paths_into_items() {
        let cases = [
            ("rules/rust.md", Item::Rule("rust".to_owned())),
            ("rules/notes.txt", Item::File("rules/notes.txt".to_owned())),
            (
                "rules/sub/rust.md",
                Item::File("rules/sub/rust.md".to_owned()),
            ),
            (
                "skills/next-task/SKILL.md",
                Item::Skill("next-task".to_owned()),
            ),
            (
                "skills/next-task/a/b.md",
                Item::Skill("next-task".to_owned()),
            ),
            (
                "skills/README.md",
                Item::File("skills/README.md".to_owned()),
            ),
            ("SOURCE", Item::File("SOURCE".to_owned())),
        ];
        for (path, item) in cases {
            assert_eq!(Item::of(path), item, "{path}");
        }
    }

    #[test]
    fn finds_nothing_when_the_copies_match() {
        let files = [("SOURCE", "x\n"), ("rules/rust.md", "# Rust\n")];
        let current = current(&[("SOURCE", Some("x\n")), ("rules/rust.md", Some("# Rust\n"))]);
        assert_eq!(compare(&expected(&files), &current), (vec![], vec![]));
    }

    #[test]
    fn finds_each_item_added_removed_or_changed() {
        let expected = expected(&[
            ("README.md", "# Doctrina\n"),
            ("rules/go.md", "# Go\n"),
            ("rules/rust.md", "# Rust, new\n"),
            ("skills/a/SKILL.md", "a\n"),
            ("skills/b/SKILL.md", "b\n"),
            ("skills/b/notes.md", "notes\n"),
        ]);
        let current = current(&[
            ("README.md", Some("# Doctrina\n")),
            ("rules/rust.md", Some("# Rust\n")),
            ("rules/notes.txt", Some("notes\n")),
            ("skills/a/SKILL.md", None),
            ("skills/b/SKILL.md", Some("b\n")),
            ("skills/old/SKILL.md", Some("old\n")),
        ]);
        assert_eq!(
            compare(&expected, &current),
            (
                vec![
                    difference(Change::Added, Item::Rule("go".to_owned())),
                    difference(Change::Changed, Item::Rule("rust".to_owned())),
                    difference(Change::Changed, Item::Skill("a".to_owned())),
                    difference(Change::Changed, Item::Skill("b".to_owned())),
                    difference(Change::Removed, Item::Skill("old".to_owned())),
                    difference(Change::Removed, Item::File("rules/notes.txt".to_owned())),
                ],
                vec![]
            )
        );
    }

    #[test]
    fn reports_a_removal_whose_lines_are_mostly_in_an_addition_of_its_kind() {
        let expected = expected(&[
            ("rules/new.md", "# New\n\nOne.\nTwo.\nThree.\n"),
            ("rules/other.md", "# Other\n\nFour.\n"),
            ("skills/fresh/SKILL.md", "# Old\n\nOne.\nTwo.\nThree.\n"),
        ]);
        let current = current(&[
            ("rules/old.md", Some("# Old\n\nOne.\nTwo.\nThree.\n")),
            ("skills/gone/SKILL.md", Some("# Gone\n\nFive.\nSix.\n")),
            ("skills/gone/notes.md", None),
        ]);
        let (_, renames) = compare(&expected, &current);
        assert_eq!(
            renames,
            [Rename {
                removed: Item::Rule("old".to_owned()),
                added: Item::Rule("new".to_owned()),
            }]
        );
    }

    #[test]
    fn counts_more_than_half_of_the_lines_that_are_not_blank() {
        assert!(mostly_in("a\nb\nc\n\n\n", "a\nb\nz\n"));
        assert!(!mostly_in("a\nb\nc\nd\n", "a\nb\n"));
        assert!(!mostly_in("a\na\na\n", "a\n"));
        assert!(!mostly_in("\n  \n", "\n"));
    }

    #[test]
    fn describes_differences_and_renames() {
        assert_eq!(
            difference(Change::Added, Item::Rule("go".to_owned())).to_string(),
            "added rule go"
        );
        assert_eq!(
            difference(Change::Removed, Item::Skill("old".to_owned())).to_string(),
            "removed skill old"
        );
        assert_eq!(
            difference(Change::Changed, Item::File("SOURCE".to_owned())).to_string(),
            "changed SOURCE"
        );
        assert_eq!(
            Rename {
                removed: Item::Skill("a".to_owned()),
                added: Item::Skill("b".to_owned()),
            }
            .to_string(),
            "skill a looks renamed to skill b, which holds most of its lines"
        );
    }
}
