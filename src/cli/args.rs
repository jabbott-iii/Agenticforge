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

//! The command tree and the parser that reads the command line against it.
//!
//! [`COMMANDS`] is the one list of the commands and their flags. The parser accepts only what it
//! lists, `--help` prints it, and the test in `tests/cli_doc.rs` compares it with `docs/cli.md`,
//! so the three can't disagree. The arguments come from whoever runs the command, so the parser
//! treats them as untrusted: it never panics on one, and an error shows the argument escaped, so
//! a control character in it can't rewrite the terminal.

use std::ffi::{OsStr, OsString};
use std::fmt;

/// One command of `agenticforge`: the words that start it, how to call it, and its flags.
#[derive(Debug)]
pub struct Command {
    /// The words a user types to run it, starting with `agenticforge`.
    pub name: &'static str,
    /// The usage line that `--help` prints.
    pub usage: &'static str,
    /// The flags it accepts, in the order `--help` lists them.
    pub flags: &'static [Flag],
}

/// A flag that a command accepts.
#[derive(Debug)]
pub struct Flag {
    /// The flag as a user types it, such as `--help`.
    pub name: &'static str,
    /// What the flag does, as `--help` describes it.
    pub summary: &'static str,
    /// What the command does when the flag is given.
    pub(crate) request: Request,
}

/// What the command line asks `agenticforge` to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    /// Print the help.
    Help,
    /// Print the version.
    Version,
}

/// `agenticforge` itself. With no arguments it prints the help.
pub(crate) const ROOT: Command = Command {
    name: "agenticforge",
    usage: "agenticforge [--help | --version]",
    flags: &[
        Flag {
            name: "--help",
            summary: "Print this help and exit",
            request: Request::Help,
        },
        Flag {
            name: "--version",
            summary: "Print the version and exit",
            request: Request::Version,
        },
    ],
};

/// Every command of `agenticforge`, starting with `agenticforge` itself.
pub const COMMANDS: &[Command] = &[ROOT];

/// A command line that `agenticforge` doesn't accept.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum UsageError {
    /// An argument starts with `-` but isn't a flag the command accepts.
    UnknownFlag(OsString),
    /// An argument that isn't a flag doesn't name a command.
    UnknownCommand(OsString),
    /// Another argument follows a flag that must stand alone, such as `--help`.
    UnexpectedArgument {
        /// The flag that must stand alone.
        after: &'static str,
        /// The first argument after it.
        argument: OsString,
    },
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFlag(flag) => write!(f, "unknown flag {}", Shown(flag)),
            Self::UnknownCommand(command) => write!(f, "unknown command {}", Shown(command)),
            Self::UnexpectedArgument { after, argument } => {
                write!(f, "unexpected argument {} after {after:?}", Shown(argument))
            }
        }
    }
}

impl std::error::Error for UsageError {}

/// An argument as an error shows it: in double quotes, escaped as Rust escapes a string, so a
/// line break shows as `\n` and an invisible character as `\u{…}`. Bytes that aren't valid
/// UTF-8, or UTF-16 on Windows, show as U+FFFD, the replacement character.
struct Shown<'a>(&'a OsStr);

impl fmt::Display for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0.to_string_lossy())
    }
}

/// Reads the command line, without the program name, and returns what it asks for.
///
/// With no arguments, it asks for the help. A flag that must stand alone, such as `--help`, has to
/// be the only argument.
///
/// # Errors
///
/// Returns [`UsageError::UnknownFlag`] for an argument that starts with `-` and isn't one of the
/// flags in [`ROOT`], [`UsageError::UnknownCommand`] for any other argument that isn't one of
/// those flags, and [`UsageError::UnexpectedArgument`] for an argument after a flag that must
/// stand alone.
pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Request, UsageError> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(Request::Help);
    };
    let Some(flag) = ROOT.flags.iter().find(|flag| first == flag.name) else {
        return Err(if first.as_encoded_bytes().starts_with(b"-") {
            UsageError::UnknownFlag(first)
        } else {
            UsageError::UnknownCommand(first)
        });
    };
    match args.next() {
        None => Ok(flag.request),
        Some(argument) => Err(UsageError::UnexpectedArgument {
            after: flag.name,
            argument,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str]) -> Result<Request, UsageError> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn asks_for_the_help_with_no_arguments() {
        assert_eq!(parse_strs(&[]), Ok(Request::Help));
    }

    #[test]
    fn asks_for_the_help_with_help() {
        assert_eq!(parse_strs(&["--help"]), Ok(Request::Help));
    }

    #[test]
    fn asks_for_the_version_with_version() {
        assert_eq!(parse_strs(&["--version"]), Ok(Request::Version));
    }

    #[test]
    fn rejects_an_unknown_flag() {
        assert_eq!(
            parse_strs(&["--no-such-flag"]),
            Err(UsageError::UnknownFlag("--no-such-flag".into()))
        );
    }

    #[test]
    fn rejects_a_short_flag() {
        assert_eq!(
            parse_strs(&["-h"]),
            Err(UsageError::UnknownFlag("-h".into()))
        );
    }

    #[test]
    fn rejects_a_lone_dash_as_a_flag() {
        assert_eq!(parse_strs(&["-"]), Err(UsageError::UnknownFlag("-".into())));
    }

    #[test]
    fn rejects_a_value_attached_to_a_flag() {
        assert_eq!(
            parse_strs(&["--help=all"]),
            Err(UsageError::UnknownFlag("--help=all".into()))
        );
    }

    #[test]
    fn rejects_a_flag_in_another_case() {
        assert_eq!(
            parse_strs(&["--HELP"]),
            Err(UsageError::UnknownFlag("--HELP".into()))
        );
    }

    #[test]
    fn rejects_a_planned_command_as_unknown() {
        assert_eq!(
            parse_strs(&["list"]),
            Err(UsageError::UnknownCommand("list".into()))
        );
    }

    #[test]
    fn rejects_an_empty_argument_as_an_unknown_command() {
        assert_eq!(
            parse_strs(&[""]),
            Err(UsageError::UnknownCommand(OsString::new()))
        );
    }

    #[test]
    fn rejects_an_argument_after_help() {
        assert_eq!(
            parse_strs(&["--help", "list"]),
            Err(UsageError::UnexpectedArgument {
                after: "--help",
                argument: "list".into(),
            })
        );
    }

    #[test]
    fn rejects_a_second_flag_after_version() {
        assert_eq!(
            parse_strs(&["--version", "--help"]),
            Err(UsageError::UnexpectedArgument {
                after: "--version",
                argument: "--help".into(),
            })
        );
    }

    #[test]
    fn reports_only_the_first_problem() {
        assert_eq!(
            parse_strs(&["--bad", "--worse"]),
            Err(UsageError::UnknownFlag("--bad".into()))
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_an_argument_that_is_not_utf8_without_panicking() {
        use std::os::unix::ffi::OsStringExt;

        let flag = OsString::from_vec(vec![b'-', b'-', 0xFF]);
        let error = parse([flag.clone()]).unwrap_err();
        assert_eq!(error, UsageError::UnknownFlag(flag));
        assert_eq!(error.to_string(), "unknown flag \"--\u{FFFD}\"");
    }

    #[cfg(windows)]
    #[test]
    fn rejects_an_argument_that_is_not_utf16_without_panicking() {
        use std::os::windows::ffi::OsStringExt;

        let flag = OsString::from_wide(&[u16::from(b'-'), u16::from(b'-'), 0xD800]);
        let error = parse([flag.clone()]).unwrap_err();
        assert_eq!(error, UsageError::UnknownFlag(flag));
        assert_eq!(error.to_string(), "unknown flag \"--\u{FFFD}\"");
    }

    #[test]
    fn names_an_unknown_flag_in_quotes() {
        let error = UsageError::UnknownFlag("--no-such-flag".into());
        assert_eq!(error.to_string(), "unknown flag \"--no-such-flag\"");
    }

    #[test]
    fn names_an_unknown_command_in_quotes() {
        let error = UsageError::UnknownCommand("list".into());
        assert_eq!(error.to_string(), "unknown command \"list\"");
    }

    #[test]
    fn shows_an_empty_argument_as_empty_quotes() {
        let error = UsageError::UnknownCommand(OsString::new());
        assert_eq!(error.to_string(), "unknown command \"\"");
    }

    #[test]
    fn names_the_flag_an_unexpected_argument_follows() {
        let error = UsageError::UnexpectedArgument {
            after: "--help",
            argument: "list".into(),
        };
        assert_eq!(
            error.to_string(),
            "unexpected argument \"list\" after \"--help\""
        );
    }

    #[test]
    fn escapes_control_and_invisible_characters_in_an_argument() {
        // A line break, an escape sequence that would turn the terminal red, a quote, and a
        // right-to-left override, which would reverse the text after it.
        let error = UsageError::UnknownFlag("--a\nb\u{1b}[31m\"\u{202e}c".into());
        assert_eq!(
            error.to_string(),
            r#"unknown flag "--a\nb\u{1b}[31m\"\u{202e}c""#
        );
    }

    #[test]
    fn root_comes_first_in_the_commands() {
        assert_eq!(
            COMMANDS.first().map(|command| command.name),
            Some(ROOT.name)
        );
    }

    #[test]
    fn every_flag_is_long_ascii_and_listed_once() {
        for command in COMMANDS {
            for (index, flag) in command.flags.iter().enumerate() {
                assert!(flag.name.starts_with("--"), "{}", flag.name);
                assert!(flag.name.is_ascii(), "{}", flag.name);
                assert!(
                    command.flags[..index]
                        .iter()
                        .all(|other| other.name != flag.name),
                    "{} is listed twice",
                    flag.name
                );
            }
        }
    }

    #[test]
    fn every_flag_of_the_root_parses_to_its_request() {
        for flag in ROOT.flags {
            assert_eq!(parse_strs(&[flag.name]), Ok(flag.request), "{}", flag.name);
        }
    }
}
