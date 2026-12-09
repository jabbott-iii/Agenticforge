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

//! The number register, `catalog/numbers.txt`: one line for every number ever given, in order
//! from 1, as "Entries and numbers" in `docs/subsystems/catalog.md` describes (ADR-0005, entry
//! numbers never change and are never reused).
//!
//! A line is `<number> [retired] <kind> <name> [was <old name>]`. `retired` marks an entry that
//! left the catalog, and `was` keeps the name a renamed entry had before, so the history check
//! can tell a rename from a number given to another entry.

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};

use crate::sync_doctrina::checkout::is_name;

/// The register's first line.
pub(super) const HEADER: &str = "# Written by `cargo xtask catalog`. Never edit by hand.";

/// What kind of entry a number belongs to. The order of the variants is the order in which
/// [`assign`] numbers new entries: rules, skills, agents, then MCP servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Rule,
    Skill,
    Agent,
    McpServer,
}

impl Kind {
    /// Reads a kind as the register writes it.
    fn parse(text: &str) -> Option<Kind> {
        match text {
            "rule" => Some(Kind::Rule),
            "skill" => Some(Kind::Skill),
            "agent" => Some(Kind::Agent),
            "mcp-server" => Some(Kind::McpServer),
            _ => None,
        }
    }

    /// The name of the kind's variant in the generated index.
    pub(super) fn variant(self) -> &'static str {
        match self {
            Kind::Rule => "Rule",
            Kind::Skill => "Skill",
            Kind::Agent => "Agent",
            Kind::McpServer => "McpServer",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Kind::Rule => "rule",
            Kind::Skill => "skill",
            Kind::Agent => "agent",
            Kind::McpServer => "mcp-server",
        })
    }
}

/// Whether a number's entry is in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    Active,
    Retired,
}

/// One line of the register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Line {
    pub(super) number: usize,
    pub(super) status: Status,
    pub(super) kind: Kind,
    pub(super) name: String,
    /// The name the entry had before its last rename, if it was renamed.
    pub(super) was: Option<String>,
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.number)?;
        if self.status == Status::Retired {
            f.write_str(" retired")?;
        }
        write!(f, " {} {}", self.kind, self.name)?;
        if let Some(was) = &self.was {
            write!(f, " was {was}")?;
        }
        Ok(())
    }
}

/// The register: its lines in order, where the line at index `i` holds the number `i + 1`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Register {
    pub(super) lines: Vec<Line>,
}

/// Why a register couldn't be read: the line, from 1, and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParseError {
    pub(super) line: usize,
    pub(super) problem: Problem,
}

/// What is wrong with a line of the register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Problem {
    /// The line isn't `<number> [retired] <kind> <name> [was <old name>]`.
    Malformed,
    /// The line's number isn't the next one. Numbers start at 1 and go up by one, line by line.
    Number { expected: usize },
    /// The line's kind and name are already on the line of `number`.
    Duplicate { number: usize },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::Malformed => f.write_str(
                "the line isn't `<number> [retired] <kind> <name> [was <old name>]`, with a kind \
                 of `rule`, `skill`, `agent`, or `mcp-server` and names of lowercase ASCII \
                 letters, digits, and `-`",
            ),
            Problem::Number { expected } => write!(
                f,
                "the line should hold the number {expected}: numbers start at 1 and go up by one, \
                 line by line"
            ),
            Problem::Duplicate { number } => {
                write!(f, "the line names the entry that number {number} has")
            }
        }
    }
}

impl Register {
    /// Reads the text of a register. Lines that start with `#` are comments.
    ///
    /// # Errors
    ///
    /// A [`ParseError`] for the first line that isn't a register line, doesn't hold the next
    /// number, or names an entry an earlier line names.
    pub(super) fn parse(text: &str) -> Result<Register, ParseError> {
        let mut register = Register::default();
        for (index, text) in text.lines().enumerate() {
            if text.starts_with('#') {
                continue;
            }
            let error = |problem| ParseError {
                line: index + 1,
                problem,
            };
            let line = parse_line(text).ok_or_else(|| error(Problem::Malformed))?;
            let expected = register.lines.len() + 1;
            if line.number != expected {
                return Err(error(Problem::Number { expected }));
            }
            if let Some(first) = register.find(line.kind, &line.name) {
                return Err(error(Problem::Duplicate {
                    number: first.number,
                }));
            }
            register.lines.push(line);
        }
        Ok(register)
    }

    /// Returns the register's text: the header, then a line for each number.
    pub(super) fn to_text(&self) -> String {
        let mut text = format!("{HEADER}\n");
        for line in &self.lines {
            // Writing to a `String` can't fail.
            let _ = writeln!(text, "{line}");
        }
        text
    }

    /// Returns the line of the entry of `kind` named `name`, if the register has one.
    fn find(&self, kind: Kind, name: &str) -> Option<&Line> {
        self.lines
            .iter()
            .find(|line| line.kind == kind && line.name == name)
    }
}

/// Reads one line of the register, or returns `None` when it isn't one. A number is written
/// with no sign and no leading zero, and words are separated by one space.
fn parse_line(text: &str) -> Option<Line> {
    let words: Vec<&str> = text.split(' ').collect();
    let (number, rest) = words.split_first()?;
    let number: usize = number
        .parse()
        .ok()
        .filter(|parsed: &usize| parsed.to_string() == *number)?;
    let (status, rest) = match rest {
        ["retired", rest @ ..] => (Status::Retired, rest),
        _ => (Status::Active, rest),
    };
    let (kind, name, was) = match rest {
        [kind, name] => (kind, name, None),
        [kind, name, "was", old] => (kind, name, Some(*old)),
        _ => return None,
    };
    let kind = Kind::parse(kind)?;
    (is_name(name) && was.is_none_or(is_name)).then(|| Line {
        number,
        status,
        kind,
        name: (*name).to_owned(),
        was: was.map(str::to_owned),
    })
}

/// A rename the maintainer asked for: the entry that had the name `old` keeps its number under
/// the name `new`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rename {
    pub(super) old: String,
    pub(super) new: String,
}

/// What [`assign`] changed in the register.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Change {
    /// A new entry got the next number.
    Numbered {
        number: usize,
        kind: Kind,
        name: String,
    },
    /// An entry left the catalog, so its number is retired.
    Retired {
        number: usize,
        kind: Kind,
        name: String,
    },
    /// A retired entry came back under its kind and name, and got its number back.
    Returned {
        number: usize,
        kind: Kind,
        name: String,
    },
    /// An entry was renamed from `old` to `new`, and kept its number.
    Renamed {
        number: usize,
        kind: Kind,
        old: String,
        new: String,
    },
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Change::Numbered { number, kind, name } => {
                write!(f, "new {kind} {name}: number {number}")
            }
            Change::Retired { number, kind, name } => {
                write!(f, "{kind} {name} left the catalog: number {number} retired")
            }
            Change::Returned { number, kind, name } => {
                write!(f, "{kind} {name} is back: number {number} again")
            }
            Change::Renamed {
                number,
                kind,
                old,
                new,
            } => write!(f, "{kind} {old} renamed to {new}: number {number} kept"),
        }
    }
}

/// Numbers the entries in `catalog`, each a kind and a name, from `register`, and returns the new
/// register with what changed. Each rename in `renames` is applied first. Then each entry that
/// left the catalog is retired, each retired entry that is back gets its number again, and each
/// new entry gets the next number, in the order of `catalog`: rules, skills, agents, then MCP
/// servers, each by name.
///
/// # Errors
///
/// The first rename that doesn't name exactly one entry that left the catalog, under `old`, and
/// an entry of the same kind with no number yet, under `new`.
pub(super) fn assign(
    register: &Register,
    catalog: &BTreeSet<(Kind, String)>,
    renames: &[Rename],
) -> Result<(Register, Vec<Change>), Rename> {
    let in_catalog = |kind: Kind, name: &str| catalog.contains(&(kind, name.to_owned()));
    let mut register = register.clone();
    let mut changes = Vec::new();
    for rename in renames {
        let mut matches = register.lines.iter().enumerate().filter(|(_, line)| {
            line.name == rename.old
                && !in_catalog(line.kind, &line.name)
                && in_catalog(line.kind, &rename.new)
                && register.find(line.kind, &rename.new).is_none()
        });
        let (Some((index, _)), None) = (matches.next(), matches.next()) else {
            return Err(rename.clone());
        };
        let line = &mut register.lines[index];
        line.name.clone_from(&rename.new);
        line.was = Some(rename.old.clone());
        line.status = Status::Active;
        changes.push(Change::Renamed {
            number: line.number,
            kind: line.kind,
            old: rename.old.clone(),
            new: rename.new.clone(),
        });
    }
    for line in &mut register.lines {
        let (number, kind, name) = (line.number, line.kind, line.name.clone());
        match (line.status, in_catalog(kind, &name)) {
            (Status::Active, false) => {
                line.status = Status::Retired;
                changes.push(Change::Retired { number, kind, name });
            }
            (Status::Retired, true) => {
                line.status = Status::Active;
                changes.push(Change::Returned { number, kind, name });
            }
            (Status::Active, true) | (Status::Retired, false) => {}
        }
    }
    for (kind, name) in catalog {
        if register.find(*kind, name).is_none() {
            let number = register.lines.len() + 1;
            register.lines.push(Line {
                number,
                status: Status::Active,
                kind: *kind,
                name: name.clone(),
                was: None,
            });
            changes.push(Change::Numbered {
                number,
                kind: *kind,
                name: name.clone(),
            });
        }
    }
    Ok((register, changes))
}

/// A number whose entry on the base branch is gone from the register, or is another entry now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Moved {
    /// The number's line on the base branch.
    pub(super) base: Line,
    /// Its line now, or `None` when the register no longer holds the number.
    pub(super) now: Option<Line>,
}

/// Compares `now`, the register as it is, with `base`, the register on the base branch, and
/// returns each number that changed entry. A number keeps its entry when its kind stays and its
/// name stays, or its line names the old name with `was`. Retiring an entry, or bringing it back,
/// keeps the entry.
pub(super) fn moved(base: &Register, now: &Register) -> Vec<Moved> {
    base.lines
        .iter()
        .enumerate()
        .filter_map(|(index, old)| {
            let new = now.lines.get(index);
            let kept = new.is_some_and(|new| {
                new.kind == old.kind
                    && (new.name == old.name || new.was.as_deref() == Some(old.name.as_str()))
            });
            (!kept).then(|| Moved {
                base: old.clone(),
                now: new.cloned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(number: usize, status: Status, kind: Kind, name: &str, was: Option<&str>) -> Line {
        Line {
            number,
            status,
            kind,
            name: name.to_owned(),
            was: was.map(str::to_owned),
        }
    }

    fn active(number: usize, kind: Kind, name: &str) -> Line {
        line(number, Status::Active, kind, name, None)
    }

    fn register(lines: Vec<Line>) -> Register {
        Register { lines }
    }

    fn catalog(entries: &[(Kind, &str)]) -> BTreeSet<(Kind, String)> {
        entries
            .iter()
            .map(|(kind, name)| (*kind, (*name).to_owned()))
            .collect()
    }

    fn rename(old: &str, new: &str) -> Rename {
        Rename {
            old: old.to_owned(),
            new: new.to_owned(),
        }
    }

    #[test]
    fn reads_and_writes_every_form_of_line() {
        let text = format!(
            "{HEADER}\n\
             1 rule android\n\
             2 retired rule c\n\
             3 skill next-task was work-task\n\
             4 retired skill old-name was older-name\n\
             5 agent security-reviewer\n\
             6 retired mcp-server docs was doc\n"
        );
        let parsed = Register::parse(&text).unwrap();
        assert_eq!(
            parsed,
            register(vec![
                active(1, Kind::Rule, "android"),
                line(2, Status::Retired, Kind::Rule, "c", None),
                line(
                    3,
                    Status::Active,
                    Kind::Skill,
                    "next-task",
                    Some("work-task")
                ),
                line(
                    4,
                    Status::Retired,
                    Kind::Skill,
                    "old-name",
                    Some("older-name")
                ),
                active(5, Kind::Agent, "security-reviewer"),
                line(6, Status::Retired, Kind::McpServer, "docs", Some("doc")),
            ])
        );
        assert_eq!(parsed.to_text(), text);
    }

    #[test]
    fn reads_an_empty_register_and_writes_only_the_header() {
        assert_eq!(Register::parse("").unwrap(), Register::default());
        assert_eq!(Register::default().to_text(), format!("{HEADER}\n"));
    }

    #[test]
    fn refuses_each_malformed_line() {
        let malformed = [
            "",
            "1",
            "1 rule",
            "x rule android",
            "+1 rule android",
            "01 rule android",
            "1  rule android",
            "1 rule android ",
            "1 agents android",
            "1 mcp_server android",
            "1 mcp android",
            "1 MCP-server android",
            "1 retired",
            "1 retired rule",
            "1 rule Android",
            "1 rule android extra",
            "1 rule android was",
            "1 rule android was Old",
            "1 rule android is old",
            "1 rule android was old extra",
            "99999999999999999999999 rule android",
        ];
        for text in malformed {
            assert_eq!(
                Register::parse(&format!("{HEADER}\n{text}\n")),
                Err(ParseError {
                    line: 2,
                    problem: Problem::Malformed
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn refuses_a_number_out_of_order() {
        for (text, line) in [
            ("2 rule android\n", 1),
            ("1 rule android\n3 rule c\n", 2),
            ("1 rule android\n1 rule c\n", 2),
            ("0 rule android\n", 1),
        ] {
            let expected = line;
            assert_eq!(
                Register::parse(text),
                Err(ParseError {
                    line,
                    problem: Problem::Number { expected }
                }),
                "{text:?}"
            );
        }
    }

    #[test]
    fn refuses_an_entry_named_twice_even_when_retired() {
        assert_eq!(
            Register::parse("1 retired rule c\n2 skill c\n3 rule c\n"),
            Err(ParseError {
                line: 3,
                problem: Problem::Duplicate { number: 1 }
            })
        );
    }

    #[test]
    fn describes_each_problem() {
        assert_eq!(
            Problem::Malformed.to_string(),
            "the line isn't `<number> [retired] <kind> <name> [was <old name>]`, with a kind of \
             `rule`, `skill`, `agent`, or `mcp-server` and names of lowercase ASCII letters, \
             digits, and `-`"
        );
        assert_eq!(
            Problem::Number { expected: 4 }.to_string(),
            "the line should hold the number 4: numbers start at 1 and go up by one, line by line"
        );
        assert_eq!(
            Problem::Duplicate { number: 2 }.to_string(),
            "the line names the entry that number 2 has"
        );
    }

    #[test]
    fn numbers_rules_skills_agents_then_mcp_servers_each_by_name_on_the_first_run() {
        let entries = catalog(&[
            (Kind::McpServer, "doctrina"),
            (Kind::Skill, "next-task"),
            (Kind::Agent, "security-reviewer"),
            (Kind::Rule, "writing"),
            (Kind::McpServer, "a-server"),
            (Kind::Skill, "add-roadmap-tasks"),
            (Kind::Rule, "android"),
        ]);
        let (numbered, changes) = assign(&Register::default(), &entries, &[]).unwrap();
        assert_eq!(
            numbered,
            register(vec![
                active(1, Kind::Rule, "android"),
                active(2, Kind::Rule, "writing"),
                active(3, Kind::Skill, "add-roadmap-tasks"),
                active(4, Kind::Skill, "next-task"),
                active(5, Kind::Agent, "security-reviewer"),
                active(6, Kind::McpServer, "a-server"),
                active(7, Kind::McpServer, "doctrina"),
            ])
        );
        let names: Vec<String> = changes.iter().map(ToString::to_string).collect();
        assert_eq!(
            names,
            [
                "new rule android: number 1",
                "new rule writing: number 2",
                "new skill add-roadmap-tasks: number 3",
                "new skill next-task: number 4",
                "new agent security-reviewer: number 5",
                "new mcp-server a-server: number 6",
                "new mcp-server doctrina: number 7",
            ]
        );
    }

    #[test]
    fn keeps_every_number_and_retires_the_entries_that_left() {
        let before = register(vec![
            active(1, Kind::Rule, "android"),
            line(2, Status::Retired, Kind::Rule, "c", None),
            active(3, Kind::Skill, "next-task"),
            active(4, Kind::Rule, "writing"),
        ]);
        let entries = catalog(&[
            (Kind::Rule, "android"),
            (Kind::Rule, "go"),
            (Kind::Rule, "writing"),
        ]);
        let (after, changes) = assign(&before, &entries, &[]).unwrap();
        assert_eq!(
            after,
            register(vec![
                active(1, Kind::Rule, "android"),
                line(2, Status::Retired, Kind::Rule, "c", None),
                line(3, Status::Retired, Kind::Skill, "next-task", None),
                active(4, Kind::Rule, "writing"),
                active(5, Kind::Rule, "go"),
            ])
        );
        assert_eq!(
            changes,
            [
                Change::Retired {
                    number: 3,
                    kind: Kind::Skill,
                    name: "next-task".to_owned()
                },
                Change::Numbered {
                    number: 5,
                    kind: Kind::Rule,
                    name: "go".to_owned()
                },
            ]
        );
        assert_eq!(
            changes[0].to_string(),
            "skill next-task left the catalog: number 3 retired"
        );
    }

    #[test]
    fn gives_a_returning_entry_its_old_number() {
        let before = register(vec![
            line(1, Status::Retired, Kind::Rule, "c", None),
            active(2, Kind::Rule, "go"),
        ]);
        let entries = catalog(&[(Kind::Rule, "c"), (Kind::Rule, "go"), (Kind::Skill, "c")]);
        let (after, changes) = assign(&before, &entries, &[]).unwrap();
        assert_eq!(
            after,
            register(vec![
                active(1, Kind::Rule, "c"),
                active(2, Kind::Rule, "go"),
                active(3, Kind::Skill, "c"),
            ])
        );
        assert_eq!(changes[0].to_string(), "rule c is back: number 1 again");
        assert_eq!(changes[1].to_string(), "new skill c: number 3");
    }

    #[test]
    fn keeps_the_number_of_a_renamed_entry_and_records_its_old_name() {
        let before = register(vec![
            active(1, Kind::Rule, "rust"),
            active(2, Kind::Rule, "writing"),
            line(3, Status::Retired, Kind::Skill, "old", Some("older")),
        ]);
        let entries = catalog(&[
            (Kind::Rule, "prose"),
            (Kind::Rule, "rust"),
            (Kind::Skill, "new"),
        ]);
        let renames = [rename("writing", "prose"), rename("old", "new")];
        let (after, changes) = assign(&before, &entries, &renames).unwrap();
        assert_eq!(
            after,
            register(vec![
                active(1, Kind::Rule, "rust"),
                line(2, Status::Active, Kind::Rule, "prose", Some("writing")),
                line(3, Status::Active, Kind::Skill, "new", Some("old")),
            ])
        );
        let names: Vec<String> = changes.iter().map(ToString::to_string).collect();
        assert_eq!(
            names,
            [
                "rule writing renamed to prose: number 2 kept",
                "skill old renamed to new: number 3 kept",
            ]
        );
    }

    #[test]
    fn refuses_a_rename_that_names_no_entry_or_more_than_one() {
        let before = register(vec![
            active(1, Kind::Rule, "rust"),
            active(2, Kind::Rule, "writing"),
            active(3, Kind::Rule, "go"),
            active(4, Kind::Rule, "both"),
            active(5, Kind::Skill, "both"),
        ]);
        let entries = catalog(&[
            (Kind::Rule, "rust"),
            (Kind::Rule, "prose"),
            (Kind::Rule, "go"),
            (Kind::Rule, "twice"),
            (Kind::Skill, "twice"),
        ]);
        let refused = [
            // The old name is still in the catalog.
            rename("rust", "prose"),
            // The new name already has a number.
            rename("writing", "go"),
            // The new name isn't in the catalog.
            rename("writing", "missing"),
            // No entry has the old name.
            rename("missing", "prose"),
            // A rule and a skill both match.
            rename("both", "twice"),
        ];
        for refused in refused {
            assert_eq!(
                assign(&before, &entries, std::slice::from_ref(&refused)),
                Err(refused)
            );
        }
    }

    #[test]
    fn finds_no_move_when_numbers_keep_their_entries() {
        let base = register(vec![
            active(1, Kind::Rule, "android"),
            active(2, Kind::Rule, "writing"),
            line(3, Status::Retired, Kind::Rule, "c", None),
            active(4, Kind::Skill, "old"),
        ]);
        let now = register(vec![
            line(1, Status::Retired, Kind::Rule, "android", None),
            line(2, Status::Active, Kind::Rule, "prose", Some("writing")),
            active(3, Kind::Rule, "c"),
            line(4, Status::Retired, Kind::Skill, "new", Some("old")),
            active(5, Kind::Rule, "go"),
        ]);
        assert_eq!(moved(&base, &now), []);
    }

    #[test]
    fn finds_a_changed_or_reused_number_and_a_number_that_is_gone() {
        let base = register(vec![
            active(1, Kind::Rule, "rust"),
            active(2, Kind::Rule, "python"),
            line(3, Status::Retired, Kind::Rule, "c", None),
            active(4, Kind::Rule, "go"),
            active(5, Kind::Rule, "ruby"),
            active(6, Kind::Rule, "lua"),
        ]);
        let now = register(vec![
            // Two numbers swapped.
            active(1, Kind::Rule, "python"),
            active(2, Kind::Rule, "rust"),
            // A retired number given to another entry.
            active(3, Kind::Rule, "cpp"),
            // The same name under another kind.
            active(4, Kind::Skill, "go"),
            // A `was` that names someone else.
            line(5, Status::Active, Kind::Rule, "perl", Some("php")),
        ]);
        let found = moved(&base, &now);
        let pairs: Vec<(usize, Option<String>)> = found
            .iter()
            .map(|moved| {
                (
                    moved.base.number,
                    moved.now.as_ref().map(ToString::to_string),
                )
            })
            .collect();
        assert_eq!(
            pairs,
            [
                (1, Some("1 rule python".to_owned())),
                (2, Some("2 rule rust".to_owned())),
                (3, Some("3 rule cpp".to_owned())),
                (4, Some("4 skill go".to_owned())),
                (5, Some("5 rule perl was php".to_owned())),
                (6, None),
            ]
        );
        assert_eq!(
            found[2].base,
            line(3, Status::Retired, Kind::Rule, "c", None)
        );
    }

    #[test]
    fn names_each_kind_and_its_variant() {
        assert_eq!(
            (Kind::Rule.to_string(), Kind::Rule.variant()),
            ("rule".to_owned(), "Rule")
        );
        assert_eq!(
            (Kind::Skill.to_string(), Kind::Skill.variant()),
            ("skill".to_owned(), "Skill")
        );
        assert_eq!(
            (Kind::Agent.to_string(), Kind::Agent.variant()),
            ("agent".to_owned(), "Agent")
        );
        assert_eq!(
            (Kind::McpServer.to_string(), Kind::McpServer.variant()),
            ("mcp-server".to_owned(), "McpServer")
        );
    }
}
