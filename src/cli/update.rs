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

//! `agenticforge update`, which brings installed entries to the Doctrina commit and the module
//! versions this binary holds, keeping the values each rule's **Project details** hold.
//!
//! An entry from another commit or version gets its new files: a rule is merged with
//! [`merge_rule`](crate::install::merge_rule), which keeps the values the project filled in, and a
//! skill's or an agent's file is replaced. A file the user changed since Agenticforge wrote it is a
//! conflict, as is a rule whose general text the user changed; so is a file that Agenticforge
//! didn't write, where the layout puts one. A file counts as unchanged when its hash, as it is or
//! with each `\r\n` read as `\n`, is the one the record keeps. When an MCP server, or an agent with
//! tools, is from another version, [`Planned::settings`] replaces its entries in the clients'
//! configuration files the same way. An entry already at this commit or version gets only the
//! files and entries it lacks, such as those of a client found since, as `add` gives it. Then
//! [`Planned::apply`] prints, asks, and writes.

use std::io::{BufRead, Write};

use super::args::Update;
use super::planned::{Conflict, Edits, Planned, Recorded, is_unchanged, source, written};
use super::{Context, Error, Output};
use crate::catalog::{Catalog, Entry, Kind};
use crate::clients;
use crate::install::{
    self, Change, Expected, Installed, Project, RelPath, Written, fnv1a, general_hash, merge_rule,
};

/// What `update` prints when nothing would change.
const NOTHING: &str = "Nothing to update: the installed entries are up to date.\n";

/// Updates the installed entries `update` names, or every installed entry, in the project in
/// `context`, writing what it prints to `output`.
///
/// It looks up every number first, so an invalid one writes nothing. It prints the plan before it
/// writes anything, checks the plan against the project, then asks, unless `--yes` was given.
pub(super) fn update<I: BufRead, O: Write, E: Write>(
    update: &Update,
    context: Context<I>,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let named = update
        .numbers
        .iter()
        .map(|&number| context.catalog.find(number))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Error::Catalog)?;
    let planned = plan(&context.catalog, &context.project, &named)?;
    if planned.plan.changes.is_empty() {
        let note = planned
            .note
            .map_or_else(String::new, |note| format!("{note}\n"));
        return output
            .result(&format!("{note}{NOTHING}"))
            .map_err(Error::Output);
    }
    planned.apply(update.yes, update.force, context, output)
}

/// Plans updating `named`, or every installed entry when `named` is empty, in `project` to what
/// `catalog` holds. A plan with no changes means there is nothing to update.
fn plan(catalog: &Catalog, project: &Project, named: &[&'static Entry]) -> Result<Planned, Error> {
    let recorded = Recorded::read(catalog, project)?;
    let mut left_out = Vec::new();
    let selected: Vec<&'static Entry> = if named.is_empty() {
        recorded.entries.values().copied().collect()
    } else {
        let (installed, not): (Vec<&'static Entry>, Vec<&'static Entry>) = named
            .iter()
            .copied()
            .partition(|entry| recorded.entries.contains_key(&entry.number));
        left_out.extend(not.iter().map(|entry| entry.name));
        installed
    };
    let mut planned = Planned::new(
        recorded.clients.clone(),
        (!left_out.is_empty()).then(|| format!("Not installed, left out: {}", left_out.join(", "))),
    );
    // With no entry to update, a client found since isn't recorded either: a project with nothing
    // installed gets no record.
    if selected.is_empty() {
        return Ok(planned);
    }
    let mut next = recorded.next(&planned.clients);
    let mut edits = Edits::default();
    for entry in selected {
        // Each entry selected comes from `recorded.entries`, which holds an entry for each one in
        // the record and no other, so this skips none.
        let Some(previous) = recorded.record.entries.get(&entry.number) else {
            continue;
        };
        let source = source(catalog, entry)?;
        let behind = previous.source != source;
        let mut files = previous.files.clone();
        let new = clients::files(catalog, entry, &planned.clients).map_err(Error::Clients)?;
        for (path, text) in new {
            match files.get(path.as_str()).copied() {
                None => {
                    if project.contains(&path).map_err(Error::Project)? {
                        planned.conflicts.insert(path.clone(), Conflict::NotWritten);
                    }
                    files.insert(path.as_str().to_owned(), written(entry, &path, &text)?);
                    planned.plan.changes.push(Change::CreateFile {
                        path,
                        content: text.into_owned(),
                    });
                }
                // An entry at this commit keeps the files it has, as `add` leaves them.
                Some(_) if !behind => {}
                Some(was) => {
                    let content =
                        update_file(&mut planned, project, entry, path.clone(), &text, was)?;
                    files.insert(path.as_str().to_owned(), written(entry, &path, &content)?);
                }
            }
        }
        let servers =
            clients::server_entries(catalog, entry, &planned.clients).map_err(Error::Clients)?;
        let settings =
            planned.settings(&mut edits, project, servers, &previous.settings, behind)?;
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
        return Ok(planned);
    }
    edits.finish(&mut planned);
    let closing = recorded.closing(&recorded.entries, &next)?;
    planned.plan.changes.extend(closing);
    Ok(planned)
}

/// Plans bringing the file at `path`, which the record lists as `was`, to `text`, the entry's new
/// text, and returns what the file will hold. A rule keeps the values the project filled in. A
/// change the user made is a conflict, and a value the new rule has no name for is dropped.
fn update_file(
    planned: &mut Planned,
    project: &Project,
    entry: &Entry,
    path: RelPath,
    text: &str,
    was: Written,
) -> Result<String, Error> {
    let current = match project.read(&path) {
        Ok(Some(current)) => Some(current),
        Ok(None) => {
            planned.plan.changes.push(Change::CreateFile {
                path,
                content: text.to_owned(),
            });
            return Ok(text.to_owned());
        }
        // A skill's or an agent's file that is too large, or isn't UTF-8 text, isn't what
        // Agenticforge wrote. A rule like that can't be merged, so it refuses the plan.
        Err(install::Error::TooLarge(_) | install::Error::NotUtf8(_))
            if entry.kind != Kind::Rule =>
        {
            None
        }
        Err(error) => return Err(Error::Project(error)),
    };
    let (content, unchanged, dropped) = match (entry.kind, &current) {
        (Kind::Rule, Some(current)) => {
            let merge = merge_rule(current, text).map_err(|error| Error::Merge {
                path: path.clone(),
                error,
            })?;
            let unchanged = is_unchanged(current, was.hash)
                || was
                    .general
                    .is_some_and(|general| general_hash(current).ok() == Some(general));
            (merge.text, unchanged, merge.dropped)
        }
        (Kind::Skill | Kind::Agent | Kind::McpServer, Some(current)) => {
            (text.to_owned(), is_unchanged(current, was.hash), Vec::new())
        }
        (Kind::Rule | Kind::Skill | Kind::Agent | Kind::McpServer, None) => {
            (text.to_owned(), false, Vec::new())
        }
    };
    // A file that already holds what the update would write stays as it is.
    if current.as_deref() == Some(content.as_str()) {
        return Ok(content);
    }
    if entry.kind == Kind::Rule {
        planned.merged.insert(path.clone());
    }
    if !dropped.is_empty() {
        planned.dropped.push((path.clone(), dropped));
    }
    let expected = match &current {
        Some(current) if unchanged => Expected::Hash(fnv1a(current.as_bytes())),
        _ => {
            planned.conflicts.insert(path.clone(), Conflict::Changed);
            Expected::Hash(was.hash)
        }
    };
    planned.plan.changes.push(Change::ReplaceFile {
        path,
        content: content.clone(),
        expected,
    });
    Ok(content)
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::io::BufRead;

    use super::super::{Exit, Interaction, run};
    use super::*;
    use crate::catalog::{self, CATALOG};
    use crate::install::{RECORD, Record};
    use crate::temp_project::TempProject;

    /// The rule `rust` and the skill `next-task`, which each have one file.
    const RUST: u32 = 19;
    const NEXT_TASK: u32 = 33;

    /// A Doctrina commit other than the binary's, as an older `agenticforge` recorded it.
    const OLD: &str = "0123456789abcdef0123456789abcdef01234567";

    const RULE_PATH: &str = ".claude/rules/rust.md";
    const SKILL_PATH: &str = ".agents/skills/next-task/SKILL.md";
    const CLAUDE_SKILL_PATH: &str = ".claude/skills/next-task/SKILL.md";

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

    /// Runs `agenticforge` with `args` in `project`, as `interaction` says, with `input` typed.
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
            catalog: CATALOG,
        };
        run_with_context(args, context)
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

    fn read(project: &TempProject, path: &str) -> String {
        std::fs::read_to_string(project.path(path)).unwrap()
    }

    /// `rule` with each value of its **Project details** filled in, and its general text as it
    /// is: every value of `rust` starts on its line with its placeholder.
    fn filled(rule: &str) -> String {
        rule.replace(":** [FILL IN", ":** [FILLED")
    }

    /// The text of `rust` as an older Doctrina commit had it: its general text has a paragraph
    /// that the current text lacks, and its values are the same.
    fn old_rule() -> String {
        format!(
            "{}\nA paragraph that the current text dropped.\n",
            text(RUST)
        )
    }

    /// `rule` with `bullet` added before the first value of its **Project details**.
    fn with_value(rule: &str, bullet: &str) -> String {
        let at = rule.find("\n- **").unwrap() + 1;
        format!("{}{bullet}{}", &rule[..at], &rule[at..])
    }

    /// What the record keeps of `text`, written for the entry with `number`.
    fn kept(number: u32, text: &str) -> Written {
        let general = match entry(number).kind {
            Kind::Rule => Some(general_hash(text).unwrap()),
            Kind::Skill | Kind::Agent | Kind::McpServer => None,
        };
        Written {
            hash: fnv1a(text.as_bytes()),
            general,
        }
    }

    /// An entry of a record in these tests: its number, its Doctrina commit, and each of its
    /// files' paths with what the record keeps of it.
    type RecordedEntry<'a> = (u32, &'a str, &'a [(&'a str, Written)]);

    /// The record of `entries`, for a project that uses no client.
    fn record(entries: &[RecordedEntry<'_>]) -> Record {
        Record {
            clients: BTreeSet::new(),
            entries: entries
                .iter()
                .map(|&(number, commit, files)| {
                    let installed = Installed {
                        kind: entry(number).kind.name().to_owned(),
                        name: entry(number).name.to_owned(),
                        source: commit.to_owned(),
                        files: files
                            .iter()
                            .map(|&(path, written)| (path.to_owned(), written))
                            .collect(),
                        settings: BTreeMap::new(),
                    };
                    (number, installed)
                })
                .collect(),
        }
    }

    /// A project in which an older `agenticforge` installed `rust`, recorded it with `written`,
    /// and whose file now holds `installed`.
    fn with_old_rule(installed: &str, written: Written) -> TempProject {
        let project = TempProject::new();
        project.write(RULE_PATH, installed);
        project.write(
            RECORD,
            &record(&[(RUST, OLD, &[(RULE_PATH, written)])]).to_string(),
        );
        project
    }

    /// A project in which an older `agenticforge` installed `next-task`, whose text was
    /// `old skill\n`, and whose file now holds `installed`.
    fn with_old_skill(installed: &[u8]) -> TempProject {
        let project = TempProject::new();
        project.folder(".agents/skills/next-task");
        std::fs::write(project.path(SKILL_PATH), installed).unwrap();
        let written = kept(NEXT_TASK, "old skill\n");
        project.write(
            RECORD,
            &record(&[(NEXT_TASK, OLD, &[(SKILL_PATH, written)])]).to_string(),
        );
        project
    }

    fn recorded(project: &TempProject) -> Record {
        Record::parse(&read(project, RECORD)).unwrap()
    }

    /// The `AGENTS.md` that lists `numbers`, as a new file.
    fn agents_md(numbers: &[u32]) -> String {
        let entries: Vec<&Entry> = numbers.iter().map(|&number| entry(number)).collect();
        format!(
            "<!-- agenticforge:begin -->\n{}<!-- agenticforge:end -->\n",
            clients::block(&entries)
        )
    }

    const RULE_PLAN: &str = "Clients: none\n\
                             Plan:\n  \
                             merge         .claude/rules/rust.md\n  \
                             update block  AGENTS.md\n  \
                             replace       .agenticforge/installed\n";

    const CHANGED_RULE_PLAN: &str = "Clients: none\n\
                                     Plan:\n  \
                                     merge         .claude/rules/rust.md  (changed since \
                                     Agenticforge wrote it)\n  \
                                     update block  AGENTS.md\n  \
                                     replace       .agenticforge/installed\n";

    const SKILL_PLAN: &str = "Clients: none\n\
                              Plan:\n  \
                              replace       .agents/skills/next-task/SKILL.md\n  \
                              update block  AGENTS.md\n  \
                              replace       .agenticforge/installed\n";

    const CHANGED_SKILL_PLAN: &str = "Clients: none\n\
                                      Plan:\n  \
                                      replace       .agents/skills/next-task/SKILL.md  (changed \
                                      since Agenticforge wrote it)\n  \
                                      update block  AGENTS.md\n  \
                                      replace       .agenticforge/installed\n";

    fn changed(path: &str) -> String {
        format!(
            "error: \"{path}\" changed since Agenticforge wrote it\n\
             Nothing was written. Pass `--force` to replace your changes with the new version, or \
             leave its entry's number out, then run the command again.\n"
        )
    }

    #[test]
    fn updates_an_older_rule_and_keeps_its_values() {
        let old = old_rule();
        let project = with_old_rule(&filled(&old), kept(RUST, &old));
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (Exit::Success, format!("{RULE_PLAN}Done.\n"), String::new())
        );
        let updated = filled(text(RUST));
        assert_eq!(read(&project, RULE_PATH), updated);
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[RUST]));
        assert_eq!(
            recorded(&project),
            record(&[(
                RUST,
                catalog::DOCTRINA_COMMIT,
                &[(RULE_PATH, kept(RUST, &updated))]
            )])
        );
    }

    #[test]
    fn a_rule_edited_outside_its_values_is_a_conflict() {
        let old = old_rule();
        let installed = format!("{}\nThe project's own note.\n", filled(&old));
        let project = with_old_rule(&installed, kept(RUST, &old));
        let before = project.tree();
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (
                Exit::Refused,
                CHANGED_RULE_PLAN.to_owned(),
                changed(RULE_PATH)
            )
        );
        assert_eq!(project.tree(), before);

        assert_eq!(
            script(&project, &["update", "--yes", "--force"]),
            (
                Exit::Success,
                format!("{CHANGED_RULE_PLAN}Done.\n"),
                String::new()
            )
        );
        assert_eq!(read(&project, RULE_PATH), filled(text(RUST)));
    }

    #[test]
    fn a_rule_recorded_without_its_general_hash_counts_as_changed_once_edited() {
        let old = old_rule();
        let bare = Written {
            general: None,
            ..kept(RUST, &old)
        };
        let unedited = with_old_rule(&old, bare);
        assert_eq!(
            script(&unedited, &["update", "--yes"]),
            (Exit::Success, format!("{RULE_PLAN}Done.\n"), String::new())
        );
        assert_eq!(read(&unedited, RULE_PATH), text(RUST));

        let edited = with_old_rule(&filled(&old), bare);
        let (exit, stdout, _) = script(&edited, &["update", "--yes"]);
        assert_eq!(
            (exit, stdout),
            (Exit::Refused, CHANGED_RULE_PLAN.to_owned())
        );
    }

    #[test]
    fn reads_a_rule_with_windows_line_endings_as_unchanged() {
        let old = old_rule();
        let installed = filled(&old).replace('\n', "\r\n");
        let project = with_old_rule(&installed, kept(RUST, &old));
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (Exit::Success, format!("{RULE_PLAN}Done.\n"), String::new())
        );
        assert_eq!(read(&project, RULE_PATH), filled(text(RUST)));
    }

    /// A project whose `rust` came from an older text that had the value `Gone`, filled in.
    fn with_a_value_the_new_rule_lacks() -> TempProject {
        let old = with_value(&old_rule(), "- **Gone:** [FILL IN: a value]\n");
        with_old_rule(&filled(&old), kept(RUST, &old))
    }

    const DROPS: &str = "Values dropped from .claude/rules/rust.md, which the new rule has no \
                         name for:\n  \
                         - **Gone:** [FILLED: a value]\n";

    #[test]
    fn drops_a_value_the_new_rule_has_no_name_for_only_with_consent() {
        let project = with_a_value_the_new_rule_lacks();
        let before = project.tree();
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (
                Exit::Refused,
                format!("{RULE_PLAN}{DROPS}"),
                "error: updating \".claude/rules/rust.md\" drops values the project filled in, \
                 which the new rule has no name for\n\
                 Nothing was written. Copy the values the plan lists if you need them, then pass \
                 `--force` to drop them.\n"
                    .to_owned()
            )
        );
        assert_eq!(project.tree(), before);

        let question = "Apply this plan, dropping the values listed? [y/N] ";
        let (exit, stdout, _) = run_in(&project, Interaction::Terminal, &["update"], "n\n");
        assert_eq!(
            (exit, stdout),
            (Exit::Declined, format!("{RULE_PLAN}{DROPS}{question}"))
        );
        assert_eq!(project.tree(), before);
        let (exit, stdout, _) = run_in(&project, Interaction::Terminal, &["update"], "y\n");
        assert_eq!(
            (exit, stdout),
            (
                Exit::Success,
                format!("{RULE_PLAN}{DROPS}{question}Done.\n")
            )
        );
        assert_eq!(read(&project, RULE_PATH), filled(text(RUST)));

        let forced = with_a_value_the_new_rule_lacks();
        let (exit, _, _) = script(&forced, &["update", "--yes", "--force"]);
        assert_eq!(exit, Exit::Success);
        assert_eq!(read(&forced, RULE_PATH), filled(text(RUST)));
    }

    #[test]
    fn a_rule_whose_project_details_can_not_be_read_refuses_the_update() {
        let old = old_rule();
        let project = with_old_rule("# The project's Rust rules\n", kept(RUST, &old));
        let before = project.tree();
        assert_eq!(
            script(&project, &["update", "--yes", "--force"]),
            (
                Exit::Refused,
                String::new(),
                "error: couldn't update \".claude/rules/rust.md\": can't read the Project details \
                 of the installed rule: the text has no line `## Project details` outside a code \
                 block\n\
                 Nothing was written. Fix the rule's Project details, or leave its entry's number \
                 out, then run the command again.\n"
                    .to_owned()
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn a_rule_too_large_to_read_refuses_the_update() {
        let old = old_rule();
        let large = "x".repeat(1024 * 1024 + 1);
        let project = with_old_rule(&large, kept(RUST, &old));
        let (exit, stdout, stderr) = script(&project, &["update", "--yes", "--force"]);
        assert_eq!((exit, stdout.as_str()), (Exit::Refused, ""));
        assert!(
            stderr.starts_with("error: \".claude/rules/rust.md\" is larger than 1048576 bytes"),
            "{stderr}"
        );
    }

    #[test]
    fn replaces_an_older_skill_that_holds_what_agenticforge_wrote() {
        for installed in ["old skill\n", "old skill\r\n"] {
            let project = with_old_skill(installed.as_bytes());
            assert_eq!(
                script(&project, &["update", "--yes"]),
                (Exit::Success, format!("{SKILL_PLAN}Done.\n"), String::new()),
                "{installed:?}"
            );
            assert_eq!(read(&project, SKILL_PATH), text(NEXT_TASK));
            assert_eq!(
                recorded(&project),
                record(&[(
                    NEXT_TASK,
                    catalog::DOCTRINA_COMMIT,
                    &[(SKILL_PATH, kept(NEXT_TASK, text(NEXT_TASK)))]
                )])
            );
        }
    }

    #[test]
    fn a_skill_the_user_changed_is_a_conflict() {
        let project = with_old_skill(b"the project's own skill\n");
        let before = project.tree();
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (
                Exit::Refused,
                CHANGED_SKILL_PLAN.to_owned(),
                changed(SKILL_PATH)
            )
        );
        assert_eq!(project.tree(), before);

        let question = "Apply this plan, replacing the files marked? [y/N] ";
        let (exit, stdout, _) = run_in(&project, Interaction::Terminal, &["update"], "\n");
        assert_eq!(
            (exit, stdout),
            (Exit::Declined, format!("{CHANGED_SKILL_PLAN}{question}"))
        );
        assert_eq!(project.tree(), before);
        let (exit, stdout, _) = run_in(&project, Interaction::Terminal, &["update"], "yes\n");
        assert_eq!(
            (exit, stdout),
            (
                Exit::Success,
                format!("{CHANGED_SKILL_PLAN}{question}Done.\n")
            )
        );
        assert_eq!(read(&project, SKILL_PATH), text(NEXT_TASK));
    }

    #[test]
    fn a_skill_that_is_not_text_is_a_conflict() {
        let project = with_old_skill(&[0xff, 0xfe, b'\n']);
        let (exit, stdout, _) = script(&project, &["update", "--yes"]);
        assert_eq!(
            (exit, stdout),
            (Exit::Refused, CHANGED_SKILL_PLAN.to_owned())
        );
        assert_eq!(
            script(&project, &["update", "--yes", "--force"]),
            (
                Exit::Success,
                format!("{CHANGED_SKILL_PLAN}Done.\n"),
                String::new()
            )
        );
        assert_eq!(read(&project, SKILL_PATH), text(NEXT_TASK));
    }

    #[test]
    fn leaves_a_file_that_already_holds_the_new_text_and_records_the_commit() {
        let project = TempProject::new();
        project.write(SKILL_PATH, text(NEXT_TASK));
        project.write(RULE_PATH, text(RUST));
        let old = old_rule();
        let record_before = record(&[
            (RUST, OLD, &[(RULE_PATH, kept(RUST, &old))]),
            (
                NEXT_TASK,
                OLD,
                &[(SKILL_PATH, kept(NEXT_TASK, "old skill\n"))],
            ),
        ]);
        project.write(RECORD, &record_before.to_string());
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (
                Exit::Success,
                "Clients: none\n\
                 Plan:\n  \
                 update block  AGENTS.md\n  \
                 replace       .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(read(&project, RULE_PATH), text(RUST));
        assert_eq!(
            recorded(&project),
            record(&[
                (
                    RUST,
                    catalog::DOCTRINA_COMMIT,
                    &[(RULE_PATH, kept(RUST, text(RUST)))]
                ),
                (
                    NEXT_TASK,
                    catalog::DOCTRINA_COMMIT,
                    &[(SKILL_PATH, kept(NEXT_TASK, text(NEXT_TASK)))]
                ),
            ])
        );
    }

    #[test]
    fn adds_the_bridges_and_files_an_older_entry_lacks() {
        let project = with_old_skill(b"old skill\n");
        std::fs::remove_file(project.path(SKILL_PATH)).unwrap();
        project.write("CLAUDE.md", "");
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (
                Exit::Success,
                "Clients: claude-code\n\
                 Plan:\n  \
                 create        .agents/skills/next-task/SKILL.md\n  \
                 create        .claude/skills/next-task/SKILL.md\n  \
                 update block  AGENTS.md\n  \
                 replace       .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(read(&project, SKILL_PATH), text(NEXT_TASK));
        assert_eq!(read(&project, CLAUDE_SKILL_PATH), text(NEXT_TASK));
        assert!(read(&project, RECORD).contains("\nclients claude-code\n"));
    }

    #[test]
    fn a_file_agenticforge_did_not_write_where_a_bridge_goes_is_a_conflict() {
        let project = with_old_skill(b"old skill\n");
        project.write("CLAUDE.md", "");
        project.write(CLAUDE_SKILL_PATH, "the project's own copy\n");
        let plan = "Clients: claude-code\n\
                    Plan:\n  \
                    replace       .agents/skills/next-task/SKILL.md\n  \
                    replace       .claude/skills/next-task/SKILL.md  (Agenticforge didn't write \
                    it)\n  \
                    update block  AGENTS.md\n  \
                    replace       .agenticforge/installed\n";
        let before = project.tree();
        let (exit, stdout, stderr) = script(&project, &["update", "--yes"]);
        assert_eq!((exit, stdout.as_str()), (Exit::Refused, plan));
        assert!(
            stderr.starts_with("error: \".claude/skills/next-task/SKILL.md\" already exists\n"),
            "{stderr}"
        );
        assert_eq!(project.tree(), before);

        let question = "Apply this plan, replacing the files Agenticforge didn't write? [y/N] ";
        let (exit, stdout, _) = run_in(&project, Interaction::Terminal, &["update"], "y\n");
        assert_eq!(
            (exit, stdout),
            (Exit::Success, format!("{plan}{question}Done.\n"))
        );
        assert_eq!(read(&project, CLAUDE_SKILL_PATH), text(NEXT_TASK));
    }

    #[test]
    fn updates_only_the_entries_named_and_lists_those_not_installed() {
        let old = old_rule();
        let project = with_old_skill(b"old skill\n");
        project.write(RULE_PATH, &filled(&old));
        let before = record(&[
            (RUST, OLD, &[(RULE_PATH, kept(RUST, &old))]),
            (
                NEXT_TASK,
                OLD,
                &[(SKILL_PATH, kept(NEXT_TASK, "old skill\n"))],
            ),
        ]);
        project.write(RECORD, &before.to_string());
        assert_eq!(
            script(&project, &["update", "33", "25", "--yes"]),
            (
                Exit::Success,
                "Clients: none\n\
                 Not installed, left out: writing\n\
                 Plan:\n  \
                 replace       .agents/skills/next-task/SKILL.md\n  \
                 update block  AGENTS.md\n  \
                 replace       .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(read(&project, RULE_PATH), filled(&old));
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[RUST, NEXT_TASK]));
        let after = recorded(&project);
        assert_eq!(after.entries[&RUST], before.entries[&RUST]);
        assert_eq!(after.entries[&NEXT_TASK].source, catalog::DOCTRINA_COMMIT);
    }

    const NOTHING_PLAN: &str = "Nothing to update: the installed entries are up to date.\n";

    #[test]
    fn has_nothing_to_update_when_every_entry_is_at_this_commit() {
        let project = TempProject::new();
        script(&project, &["add", "19", "33", "--yes"]);
        // A value filled in after `add` doesn't make the entry behind.
        project.write(RULE_PATH, &filled(text(RUST)));
        let before = project.tree();
        assert_eq!(
            script(&project, &["update"]),
            (Exit::Success, NOTHING_PLAN.to_owned(), String::new())
        );
        assert_eq!(
            script(&project, &["update", "25"]),
            (
                Exit::Success,
                format!("Not installed, left out: writing\n{NOTHING_PLAN}"),
                String::new()
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn has_nothing_to_update_in_a_project_with_nothing_installed() {
        let project = TempProject::new();
        project.write("CLAUDE.md", "");
        assert_eq!(
            script(&project, &["update", "--yes"]),
            (Exit::Success, NOTHING_PLAN.to_owned(), String::new())
        );
        assert_eq!(project.tree(), ["CLAUDE.md: "]);
    }

    #[test]
    fn gives_an_entry_at_this_commit_the_bridges_it_lacks() {
        let project = TempProject::new();
        script(&project, &["add", "33", "--yes"]);
        project.write("CLAUDE.md", "");
        let (exit, stdout, _) = script(&project, &["update", "--yes"]);
        assert_eq!(exit, Exit::Success);
        assert!(
            stdout.contains("\n  create        .claude/skills/next-task/SKILL.md\n"),
            "{stdout}"
        );
        assert_eq!(read(&project, CLAUDE_SKILL_PATH), text(NEXT_TASK));
    }

    #[test]
    fn refuses_to_write_without_yes_when_no_one_can_be_asked() {
        let project = with_old_skill(b"old skill\n");
        let before = project.tree();
        assert_eq!(
            script(&project, &["update"]),
            (
                Exit::Declined,
                SKILL_PLAN.to_owned(),
                "error: nothing was written, because no one can be asked: standard input or \
                 standard output isn't a terminal\n\
                 Pass `--yes` to apply the plan without asking.\n"
                    .to_owned()
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn an_unknown_number_exits_with_2_before_reading_the_project() {
        let project = TempProject::new();
        project.write(RECORD, "not a record\n");
        let before = project.tree();
        assert_eq!(
            script(&project, &["update", "9999", "--yes"]),
            (
                Exit::Usage,
                String::new(),
                "error: no entry has the number 9999\n\
                 Run `agenticforge list` to see the number of each entry.\n"
                    .to_owned()
            )
        );
        assert_eq!(project.tree(), before);
    }
}
