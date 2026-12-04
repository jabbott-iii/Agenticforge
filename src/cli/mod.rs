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

//! The `agenticforge` command line: its arguments, its output, and its exit codes.
//!
//! [`run`] is the whole command. The binary calls it with the process's arguments, standard
//! output, and standard error, and exits with the code it returns. It parses the arguments
//! against [`COMMANDS`], does what they ask, writes through [`Output`], and gives each outcome
//! one [`Exit`] code. `docs/cli.md` is the user reference, and `docs/subsystems/cli.md` the
//! design.
//!
//! # Example
//!
//! ```
//! use agenticforge::cli::{self, Exit, Output};
//!
//! let mut output = Output::new(Vec::new(), Vec::new());
//! let exit = cli::run(["--version".into()], &mut output);
//! let (stdout, stderr) = output.into_parts();
//!
//! assert_eq!(exit, Exit::Success);
//! assert_eq!(stdout, format!("agenticforge {}\n", env!("CARGO_PKG_VERSION")).into_bytes());
//! assert!(stderr.is_empty());
//! ```

mod args;
mod exit;
mod output;

use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};

use args::{Request, UsageError};

pub use args::{COMMANDS, Command, Flag};
pub use exit::Exit;
pub use output::Output;

/// Where `--help` sends a reader for the full reference.
const REFERENCE: &str = "https://github.com/jabbott-iii/Agenticforge/blob/main/docs/cli.md";

/// Runs `agenticforge` with `args`, the command line without the program name, writes what it
/// prints to `output`, and returns how it ended.
///
/// Every failure is written to standard error and returned as an [`Exit`] other than
/// [`Exit::Success`]; `run` never panics on its input.
pub fn run<O: Write, E: Write>(
    args: impl IntoIterator<Item = OsString>,
    output: &mut Output<O, E>,
) -> Exit {
    match try_run(args, output) {
        Ok(()) => Exit::Success,
        Err(error) => {
            output.error(&error, error.advice());
            error.exit()
        }
    }
}

fn try_run<O: Write, E: Write>(
    args: impl IntoIterator<Item = OsString>,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let text = match args::parse(args).map_err(Error::Usage)? {
        Request::Help => help(&args::ROOT),
        Request::Version => version(),
    };
    output.result(&text).map_err(Error::Output)
}

/// The help for `command`: its usage line, its flags, and where the full reference is.
fn help(command: &Command) -> String {
    Help(command).to_string()
}

/// Writes the help for a command, with each flag's summary aligned after the longest flag.
struct Help<'a>(&'a Command);

impl fmt::Display for Help<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Help(command) = self;
        let width = command
            .flags
            .iter()
            .map(|flag| flag.name.len())
            .max()
            .unwrap_or(0);
        write!(f, "Usage: {}\n\nFlags:\n", command.usage)?;
        for flag in command.flags {
            writeln!(f, "  {:width$}  {}", flag.name, flag.summary)?;
        }
        write!(f, "\nThe full reference: {REFERENCE}\n")
    }
}

/// The text `--version` prints.
fn version() -> String {
    format!("agenticforge {}\n", env!("CARGO_PKG_VERSION"))
}

/// Why a run of `agenticforge` didn't succeed.
#[derive(Debug)]
enum Error {
    /// The command line was invalid.
    Usage(UsageError),
    /// Standard output couldn't be written.
    Output(io::Error),
}

impl Error {
    /// The exit code this failure gives.
    const fn exit(&self) -> Exit {
        match self {
            Self::Usage(_) => Exit::Usage,
            Self::Output(_) => Exit::Failure,
        }
    }

    /// What the user can do about it, as the second line of the message.
    const fn advice(&self) -> &'static str {
        match self {
            Self::Usage(_) => "Run `agenticforge --help` to see how to use it.",
            Self::Output(_) => {
                "Check where standard output goes: the pipe may have closed, or the disk may be full."
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(error) => error.fmt(f),
            Self::Output(_) => f.write_str("couldn't write to standard output"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Usage(_) => None,
            Self::Output(error) => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::output::tests::Failing;
    use super::*;

    const HELP: &str = "\
Usage: agenticforge [--help | --version]

Flags:
  --help     Print this help and exit
  --version  Print the version and exit

The full reference: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/cli.md
";

    const USAGE_ADVICE: &str = "Run `agenticforge --help` to see how to use it.\n";

    /// Runs `run` on `args` and returns how it ended and what it wrote to each stream.
    fn run_on(args: &[&str]) -> (Exit, String, String) {
        let mut output = Output::new(Vec::new(), Vec::new());
        let exit = run(args.iter().map(OsString::from), &mut output);
        let (stdout, stderr) = output.into_parts();
        (
            exit,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    #[test]
    fn help_prints_the_usage_and_every_flag() {
        assert_eq!(
            run_on(&["--help"]),
            (Exit::Success, HELP.to_owned(), String::new())
        );
    }

    #[test]
    fn help_lists_every_flag_of_the_root() {
        for flag in args::ROOT.flags {
            assert!(HELP.contains(flag.name), "{}", flag.name);
        }
    }

    #[test]
    fn no_arguments_print_the_help() {
        assert_eq!(run_on(&[]), (Exit::Success, HELP.to_owned(), String::new()));
    }

    #[test]
    fn version_prints_the_package_version() {
        assert_eq!(
            run_on(&["--version"]),
            (
                Exit::Success,
                format!("agenticforge {}\n", env!("CARGO_PKG_VERSION")),
                String::new()
            )
        );
    }

    #[test]
    fn an_unknown_flag_exits_with_2_and_names_the_flag() {
        assert_eq!(
            run_on(&["--no-such-flag"]),
            (
                Exit::Usage,
                String::new(),
                format!("error: unknown flag \"--no-such-flag\"\n{USAGE_ADVICE}")
            )
        );
    }

    #[test]
    fn an_unknown_command_exits_with_2_and_names_the_command() {
        assert_eq!(
            run_on(&["list"]),
            (
                Exit::Usage,
                String::new(),
                format!("error: unknown command \"list\"\n{USAGE_ADVICE}")
            )
        );
    }

    #[test]
    fn an_argument_after_version_exits_with_2() {
        assert_eq!(
            run_on(&["--version", "--help"]),
            (
                Exit::Usage,
                String::new(),
                format!(
                    "error: unexpected argument \"--help\" after \"--version\"\n{USAGE_ADVICE}"
                )
            )
        );
    }

    #[test]
    fn a_standard_output_that_fails_exits_with_1() {
        let mut output = Output::new(Failing { only_flush: false }, Vec::new());
        let exit = run([OsString::from("--version")], &mut output);
        assert_eq!(exit, Exit::Failure);
        assert_eq!(
            String::from_utf8(output.into_parts().1).unwrap(),
            "error: couldn't write to standard output: disk full\n\
             Check where standard output goes: the pipe may have closed, or the disk may be full.\n"
        );
    }

    #[test]
    fn a_standard_error_that_fails_still_gives_the_exit_code() {
        let mut output = Output::new(Vec::new(), Failing { only_flush: false });
        let exit = run([OsString::from("--no-such-flag")], &mut output);
        assert_eq!(exit, Exit::Usage);
        assert_eq!(output.into_parts().0, Vec::<u8>::new());
    }

    #[test]
    fn help_aligns_the_summaries_after_the_longest_flag() {
        let command = Command {
            name: "agenticforge test",
            usage: "agenticforge test [--a | --longer]",
            flags: &[
                Flag {
                    name: "--a",
                    summary: "First",
                    request: Request::Help,
                },
                Flag {
                    name: "--longer",
                    summary: "Second",
                    request: Request::Version,
                },
            ],
        };
        assert_eq!(
            help(&command),
            format!(
                "Usage: agenticforge test [--a | --longer]\n\n\
                 Flags:\n  --a       First\n  --longer  Second\n\n\
                 The full reference: {REFERENCE}\n"
            )
        );
    }
}
