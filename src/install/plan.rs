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

//! [`Plan`], the list of every change a command will make, which is shown before any is made.

use super::{ConfigEdit, RelPath};

/// Every change one command makes to a project, in the order it makes them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The changes, each to a different file.
    pub changes: Vec<Change>,
}

impl Plan {
    /// The first two changes whose paths are the same, or where one is in a folder that the other
    /// writes as a file, compared without regard to case: the earliest change that overlaps a
    /// later one, with the first such later change. Such a plan can't be applied whole: the
    /// second change would undo the first, or fail after it.
    pub(crate) fn overlap(&self) -> Option<(&RelPath, &RelPath)> {
        let paths: Vec<(&RelPath, String)> = self
            .changes
            .iter()
            .map(Change::path)
            .map(|path| (path, path.as_str().to_ascii_lowercase()))
            .collect();
        for (index, (first, first_lower)) in paths.iter().enumerate() {
            for (second, second_lower) in paths.iter().skip(index + 1) {
                if overlaps(first_lower, second_lower) {
                    return Some((*first, *second));
                }
            }
        }
        None
    }
}

/// Whether two paths, already in lowercase, are the same, or one is inside a folder that the
/// other names.
fn overlaps(a: &str, b: &str) -> bool {
    a == b || is_inside(a, b) || is_inside(b, a)
}

/// Whether `inner` is a path inside the folder `outer`.
fn is_inside(inner: &str, outer: &str) -> bool {
    inner
        .strip_prefix(outer)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// One change a plan makes to a project.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Change {
    /// Writes a file that doesn't exist yet.
    CreateFile {
        /// Where the file goes.
        path: RelPath,
        /// What it holds, with `\n` line endings, as the catalog holds it.
        content: String,
    },
    /// Replaces a file that exists, if it still holds what `expected` says.
    ReplaceFile {
        /// The file to replace.
        path: RelPath,
        /// What it holds afterward.
        content: String,
        /// What it must hold now.
        expected: Expected,
    },
    /// Puts `block` between the marker lines of Agenticforge's block in a shared file, such as
    /// `AGENTS.md`, and keeps every byte outside them. A file without the block gets it at its
    /// end, after a blank line, and a file that doesn't exist yet is created with the block alone.
    /// The marker lines are `<!-- agenticforge:begin -->` and `<!-- agenticforge:end -->`.
    UpdateBlock {
        /// The shared file.
        path: RelPath,
        /// The lines between the markers, each ending with `\n`. They hold no marker line.
        block: String,
    },
    /// Removes a file, if it still holds what `expected` says. The folders it was in stay, even
    /// when the removal leaves them empty.
    RemoveFile {
        /// The file to remove.
        path: RelPath,
        /// What it must hold now.
        expected: Expected,
    },
    /// Makes `edits`, in order, to a client's configuration file, such as `.mcp.json`, in the
    /// format its extension gives, and keeps every other entry in it. A file that doesn't exist
    /// yet is created with the edits alone.
    EditConfig {
        /// The configuration file.
        path: RelPath,
        /// The edits, each to a different entry.
        edits: Vec<ConfigEdit>,
    },
}

impl Change {
    /// The file the change writes.
    #[must_use]
    pub const fn path(&self) -> &RelPath {
        match self {
            Self::CreateFile { path, .. }
            | Self::ReplaceFile { path, .. }
            | Self::UpdateBlock { path, .. }
            | Self::RemoveFile { path, .. }
            | Self::EditConfig { path, .. } => path,
        }
    }
}

/// What a file must hold before [`Change::ReplaceFile`] replaces it, or [`Change::RemoveFile`]
/// removes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Expected {
    /// The bytes whose 64-bit FNV-1a hash ([`fnv1a`](super::fnv1a)) is this value: what
    /// Agenticforge wrote. Anything else means someone edited the file since.
    Hash(u64),
    /// Anything: the user agreed to replace or remove the file, at the prompt or with `--force`.
    Anything,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create(path: &'static str) -> Change {
        Change::CreateFile {
            path: RelPath::fixed(path).unwrap(),
            content: String::new(),
        }
    }

    fn plan(paths: &[&'static str]) -> Plan {
        Plan {
            changes: paths.iter().map(|path| create(path)).collect(),
        }
    }

    fn overlap(paths: &[&'static str]) -> Option<(String, String)> {
        plan(paths)
            .overlap()
            .map(|(a, b)| (a.to_string(), b.to_string()))
    }

    fn pair(a: &str, b: &str) -> (String, String) {
        (a.to_owned(), b.to_owned())
    }

    #[test]
    fn finds_no_overlap_between_different_files() {
        assert_eq!(overlap(&[]), None);
        assert_eq!(overlap(&["AGENTS.md"]), None);
        assert_eq!(
            overlap(&[".claude/rules/a.md", ".claude/rules/b.md", "a", "a-b/c"]),
            None
        );
    }

    #[test]
    fn finds_two_changes_to_the_same_path() {
        assert_eq!(
            overlap(&["AGENTS.md", ".claude/rules/a.md", "AGENTS.md"]),
            Some(pair("AGENTS.md", "AGENTS.md"))
        );
    }

    #[test]
    fn finds_two_paths_that_differ_only_in_case() {
        assert_eq!(
            overlap(&[".claude/rules/a.md", ".Claude/Rules/A.md"]),
            Some(pair(".claude/rules/a.md", ".Claude/Rules/A.md"))
        );
    }

    #[test]
    fn finds_a_file_that_another_change_needs_as_a_folder() {
        assert_eq!(overlap(&["a", "a/b"]), Some(pair("a", "a/b")));
        assert_eq!(overlap(&["A/b/c", "a/B"]), Some(pair("A/b/c", "a/B")));
    }

    #[test]
    fn reports_the_overlap_of_the_earliest_change_first() {
        assert_eq!(overlap(&["b", "a", "A", "B"]), Some(pair("b", "B")));
    }

    #[test]
    fn each_kind_of_change_gives_its_path() {
        let path = || RelPath::fixed("AGENTS.md").unwrap();
        let changes = [
            Change::CreateFile {
                path: path(),
                content: "text\n".to_owned(),
            },
            Change::ReplaceFile {
                path: path(),
                content: "text\n".to_owned(),
                expected: Expected::Anything,
            },
            Change::UpdateBlock {
                path: path(),
                block: "text\n".to_owned(),
            },
            Change::RemoveFile {
                path: path(),
                expected: Expected::Hash(0),
            },
            Change::EditConfig {
                path: path(),
                edits: Vec::new(),
            },
        ];
        for change in changes {
            assert_eq!(change.path().as_str(), "AGENTS.md", "{change:?}");
        }
    }

    #[test]
    fn finds_a_block_edit_that_overlaps_another_change() {
        let plan = Plan {
            changes: vec![
                create("agents.md"),
                Change::UpdateBlock {
                    path: RelPath::fixed("AGENTS.md").unwrap(),
                    block: String::new(),
                },
            ],
        };
        assert_eq!(
            plan.overlap().map(|(a, b)| (a.as_str(), b.as_str())),
            Some(("agents.md", "AGENTS.md"))
        );
    }
}
