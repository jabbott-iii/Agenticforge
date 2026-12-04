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
use std::process::{Command, Output, Stdio};

use agenticforge::cli::{self, Exit};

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
    let exit = cli::run(args.iter().cloned(), &mut output);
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
fn version_prints_the_package_version_and_exits_with_0() {
    assert_output(
        &agenticforge(&os(&["--version"])),
        Exit::Success,
        &format!("agenticforge {}\n", env!("CARGO_PKG_VERSION")),
        "",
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
