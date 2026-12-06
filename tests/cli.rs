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
//! standard error, and exits with the code the library returns.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, Output, Stdio};

use agenticforge::catalog;
use agenticforge::cli::{self, Exit};
use agenticforge::mcp;

/// Runs the built binary with `args` and standard input closed.
fn agenticforge(args: &[OsString]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// Runs the library's `cli::run` in this process, as the binary would with `args`.
fn in_process(args: &[OsString]) -> (Exit, Vec<u8>, Vec<u8>) {
    let mut output = cli::Output::new(Vec::new(), Vec::new());
    let exit = cli::run(args.iter().cloned(), std::io::empty(), &mut output);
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
fn no_arguments_print_the_help_and_exit_with_0() {
    let (_, help, _) = in_process(&os(&["--help"]));
    let output = agenticforge(&[]);
    assert_eq!(
        (output.status.code(), output.stdout, output.stderr),
        (Some(0), help, Vec::new())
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
