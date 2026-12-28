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
//! A rule's and a skill's files are copied as they are. An agent's are written from its
//! [`Profile`], one for each client that its module lists, because each client has its own front
//! matter and its own names for the tools an agent may use. An MCP server, and an agent with tools
//! of its own, has an entry in each client's configuration file ([`server_entries`]).
//!
//! [ADR-0004]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0004-standard-conventions-for-any-llm.md
//! [ADR-0018]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0018-clients-detected-by-markers.md

mod agent;
mod block;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::catalog::{Agent, Catalog, Entry, Kind, Profile};
use crate::install::{self, Change, ConfigKey, Field, Fields, PathError, Plan, Project, RelPath};

pub use crate::catalog::Client;
pub use block::block;

/// Where rules go, for every client: Claude Code reads them there, and every other agent finds
/// them through the `AGENTS.md` block.
const RULES: &str = ".claude/rules";

/// Where skills go, for every client that reads Agent Skills' shared folder.
const SKILLS: &str = ".agents/skills";

/// Where skills go for Claude Code, which doesn't read [`SKILLS`].
const CLAUDE_SKILLS: &str = ".claude/skills";

/// Where agents go for Claude Code, whose folder Cursor and GitHub Copilot read too.
const AGENTS: &str = ".claude/agents";

/// Where agents go for GitHub Copilot, which takes a file here before one in [`AGENTS`].
const COPILOT_AGENTS: &str = ".github/agents";

/// Where agents go for Antigravity.
const ANTIGRAVITY_AGENTS: &str = ".agents/agents";

/// Where agents go for Codex.
const CODEX_AGENTS: &str = ".codex/agents";

/// The file that holds the managed block.
const AGENTS_MD: &str = "AGENTS.md";

/// The project's MCP servers for every client that reads the file: Claude Code, and GitHub
/// Copilot's CLI and Visual Studio Code.
const MCP_JSON: &str = ".mcp.json";

/// Codex's project configuration, which holds its MCP servers.
const CODEX_CONFIG: &str = ".codex/config.toml";

/// Cursor's project MCP servers.
const CURSOR_MCP: &str = ".cursor/mcp.json";

/// Antigravity's project MCP servers. It reads `AGENTS.md` and [`SKILLS`] itself, but not
/// [`MCP_JSON`].
const ANTIGRAVITY_MCP: &str = ".agents/mcp_config.json";

/// The program every MCP server entry runs, found on the user's `PATH`: `agenticforge mcp <name>`
/// serves the module's tools.
pub const COMMAND: &str = "agenticforge";

/// The argument Cursor replaces with the project root, "the folder that contains
/// `.cursor/mcp.json`" (CURSOR-MCP in `docs/specs.md`). No other client documents one for a
/// project's servers, so the others start a server in the folder they choose, which `--root`
/// then defaults to (the maintainer's choice on 2026-12-10).
const CURSOR_ROOT: &str = "${workspaceFolder}";

impl Client {
    /// The paths, from the project root, whose presence shows that a project uses the client:
    /// files and folders that the user or the client creates, and that Agenticforge never
    /// writes for a project that doesn't use the client. Each was checked against the client's
    /// documentation on 2026-12-06, and Antigravity's on 2026-12-27 (`docs/specs.md`).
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
            // `.agents` itself isn't one, because every project's skills go in it.
            Self::Antigravity => &[
                "GEMINI.md",
                ".agents/mcp_config.json",
                ".agents/rules",
                ".agents/agents",
                ".agent",
            ],
            Self::Copilot => &[
                ".github/copilot-instructions.md",
                ".github/instructions",
                ".github/agents",
                ".github/skills",
            ],
        }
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
    /// The catalog has no [`Profile`] for the agent with this name. The binary's own catalog never
    /// causes it, which a test checks.
    Agent(&'static str),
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
            Self::Agent(name) => write!(
                f,
                "the catalog lacks the module, the description, or the instructions of the agent \
                 {name}"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Path { source, .. } => Some(source),
            Self::Project(source) => Some(source),
            Self::Key(_) | Self::Agent(_) => None,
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

/// Returns the plan that installs `entries` of `catalog` for a project that uses `clients`: each
/// entry's files where the layout puts them, then the `AGENTS.md` block, which lists every entry.
///
/// Each entry is planned once, in the order of the numbers, with a [`Change::CreateFile`] for
/// each of the files that [`files`] gives it, and the block comes last, as [`block_update`] gives
/// it. `agenticforge add` builds its plan from the same two functions, and leaves out the files
/// that the record of installed entries lists.
///
/// # Errors
///
/// Those of [`files`].
pub fn plan(
    catalog: &Catalog,
    entries: &[&Entry],
    clients: &BTreeSet<Client>,
) -> Result<Plan, Error> {
    let mut changes = Vec::new();
    for entry in by_number(entries).values() {
        for (path, text) in files(catalog, entry, clients)? {
            changes.push(Change::CreateFile {
                path,
                content: text.into_owned(),
            });
        }
    }
    changes.push(block_update(entries)?);
    Ok(Plan { changes })
}

/// Returns each file of `entry`, an entry of `catalog`, in a project that uses `clients`: where it
/// goes, and its text.
///
/// A rule's file goes to `.claude/rules/`, and a skill's folder to `.agents/skills/<name>/`,
/// and also to `.claude/skills/<name>/` when `clients` holds [`Client::ClaudeCode`]. The files
/// of each folder are in the order of their paths, and the standard folder comes first.
///
/// An agent has one file for each client that its module lists: `.claude/agents/<name>.md` in
/// every project, and, when `clients` holds the client, `.codex/agents/<name>.toml`,
/// `.agents/agents/<name>.md` for Antigravity, and `.github/agents/<name>.agent.md` for Copilot.
/// Cursor has none of its own, because it reads the first. An MCP server has no files, only the
/// entries that [`server_entries`] gives it.
///
/// # Errors
///
/// Returns [`Error::Path`] when the entry's name or a file's path can't be a path in a project,
/// and [`Error::Agent`] when `catalog` has no [`Profile`] for an agent.
pub fn files(
    catalog: &Catalog,
    entry: &Entry,
    clients: &BTreeSet<Client>,
) -> Result<Vec<(RelPath, Cow<'static, str>)>, Error> {
    match entry.kind {
        Kind::Rule => copied(entry, &[fixed(RULES)?]),
        Kind::Skill if clients.contains(&Client::ClaudeCode) => copied(
            entry,
            &[
                named(SKILLS, entry.name, "")?,
                named(CLAUDE_SKILLS, entry.name, "")?,
            ],
        ),
        Kind::Skill => copied(entry, &[named(SKILLS, entry.name, "")?]),
        Kind::Agent => {
            let profile = profile(catalog, entry)?;
            let mut files = Vec::new();
            for client in reached(clients, Some(&profile.agent)) {
                if let Some((path, text)) = agent::file(&profile, client)? {
                    files.push((path, Cow::Owned(text)));
                }
            }
            Ok(files)
        }
        Kind::McpServer => Ok(Vec::new()),
    }
}

/// The files of `entry` as the catalog holds them, in each of `folders`.
fn copied(entry: &Entry, folders: &[RelPath]) -> Result<Vec<(RelPath, Cow<'static, str>)>, Error> {
    let mut files = Vec::new();
    for folder in folders {
        for file in entry.files {
            let path = folder.join(file.path).map_err(|source| Error::Path {
                name: entry.name,
                source,
            })?;
            files.push((path, Cow::Borrowed(file.text)));
        }
    }
    Ok(files)
}

/// What the files of the agent `entry` are written from.
fn profile(catalog: &Catalog, entry: &Entry) -> Result<Profile, Error> {
    catalog.profile(entry).ok_or(Error::Agent(entry.name))
}

/// The clients whose own files hold a module in a project that uses `clients`: each of them, and
/// Claude Code in every project, because its files are the standard ones. An agent has files only
/// for the clients that `agent`, from its module, lists.
fn reached(clients: &BTreeSet<Client>, agent: Option<&Agent>) -> BTreeSet<Client> {
    let mut reached = clients.clone();
    reached.insert(Client::ClaudeCode);
    if let Some(agent) = agent {
        reached.retain(|client| agent.clients.contains(client));
    }
    reached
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

/// Returns the entries that register the MCP server of `entry`, an entry of `catalog`, with the
/// clients a project uses: in `.mcp.json` for every project, then in `.codex/config.toml` for
/// Codex, in `.cursor/mcp.json` for Cursor, and in `.agents/mcp_config.json` for Antigravity. Every
/// entry is keyed by the server's name and runs `agenticforge mcp <name>`; Cursor's also passes
/// `--root ${workspaceFolder}`, and has the `type` that Cursor needs.
///
/// An agent with tools of its own has a server too, which is registered only with the clients
/// that its module lists. A rule, a skill, and an agent without tools have none.
///
/// # Errors
///
/// Returns [`Error::Path`] if one of the files' paths were refused, which a test rules out,
/// [`Error::Key`] when the entry's name can't be a key, and [`Error::Agent`] when `catalog` has no
/// [`Profile`] for an agent.
pub fn server_entries(
    catalog: &Catalog,
    entry: &Entry,
    clients: &BTreeSet<Client>,
) -> Result<Vec<ServerEntry>, Error> {
    let clients = match entry.kind {
        Kind::Rule | Kind::Skill => return Ok(Vec::new()),
        Kind::McpServer => reached(clients, None),
        Kind::Agent => {
            let profile = profile(catalog, entry)?;
            if profile.tools.is_empty() {
                return Ok(Vec::new());
            }
            reached(clients, Some(&profile.agent))
        }
    };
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
    let mut entries = Vec::new();
    // Copilot reads Claude Code's file.
    if clients.contains(&Client::ClaudeCode) || clients.contains(&Client::Copilot) {
        entries.push((
            MCP_JSON,
            "mcpServers",
            vec![("command", command()), ("args", args(&[]))],
        ));
    }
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
    if clients.contains(&Client::Antigravity) {
        entries.push((
            ANTIGRAVITY_MCP,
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

/// `path`, one of this module's own paths, as a path in the project.
fn fixed(path: &'static str) -> Result<RelPath, Error> {
    RelPath::fixed(path).map_err(|source| Error::Path { name: path, source })
}

/// The path in `folder`, one of this module's own folders, of the entry `name`: its folder there,
/// or its file when `suffix` is one such as `.md`.
fn named(folder: &'static str, name: &'static str, suffix: &'static str) -> Result<RelPath, Error> {
    fixed(folder)?
        .join_name(name, suffix)
        .map_err(|source| Error::Path { name, source })
}

/// `entries` by their numbers, each once.
fn by_number<'a>(entries: &[&'a Entry]) -> BTreeMap<u32, &'a Entry> {
    entries.iter().map(|entry| (entry.number, *entry)).collect()
}

#[cfg(test)]
mod tests;
