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

//! End-to-end tests: the built `agenticforge` binary, run with real arguments, as a user runs it.
//!
//! The unit tests in `src/cli/` check each outcome in the library. These check what only the
//! binary does: that `main` passes the arguments through, writes to the real standard output and
//! standard error, and exits with the code the library returns. The tests of `add` run it in a
//! temporary copy of a fixture project, and check every file it leaves there.

mod common;

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, Output, Stdio};

use agenticforge::catalog;
use agenticforge::cli::{self, Context, Exit, Interaction};
use agenticforge::install::{self, Project};
use common::{TempProject, assert_snapshot};

/// The fixture project's `AGENTS.md`, the project's own text, which `add` keeps.
const FIXTURE_AGENTS: &str = include_str!("fixtures/projects/claude-code/AGENTS.md");

/// The fixture project's `CLAUDE.md`, the marker of Claude Code, which `add` leaves alone.
const FIXTURE_CLAUDE: &str = include_str!("fixtures/projects/claude-code/CLAUDE.md");

/// What `add 19` prints for the fixture project before it asks or writes.
const PLAN_19: &str = "Clients: claude-code\n\
                       Plan:\n  \
                       create        .claude/rules/rust.md\n  \
                       update block  AGENTS.md\n  \
                       create        .agenticforge/installed\n";

/// Runs the built binary with `args` and standard input closed.
fn agenticforge(args: &[OsString]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// What `add 19` prints for the fixture project when the project has its own
/// `.claude/rules/rust.md`.
const PLAN_19_REPLACE: &str = "Clients: claude-code\n\
                               Plan:\n  \
                               replace       .claude/rules/rust.md  (Agenticforge didn't write it)\n  \
                               update block  AGENTS.md\n  \
                               create        .agenticforge/installed\n";

/// Runs the built binary with `args` in the folder of `project`, with standard input closed, as a
/// script runs it.
fn agenticforge_in(project: &TempProject, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .args(args)
        .current_dir(project.root())
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// Runs the library's `cli::run` in this process, as the binary would with `args`.
fn in_process(args: &[OsString]) -> (Exit, Vec<u8>, Vec<u8>) {
    let mut output = cli::Output::new(Vec::new(), Vec::new());
    let context = Context {
        input: std::io::empty(),
        interaction: Interaction::Script,
        project: Project::new("no-project"),
    };
    let exit = cli::run(args.iter().cloned(), context, &mut output);
    let (stdout, stderr) = output.into_parts();
    (exit, stdout, stderr)
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

/// Checks that the binary ends with `exit` and writes exactly `stdout` and `stderr`.
fn assert_output(output: &Output, exit: Exit, stdout: &str, stderr: &str) {
    assert_eq!(output.status.code(), Some(i32::from(exit.code())));
    assert_eq!(String::from_utf8_lossy(&output.stdout), stdout);
    assert_eq!(String::from_utf8_lossy(&output.stderr), stderr);
}

#[test]
fn help_prints_what_the_library_prints_and_exits_with_0() {
    let args = os(&["--help"]);
    let (exit, stdout, stderr) = in_process(&args);
    let output = agenticforge(&args);
    assert_eq!(exit, Exit::Success);
    assert!(stdout.starts_with(b"Usage: agenticforge"));
    assert_eq!(
        (output.status.code(), output.stdout, output.stderr),
        (Some(0), stdout, stderr)
    );
}

#[test]
fn no_arguments_print_the_list_and_exit_with_0_when_no_one_can_be_asked() {
    let (exit, list, _) = in_process(&os(&["list"]));
    assert_eq!(exit, Exit::Success);
    let output = agenticforge(&[]);
    assert_eq!(
        (output.status.code(), output.stdout, output.stderr),
        (Some(0), list, Vec::new())
    );
}

#[test]
fn version_prints_the_package_version_and_the_doctrina_commit_and_exits_with_0() {
    assert_output(
        &agenticforge(&os(&["--version"])),
        Exit::Success,
        &format!(
            "agenticforge {}\nDoctrina commit {}\n",
            env!("CARGO_PKG_VERSION"),
            catalog::DOCTRINA_COMMIT
        ),
        "",
    );
}

#[test]
fn list_prints_every_entry_with_its_number_and_exits_with_0() {
    let args = os(&["list"]);
    let (exit, stdout, stderr) = in_process(&args);
    let output = agenticforge(&args);
    assert_eq!(
        (output.status.code(), &output.stdout, &output.stderr),
        (Some(i32::from(exit.code())), &stdout, &stderr)
    );
    assert_eq!(exit, Exit::Success);
    let text = String::from_utf8(output.stdout).unwrap();
    let width = catalog::ENTRIES
        .iter()
        .map(|entry| entry.number.to_string().len())
        .max()
        .unwrap();
    for entry in catalog::ENTRIES {
        let start = format!("  {:>width$}  {} ", entry.number, entry.name);
        assert!(
            text.lines().any(|line| line.starts_with(&start)),
            "{start:?} in {text}"
        );
    }
}

#[test]
fn list_with_a_kind_prints_only_that_kind_and_exits_with_0() {
    let output = agenticforge(&os(&["list", "--kind", "skill"]));
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("Skills:\n"), "{text}");
    let skills = catalog::ENTRIES
        .iter()
        .filter(|entry| entry.kind == catalog::Kind::Skill)
        .count();
    assert_eq!(text.lines().count(), 1 + skills, "{text}");
}

#[test]
fn list_with_an_unknown_kind_exits_with_2_and_names_it() {
    assert_output(
        &agenticforge(&os(&["list", "--kind", "agents"])),
        Exit::Usage,
        "",
        "error: unknown kind \"agents\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn show_prints_the_text_of_the_entry_and_exits_with_0() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/catalog/doctrina/rules/android.md"
    ))
    .unwrap();
    assert_output(&agenticforge(&os(&["show", "1"])), Exit::Success, &text, "");
}

#[test]
fn show_with_an_unknown_number_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["show", "9999"])),
        Exit::Usage,
        "",
        "error: no entry has the number 9999\n\
         Run `agenticforge list` to see the number of each entry.\n",
    );
}

#[test]
fn show_with_an_invalid_number_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["show", "one"])),
        Exit::Usage,
        "",
        "error: invalid entry number \"one\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn an_unknown_flag_exits_with_2_and_names_the_flag() {
    assert_output(
        &agenticforge(&os(&["--no-such-flag"])),
        Exit::Usage,
        "",
        "error: unknown flag \"--no-such-flag\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn an_argument_after_help_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["--help", "extra"])),
        Exit::Usage,
        "",
        "error: unexpected argument \"extra\" after \"--help\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn mcp_without_a_server_name_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["mcp"])),
        Exit::Usage,
        "",
        "error: \"agenticforge mcp\" needs a server name\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn mcp_with_an_unknown_server_exits_with_2_before_reading_input() {
    assert_output(
        &agenticforge(&os(&["mcp", "no-such-server"])),
        Exit::Usage,
        "",
        "error: unknown MCP server \"no-such-server\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

/// The record with what changes from one Doctrina commit to the next replaced: the commit, as
/// `<doctrina-commit>`, and each hash of a file, as `<hash>`.
fn normalized_record(record: &str) -> String {
    record
        .replace(catalog::DOCTRINA_COMMIT, "<doctrina-commit>")
        .lines()
        .map(|line| match line.strip_prefix("  ") {
            Some(file) => {
                let mut words = file.split(' ');
                let path = words.next().unwrap();
                let hashes: Vec<&str> = words.map(|_| " <hash>").collect();
                format!("  {path}{}\n", hashes.concat())
            }
            None => format!("{line}\n"),
        })
        .collect()
}

/// Checks that each hash in the record is the hash of the file it names, as the project holds it,
/// and that a rule's file, under `.claude/rules/`, also has the hash of its general text.
fn assert_record_hashes(project: &TempProject) {
    let record = project.read(".agenticforge/installed");
    let files = record.lines().filter_map(|line| line.strip_prefix("  "));
    let mut count = 0;
    for file in files {
        let words: Vec<&str> = file.split(' ').collect();
        let text = project.read(words[0]);
        let mut expected = vec![
            words[0].to_owned(),
            format!("{:016x}", install::fnv1a(text.as_bytes())),
        ];
        if words[0].starts_with(".claude/rules/") {
            expected.push(format!("{:016x}", install::general_hash(&text).unwrap()));
        }
        assert_eq!(words, expected, "{file}");
        count += 1;
    }
    assert!(count > 0, "{record}");
}

#[test]
fn add_with_yes_writes_the_files_the_block_and_the_record_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    let output = agenticforge_in(&project, &["add", "19", "33", "--yes"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_snapshot(
        "add-claude-code-stdout.txt",
        &String::from_utf8(output.stdout).unwrap(),
    );
    assert_eq!(
        project.files(),
        [
            ".agenticforge/installed",
            ".agents/skills/next-task/SKILL.md",
            ".claude/rules/rust.md",
            ".claude/skills/next-task/SKILL.md",
            "AGENTS.md",
            "CLAUDE.md",
        ]
    );
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    let skill = catalog::find(33).unwrap().main_file().unwrap().text;
    assert_eq!(project.read(".claude/rules/rust.md"), rule);
    assert_eq!(project.read(".agents/skills/next-task/SKILL.md"), skill);
    assert_eq!(project.read(".claude/skills/next-task/SKILL.md"), skill);
    assert_eq!(project.read("CLAUDE.md"), FIXTURE_CLAUDE);
    let agents = project.read("AGENTS.md");
    assert!(agents.starts_with(FIXTURE_AGENTS), "{agents}");
    assert_snapshot("add-claude-code-agents.txt", &agents);
    assert_record_hashes(&project);
    assert_snapshot(
        "add-claude-code-record.txt",
        &normalized_record(&project.read(".agenticforge/installed")),
    );
}

#[test]
fn add_again_changes_nothing_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    let first = agenticforge_in(&project, &["add", "19", "33", "--yes"]);
    assert_eq!(first.status.code(), Some(0));
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19", "33", "--yes"]),
        Exit::Success,
        "Nothing to add: every entry named is already installed.\n",
        "",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn add_keeps_the_installed_entries_in_the_block_and_the_record() {
    let project = TempProject::from_fixture("claude-code");
    let first = agenticforge_in(&project, &["add", "33", "--yes"]);
    assert_eq!(first.status.code(), Some(0));
    assert_output(
        &agenticforge_in(&project, &["add", "19", "33", "--yes"]),
        Exit::Success,
        "Clients: claude-code\n\
         Already installed, left as they are: next-task\n\
         Plan:\n  \
         create        .claude/rules/rust.md\n  \
         update block  AGENTS.md\n  \
         replace       .agenticforge/installed\n\
         Done.\n",
        "",
    );
    // Adding 19 and 33 at once and adding them one at a time leave the same project.
    let together = TempProject::from_fixture("claude-code");
    let output = agenticforge_in(&together, &["add", "19", "33", "--yes"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(project.contents(), together.contents());
}

#[test]
fn add_without_yes_exits_with_4_and_writes_nothing_when_no_one_can_be_asked() {
    let project = TempProject::from_fixture("claude-code");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19"]),
        Exit::Declined,
        PLAN_19,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn add_exits_with_3_and_writes_nothing_when_a_file_it_did_not_write_is_in_the_way() {
    let project = TempProject::from_fixture("claude-code");
    project.write(".claude/rules/rust.md", "# The project's own Rust rule\n");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19", "--yes"]),
        Exit::Refused,
        PLAN_19_REPLACE,
        "error: \".claude/rules/rust.md\" already exists\n\
         Agenticforge didn't write that file. Pass `--force` to replace it, or move it away, \
         then run the command again.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn add_with_force_replaces_a_file_it_did_not_write_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    project.write(".claude/rules/rust.md", "# The project's own Rust rule\n");
    assert_output(
        &agenticforge_in(&project, &["add", "19", "--yes", "--force"]),
        Exit::Success,
        &format!("{PLAN_19_REPLACE}Done.\n"),
        "",
    );
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    assert_eq!(project.read(".claude/rules/rust.md"), rule);
    assert_record_hashes(&project);
}

#[test]
fn add_with_an_unknown_number_exits_with_2_and_writes_nothing() {
    let project = TempProject::from_fixture("claude-code");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19", "9999", "--yes"]),
        Exit::Usage,
        "",
        "error: no entry has the number 9999\n\
         Run `agenticforge list` to see the number of each entry.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn add_with_the_number_of_an_mcp_server_exits_with_2_and_writes_nothing() {
    // Until tasks M4.6 and M4.7 install modules, `add` refuses their numbers.
    let project = TempProject::from_fixture("claude-code");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19", "39", "--yes"]),
        Exit::Usage,
        "",
        "error: entry 39 is the mcp-server doctrina, which this version of agenticforge can't \
         install yet\n\
         Leave its number out: this version installs only rules and skills.\n",
    );
    assert_eq!(project.contents(), before);
}

/// The Doctrina commit that `tests/fixtures/rules/rust.md` comes from, which
/// `tests/fixtures/rules/SOURCE` records.
const OLD_COMMIT: &str = "859b86d535a2a5c540e7884c4a5455ab8b2e3401";

/// The rule `rust` as Doctrina first added it.
const OLD_RUST: &str = include_str!("fixtures/rules/rust.md");

/// What an older `agenticforge` wrote for `next-task`, for these tests.
const OLD_SKILL: &str = "# next-task, as an older Doctrina had it\n";

/// `rule` with each value of its **Project details** filled in, and its general text as it is:
/// every value of `rust` starts on its line with its placeholder.
fn filled(rule: &str) -> String {
    rule.replace(":** [FILL IN", ":** [FILLED")
}

/// A copy of the fixture project in which an older `agenticforge`, before the project used Claude
/// Code, installed `rust` and `next-task`, and the project filled in the rule's values. The skill's
/// file holds `skill`.
fn project_with_older_entries(skill: &str) -> TempProject {
    let project = TempProject::from_fixture("claude-code");
    project.write(".claude/rules/rust.md", &filled(OLD_RUST));
    project.write(".agents/skills/next-task/SKILL.md", skill);
    project.write(
        ".agenticforge/installed",
        &format!(
            "clients\n\
             19 rule rust {OLD_COMMIT}\n  \
             .claude/rules/rust.md {:016x} {:016x}\n\
             33 skill next-task {OLD_COMMIT}\n  \
             .agents/skills/next-task/SKILL.md {:016x}\n",
            install::fnv1a(OLD_RUST.as_bytes()),
            install::general_hash(OLD_RUST).unwrap(),
            install::fnv1a(OLD_SKILL.as_bytes()),
        ),
    );
    project
}

/// What `update` prints for [`project_with_older_entries`] before it asks or writes, as
/// `docs/cli.md` shows it.
const UPDATE_PLAN: &str = "Clients: claude-code\n\
                           Plan:\n  \
                           merge         .claude/rules/rust.md\n  \
                           replace       .agents/skills/next-task/SKILL.md\n  \
                           create        .claude/skills/next-task/SKILL.md\n  \
                           update block  AGENTS.md\n  \
                           replace       .agenticforge/installed\n";

/// What `update` prints for [`project_with_older_entries`] when the project changed the skill.
const UPDATE_PLAN_CHANGED: &str = "Clients: claude-code\n\
                                   Plan:\n  \
                                   merge         .claude/rules/rust.md\n  \
                                   replace       .agents/skills/next-task/SKILL.md  (changed \
                                   since Agenticforge wrote it)\n  \
                                   create        .claude/skills/next-task/SKILL.md\n  \
                                   update block  AGENTS.md\n  \
                                   replace       .agenticforge/installed\n";

/// What `update --yes` prints to standard error when the project changed the skill, as
/// `docs/cli.md` shows it.
const UPDATE_CHANGED_ERROR: &str = "error: \".agents/skills/next-task/SKILL.md\" changed since \
                                    Agenticforge wrote it\n\
                                    Nothing was written. Pass `--force` to replace your changes \
                                    with the new version, or leave its entry's number out, then \
                                    run the command again.\n";

/// Checks that the project holds `next-task` and `rust` at this binary's commit, with the values
/// the project filled in kept in `rust`, and that the record says so.
fn assert_updated(project: &TempProject) {
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    let skill = catalog::find(33).unwrap().main_file().unwrap().text;
    let updated = project.read(".claude/rules/rust.md");
    assert_eq!(
        updated,
        install::merge_rule(&filled(OLD_RUST), rule).unwrap().text
    );
    // Each of the 14 values the first text had keeps what the project filled in, the value
    // Doctrina added since keeps its placeholder, and the general text is the new one.
    assert_eq!(filled(OLD_RUST).matches(":** [FILLED").count(), 14);
    assert_eq!(updated.matches(":** [FILLED").count(), 14);
    assert!(updated.contains("\n- **Languages:** [FILL IN"), "{updated}");
    assert_eq!(install::general_hash(&updated), install::general_hash(rule));
    assert_eq!(project.read(".agents/skills/next-task/SKILL.md"), skill);
    assert_eq!(project.read(".claude/skills/next-task/SKILL.md"), skill);
    assert!(project.read("AGENTS.md").starts_with(FIXTURE_AGENTS));
    assert_eq!(project.read("CLAUDE.md"), FIXTURE_CLAUDE);
    assert_record_hashes(project);
    let record = project.read(".agenticforge/installed");
    assert!(!record.contains(OLD_COMMIT), "{record}");
    assert!(record.contains("\nclients claude-code\n"), "{record}");
}

#[test]
fn update_keeps_the_values_of_an_older_rule_and_exits_with_0() {
    let project = project_with_older_entries(OLD_SKILL);
    assert_output(
        &agenticforge_in(&project, &["update", "--yes"]),
        Exit::Success,
        &format!("{UPDATE_PLAN}Done.\n"),
        "",
    );
    assert_updated(&project);
    assert_output(
        &agenticforge_in(&project, &["update", "--yes"]),
        Exit::Success,
        "Nothing to update: the installed entries are up to date.\n",
        "",
    );
}

#[test]
fn update_exits_with_3_and_writes_nothing_when_a_skill_was_changed() {
    let project = project_with_older_entries("# The project's own next-task\n");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["update", "--yes"]),
        Exit::Refused,
        UPDATE_PLAN_CHANGED,
        UPDATE_CHANGED_ERROR,
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn update_with_force_replaces_a_changed_skill_and_exits_with_0() {
    let project = project_with_older_entries("# The project's own next-task\n");
    assert_output(
        &agenticforge_in(&project, &["update", "--yes", "--force"]),
        Exit::Success,
        &format!("{UPDATE_PLAN_CHANGED}Done.\n"),
        "",
    );
    assert_updated(&project);
}

#[test]
fn update_without_yes_exits_with_4_and_writes_nothing_when_no_one_can_be_asked() {
    let project = project_with_older_entries(OLD_SKILL);
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["update"]),
        Exit::Declined,
        UPDATE_PLAN,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn update_after_add_has_nothing_to_update_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    let first = agenticforge_in(&project, &["add", "19", "33", "--yes"]);
    assert_eq!(first.status.code(), Some(0));
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["update"]),
        Exit::Success,
        "Nothing to update: the installed entries are up to date.\n",
        "",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn update_examples_in_the_reference_are_what_the_binary_prints() {
    let reference = include_str!("../docs/cli.md");
    assert!(
        reference.contains(&format!("```text\n{UPDATE_PLAN}```\n")),
        "docs/cli.md lacks the plan of `update`"
    );
    assert!(
        reference.contains(&format!("```text\n{UPDATE_CHANGED_ERROR}```\n")),
        "docs/cli.md lacks the error of `update`"
    );
}

/// What `remove 33` prints for the fixture project after `add 19 33`, before it asks or writes,
/// as `docs/cli.md` shows it.
const REMOVE_PLAN: &str = "Clients: claude-code\n\
                           Plan:\n  \
                           remove        .agents/skills/next-task/SKILL.md\n  \
                           remove        .claude/skills/next-task/SKILL.md\n  \
                           update block  AGENTS.md\n  \
                           replace       .agenticforge/installed\n";

/// What `remove 19` prints for the fixture project after `add 19`, once the project filled in the
/// rule's values.
const REMOVE_PLAN_CHANGED: &str = "Clients: claude-code\n\
                                   Plan:\n  \
                                   remove        .claude/rules/rust.md  (changed since \
                                   Agenticforge wrote it)\n  \
                                   update block  AGENTS.md\n  \
                                   replace       .agenticforge/installed\n";

/// What `remove 19 --yes` prints to standard error when the project filled in the rule's values,
/// as `docs/cli.md` shows it.
const REMOVE_CHANGED_ERROR: &str = "error: \".claude/rules/rust.md\" changed since Agenticforge \
                                    wrote it\n\
                                    Nothing was written. Copy what you need from the file, then \
                                    pass `--force` to remove it, or leave its entry's number out, \
                                    then run the command again.\n";

/// A copy of the fixture project in which `add` installed `numbers`.
fn project_with(numbers: &str) -> TempProject {
    let project = TempProject::from_fixture("claude-code");
    let output = agenticforge_in(&project, &["add", numbers, "--yes"]);
    assert_eq!(output.status.code(), Some(0));
    project
}

/// A copy of the fixture project with `rust` installed and its values filled in.
fn project_with_a_filled_in_rule() -> TempProject {
    let project = project_with("19");
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    project.write(".claude/rules/rust.md", &filled(rule));
    project
}

#[test]
fn remove_deletes_the_files_the_record_lists_and_updates_the_block_and_the_record() {
    let project = project_with("19,33");
    assert_output(
        &agenticforge_in(&project, &["remove", "33", "--yes"]),
        Exit::Success,
        &format!("{REMOVE_PLAN}Done.\n"),
        "",
    );
    // The files left, the block, and the record are what adding `rust` alone writes.
    assert_eq!(project.contents(), project_with("19").contents());
    assert!(project.read("AGENTS.md").starts_with(FIXTURE_AGENTS));
    assert_record_hashes(&project);
    // The skill's folders stay, empty.
    assert!(project.path(".agents/skills/next-task").is_dir());
    assert!(project.path(".claude/skills/next-task").is_dir());
}

#[test]
fn remove_exits_with_3_and_writes_nothing_when_a_file_was_changed() {
    let project = project_with_a_filled_in_rule();
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["remove", "19", "--yes"]),
        Exit::Refused,
        REMOVE_PLAN_CHANGED,
        REMOVE_CHANGED_ERROR,
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn remove_with_force_deletes_a_changed_file_and_exits_with_0() {
    let project = project_with_a_filled_in_rule();
    assert_output(
        &agenticforge_in(&project, &["remove", "19", "--yes", "--force"]),
        Exit::Success,
        &format!("{REMOVE_PLAN_CHANGED}Done.\n"),
        "",
    );
    assert_eq!(
        project.files(),
        [".agenticforge/installed", "AGENTS.md", "CLAUDE.md"]
    );
    let agents = project.read("AGENTS.md");
    assert!(agents.starts_with(FIXTURE_AGENTS), "{agents}");
    assert!(agents.contains("\nNothing is installed.\n"), "{agents}");
    assert_eq!(project.read("CLAUDE.md"), FIXTURE_CLAUDE);
    let record = project.read(".agenticforge/installed");
    assert_eq!(
        record
            .lines()
            .filter(|line| !line.starts_with('#'))
            .collect::<Vec<_>>(),
        ["clients claude-code"]
    );
}

#[test]
fn remove_without_yes_exits_with_4_and_writes_nothing_when_no_one_can_be_asked() {
    let project = project_with("19,33");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["remove", "33"]),
        Exit::Declined,
        REMOVE_PLAN,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn remove_with_an_unknown_number_exits_with_2_and_writes_nothing() {
    let project = project_with("19");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["remove", "19", "9999", "--yes"]),
        Exit::Usage,
        "",
        "error: no entry has the number 9999\n\
         Run `agenticforge list` to see the number of each entry.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn remove_examples_in_the_reference_are_what_the_binary_prints() {
    let reference = include_str!("../docs/cli.md");
    assert!(
        reference.contains(&format!("```text\n{REMOVE_PLAN}```\n")),
        "docs/cli.md lacks the plan of `remove`"
    );
    assert!(
        reference.contains(&format!("```text\n{REMOVE_CHANGED_ERROR}```\n")),
        "docs/cli.md lacks the error of `remove`"
    );
}

/// Each server built into the binary, one for each module that has one, answers
/// `server/discover` on standard output, with nothing else there, and exits with 0 when standard
/// input closes. `tests/mcp.rs` holds whole conversations with `doctrina` and `roadmap`.
#[test]
fn every_built_in_server_answers_on_standard_output_and_exits_when_input_closes() {
    let discover = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":"#,
        r#"{"io.modelcontextprotocol/protocolVersion":"2026-07-28","#,
        r#""io.modelcontextprotocol/clientCapabilities":{}}}}"#,
        "\n",
    );
    // So the loop below runs at least once.
    assert!(catalog::servers().any(|server| server.name == "doctrina"));
    for server in catalog::servers() {
        let mut child = Command::new(env!("CARGO_BIN_EXE_agenticforge"))
            .args(["mcp", server.name])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // Dropping standard input after the write closes it, which ends the server.
        child
            .stdin
            .take()
            .unwrap()
            .write_all(discover.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", server.name);
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "{}",
            server.name
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        let expected_info = format!(
            r#""io.modelcontextprotocol/serverInfo":{{"name":"{}","version":"{}"}}"#,
            server.name, server.version
        );
        assert_eq!(stdout.lines().count(), 1, "{stdout}");
        assert!(
            stdout.starts_with(r#"{"jsonrpc":"2.0","id":1,"result":{"#),
            "{stdout}"
        );
        assert!(stdout.contains(&expected_info), "{stdout}");
    }
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf8_exits_with_2_without_panicking() {
    use std::os::unix::ffi::OsStringExt;

    assert_output(
        &agenticforge(&[OsString::from_vec(vec![b'x', 0xFF])]),
        Exit::Usage,
        "",
        "error: unknown command \"x\u{FFFD}\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[cfg(windows)]
#[test]
fn an_argument_that_is_not_utf16_exits_with_2_without_panicking() {
    use std::os::windows::ffi::OsStringExt;

    assert_output(
        &agenticforge(&[OsString::from_wide(&[u16::from(b'x'), 0xD800])]),
        Exit::Usage,
        "",
        "error: unknown command \"x\u{FFFD}\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

/// `/dev/full` accepts the open and fails every write with "No space left on device", which only
/// Linux provides.
#[cfg(target_os = "linux")]
#[test]
fn a_standard_output_that_fails_exits_with_1() {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(full)
        .output()
        .unwrap();
    assert_output(
        &output,
        Exit::Failure,
        "",
        "error: couldn't write to standard output: No space left on device (os error 28)\n\
         Check where standard output goes: the pipe may have closed, or the disk may be full.\n",
    );
}
