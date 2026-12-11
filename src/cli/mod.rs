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
//! [`run`] is the whole command. The binary calls it with the process's arguments, a [`Context`]
//! (standard input, whether a person is at the terminal, and the project in the current folder),
//! standard output, and standard error, and exits with the code it returns. It parses the
//! arguments against [`COMMANDS`], does what they ask, writes through [`Output`], and gives each
//! outcome one [`Exit`] code. `agenticforge list` and `show` read the [`catalog`] compiled into
//! the binary. `agenticforge add`, and `agenticforge` with no arguments at a terminal, plan
//! entries for the project with [`clients`] and write them with [`install`], reading the numbers
//! and the answer to "Apply this plan?" from standard input; `agenticforge update` and
//! `agenticforge remove` plan from the record of installed entries the same way.
//! `agenticforge mcp <name>` hands standard input to [`mcp::serve`] with standard output. `docs/cli.md` is the user reference, and
//! `docs/subsystems/cli.md` the design.
//!
//! # Example
//!
//! ```
//! use agenticforge::catalog;
//! use agenticforge::cli::{self, Context, Exit, Interaction, Output};
//! use agenticforge::install::Project;
//!
//! let context = Context {
//!     input: std::io::empty(),
//!     interaction: Interaction::Script,
//!     project: Project::new("."),
//! };
//! let mut output = Output::new(Vec::new(), Vec::new());
//! let exit = cli::run(["--version".into()], context, &mut output);
//! let (stdout, stderr) = output.into_parts();
//!
//! assert_eq!(exit, Exit::Success);
//! let expected = format!(
//!     "agenticforge {}\nDoctrina commit {}\n",
//!     env!("CARGO_PKG_VERSION"),
//!     catalog::DOCTRINA_COMMIT,
//! );
//! assert_eq!(String::from_utf8(stdout)?, expected);
//! assert!(stderr.is_empty());
//! # Ok::<(), std::string::FromUtf8Error>(())
//! ```

mod add;
mod args;
mod exit;
mod numbers;
mod output;
mod planned;
mod remove;
mod update;

use std::borrow::Cow;
use std::ffi::OsString;
use std::fmt;
use std::io::{self, BufRead, Read, Write};

use args::{Request, UsageError};

use crate::catalog::{self, Entry, Kind};
use crate::clients;
use crate::install::{
    self, ConfigKey, EntryProblem, MergeError, PathError, Project, RecordError, RelPath, RuleText,
};
use crate::mcp;

pub use args::{COMMANDS, Command, Flag};
pub use exit::Exit;
pub use output::Output;

/// Where `--help` sends a reader for the full reference.
const REFERENCE: &str = "https://github.com/jabbott-iii/Agenticforge/blob/main/docs/cli.md";

/// The most characters on one line of `agenticforge list`, so that each entry fits on one line of
/// a terminal 100 columns wide.
const LIST_WIDTH: usize = 100;

/// What `agenticforge` with no arguments asks at a terminal, after the list.
const PROMPT: &str = "Numbers to add (for example 1 4 7-9), or press Enter to quit: ";

/// The most bytes read for one line typed at a prompt, without its line break: 4 KiB.
const MAX_LINE: u64 = 4096;

/// What a run of `agenticforge` works with besides its command line and its output.
#[derive(Debug)]
pub struct Context<I> {
    /// Standard input: the numbers and the answers a person types, or what `agenticforge mcp`
    /// reads.
    pub input: I,
    /// Whether a person is at the terminal to answer a question.
    pub interaction: Interaction,
    /// The project that `agenticforge add`, `update`, and `remove` write in: the current folder.
    pub project: Project,
}

/// Whether `agenticforge` can ask its user a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interaction {
    /// Standard input and standard output are both terminals, so a person can read a question
    /// and type the answer.
    Terminal,
    /// Standard input or standard output isn't a terminal, as when a script or a pipe runs the
    /// command, so nothing is asked.
    Script,
}

/// Runs `agenticforge` with `args`, the command line without the program name, in `context`,
/// writes what it prints to `output`, and returns how it ended.
///
/// Every failure is written to standard error and returned as an [`Exit`] other than
/// [`Exit::Success`]; `run` never panics on its input.
pub fn run<I: BufRead, O: Write, E: Write>(
    args: impl IntoIterator<Item = OsString>,
    context: Context<I>,
    output: &mut Output<O, E>,
) -> Exit {
    let servers: Vec<mcp::Server> = catalog::servers().collect();
    run_with(&servers, args, context, output)
}

/// [`run`], with `servers` as the MCP servers that `agenticforge mcp` can run, so tests can give
/// it servers of their own. [`run`] gives it the modules' servers, [`catalog::servers`].
fn run_with<I: BufRead, O: Write, E: Write>(
    servers: &[mcp::Server],
    args: impl IntoIterator<Item = OsString>,
    context: Context<I>,
    output: &mut Output<O, E>,
) -> Exit {
    match try_run(servers, args, context, output) {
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
    context: Context<I>,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let text: Cow<'static, str> = match args::parse(args).map_err(Error::Usage)? {
        Request::Prompt => return prompt(context, output),
        Request::Add(request) => return add::add(&request, context, output),
        Request::Update(request) => return update::update(&request, context, output),
        Request::Remove(request) => return remove::remove(&request, context, output),
        Request::Help => help(&args::ROOT, COMMANDS.get(1..).unwrap_or_default()).into(),
        Request::Version => version().into(),
        Request::List(kind) => list(catalog::ENTRIES, kind).into(),
        Request::Show(number) => main_text(catalog::find(number).map_err(Error::Catalog)?)?.into(),
        Request::Mcp(args::Mcp { name, root }) => {
            let Some(server) = servers.iter().find(|server| name == server.name) else {
                return Err(Error::Usage(UsageError::UnknownServer(name)));
            };
            let root = root.unwrap_or_else(|| context.project.root().to_path_buf());
            return mcp::serve(
                server,
                &mcp::Context::new(root),
                context.input,
                output.stdout(),
            )
            .map_err(Error::from);
        }
    };
    output.result(&text).map_err(Error::Output)
}

/// What `agenticforge` with no arguments does: prints the list, and at a terminal asks for
/// numbers and adds the entries they name. An empty answer, or the end of input, quits.
fn prompt<I: BufRead, O: Write, E: Write>(
    mut context: Context<I>,
    output: &mut Output<O, E>,
) -> Result<(), Error> {
    let entries = list(catalog::ENTRIES, None);
    if context.interaction == Interaction::Script {
        return output.result(&entries).map_err(Error::Output);
    }
    output
        .result(&format!("{entries}\n{PROMPT}"))
        .map_err(Error::Output)?;
    let Some(line) = read_line(&mut context.input)? else {
        return Ok(());
    };
    let numbers = numbers::parse([line.as_str()]).map_err(|error| Error::Usage(error.into()))?;
    if numbers.is_empty() {
        return Ok(());
    }
    let request = args::Add {
        numbers,
        ..args::Add::default()
    };
    add::add(&request, context, output)
}

/// Reads one line that a person typed, without its line break, or `None` at the end of input.
/// Bytes that aren't UTF-8 become U+FFFD, the replacement character.
fn read_line(input: &mut impl BufRead) -> Result<Option<String>, Error> {
    let mut bytes = Vec::new();
    input
        .take(MAX_LINE + 2)
        .read_until(b'\n', &mut bytes)
        .map_err(Error::Prompt)?;
    if bytes.is_empty() {
        return Ok(None);
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
    }
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_LINE {
        return Err(Error::LongLine);
    }
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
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

/// The text `--version` prints: the package's version, then the Doctrina commit that the
/// catalog's rules and skills come from.
fn version() -> String {
    format!(
        "agenticforge {}\nDoctrina commit {}\n",
        env!("CARGO_PKG_VERSION"),
        catalog::DOCTRINA_COMMIT
    )
}

/// The text `agenticforge list` prints for `entries`, or for only those of the kind `only`.
fn list(entries: &[Entry], only: Option<Kind>) -> String {
    List { entries, only }.to_string()
}

/// Writes the entries of each kind under a heading, in the order of [`Kind::ALL`], with a blank
/// line between kinds. Each entry takes one line: its number, right-aligned; its name; and as much
/// of its summary as fits in [`LIST_WIDTH`] characters. The columns line up across kinds, and a
/// kind with no entries is left out.
struct List<'a> {
    entries: &'a [Entry],
    only: Option<Kind>,
}

impl fmt::Display for List<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = |entry: &&Entry| self.only.is_none_or(|kind| entry.kind == kind);
        let widest = |width: fn(&Entry) -> usize| {
            self.entries
                .iter()
                .filter(shown)
                .map(width)
                .max()
                .unwrap_or(0)
        };
        let number_width = widest(|entry| entry.number.to_string().len());
        let name_width = widest(|entry| entry.name.chars().count());
        // Two spaces before the number, and two after the number and after the name.
        let summary_width = LIST_WIDTH.saturating_sub(number_width + name_width + 6);
        let mut first = true;
        for kind in Kind::ALL {
            let mut group = self
                .entries
                .iter()
                .filter(|entry| entry.kind == kind && shown(entry))
                .peekable();
            if group.peek().is_none() {
                continue;
            }
            if !first {
                f.write_str("\n")?;
            }
            first = false;
            writeln!(f, "{}:", heading(kind))?;
            for entry in group {
                let line = format!(
                    "  {:>number_width$}  {:name_width$}  {}",
                    entry.number,
                    entry.name,
                    fit(entry.summary, summary_width)
                );
                writeln!(f, "{}", line.trim_end())?;
            }
        }
        Ok(())
    }
}

/// The heading `agenticforge list` writes above the entries of `kind`.
const fn heading(kind: Kind) -> &'static str {
    match kind {
        Kind::Rule => "Rules",
        Kind::Skill => "Skills",
        Kind::Agent => "Agents",
        Kind::McpServer => "MCP servers",
    }
}

/// `text` when it has at most `width` characters. Otherwise as many of its words as fit with `…`
/// after them, without a comma, semicolon, or colon before the `…`, or, when even the first word
/// doesn't fit, as many of its characters. With a `width` of 0, nothing.
///
/// It counts characters, not the columns a terminal gives them: each summary is ASCII today, but
/// a Chinese character, for example, takes two columns.
fn fit(text: &str, width: usize) -> Cow<'_, str> {
    if text.chars().count() <= width {
        return Cow::Borrowed(text);
    }
    if width == 0 {
        return Cow::Borrowed("");
    }
    // `text` has more than `width` characters, so a character follows the first `width - 1`,
    // which leave room for the `…`.
    let end = text
        .char_indices()
        .nth(width - 1)
        .map_or(text.len(), |(index, _)| index);
    let (kept, rest) = text.split_at(end);
    let kept = if rest.starts_with(' ') {
        kept
    } else {
        kept.rfind(' ').map_or(kept, |space| &kept[..space])
    };
    Cow::Owned(format!("{}…", kept.trim_end_matches([' ', ',', ';', ':'])))
}

/// The text `agenticforge show` prints for `entry`: its main file.
fn main_text(entry: &Entry) -> Result<&'static str, Error> {
    entry
        .main_file()
        .map(|file| file.text)
        .ok_or(Error::Index(entry.number))
}

/// Why a run of `agenticforge` didn't succeed.
#[derive(Debug)]
enum Error {
    /// The command line was invalid.
    Usage(UsageError),
    /// The number given to `agenticforge show` has no entry.
    Catalog(catalog::Error),
    /// `agenticforge add` was given the number of an agent, which it can't install yet (task
    /// M4.7).
    NotInstallable(&'static Entry),
    /// The catalog's index lacks the main file of the entry with this number.
    Index(u32),
    /// The catalog lists the entry with this number as a module that the binary doesn't have.
    Module(u32),
    /// Standard input couldn't be read.
    Input(io::Error),
    /// Standard output couldn't be written.
    Output(io::Error),
    /// The definition of an MCP server built into the binary is wrong.
    Server(mcp::ServerError),
    /// What a person typed at a prompt couldn't be read.
    Prompt(io::Error),
    /// A line typed at a prompt is longer than [`MAX_LINE`].
    LongLine,
    /// Reading the project, or checking a plan against it, failed or refused the plan, before
    /// anything was written.
    Project(install::Error),
    /// Writing the plan failed partway.
    Apply(install::Error),
    /// The record of installed entries couldn't be read.
    Record(RecordError),
    /// The record lists an entry that this binary's catalog doesn't have under that number.
    RecordedEntry {
        /// The entry's number in the record.
        number: u32,
        /// Its kind in the record.
        kind: String,
        /// Its name in the record.
        name: String,
    },
    /// The record lists a client that this binary doesn't know.
    RecordedClient(String),
    /// Looking for the clients' markers failed, or the layout couldn't make a path.
    Clients(clients::Error),
    /// One of the module's own paths was refused, which is a bug.
    Path(PathError),
    /// A rule's **Project details** can't be read: in the project, which refuses the plan, or in
    /// the catalog, which is a bug.
    Merge {
        /// The rule's file.
        path: RelPath,
        /// Which text can't be read, and why.
        error: MergeError,
    },
    /// Updating this rule drops values the project filled in, and the user didn't agree.
    Drops(RelPath),
    /// Removing this file deletes changes the user made since Agenticforge wrote it, and the user
    /// didn't agree.
    Removes(RelPath),
    /// Removing this entry from a client's configuration file deletes changes the user made since
    /// Agenticforge wrote it, and the user didn't agree.
    RemovesEntry {
        /// The configuration file.
        path: RelPath,
        /// The entry's key.
        key: ConfigKey,
    },
    /// No one could be asked to approve the plan, and `--yes` was missing.
    NeedsYes,
    /// The user didn't agree to the plan.
    Declined,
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
            Self::Usage(_) | Self::Catalog(_) | Self::NotInstallable(_) | Self::LongLine => {
                Exit::Usage
            }
            Self::Project(install::Error::Io { .. })
            | Self::Input(_)
            | Self::Output(_)
            | Self::Server(_)
            | Self::Index(_)
            | Self::Module(_)
            | Self::Prompt(_)
            | Self::Apply(_)
            | Self::Clients(_)
            | Self::Path(_)
            | Self::Merge {
                error:
                    MergeError {
                        text: RuleText::New,
                        ..
                    },
                ..
            } => Exit::Failure,
            Self::Project(_)
            | Self::Record(_)
            | Self::RecordedEntry { .. }
            | Self::RecordedClient(_)
            | Self::Merge {
                error:
                    MergeError {
                        text: RuleText::Installed,
                        ..
                    },
                ..
            }
            | Self::Drops(_)
            | Self::Removes(_)
            | Self::RemovesEntry { .. } => Exit::Refused,
            Self::NeedsYes | Self::Declined => Exit::Declined,
        }
    }

    /// What the user can do about it, as the second line of the message.
    const fn advice(&self) -> &'static str {
        match self {
            Self::Usage(_) => "Run `agenticforge --help` to see how to use it.",
            Self::Catalog(_) => "Run `agenticforge list` to see the number of each entry.",
            Self::NotInstallable(_) => {
                "Leave its number out: this version installs only rules, skills, and MCP servers."
            }
            Self::Input(_) => {
                "Check where standard input comes from: the program that started the server may \
                 have failed."
            }
            Self::Output(_) => {
                "Check where standard output goes: the pipe may have closed, or the disk may be full."
            }
            Self::Server(_)
            | Self::Index(_)
            | Self::Module(_)
            | Self::Path(_)
            | Self::Clients(clients::Error::Path { .. })
            | Self::Merge {
                error:
                    MergeError {
                        text: RuleText::New,
                        ..
                    },
                ..
            } => {
                "This is a bug in Agenticforge. Please report it at \
                 https://github.com/jabbott-iii/Agenticforge/issues."
            }
            Self::Prompt(_) => {
                "Check the terminal, or run `agenticforge add` with the numbers and `--yes` instead."
            }
            Self::LongLine => {
                "Type a range, such as 1-9, to name many entries in a few characters."
            }
            Self::Project(install::Error::Exists(_)) => {
                "Agenticforge didn't write that file. Pass `--force` to replace it, or move it \
                 away, then run the command again."
            }
            Self::Project(install::Error::Entry {
                problem: EntryProblem::Exists,
                ..
            }) => {
                "Agenticforge didn't write that entry. Pass `--force` to replace it, or rename or \
                 remove it, then run the command again."
            }
            Self::Project(
                install::Error::Changed(_)
                | install::Error::Entry {
                    problem: EntryProblem::Changed,
                    ..
                },
            ) => {
                "Nothing was written. Pass `--force` to replace your changes with the new version, \
                 or leave its entry's number out, then run the command again."
            }
            Self::Project(install::Error::Io { .. }) | Self::Clients(_) => {
                "Nothing was written. Check that you can read the project's folders and files."
            }
            Self::Project(_) => {
                "Nothing was written. Fix or move what it names, then run the command again."
            }
            Self::Apply(_) => {
                "The files the plan lists before that one may be written already, and the record \
                 of installed entries isn't."
            }
            Self::Record(_) => {
                "Restore `.agenticforge/installed` from version control, or fix the line it names."
            }
            Self::RecordedEntry { .. } => {
                "Use the version of agenticforge that wrote `.agenticforge/installed`, or a newer \
                 one, or remove the entry with `agenticforge remove` and its number."
            }
            Self::RecordedClient(_) => {
                "Use the version of agenticforge that wrote `.agenticforge/installed`, or a newer one."
            }
            Self::Merge { .. } => {
                "Nothing was written. Fix the rule's Project details, or leave its entry's number \
                 out, then run the command again."
            }
            Self::Drops(_) => {
                "Nothing was written. Copy the values the plan lists if you need them, then pass \
                 `--force` to drop them."
            }
            Self::Removes(_) => {
                "Nothing was written. Copy what you need from the file, then pass `--force` to \
                 remove it, or leave its entry's number out, then run the command again."
            }
            Self::RemovesEntry { .. } => {
                "Nothing was written. Copy what you need from the entry, then pass `--force` to \
                 remove it, or leave its entry's number out, then run the command again."
            }
            Self::NeedsYes => "Pass `--yes` to apply the plan without asking.",
            Self::Declined => "Run the command again to make another plan.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(error) => error.fmt(f),
            Self::Catalog(error) => error.fmt(f),
            Self::Module(number) => write!(
                f,
                "the catalog lists entry {number} as a module that this agenticforge doesn't have"
            ),
            Self::NotInstallable(entry) => write!(
                f,
                "entry {} is the {} {}, which this version of agenticforge can't install yet",
                entry.number, entry.kind, entry.name
            ),
            Self::Index(number) => {
                write!(f, "the catalog's index lacks the text of entry {number}")
            }
            Self::Input(_) => f.write_str("couldn't read standard input"),
            Self::Output(_) => f.write_str("couldn't write to standard output"),
            Self::Server(_) => f.write_str("the MCP server's definition is wrong"),
            Self::Prompt(_) => f.write_str("couldn't read what was typed"),
            Self::LongLine => write!(f, "the line typed is longer than 4,096 bytes"),
            Self::Project(error) => error.fmt(f),
            Self::Apply(_) => f.write_str("couldn't apply the whole plan"),
            Self::Record(error) => error.fmt(f),
            Self::RecordedEntry { number, kind, name } => write!(
                f,
                "the record lists the {kind} {name} as entry {number}, which this agenticforge \
                 doesn't have"
            ),
            Self::RecordedClient(name) => write!(
                f,
                "the record lists the client {name:?}, which this agenticforge doesn't know"
            ),
            Self::Clients(error) => error.fmt(f),
            Self::Path(_) => f.write_str("couldn't make one of Agenticforge's own paths"),
            Self::Merge { path, .. } => write!(f, "couldn't update \"{path}\""),
            Self::Drops(path) => write!(
                f,
                "updating \"{path}\" drops values the project filled in, which the new rule has no \
                 name for"
            ),
            Self::Removes(path) => write!(f, "\"{path}\" changed since Agenticforge wrote it"),
            Self::RemovesEntry { path, key } => write!(
                f,
                "the entry {key} in \"{path}\" changed since Agenticforge wrote it"
            ),
            Self::NeedsYes => f.write_str(
                "nothing was written, because no one can be asked: standard input or standard \
                 output isn't a terminal",
            ),
            Self::Declined => f.write_str("the plan wasn't applied, so nothing was written"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Usage(_)
            | Self::Catalog(_)
            | Self::NotInstallable(_)
            | Self::Index(_)
            | Self::Module(_)
            | Self::LongLine
            | Self::Record(_)
            | Self::RecordedEntry { .. }
            | Self::RecordedClient(_)
            | Self::Drops(_)
            | Self::Removes(_)
            | Self::RemovesEntry { .. }
            | Self::NeedsYes
            | Self::Declined => None,
            Self::Input(error) | Self::Output(error) | Self::Prompt(error) => Some(error),
            Self::Server(error) => Some(error),
            Self::Project(error) => error.source(),
            Self::Apply(error) => Some(error),
            Self::Clients(error) => error.source(),
            Self::Path(error) => Some(error),
            Self::Merge { error, .. } => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::output::tests::Failing;
    use super::*;
    use crate::temp_project::TempProject;

    const HELP: &str = "\
Usage: agenticforge [--help | --version]

Commands:
  agenticforge list [--kind rule|skill|agent|mcp-server]             Print every rule, skill, agent, and MCP server with its number
  agenticforge show <number>                                         Print the text of the entry with <number>
  agenticforge add <numbers> [--client <name>]... [--yes] [--force]  Copy the entries with <numbers> into the project in this folder
  agenticforge update [<numbers>] [--yes] [--force]                  Update the installed entries, or those with <numbers>, keeping their Project details
  agenticforge remove <numbers> [--yes] [--force]                    Remove the installed entries with <numbers> from the project in this folder
  agenticforge mcp <name> [--root <dir>]                             Run the MCP server <name> on standard input and output

Flags:
  --help     Print this help and exit
  --version  Print the version and the Doctrina commit, and exit

The full reference: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/cli.md
";

    const USAGE_ADVICE: &str = "Run `agenticforge --help` to see how to use it.\n";

    const LIST_ADVICE: &str = "Run `agenticforge list` to see the number of each entry.\n";

    const BUG_ADVICE: &str = "This is a bug in Agenticforge. Please report it at \
                              https://github.com/jabbott-iii/Agenticforge/issues.\n";

    /// A context with `input`, no person at the terminal, and a project that the commands these
    /// tests run never read.
    fn script<I: BufRead>(input: I) -> Context<I> {
        Context {
            input,
            interaction: Interaction::Script,
            project: Project::new("no-project"),
        }
    }

    /// Runs `run` on `args` and returns how it ended and what it wrote to each stream.
    fn run_on(args: &[&str]) -> (Exit, String, String) {
        let mut output = Output::new(Vec::new(), Vec::new());
        let exit = run(
            args.iter().map(OsString::from),
            script(io::empty()),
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
    fn no_arguments_print_the_list_when_no_one_can_be_asked() {
        assert_eq!(
            run_on(&[]),
            (Exit::Success, list(catalog::ENTRIES, None), String::new())
        );
    }

    /// Runs `agenticforge` with no arguments at a terminal in `project`, with `input` typed.
    fn prompt_in(project: &TempProject, input: &[u8]) -> (Exit, String, String) {
        let mut output = Output::new(Vec::new(), Vec::new());
        let context = Context {
            input,
            interaction: Interaction::Terminal,
            project: Project::new(project.root()),
        };
        let exit = run(std::iter::empty::<OsString>(), context, &mut output);
        let (stdout, stderr) = output.into_parts();
        (
            exit,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    /// What the prompt prints before it reads a line.
    fn asked() -> String {
        format!("{}\n{PROMPT}", list(catalog::ENTRIES, None))
    }

    #[test]
    fn the_prompt_adds_the_numbers_typed_and_applies_the_plan_on_yes() {
        let project = TempProject::new();
        assert_eq!(
            prompt_in(&project, b"19, 33\ny\n"),
            (
                Exit::Success,
                format!(
                    "{}Clients: none\n\
                     Plan:\n  \
                     create        .claude/rules/rust.md\n  \
                     create        .agents/skills/next-task/SKILL.md\n  \
                     update block  AGENTS.md\n  \
                     create        .agenticforge/installed\n\
                     Apply this plan? [y/N] Done.\n",
                    asked()
                ),
                String::new()
            )
        );
        let rust = catalog::find(19).unwrap().files[0].text;
        assert_eq!(
            std::fs::read_to_string(project.path(".claude/rules/rust.md")).unwrap(),
            rust
        );
    }

    #[test]
    fn the_prompt_quits_with_0_on_an_empty_line_no_numbers_or_the_end_of_input() {
        for input in ["", "\n", "\r\n", " ,\t,\n", "\n19\ny\n"] {
            let project = TempProject::new();
            assert_eq!(
                prompt_in(&project, input.as_bytes()),
                (Exit::Success, asked(), String::new()),
                "{input:?}"
            );
            assert_eq!(project.tree(), Vec::<String>::new(), "{input:?}");
        }
    }

    #[test]
    fn the_prompt_rejects_invalid_numbers_with_2_and_writes_nothing() {
        let usage = "Run `agenticforge --help` to see how to use it.\n";
        for (input, error) in [
            (&b"19 x\n"[..], r#"invalid entry number or range "x""#),
            (b"33-19\n", r#"the range "33-19" ends before it starts"#),
            (b"1-1001\n", "the numbers expand to more than 1,000 entries"),
            (b"19\xFF\n", "invalid entry number or range \"19\u{FFFD}\""),
        ] {
            let project = TempProject::new();
            assert_eq!(
                prompt_in(&project, input),
                (Exit::Usage, asked(), format!("error: {error}\n{usage}")),
                "{input:?}"
            );
            assert_eq!(project.tree(), Vec::<String>::new(), "{input:?}");
        }
    }

    #[test]
    fn the_prompt_reads_a_line_of_4096_bytes_and_rejects_one_byte_more() {
        let line = format!("19{}", " ".repeat(4094));
        for ending in ["\n", "\r\n", ""] {
            let project = TempProject::new();
            // The line is read, so `add` plans entry 19 and asks; the end of input declines.
            let (exit, stdout, _) = prompt_in(&project, format!("{line}{ending}").as_bytes());
            assert_eq!(exit, Exit::Declined, "{ending:?}");
            assert!(stdout.ends_with("Apply this plan? [y/N] "), "{stdout}");
        }
        for ending in ["\n", "\r\n", ""] {
            let project = TempProject::new();
            assert_eq!(
                prompt_in(&project, format!("{line} {ending}").as_bytes()),
                (
                    Exit::Usage,
                    asked(),
                    "error: the line typed is longer than 4,096 bytes\n\
                     Type a range, such as 1-9, to name many entries in a few characters.\n"
                        .to_owned()
                ),
                "{ending:?}"
            );
        }
    }

    #[test]
    fn the_prompt_exits_with_1_when_what_was_typed_can_not_be_read() {
        let mut output = Output::new(Vec::new(), Vec::new());
        let context = Context {
            input: io::BufReader::new(Gone),
            interaction: Interaction::Terminal,
            project: Project::new("no-project"),
        };
        let exit = run(std::iter::empty::<OsString>(), context, &mut output);
        let (stdout, stderr) = output.into_parts();
        assert_eq!(exit, Exit::Failure);
        assert_eq!(String::from_utf8(stdout).unwrap(), asked());
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            "error: couldn't read what was typed: gone\n\
             Check the terminal, or run `agenticforge add` with the numbers and `--yes` instead.\n"
        );
    }

    #[test]
    fn version_prints_the_package_version_and_the_doctrina_commit() {
        assert_eq!(
            run_on(&["--version"]),
            (
                Exit::Success,
                format!(
                    "agenticforge {}\nDoctrina commit {}\n",
                    env!("CARGO_PKG_VERSION"),
                    catalog::DOCTRINA_COMMIT
                ),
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
            run_on(&["uninstall"]),
            (
                Exit::Usage,
                String::new(),
                format!("error: unknown command \"uninstall\"\n{USAGE_ADVICE}")
            )
        );
    }

    /// Entries for the layout of `list`: a rule numbered after a skill, which `list` still shows
    /// with the rules, and names and numbers of different widths.
    static ENTRIES: &[Entry] = &[
        Entry {
            number: 1,
            kind: Kind::Rule,
            name: "go",
            summary: "Go code",
            paths: &[],
            files: &[],
        },
        Entry {
            number: 2,
            kind: Kind::Rule,
            name: "rust",
            summary: "Rust code",
            paths: &[],
            files: &[],
        },
        Entry {
            number: 10,
            kind: Kind::Skill,
            name: "next-task",
            summary: "Pick the next task",
            paths: &[],
            files: &[],
        },
        Entry {
            number: 11,
            kind: Kind::Rule,
            name: "zig",
            summary: "Zig code",
            paths: &[],
            files: &[],
        },
    ];

    #[test]
    fn list_groups_the_entries_by_kind_with_aligned_columns() {
        assert_eq!(
            list(ENTRIES, None),
            "\
Rules:
   1  go         Go code
   2  rust       Rust code
  11  zig        Zig code

Skills:
  10  next-task  Pick the next task
"
        );
    }

    #[test]
    fn list_with_a_kind_shows_and_measures_only_that_kind() {
        assert_eq!(
            list(ENTRIES, Some(Kind::Rule)),
            "Rules:\n   1  go    Go code\n   2  rust  Rust code\n  11  zig   Zig code\n"
        );
        assert_eq!(
            list(ENTRIES, Some(Kind::Skill)),
            "Skills:\n  10  next-task  Pick the next task\n"
        );
    }

    #[test]
    fn list_shows_agents_then_mcp_servers_after_the_skills() {
        static WITH_MODULES: &[Entry] = &[
            Entry {
                number: 41,
                kind: Kind::McpServer,
                name: "docs",
                summary: "Serves docs",
                paths: &[],
                files: &[],
            },
            Entry {
                number: 40,
                kind: Kind::Agent,
                name: "reviewer",
                summary: "Reviews code",
                paths: &[],
                files: &[],
            },
            ENTRIES[2],
        ];
        assert_eq!(
            list(WITH_MODULES, None),
            "\
Skills:
  10  next-task  Pick the next task

Agents:
  40  reviewer   Reviews code

MCP servers:
  41  docs       Serves docs
"
        );
        assert_eq!(
            list(WITH_MODULES, Some(Kind::McpServer)),
            "MCP servers:\n  41  docs  Serves docs\n"
        );
    }

    #[test]
    fn list_leaves_out_a_kind_with_no_entries() {
        assert_eq!(
            list(&ENTRIES[..2], None),
            "Rules:\n  1  go    Go code\n  2  rust  Rust code\n"
        );
        assert_eq!(
            list(&ENTRIES[2..3], None),
            "Skills:\n  10  next-task  Pick the next task\n"
        );
        assert_eq!(list(&ENTRIES[..2], Some(Kind::Skill)), "");
        assert_eq!(list(&[], None), "");
    }

    #[test]
    fn list_shortens_a_summary_to_fit_100_characters() {
        let long = Entry {
            summary: "how to write Rust as a senior engineer, covering type design, ownership, \
                      errors and panics, untrusted input, concurrency, and tests",
            ..ENTRIES[1]
        };
        assert_eq!(
            list(&[long], None),
            "Rules:\n  2  rust  how to write Rust as a senior engineer, covering type design, \
             ownership, errors and…\n"
        );
        // The line has 95 characters: the next word, "panics", and its `…` would make it 102.
        assert_eq!(
            list(&[long], None).lines().nth(1).unwrap().chars().count(),
            95
        );
    }

    #[test]
    fn list_leaves_out_the_summary_when_the_name_fills_the_line() {
        let name = "a".repeat(95);
        let entry = Entry {
            name: name.leak(),
            ..ENTRIES[0]
        };
        assert_eq!(
            list(&[entry], None),
            format!("Rules:\n  1  {}\n", "a".repeat(95))
        );
    }

    #[test]
    fn list_prints_every_entry_of_the_catalog_on_one_line_of_100_characters() {
        let (exit, stdout, stderr) = run_on(&["list"]);
        assert_eq!((exit, stderr.as_str()), (Exit::Success, ""));
        assert!(stdout.starts_with("Rules:\n"), "{stdout}");
        assert!(stdout.contains("\n\nSkills:\n"), "{stdout}");
        let lines: Vec<&str> = stdout
            .lines()
            .filter(|line| line.starts_with("  "))
            .collect();
        assert_eq!(lines.len(), catalog::ENTRIES.len());
        let mut entries: Vec<&Entry> = catalog::ENTRIES.iter().collect();
        entries.sort_by_key(|entry| (entry.kind, entry.number));
        for (line, entry) in lines.iter().zip(entries) {
            let fields: Vec<&str> = line.split_whitespace().take(2).collect();
            assert_eq!(
                fields,
                [entry.number.to_string().as_str(), entry.name],
                "{line}"
            );
            assert!(line.chars().count() <= LIST_WIDTH, "{line}");
        }
    }

    #[test]
    fn list_with_a_kind_prints_only_that_kind() {
        for kind in Kind::ALL {
            let (exit, stdout, stderr) = run_on(&["list", "--kind", kind.name()]);
            assert_eq!((exit, stderr.as_str()), (Exit::Success, ""));
            assert_eq!(stdout, list(catalog::ENTRIES, Some(kind)));
            // A kind with no entries yet, such as agents before task M4.8, prints nothing.
            let any = catalog::ENTRIES.iter().any(|entry| entry.kind == kind);
            assert_eq!(stdout.starts_with(heading(kind)), any, "{stdout}");
            assert_eq!(stdout.is_empty(), !any, "{kind}");
        }
    }

    #[test]
    fn list_with_an_unknown_kind_exits_with_2_and_names_it() {
        assert_eq!(
            run_on(&["list", "--kind", "agents"]),
            (
                Exit::Usage,
                String::new(),
                format!("error: unknown kind \"agents\"\n{USAGE_ADVICE}")
            )
        );
    }

    #[test]
    fn fit_keeps_a_text_that_fits() {
        assert_eq!(fit("abc def", 7), Cow::Borrowed("abc def"));
        assert_eq!(fit("", 0), Cow::Borrowed(""));
    }

    #[test]
    fn fit_cuts_after_the_last_word_that_fits() {
        assert_eq!(fit("abc defg", 7), "abc…");
        assert_eq!(fit("abc def ghi", 8), "abc def…");
    }

    #[test]
    fn fit_drops_punctuation_before_the_ellipsis() {
        assert_eq!(fit("one, two", 7), "one…");
        assert_eq!(fit("one; two", 7), "one…");
        assert_eq!(fit("one: two", 7), "one…");
    }

    #[test]
    fn fit_cuts_a_first_word_that_is_too_long() {
        assert_eq!(fit("abcdefghij", 5), "abcd…");
        assert_eq!(fit("abc", 1), "…");
        assert_eq!(fit("abc", 0), "");
    }

    #[test]
    fn fit_counts_characters_not_bytes() {
        assert_eq!(fit("ééé ééé", 7), "ééé ééé");
        assert_eq!(fit("ééé ééé", 5), "ééé…");
    }

    #[test]
    fn show_prints_the_text_of_a_rule() {
        let rule = catalog::find(25).unwrap();
        assert_eq!(rule.name, "writing");
        assert_eq!(
            run_on(&["show", "25"]),
            (Exit::Success, rule.files[0].text.to_owned(), String::new())
        );
    }

    #[test]
    fn show_prints_the_skill_md_of_a_skill() {
        let skill = catalog::find(33).unwrap();
        let text = skill.main_file().unwrap().text;
        assert!(text.starts_with("---\nname: next-task\n"), "{text}");
        assert_eq!(
            run_on(&["show", "33"]),
            (Exit::Success, text.to_owned(), String::new())
        );
    }

    #[test]
    fn show_with_an_unknown_number_exits_with_2() {
        for number in ["0", "4294967295"] {
            assert_eq!(
                run_on(&["show", number]),
                (
                    Exit::Usage,
                    String::new(),
                    format!("error: no entry has the number {number}\n{LIST_ADVICE}")
                )
            );
        }
    }

    #[test]
    fn show_with_an_invalid_number_exits_with_2() {
        assert_eq!(
            run_on(&["show", "4294967296"]),
            (
                Exit::Usage,
                String::new(),
                format!("error: invalid entry number \"4294967296\"\n{USAGE_ADVICE}")
            )
        );
    }

    /// Writes `error` as `run` would, and returns its exit code and what it wrote to standard
    /// error.
    fn report(error: &Error) -> (Exit, String) {
        let mut output = Output::new(Vec::new(), Vec::new());
        output.error(error, error.advice());
        (
            error.exit(),
            String::from_utf8(output.into_parts().1).unwrap(),
        )
    }

    #[test]
    fn an_agent_to_add_exits_with_2_and_names_it() {
        static AGENT: Entry = Entry {
            number: 41,
            kind: Kind::Agent,
            name: "security-reviewer",
            summary: "Reviews",
            paths: &[],
            files: &[],
        };
        assert_eq!(
            report(&Error::NotInstallable(&AGENT)),
            (
                Exit::Usage,
                "error: entry 41 is the agent security-reviewer, which this version of \
                 agenticforge can't install yet\n\
                 Leave its number out: this version installs only rules, skills, and MCP \
                 servers.\n"
                    .to_owned()
            )
        );
        assert!(std::error::Error::source(&Error::NotInstallable(&AGENT)).is_none());
    }

    #[test]
    fn a_retired_number_exits_with_2_and_names_its_entry() {
        static RETIRED: catalog::Retired = catalog::Retired {
            number: 2,
            kind: Kind::Rule,
            name: "c",
        };
        assert_eq!(
            report(&Error::Catalog(catalog::Error::Retired(&RETIRED))),
            (
                Exit::Usage,
                format!(
                    "error: number 2 belonged to the rule c, which was removed from the catalog\n\
                     {LIST_ADVICE}"
                )
            )
        );
    }

    #[test]
    fn an_entry_without_its_main_file_exits_with_1_and_asks_for_a_bug_report() {
        let error = main_text(&ENTRIES[0]).unwrap_err();
        assert_eq!(
            report(&error),
            (
                Exit::Failure,
                format!("error: the catalog's index lacks the text of entry 1\n{BUG_ADVICE}")
            )
        );
    }

    #[test]
    fn a_module_the_binary_lacks_exits_with_1_and_asks_for_a_bug_report() {
        let error = Error::Module(39);
        assert_eq!(
            report(&error),
            (
                Exit::Failure,
                format!(
                    "error: the catalog lists entry 39 as a module that this agenticforge \
                     doesn't have\n{BUG_ADVICE}"
                )
            )
        );
        assert!(std::error::Error::source(&error).is_none());
    }

    /// No path of Agenticforge's own is refused, so this builds the error from a path that is.
    #[test]
    fn a_path_of_its_own_that_is_refused_exits_with_1_and_asks_for_a_bug_report() {
        let error = Error::Path(RelPath::fixed("rules.").unwrap_err());
        assert_eq!(
            report(&error),
            (
                Exit::Failure,
                format!(
                    "error: couldn't make one of Agenticforge's own paths: the path part \
                     \"rules.\" ends with a dot\n{BUG_ADVICE}"
                )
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
        let exit = run(
            [OsString::from("--version")],
            script(io::empty()),
            &mut output,
        );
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
        let exit = run(
            [OsString::from("--no-such-flag")],
            script(io::empty()),
            &mut output,
        );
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
                    request: Some(Request::Help),
                },
                Flag {
                    name: "--longer",
                    summary: "Second",
                    request: None,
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

    /// A tool of the fixture server, which returns its `text` argument.
    fn echo(_: &mcp::Context, args: &mcp::Args) -> Result<String, mcp::ToolError> {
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
            tools: &[
                mcp::Tool {
                    name: "echo",
                    description: "Returns its text",
                    input_schema: r#"{"type": "object"}"#,
                    call: echo,
                },
                mcp::Tool {
                    name: "root",
                    description: "Gives the project root it was served with",
                    input_schema: r#"{"type": "object"}"#,
                    call: |context, _| Ok(context.root().display().to_string()),
                },
            ],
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
            script(input.as_bytes()),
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

    /// A 2026-07-28 call to the fixture's tool `root`.
    const CALL_ROOT: &str = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"root","#,
        r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","#,
        r#""io.modelcontextprotocol/clientCapabilities":{}}}}"#,
        "\n",
    );

    /// The answer to `CALL_ROOT` from a server that serves the project at `root`.
    fn root_called(root: &str) -> String {
        format!(
            concat!(
                r#"{{"jsonrpc":"2.0","id":1,"result":{{"resultType":"complete","#,
                r#""content":[{{"type":"text","text":"{}"}}],"isError":false,"#,
                r#""_meta":{{"io.modelcontextprotocol/serverInfo":"#,
                r#"{{"name":"fixture","version":"1.2.3"}}}}}}}}"#,
                "\n",
            ),
            root
        )
    }

    #[test]
    fn mcp_serves_the_project_in_the_current_folder_without_root() {
        assert_eq!(
            run_mcp(&["mcp", "fixture"], CALL_ROOT),
            (Exit::Success, root_called("no-project"), String::new())
        );
    }

    #[test]
    fn mcp_serves_the_project_that_root_names() {
        assert_eq!(
            run_mcp(&["mcp", "fixture", "--root", "elsewhere"], CALL_ROOT),
            (Exit::Success, root_called("elsewhere"), String::new())
        );
    }

    #[test]
    fn mcp_with_root_and_no_folder_exits_with_2() {
        assert_eq!(
            run_mcp(&["mcp", "fixture", "--root"], CALL_ROOT),
            (
                Exit::Usage,
                String::new(),
                format!("error: \"--root\" needs a folder\n{USAGE_ADVICE}")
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
                format!(
                    "error: the MCP server's definition is wrong: the tool name \"a b\" isn't 1 \
                     to 128 characters, each an ASCII letter or digit, '_', '-', or '.'\n\
                     {BUG_ADVICE}"
                )
            )
        );
    }

    /// A reader that always fails with the message `gone`.
    struct Gone;

    impl Read for Gone {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("gone"))
        }
    }

    #[test]
    fn mcp_with_a_standard_input_that_fails_exits_with_1() {
        let mut output = Output::new(Vec::new(), Vec::new());
        let args = ["mcp", "fixture"].map(OsString::from);
        let exit = run_with(SERVERS, args, script(io::BufReader::new(Gone)), &mut output);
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
        let exit = run_with(SERVERS, args, script(input.as_bytes()), &mut output);
        assert_eq!(exit, Exit::Failure);
        assert_eq!(
            String::from_utf8(output.into_parts().1).unwrap(),
            "error: couldn't write to standard output: disk full\n\
             Check where standard output goes: the pipe may have closed, or the disk may be full.\n"
        );
    }
}
