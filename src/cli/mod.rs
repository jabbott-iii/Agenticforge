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
//! input, standard output, and standard error, and exits with the code it returns. It parses the
//! arguments against [`COMMANDS`], does what they ask, writes through [`Output`], and gives each
//! outcome one [`Exit`] code. Only `agenticforge mcp <name>` reads standard input: it hands it to
//! [`mcp::serve`] with standard output. `docs/cli.md` is the user reference, and
//! `docs/subsystems/cli.md` the design.
//!
//! # Example
//!
//! ```
//! use agenticforge::cli::{self, Exit, Output};
//!
//! let mut output = Output::new(Vec::new(), Vec::new());
//! let exit = cli::run(["--version".into()], std::io::empty(), &mut output);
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
use std::io::{self, BufRead, Write};

use args::{Request, UsageError};

use crate::mcp;

pub use args::{COMMANDS, Command, Flag};
pub use exit::Exit;
pub use output::Output;

/// Where `--help` sends a reader for the full reference.
const REFERENCE: &str = "https://github.com/jabbott-iii/Agenticforge/blob/main/docs/cli.md";

/// Runs `agenticforge` with `args`, the command line without the program name, reads `input` if
/// the command needs it, writes what it prints to `output`, and returns how it ended.
///
/// Every failure is written to standard error and returned as an [`Exit`] other than
/// [`Exit::Success`]; `run` never panics on its input.
pub fn run<I: BufRead, O: Write, E: Write>(
    args: impl IntoIterator<Item = OsString>,
    input: I,
    output: &mut Output<O, E>,
) -> Exit {
    run_with(mcp::SERVERS, args, input, output)
}

/// [`run`], with `servers` as the MCP servers that `agenticforge mcp` can run, so tests can give
/// it servers of their own.
fn run_with<I: BufRead, O: Write, E: Write>(
    servers: &[mcp::Server],
    args: impl IntoIterator<Item = OsString>,
    input: I,
    output: &mut Output<O, E>,
) -> Exit {
    match try_run(servers, args, input, output) {
        Ok(()) => Exit::Success,
        Err(error) => {
            output.error(&error, error.advice());
            error.exit()
        }
    }
}

fn try_run<I: BufRead, O: Write, E: Write>(
    servers: &[mcp::Server],
    args: impl IntoIterator<Item = OsString>,
    input: I,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let text = match args::parse(args).map_err(Error::Usage)? {
        Request::Help => help(&args::ROOT, COMMANDS.get(1..).unwrap_or_default()),
        Request::Version => version(),
        Request::Mcp(name) => {
            let Some(server) = servers.iter().find(|server| name == server.name) else {
                return Err(Error::Usage(UsageError::UnknownServer(name)));
            };
            return mcp::serve(server, input, output.stdout()).map_err(Error::from);
        }
    };
    output.result(&text).map_err(Error::Output)
}

/// The help for `command`: its usage line, the other `commands` with what each does, its flags,
/// and where the full reference is.
fn help(command: &Command, commands: &[Command]) -> String {
    Help { command, commands }.to_string()
}

/// Writes the help for a command, with each command's summary aligned after the longest usage
/// line, and each flag's after the longest flag.
struct Help<'a> {
    command: &'a Command,
    commands: &'a [Command],
}

impl fmt::Display for Help<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Help { command, commands } = self;
        write!(f, "Usage: {}\n\n", command.usage)?;
        if !commands.is_empty() {
            let width = commands
                .iter()
                .map(|other| other.usage.len())
                .max()
                .unwrap_or(0);
            f.write_str("Commands:\n")?;
            for other in *commands {
                writeln!(f, "  {:width$}  {}", other.usage, other.summary)?;
            }
            f.write_str("\n")?;
        }
        let width = command
            .flags
            .iter()
            .map(|flag| flag.name.len())
            .max()
            .unwrap_or(0);
        f.write_str("Flags:\n")?;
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
    /// Standard input couldn't be read.
    Input(io::Error),
    /// Standard output couldn't be written.
    Output(io::Error),
    /// The definition of an MCP server built into the binary is wrong.
    Server(mcp::ServerError),
}

impl From<mcp::Error> for Error {
    fn from(error: mcp::Error) -> Self {
        match error {
            mcp::Error::Server(error) => Self::Server(error),
            mcp::Error::Read(error) => Self::Input(error),
            mcp::Error::Write(error) => Self::Output(error),
        }
    }
}

impl Error {
    /// The exit code this failure gives.
    const fn exit(&self) -> Exit {
        match self {
            Self::Usage(_) => Exit::Usage,
            Self::Input(_) | Self::Output(_) | Self::Server(_) => Exit::Failure,
        }
    }

    /// What the user can do about it, as the second line of the message.
    const fn advice(&self) -> &'static str {
        match self {
            Self::Usage(_) => "Run `agenticforge --help` to see how to use it.",
            Self::Input(_) => {
                "Check where standard input comes from: the program that started the server may \
                 have failed."
            }
            Self::Output(_) => {
                "Check where standard output goes: the pipe may have closed, or the disk may be full."
            }
            Self::Server(_) => {
                "This is a bug in Agenticforge. Please report it at \
                 https://github.com/jabbott-iii/Agenticforge/issues."
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(error) => error.fmt(f),
            Self::Input(_) => f.write_str("couldn't read standard input"),
            Self::Output(_) => f.write_str("couldn't write to standard output"),
            Self::Server(_) => f.write_str("the MCP server's definition is wrong"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Usage(_) => None,
            Self::Input(error) | Self::Output(error) => Some(error),
            Self::Server(error) => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::output::tests::Failing;
    use super::*;

    const HELP: &str = "\
Usage: agenticforge [--help | --version]

Commands:
  agenticforge mcp <name>  Run the MCP server <name> on standard input and output

Flags:
  --help     Print this help and exit
  --version  Print the version and exit

The full reference: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/cli.md
";

    const USAGE_ADVICE: &str = "Run `agenticforge --help` to see how to use it.\n";

    /// Runs `run` on `args` and returns how it ended and what it wrote to each stream.
    fn run_on(args: &[&str]) -> (Exit, String, String) {
        let mut output = Output::new(Vec::new(), Vec::new());
        let exit = run(args.iter().map(OsString::from), io::empty(), &mut output);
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
    fn help_lists_every_command_after_the_root() {
        for command in COMMANDS.iter().skip(1) {
            assert!(HELP.contains(command.usage), "{}", command.usage);
            assert!(HELP.contains(command.summary), "{}", command.summary);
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
        let exit = run([OsString::from("--version")], io::empty(), &mut output);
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
        let exit = run([OsString::from("--no-such-flag")], io::empty(), &mut output);
        assert_eq!(exit, Exit::Usage);
        assert_eq!(output.into_parts().0, Vec::<u8>::new());
    }

    #[test]
    fn help_aligns_the_summaries_after_the_longest_flag() {
        let command = Command {
            name: "agenticforge test",
            usage: "agenticforge test [--a | --longer]",
            summary: "Test",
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
            help(&command, &[]),
            format!(
                "Usage: agenticforge test [--a | --longer]\n\n\
                 Flags:\n  --a       First\n  --longer  Second\n\n\
                 The full reference: {REFERENCE}\n"
            )
        );
    }

    #[test]
    fn help_aligns_the_command_summaries_after_the_longest_usage() {
        const fn command(usage: &'static str, summary: &'static str) -> Command {
            Command {
                name: "agenticforge x",
                usage,
                summary,
                flags: &[],
            }
        }
        let commands = [
            command("agenticforge x <a>", "One"),
            command("agenticforge xy <a> <b>", "Two"),
        ];
        assert_eq!(
            help(&command("agenticforge", "Root"), &commands),
            format!(
                "Usage: agenticforge\n\n\
                 Commands:\n  agenticforge x <a>       One\n  agenticforge xy <a> <b>  Two\n\n\
                 Flags:\n\n\
                 The full reference: {REFERENCE}\n"
            )
        );
    }

    /// The tool of the fixture server, which returns its `text` argument.
    fn echo(args: &mcp::Args) -> Result<String, mcp::ToolError> {
        args.get("text")
            .and_then(|text| text.as_str())
            .map(str::to_owned)
            .ok_or_else(|| mcp::ToolError::new("\"text\" must be a string"))
    }

    /// The servers `agenticforge mcp` can run in these tests: one that works, and one whose
    /// definition is wrong.
    const SERVERS: &[mcp::Server] = &[
        mcp::Server {
            name: "fixture",
            version: "1.2.3",
            tools: &[mcp::Tool {
                name: "echo",
                description: "Returns its text",
                input_schema: r#"{"type": "object"}"#,
                call: echo,
            }],
        },
        mcp::Server {
            name: "broken",
            version: "1.2.3",
            tools: &[mcp::Tool {
                name: "a b",
                description: "Has a space in its name",
                input_schema: r#"{"type": "object"}"#,
                call: echo,
            }],
        },
    ];

    /// Runs `run_with` on `args` with the fixture servers and `input`, and returns how it ended
    /// and what it wrote to each stream.
    fn run_mcp(args: &[&str], input: &str) -> (Exit, String, String) {
        let mut output = Output::new(Vec::new(), Vec::new());
        let exit = run_with(
            SERVERS,
            args.iter().map(OsString::from),
            input.as_bytes(),
            &mut output,
        );
        let (stdout, stderr) = output.into_parts();
        (
            exit,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    #[test]
    fn mcp_serves_the_named_server_until_standard_input_ends() {
        let input = concat!(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"echo","arguments":{"text":"hi"}}}"#,
            "\n",
        );
        assert_eq!(
            run_mcp(&["mcp", "fixture"], input),
            (
                Exit::Success,
                concat!(
                    r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1.2.3"}}}"#,
                    "\n",
                    r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"hi"}],"isError":false}}"#,
                    "\n",
                )
                .to_owned(),
                String::new()
            )
        );
    }

    #[test]
    fn mcp_with_no_input_exits_with_0_and_writes_nothing() {
        assert_eq!(
            run_mcp(&["mcp", "fixture"], ""),
            (Exit::Success, String::new(), String::new())
        );
    }

    #[test]
    fn mcp_with_an_unknown_server_exits_with_2_and_names_it() {
        assert_eq!(
            run_mcp(&["mcp", "fixture2"], "{}\n"),
            (
                Exit::Usage,
                String::new(),
                format!("error: unknown MCP server \"fixture2\"\n{USAGE_ADVICE}")
            )
        );
    }

    #[test]
    fn mcp_without_a_server_name_exits_with_2() {
        assert_eq!(
            run_mcp(&["mcp"], ""),
            (
                Exit::Usage,
                String::new(),
                format!("error: \"agenticforge mcp\" needs a server name\n{USAGE_ADVICE}")
            )
        );
    }

    #[test]
    fn mcp_with_a_wrong_server_definition_exits_with_1_and_asks_for_a_bug_report() {
        assert_eq!(
            run_mcp(&["mcp", "broken"], "{}\n"),
            (
                Exit::Failure,
                String::new(),
                "error: the MCP server's definition is wrong: the tool name \"a b\" isn't 1 to \
                 128 characters, each an ASCII letter or digit, '_', '-', or '.'\n\
                 This is a bug in Agenticforge. Please report it at \
                 https://github.com/jabbott-iii/Agenticforge/issues.\n"
                    .to_owned()
            )
        );
    }

    /// A reader that always fails with the message `gone`.
    struct Gone;

    impl io::Read for Gone {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("gone"))
        }
    }

    #[test]
    fn mcp_with_a_standard_input_that_fails_exits_with_1() {
        let mut output = Output::new(Vec::new(), Vec::new());
        let args = ["mcp", "fixture"].map(OsString::from);
        let exit = run_with(SERVERS, args, io::BufReader::new(Gone), &mut output);
        let (stdout, stderr) = output.into_parts();
        assert_eq!(exit, Exit::Failure);
        assert_eq!(stdout, Vec::<u8>::new());
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            "error: couldn't read standard input: gone\n\
             Check where standard input comes from: the program that started the server may \
             have failed.\n"
        );
    }

    #[test]
    fn mcp_with_a_standard_output_that_fails_exits_with_1() {
        let mut output = Output::new(Failing { only_flush: false }, Vec::new());
        let args = ["mcp", "fixture"].map(OsString::from);
        let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
        let exit = run_with(SERVERS, args, input.as_bytes(), &mut output);
        assert_eq!(exit, Exit::Failure);
        assert_eq!(
            String::from_utf8(output.into_parts().1).unwrap(),
            "error: couldn't write to standard output: disk full\n\
             Check where standard output goes: the pipe may have closed, or the disk may be full.\n"
        );
    }
}
