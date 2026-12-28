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

//! What only an agent's module says, and what an agent's files are written from.
//!
//! An agent's `mod.rs` lists the [`Client`]s the agent is for and each [`Ability`] it has, as an
//! [`Agent`]. A [`Profile`] adds the text of its `agent.md`, for [`clients`](crate::clients) to
//! write each client's file from (`docs/subsystems/modules.md`; ADR-0007, agents and MCP servers
//! are modules).
//!
//! The clients' names are here, and not in `clients`, because a module lists them and a module
//! can't use `clients`. Where each client reads is known only there.

use std::fmt;

use crate::mcp::Tool;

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
    /// Google's Antigravity, whose command-line program is `agy`.
    Antigravity,
    /// GitHub Copilot.
    Copilot,
}

impl Client {
    /// Every client, in the order `docs/subsystems/clients.md` lists them.
    pub const ALL: [Self; 5] = [
        Self::ClaudeCode,
        Self::Codex,
        Self::Cursor,
        Self::Antigravity,
        Self::Copilot,
    ];

    /// The client's name, as `--client` takes it: `claude-code`, `codex`, `cursor`,
    /// `antigravity`, or `copilot`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Codex => "codex",
            Self::Cursor => "cursor",
            Self::Antigravity => "antigravity",
            Self::Copilot => "copilot",
        }
    }
}

impl fmt::Display for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Something an agent may do besides reading and searching the project's files, which every agent
/// may. Each client has tools of its own for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ability {
    /// Create and change files, with the client's editing tools.
    Edit,
    /// Run commands in a shell. A command can change files too, so an agent with this ability and
    /// not [`Ability::Edit`] lacks only the editing tools.
    Run,
    /// Search the web and read its pages. Cursor and Codex have no setting that takes this away,
    /// so an agent without it may still have it there.
    Web,
}

impl Ability {
    /// Every ability, in the order a client's file lists the tools for them.
    pub const ALL: [Self; 3] = [Self::Edit, Self::Run, Self::Web];
}

/// What an agent's module says beyond what every [`Module`](super::Module) says: the clients it is
/// for, and what it may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Agent {
    /// The clients whose settings can hold the agent to its abilities and to its own MCP tools,
    /// as closely as "Rendering an agent" in `docs/subsystems/clients.md` says for each. It is
    /// installed for no other.
    ///
    /// Claude Code is always one, since the agent's file in the standard layout is Claude Code's.
    /// Codex is one only for an agent with [`Ability::Edit`], which Codex can't take away. Cursor
    /// is one only for an agent with both [`Ability::Edit`] and [`Ability::Run`] or neither,
    /// because its one limit covers both. A test checks all three for every agent.
    pub clients: &'static [Client],
    /// What the agent may do besides reading and searching the project's files.
    pub abilities: &'static [Ability],
}

impl Agent {
    /// Whether the agent has `ability`.
    #[must_use]
    pub fn may(&self, ability: Ability) -> bool {
        self.abilities.contains(&ability)
    }
}

/// An agent with everything its file in each client's folder is written from.
#[derive(Debug, Clone, Copy)]
pub struct Profile {
    /// The agent's name, which its files are named after.
    pub name: &'static str,
    /// What the agent does and when to use it, which a client reads to choose an agent: the
    /// `description` in the front matter of its `agent.md`.
    pub description: &'static str,
    /// The agent's instructions: its `agent.md` after the front matter, from the first line that
    /// isn't blank.
    pub instructions: &'static str,
    /// The clients it is for, and what it may do.
    pub agent: Agent,
    /// The MCP tools of its own, which `agenticforge mcp <name>` serves.
    pub tools: &'static [Tool],
}

/// The `description` in the front matter of an agent's `agent.md`. `cargo xtask catalog` reads the
/// front matter and writes each one in the index, so nothing reads YAML at run time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Description {
    /// The agent's number.
    pub number: u32,
    /// The description, with its quotes removed and its escapes decoded.
    pub text: &'static str,
}

/// The instructions in `agent_md`, the text of an `agent.md`: what follows the line that closes
/// its front matter, from the first line that isn't blank. Returns `None` when the text doesn't
/// start with front matter or nothing follows it, which a test rules out for every agent in the
/// catalog.
pub(super) fn instructions(agent_md: &'static str) -> Option<&'static str> {
    let (_, text) = agent_md.strip_prefix("---\n")?.split_once("\n---\n")?;
    (!text.trim().is_empty()).then(|| text.trim_start_matches('\n'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agent_may_do_only_what_its_abilities_list() {
        let agent = |abilities| Agent {
            clients: &[Client::ClaudeCode],
            abilities,
        };
        assert_eq!(
            Ability::ALL.map(|ability| agent(&[]).may(ability)),
            [false, false, false]
        );
        assert_eq!(
            Ability::ALL.map(|ability| agent(&[Ability::Web, Ability::Edit]).may(ability)),
            [true, false, true]
        );
        assert!(agent(&[Ability::Run]).may(Ability::Run));
    }

    #[test]
    fn the_instructions_start_at_the_first_line_after_the_front_matter_that_isn_t_blank() {
        for (agent_md, expected) in [
            (
                "---\nname: \"a\"\n---\n\n\n# Role\n\nRead.\n",
                "# Role\n\nRead.\n",
            ),
            ("---\nname: \"a\"\n---\nRead.", "Read."),
            // Only the first line of `---` after the first closes the front matter, and an
            // indented first line keeps its spaces.
            (
                "---\nname: \"a\"\n---\n\n    code\n\n---\n\nMore.\n",
                "    code\n\n---\n\nMore.\n",
            ),
        ] {
            assert_eq!(instructions(agent_md), Some(expected), "{agent_md:?}");
        }
    }

    #[test]
    fn a_text_without_front_matter_or_without_a_body_has_no_instructions() {
        for agent_md in [
            "",
            "# Role\n",
            "\n---\nname: \"a\"\n---\n\nRead.\n",
            "---\nname: \"a\"\n\nRead.\n",
            "---\nname: \"a\"\n---\n",
            "---\nname: \"a\"\n---\n\n  \n\t\n",
            "---\nname: \"a\"\n---",
        ] {
            assert_eq!(instructions(agent_md), None, "{agent_md:?}");
        }
    }
}
