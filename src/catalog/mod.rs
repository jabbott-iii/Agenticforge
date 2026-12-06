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

//! The catalog: every rule and skill that Agenticforge can install, each under a number that never
//! changes ([ADR-0005], entry numbers never change and are never reused), with its files compiled
//! into the binary ([ADR-0006], Doctrina is embedded from a pinned commit).
//!
//! The entries come from the copy of Doctrina in `catalog/doctrina/`. `cargo xtask catalog`
//! numbers them in `catalog/numbers.txt` and writes the index, [`ENTRIES`] and [`RETIRED`], from
//! that register, so nothing is read from disk or parsed at run time. [`find`] turns a number into
//! its entry. Agents and MCP servers join the catalog as modules in task M4.3.
//!
//! [ADR-0005]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0005-stable-entry-numbers.md
//! [ADR-0006]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0006-embedded-doctrina.md

use std::fmt;

mod index;

pub use index::{DOCTRINA_COMMIT, DOCTRINA_LICENSE, ENTRIES, RETIRED};

/// What kind of entry a number belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A rule: one Markdown file of instructions that a coding agent follows.
    Rule,
    /// A skill: a folder with a `SKILL.md` and any files it uses, in the Agent Skills format.
    Skill,
}

impl Kind {
    /// Every kind, in the order `agenticforge list` groups them.
    pub const ALL: [Self; 2] = [Self::Rule, Self::Skill];

    /// The kind's name, as `catalog/numbers.txt` and `agenticforge list --kind` write it: `rule`
    /// or `skill`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Rule => "rule",
            Kind::Skill => "skill",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// An entry in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The entry's number, which it keeps for life.
    pub number: u32,
    /// What kind of entry it is.
    pub kind: Kind,
    /// Its name: lowercase ASCII letters, digits, and `-`. A rule's file is `<name>.md`, and a
    /// skill's folder is `<name>`.
    pub name: &'static str,
    /// One sentence on one line that says what the entry is for.
    pub summary: &'static str,
    /// The glob patterns of a rule's `paths` front matter, in the order the rule gives them: the
    /// rule applies only to work on a file that one of them matches. Empty for a rule without
    /// `paths`, which applies to every file, and for a skill. Each pattern is printable ASCII
    /// with no backtick or `|`, which `cargo xtask catalog` checks.
    pub paths: &'static [&'static str],
    /// The entry's files, in the order of their paths.
    pub files: &'static [File],
}

impl Entry {
    /// The file that holds the entry's text, which `agenticforge show` prints: a rule's
    /// `<name>.md`, or a skill's `SKILL.md`.
    ///
    /// Returns `None` only when the index is wrong. `cargo xtask sync-doctrina` refuses a rule or
    /// a skill without that file, and a test checks every entry of [`ENTRIES`].
    #[must_use]
    pub fn main_file(&self) -> Option<&'static File> {
        self.files.iter().find(|file| match self.kind {
            Kind::Rule => file.path.strip_suffix(".md") == Some(self.name),
            Kind::Skill => file.path == "SKILL.md",
        })
    }
}

/// A file of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct File {
    /// The file's path in the entry, with `/` between folders: `<name>.md` for a rule, and the
    /// path in the skill's folder for a skill, such as `SKILL.md`.
    pub path: &'static str,
    /// The file's contents.
    pub text: &'static str,
}

/// A number whose entry left the catalog. The number is never given to another entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retired {
    /// The retired number.
    pub number: u32,
    /// The kind of the entry it belonged to.
    pub kind: Kind,
    /// The name of the entry it belonged to.
    pub name: &'static str,
}

/// Why a number has no entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// No entry has ever had the number.
    Unknown(u32),
    /// The number's entry left the catalog.
    Retired(&'static Retired),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unknown(number) => write!(f, "no entry has the number {number}"),
            Error::Retired(retired) => write!(
                f,
                "number {} belonged to the {} {}, which was removed from the catalog",
                retired.number, retired.kind, retired.name
            ),
        }
    }
}

impl std::error::Error for Error {}

/// Returns the entry with `number`.
///
/// # Errors
///
/// [`Error::Retired`] when the number's entry left the catalog, and [`Error::Unknown`] when no
/// entry has ever had it.
///
/// # Examples
///
/// ```
/// use agenticforge::catalog::{self, Kind};
///
/// let entry = catalog::find(1)?;
/// assert_eq!((entry.kind, entry.name), (Kind::Rule, "android"));
/// assert!(catalog::find(0).is_err());
/// # Ok::<(), catalog::Error>(())
/// ```
pub fn find(number: u32) -> Result<&'static Entry, Error> {
    find_in(ENTRIES, RETIRED, number)
}

/// Returns the entry with `number` from `entries` and `retired`, each in the order of their
/// numbers.
fn find_in(
    entries: &'static [Entry],
    retired: &'static [Retired],
    number: u32,
) -> Result<&'static Entry, Error> {
    if let Ok(index) = entries.binary_search_by_key(&number, |entry| entry.number) {
        return Ok(&entries[index]);
    }
    match retired.binary_search_by_key(&number, |retired| retired.number) {
        Ok(index) => Err(Error::Retired(&retired[index])),
        Err(_) => Err(Error::Unknown(number)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static FIXTURE_ENTRIES: &[Entry] = &[
        Entry {
            number: 1,
            kind: Kind::Rule,
            name: "rust",
            summary: "Rust",
            paths: &[],
            files: &[],
        },
        Entry {
            number: 3,
            kind: Kind::Skill,
            name: "next-task",
            summary: "Next",
            paths: &[],
            files: &[],
        },
    ];

    static FIXTURE_RETIRED: &[Retired] = &[Retired {
        number: 2,
        kind: Kind::Rule,
        name: "c",
    }];

    #[test]
    fn finds_an_entry_a_retired_number_and_an_unknown_one() {
        let find = |number| find_in(FIXTURE_ENTRIES, FIXTURE_RETIRED, number);
        assert_eq!(find(1), Ok(&FIXTURE_ENTRIES[0]));
        assert_eq!(find(3), Ok(&FIXTURE_ENTRIES[1]));
        assert_eq!(find(2), Err(Error::Retired(&FIXTURE_RETIRED[0])));
        for unknown in [0, 4, u32::MAX] {
            assert_eq!(find(unknown), Err(Error::Unknown(unknown)));
        }
    }

    #[test]
    fn describes_each_error() {
        assert_eq!(Error::Unknown(99).to_string(), "no entry has the number 99");
        assert_eq!(
            Error::Retired(&FIXTURE_RETIRED[0]).to_string(),
            "number 2 belonged to the rule c, which was removed from the catalog"
        );
        assert_eq!(
            (Kind::Rule.to_string(), Kind::Skill.to_string()),
            ("rule".to_owned(), "skill".to_owned())
        );
    }

    #[test]
    fn names_every_kind_in_the_order_list_groups_them() {
        assert_eq!(Kind::ALL.map(Kind::name), ["rule", "skill"]);
        assert_eq!(Kind::ALL.map(|kind| kind.to_string()), ["rule", "skill"]);
    }

    #[test]
    fn every_entry_has_its_main_file() {
        for entry in ENTRIES {
            let expected = match entry.kind {
                Kind::Rule => format!("{}.md", entry.name),
                Kind::Skill => "SKILL.md".to_owned(),
            };
            assert_eq!(
                entry.main_file().map(|file| file.path),
                Some(expected.as_str()),
                "{}",
                entry.name
            );
        }
    }

    #[test]
    fn finds_a_skills_main_file_among_its_other_files() {
        static FILES: &[File] = &[
            File {
                path: "1-setup.md",
                text: "setup",
            },
            File {
                path: "SKILL.md",
                text: "skill",
            },
            File {
                path: "scripts/run.sh",
                text: "run",
            },
        ];
        let skill = Entry {
            number: 3,
            kind: Kind::Skill,
            name: "next-task",
            summary: "Next",
            paths: &[],
            files: FILES,
        };
        assert_eq!(skill.main_file(), Some(&FILES[1]));
    }

    #[test]
    fn finds_no_main_file_when_the_index_lacks_it() {
        static OTHER: &[File] = &[File {
            path: "README.md",
            text: "readme",
        }];
        static NAMED_AFTER_ANOTHER: &[File] = &[File {
            path: "go.md",
            text: "go",
        }];
        assert_eq!(FIXTURE_ENTRIES[0].main_file(), None);
        let skill = Entry {
            files: OTHER,
            ..FIXTURE_ENTRIES[1]
        };
        assert_eq!(skill.main_file(), None);
        let rule = Entry {
            files: NAMED_AFTER_ANOTHER,
            ..FIXTURE_ENTRIES[0]
        };
        assert_eq!(rule.main_file(), None);
    }

    #[test]
    fn numbers_every_entry_and_retired_number_once_from_one() {
        let mut numbers: Vec<u32> = ENTRIES
            .iter()
            .map(|entry| entry.number)
            .chain(RETIRED.iter().map(|retired| retired.number))
            .collect();
        assert!(ENTRIES.is_sorted_by_key(|entry| entry.number));
        assert!(RETIRED.is_sorted_by_key(|retired| retired.number));
        numbers.sort_unstable();
        let expected: Vec<u32> = (1..).take(numbers.len()).collect();
        assert_eq!(numbers, expected);
    }

    #[test]
    fn keeps_the_numbers_of_the_first_entries() {
        // Numbers never change (ADR-0005), so these hold in every release.
        let first: Vec<(u32, Kind, &str)> = [1, 25, 26, 38]
            .into_iter()
            .map(|number| {
                let entry = find(number).unwrap();
                (entry.number, entry.kind, entry.name)
            })
            .collect();
        assert_eq!(
            first,
            [
                (1, Kind::Rule, "android"),
                (25, Kind::Rule, "writing"),
                (26, Kind::Skill, "add-roadmap-tasks"),
                (38, Kind::Skill, "sweep-code"),
            ]
        );
    }

    #[test]
    fn embeds_each_file_of_an_entry_as_the_catalog_holds_it() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/catalog/doctrina");
        for entry in ENTRIES {
            assert!(!entry.files.is_empty(), "{}", entry.name);
            assert!(
                !entry.summary.is_empty() && !entry.summary.contains('\n'),
                "{}",
                entry.name
            );
            for file in entry.files {
                let path = match entry.kind {
                    Kind::Rule => format!("{root}/rules/{}", file.path),
                    Kind::Skill => format!("{root}/skills/{}/{}", entry.name, file.path),
                };
                assert_eq!(file.text, std::fs::read_to_string(&path).unwrap(), "{path}");
            }
        }
        let skill = find(33).unwrap();
        assert_eq!((skill.name, skill.files[0].path), ("next-task", "SKILL.md"));
        assert_eq!(
            DOCTRINA_LICENSE,
            std::fs::read_to_string(format!("{root}/LICENSE")).unwrap()
        );
        assert_eq!(
            format!("https://github.com/jabbott-iii/Doctrina {DOCTRINA_COMMIT}\n"),
            std::fs::read_to_string(format!("{root}/SOURCE")).unwrap()
        );
    }
}
