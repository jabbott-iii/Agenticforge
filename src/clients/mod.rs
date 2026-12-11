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

//! Where each kind of entry goes, so that any coding agent can use it.
//!
//! Agenticforge writes a standard layout that any agent can follow, through `AGENTS.md` and
//! Agent Skills, plus a bridge for each client the project uses whose own locations differ
//! ([ADR-0004], standard conventions for any LLM). A project uses a client when it has one of
//! the client's markers, files that the user or the client creates and Agenticforge never
//! writes ([ADR-0018]). [`detect`] finds them, and [`plan`] turns catalog entries into the
//! [`Plan`] that [`install`] checks and applies. `docs/subsystems/clients.md` is the design.
//!
//! Rules and skills are built here (task M2.6), and MCP servers, whose entries go in each
//! client's configuration file, with the bridge that has Gemini CLI read `AGENTS.md` (task
//! M4.6). Agents join in task M4.7.
//!
//! [ADR-0004]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0004-standard-conventions-for-any-llm.md
//! [ADR-0018]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0018-clients-detected-by-markers.md

mod block;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::catalog::{Entry, Kind};
use crate::install::{
    self, Change, ConfigEdit, ConfigKey, Field, Fields, PathError, Plan, Project, RelPath,
};

pub use block::block;

/// Where rules go, for every client: Claude Code reads them there, and every other agent finds
/// them through the `AGENTS.md` block.
const RULES: &str = ".claude/rules";

/// Where skills go, for every client that reads Agent Skills' shared folder.
const SKILLS: &str = ".agents/skills";

/// Where skills go for Claude Code, which doesn't read [`SKILLS`].
const CLAUDE_SKILLS: &str = ".claude/skills";

/// The file that holds the managed block.
const AGENTS_MD: &str = "AGENTS.md";

/// The project's MCP servers for every client that reads the file: Claude Code, and GitHub
/// Copilot's CLI and Visual Studio Code.
const MCP_JSON: &str = ".mcp.json";

/// Codex's project configuration, which holds its MCP servers.
const CODEX_CONFIG: &str = ".codex/config.toml";

/// Cursor's project MCP servers.
const CURSOR_MCP: &str = ".cursor/mcp.json";

/// Gemini CLI's project settings, which hold its MCP servers and the names of its context files.
const GEMINI_SETTINGS: &str = ".gemini/settings.json";

/// The program every MCP server entry runs, found on the user's `PATH`: `agenticforge mcp <name>`
/// serves the module's tools.
pub const COMMAND: &str = "agenticforge";

/// The argument Cursor replaces with the project root, "the folder that contains
/// `.cursor/mcp.json`" (CURSOR-MCP in `docs/specs.md`). No other client documents one for a
/// project's servers, so the others start a server in the folder they choose, which `--root`
/// then defaults to (the maintainer's choice on 2026-12-10).
const CURSOR_ROOT: &str = "${workspaceFolder}";

/// The key of Gemini CLI's list of context files.
const CONTEXT_FILE_NAME: [&str; 2] = ["context", "fileName"];

/// The list Gemini CLI's context files become when the project's settings name none: `AGENTS.md`,
/// and `GEMINI.md`, the name Gemini CLI reads by default, so the project's own `GEMINI.md` is still
/// read.
const CONTEXT_FILES: &[&str] = &[AGENTS_MD, "GEMINI.md"];

/// A coding agent whose own locations Agenticforge knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Client {
    /// Anthropic's Claude Code.
    ClaudeCode,
    /// Codex, the coding agent whose configuration is in `.codex/`.
    Codex,
    /// Cursor.
    Cursor,
    /// Google's Gemini CLI.
    GeminiCli,
    /// GitHub Copilot.
    Copilot,
}

impl Client {
    /// Every client, in the order `docs/subsystems/clients.md` lists them.
    pub const ALL: [Self; 5] = [
        Self::ClaudeCode,
        Self::Codex,
        Self::Cursor,
        Self::GeminiCli,
        Self::Copilot,
    ];

    /// The client's name, as `--client` takes it: `claude-code`, `codex`, `cursor`,
    /// `gemini-cli`, or `copilot`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Codex => "codex",
            Self::Cursor => "cursor",
            Self::GeminiCli => "gemini-cli",
            Self::Copilot => "copilot",
        }
    }

    /// The paths, from the project root, whose presence shows that a project uses the client:
    /// files and folders that the user or the client creates, and that Agenticforge never
    /// writes for a project that doesn't use the client. Each was checked against the client's
    /// documentation on 2026-12-06 (`docs/specs.md`).
    #[must_use]
    pub const fn markers(self) -> &'static [&'static str] {
        match self {
            Self::ClaudeCode => &[
                "CLAUDE.md",
                "CLAUDE.local.md",
                ".claude/CLAUDE.md",
                ".claude/settings.json",
                ".claude/settings.local.json",
            ],
            Self::Codex => &[".codex", "AGENTS.override.md"],
            Self::Cursor => &[".cursor"],
            Self::GeminiCli => &[".gemini", "GEMINI.md"],
            Self::Copilot => &[
                ".github/copilot-instructions.md",
                ".github/instructions",
                ".github/agents",
                ".github/skills",
            ],
        }
    }
}

impl fmt::Display for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Why the clients couldn't be found, or an entry couldn't be planned.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// An entry's name or one of its file paths can't be part of a path in a project. The
    /// catalog's own entries never cause it: `cargo xtask sync-doctrina` checks every name.
    Path {
        /// The entry's name, or the fixed path that was refused.
        name: &'static str,
        /// What is wrong with the path.
        source: PathError,
    },
    /// Looking for the clients' markers in the project failed.
    Project(install::Error),
    /// An MCP server's name can't be a key in a client's configuration file. The catalog's own
    /// entries never cause it: their names are lowercase ASCII letters, digits, and `-`.
    Key(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Path { name, .. } => write!(f, "couldn't make a path in the project for {name}"),
            Self::Project(_) => f.write_str("couldn't look for the clients' files in the project"),
            Self::Key(name) => write!(
                f,
                "couldn't make a key in a client's configuration file for {name}"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Path { source, .. } => Some(source),
            Self::Project(source) => Some(source),
            Self::Key(_) => None,
        }
    }
}

/// Returns the clients that `project` uses: each client with at least one of its
/// [markers](Client::markers), under its exact name. Nothing is written.
///
/// # Errors
///
/// Returns [`Error::Project`] when a folder on the way to a marker can't be read.
pub fn detect(project: &Project) -> Result<BTreeSet<Client>, Error> {
    let mut used = BTreeSet::new();
    for client in Client::ALL {
        for marker in client.markers() {
            if project.contains(&fixed(marker)?).map_err(Error::Project)? {
                used.insert(client);
                break;
            }
        }
    }
    Ok(used)
}

/// Returns the plan that installs `entries` for a project that uses `clients`: each entry's
/// files where the layout puts them, then the `AGENTS.md` block, which lists every entry.
///
/// Each entry is planned once, in the order of the numbers, with a [`Change::CreateFile`] for
/// each of the files that [`files`] gives it, and the block comes last, as [`block_update`] gives
/// it. `agenticforge add` builds its plan from the same two functions, and leaves out the files
/// that the record of installed entries lists.
///
/// # Errors
///
/// Returns [`Error::Path`] when an entry's name or a file's path can't be a path in a project.
pub fn plan(entries: &[&Entry], clients: &BTreeSet<Client>) -> Result<Plan, Error> {
    let mut changes = Vec::new();
    for entry in by_number(entries).values() {
        for (path, text) in files(entry, clients)? {
            changes.push(Change::CreateFile {
                path,
                content: text.to_owned(),
            });
        }
    }
    changes.push(block_update(entries)?);
    Ok(Plan { changes })
}

/// Returns each file of `entry` in a project that uses `clients`: where it goes, and its text.
///
/// A rule's file goes to `.claude/rules/`, and a skill's folder to `.agents/skills/<name>/`,
/// and also to `.claude/skills/<name>/` when `clients` holds [`Client::ClaudeCode`]. The files
/// of each folder are in the order of their paths, and the standard folder comes first.
///
/// # Errors
///
/// Returns [`Error::Path`] when the entry's name or a file's path can't be a path in a project.
pub fn files(
    entry: &Entry,
    clients: &BTreeSet<Client>,
) -> Result<Vec<(RelPath, &'static str)>, Error> {
    let path_error = |source| Error::Path {
        name: entry.name,
        source,
    };
    let mut files = Vec::new();
    for folder in folders(entry.kind, clients) {
        let base = fixed(folder)?;
        let base = match entry.kind {
            Kind::Rule => base,
            Kind::Skill | Kind::Agent | Kind::McpServer => {
                base.join_name(entry.name, "").map_err(path_error)?
            }
        };
        for file in entry.files {
            files.push((base.join(file.path).map_err(path_error)?, file.text));
        }
    }
    Ok(files)
}

/// Returns the [`Change::UpdateBlock`] that puts the [`block`] for `entries` in `AGENTS.md`.
///
/// # Errors
///
/// Returns [`Error::Path`] only if the path of `AGENTS.md` were refused, which a test rules out.
pub fn block_update(entries: &[&Entry]) -> Result<Change, Error> {
    Ok(Change::UpdateBlock {
        path: fixed(AGENTS_MD)?,
        block: block(entries),
    })
}

/// One MCP server's entry in one client's configuration file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerEntry {
    /// The configuration file.
    pub path: RelPath,
    /// The entry's key, such as `mcpServers.doctrina`.
    pub key: ConfigKey,
    /// What the entry holds: the command a client runs, `agenticforge`, its arguments, which start
    /// with `mcp` and the server's name, and any other field the client needs.
    pub fields: Fields,
}

/// Returns the entries that register `entry`, if it is an MCP server, with the clients a project
/// uses: in `.mcp.json` for every project, then in `.codex/config.toml` for Codex, in
/// `.cursor/mcp.json` for Cursor, and in `.gemini/settings.json` for Gemini CLI. Every entry is
/// keyed by the server's name and runs `agenticforge mcp <name>`; Cursor's also passes
/// `--root ${workspaceFolder}`, and has the `type` that Cursor needs. A rule, a skill, and an agent
/// have none.
///
/// # Errors
///
/// Returns [`Error::Path`] if one of the files' paths were refused, which a test rules out, and
/// [`Error::Key`] when the entry's name can't be a key.
pub fn server_entries(
    entry: &Entry,
    clients: &BTreeSet<Client>,
) -> Result<Vec<ServerEntry>, Error> {
    if entry.kind != Kind::McpServer {
        return Ok(Vec::new());
    }
    let name = entry.name;
    let args = |root: &[&str]| -> Field {
        Field::List(
            ["mcp", name]
                .iter()
                .chain(root)
                .map(|&arg| arg.to_owned())
                .collect(),
        )
    };
    let command = || Field::Text(COMMAND.to_owned());
    let mut entries = vec![(
        MCP_JSON,
        "mcpServers",
        vec![("command", command()), ("args", args(&[]))],
    )];
    if clients.contains(&Client::Codex) {
        entries.push((
            CODEX_CONFIG,
            "mcp_servers",
            vec![("command", command()), ("args", args(&[]))],
        ));
    }
    if clients.contains(&Client::Cursor) {
        entries.push((
            CURSOR_MCP,
            "mcpServers",
            vec![
                ("type", Field::Text("stdio".to_owned())),
                ("command", command()),
                ("args", args(&["--root", CURSOR_ROOT])),
            ],
        ));
    }
    if clients.contains(&Client::GeminiCli) {
        entries.push((
            GEMINI_SETTINGS,
            "mcpServers",
            vec![("command", command()), ("args", args(&[]))],
        ));
    }
    entries
        .into_iter()
        .map(|(path, table, fields)| {
            Ok(ServerEntry {
                path: fixed(path)?,
                key: ConfigKey::new(&[table, name]).ok_or(Error::Key(name))?,
                fields: Fields::new(fields),
            })
        })
        .collect()
}

/// Returns the edit that has Gemini CLI read `AGENTS.md` when `clients` holds
/// [`Client::GeminiCli`]: `AGENTS.md` added to `context.fileName` in `.gemini/settings.json`. When
/// the settings name no context file, the list becomes `AGENTS.md` and `GEMINI.md`, Gemini CLI's
/// default. Agenticforge adds the bridge whenever it writes the block, and never removes it (the
/// maintainer's choice on 2026-12-10).
///
/// # Errors
///
/// Returns [`Error::Path`] if the path of `.gemini/settings.json` were refused, which a test rules
/// out.
pub fn agents_md_bridge(
    clients: &BTreeSet<Client>,
) -> Result<Option<(RelPath, ConfigEdit)>, Error> {
    if !clients.contains(&Client::GeminiCli) {
        return Ok(None);
    }
    let key = ConfigKey::new(&CONTEXT_FILE_NAME).ok_or(Error::Key(GEMINI_SETTINGS))?;
    Ok(Some((
        fixed(GEMINI_SETTINGS)?,
        ConfigEdit::AddItem {
            key,
            item: AGENTS_MD,
            missing: CONTEXT_FILES,
        },
    )))
}

/// `path`, one of this module's own paths, as a path in the project.
fn fixed(path: &'static str) -> Result<RelPath, Error> {
    RelPath::fixed(path).map_err(|source| Error::Path { name: path, source })
}

/// The folders that an entry of `kind` goes into for a project that uses `clients`: the
/// standard one, then each bridge. An MCP server has no files, only the entries that
/// [`server_entries`] gives it, and an agent goes into none yet: task M4.7 plans it, and until
/// then `agenticforge add` refuses its number.
fn folders(kind: Kind, clients: &BTreeSet<Client>) -> Vec<&'static str> {
    match kind {
        Kind::Rule => vec![RULES],
        Kind::Skill if clients.contains(&Client::ClaudeCode) => vec![SKILLS, CLAUDE_SKILLS],
        Kind::Skill => vec![SKILLS],
        Kind::Agent | Kind::McpServer => Vec::new(),
    }
}

/// `entries` by their numbers, each once.
fn by_number<'a>(entries: &[&'a Entry]) -> BTreeMap<u32, &'a Entry> {
    entries.iter().map(|entry| (entry.number, *entry)).collect()
}

#[cfg(test)]
mod tests;
