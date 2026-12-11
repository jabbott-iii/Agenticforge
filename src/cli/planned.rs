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
//! A plan can hold changes that need the user's consent: a file, or an entry in a client's
//! configuration file, that Agenticforge didn't write, or that the user changed since Agenticforge
//! wrote it, which the plan replaces or removes; and a rule's value that its new text has no name
//! for. The plan marks each one, and the question names them. `--force`, or `y` to that question,
//! agrees to all of them; without either, the plan is refused before anything is written.

use std::collections::btree_map::Entry as Slot;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{BufRead, Write};

use super::{Context, Error, Interaction, Output, read_line};
use crate::catalog::{self, Entry, Kind};
use crate::clients::{self, Client, ServerEntry};
use crate::install::{
    self, Change, Config, ConfigEdit, ConfigFormat, ConfigKey, Dropped, Expected, Holds, Installed,
    MergeError, Plan, Project, RECORD, Record, RelPath, RuleText, Written, fnv1a, general_hash,
};

/// The question asked before a plan that needs no consent is applied.
const APPLY: &str = "Apply this plan? [y/N] ";

/// What the question names when the plan drops values a project filled in.
const DROP: &str = "dropping the values listed";

/// How far an edit to a configuration file is indented under the file's line in the plan: past
/// the action and the two spaces on each side of it.
const EDIT_INDENT: usize = ACTION_WIDTH + 6;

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

/// What the record keeps as the source of `entry`: this binary's Doctrina commit for a rule or a
/// skill, and the version of its module for an agent or an MCP server.
pub(super) fn source(entry: &Entry) -> Result<&'static str, Error> {
    if !entry.kind.is_module() {
        return Ok(catalog::DOCTRINA_COMMIT);
    }
    catalog::MODULES
        .iter()
        .find(|module| module.name == entry.name && module.kind.kind() == entry.kind)
        .map(|module| module.version)
        .ok_or(Error::Module(entry.number))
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

/// Why a file, or an entry in a configuration file, in a plan needs the user's consent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Conflict {
    /// The file or the entry exists, and the record doesn't list it, so the user wrote it. The
    /// plan creates it, which the checks refuse, unless the user agrees.
    NotWritten,
    /// The record lists the file or the entry, and the user changed it since Agenticforge wrote
    /// it. The plan replaces or removes it.
    Changed,
}

/// The edits a plan makes to clients' configuration files, by file, with each file read once, as
/// the plan found it.
#[derive(Debug, Default)]
pub(super) struct Edits {
    /// Each file read, with whether it exists, and the edits to it, in order.
    files: BTreeMap<RelPath, Edited>,
}

/// A configuration file a plan read, and the edits it makes to it.
#[derive(Debug)]
struct Edited {
    /// The file as the plan found it, or an empty one when it doesn't exist.
    config: Config,
    /// Whether the file exists.
    exists: bool,
    /// The edits, in order.
    edits: Vec<ConfigEdit>,
}

impl Edits {
    /// The file at `path`, read the first time it is asked for.
    fn file(&mut self, project: &Project, path: &RelPath) -> Result<&mut Edited, Error> {
        Ok(match self.files.entry(path.clone()) {
            Slot::Occupied(slot) => slot.into_mut(),
            Slot::Vacant(slot) => slot.insert(Edited {
                exists: project.contains(path).map_err(Error::Project)?,
                config: project.read_config(path).map_err(Error::Project)?,
                edits: Vec::new(),
            }),
        })
    }

    /// The hash of the entry at `key` in the file at `path`, as the plan found it, or `None` when
    /// there is none.
    pub(super) fn hash_at(
        &mut self,
        project: &Project,
        path: &RelPath,
        key: &ConfigKey,
    ) -> Result<Option<u64>, Error> {
        Ok(self.file(project, path)?.config.hash_at(key))
    }

    /// Adds `edit` to the edits of the file at `path`, if it changes the file as the plan found
    /// it.
    pub(super) fn push(
        &mut self,
        project: &Project,
        path: &RelPath,
        edit: ConfigEdit,
    ) -> Result<(), Error> {
        let file = self.file(project, path)?;
        if file.config.changes(&edit) {
            file.edits.push(edit);
        }
        Ok(())
    }

    /// Adds the bridge that has Gemini CLI read `AGENTS.md`, for a project that uses `clients`,
    /// unless the project's settings have it already.
    pub(super) fn bridge(
        &mut self,
        project: &Project,
        clients: &BTreeSet<Client>,
    ) -> Result<(), Error> {
        match clients::agents_md_bridge(clients).map_err(Error::Clients)? {
            Some((path, edit)) => self.push(project, &path, edit),
            None => Ok(()),
        }
    }

    /// Whether no file has an edit.
    pub(super) fn is_empty(&self) -> bool {
        self.files.values().all(|file| file.edits.is_empty())
    }

    /// Adds a change to `planned` for each file with edits, in the order of their paths, and notes
    /// each file among them that doesn't exist, which the plan creates, and each JSON file that
    /// does, which it writes again.
    pub(super) fn finish(self, planned: &mut Planned) {
        for (path, file) in self.files {
            if file.edits.is_empty() {
                continue;
            }
            if !file.exists {
                planned.created.insert(path.clone());
            } else if ConfigFormat::of(&path) == Some(ConfigFormat::Json) {
                planned.rewritten.push(path.clone());
            }
            planned.plan.changes.push(Change::EditConfig {
                path,
                edits: file.edits,
            });
        }
    }
}

/// The entries in clients' configuration files that the record keeps for an installed entry: the
/// hash of each, by the file's path and the entry's key.
pub(super) type Settings = BTreeMap<(String, ConfigKey), u64>;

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
    /// The entries in configuration files that need the user's consent, by file and key, and
    /// why.
    pub(super) entry_conflicts: BTreeMap<(RelPath, ConfigKey), Conflict>,
    /// The configuration files that the plan edits and that don't exist, which it creates.
    pub(super) created: BTreeSet<RelPath>,
    /// The JSON files that exist and that the plan edits, which it writes again from what they
    /// hold.
    pub(super) rewritten: Vec<RelPath>,
    /// The rules whose replacement keeps the values the project filled in.
    pub(super) merged: BTreeSet<RelPath>,
    /// For each rule whose new text lacks a name for a value the project filled in, those
    /// values, which the update drops only when the user agrees.
    pub(super) dropped: Vec<(RelPath, Vec<Dropped>)>,
}

impl Planned {
    /// A plan with no changes yet, for a project that uses `clients`, with `note` printed above
    /// it.
    pub(super) fn new(clients: BTreeSet<Client>, note: Option<String>) -> Self {
        Self {
            clients,
            note,
            plan: Plan::default(),
            conflicts: BTreeMap::new(),
            entry_conflicts: BTreeMap::new(),
            created: BTreeSet::new(),
            rewritten: Vec::new(),
            merged: BTreeSet::new(),
            dropped: Vec::new(),
        }
    }

    /// Plans the entries that register `entry`, if it is an MCP server, in the configuration files
    /// of the clients this plan's project uses, adding their edits to `edits`, and returns the
    /// entries the record will keep for it. `recorded` holds those it keeps now.
    ///
    /// An entry the record doesn't keep is added, and an entry where it goes that Agenticforge
    /// didn't write is a conflict. An entry the record keeps stays as it is, unless the entry is
    /// `behind`, from another version of its module: then it is brought to what `entry` registers
    /// now, or added again if the user removed it, and one the user changed is a conflict.
    pub(super) fn settings(
        &mut self,
        edits: &mut Edits,
        project: &Project,
        entry: &Entry,
        recorded: &Settings,
        behind: bool,
    ) -> Result<Settings, Error> {
        let mut settings = recorded.clone();
        for server in clients::server_entries(entry, &self.clients).map_err(Error::Clients)? {
            let ServerEntry { path, key, fields } = server;
            let slot = (path.as_str().to_owned(), key.clone());
            let was = recorded.get(&slot).copied();
            // Only an entry that may change needs its file read.
            if was.is_some() && !behind {
                continue;
            }
            let new = fields.hash();
            let found = edits.hash_at(project, &path, &key)?;
            settings.insert(slot, new);
            let holds = match (was, found) {
                (_, None) => Holds::Nothing,
                (None, Some(_)) => {
                    let conflict = (path.clone(), key.clone());
                    self.entry_conflicts.insert(conflict, Conflict::NotWritten);
                    Holds::Nothing
                }
                // An entry that already holds what the update would write stays as it is.
                (Some(_), Some(found)) if found == new => continue,
                (Some(was), Some(found)) => {
                    if found != was {
                        let conflict = (path.clone(), key.clone());
                        self.entry_conflicts.insert(conflict, Conflict::Changed);
                    }
                    Holds::Hash(was)
                }
            };
            edits.push(project, &path, ConfigEdit::Set { key, fields, holds })?;
        }
        Ok(settings)
    }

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

    /// The plan, with each file and each entry that needs consent replaced or removed, whatever it
    /// holds.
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
            Change::EditConfig { path, edits } => Change::EditConfig {
                path: path.clone(),
                edits: edits
                    .iter()
                    .map(|edit| self.agreed_edit(path, edit))
                    .collect(),
            },
            other => other.clone(),
        });
        Plan {
            changes: changes.collect(),
        }
    }

    /// `edit` to the file at `path`, replacing or removing its entry whatever it holds when it
    /// needs consent.
    fn agreed_edit(&self, path: &RelPath, edit: &ConfigEdit) -> ConfigEdit {
        if self.entry_conflict(path, edit).is_none() {
            return edit.clone();
        }
        match edit {
            ConfigEdit::Set { key, fields, .. } => ConfigEdit::Set {
                key: key.clone(),
                fields: fields.clone(),
                holds: Holds::Anything,
            },
            ConfigEdit::Remove { key, .. } => ConfigEdit::Remove {
                key: key.clone(),
                holds: Holds::Anything,
            },
            ConfigEdit::AddItem { .. } => edit.clone(),
        }
    }

    /// Why `edit` to the file at `path` needs consent, if it does.
    fn entry_conflict(&self, path: &RelPath, edit: &ConfigEdit) -> Option<Conflict> {
        self.entry_conflicts
            .get(&(path.clone(), edit.key().clone()))
            .copied()
    }

    /// The plan to apply without the user's consent. A file or an entry the user changed, and a
    /// value the update drops, refuse it here; a file or an entry Agenticforge didn't write is
    /// still created, which the checks refuse.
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
                | Change::UpdateBlock { .. }
                | Change::EditConfig { .. } => Error::Project(install::Error::Changed(path)),
            });
        }
        for change in &self.plan.changes {
            let Change::EditConfig { path, edits } = change else {
                continue;
            };
            for edit in edits {
                if self.entry_conflict(path, edit) != Some(Conflict::Changed) {
                    continue;
                }
                let (path, key) = (path.clone(), edit.key().clone());
                return Err(match edit {
                    ConfigEdit::Remove { .. } => Error::RemovesEntry { path, key },
                    ConfigEdit::Set { .. } | ConfigEdit::AddItem { .. } => {
                        Error::Project(install::Error::Entry {
                            path,
                            key,
                            problem: install::EntryProblem::Changed,
                        })
                    }
                });
            }
        }
        if let Some((path, _)) = self.dropped.first() {
            return Err(Error::Drops(path.clone()));
        }
        Ok(self.plan)
    }

    /// The question that asks for consent to this plan, naming what needs it: the files and
    /// entries it replaces, the files and entries it removes, and the values it drops. With
    /// `force`, the consent is given, and the question names nothing.
    fn question(&self, force: bool) -> String {
        if force {
            return APPLY.to_owned();
        }
        let mut consent = Consent::default();
        for change in &self.plan.changes {
            match change {
                Change::EditConfig { path, edits } => {
                    for edit in edits {
                        if let Some(conflict) = self.entry_conflict(path, edit) {
                            let removes = matches!(edit, ConfigEdit::Remove { .. });
                            consent.add(Thing::Entry, removes, conflict);
                        }
                    }
                }
                Change::CreateFile { .. }
                | Change::ReplaceFile { .. }
                | Change::UpdateBlock { .. }
                | Change::RemoveFile { .. } => {
                    if let Some(&conflict) = self.conflicts.get(change.path()) {
                        let removes = matches!(change, Change::RemoveFile { .. });
                        consent.add(Thing::File, removes, conflict);
                    }
                }
            }
        }
        let drops = !self.dropped.is_empty();
        let removes = consent.removed.any();
        let mut needs = Vec::new();
        if consent.replaced.any() {
            // Named with something else, what Agenticforge didn't write is "marked" too.
            let only_not_written = !consent.changed && !removes && !drops;
            let what = consent.replaced.what();
            needs.push(if only_not_written {
                format!("replacing the {what} Agenticforge didn't write")
            } else {
                format!("replacing the {what} marked")
            });
        }
        if removes {
            needs.push(format!("removing the {} marked", consent.removed.what()));
        }
        if drops {
            needs.push(DROP.to_owned());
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
            let conflict = self.conflicts.get(path).copied();
            let action = match change {
                Change::CreateFile { .. } if conflict.is_some() => "replace",
                Change::CreateFile { .. } => "create",
                Change::ReplaceFile { .. } if self.merged.contains(path) => "merge",
                Change::ReplaceFile { .. } => "replace",
                Change::UpdateBlock { .. } => "update block",
                Change::RemoveFile { .. } => "remove",
                Change::EditConfig { .. } if self.created.contains(path) => "create",
                Change::EditConfig { .. } => "edit",
            };
            writeln!(f, "  {action:ACTION_WIDTH$}  {path}{}", mark(conflict))?;
            if let Change::EditConfig { edits, .. } = change {
                for edit in edits {
                    let conflict = self.entry_conflict(path, edit);
                    let line = described(edit, conflict == Some(Conflict::NotWritten));
                    writeln!(f, "{:EDIT_INDENT$}{line}{}", "", mark(conflict))?;
                }
            }
        }
        if !self.rewritten.is_empty() {
            let paths: Vec<String> = self.rewritten.iter().map(ToString::to_string).collect();
            writeln!(
                f,
                "Written again from what they hold, with two-space indentation, which may change \
                 how a number is spelled: {}",
                paths.join(", ")
            )?;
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

/// What a plan replaces or removes that needs consent: files, entries in configuration files, or
/// both.
#[derive(Clone, Copy, Debug, Default)]
struct Things {
    /// Whether files need consent.
    files: bool,
    /// Whether entries need consent.
    entries: bool,
}

impl Things {
    /// Whether anything needs consent.
    const fn any(self) -> bool {
        self.files || self.entries
    }

    /// The words the question uses for what needs consent.
    const fn what(self) -> &'static str {
        match (self.files, self.entries) {
            (true, true) => "files and entries",
            (false, true) => "entries",
            (_, false) => "files",
        }
    }
}

/// A file or an entry in a configuration file.
#[derive(Clone, Copy, Debug)]
enum Thing {
    /// A file.
    File,
    /// An entry in a configuration file.
    Entry,
}

/// What a plan needs consent for, as its question names it.
#[derive(Clone, Copy, Debug, Default)]
struct Consent {
    /// What it replaces.
    replaced: Things,
    /// Whether the user changed something it replaces.
    changed: bool,
    /// What it removes.
    removed: Things,
}

impl Consent {
    /// Adds a `thing` that needs consent because of `conflict`, which the plan removes, or
    /// replaces when `removes` is false.
    fn add(&mut self, thing: Thing, removes: bool, conflict: Conflict) {
        let things = if removes {
            &mut self.removed
        } else {
            self.changed |= conflict == Conflict::Changed;
            &mut self.replaced
        };
        match thing {
            Thing::File => things.files = true,
            Thing::Entry => things.entries = true,
        }
    }
}

/// The line the plan shows for `edit`, under its file's line: what happens to which entry, and
/// for an MCP server's entry, the command a client runs. `replaces` says whether an entry is
/// already where the edit puts one.
fn described(edit: &ConfigEdit, replaces: bool) -> String {
    match edit {
        ConfigEdit::Set { key, fields, holds } => {
            let action = if replaces || *holds != Holds::Nothing {
                "replace"
            } else {
                "add"
            };
            let runs = fields.text("command").map_or_else(String::new, |command| {
                let mut words = vec![command];
                words.extend(
                    fields
                        .list("args")
                        .unwrap_or_default()
                        .iter()
                        .map(String::as_str),
                );
                format!(", which runs {}", words.join(" "))
            });
            format!("{action} {key}{runs}")
        }
        ConfigEdit::Remove { key, .. } => format!("remove {key}"),
        ConfigEdit::AddItem { key, item, .. } => format!("add {item:?} to {key}"),
    }
}

/// The mark the plan shows after a file or an entry that needs consent.
const fn mark(conflict: Option<Conflict>) -> &'static str {
    match conflict {
        Some(Conflict::NotWritten) => "  (Agenticforge didn't write it)",
        Some(Conflict::Changed) => "  (changed since Agenticforge wrote it)",
        None => "",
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
    use crate::install::{Field, Fields};
    use crate::temp_project::TempProject;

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
            entry_conflicts: BTreeMap::new(),
            created: BTreeSet::new(),
            rewritten: Vec::new(),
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
            entry_conflicts: BTreeMap::new(),
            created: BTreeSet::new(),
            rewritten: Vec::new(),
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

    fn key(text: &str) -> ConfigKey {
        ConfigKey::parse(text).unwrap()
    }

    /// The fields of an entry that runs `agenticforge mcp <name>`.
    fn server(name: &str) -> Fields {
        Fields::new(vec![
            ("command", Field::Text("agenticforge".to_owned())),
            ("args", Field::List(vec!["mcp".to_owned(), name.to_owned()])),
        ])
    }

    /// The edit that puts the server `name` under `mcpServers`.
    fn set_server(name: &str, holds: Holds) -> ConfigEdit {
        ConfigEdit::Set {
            key: key(&format!("mcpServers.{name}")),
            fields: server(name),
            holds,
        }
    }

    fn remove_server(name: &str, holds: Holds) -> ConfigEdit {
        ConfigEdit::Remove {
            key: key(&format!("mcpServers.{name}")),
            holds,
        }
    }

    fn bridge() -> ConfigEdit {
        ConfigEdit::AddItem {
            key: key("context.fileName"),
            item: "AGENTS.md",
            missing: &["AGENTS.md", "GEMINI.md"],
        }
    }

    /// A plan that edits two configuration files: one it creates, with a server to add and the
    /// bridge; and one that exists, with a server Agenticforge didn't write to replace, one the
    /// user changed to replace, and one the user changed to remove.
    fn planned_edits() -> Planned {
        let mut planned = Planned::new(BTreeSet::new(), None);
        planned.plan.changes = vec![
            Change::EditConfig {
                path: path(".gemini/settings.json"),
                edits: vec![set_server("a", Holds::Nothing), bridge()],
            },
            Change::EditConfig {
                path: path(".mcp.json"),
                edits: vec![
                    set_server("b", Holds::Nothing),
                    set_server("c", Holds::Hash(1)),
                    remove_server("d", Holds::Hash(2)),
                ],
            },
            Change::UpdateBlock {
                path: path("AGENTS.md"),
                block: String::new(),
            },
        ];
        planned.created.insert(path(".gemini/settings.json"));
        planned.rewritten.push(path(".mcp.json"));
        planned.entry_conflicts = [
            (
                (path(".mcp.json"), key("mcpServers.b")),
                Conflict::NotWritten,
            ),
            ((path(".mcp.json"), key("mcpServers.c")), Conflict::Changed),
            ((path(".mcp.json"), key("mcpServers.d")), Conflict::Changed),
        ]
        .into();
        planned
    }

    #[test]
    fn shows_each_edit_under_its_file_and_marks_each_entry_that_needs_consent() {
        assert_eq!(
            planned_edits().to_string(),
            "Clients: none\n\
             Plan:\n  \
             create        .gemini/settings.json\n                  \
             add mcpServers.a, which runs agenticforge mcp a\n                  \
             add \"AGENTS.md\" to context.fileName\n  \
             edit          .mcp.json\n                  \
             replace mcpServers.b, which runs agenticforge mcp b  (Agenticforge didn't write \
             it)\n                  \
             replace mcpServers.c, which runs agenticforge mcp c  (changed since Agenticforge \
             wrote it)\n                  \
             remove mcpServers.d  (changed since Agenticforge wrote it)\n  \
             update block  AGENTS.md\n\
             Written again from what they hold, with two-space indentation, which may change how \
             a number is spelled: .mcp.json\n"
        );
    }

    /// A writer with room for `room` bytes, which fails once a write needs more.
    struct Full {
        room: usize,
    }

    impl fmt::Write for Full {
        fn write_str(&mut self, text: &str) -> fmt::Result {
            self.room = self.room.checked_sub(text.len()).ok_or(fmt::Error)?;
            Ok(())
        }
    }

    #[test]
    fn writing_the_plan_fails_as_soon_as_the_writer_has_no_room() {
        use std::fmt::Write as _;
        let mut planned = planned_edits();
        planned
            .dropped
            .push((path("d"), vec![dropped("Toolchain", " Rust 1.100.0")]));
        let text = planned.to_string();
        assert!(
            text.ends_with(
                "a number is spelled: .mcp.json\n\
                 Values dropped from d, which the new rule has no name for:\n  \
                 - **Toolchain:** Rust 1.100.0\n"
            ),
            "{text}"
        );
        for room in 0..text.len() {
            assert_eq!(
                write!(Full { room }, "{planned}"),
                Err(fmt::Error),
                "{room}"
            );
        }
        assert_eq!(write!(Full { room: text.len() }, "{planned}"), Ok(()));
    }

    #[test]
    fn describes_an_entry_without_a_command_or_its_arguments() {
        let edit = |fields| ConfigEdit::Set {
            key: key("a.b"),
            fields,
            holds: Holds::Nothing,
        };
        let no_command = Fields::new(vec![("type", Field::Text("stdio".to_owned()))]);
        assert_eq!(described(&edit(no_command), false), "add a.b");
        let no_args = Fields::new(vec![("command", Field::Text("tool".to_owned()))]);
        assert_eq!(described(&edit(no_args), false), "add a.b, which runs tool");
        let replaced = ConfigEdit::Set {
            key: key("a.b"),
            fields: server("x"),
            holds: Holds::Anything,
        };
        assert_eq!(
            described(&replaced, false),
            "replace a.b, which runs agenticforge mcp x"
        );
    }

    #[test]
    fn agreed_replaces_or_removes_each_entry_that_needs_consent_whatever_it_holds() {
        let agreed = planned_edits().agreed();
        assert_eq!(agreed.changes[0], planned_edits().plan.changes[0]);
        assert_eq!(
            agreed.changes[1],
            Change::EditConfig {
                path: path(".mcp.json"),
                edits: vec![
                    set_server("b", Holds::Anything),
                    set_server("c", Holds::Anything),
                    remove_server("d", Holds::Anything),
                ],
            }
        );
        // The bridge never needs consent, so it stays as it is even when its key is marked.
        let mut marked = planned_edits();
        marked.entry_conflicts.insert(
            (path(".gemini/settings.json"), key("context.fileName")),
            Conflict::Changed,
        );
        assert_eq!(marked.agreed().changes[0], planned_edits().plan.changes[0]);
    }

    #[test]
    fn without_consent_a_changed_entry_refuses_the_plan() {
        let error = planned_edits().without_consent().unwrap_err();
        assert!(
            matches!(
                &error,
                Error::Project(install::Error::Entry {
                    path,
                    key,
                    problem: install::EntryProblem::Changed,
                }) if path.as_str() == ".mcp.json" && key.to_string() == "mcpServers.c"
            ),
            "{error:?}"
        );
        let mut removal = planned_edits();
        removal
            .entry_conflicts
            .remove(&(path(".mcp.json"), key("mcpServers.c")));
        let error = removal.without_consent().unwrap_err();
        assert!(
            matches!(
                &error,
                Error::RemovesEntry { path, key }
                    if path.as_str() == ".mcp.json" && key.to_string() == "mcpServers.d"
            ),
            "{error:?}"
        );
        let mut not_written = planned_edits();
        not_written
            .entry_conflicts
            .retain(|_, conflict| *conflict == Conflict::NotWritten);
        assert_eq!(
            not_written.without_consent().unwrap(),
            planned_edits().plan,
            "an entry Agenticforge didn't write stays an addition, which the checks refuse"
        );
    }

    #[test]
    fn the_question_names_the_entries_and_files_the_plan_needs_consent_for() {
        let mut planned = planned_edits();
        assert_eq!(planned.question(true), "Apply this plan? [y/N] ");
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the entries marked and removing the entries marked? \
             [y/N] "
        );
        let changed = planned.entry_conflicts.clone();
        planned
            .entry_conflicts
            .retain(|_, conflict| *conflict == Conflict::NotWritten);
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the entries Agenticforge didn't write? [y/N] "
        );
        planned.plan.changes.push(create("x"));
        planned.conflicts.insert(path("x"), Conflict::NotWritten);
        assert_eq!(
            planned.question(false),
            "Apply this plan, replacing the files and entries Agenticforge didn't write? [y/N] "
        );
        planned.entry_conflicts = changed;
        planned
            .entry_conflicts
            .retain(|(_, key), _| key.to_string() == "mcpServers.d");
        planned.conflicts.clear();
        assert_eq!(
            planned.question(false),
            "Apply this plan, removing the entries marked? [y/N] "
        );
        planned.plan.changes.push(remove("y", Expected::Hash(1)));
        planned.conflicts.insert(path("y"), Conflict::Changed);
        assert_eq!(
            planned.question(false),
            "Apply this plan, removing the files and entries marked? [y/N] "
        );
    }

    #[test]
    fn the_source_is_the_doctrina_commit_or_the_version_of_the_module() {
        assert_eq!(
            source(catalog::find(19).unwrap()).unwrap(),
            catalog::DOCTRINA_COMMIT
        );
        assert_eq!(
            source(catalog::find(33).unwrap()).unwrap(),
            catalog::DOCTRINA_COMMIT
        );
        for module in catalog::MODULES {
            let entry = catalog::ENTRIES
                .iter()
                .find(|entry| entry.name == module.name && entry.kind == module.kind.kind())
                .unwrap();
            assert_eq!(source(entry).unwrap(), module.version, "{}", module.name);
        }
        let doctrina = catalog::find(39).unwrap();
        for entry in [
            Entry {
                name: "missing",
                ..*doctrina
            },
            Entry {
                kind: Kind::Agent,
                ..*doctrina
            },
        ] {
            let error = source(&entry).unwrap_err();
            assert!(matches!(error, Error::Module(39)), "{error:?}");
        }
    }

    /// Plans the entries of the MCP server `doctrina` in `project`, which uses no client, so
    /// only in `.mcp.json`, as the record keeps them in `recorded` and from another version when
    /// `behind`. Returns the plan of the edits, and the entries the record will keep.
    fn plan_doctrina(
        project: &TempProject,
        recorded: &Settings,
        behind: bool,
    ) -> Result<(Planned, Settings), Error> {
        let doctrina = catalog::find(39).unwrap();
        assert_eq!(doctrina.name, "doctrina");
        let mut planned = Planned::new(BTreeSet::new(), None);
        let mut edits = Edits::default();
        let project = Project::new(project.root());
        let settings = planned.settings(&mut edits, &project, doctrina, recorded, behind)?;
        edits.finish(&mut planned);
        Ok((planned, settings))
    }

    /// The entries the record keeps for `doctrina` with its entry in `.mcp.json` at `hash`.
    fn kept(hash: u64) -> Settings {
        [((".mcp.json".to_owned(), key("mcpServers.doctrina")), hash)].into()
    }

    /// `.mcp.json` with `doctrina` running `command`.
    fn mcp_json(command: &str) -> String {
        format!("{{\"mcpServers\": {{\"doctrina\": {{\"command\": \"{command}\"}}}}}}")
    }

    fn edit_mcp_json(edit: ConfigEdit) -> Vec<Change> {
        vec![Change::EditConfig {
            path: path(".mcp.json"),
            edits: vec![edit],
        }]
    }

    #[test]
    fn settings_adds_each_entry_the_record_lacks() {
        let new = server("doctrina").hash();
        let project = TempProject::new();
        let (planned, settings) = plan_doctrina(&project, &Settings::new(), false).unwrap();
        assert_eq!(settings, kept(new));
        assert_eq!(
            planned.plan.changes,
            edit_mcp_json(set_server("doctrina", Holds::Nothing))
        );
        assert!(planned.entry_conflicts.is_empty());
        assert_eq!(planned.created, [path(".mcp.json")].into());
        assert_eq!(planned.rewritten, [] as [RelPath; 0]);

        project.write(".mcp.json", &mcp_json("theirs"));
        let (planned, settings) = plan_doctrina(&project, &Settings::new(), false).unwrap();
        assert_eq!(settings, kept(new));
        assert_eq!(
            planned.plan.changes,
            edit_mcp_json(set_server("doctrina", Holds::Nothing))
        );
        assert_eq!(
            planned.entry_conflicts,
            [(
                (path(".mcp.json"), key("mcpServers.doctrina")),
                Conflict::NotWritten
            )]
            .into()
        );
        assert_eq!(planned.rewritten, [path(".mcp.json")]);
        assert!(planned.created.is_empty());
    }

    #[test]
    fn settings_leaves_each_entry_the_record_keeps_without_reading_its_file() {
        let project = TempProject::new();
        project.write(".mcp.json", "{ // not JSON that can be edited\n}");
        let (planned, settings) = plan_doctrina(&project, &kept(7), false).unwrap();
        assert_eq!(settings, kept(7));
        assert_eq!(planned.plan.changes, [] as [Change; 0]);
        assert!(planned.entry_conflicts.is_empty());
        let error = plan_doctrina(&project, &kept(7), true).unwrap_err();
        assert!(
            matches!(&error, Error::Project(install::Error::Config { path, .. }) if path.as_str() == ".mcp.json"),
            "{error:?}"
        );
    }

    #[test]
    fn settings_brings_each_entry_of_an_older_version_to_this_one() {
        let new = server("doctrina").hash();
        let was = fnv1a(br#"{"command":"old"}"#);
        let project = TempProject::new();
        // The user removed it: it is added again.
        let (planned, settings) = plan_doctrina(&project, &kept(was), true).unwrap();
        assert_eq!(settings, kept(new));
        assert_eq!(
            planned.plan.changes,
            edit_mcp_json(set_server("doctrina", Holds::Nothing))
        );
        // It holds what the older version wrote: it is replaced.
        project.write(".mcp.json", &mcp_json("old"));
        let (planned, settings) = plan_doctrina(&project, &kept(was), true).unwrap();
        assert_eq!(settings, kept(new));
        assert_eq!(
            planned.plan.changes,
            edit_mcp_json(set_server("doctrina", Holds::Hash(was)))
        );
        assert!(planned.entry_conflicts.is_empty());
        // The user changed it: it is replaced only with consent.
        project.write(".mcp.json", &mcp_json("theirs"));
        let (planned, _) = plan_doctrina(&project, &kept(was), true).unwrap();
        assert_eq!(
            planned.plan.changes,
            edit_mcp_json(set_server("doctrina", Holds::Hash(was)))
        );
        assert_eq!(
            planned.entry_conflicts,
            [(
                (path(".mcp.json"), key("mcpServers.doctrina")),
                Conflict::Changed
            )]
            .into()
        );
        // It holds what this version writes already: only the record changes.
        let text = Config::parse(ConfigFormat::Json, None)
            .map(|mut config| {
                config
                    .edit(&set_server("doctrina", Holds::Nothing))
                    .unwrap();
                config.into_text()
            })
            .unwrap();
        project.write(".mcp.json", &text);
        let (planned, settings) = plan_doctrina(&project, &kept(was), true).unwrap();
        assert_eq!(settings, kept(new));
        assert_eq!(planned.plan.changes, [] as [Change; 0]);
        assert!(planned.entry_conflicts.is_empty());
    }

    #[test]
    fn the_bridge_is_planned_only_for_gemini_cli_and_only_once() {
        let project = TempProject::new();
        let root = Project::new(project.root());
        let mut edits = Edits::default();
        edits
            .bridge(&root, &BTreeSet::from([Client::ClaudeCode]))
            .unwrap();
        assert!(edits.is_empty());
        let gemini = BTreeSet::from([Client::GeminiCli]);
        edits.bridge(&root, &gemini).unwrap();
        assert!(!edits.is_empty());
        let mut planned = Planned::new(gemini.clone(), None);
        edits.finish(&mut planned);
        assert_eq!(
            planned.plan.changes,
            [Change::EditConfig {
                path: path(".gemini/settings.json"),
                edits: vec![bridge()],
            }]
        );

        project.write(
            ".gemini/settings.json",
            r#"{"context": {"fileName": ["AGENTS.md"]}}"#,
        );
        let mut edits = Edits::default();
        edits.bridge(&root, &gemini).unwrap();
        assert!(edits.is_empty());
        let mut planned = Planned::new(gemini, None);
        edits.finish(&mut planned);
        assert!(
            planned.plan.changes.is_empty(),
            "a file read with no edits has no change"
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
