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

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::PathBuf;

use super::numbers::{self, Numbers, NumbersError};
use crate::catalog::Kind;
use crate::clients::Client;

/// One command of `agenticforge`: the words that start it, how to call it, what it does, and its
/// flags.
#[derive(Debug)]
pub struct Command {
    /// The words a user types to run it, starting with `agenticforge`.
    pub name: &'static str,
    /// The usage line that `--help` prints.
    pub usage: &'static str,
    /// What the command does, which `agenticforge --help` prints beside the usage line of each
    /// command other than `agenticforge` itself.
    pub summary: &'static str,
    /// The flags it accepts, in the order `--help` lists them.
    pub flags: &'static [Flag],
}

/// A flag that a command accepts.
#[derive(Debug)]
pub struct Flag {
    /// The flag as a user types it, such as `--help`.
    pub name: &'static str,
    /// What the flag does. `--help` prints it for the flags of `agenticforge` itself; another
    /// command's flags appear in its usage line.
    pub summary: &'static str,
    /// What the command line asks for when the flag is its only argument, as with `--help`, or
    /// `None` for a flag that changes what its command does, as `--kind` does for `list`.
    pub(crate) request: Option<Request>,
}

/// What the command line asks `agenticforge` to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    /// Print the list and, when a person is at the terminal, ask for numbers to add.
    Prompt,
    /// Print the help.
    Help,
    /// Print the version.
    Version,
    /// List the catalog's entries: those of every kind, or only those of this one.
    List(Option<Kind>),
    /// Print the text of the entry with this number, which may not exist.
    Show(u32),
    /// Add entries to the project in the current folder.
    Add(Add),
    /// Bring installed entries of the project in the current folder to this binary's version.
    Update(Update),
    /// Remove installed entries from the project in the current folder.
    Remove(Remove),
    /// Run an MCP server.
    Mcp(Mcp),
}

/// What `agenticforge add` asks for: the entries, the clients named, and how to confirm.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Add {
    /// The numbers of the entries to add, each once, which may not exist.
    pub(crate) numbers: BTreeSet<u32>,
    /// The clients named with `--client`, which count as used whether the project has their
    /// markers or not.
    pub(crate) clients: BTreeSet<Client>,
    /// Whether `--yes` was given: apply the plan without asking.
    pub(crate) yes: bool,
    /// Whether `--force` was given: also replace the files Agenticforge didn't write.
    pub(crate) force: bool,
}

/// What `agenticforge update` asks for: the entries, and how to confirm.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Update {
    /// The numbers of the entries to update, each once, which may not exist, or none for every
    /// installed entry.
    pub(crate) numbers: BTreeSet<u32>,
    /// Whether `--yes` was given: apply the plan without asking.
    pub(crate) yes: bool,
    /// Whether `--force` was given: also replace the files the user changed, and drop the values
    /// the new rules have no name for.
    pub(crate) force: bool,
}

/// What `agenticforge remove` asks for: the entries, and how to confirm.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Remove {
    /// The numbers of the entries to remove, each once, which may not exist.
    pub(crate) numbers: BTreeSet<u32>,
    /// Whether `--yes` was given: apply the plan without asking.
    pub(crate) yes: bool,
    /// Whether `--force` was given: also remove the files the user changed.
    pub(crate) force: bool,
}

/// What `agenticforge mcp` asks for: the server, and the project it serves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mcp {
    /// The name of the server to run, which may not exist.
    pub(crate) name: OsString,
    /// The folder `--root` names, which may not exist, or `None` for the current folder.
    pub(crate) root: Option<PathBuf>,
}

/// `agenticforge` itself. With no arguments it prints the list and, on a terminal, asks for
/// numbers to add.
pub(crate) const ROOT: Command = Command {
    name: "agenticforge",
    usage: "agenticforge [--help | --version]",
    summary: "Print the list, and on a terminal ask for numbers to add",
    flags: &[
        Flag {
            name: "--help",
            summary: "Print this help and exit",
            request: Some(Request::Help),
        },
        Flag {
            name: "--version",
            summary: "Print the version and the Doctrina commit, and exit",
            request: Some(Request::Version),
        },
    ],
};

/// What `--kind` needs after it, in the message for a `--kind` without it.
const KIND_NAMES: &str = "a kind: rule, skill, agent, or mcp-server";

/// `agenticforge list`'s one flag, which takes a kind after it.
const KIND: Flag = Flag {
    name: "--kind",
    summary: "List only the entries of one kind: rule, skill, agent, or mcp-server",
    request: None,
};

/// `agenticforge list`, which prints every entry of the catalog with its number.
pub(crate) const LIST: Command = Command {
    name: "agenticforge list",
    usage: "agenticforge list [--kind rule|skill|agent|mcp-server]",
    summary: "Print every rule, skill, agent, and MCP server with its number",
    flags: &[KIND],
};

/// `agenticforge show <number>`, which prints the text of an entry.
pub(crate) const SHOW: Command = Command {
    name: "agenticforge show",
    usage: "agenticforge show <number>",
    summary: "Print the text of the entry with <number>",
    flags: &[],
};

/// The flag of `agenticforge add` that names a client, which takes the client's name after it.
const CLIENT: Flag = Flag {
    name: "--client",
    summary: "Also install for this client: claude-code, codex, cursor, antigravity, or copilot",
    request: None,
};

/// The flag of `agenticforge add` that applies the plan without asking.
const YES: Flag = Flag {
    name: "--yes",
    summary: "Apply the plan without asking",
    request: None,
};

/// The flag of `agenticforge add` that also replaces the files Agenticforge didn't write.
const FORCE: Flag = Flag {
    name: "--force",
    summary: "Also replace the files the plan lists that Agenticforge didn't write",
    request: None,
};

/// `agenticforge add <numbers>`, which copies entries into the project in the current folder.
pub(crate) const ADD: Command = Command {
    name: "agenticforge add",
    usage: "agenticforge add <numbers> [--client <name>]... [--yes] [--force]",
    summary: "Copy the entries with <numbers> into the project in this folder",
    flags: &[CLIENT, YES, FORCE],
};

/// The flag of `agenticforge update` that also replaces what the user changed.
const UPDATE_FORCE: Flag = Flag {
    name: "--force",
    summary: "Also replace the files you changed, and drop the values the plan lists",
    request: None,
};

/// `agenticforge update [<numbers>]`, which brings installed entries to this binary's version.
pub(crate) const UPDATE: Command = Command {
    name: "agenticforge update",
    usage: "agenticforge update [<numbers>] [--yes] [--force]",
    summary: "Update the installed entries, or those with <numbers>, keeping their Project details",
    flags: &[YES, UPDATE_FORCE],
};

/// The flag of `agenticforge remove` that also removes what the user changed.
const REMOVE_FORCE: Flag = Flag {
    name: "--force",
    summary: "Also remove the files you changed since Agenticforge wrote them",
    request: None,
};

/// `agenticforge remove <numbers>`, which removes installed entries from the project in the
/// current folder.
pub(crate) const REMOVE: Command = Command {
    name: "agenticforge remove",
    usage: "agenticforge remove <numbers> [--yes] [--force]",
    summary: "Remove the installed entries with <numbers> from the project in this folder",
    flags: &[YES, REMOVE_FORCE],
};

/// The flag of `agenticforge mcp` that names the project the server serves, which takes a folder
/// after it.
const PROJECT_ROOT: Flag = Flag {
    name: "--root",
    summary: "Serve the project in this folder instead of the current one",
    request: None,
};

/// `agenticforge mcp <name>`, which runs an MCP server built into the binary until standard input
/// closes.
pub(crate) const MCP: Command = Command {
    name: "agenticforge mcp",
    usage: "agenticforge mcp <name> [--root <dir>]",
    summary: "Run the MCP server <name> on standard input and output",
    flags: &[PROJECT_ROOT],
};

/// Every command of `agenticforge`, starting with `agenticforge` itself.
pub const COMMANDS: &[Command] = &[ROOT, LIST, SHOW, ADD, UPDATE, REMOVE, MCP];

/// A command line that `agenticforge` doesn't accept.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum UsageError {
    /// An argument starts with `-` but isn't a flag the command accepts.
    UnknownFlag(OsString),
    /// An argument that isn't a flag doesn't name a command.
    UnknownCommand(OsString),
    /// Another argument follows a flag that must stand alone, such as `--help`, or a command's
    /// last argument.
    UnexpectedArgument {
        /// The flag that must stand alone, or the usage of the command whose arguments are
        /// complete.
        after: &'static str,
        /// The first argument after it.
        argument: OsString,
    },
    /// A command, or a flag that takes a value, lacks an argument it needs.
    MissingArgument {
        /// The command, such as `agenticforge mcp`, or the flag, such as `--kind`.
        command: &'static str,
        /// What it lacks, such as `a server name`.
        what: &'static str,
    },
    /// `--kind` names a kind that the catalog doesn't have.
    UnknownKind(OsString),
    /// `agenticforge show` was given something other than a whole number from 0 to
    /// 4,294,967,295 (`u32::MAX`), written in the digits 0 to 9.
    InvalidNumber(OsString),
    /// An item of the numbers for `agenticforge add`, or of those typed at the prompt, is neither
    /// a number nor a range of two numbers.
    InvalidNumbers(OsString),
    /// A range of the numbers for `agenticforge add`, or of those typed at the prompt, ends before
    /// it starts.
    BackwardRange(OsString),
    /// The numbers for `agenticforge add`, or those typed at the prompt, expand to more than
    /// 1,000 numbers ([`numbers::MAX_NUMBERS`]).
    TooManyNumbers,
    /// `--client` names a client that Agenticforge doesn't know.
    UnknownClient(OsString),
    /// `agenticforge mcp` names a server that isn't built into the binary.
    UnknownServer(OsString),
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFlag(flag) => write!(f, "unknown flag {}", Shown(flag)),
            Self::UnknownCommand(command) => write!(f, "unknown command {}", Shown(command)),
            Self::UnexpectedArgument { after, argument } => {
                write!(f, "unexpected argument {} after {after:?}", Shown(argument))
            }
            Self::MissingArgument { command, what } => write!(f, "{command:?} needs {what}"),
            Self::UnknownKind(kind) => write!(f, "unknown kind {}", Shown(kind)),
            Self::InvalidNumber(number) => write!(f, "invalid entry number {}", Shown(number)),
            Self::InvalidNumbers(item) => {
                write!(f, "invalid entry number or range {}", Shown(item))
            }
            Self::BackwardRange(range) => {
                write!(f, "the range {} ends before it starts", Shown(range))
            }
            Self::TooManyNumbers => f.write_str("the numbers expand to more than 1,000 entries"),
            Self::UnknownClient(client) => write!(f, "unknown client {}", Shown(client)),
            Self::UnknownServer(name) => write!(f, "unknown MCP server {}", Shown(name)),
        }
    }
}

impl std::error::Error for UsageError {}

impl From<NumbersError> for UsageError {
    fn from(error: NumbersError) -> Self {
        match error {
            NumbersError::Invalid(item) => Self::InvalidNumbers(item.into()),
            NumbersError::Backward(range) => Self::BackwardRange(range.into()),
            NumbersError::TooMany => Self::TooManyNumbers,
        }
    }
}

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
/// With no arguments, it asks for the list and the prompt. A flag that must stand alone, such as
/// `--help`, has to be the only argument. `list` takes nothing more, or `--kind` and a kind.
/// `show` takes exactly one more argument, an entry number, which the parser doesn't look up.
/// `add` and `remove` take entry numbers and their flags, in any order, and `update` takes its
/// flags and, in any order among them, entry numbers or none. `mcp` takes the server's name, which
/// the parser doesn't look up either, and `--root` and a folder, once, before or after it.
///
/// # Errors
///
/// Returns [`UsageError::UnknownFlag`] for an argument that starts with `-` and isn't one of the
/// flags in [`ROOT`], or that follows a command and isn't one of its flags;
/// [`UsageError::UnknownCommand`] for any other first argument that isn't one of those flags or a
/// command; [`UsageError::MissingArgument`] for `show` without a number, `add` or `remove`
/// without numbers, `update` with arguments that hold no numbers, `mcp` without a name, `--kind`
/// without a kind, `--client` without a client, or `--root` without a folder;
/// [`UsageError::UnknownKind`] for a kind that isn't `rule` or `skill`;
/// [`UsageError::UnknownClient`] for a client Agenticforge doesn't know;
/// [`UsageError::InvalidNumber`] for a number that isn't one; [`UsageError::InvalidNumbers`],
/// [`UsageError::BackwardRange`], or [`UsageError::TooManyNumbers`] for the numbers of `add`,
/// `update`, or `remove`; and
/// [`UsageError::UnexpectedArgument`] for an argument after a flag that must stand alone, after
/// the last argument a command takes, or a second `--root`.
pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Request, UsageError> {
    let mut args = args.into_iter();
    let Some(first) = args.next() else {
        return Ok(Request::Prompt);
    };
    match first.to_str() {
        Some("list") => return parse_list(args),
        Some("show") => return parse_show(args),
        Some("add") => return parse_add(args),
        Some("update") => return parse_update(args),
        Some("remove") => return parse_remove(args),
        Some("mcp") => return parse_mcp(args),
        _ => {}
    }
    // Every flag of the root stands alone, so each has a request of its own.
    let Some((flag, request)) = ROOT
        .flags
        .iter()
        .find(|flag| first == flag.name)
        .and_then(|flag| Some((flag, flag.request.clone()?)))
    else {
        return Err(if starts_with_dash(&first) {
            UsageError::UnknownFlag(first)
        } else {
            UsageError::UnknownCommand(first)
        });
    };
    match args.next() {
        None => Ok(request),
        Some(argument) => Err(UsageError::UnexpectedArgument {
            after: flag.name,
            argument,
        }),
    }
}

/// Reads the arguments after `list`: none, or `--kind` and the name of a kind.
fn parse_list(mut args: impl Iterator<Item = OsString>) -> Result<Request, UsageError> {
    let Some(argument) = args.next() else {
        return Ok(Request::List(None));
    };
    if argument != KIND.name {
        return Err(if starts_with_dash(&argument) {
            UsageError::UnknownFlag(argument)
        } else {
            UsageError::UnexpectedArgument {
                after: LIST.usage,
                argument,
            }
        });
    }
    let Some(name) = args.next() else {
        return Err(UsageError::MissingArgument {
            command: KIND.name,
            what: KIND_NAMES,
        });
    };
    let Some(kind) = Kind::ALL.into_iter().find(|kind| name == kind.name()) else {
        return Err(UsageError::UnknownKind(name));
    };
    no_more(&LIST, args)?;
    Ok(Request::List(Some(kind)))
}

/// Reads the arguments after `show`: one entry number.
fn parse_show(mut args: impl Iterator<Item = OsString>) -> Result<Request, UsageError> {
    let Some(argument) = args.next() else {
        return Err(UsageError::MissingArgument {
            command: SHOW.name,
            what: "an entry number",
        });
    };
    if starts_with_dash(&argument) {
        return Err(UsageError::UnknownFlag(argument));
    }
    let Some(number) = entry_number(&argument) else {
        return Err(UsageError::InvalidNumber(argument));
    };
    no_more(&SHOW, args)?;
    Ok(Request::Show(number))
}

/// Reads the arguments after `add`: entry numbers, and the flags of `add`, in any order.
fn parse_add(mut args: impl Iterator<Item = OsString>) -> Result<Request, UsageError> {
    let mut add = Add::default();
    let mut numbers = Numbers::default();
    while let Some(argument) = args.next() {
        if argument == YES.name {
            add.yes = true;
        } else if argument == FORCE.name {
            add.force = true;
        } else if argument == CLIENT.name {
            let Some(name) = args.next() else {
                return Err(UsageError::MissingArgument {
                    command: CLIENT.name,
                    what: "a client: claude-code, codex, cursor, antigravity, or copilot",
                });
            };
            let Some(client) = Client::ALL.into_iter().find(|client| name == client.name()) else {
                return Err(UsageError::UnknownClient(name));
            };
            add.clients.insert(client);
        } else if starts_with_dash(&argument) {
            return Err(UsageError::UnknownFlag(argument));
        } else {
            match argument.into_string() {
                Ok(text) => numbers.read(&text)?,
                Err(argument) => return Err(UsageError::InvalidNumbers(argument)),
            }
        }
    }
    add.numbers = numbers.into_set();
    if add.numbers.is_empty() {
        return Err(UsageError::MissingArgument {
            command: ADD.name,
            what: "entry numbers, such as 1 4 7-9",
        });
    }
    Ok(Request::Add(add))
}

/// The arguments of `update` and `remove`: entry numbers, `--yes`, and the command's `--force`.
#[derive(Debug, Default)]
struct NumbersAndFlags {
    /// The numbers, each once.
    numbers: BTreeSet<u32>,
    /// Whether any argument was read as numbers, even one with only separators in it.
    named: bool,
    /// Whether `--yes` was given.
    yes: bool,
    /// Whether `--force` was given.
    force: bool,
}

/// Reads entry numbers, `--yes`, and `force`, the command's `--force`, in any order.
fn numbers_and_flags(
    args: impl Iterator<Item = OsString>,
    force: &Flag,
) -> Result<NumbersAndFlags, UsageError> {
    let mut read = NumbersAndFlags::default();
    let mut numbers = Numbers::default();
    for argument in args {
        if argument == YES.name {
            read.yes = true;
        } else if argument == force.name {
            read.force = true;
        } else if starts_with_dash(&argument) {
            return Err(UsageError::UnknownFlag(argument));
        } else {
            read.named = true;
            match argument.into_string() {
                Ok(text) => numbers.read(&text)?,
                Err(argument) => return Err(UsageError::InvalidNumbers(argument)),
            }
        }
    }
    read.numbers = numbers.into_set();
    Ok(read)
}

/// Reads the arguments after `update`: entry numbers or none, and the flags of `update`, in any
/// order.
fn parse_update(args: impl Iterator<Item = OsString>) -> Result<Request, UsageError> {
    let read = numbers_and_flags(args, &UPDATE_FORCE)?;
    // Arguments with only separators, such as an empty one, name no entries; they don't stand
    // for every installed entry, which `update` with no numbers at all does.
    if read.named && read.numbers.is_empty() {
        return Err(UsageError::MissingArgument {
            command: UPDATE.name,
            what: "entry numbers, such as 1 4 7-9, or no numbers at all to update every entry",
        });
    }
    Ok(Request::Update(Update {
        numbers: read.numbers,
        yes: read.yes,
        force: read.force,
    }))
}

/// Reads the arguments after `remove`: entry numbers, and the flags of `remove`, in any order.
fn parse_remove(args: impl Iterator<Item = OsString>) -> Result<Request, UsageError> {
    let read = numbers_and_flags(args, &REMOVE_FORCE)?;
    if read.numbers.is_empty() {
        return Err(UsageError::MissingArgument {
            command: REMOVE.name,
            what: "entry numbers, such as 1 4 7-9",
        });
    }
    Ok(Request::Remove(Remove {
        numbers: read.numbers,
        yes: read.yes,
        force: read.force,
    }))
}

/// Reads the arguments after `mcp`: one server name, which isn't a flag, and `--root` with a
/// folder, at most once, in either order.
fn parse_mcp(mut args: impl Iterator<Item = OsString>) -> Result<Request, UsageError> {
    let mut name = None;
    let mut root = None;
    let unexpected = |argument| UsageError::UnexpectedArgument {
        after: MCP.usage,
        argument,
    };
    while let Some(argument) = args.next() {
        if argument == PROJECT_ROOT.name {
            if root.is_some() {
                return Err(unexpected(argument));
            }
            // An empty folder would read the paths relative to wherever the client runs, so it
            // counts as no folder at all.
            let Some(folder) = args.next().filter(|folder| !folder.is_empty()) else {
                return Err(UsageError::MissingArgument {
                    command: PROJECT_ROOT.name,
                    what: "a folder",
                });
            };
            root = Some(PathBuf::from(folder));
        } else if starts_with_dash(&argument) {
            return Err(UsageError::UnknownFlag(argument));
        } else if name.is_none() {
            name = Some(argument);
        } else {
            return Err(unexpected(argument));
        }
    }
    let Some(name) = name else {
        return Err(UsageError::MissingArgument {
            command: MCP.name,
            what: "a server name",
        });
    };
    Ok(Request::Mcp(Mcp { name, root }))
}

/// Whether `argument` starts with `-`, as every flag does.
fn starts_with_dash(argument: &OsStr) -> bool {
    argument.as_encoded_bytes().starts_with(b"-")
}

/// Reads an entry number, as [`numbers::number`] does.
fn entry_number(argument: &OsStr) -> Option<u32> {
    numbers::number(argument.to_str()?)
}

/// Checks that nothing follows the last argument that `command` takes.
fn no_more(command: &Command, mut args: impl Iterator<Item = OsString>) -> Result<(), UsageError> {
    match args.next() {
        None => Ok(()),
        Some(argument) => Err(UsageError::UnexpectedArgument {
            after: command.usage,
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
    fn asks_for_the_list_and_the_prompt_with_no_arguments() {
        assert_eq!(parse_strs(&[]), Ok(Request::Prompt));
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

    fn mcp(name: &str, root: Option<&str>) -> Request {
        Request::Mcp(Mcp {
            name: name.into(),
            root: root.map(PathBuf::from),
        })
    }

    #[test]
    fn asks_to_run_the_named_mcp_server() {
        assert_eq!(parse_strs(&["mcp", "doctrina"]), Ok(mcp("doctrina", None)));
    }

    #[test]
    fn leaves_the_server_name_for_the_command_to_look_up() {
        assert_eq!(
            parse_strs(&["mcp", "no such server"]),
            Ok(mcp("no such server", None))
        );
        assert_eq!(parse_strs(&["mcp", ""]), Ok(mcp("", None)));
    }

    #[test]
    fn takes_the_root_before_or_after_the_server_name() {
        assert_eq!(
            parse_strs(&["mcp", "roadmap", "--root", "../project"]),
            Ok(mcp("roadmap", Some("../project")))
        );
        assert_eq!(
            parse_strs(&["mcp", "--root", "/srv/project", "roadmap"]),
            Ok(mcp("roadmap", Some("/srv/project")))
        );
    }

    #[test]
    fn takes_any_folder_after_root_even_one_that_looks_like_a_flag() {
        assert_eq!(
            parse_strs(&["mcp", "roadmap", "--root", "--help"]),
            Ok(mcp("roadmap", Some("--help")))
        );
        assert_eq!(
            parse_strs(&["mcp", "--root", "--root", "roadmap"]),
            Ok(mcp("roadmap", Some("--root")))
        );
    }

    #[test]
    fn rejects_root_without_a_folder_or_with_an_empty_one() {
        let missing = Err(UsageError::MissingArgument {
            command: "--root",
            what: "a folder",
        });
        assert_eq!(parse_strs(&["mcp", "roadmap", "--root"]), missing);
        assert_eq!(parse_strs(&["mcp", "roadmap", "--root", ""]), missing);
    }

    #[test]
    fn rejects_a_second_root() {
        assert_eq!(
            parse_strs(&["mcp", "roadmap", "--root", "a", "--root", "b"]),
            Err(UsageError::UnexpectedArgument {
                after: "agenticforge mcp <name> [--root <dir>]",
                argument: "--root".into(),
            })
        );
    }

    #[test]
    fn rejects_mcp_with_only_a_root() {
        assert_eq!(
            parse_strs(&["mcp", "--root", "a"]),
            Err(UsageError::MissingArgument {
                command: "agenticforge mcp",
                what: "a server name",
            })
        );
    }

    #[test]
    fn rejects_mcp_without_a_server_name() {
        assert_eq!(
            parse_strs(&["mcp"]),
            Err(UsageError::MissingArgument {
                command: "agenticforge mcp",
                what: "a server name",
            })
        );
    }

    #[test]
    fn rejects_a_flag_after_mcp() {
        assert_eq!(
            parse_strs(&["mcp", "--help"]),
            Err(UsageError::UnknownFlag("--help".into()))
        );
    }

    #[test]
    fn rejects_an_argument_after_the_server_name() {
        assert_eq!(
            parse_strs(&["mcp", "doctrina", "roadmap"]),
            Err(UsageError::UnexpectedArgument {
                after: "agenticforge mcp <name> [--root <dir>]",
                argument: "roadmap".into(),
            })
        );
        assert_eq!(
            parse_strs(&["mcp", "doctrina", "--root", "a", "b"]),
            Err(UsageError::UnexpectedArgument {
                after: "agenticforge mcp <name> [--root <dir>]",
                argument: "b".into(),
            })
        );
    }

    #[test]
    fn rejects_mcp_in_another_case_as_an_unknown_command() {
        assert_eq!(
            parse_strs(&["MCP", "doctrina"]),
            Err(UsageError::UnknownCommand("MCP".into()))
        );
    }

    #[test]
    fn rejects_a_command_it_does_not_have_as_unknown() {
        assert_eq!(
            parse_strs(&["uninstall", "19"]),
            Err(UsageError::UnknownCommand("uninstall".into()))
        );
    }

    #[test]
    fn asks_to_list_every_kind_with_no_flag() {
        assert_eq!(parse_strs(&["list"]), Ok(Request::List(None)));
    }

    #[test]
    fn asks_to_list_only_the_kind_given() {
        assert_eq!(
            parse_strs(&["list", "--kind", "rule"]),
            Ok(Request::List(Some(Kind::Rule)))
        );
        assert_eq!(
            parse_strs(&["list", "--kind", "skill"]),
            Ok(Request::List(Some(Kind::Skill)))
        );
        assert_eq!(
            parse_strs(&["list", "--kind", "agent"]),
            Ok(Request::List(Some(Kind::Agent)))
        );
        assert_eq!(
            parse_strs(&["list", "--kind", "mcp-server"]),
            Ok(Request::List(Some(Kind::McpServer)))
        );
    }

    #[test]
    fn rejects_kind_without_a_kind() {
        assert_eq!(
            parse_strs(&["list", "--kind"]),
            Err(UsageError::MissingArgument {
                command: "--kind",
                what: "a kind: rule, skill, agent, or mcp-server",
            })
        );
    }

    #[test]
    fn rejects_a_kind_the_catalog_does_not_have() {
        for kind in [
            "agents",
            "mcp_server",
            "mcp",
            "MCP-server",
            "rules",
            "Rule",
            "",
            "--kind",
        ] {
            assert_eq!(
                parse_strs(&["list", "--kind", kind]),
                Err(UsageError::UnknownKind(kind.into())),
                "{kind}"
            );
        }
    }

    #[test]
    fn rejects_an_unknown_flag_after_list() {
        assert_eq!(
            parse_strs(&["list", "--help"]),
            Err(UsageError::UnknownFlag("--help".into()))
        );
    }

    #[test]
    fn rejects_an_argument_after_list_that_is_not_a_flag() {
        assert_eq!(
            parse_strs(&["list", "rule"]),
            Err(UsageError::UnexpectedArgument {
                after: "agenticforge list [--kind rule|skill|agent|mcp-server]",
                argument: "rule".into(),
            })
        );
    }

    #[test]
    fn rejects_an_argument_after_the_kind() {
        assert_eq!(
            parse_strs(&["list", "--kind", "rule", "--kind"]),
            Err(UsageError::UnexpectedArgument {
                after: "agenticforge list [--kind rule|skill|agent|mcp-server]",
                argument: "--kind".into(),
            })
        );
    }

    #[test]
    fn asks_to_show_the_number_given() {
        assert_eq!(parse_strs(&["show", "1"]), Ok(Request::Show(1)));
        assert_eq!(parse_strs(&["show", "38"]), Ok(Request::Show(38)));
    }

    #[test]
    fn leaves_the_number_for_the_command_to_look_up() {
        assert_eq!(parse_strs(&["show", "0"]), Ok(Request::Show(0)));
        assert_eq!(parse_strs(&["show", "007"]), Ok(Request::Show(7)));
        assert_eq!(
            parse_strs(&["show", "4294967295"]),
            Ok(Request::Show(u32::MAX))
        );
    }

    #[test]
    fn rejects_show_without_a_number() {
        assert_eq!(
            parse_strs(&["show"]),
            Err(UsageError::MissingArgument {
                command: "agenticforge show",
                what: "an entry number",
            })
        );
    }

    #[test]
    fn rejects_a_number_that_is_not_one() {
        // One past `u32::MAX`, a sign, spaces, a fraction, a word, an empty argument, and the
        // Arabic-Indic digit one.
        for number in ["4294967296", "+5", " 5", "5 ", "1.5", "one", "", "\u{661}"] {
            assert_eq!(
                parse_strs(&["show", number]),
                Err(UsageError::InvalidNumber(number.into())),
                "{number:?}"
            );
        }
    }

    #[test]
    fn rejects_a_negative_number_as_a_flag() {
        assert_eq!(
            parse_strs(&["show", "-5"]),
            Err(UsageError::UnknownFlag("-5".into()))
        );
    }

    #[test]
    fn rejects_an_argument_after_the_number() {
        assert_eq!(
            parse_strs(&["show", "1", "2"]),
            Err(UsageError::UnexpectedArgument {
                after: "agenticforge show <number>",
                argument: "2".into(),
            })
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_number_that_is_not_utf8() {
        use std::os::unix::ffi::OsStringExt;

        let number = OsString::from_vec(vec![b'1', 0xFF]);
        assert_eq!(
            parse([OsString::from("show"), number.clone()]),
            Err(UsageError::InvalidNumber(number))
        );
    }

    #[test]
    fn rejects_show_in_another_case_as_an_unknown_command() {
        assert_eq!(
            parse_strs(&["Show", "1"]),
            Err(UsageError::UnknownCommand("Show".into()))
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
    fn names_the_command_that_lacks_an_argument() {
        let error = UsageError::MissingArgument {
            command: "agenticforge mcp",
            what: "a server name",
        };
        assert_eq!(
            error.to_string(),
            "\"agenticforge mcp\" needs a server name"
        );
    }

    #[test]
    fn names_an_unknown_kind_escaped_in_quotes() {
        let error = UsageError::UnknownKind("ag\tent".into());
        assert_eq!(error.to_string(), r#"unknown kind "ag\tent""#);
    }

    #[test]
    fn names_an_invalid_number_escaped_in_quotes() {
        let error = UsageError::InvalidNumber("1\u{202e}2".into());
        assert_eq!(error.to_string(), r#"invalid entry number "1\u{202e}2""#);
    }

    #[test]
    fn names_the_flag_that_lacks_a_value() {
        let error = UsageError::MissingArgument {
            command: "--kind",
            what: KIND_NAMES,
        };
        assert_eq!(
            error.to_string(),
            "\"--kind\" needs a kind: rule, skill, agent, or mcp-server"
        );
    }

    #[test]
    fn names_an_unknown_server_escaped_in_quotes() {
        let error = UsageError::UnknownServer("doc\ntrina".into());
        assert_eq!(error.to_string(), r#"unknown MCP server "doc\ntrina""#);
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

    /// What `add` asks for with `numbers` and no flags.
    fn add_of(numbers: &[u32]) -> Add {
        Add {
            numbers: numbers.iter().copied().collect(),
            ..Add::default()
        }
    }

    #[test]
    fn asks_to_add_the_numbers_given() {
        assert_eq!(
            parse_strs(&["add", "3", "7", "12-14"]),
            Ok(Request::Add(add_of(&[3, 7, 12, 13, 14])))
        );
        assert_eq!(
            parse_strs(&["add", "3,7,12-14", "7"]),
            Ok(Request::Add(add_of(&[3, 7, 12, 13, 14])))
        );
    }

    #[test]
    fn reads_the_flags_of_add_anywhere_among_the_numbers() {
        let args = [
            "add",
            "--yes",
            "3",
            "--client",
            "codex",
            "--force",
            "7",
            "--client",
            "claude-code",
            "--yes",
            "--client",
            "codex",
        ];
        assert_eq!(
            parse_strs(&args),
            Ok(Request::Add(Add {
                numbers: [3, 7].into(),
                clients: [Client::ClaudeCode, Client::Codex].into(),
                yes: true,
                force: true,
            }))
        );
    }

    #[test]
    fn reads_every_client_by_its_name() {
        for client in Client::ALL {
            assert_eq!(
                parse_strs(&["add", "1", "--client", client.name()]),
                Ok(Request::Add(Add {
                    clients: [client].into(),
                    ..add_of(&[1])
                })),
                "{client}"
            );
        }
    }

    #[test]
    fn rejects_add_without_numbers() {
        for args in [&["add"][..], &["add", "--yes"], &["add", ",", " "]] {
            assert_eq!(
                parse_strs(args),
                Err(UsageError::MissingArgument {
                    command: "agenticforge add",
                    what: "entry numbers, such as 1 4 7-9",
                }),
                "{args:?}"
            );
        }
    }

    #[test]
    fn rejects_client_without_a_client() {
        assert_eq!(
            parse_strs(&["add", "1", "--client"]),
            Err(UsageError::MissingArgument {
                command: "--client",
                what: "a client: claude-code, codex, cursor, antigravity, or copilot",
            })
        );
    }

    #[test]
    fn rejects_a_client_agenticforge_does_not_know() {
        for client in ["claude", "Codex", "gemini-cli", "", "--yes"] {
            assert_eq!(
                parse_strs(&["add", "1", "--client", client]),
                Err(UsageError::UnknownClient(client.into())),
                "{client:?}"
            );
        }
    }

    #[test]
    fn rejects_an_unknown_flag_or_a_negative_number_after_add() {
        for flag in ["--help", "--Yes", "-5", "--force=yes"] {
            assert_eq!(
                parse_strs(&["add", "1", flag]),
                Err(UsageError::UnknownFlag(flag.into())),
                "{flag}"
            );
        }
    }

    #[test]
    fn rejects_numbers_that_are_not_numbers_or_ranges() {
        assert_eq!(
            parse_strs(&["add", "1", "2,1.5"]),
            Err(UsageError::InvalidNumbers("1.5".into()))
        );
        assert_eq!(
            parse_strs(&["add", "14-12"]),
            Err(UsageError::BackwardRange("14-12".into()))
        );
        assert_eq!(
            parse_strs(&["add", "1-600", "601-1001"]),
            Err(UsageError::TooManyNumbers)
        );
    }

    #[test]
    fn reports_the_first_problem_after_add() {
        assert_eq!(
            parse_strs(&["add", "x", "--bad"]),
            Err(UsageError::InvalidNumbers("x".into()))
        );
        assert_eq!(
            parse_strs(&["add", "--bad", "x"]),
            Err(UsageError::UnknownFlag("--bad".into()))
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_numbers_that_are_not_utf8() {
        use std::os::unix::ffi::OsStringExt;

        let numbers = OsString::from_vec(vec![b'1', 0xFF]);
        assert_eq!(
            parse([OsString::from("add"), numbers.clone()]),
            Err(UsageError::InvalidNumbers(numbers))
        );
    }

    #[test]
    fn names_the_problem_with_the_numbers_of_add() {
        assert_eq!(
            UsageError::InvalidNumbers("1\n".into()).to_string(),
            r#"invalid entry number or range "1\n""#
        );
        assert_eq!(
            UsageError::BackwardRange("14-12".into()).to_string(),
            r#"the range "14-12" ends before it starts"#
        );
        assert_eq!(
            UsageError::TooManyNumbers.to_string(),
            "the numbers expand to more than 1,000 entries"
        );
        assert_eq!(numbers::MAX_NUMBERS, 1000, "the message names the limit");
    }

    #[test]
    fn asks_to_update_every_entry_without_numbers() {
        assert_eq!(
            parse_strs(&["update"]),
            Ok(Request::Update(Update::default()))
        );
    }

    #[test]
    fn reads_the_numbers_and_flags_of_update_in_any_order() {
        assert_eq!(
            parse_strs(&["update", "--force", "3,12-13", "--yes", "7"]),
            Ok(Request::Update(Update {
                numbers: [3, 7, 12, 13].into(),
                yes: true,
                force: true,
            }))
        );
        assert_eq!(
            parse_strs(&["update", "--yes"]),
            Ok(Request::Update(Update {
                yes: true,
                ..Update::default()
            }))
        );
    }

    #[test]
    fn rejects_update_with_arguments_that_hold_no_numbers() {
        for args in [&["update", ""][..], &["update", ",", "--yes", " "]] {
            assert_eq!(
                parse_strs(args),
                Err(UsageError::MissingArgument {
                    command: "agenticforge update",
                    what: "entry numbers, such as 1 4 7-9, or no numbers at all to update every \
                           entry",
                }),
                "{args:?}"
            );
        }
    }

    #[test]
    fn rejects_an_unknown_flag_or_invalid_numbers_after_update() {
        for flag in ["--client", "--help", "-5", "--force=yes"] {
            assert_eq!(
                parse_strs(&["update", "1", flag]),
                Err(UsageError::UnknownFlag(flag.into())),
                "{flag}"
            );
        }
        assert_eq!(
            parse_strs(&["update", "1.5"]),
            Err(UsageError::InvalidNumbers("1.5".into()))
        );
        assert_eq!(
            parse_strs(&["update", "1-600", "601-1001"]),
            Err(UsageError::TooManyNumbers)
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_update_numbers_that_are_not_utf8() {
        use std::os::unix::ffi::OsStringExt;

        let numbers = OsString::from_vec(vec![b'1', 0xFF]);
        assert_eq!(
            parse([OsString::from("update"), numbers.clone()]),
            Err(UsageError::InvalidNumbers(numbers))
        );
    }

    #[test]
    fn reads_the_numbers_and_flags_of_remove_in_any_order() {
        assert_eq!(
            parse_strs(&["remove", "--force", "3,12-13", "--yes", "7"]),
            Ok(Request::Remove(Remove {
                numbers: [3, 7, 12, 13].into(),
                yes: true,
                force: true,
            }))
        );
        assert_eq!(
            parse_strs(&["remove", "19"]),
            Ok(Request::Remove(Remove {
                numbers: [19].into(),
                ..Remove::default()
            }))
        );
    }

    #[test]
    fn rejects_remove_without_numbers() {
        for args in [&["remove"][..], &["remove", "--yes"], &["remove", "", ","]] {
            assert_eq!(
                parse_strs(args),
                Err(UsageError::MissingArgument {
                    command: "agenticforge remove",
                    what: "entry numbers, such as 1 4 7-9",
                }),
                "{args:?}"
            );
        }
    }

    #[test]
    fn rejects_an_unknown_flag_or_invalid_numbers_after_remove() {
        for flag in ["--client", "--help", "-5", "--force=yes"] {
            assert_eq!(
                parse_strs(&["remove", "1", flag]),
                Err(UsageError::UnknownFlag(flag.into())),
                "{flag}"
            );
        }
        assert_eq!(
            parse_strs(&["remove", "3-"]),
            Err(UsageError::InvalidNumbers("3-".into()))
        );
        assert_eq!(
            parse_strs(&["remove", "9-1"]),
            Err(UsageError::BackwardRange("9-1".into()))
        );
        assert_eq!(
            parse_strs(&["remove", "1-600", "601-1001"]),
            Err(UsageError::TooManyNumbers)
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_remove_numbers_that_are_not_utf8() {
        use std::os::unix::ffi::OsStringExt;

        let numbers = OsString::from_vec(vec![b'1', 0xFF]);
        assert_eq!(
            parse([OsString::from("remove"), numbers.clone()]),
            Err(UsageError::InvalidNumbers(numbers))
        );
    }

    #[test]
    fn names_an_unknown_client_escaped_in_quotes() {
        let error = UsageError::UnknownClient("co\u{1b}dex".into());
        assert_eq!(error.to_string(), r#"unknown client "co\u{1b}dex""#);
    }

    #[test]
    fn the_client_flag_names_every_client() {
        for client in Client::ALL {
            assert!(CLIENT.summary.contains(client.name()), "{client}");
        }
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
            let request = flag.request.clone();
            assert!(request.is_some(), "{} has no request", flag.name);
            assert_eq!(parse_strs(&[flag.name]).ok(), request, "{}", flag.name);
        }
    }

    #[test]
    fn every_flag_after_the_root_is_read_by_its_command() {
        for command in COMMANDS.iter().skip(1) {
            for flag in command.flags {
                assert_eq!(flag.request, None, "{}", flag.name);
                assert!(command.usage.contains(flag.name), "{}", flag.name);
            }
        }
    }

    #[test]
    fn the_usage_of_list_names_every_kind() {
        for kind in Kind::ALL {
            assert!(LIST.usage.contains(kind.name()), "{kind}");
            assert!(KIND.summary.contains(kind.name()), "{kind}");
            assert!(KIND_NAMES.contains(kind.name()), "{kind}");
        }
    }

    #[test]
    fn every_command_after_the_root_is_named_after_it_with_its_usage() {
        for command in COMMANDS.iter().skip(1) {
            assert!(
                command.name.starts_with("agenticforge "),
                "{}",
                command.name
            );
            assert!(command.usage.starts_with(command.name), "{}", command.usage);
        }
    }
}
