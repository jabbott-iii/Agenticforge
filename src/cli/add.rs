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

//! `agenticforge add`, which also runs for the numbers typed at the prompt: it plans the entries
//! against the record of installed entries, prints the plan, asks, and writes.
//!
//! `add` never changes a file that the record lists, so a rule whose **Project details** the user
//! filled in stays as it is; bringing installed entries to a newer Doctrina commit is
//! `agenticforge update`'s job, in task M3.2. It creates the files the record doesn't list: the
//! new entries' files, and the bridges that a client found since then needs for the entries
//! already installed. The `AGENTS.md` block lists every installed entry, and the record is written
//! last, after the files it lists.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{BufRead, Write};

use super::args::Add;
use super::{Context, Error, Interaction, Output, read_line};
use crate::catalog::{self, Entry};
use crate::clients::{self, Client};
use crate::install::{Change, Expected, Installed, Plan, Project, RECORD, Record, RelPath, fnv1a};

/// The question asked before a plan is applied.
const APPLY: &str = "Apply this plan? [y/N] ";

/// The question asked before a plan that replaces files Agenticforge didn't write is applied.
const APPLY_AND_REPLACE: &str =
    "Apply this plan, replacing the files Agenticforge didn't write? [y/N] ";

/// What `add` prints once the plan is applied.
const DONE: &str = "Done.\n";

/// What `add` prints when every entry named is installed and nothing would change.
const NOTHING: &str = "Nothing to add: every entry named is already installed.\n";

/// The width of the widest action a plan line names, `update block`.
const ACTION_WIDTH: usize = 12;

/// Adds the entries `add` names to the project in `context`, writing what it prints to `output`.
///
/// It looks up every number first, so an invalid one writes nothing. It prints the plan before it
/// writes anything, checks the plan against the project, then asks, unless `--yes` was given.
pub(super) fn add<I: BufRead, O: Write, E: Write>(
    add: &Add,
    mut context: Context<I>,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let requested = add
        .numbers
        .iter()
        .map(|&number| catalog::find(number))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Error::Catalog)?;
    let project = &context.project;
    let Some(planned) = plan(project, &requested, &add.clients)? else {
        return output.result(NOTHING).map_err(Error::Output);
    };
    output.result(&planned.to_string()).map_err(Error::Output)?;
    // Refuse a plan that can't be applied before asking about it.
    let agreed = planned.agreed();
    project.check(&agreed).map_err(Error::Project)?;
    let replace = if add.yes {
        add.force
    } else {
        if context.interaction == Interaction::Script {
            return Err(Error::NeedsYes);
        }
        let question = if planned.conflicts.is_empty() || add.force {
            APPLY
        } else {
            APPLY_AND_REPLACE
        };
        output.result(question).map_err(Error::Output)?;
        let answer = read_line(&mut context.input)?;
        if !answer.as_deref().is_some_and(is_yes) {
            return Err(Error::Declined);
        }
        true
    };
    let plan = if replace { agreed } else { planned.plan };
    // Without consent to replace them, a file Agenticforge didn't write refuses the plan here.
    project.check(&plan).map_err(Error::Project)?;
    project.apply(&plan).map_err(Error::Apply)?;
    output.result(DONE).map_err(Error::Output)
}

/// Whether `answer` agrees: `y` or `yes`, in any case, with spaces around it or not.
fn is_yes(answer: &str) -> bool {
    let answer = answer.trim();
    answer.eq_ignore_ascii_case("y") || answer.eq_ignore_ascii_case("yes")
}

/// What `add` will do, as it prints it before asking.
#[derive(Debug)]
struct Planned {
    /// The clients the project uses: those it has markers for, those the record lists, and those
    /// named with `--client`.
    clients: BTreeSet<Client>,
    /// The entries named that were installed already, which keep their files.
    installed: Vec<&'static Entry>,
    /// The changes, with a [`Change::CreateFile`] for each file that exists but that
    /// Agenticforge didn't write.
    plan: Plan,
    /// The files that exist but that Agenticforge didn't write, which it replaces only with
    /// the user's consent.
    conflicts: BTreeSet<RelPath>,
}

impl Planned {
    /// The plan, with each file Agenticforge didn't write replaced instead of created.
    fn agreed(&self) -> Plan {
        let changes = self.plan.changes.iter().map(|change| match change {
            Change::CreateFile { path, content } if self.conflicts.contains(path) => {
                Change::ReplaceFile {
                    path: path.clone(),
                    content: content.clone(),
                    expected: Expected::Anything,
                }
            }
            other => other.clone(),
        });
        Plan {
            changes: changes.collect(),
        }
    }
}

impl fmt::Display for Planned {
    /// Writes the clients, the entries named that were installed already, and each change: what
    /// happens, and to which path. A file Agenticforge didn't write is marked.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let clients: Vec<&str> = self.clients.iter().map(|client| client.name()).collect();
        if clients.is_empty() {
            f.write_str("Clients: none\n")?;
        } else {
            writeln!(f, "Clients: {}", clients.join(", "))?;
        }
        if !self.installed.is_empty() {
            let names: Vec<&str> = self.installed.iter().map(|entry| entry.name).collect();
            writeln!(
                f,
                "Already installed, left as they are: {}",
                names.join(", ")
            )?;
        }
        f.write_str("Plan:\n")?;
        for change in &self.plan.changes {
            let path = change.path();
            let conflict = self.conflicts.contains(path);
            let action = match change {
                Change::CreateFile { .. } if conflict => "replace",
                Change::CreateFile { .. } => "create",
                Change::ReplaceFile { .. } => "replace",
                Change::UpdateBlock { .. } => "update block",
            };
            write!(f, "  {action:ACTION_WIDTH$}  {path}")?;
            if conflict {
                f.write_str("  (Agenticforge didn't write it)")?;
            }
            f.write_str("\n")?;
        }
        Ok(())
    }
}

/// Plans adding `requested` to `project`, with the clients `named` added to those it uses.
/// Returns `None` when nothing would change: every entry is installed, no file is missing, and
/// the record would stay as it is.
fn plan(
    project: &Project,
    requested: &[&'static Entry],
    named: &BTreeSet<Client>,
) -> Result<Option<Planned>, Error> {
    let record_path = RelPath::fixed(RECORD).map_err(Error::Path)?;
    let text = project.read(&record_path).map_err(Error::Project)?;
    let record = match &text {
        Some(text) => Record::parse(text).map_err(Error::Record)?,
        None => Record::default(),
    };
    let mut entries = recorded_entries(&record)?;
    let mut clients = recorded_clients(&record)?;
    clients.extend(clients::detect(project).map_err(Error::Clients)?);
    clients.extend(named);

    let mut installed = Vec::new();
    for entry in requested {
        if entries.insert(entry.number, entry).is_some() {
            installed.push(*entry);
        }
    }
    let mut next = Record {
        clients: clients
            .iter()
            .map(|client| client.name().to_owned())
            .collect(),
        entries: record.entries.clone(),
    };
    let mut changes = Vec::new();
    for entry in entries.values() {
        let recorded = record.entries.get(&entry.number);
        // An entry from another Doctrina commit keeps its files as they are, so that its copies
        // stay alike; `update` brings it, and any bridge it lacks, to this commit (M3.2).
        if recorded.is_some_and(|recorded| recorded.commit != catalog::DOCTRINA_COMMIT) {
            continue;
        }
        let mut files = recorded.map_or_else(BTreeMap::new, |recorded| recorded.files.clone());
        for (path, text) in clients::files(entry, &clients).map_err(Error::Clients)? {
            if files.contains_key(path.as_str()) {
                continue;
            }
            files.insert(path.as_str().to_owned(), fnv1a(text.as_bytes()));
            changes.push(Change::CreateFile {
                path,
                content: text.to_owned(),
            });
        }
        next.entries.insert(
            entry.number,
            Installed {
                kind: entry.kind.name().to_owned(),
                name: entry.name.to_owned(),
                commit: catalog::DOCTRINA_COMMIT.to_owned(),
                files,
            },
        );
    }
    if changes.is_empty() && next == record {
        return Ok(None);
    }

    let mut conflicts = BTreeSet::new();
    for change in &changes {
        let path = change.path();
        if project.contains(path).map_err(Error::Project)? {
            conflicts.insert(path.clone());
        }
    }
    let all: Vec<&Entry> = entries.values().copied().collect();
    changes.push(clients::block_update(&all).map_err(Error::Clients)?);
    let content = next.to_string();
    changes.push(match text {
        None => Change::CreateFile {
            path: record_path,
            content,
        },
        Some(text) => Change::ReplaceFile {
            path: record_path,
            content,
            expected: Expected::Hash(fnv1a(text.as_bytes())),
        },
    });
    Ok(Some(Planned {
        clients,
        installed,
        plan: Plan { changes },
        conflicts,
    }))
}

/// The catalog's entry for each entry the record lists, by number.
fn recorded_entries(record: &Record) -> Result<BTreeMap<u32, &'static Entry>, Error> {
    let mut entries = BTreeMap::new();
    for (&number, recorded) in &record.entries {
        let entry = catalog::find(number)
            .ok()
            .filter(|entry| entry.kind.name() == recorded.kind && entry.name == recorded.name)
            .ok_or_else(|| Error::RecordedEntry {
                number,
                kind: recorded.kind.clone(),
                name: recorded.name.clone(),
            })?;
        entries.insert(number, entry);
    }
    Ok(entries)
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

#[cfg(test)]
mod tests {

    use super::super::{Exit, run};
    use super::*;
    use crate::temp_project::TempProject;

    /// The rule `rust`, the rule `writing`, and the skill `next-task`, which each have one file.
    const RUST: u32 = 19;
    const WRITING: u32 = 25;
    const NEXT_TASK: u32 = 33;

    /// Runs `agenticforge` with `args` in `project`, as `interaction` says, with `input` typed,
    /// and returns how it ended and what it wrote to each stream.
    fn run_in(
        project: &TempProject,
        interaction: Interaction,
        args: &[&str],
        input: &str,
    ) -> (Exit, String, String) {
        let context = Context {
            input: input.as_bytes(),
            interaction,
            project: Project::new(project.root()),
        };
        run_with_context(args, context)
    }

    fn run_with_context<I: BufRead>(args: &[&str], context: Context<I>) -> (Exit, String, String) {
        let mut output = Output::new(Vec::new(), Vec::new());
        let exit = run(
            args.iter().map(std::ffi::OsString::from),
            context,
            &mut output,
        );
        let (stdout, stderr) = output.into_parts();
        (
            exit,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    /// Runs `args` with no one to ask.
    fn script(project: &TempProject, args: &[&str]) -> (Exit, String, String) {
        run_in(project, Interaction::Script, args, "")
    }

    fn entry(number: u32) -> &'static Entry {
        catalog::find(number).unwrap()
    }

    /// The text of the only file of the entry with `number`.
    fn text(number: u32) -> &'static str {
        entry(number).files[0].text
    }

    /// The line of the record for the file at `path` with the text of entry `number`.
    fn file_line(path: &str, number: u32) -> String {
        format!("  {path} {:016x}\n", fnv1a(text(number).as_bytes()))
    }

    /// The record's first line.
    fn header() -> &'static str {
        "# The entries Agenticforge installed in this project. Agenticforge writes this file; \
         don't edit it.\n"
    }

    fn entry_line(number: u32) -> String {
        let entry = entry(number);
        format!(
            "{number} {} {} {}\n",
            entry.kind,
            entry.name,
            catalog::DOCTRINA_COMMIT
        )
    }

    /// The `AGENTS.md` that lists `numbers`, as a new file.
    fn agents_md(numbers: &[u32]) -> String {
        let entries: Vec<&Entry> = numbers.iter().map(|&number| entry(number)).collect();
        format!(
            "<!-- agenticforge:begin -->\n{}<!-- agenticforge:end -->\n",
            clients::block(&entries)
        )
    }

    fn read(project: &TempProject, path: &str) -> String {
        std::fs::read_to_string(project.path(path)).unwrap()
    }

    const NEEDS_YES: &str = "error: nothing was written, because no one can be asked: standard \
                             input or standard output isn't a terminal\n\
                             Pass `--yes` to apply the plan without asking.\n";

    const DECLINED: &str = "error: the plan wasn't applied, so nothing was written\n\
                            Run the command again to make another plan.\n";

    #[test]
    fn adds_a_rule_and_a_skill_to_an_empty_project() {
        let project = TempProject::new();
        assert_eq!(
            script(&project, &["add", "33", "19", "--yes"]),
            (
                Exit::Success,
                "Clients: none\n\
                 Plan:\n  \
                 create        .claude/rules/rust.md\n  \
                 create        .agents/skills/next-task/SKILL.md\n  \
                 update block  AGENTS.md\n  \
                 create        .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(read(&project, ".claude/rules/rust.md"), text(RUST));
        assert_eq!(
            read(&project, ".agents/skills/next-task/SKILL.md"),
            text(NEXT_TASK)
        );
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[RUST, NEXT_TASK]));
        assert_eq!(
            read(&project, ".agenticforge/installed"),
            format!(
                "{}clients\n{}{}{}{}",
                header(),
                entry_line(RUST),
                file_line(".claude/rules/rust.md", RUST),
                entry_line(NEXT_TASK),
                file_line(".agents/skills/next-task/SKILL.md", NEXT_TASK),
            )
        );
        assert!(!project.path(".claude/skills").exists());
    }

    #[test]
    fn adds_claude_code_s_bridge_for_its_markers_or_its_flag() {
        let marked = TempProject::new();
        marked.write("CLAUDE.md", "# Notes\n");
        let named = TempProject::new();
        let runs = [
            (&marked, script(&marked, &["add", "33", "--yes"])),
            (
                &named,
                script(&named, &["add", "33", "--yes", "--client", "claude-code"]),
            ),
        ];
        for (project, result) in runs {
            assert_eq!(
                result,
                (
                    Exit::Success,
                    "Clients: claude-code\n\
                     Plan:\n  \
                     create        .agents/skills/next-task/SKILL.md\n  \
                     create        .claude/skills/next-task/SKILL.md\n  \
                     update block  AGENTS.md\n  \
                     create        .agenticforge/installed\n\
                     Done.\n"
                        .to_owned(),
                    String::new()
                )
            );
            assert_eq!(
                read(project, ".claude/skills/next-task/SKILL.md"),
                text(NEXT_TASK)
            );
            assert!(
                read(project, ".agenticforge/installed").contains("\nclients claude-code\n"),
                "the record keeps the client"
            );
        }
    }

    #[test]
    fn refuses_to_write_without_yes_when_no_one_can_be_asked() {
        let project = TempProject::new();
        let (exit, stdout, stderr) = script(&project, &["add", "19"]);
        assert_eq!((exit, stderr.as_str()), (Exit::Declined, NEEDS_YES));
        assert!(stdout.starts_with("Clients: none\nPlan:\n"), "{stdout}");
        assert!(!stdout.contains("Done."), "{stdout}");
        assert_eq!(project.tree(), Vec::<String>::new());
    }

    #[test]
    fn asks_at_a_terminal_and_applies_the_plan_on_yes() {
        for answer in ["y\n", "yes\n", "Y", " YES \r\n"] {
            let project = TempProject::new();
            let (exit, stdout, stderr) =
                run_in(&project, Interaction::Terminal, &["add", "19"], answer);
            assert_eq!((exit, stderr.as_str()), (Exit::Success, ""), "{answer:?}");
            assert!(
                stdout.ends_with(
                    "  create        .agenticforge/installed\nApply this plan? [y/N] Done.\n"
                ),
                "{stdout}"
            );
            assert_eq!(read(&project, ".claude/rules/rust.md"), text(RUST));
        }
    }

    #[test]
    fn writes_nothing_when_the_user_declines_or_input_ends() {
        for answer in ["n\n", "\n", "", "yes please\n", "ye\n"] {
            let project = TempProject::new();
            let (exit, stdout, stderr) =
                run_in(&project, Interaction::Terminal, &["add", "19"], answer);
            assert_eq!(
                (exit, stderr.as_str()),
                (Exit::Declined, DECLINED),
                "{answer:?}"
            );
            assert!(stdout.ends_with("Apply this plan? [y/N] "), "{stdout}");
            assert_eq!(project.tree(), Vec::<String>::new(), "{answer:?}");
        }
    }

    #[test]
    fn yes_applies_the_plan_at_a_terminal_without_asking() {
        let project = TempProject::new();
        let (exit, stdout, _) =
            run_in(&project, Interaction::Terminal, &["add", "19", "--yes"], "");
        assert_eq!(exit, Exit::Success);
        assert!(!stdout.contains("Apply"), "{stdout}");
    }

    /// A project whose `.claude/rules/rust.md` the user wrote.
    fn with_users_rule() -> TempProject {
        let project = TempProject::new();
        project.write(".claude/rules/rust.md", "# My own Rust rules\n");
        project
    }

    const CONFLICT_PLAN: &str = "Clients: none\n\
                                 Plan:\n  \
                                 replace       .claude/rules/rust.md  (Agenticforge didn't write it)\n  \
                                 update block  AGENTS.md\n  \
                                 create        .agenticforge/installed\n";

    #[test]
    fn refuses_to_replace_a_file_agenticforge_did_not_write_without_force() {
        let project = with_users_rule();
        let before = project.tree();
        assert_eq!(
            script(&project, &["add", "19", "--yes"]),
            (
                Exit::Refused,
                CONFLICT_PLAN.to_owned(),
                "error: \".claude/rules/rust.md\" already exists\n\
                 Agenticforge didn't write that file. Pass `--force` to replace it, or move it \
                 away, then run the command again.\n"
                    .to_owned()
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn force_replaces_a_file_agenticforge_did_not_write() {
        let project = with_users_rule();
        assert_eq!(
            script(&project, &["add", "19", "--yes", "--force"]),
            (
                Exit::Success,
                format!("{CONFLICT_PLAN}Done.\n"),
                String::new()
            )
        );
        assert_eq!(read(&project, ".claude/rules/rust.md"), text(RUST));
        assert!(
            read(&project, ".agenticforge/installed")
                .contains(&file_line(".claude/rules/rust.md", RUST))
        );
    }

    #[test]
    fn asks_before_replacing_a_file_agenticforge_did_not_write() {
        let question = "Apply this plan, replacing the files Agenticforge didn't write? [y/N] ";
        let project = with_users_rule();
        let before = project.tree();
        let (exit, stdout, _) = run_in(&project, Interaction::Terminal, &["add", "19"], "n\n");
        assert_eq!(
            (exit, stdout),
            (Exit::Declined, format!("{CONFLICT_PLAN}{question}"))
        );
        assert_eq!(project.tree(), before);

        let (exit, stdout, _) = run_in(&project, Interaction::Terminal, &["add", "19"], "y\n");
        assert_eq!(
            (exit, stdout),
            (Exit::Success, format!("{CONFLICT_PLAN}{question}Done.\n"))
        );
        assert_eq!(read(&project, ".claude/rules/rust.md"), text(RUST));

        let project = with_users_rule();
        let (_, stdout, _) = run_in(
            &project,
            Interaction::Terminal,
            &["add", "19", "--force"],
            "y\n",
        );
        assert!(
            stdout.ends_with("\nApply this plan? [y/N] Done.\n"),
            "{stdout}"
        );
    }

    #[test]
    fn leaves_the_files_of_installed_entries_alone() {
        let project = TempProject::new();
        script(&project, &["add", "19", "--yes"]);
        let edited = text(RUST).replace("[FILL IN", "[FILLED");
        project.write(".claude/rules/rust.md", &edited);
        let record = read(&project, ".agenticforge/installed");
        assert_eq!(
            script(&project, &["add", "19", "25", "--yes"]),
            (
                Exit::Success,
                "Clients: none\n\
                 Already installed, left as they are: rust\n\
                 Plan:\n  \
                 create        .claude/rules/writing.md\n  \
                 update block  AGENTS.md\n  \
                 replace       .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(read(&project, ".claude/rules/rust.md"), edited);
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[RUST, WRITING]));
        assert_eq!(
            read(&project, ".agenticforge/installed"),
            format!(
                "{record}{}{}",
                entry_line(WRITING),
                file_line(".claude/rules/writing.md", WRITING)
            )
        );
    }

    #[test]
    fn has_nothing_to_add_when_every_entry_is_installed() {
        let project = TempProject::new();
        script(&project, &["add", "19", "33", "--yes"]);
        let before = project.tree();
        assert_eq!(
            script(&project, &["add", "33", "19"]),
            (Exit::Success, NOTHING.to_owned(), String::new())
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn adds_a_new_client_s_bridges_for_the_entries_installed() {
        let project = TempProject::new();
        script(&project, &["add", "33", "--yes"]);
        project.write("CLAUDE.md", "");
        assert_eq!(
            script(&project, &["add", "33", "--yes"]),
            (
                Exit::Success,
                "Clients: claude-code\n\
                 Already installed, left as they are: next-task\n\
                 Plan:\n  \
                 create        .claude/skills/next-task/SKILL.md\n  \
                 update block  AGENTS.md\n  \
                 replace       .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(
            read(&project, ".agenticforge/installed"),
            format!(
                "{}clients claude-code\n{}{}{}",
                header(),
                entry_line(NEXT_TASK),
                file_line(".agents/skills/next-task/SKILL.md", NEXT_TASK),
                file_line(".claude/skills/next-task/SKILL.md", NEXT_TASK),
            )
        );
    }

    #[test]
    fn records_a_client_found_since_even_with_no_file_to_write() {
        let project = TempProject::new();
        script(&project, &["add", "19", "--yes"]);
        project.folder(".codex");
        let (exit, stdout, _) = script(&project, &["add", "19", "--yes"]);
        assert_eq!(exit, Exit::Success);
        assert!(stdout.starts_with("Clients: codex\n"), "{stdout}");
        assert!(read(&project, ".agenticforge/installed").contains("\nclients codex\n"));
    }

    #[test]
    fn keeps_an_entry_from_another_doctrina_commit_as_it_is() {
        let project = TempProject::new();
        let old = "0".repeat(40);
        let record = format!(
            "clients\n33 skill next-task {old}\n  .agents/skills/next-task/SKILL.md 0000000000000001\n"
        );
        project.write(".agenticforge/installed", &record);
        project.write("CLAUDE.md", "");
        let (exit, stdout, _) = script(&project, &["add", "19", "--yes"]);
        assert_eq!(exit, Exit::Success);
        assert!(!stdout.contains(".claude/skills"), "{stdout}");
        assert!(!project.path(".claude/skills").exists());
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[RUST, NEXT_TASK]));
        assert!(
            read(&project, ".agenticforge/installed").ends_with(&format!(
                "33 skill next-task {old}\n  .agents/skills/next-task/SKILL.md 0000000000000001\n"
            ))
        );
    }

    #[test]
    fn an_unknown_number_exits_with_2_before_reading_the_project() {
        let project = TempProject::new();
        project.write(".agenticforge/installed", "not a record\n");
        let before = project.tree();
        assert_eq!(
            script(&project, &["add", "19", "0", "--yes"]),
            (
                Exit::Usage,
                String::new(),
                "error: no entry has the number 0\n\
                 Run `agenticforge list` to see the number of each entry.\n"
                    .to_owned()
            )
        );
        assert_eq!(project.tree(), before);
    }

    /// Runs `add 19 --yes` in a project whose record holds `record`, and checks that it exits
    /// with 3 and writes nothing. Returns what it wrote to standard error.
    fn refused_with_record(record: &str) -> String {
        let project = TempProject::new();
        project.write(".agenticforge/installed", record);
        let before = project.tree();
        let (exit, stdout, stderr) = script(&project, &["add", "19", "--yes"]);
        assert_eq!((exit, stdout.as_str()), (Exit::Refused, ""));
        assert_eq!(project.tree(), before);
        stderr
    }

    #[test]
    fn refuses_a_record_it_can_not_read() {
        assert_eq!(
            refused_with_record("clients\nclients\n"),
            "error: line 2 of \".agenticforge/installed\" lists the clients a second time\n\
             Restore `.agenticforge/installed` from version control, or fix the line it names.\n"
        );
    }

    #[test]
    fn refuses_a_record_that_lists_an_entry_this_catalog_does_not_have() {
        let commit = catalog::DOCTRINA_COMMIT;
        let advice = "Use the version of agenticforge that wrote `.agenticforge/installed`, or a \
                      newer one.\n";
        for (line, kind, name, number) in [
            (format!("9999 rule zig {commit}"), "rule", "zig", 9999),
            (format!("19 rule rusty {commit}"), "rule", "rusty", 19),
            (format!("19 skill rust {commit}"), "skill", "rust", 19),
        ] {
            assert_eq!(
                refused_with_record(&format!("{line}\n  a 0000000000000001\n")),
                format!(
                    "error: the record lists the {kind} {name} as entry {number}, which this \
                     agenticforge doesn't have\n{advice}"
                )
            );
        }
        assert_eq!(
            refused_with_record("clients codex zed\n"),
            format!(
                "error: the record lists the client \"zed\", which this agenticforge doesn't \
                 know\n{advice}"
            )
        );
    }

    #[test]
    fn refuses_a_record_reached_through_a_symbolic_link() {
        let project = TempProject::new();
        let outside = TempProject::new();
        outside.write("installed", "clients\n");
        project.link_folder(".agenticforge", outside.root());
        let (exit, _, stderr) = script(&project, &["add", "19", "--yes"]);
        assert_eq!(
            (exit, stderr.as_str()),
            (
                Exit::Refused,
                "error: \".agenticforge\" is a symbolic link, and Agenticforge never writes \
                 through one\n\
                 Nothing was written. Fix or move what it names, then run the command again.\n"
            )
        );
        assert!(!project.path(".claude").exists());
        assert_eq!(outside.tree(), ["installed: clients\n"]);
    }

    #[test]
    fn refuses_a_plan_whose_block_can_not_be_edited_before_asking() {
        let project = TempProject::new();
        project.write("AGENTS.md", "<!-- agenticforge:end -->\n");
        let before = project.tree();
        let (exit, stdout, stderr) = run_in(&project, Interaction::Terminal, &["add", "19"], "y\n");
        assert_eq!(exit, Exit::Refused);
        assert!(!stdout.contains("Apply"), "{stdout}");
        assert!(
            stderr.starts_with("error: \"AGENTS.md\" has the lines"),
            "{stderr}"
        );
        assert_eq!(project.tree(), before);
    }

    #[cfg(unix)]
    #[test]
    fn a_project_it_can_not_read_exits_with_1() {
        let temporary = TempProject::new();
        temporary.folder("p");
        let context = |path| Context {
            input: std::io::empty(),
            interaction: Interaction::Script,
            project: Project::new(temporary.path(path)),
        };
        temporary.set_mode("p", 0o311);
        let unlisted = run_with_context(&["add", "19", "--yes"], context("p"));
        temporary.set_mode("p", 0o755);
        assert_eq!(
            unlisted,
            (
                Exit::Failure,
                String::new(),
                "error: couldn't list the folder \".\": Permission denied (os error 13)\n\
                 Nothing was written. Check that you can read the project's folders and files.\n"
                    .to_owned()
            )
        );

        temporary.folder("q/.claude");
        temporary.set_mode("q/.claude", 0o311);
        let (exit, stdout, stderr) = run_with_context(&["add", "19", "--yes"], context("q"));
        temporary.set_mode("q/.claude", 0o755);
        assert_eq!((exit, stdout.as_str()), (Exit::Failure, ""));
        assert_eq!(
            stderr,
            "error: couldn't look for the clients' files in the project: couldn't list the \
             folder \".claude\": Permission denied (os error 13)\n\
             Nothing was written. Check that you can read the project's folders and files.\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_write_that_fails_exits_with_1() {
        let temporary = TempProject::new();
        temporary.folder("p");
        temporary.set_mode("p", 0o555);
        let context = Context {
            input: std::io::empty(),
            interaction: Interaction::Script,
            project: Project::new(temporary.path("p")),
        };
        let (exit, stdout, stderr) = run_with_context(&["add", "19", "--yes"], context);
        temporary.set_mode("p", 0o755);
        assert_eq!(exit, Exit::Failure);
        assert!(stdout.ends_with("installed\n"), "{stdout}");
        assert_eq!(
            stderr,
            "error: couldn't apply the whole plan: couldn't create the folder \".claude\": \
             Permission denied (os error 13)\n\
             The files the plan lists before that one may be written already, and the record of \
             installed entries isn't.\n"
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
