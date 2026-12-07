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
use agenticforge::mcp;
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
        &agenticforge(&os(&["list", "--kind", "agent"])),
        Exit::Usage,
        "",
        "error: unknown kind \"agent\"\n\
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
/// `<doctrina-commit>`, and each file's hash, as `<hash>`.
fn normalized_record(record: &str) -> String {
    record
        .replace(catalog::DOCTRINA_COMMIT, "<doctrina-commit>")
        .lines()
        .map(|line| match line.strip_prefix("  ") {
            Some(file) => format!("  {} <hash>\n", file.rsplit_once(' ').unwrap().0),
            None => format!("{line}\n"),
        })
        .collect()
}

/// Checks that each hash in the record is the hash of the file it names, as the project holds it.
fn assert_record_hashes(project: &TempProject) {
    let record = project.read(".agenticforge/installed");
    let files = record.lines().filter_map(|line| line.strip_prefix("  "));
    let mut count = 0;
    for file in files {
        let (path, hash) = file.rsplit_once(' ').unwrap();
        let actual = install::fnv1a(project.read(path).as_bytes());
        assert_eq!(hash, format!("{actual:016x}"), "{path}");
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

/// Each server built into the binary answers `server/discover` on standard output, with nothing
/// else there, and exits with 0 when standard input closes. The binary has no server until task
/// M4.4 adds `doctrina`.
#[test]
fn every_built_in_server_answers_on_standard_output_and_exits_when_input_closes() {
    let discover = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":"#,
        r#"{"io.modelcontextprotocol/protocolVersion":"2026-07-28","#,
        r#""io.modelcontextprotocol/clientCapabilities":{}}}}"#,
        "\n",
    );
    for server in mcp::SERVERS {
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
