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

//! What `agenticforge add`, `update`, and `remove` share: the record of installed entries as they
//! read it, the plan as they print it, and the steps that check the plan, ask about it, and apply
//! it.
//!
//! A plan can hold changes that need the user's consent: a file that Agenticforge didn't write, a
//! file the user changed since Agenticforge wrote it, which the plan replaces or removes, and a
//! rule's value that its new text has no name for. The plan marks each one, and the question
//! names them. `--force`, or `y` to that question, agrees to all of them; without either, the plan
//! is refused before anything is written.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{BufRead, Write};

use super::{Context, Error, Interaction, Output, read_line};
use crate::catalog::{self, Entry, Kind};
use crate::clients::{self, Client};
use crate::install::{
    self, Change, Dropped, Expected, Installed, MergeError, Plan, Project, RECORD, Record, RelPath,
    RuleText, Written, fnv1a, general_hash,
};

/// The question asked before a plan that needs no consent is applied.
const APPLY: &str = "Apply this plan? [y/N] ";

/// What the question names when the plan replaces only files that Agenticforge didn't write.
const REPLACE_NOT_WRITTEN: &str = "replacing the files Agenticforge didn't write";

/// What the question names when the plan replaces files, some of which the user changed, or when
/// it also asks about something else.
const REPLACE_MARKED: &str = "replacing the files marked";

/// What the question names when the plan removes files the user changed.
const REMOVE_MARKED: &str = "removing the files marked";

/// What the question names when the plan drops values a project filled in.
const DROP: &str = "dropping the values listed";

/// What a command prints once the plan is applied.
const DONE: &str = "Done.\n";

/// The width of the widest action a plan line names, `update block`.
const ACTION_WIDTH: usize = 12;

/// The record of installed entries as a command reads it, with the clients the project uses.
#[derive(Debug)]
pub(super) struct Recorded {
    /// Where the record is.
    path: RelPath,
    /// The record's text, or `None` when the project has none.
    text: Option<String>,
    /// The record.
    pub(super) record: Record,
    /// The catalog's entry for each entry the record lists that this binary's catalog has, under
    /// the same number, with the same kind and name, by number.
    pub(super) entries: BTreeMap<u32, &'static Entry>,
    /// The clients the project uses: those the record lists, and those its markers show.
    pub(super) clients: BTreeSet<Client>,
}

impl Recorded {
    /// Reads the record of `project`, looks up each of its entries and clients, and adds the
    /// clients that the project's markers show. A record that lists an entry this binary's
    /// catalog doesn't have is refused.
    pub(super) fn read(project: &Project) -> Result<Self, Error> {
        let recorded = Self::read_any(project)?;
        for (&number, installed) in &recorded.record.entries {
            recorded.known(number, installed)?;
        }
        Ok(recorded)
    }

    /// Reads the record as [`Recorded::read`] does, but keeps an entry that this binary's catalog
    /// doesn't have, which `remove` can still remove, out of `entries` instead of refusing it.
    pub(super) fn read_any(project: &Project) -> Result<Self, Error> {
        let path = RelPath::fixed(RECORD).map_err(Error::Path)?;
        let text = project.read(&path).map_err(Error::Project)?;
        let record = match &text {
            Some(text) => Record::parse(text).map_err(Error::Record)?,
            None => Record::default(),
        };
        let entries = recorded_entries(&record);
        let mut clients = recorded_clients(&record)?;
        clients.extend(clients::detect(project).map_err(Error::Clients)?);
        Ok(Self {
            path,
            text,
            record,
            entries,
            clients,
        })
    }

    /// The catalog's entry for the entry `number`, which the record lists as `installed`, or
    /// [`Error::RecordedEntry`] when this binary's catalog doesn't have it.
    pub(super) fn known(
        &self,
        number: u32,
        installed: &Installed,
    ) -> Result<&'static Entry, Error> {
        self.entries
            .get(&number)
            .copied()
            .ok_or_else(|| Error::RecordedEntry {
                number,
                kind: installed.kind.clone(),
                name: installed.name.clone(),
            })
    }

    /// The record as a plan writes it: with `clients`, and the entries the record lists.
    pub(super) fn next(&self, clients: &BTreeSet<Client>) -> Record {
        Record {
            clients: clients
                .iter()
                .map(|client| client.name().to_owned())
                .collect(),
            entries: self.record.entries.clone(),
        }
    }

    /// The changes that end a plan: the `AGENTS.md` block, which lists `entries`, and the
    /// record, as `next`. The record comes last, after the files it lists.
    pub(super) fn closing(
        &self,
        entries: &BTreeMap<u32, &'static Entry>,
        next: &Record,
    ) -> Result<[Change; 2], Error> {
        let all: Vec<&Entry> = entries.values().copied().collect();
        let block = clients::block_update(&all).map_err(Error::Clients)?;
        let path = self.path.clone();
        let content = next.to_string();
        let record = match &self.text {
            None => Change::CreateFile { path, content },
            Some(text) => Change::ReplaceFile {
                path,
                content,
                expected: Expected::Hash(fnv1a(text.as_bytes())),
            },
        };
        Ok([block, record])
    }
}

/// The catalog's entry for each entry the record lists that this binary's catalog has: under the
/// same number, with the same kind and name. A retired number has no entry.
fn recorded_entries(record: &Record) -> BTreeMap<u32, &'static Entry> {
    record
        .entries
        .iter()
        .filter_map(|(&number, recorded)| {
            catalog::find(number)
                .ok()
                .filter(|entry| entry.kind.name() == recorded.kind && entry.name == recorded.name)
                .map(|entry| (number, entry))
        })
        .collect()
}

/// The clients the record lists.
fn recorded_clients(record: &Record) -> Result<BTreeSet<Client>, Error> {
    record
        .clients
        .iter()
        .map(|name| {
            Client::ALL
                .into_iter()
                .find(|client| client.name() == name)
                .ok_or_else(|| Error::RecordedClient(name.clone()))
        })
        .collect()
}

/// The hashes the record keeps of `text`, written at `path` for `entry`: the hash of its bytes,
/// and for a rule, the hash of its general text.
pub(super) fn written(entry: &Entry, path: &RelPath, text: &str) -> Result<Written, Error> {
    let general = match entry.kind {
        Kind::Rule => Some(general_hash(text).map_err(|problem| Error::Merge {
            path: path.clone(),
            error: MergeError {
                text: RuleText::New,
                problem,
            },
        })?),
        Kind::Skill | Kind::Agent | Kind::McpServer => None,
    };
    Ok(Written {
        hash: fnv1a(text.as_bytes()),
        general,
    })
}

/// Whether `text` is what Agenticforge wrote, whose hash is `hash`: as it is, or with each `\r\n`
/// read as `\n`, as a checkout with Windows line endings holds it.
pub(super) fn is_unchanged(text: &str, hash: u64) -> bool {
    fnv1a(text.as_bytes()) == hash || fnv1a(text.replace("\r\n", "\n").as_bytes()) == hash
}

/// Why a file in a plan needs the user's consent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Conflict {
    /// The file exists, and the record doesn't list it, so the user wrote it. The plan creates
    /// it, which the checks refuse, unless the user agrees.
    NotWritten,
    /// The record lists the file, and the user changed it since Agenticforge wrote it. The plan
    /// replaces or removes it.
    Changed,
}

/// What a command will do, as it prints it before asking.
#[derive(Debug)]
pub(super) struct Planned {
    /// The clients the project uses.
    pub(super) clients: BTreeSet<Client>,
    /// A line printed between the clients and the plan, without its line break, such as the
    /// entries named that the command leaves alone.
    pub(super) note: Option<String>,
    /// The changes, as they are applied when the user doesn't agree to the conflicts.
    pub(super) plan: Plan,
    /// The files that need the user's consent, and why.
    pub(super) conflicts: BTreeMap<RelPath, Conflict>,
    /// The rules whose replacement keeps the values the project filled in.
    pub(super) merged: BTreeSet<RelPath>,
    /// For each rule whose new text lacks a name for a value the project filled in, those
    /// values, which the update drops only when the user agrees.
    pub(super) dropped: Vec<(RelPath, Vec<Dropped>)>,
}

impl Planned {
    /// Prints the plan, checks it against the project, asks about it, unless `yes` is given, and
    /// applies it. With `force`, or the user's `y`, the plan replaces or removes the files that
    /// need consent and drops the values listed; with `yes` alone, a plan that needs consent is
    /// refused.
    pub(super) fn apply<I: BufRead, O: Write, E: Write>(
        self,
        yes: bool,
        force: bool,
        mut context: Context<I>,
        output: &mut Output<O, E>,
    ) -> Result<(), Error> {
        output.result(&self.to_string()).map_err(Error::Output)?;
        let project = &context.project;
        // Refuse a plan that can't be applied before asking about it.
        let agreed = self.agreed();
        project.check(&agreed).map_err(Error::Project)?;
        let consent = if yes {
            force
        } else {
            if context.interaction == Interaction::Script {
                return Err(Error::NeedsYes);
            }
            output
                .result(&self.question(force))
                .map_err(Error::Output)?;
            let answer = read_line(&mut context.input)?;
            if !answer.as_deref().is_some_and(is_yes) {
                return Err(Error::Declined);
            }
            true
        };
        let plan = if consent {
            agreed
        } else {
            self.without_consent()?
        };
        project.check(&plan).map_err(Error::Project)?;
        project.apply(&plan).map_err(Error::Apply)?;
        output.result(DONE).map_err(Error::Output)
    }

    /// The plan, with each file that needs consent replaced or removed, whatever it holds.
    fn agreed(&self) -> Plan {
        let changes = self.plan.changes.iter().map(|change| match change {
            Change::CreateFile { path, content } | Change::ReplaceFile { path, content, .. }
                if self.conflicts.contains_key(path) =>
            {
                Change::ReplaceFile {
                    path: path.clone(),
                    content: content.clone(),
                    expected: Expected::Anything,
                }
            }
            Change::RemoveFile { path, .. } if self.conflicts.contains_key(path) => {
                Change::RemoveFile {
                    path: path.clone(),
                    expected: Expected::Anything,
                }
            }
            other => other.clone(),
        });
        Plan {
            changes: changes.collect(),
        }
    }

    /// The plan to apply without the user's consent. A file the user changed, and a value the
    /// update drops, refuse it here; a file Agenticforge didn't write is still created, which
    /// the checks refuse.
    fn without_consent(self) -> Result<Plan, Error> {
        let changed = self
            .plan
            .changes
            .iter()
            .find(|change| self.conflicts.get(change.path()) == Some(&Conflict::Changed));
        if let Some(change) = changed {
            let path = change.path().clone();
            return Err(match change {
                Change::RemoveFile { .. } => Error::Removes(path),
                Change::CreateFile { .. }
                | Change::ReplaceFile { .. }
                | Change::UpdateBlock { .. } => Error::Project(install::Error::Changed(path)),
            });
        }
        if let Some((path, _)) = self.dropped.first() {
            return Err(Error::Drops(path.clone()));
        }
        Ok(self.plan)
    }

    /// The question that asks for consent to this plan, naming what needs it: the files it
    /// replaces, the files it removes, and the values it drops. With `force`, the consent is
    /// given, and the question names nothing.
    fn question(&self, force: bool) -> String {
        if force {
            return APPLY.to_owned();
        }
        let (mut replaces, mut changed, mut removes) = (false, false, false);
        for change in &self.plan.changes {
            let Some(conflict) = self.conflicts.get(change.path()) else {
                continue;
            };
            match change {
                Change::RemoveFile { .. } => removes = true,
                Change::CreateFile { .. }
                | Change::ReplaceFile { .. }
                | Change::UpdateBlock { .. } => {
                    replaces = true;
                    changed |= *conflict == Conflict::Changed;
                }
            }
        }
        let drops = !self.dropped.is_empty();
        let mut needs = Vec::new();
        if replaces {
            // Named with something else, the files Agenticforge didn't write are "marked" too.
            let only_not_written = !changed && !removes && !drops;
            needs.push(if only_not_written {
                REPLACE_NOT_WRITTEN
            } else {
                REPLACE_MARKED
            });
        }
        if removes {
            needs.push(REMOVE_MARKED);
        }
        if drops {
            needs.push(DROP);
        }
        match needs.as_slice() {
            [] => APPLY.to_owned(),
            [one] => format!("Apply this plan, {one}? [y/N] "),
            [one, two] => format!("Apply this plan, {one} and {two}? [y/N] "),
            [first @ .., last] => {
                format!("Apply this plan, {}, and {last}? [y/N] ", first.join(", "))
            }
        }
    }
}

impl fmt::Display for Planned {
    /// Writes the clients, the note, each change, what happens and to which path, with a mark on
    /// each file that needs consent, and then each value the plan drops.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let clients: Vec<&str> = self.clients.iter().map(|client| client.name()).collect();
        if clients.is_empty() {
            f.write_str("Clients: none\n")?;
        } else {
            writeln!(f, "Clients: {}", clients.join(", "))?;
        }
        if let Some(note) = &self.note {
            writeln!(f, "{note}")?;
        }
        f.write_str("Plan:\n")?;
        for change in &self.plan.changes {
            let path = change.path();
            let conflict = self.conflicts.get(path);
            let action = match change {
                Change::CreateFile { .. } if conflict.is_some() => "replace",
                Change::CreateFile { .. } => "create",
                Change::ReplaceFile { .. } if self.merged.contains(path) => "merge",
                Change::ReplaceFile { .. } => "replace",
                Change::UpdateBlock { .. } => "update block",
                Change::RemoveFile { .. } => "remove",
            };
            let mark = match conflict {
                Some(Conflict::NotWritten) => "  (Agenticforge didn't write it)",
                Some(Conflict::Changed) => "  (changed since Agenticforge wrote it)",
                None => "",
            };
            writeln!(f, "  {action:ACTION_WIDTH$}  {path}{mark}")?;
        }
        for (path, values) in &self.dropped {
            writeln!(
                f,
                "Values dropped from {path}, which the new rule has no name for:"
            )?;
            for value in values {
                let bullet = format!("- **{}:**{}", value.name, value.text);
                for line in shown(&bullet).split('\n') {
                    writeln!(f, "  {line}")?;
                }
            }
        }
        Ok(())
    }
}

/// Whether `answer` agrees: `y` or `yes`, in any case, with spaces around it or not.
fn is_yes(answer: &str) -> bool {
    let answer = answer.trim();
    answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes")
}

/// `text`, which comes from a project, as the plan shows it: each character that Rust's `{:?}`
/// escapes, such as a control character that could move the cursor or recolor the terminal, or
/// an invisible one that could reorder the text, escaped as `{:?}` escapes it. Line breaks, tabs,
/// quotes, and backslashes stay as they are.
fn shown(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(character, '\n' | '\t' | '"' | '\'' | '\\') {
            out.push(character);
        } else {
            out.extend(character.escape_debug());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &'static str) -> RelPath {
        RelPath::fixed(text).unwrap()
    }

    fn create(text: &'static str) -> Change {
        Change::CreateFile {
            path: path(text),
            content: "new\n".to_owned(),
        }
    }

    fn replace(text: &'static str, expected: Expected) -> Change {
        Change::ReplaceFile {
            path: path(text),
            content: "new\n".to_owned(),
            expected,
        }
    }

    /// A plan with one file of each kind: one to create, one Agenticforge didn't write, one the
    /// user changed, one merged, and the block.
    fn planned() -> Planned {
        Planned {
            clients: BTreeSet::new(),
            note: None,
            plan: Plan {
                changes: vec![
                    create("a"),
                    create("b"),
                    replace("c", Expected::Hash(1)),
                    replace("d", Expected::Hash(2)),
                    Change::UpdateBlock {
                        path: path("AGENTS.md"),
                        block: String::new(),
                    },
                ],
            },
            conflicts: [
                (path("b"), Conflict::NotWritten),
                (path("c"), Conflict::Changed),
            ]
            .into(),
            merged: [path("d")].into(),
            dropped: Vec::new(),
        }
    }

    fn dropped(name: &str, text: &str) -> Dropped {
        Dropped {
            name: name.to_owned(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn shows_each_action_and_marks_each_file_that_needs_consent() {
        let mut planned = planned();
        planned.clients = [Client::ClaudeCode, Client::Codex].into();
        planned.note = Some("Not installed, left out: c".to_owned());
        assert_eq!(
            planned.to_string(),
            "Clients: claude-code, codex\n\
             Not installed, left out: c\n\
             Plan:\n  \
             create        a\n  \
             replace       b  (Agenticforge didn't write it)\n  \
             replace       c  (changed since Agenticforge wrote it)\n  \
             merge         d\n  \
             update block  AGENTS.md\n"
        );
    }

    #[test]
    fn shows_each_dropped_value_as_its_bullet_under_its_file() {
        let mut planned = planned();
        planned.dropped = vec![
            (
                path("d"),
                vec![
                    dropped("Toolchain", " Rust 1.100.0"),
                    dropped("Crates", " one,\n  and two"),
                ],
            ),
            (path("e"), vec![dropped("Time", "")]),
        ];
        assert!(
            planned.to_string().ends_with(
                "  update block  AGENTS.md\n\
                 Values dropped from d, which the new rule has no name for:\n  \
                 - **Toolchain:** Rust 1.100.0\n  \
                 - **Crates:** one,\n    \
                 and two\n\
                 Values dropped from e, which the new rule has no name for:\n  \
                 - **Time:**\n"
            ),
            "{planned}"
        );
    }

    #[test]
    fn escapes_the_characters_of_a_dropped_value_that_could_change_the_terminal() {
        assert_eq!(
            shown("a\u{1b}[31mred\r\u{202e}b\u{7}\n\t\"q\" 'q' \\ é"),
            "a\\u{1b}[31mred\\r\\u{202e}b\\u{7}\n\t\"q\" 'q' \\ é"
        );
    }

    #[test]
    fn agreed_replaces_each_file_that_needs_consent_whatever_it_holds() {
        assert_eq!(
            planned().agreed().changes[..4],
            [
                create("a"),
                replace("b", Expected::Anything),
                replace("c", Expected::Anything),
                replace("d", Expected::Hash(2)),
            ]
        );
    }

    #[test]
    fn without_consent_a_changed_file_or_a_dropped_value_refuses_the_plan() {
        let changed = planned().without_consent().unwrap_err();
        assert!(
            matches!(&changed, Error::Project(install::Error::Changed(at)) if at.as_str() == "c"),
            "{changed:?}"
        );

        let mut drops = planned();
        drops.conflicts.remove(&path("c"));
        drops.dropped = vec![(path("d"), vec![dropped("Time", " now")])];
        let error = drops.without_consent().unwrap_err();
        assert!(
            matches!(&error, Error::Drops(path) if path.as_str() == "d"),
            "{error:?}"
        );

        let mut not_written = planned();
        not_written.conflicts.remove(&path("c"));
        assert_eq!(
            not_written.without_consent().unwrap(),
            planned().plan,
            "a file Agenticforge didn't write stays a creation, which the checks refuse"
        );
    }

    #[test]
    fn the_question_names_what_the_plan_needs_consent_for() {
        let mut planned = planned();
        let dropped_values = vec![(path("d"), vec![dropped("Time", " now")])];
        assert_eq!(planned.question(true), "Apply this plan? [y/N] ");
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the files marked? [y/N] "
        );
        planned.dropped.clone_from(&dropped_values);
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the files marked and dropping the values listed? [y/N] "
        );
        planned.conflicts.remove(&path("c"));
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the files marked and dropping the values listed? [y/N] "
        );
        planned.dropped.clear();
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the files Agenticforge didn't write? [y/N] "
        );
        planned.conflicts.clear();
        assert_eq!(planned.question(false), "Apply this plan? [y/N] ");
        planned.dropped = dropped_values;
        assert_eq!(
            planned.question(false),
            "Apply this plan, dropping the values listed? [y/N] "
        );
    }

    /// A plan that removes two files, of which the user changed the second.
    fn planned_removal() -> Planned {
        Planned {
            clients: BTreeSet::new(),
            note: None,
            plan: Plan {
                changes: vec![
                    remove("a", Expected::Hash(1)),
                    remove("b", Expected::Hash(2)),
                    Change::UpdateBlock {
                        path: path("AGENTS.md"),
                        block: String::new(),
                    },
                ],
            },
            conflicts: [(path("b"), Conflict::Changed)].into(),
            merged: BTreeSet::new(),
            dropped: Vec::new(),
        }
    }

    fn remove(text: &'static str, expected: Expected) -> Change {
        Change::RemoveFile {
            path: path(text),
            expected,
        }
    }

    #[test]
    fn shows_a_removal_and_marks_a_changed_file_it_removes() {
        assert_eq!(
            planned_removal().to_string(),
            "Clients: none\n\
             Plan:\n  \
             remove        a\n  \
             remove        b  (changed since Agenticforge wrote it)\n  \
             update block  AGENTS.md\n"
        );
    }

    #[test]
    fn agreed_removes_each_file_that_needs_consent_whatever_it_holds() {
        assert_eq!(
            planned_removal().agreed().changes[..2],
            [
                remove("a", Expected::Hash(1)),
                remove("b", Expected::Anything)
            ]
        );
    }

    #[test]
    fn without_consent_a_changed_file_to_remove_refuses_the_plan() {
        let error = planned_removal().without_consent().unwrap_err();
        assert!(
            matches!(&error, Error::Removes(at) if at.as_str() == "b"),
            "{error:?}"
        );
        let mut unchanged = planned_removal();
        unchanged.conflicts.clear();
        assert_eq!(unchanged.without_consent().unwrap(), planned_removal().plan);
    }

    #[test]
    fn the_question_names_the_files_a_plan_removes() {
        let mut planned = planned_removal();
        assert_eq!(planned.question(true), "Apply this plan? [y/N] ");
        assert_eq!(
            planned.question(false),
            "Apply this plan, removing the files marked? [y/N] "
        );
        // No command makes a plan that removes and replaces files, or removes files and drops
        // values, today; the question still names each.
        planned.plan.changes.push(create("c"));
        planned.conflicts.insert(path("c"), Conflict::NotWritten);
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the files marked and removing the files marked? [y/N] "
        );
        planned.dropped = vec![(path("d"), vec![dropped("Time", " now")])];
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the files marked, removing the files marked, and dropping \
             the values listed? [y/N] "
        );
    }

    #[test]
    fn is_unchanged_reads_windows_line_endings_as_written() {
        let hash = fnv1a(b"one\ntwo\n");
        assert!(is_unchanged("one\ntwo\n", hash));
        assert!(is_unchanged("one\r\ntwo\r\n", hash));
        assert!(!is_unchanged("one\ntwo\n\n", hash));
        assert!(
            is_unchanged("one\r\n", fnv1a(b"one\r\n")),
            "the bytes as written"
        );
    }

    #[test]
    fn written_keeps_the_general_hash_of_a_rule_only() {
        let rule = catalog::find(19).unwrap();
        let text = rule.main_file().unwrap().text;
        assert_eq!(
            written(rule, &path("r"), text).unwrap(),
            Written {
                hash: fnv1a(text.as_bytes()),
                general: Some(general_hash(text).unwrap()),
            }
        );
        let skill = catalog::find(33).unwrap();
        assert_eq!(
            written(skill, &path("s"), "A skill\n").unwrap(),
            Written {
                hash: fnv1a(b"A skill\n"),
                general: None,
            }
        );
    }

    #[test]
    fn written_refuses_a_new_rule_whose_project_details_can_not_be_read_as_a_bug() {
        let rule = catalog::find(19).unwrap();
        let error = written(rule, &path("r"), "# A rule with no section\n").unwrap_err();
        assert_eq!(error.exit(), super::super::Exit::Failure);
        assert!(
            matches!(
                error,
                Error::Merge {
                    error: MergeError {
                        text: RuleText::New,
                        ..
                    },
                    ..
                }
            ),
            "{error:?}"
        );
    }

    #[test]
    fn is_yes_accepts_y_and_yes_in_any_case() {
        for answer in ["y", "Y", "yes", "Yes", " yes\t"] {
            assert!(is_yes(answer), "{answer:?}");
        }
        for answer in ["", "n", "no", "yess", "y es", "oui"] {
            assert!(!is_yes(answer), "{answer:?}");
        }
    }
}
