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

//! `agenticforge remove`, which removes installed entries from a project: the files the record of
//! installed entries lists for them, the entries it lists for them in clients' configuration
//! files, their lines in the record, and their rows in the `AGENTS.md` block.
//!
//! It knows an entry's files from the record alone, so it removes an entry that the binary's
//! catalog doesn't have, such as one whose number was retired since, as it removes any other. A
//! recorded file or entry that is missing is left out of the plan. A file or an entry the user
//! changed since Agenticforge wrote it is a conflict, and for a rule that includes the values
//! filled in under its **Project details**, which removing the file deletes. A file counts as unchanged when its
//! hash, as it is or with each `\r\n` read as `\n`, is the one the record keeps. The folders the
//! files were in stay, even when the removal leaves them empty, and so does a configuration file
//! that the removal leaves with no entries, and, in JSON, the objects that held the entry. Then
//! [`Planned::apply`] prints, asks, and writes.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Write};

use super::args::Remove;
use super::planned::{Conflict, Edits, Planned, Recorded, is_unchanged};
use super::{Context, Error, Output};
use crate::catalog::Catalog;
use crate::install::{
    self, Change, ConfigEdit, ConfigKey, Expected, Holds, Project, RelPath, Written, fnv1a,
};

/// What `remove` prints when no entry named is installed.
const NOTHING: &str = "Nothing to remove: no entry named is installed.\n";

/// Removes the installed entries `remove` names from the project in `context`, writing what it
/// prints to `output`.
///
/// It reads the record first, since an entry it lists may be one the catalog doesn't have; a
/// number that the record doesn't list and no entry has writes nothing. It prints the plan before
/// it writes anything, checks the plan against the project, then asks, unless `--yes` was given.
pub(super) fn remove<I: BufRead, O: Write, E: Write>(
    remove: &Remove,
    context: Context<I>,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let planned = plan(&context.catalog, &context.project, &remove.numbers)?;
    if planned.plan.changes.is_empty() {
        let note = planned
            .note
            .map_or_else(String::new, |note| format!("{note}\n"));
        return output
            .result(&format!("{note}{NOTHING}"))
            .map_err(Error::Output);
    }
    planned.apply(remove.yes, remove.force, context, output)
}

/// Plans removing the entries with `numbers` from `project`, whose other entries must be ones that
/// `catalog` has. A plan with no changes means that no entry named is installed.
fn plan(catalog: &Catalog, project: &Project, numbers: &BTreeSet<u32>) -> Result<Planned, Error> {
    let recorded = Recorded::read_any(catalog, project)?;
    let mut next = recorded.next(&recorded.clients);
    let mut removed = Vec::new();
    let mut left_out = Vec::new();
    for &number in numbers {
        match next.entries.remove(&number) {
            Some(installed) => removed.push(installed),
            // A number the record doesn't list must still name an entry, as for `add`.
            None => left_out.push(catalog.find(number).map_err(Error::Catalog)?.name),
        }
    }
    let mut planned = Planned::new(
        recorded.clients.clone(),
        (!left_out.is_empty()).then(|| format!("Not installed, left out: {}", left_out.join(", "))),
    );
    if removed.is_empty() {
        return Ok(planned);
    }
    let mut edits = Edits::default();
    for installed in &removed {
        for (path, &was) in &installed.files {
            remove_file(&mut planned, project, path, was)?;
        }
        for ((path, key), &was) in &installed.settings {
            remove_setting(&mut planned, &mut edits, project, path, key, was)?;
        }
    }
    edits.finish(&mut planned);
    // The block lists the entries left, so each of them must be one the catalog has.
    let mut entries = BTreeMap::new();
    for (&number, installed) in &next.entries {
        entries.insert(number, recorded.known(number, installed)?);
    }
    planned
        .plan
        .changes
        .extend(recorded.closing(&entries, &next)?);
    Ok(planned)
}

/// Plans removing the entry at `key` in the configuration file at `path`, which the record lists
/// as `was`. An entry that is missing needs no change, and an entry the user changed is a
/// conflict.
fn remove_setting(
    planned: &mut Planned,
    edits: &mut Edits,
    project: &Project,
    path: &str,
    key: &ConfigKey,
    was: u64,
) -> Result<(), Error> {
    let path = RelPath::recorded(path).map_err(Error::Path)?;
    let Some(found) = edits.hash_at(project, &path, key)? else {
        return Ok(());
    };
    if found != was {
        let conflict = (path.clone(), key.clone());
        planned.entry_conflicts.insert(conflict, Conflict::Changed);
    }
    let edit = ConfigEdit::Remove {
        key: key.clone(),
        holds: Holds::Hash(was),
    };
    edits.push(project, &path, edit)
}

/// Plans removing the file at `path`, which the record lists as `was`. A file that is missing
/// needs no change, and a file the user changed is a conflict.
fn remove_file(
    planned: &mut Planned,
    project: &Project,
    path: &str,
    was: Written,
) -> Result<(), Error> {
    let path = RelPath::recorded(path).map_err(Error::Path)?;
    let current = match project.read(&path) {
        Ok(Some(current)) => Some(current),
        Ok(None) => return Ok(()),
        // A file that is too large, or isn't UTF-8 text, isn't what Agenticforge wrote.
        Err(install::Error::TooLarge(_) | install::Error::NotUtf8(_)) => None,
        Err(error) => return Err(Error::Project(error)),
    };
    let expected = match current {
        Some(current) if is_unchanged(&current, was.hash) => {
            Expected::Hash(fnv1a(current.as_bytes()))
        }
        _ => {
            planned.conflicts.insert(path.clone(), Conflict::Changed);
            Expected::Hash(was.hash)
        }
    };
    planned
        .plan
        .changes
        .push(Change::RemoveFile { path, expected });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{Exit, Interaction, run};
    use super::*;
    use crate::catalog::{self, CATALOG, Entry};
    use crate::clients;
    use crate::install::{RECORD, Record};
    use crate::temp_project::TempProject;

    /// The rule `rust` and the skill `next-task`, which each have one file.
    const RUST: u32 = 19;
    const NEXT_TASK: u32 = 33;

    const RULE_PATH: &str = ".claude/rules/rust.md";
    const SKILL_PATH: &str = ".agents/skills/next-task/SKILL.md";
    const CLAUDE_SKILL_PATH: &str = ".claude/skills/next-task/SKILL.md";

    /// The folders a removal of `next-task` leaves, empty, in a project that uses Claude Code.
    const SKILL_FOLDERS: [&str; 5] = [
        ".agents/",
        ".agents/skills/",
        ".agents/skills/next-task/",
        ".claude/skills/",
        ".claude/skills/next-task/",
    ];

    /// What `remove 33` prints for a project with `rust` and `next-task` that uses Claude Code,
    /// before it asks or writes.
    const SKILL_PLAN: &str = "Clients: claude-code\n\
                              Plan:\n  \
                              remove        .agents/skills/next-task/SKILL.md\n  \
                              remove        .claude/skills/next-task/SKILL.md\n  \
                              update block  AGENTS.md\n  \
                              replace       .agenticforge/installed\n";

    /// What `remove 19` prints for a project with `rust` alone, whose values the user filled in.
    const CHANGED_RULE_PLAN: &str = "Clients: none\n\
                                     Plan:\n  \
                                     remove        .claude/rules/rust.md  (changed since \
                                     Agenticforge wrote it)\n  \
                                     update block  AGENTS.md\n  \
                                     replace       .agenticforge/installed\n";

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
            catalog: CATALOG,
        };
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

    /// A project with `marker` written, if any, in which `add` installed the entries `numbers`
    /// names.
    fn installed(marker: Option<&str>, numbers: &str) -> TempProject {
        let project = TempProject::new();
        if let Some(marker) = marker {
            project.write(marker, "# The project\n");
        }
        let (exit, _, stderr) = script(&project, &["add", numbers, "--yes"]);
        assert_eq!((exit, stderr.as_str()), (Exit::Success, ""));
        project
    }

    fn entry(number: u32) -> &'static Entry {
        catalog::find(number).unwrap()
    }

    fn read(project: &TempProject, path: &str) -> String {
        std::fs::read_to_string(project.path(path)).unwrap()
    }

    /// The `AGENTS.md` that lists `numbers`, as a new file.
    fn agents_md(numbers: &[u32]) -> String {
        let entries: Vec<&Entry> = numbers.iter().map(|&number| entry(number)).collect();
        format!(
            "<!-- agenticforge:begin -->\n{}<!-- agenticforge:end -->\n",
            clients::block(&entries)
        )
    }

    /// The error `remove --yes` gives for a file the user changed.
    fn removes_changed(path: &str) -> String {
        format!(
            "error: \"{path}\" changed since Agenticforge wrote it\n\
             Nothing was written. Copy what you need from the file, then pass `--force` to remove \
             it, or leave its entry's number out, then run the command again.\n"
        )
    }

    /// `rule` with each value of its **Project details** filled in: every value of `rust` starts
    /// on its line with its placeholder.
    fn filled(rule: &str) -> String {
        rule.replace(":** [FILL IN", ":** [FILLED")
    }

    /// A record of `rust` and an entry `line` this catalog doesn't have, whose one file is `a.md`
    /// with `text`.
    fn record_with_unknown(line: &str, text: &str) -> String {
        let commit = catalog::DOCTRINA_COMMIT;
        let rule = entry(RUST).files[0].text;
        format!(
            "clients\n\
             {line}\n  \
             a.md {:016x}\n\
             19 rule rust {commit}\n  \
             {RULE_PATH} {:016x}\n",
            fnv1a(text.as_bytes()),
            fnv1a(rule.as_bytes()),
        )
    }

    #[test]
    fn removes_a_skill_s_files_from_the_block_and_the_record_and_leaves_its_folders() {
        let project = installed(Some("CLAUDE.md"), "19,33");
        assert_eq!(
            script(&project, &["remove", "33", "--yes"]),
            (Exit::Success, format!("{SKILL_PLAN}Done.\n"), String::new())
        );
        // What is left is what adding `rust` alone writes, and the skill's folders.
        let alone = installed(Some("CLAUDE.md"), "19");
        let mut expected = alone.tree();
        expected.extend(SKILL_FOLDERS.map(str::to_owned));
        expected.sort();
        assert_eq!(project.tree(), expected);
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[RUST]));
    }

    #[test]
    fn removing_every_entry_leaves_the_clients_and_a_block_that_lists_nothing() {
        let project = installed(Some("CLAUDE.md"), "33");
        assert_eq!(
            script(&project, &["remove", "33", "--yes"]),
            (Exit::Success, format!("{SKILL_PLAN}Done.\n"), String::new())
        );
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[]));
        assert!(agents_md(&[]).contains("Nothing is installed."));
        assert_eq!(
            Record::parse(&read(&project, RECORD)).unwrap(),
            Record {
                clients: ["claude-code".to_owned()].into(),
                entries: BTreeMap::new(),
            }
        );
        let mut expected = vec![
            ".agenticforge/".to_owned(),
            format!(".agenticforge/installed: {}", read(&project, RECORD)),
            format!("AGENTS.md: {}", agents_md(&[])),
            ".claude/".to_owned(),
            "CLAUDE.md: # The project\n".to_owned(),
        ];
        expected.extend(SKILL_FOLDERS.map(str::to_owned));
        expected.sort();
        assert_eq!(project.tree(), expected);
    }

    #[test]
    fn a_rule_with_its_values_filled_in_needs_consent() {
        let project = installed(None, "19");
        let rule = entry(RUST).files[0].text;
        project.write(RULE_PATH, &filled(rule));
        let before = project.tree();
        assert_eq!(
            script(&project, &["remove", "19", "--yes"]),
            (
                Exit::Refused,
                CHANGED_RULE_PLAN.to_owned(),
                removes_changed(RULE_PATH)
            )
        );
        assert_eq!(project.tree(), before);

        assert_eq!(
            script(&project, &["remove", "19", "--yes", "--force"]),
            (
                Exit::Success,
                format!("{CHANGED_RULE_PLAN}Done.\n"),
                String::new()
            )
        );
        assert!(!project.path(RULE_PATH).exists());
        assert_eq!(read(&project, "AGENTS.md"), agents_md(&[]));
    }

    #[test]
    fn the_question_names_the_files_marked_and_each_answer_is_kept() {
        let question = "Apply this plan, removing the files marked? [y/N] ";
        for (answer, exit, done) in [
            ("y\n", Exit::Success, "Done.\n"),
            ("n\n", Exit::Declined, ""),
            ("", Exit::Declined, ""),
        ] {
            let project = installed(None, "19");
            project.write(RULE_PATH, &filled(entry(RUST).files[0].text));
            let (got, stdout, _) =
                run_in(&project, Interaction::Terminal, &["remove", "19"], answer);
            assert_eq!(
                (got, stdout),
                (exit, format!("{CHANGED_RULE_PLAN}{question}{done}")),
                "{answer:?}"
            );
            assert_eq!(project.path(RULE_PATH).exists(), exit != Exit::Success);
        }
        let project = installed(None, "19");
        let (got, stdout, _) = run_in(&project, Interaction::Terminal, &["remove", "19"], "y\n");
        assert_eq!(got, Exit::Success);
        assert!(
            stdout.contains("\nApply this plan? [y/N] Done.\n"),
            "{stdout}"
        );
    }

    #[test]
    fn a_changed_copy_of_a_skill_needs_consent_and_the_other_does_not() {
        let project = installed(Some("CLAUDE.md"), "33");
        project.write(CLAUDE_SKILL_PATH, "# The project's own next-task\n");
        let before = project.tree();
        let plan = "Clients: claude-code\n\
                    Plan:\n  \
                    remove        .agents/skills/next-task/SKILL.md\n  \
                    remove        .claude/skills/next-task/SKILL.md  (changed since Agenticforge \
                    wrote it)\n  \
                    update block  AGENTS.md\n  \
                    replace       .agenticforge/installed\n";
        assert_eq!(
            script(&project, &["remove", "33", "--yes"]),
            (
                Exit::Refused,
                plan.to_owned(),
                removes_changed(CLAUDE_SKILL_PATH)
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn a_file_with_windows_line_endings_counts_as_unchanged() {
        let project = installed(None, "33");
        let skill = entry(NEXT_TASK).files[0].text;
        project.write(SKILL_PATH, &skill.replace('\n', "\r\n"));
        let (exit, stdout, stderr) = script(&project, &["remove", "33", "--yes"]);
        assert_eq!((exit, stderr.as_str()), (Exit::Success, ""));
        assert!(!stdout.contains("(changed"), "{stdout}");
        assert!(!project.path(SKILL_PATH).exists());
    }

    #[test]
    fn a_file_that_is_not_text_counts_as_changed() {
        let project = installed(None, "33");
        std::fs::write(project.path(SKILL_PATH), b"\xff\xfe").unwrap();
        let (exit, _, stderr) = script(&project, &["remove", "33", "--yes"]);
        assert_eq!((exit, stderr), (Exit::Refused, removes_changed(SKILL_PATH)));
        let (exit, _, stderr) = script(&project, &["remove", "33", "--yes", "--force"]);
        assert_eq!((exit, stderr.as_str()), (Exit::Success, ""));
        assert!(!project.path(SKILL_PATH).exists());
    }

    #[test]
    fn a_missing_file_needs_no_change_and_its_entry_is_still_removed() {
        let project = installed(Some("CLAUDE.md"), "33");
        std::fs::remove_file(project.path(SKILL_PATH)).unwrap();
        assert_eq!(
            script(&project, &["remove", "33", "--yes"]),
            (
                Exit::Success,
                "Clients: claude-code\n\
                 Plan:\n  \
                 remove        .claude/skills/next-task/SKILL.md\n  \
                 update block  AGENTS.md\n  \
                 replace       .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        let record = Record::parse(&read(&project, RECORD)).unwrap();
        assert!(record.entries.is_empty(), "{record:?}");
    }

    #[test]
    fn a_missing_configuration_entry_needs_no_change_and_the_others_are_removed() {
        let project = installed(Some(".codex/config.toml"), "39");
        std::fs::write(project.path(".mcp.json"), "{\"mcpServers\": {}}").unwrap();
        assert_eq!(
            script(&project, &["remove", "39", "--yes"]),
            (
                Exit::Success,
                "Clients: codex\n\
                 Plan:\n  \
                 edit          .codex/config.toml\n                  \
                 remove mcp_servers.doctrina\n  \
                 update block  AGENTS.md\n  \
                 replace       .agenticforge/installed\n\
                 Done.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(read(&project, ".codex/config.toml"), "# The project\n");
        assert_eq!(read(&project, ".mcp.json"), "{\"mcpServers\": {}}");
        let record = Record::parse(&read(&project, RECORD)).unwrap();
        assert!(record.entries.is_empty(), "{record:?}");
    }

    #[test]
    fn removes_an_entry_this_catalog_does_not_have() {
        let commit = catalog::DOCTRINA_COMMIT;
        for (line, number) in [
            (format!("9999 rule zig {commit}"), "9999"),
            (format!("33 rule rusty {commit}"), "33"),
        ] {
            let project = installed(None, "19");
            project.write("a.md", "zig\n");
            project.write(RECORD, &record_with_unknown(&line, "zig\n"));
            assert_eq!(
                script(&project, &["remove", number, "--yes"]),
                (
                    Exit::Success,
                    "Clients: none\n\
                     Plan:\n  \
                     remove        a.md\n  \
                     update block  AGENTS.md\n  \
                     replace       .agenticforge/installed\n\
                     Done.\n"
                        .to_owned(),
                    String::new()
                ),
                "{line}"
            );
            assert!(!project.path("a.md").exists());
            assert_eq!(read(&project, "AGENTS.md"), agents_md(&[RUST]));
            let record = Record::parse(&read(&project, RECORD)).unwrap();
            assert_eq!(record.entries.keys().copied().collect::<Vec<_>>(), [RUST]);
        }
    }

    #[test]
    fn refuses_to_keep_an_entry_this_catalog_does_not_have() {
        let commit = catalog::DOCTRINA_COMMIT;
        let project = installed(None, "19");
        project.write("a.md", "zig\n");
        project.write(
            RECORD,
            &record_with_unknown(&format!("9999 rule zig {commit}"), "zig\n"),
        );
        let before = project.tree();
        assert_eq!(
            script(&project, &["remove", "19", "--yes"]),
            (
                Exit::Refused,
                String::new(),
                "error: the record lists the rule zig as entry 9999, which this agenticforge \
                 doesn't have\n\
                 Use the version of agenticforge that wrote `.agenticforge/installed`, or a newer \
                 one, or remove the entry with `agenticforge remove` and its number.\n"
                    .to_owned()
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn leaves_out_the_entries_named_that_are_not_installed() {
        let project = installed(None, "19");
        let (exit, stdout, stderr) = script(&project, &["remove", "19,33", "--yes"]);
        assert_eq!((exit, stderr.as_str()), (Exit::Success, ""));
        assert!(
            stdout.starts_with("Clients: none\nNot installed, left out: next-task\nPlan:\n"),
            "{stdout}"
        );
        assert!(!project.path(RULE_PATH).exists());
    }

    #[test]
    fn with_no_entry_named_installed_there_is_nothing_to_remove() {
        let empty = TempProject::new();
        assert_eq!(
            script(&empty, &["remove", "19"]),
            (
                Exit::Success,
                "Not installed, left out: rust\n\
                 Nothing to remove: no entry named is installed.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(empty.tree(), Vec::<String>::new());

        let project = installed(None, "19");
        let before = project.tree();
        assert_eq!(
            script(&project, &["remove", "33"]),
            (
                Exit::Success,
                "Not installed, left out: next-task\n\
                 Nothing to remove: no entry named is installed.\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn a_number_no_entry_has_exits_with_2_and_writes_nothing() {
        let project = installed(None, "19");
        let before = project.tree();
        assert_eq!(
            script(&project, &["remove", "19", "9999", "--yes"]),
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

    #[test]
    fn without_yes_no_one_can_be_asked_and_nothing_is_written() {
        let project = installed(None, "19");
        let before = project.tree();
        let (exit, _, stderr) = script(&project, &["remove", "19"]);
        assert_eq!(
            (exit, stderr.as_str()),
            (
                Exit::Declined,
                "error: nothing was written, because no one can be asked: standard input or \
                 standard output isn't a terminal\n\
                 Pass `--yes` to apply the plan without asking.\n"
            )
        );
        assert_eq!(project.tree(), before);
    }

    #[test]
    fn refuses_a_recorded_file_reached_through_a_symbolic_link() {
        let project = installed(None, "33");
        let outside = TempProject::new();
        let skill = entry(NEXT_TASK).files[0].text;
        outside.write("SKILL.md", skill);
        std::fs::remove_file(project.path(SKILL_PATH)).unwrap();
        project.link_file(SKILL_PATH, &outside.path("SKILL.md"));
        let (exit, stdout, stderr) = script(&project, &["remove", "33", "--yes", "--force"]);
        assert_eq!(
            (exit, stdout.as_str(), stderr.as_str()),
            (
                Exit::Refused,
                "",
                "error: \".agents/skills/next-task/SKILL.md\" is a symbolic link, and Agenticforge \
                 never writes through one\n\
                 Nothing was written. Fix or move what it names, then run the command again.\n"
            )
        );
        assert_eq!(outside.tree(), [format!("SKILL.md: {skill}")]);
    }

    #[test]
    fn refuses_a_record_that_lists_a_file_the_plan_also_writes() {
        let project = installed(None, "19");
        let block = read(&project, "AGENTS.md");
        let commit = catalog::DOCTRINA_COMMIT;
        project.write(
            RECORD,
            &format!(
                "clients\n\
                 9999 rule zig {commit}\n  \
                 AGENTS.md {:016x}\n",
                fnv1a(block.as_bytes())
            ),
        );
        let before = project.tree();
        let (exit, _, stderr) = script(&project, &["remove", "9999", "--yes", "--force"]);
        assert_eq!(
            (exit, stderr.as_str()),
            (
                Exit::Refused,
                "error: the plan writes both \"AGENTS.md\" and \"AGENTS.md\", which can't both be \
                 written\n\
                 Nothing was written. Fix or move what it names, then run the command again.\n"
            )
        );
        assert_eq!(project.tree(), before);
    }
}
