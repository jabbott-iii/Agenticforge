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

//! The repository's development tool, run as `cargo xtask <command>` through the alias in
//! `.cargo/config.toml`.
//!
//! It has no commands yet. Task M1.5 adds the first, `deps`, and `docs/subsystems/xtask.md` lists
//! the rest, each with the task that adds it. Until then, every invocation fails with a usage
//! error, so that a check such as `cargo xtask deps` can't appear to pass before it exists.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

/// The exit code for a command line that names no known command.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    let code = run(std::env::args_os().skip(1), &mut std::io::stderr().lock());
    ExitCode::from(code)
}

/// Runs the command that `args` names, writes any message to `stderr`, and returns the exit code.
fn run(mut args: impl Iterator<Item = OsString>, stderr: &mut impl Write) -> u8 {
    let problem = match args.next() {
        Some(command) => format!("unknown command `{}`", command.display()),
        None => "no command given".to_owned(),
    };
    // Ignoring a failed write is correct: with standard error gone, nothing is left to report it on.
    let _ = writeln!(
        stderr,
        "cargo xtask: {problem}\n\
         usage: cargo xtask <command>\n\
         no commands are built yet; docs/subsystems/xtask.md lists the planned ones"
    );
    USAGE_ERROR
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `run` on `args` and returns its exit code and what it wrote to standard error.
    fn run_on(args: Vec<OsString>) -> (u8, String) {
        let mut stderr = Vec::new();
        let code = run(args.into_iter(), &mut stderr);
        (code, String::from_utf8(stderr).unwrap())
    }

    fn message(problem: &str) -> String {
        format!(
            "cargo xtask: {problem}\n\
             usage: cargo xtask <command>\n\
             no commands are built yet; docs/subsystems/xtask.md lists the planned ones\n"
        )
    }

    #[test]
    fn rejects_a_missing_command_as_a_usage_error() {
        assert_eq!(run_on(vec![]), (2, message("no command given")));
    }

    #[test]
    fn rejects_a_planned_command_as_unknown() {
        assert_eq!(
            run_on(vec!["deps".into(), "--check".into()]),
            (2, message("unknown command `deps`"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn names_a_command_that_is_not_utf8_without_panicking() {
        use std::os::unix::ffi::OsStringExt;

        let command = OsString::from_vec(vec![b'd', 0xFF]);
        assert_eq!(
            run_on(vec![command]),
            (2, message("unknown command `d\u{FFFD}`"))
        );
    }

    #[cfg(windows)]
    #[test]
    fn names_a_command_that_is_not_utf16_without_panicking() {
        use std::os::windows::ffi::OsStringExt;

        let command = OsString::from_wide(&[u16::from(b'd'), 0xD800]);
        assert_eq!(
            run_on(vec![command]),
            (2, message("unknown command `d\u{FFFD}`"))
        );
    }
}
