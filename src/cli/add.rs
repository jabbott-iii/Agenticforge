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
//! against the record of installed entries, then prints the plan, asks, and writes, as
//! [`Planned::apply`] does for every command that changes a project.
//!
//! `add` never changes a file or an entry in a client's configuration file that the record lists,
//! so a rule whose **Project details** the user filled in stays as it is; bringing installed
//! entries to a newer Doctrina commit or module version is `agenticforge update`'s job. It creates
//! the files and entries the record doesn't list: the new entries' files, each new MCP server's
//! entry in each client's configuration file, and the bridges and entries that a client found
//! since then needs for the entries already installed. The `AGENTS.md` block lists every installed
//! entry, and the record is written last, after the files it lists.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Write};

use super::args::Add;
use super::planned::{Conflict, Edits, Planned, Recorded, Settings, source, written};
use super::{Context, Error, Output};
use crate::catalog::{self, Entry, Kind};
use crate::clients::{self, Client};
use crate::install::{Change, Installed, Project};

/// What `add` prints when every entry named is installed and nothing would change.
const NOTHING: &str = "Nothing to add: every entry named is already installed.\n";

/// Adds the entries `add` names to the project in `context`, writing what it prints to `output`.
///
/// It looks up every number first, so an invalid one writes nothing, and neither does the number
/// of an agent, which it can't install yet (task M4.7). It prints the plan before it writes
/// anything, checks the plan against the project, then asks, unless `--yes` was given.
pub(super) fn add<I: BufRead, O: Write, E: Write>(
    add: &Add,
    context: Context<I>,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let requested = add
        .numbers
        .iter()
        .map(|&number| catalog::find(number))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Error::Catalog)?;
    refuse_agents(&requested)?;
    let Some(planned) = plan(&context.project, &requested, &add.clients)? else {
        return output.result(NOTHING).map_err(Error::Output);
    };
    planned.apply(add.yes, add.force, context, output)
}

/// Refuses the first of `requested` that is an agent, which `add` can't install until task M4.7
/// plans agents.
fn refuse_agents(requested: &[&'static Entry]) -> Result<(), Error> {
    match requested.iter().find(|entry| entry.kind == Kind::Agent) {
        Some(agent) => Err(Error::NotInstallable(agent)),
        None => Ok(()),
    }
}

/// Plans adding `requested` to `project`, with the clients `named` added to those it uses.
/// Returns `None` when nothing would change: every entry is installed, no file or entry in a
/// client's configuration file is missing, and the record would stay as it is.
fn plan(
    project: &Project,
    requested: &[&'static Entry],
    named: &BTreeSet<Client>,
) -> Result<Option<Planned>, Error> {
    let recorded = Recorded::read(project)?;
    let mut entries = recorded.entries.clone();
    let mut clients = recorded.clients.clone();
    clients.extend(named);

    let mut installed = Vec::new();
    for entry in requested {
        if entries.insert(entry.number, entry).is_some() {
            installed.push(entry.name);
        }
    }
    let mut next = recorded.next(&clients);
    let mut planned = Planned::new(
        clients,
        (!installed.is_empty()).then(|| {
            format!(
                "Already installed, left as they are: {}",
                installed.join(", ")
            )
        }),
    );
    let mut edits = Edits::default();
    for entry in entries.values() {
        let previous = recorded.record.entries.get(&entry.number);
        let source = source(entry)?;
        // An entry from another Doctrina commit, or another version of its module, keeps its files
        // and entries as they are, so that its copies stay alike; `update` brings it, and any
        // bridge it lacks, to this binary's.
        if previous.is_some_and(|previous| previous.source != source) {
            continue;
        }
        let mut files = previous.map_or_else(BTreeMap::new, |previous| previous.files.clone());
        for (path, text) in clients::files(entry, &planned.clients).map_err(Error::Clients)? {
            if files.contains_key(path.as_str()) {
                continue;
            }
            files.insert(path.as_str().to_owned(), written(entry, &path, text)?);
            if project.contains(&path).map_err(Error::Project)? {
                planned.conflicts.insert(path.clone(), Conflict::NotWritten);
            }
            planned.plan.changes.push(Change::CreateFile {
                path,
                content: text.to_owned(),
            });
        }
        let recorded_settings =
            previous.map_or_else(Settings::new, |previous| previous.settings.clone());
        let settings = planned.settings(&mut edits, project, entry, &recorded_settings, false)?;
        next.entries.insert(
            entry.number,
            Installed {
                kind: entry.kind.name().to_owned(),
                name: entry.name.to_owned(),
                source: source.to_owned(),
                files,
                settings,
            },
        );
    }
    if planned.plan.changes.is_empty() && edits.is_empty() && next == recorded.record {
        return Ok(None);
    }
    edits.bridge(project, &planned.clients)?;
    edits.finish(&mut planned);
    planned
        .plan
        .changes
        .extend(recorded.closing(&entries, &next)?);
    Ok(Some(planned))
}

#[cfg(test)]
mod tests {

    use super::super::{Exit, Interaction, run};
    use super::*;
    use crate::catalog::Kind;
    use crate::install::{fnv1a, general_hash};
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

    /// The line of the record for the file at `path` with the text of entry `number`: its hash,
    /// then, for a rule, the hash of its general text.
    fn file_line(path: &str, number: u32) -> String {
        let text = text(number);
        let general = match entry(number).kind {
            Kind::Rule => format!(" {:016x}", general_hash(text).unwrap()),
            Kind::Skill | Kind::Agent | Kind::McpServer => String::new(),
        };
        format!("  {path} {:016x}{general}\n", fnv1a(text.as_bytes()))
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
    fn refuses_the_first_agent_among_the_entries() {
        static AGENTS: [Entry; 2] = [
            Entry {
                number: 40,
                kind: Kind::Agent,
                name: "reviewer",
                summary: "Reviews",
                paths: &[],
                files: &[],
            },
            Entry {
                number: 42,
                kind: Kind::Agent,
                name: "tester",
                summary: "Tests",
                paths: &[],
                files: &[],
            },
        ];
        static SERVER: Entry = Entry {
            number: 41,
            kind: Kind::McpServer,
            name: "docs",
            summary: "Serves docs",
            paths: &[],
            files: &[],
        };
        let (rule, skill) = (entry(RUST), entry(NEXT_TASK));
        assert!(refuse_agents(&[]).is_ok());
        assert!(refuse_agents(&[rule, skill, &SERVER]).is_ok());
        for (requested, refused) in [
            (vec![rule, &AGENTS[0], skill], &AGENTS[0]),
            (vec![&SERVER, &AGENTS[1], &AGENTS[0]], &AGENTS[1]),
        ] {
            let error = refuse_agents(&requested).unwrap_err();
            assert!(
                matches!(error, Error::NotInstallable(agent) if std::ptr::eq(agent, refused)),
                "{error:?}"
            );
        }
    }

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
        let entry_advice = "Use the version of agenticforge that wrote `.agenticforge/installed`, \
                            or a newer one, or remove the entry with `agenticforge remove` and its \
                            number.\n";
        for (line, kind, name, number) in [
            (format!("9999 rule zig {commit}"), "rule", "zig", 9999),
            (format!("19 rule rusty {commit}"), "rule", "rusty", 19),
            (format!("19 skill rust {commit}"), "skill", "rust", 19),
        ] {
            assert_eq!(
                refused_with_record(&format!("{line}\n  a 0000000000000001\n")),
                format!(
                    "error: the record lists the {kind} {name} as entry {number}, which this \
                     agenticforge doesn't have\n{entry_advice}"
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
}
