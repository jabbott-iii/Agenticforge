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

//! The catalog: every rule, skill, agent, and MCP server that Agenticforge carries, each under a
//! number that never changes ([ADR-0005], entry numbers never change and are never reused), with
//! its files compiled into the binary ([ADR-0006], Doctrina is embedded from a pinned commit).
//!
//! The rules and skills come from the copy of Doctrina in `catalog/doctrina/`. The agents and MCP
//! servers are modules, one folder each in `catalog/agents/` or `catalog/mcp-servers/` ([ADR-0007],
//! agents and MCP servers are modules of Markdown and first-party Rust), and each one's `mod.rs`
//! describes it as a [`Module`]. `cargo xtask catalog` numbers every entry in
//! `catalog/numbers.txt` and writes the index, [`ENTRIES`] and [`RETIRED`], from that register,
//! with each agent's description, [`DESCRIPTIONS`], and the list of modules, [`MODULES`], so
//! nothing is read from disk or parsed at run time. [`find`] turns a number into its entry, and
//! [`servers`] gives the MCP server of each module that has one.
//!
//! [`CATALOG`] holds the four together, as a [`Catalog`]. Code that installs entries takes the
//! `Catalog` it installs them from, so a test can install an entry that the binary doesn't carry.
//!
//! [ADR-0005]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0005-stable-entry-numbers.md
//! [ADR-0006]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0006-embedded-doctrina.md
//! [ADR-0007]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0007-agent-and-mcp-server-modules.md

use std::fmt;

use crate::mcp::Server;

mod agent;
#[cfg(test)]
pub(crate) mod fixture;
mod index;
mod module;

pub use crate::modules::MODULES;
pub use agent::{Ability, Agent, Client, Description, Profile};
pub use index::{DESCRIPTIONS, DOCTRINA_COMMIT, DOCTRINA_LICENSE, ENTRIES, RETIRED};
pub use module::{Module, ModuleKind, Version};

/// What kind of entry a number belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A rule: one Markdown file of instructions that a coding agent follows.
    Rule,
    /// A skill: a folder with a `SKILL.md` and any files it uses, in the Agent Skills format.
    Skill,
    /// An agent: a module whose `agent.md` holds instructions that a client runs as an assistant
    /// of its own.
    Agent,
    /// An MCP server: a module whose tools `agenticforge mcp <name>` serves.
    McpServer,
}

impl Kind {
    /// Every kind, in the order `agenticforge list` groups them.
    pub const ALL: [Self; 4] = [Self::Rule, Self::Skill, Self::Agent, Self::McpServer];

    /// The kind's name, as `catalog/numbers.txt` and `agenticforge list --kind` write it: `rule`,
    /// `skill`, `agent`, or `mcp-server`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Kind::Rule => "rule",
            Kind::Skill => "skill",
            Kind::Agent => "agent",
            Kind::McpServer => "mcp-server",
        }
    }

    /// Whether entries of this kind are modules: agents and MCP servers.
    #[must_use]
    pub const fn is_module(self) -> bool {
        match self {
            Kind::Rule | Kind::Skill => false,
            Kind::Agent | Kind::McpServer => true,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// An entry in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The entry's number, which it keeps for life.
    pub number: u32,
    /// What kind of entry it is.
    pub kind: Kind,
    /// Its name: lowercase ASCII letters, digits, and `-`. A rule's file is `<name>.md`, and a
    /// skill's or a module's folder is `<name>`.
    pub name: &'static str,
    /// One sentence on one line that says what the entry is for.
    pub summary: &'static str,
    /// The glob patterns of a rule's `paths` front matter, in the order the rule gives them: the
    /// rule applies only to work on a file that one of them matches. Empty for a rule without
    /// `paths`, which applies to every file, and for the other kinds. Each pattern is printable
    /// ASCII with no backtick or `|`, which `cargo xtask catalog` checks.
    pub paths: &'static [&'static str],
    /// The entry's files, in the order of their paths. A module's are the Markdown files in its
    /// folder that Agenticforge reads: `CHANGELOG.md`, `README.md`, and an agent's `agent.md`.
    pub files: &'static [File],
}

impl Entry {
    /// The file that holds the entry's text, which `agenticforge show` prints: a rule's
    /// `<name>.md`, a skill's `SKILL.md`, or a module's `README.md`.
    ///
    /// Returns `None` only when the index is wrong. `cargo xtask sync-doctrina` refuses a rule or
    /// a skill without that file, `cargo xtask catalog` refuses a module without it, and a test
    /// checks every entry of [`ENTRIES`].
    #[must_use]
    pub fn main_file(&self) -> Option<&'static File> {
        self.files.iter().find(|file| match self.kind {
            Kind::Rule => file.path.strip_suffix(".md") == Some(self.name),
            Kind::Skill => file.path == "SKILL.md",
            Kind::Agent | Kind::McpServer => file.path == "README.md",
        })
    }
}

/// A file of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct File {
    /// The file's path in the entry, with `/` between folders: `<name>.md` for a rule, and the
    /// path in its folder for a skill or a module, such as `SKILL.md` or `README.md`.
    pub path: &'static str,
    /// The file's contents.
    pub text: &'static str,
}

/// A number whose entry left the catalog. The number is never given to another entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retired {
    /// The retired number.
    pub number: u32,
    /// The kind of the entry it belonged to.
    pub kind: Kind,
    /// The name of the entry it belonged to.
    pub name: &'static str,
}

/// Why a number has no entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// No entry has ever had the number.
    Unknown(u32),
    /// The number's entry left the catalog.
    Retired(&'static Retired),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unknown(number) => write!(f, "no entry has the number {number}"),
            Error::Retired(retired) => write!(
                f,
                "number {} belonged to the {} {}, which was removed from the catalog",
                retired.number, retired.kind, retired.name
            ),
        }
    }
}

impl std::error::Error for Error {}

/// A catalog: its entries and retired numbers, and what its modules say about themselves. The
/// binary has one, [`CATALOG`].
#[derive(Debug, Clone, Copy)]
pub struct Catalog {
    /// Every entry, in the order of their numbers.
    pub entries: &'static [Entry],
    /// Every retired number, in order.
    pub retired: &'static [Retired],
    /// Every module, each the one that an agent's or an MCP server's entry is for.
    pub modules: &'static [Module],
    /// Each agent's description.
    pub descriptions: &'static [Description],
}

/// The catalog compiled into the binary.
pub static CATALOG: Catalog = Catalog {
    entries: ENTRIES,
    retired: RETIRED,
    modules: MODULES,
    descriptions: DESCRIPTIONS,
};

impl Catalog {
    /// Returns the entry with `number`.
    ///
    /// # Errors
    ///
    /// [`Error::Retired`] when the number's entry left the catalog, and [`Error::Unknown`] when
    /// no entry has ever had it.
    pub fn find(&self, number: u32) -> Result<&'static Entry, Error> {
        find_in(self.entries, self.retired, number)
    }

    /// The module that `entry` is for: the one of its kind with its name. A rule and a skill have
    /// none, and an agent or an MCP server lacks one only when the catalog is wrong.
    #[must_use]
    pub fn module(&self, entry: &Entry) -> Option<&'static Module> {
        self.modules
            .iter()
            .find(|module| module.kind.kind() == entry.kind && module.name == entry.name)
    }

    /// What the files of the agent that `entry` is for are written from. Returns `None` for the
    /// other kinds, and for an agent only when the catalog is wrong: it has no module, no
    /// description, or no instructions for the agent.
    #[must_use]
    pub fn profile(&self, entry: &Entry) -> Option<Profile> {
        let module = self.module(entry)?;
        let ModuleKind::Agent(agent) = module.kind else {
            return None;
        };
        let description = self
            .descriptions
            .iter()
            .find(|description| description.number == entry.number)?;
        let agent_md = entry.files.iter().find(|file| file.path == "agent.md")?;
        Some(Profile {
            name: module.name,
            description: description.text,
            instructions: agent::instructions(agent_md.text)?,
            agent,
            tools: module.tools,
        })
    }

    /// The MCP server of each module that has one, in the order of the modules: every MCP server
    /// module, and every agent with tools. `agenticforge mcp <name>` runs the one named `name`.
    pub fn servers(&self) -> impl Iterator<Item = Server> {
        self.modules.iter().filter_map(Module::server)
    }
}

/// Returns the entry of [`CATALOG`] with `number`.
///
/// # Errors
///
/// Those of [`Catalog::find`].
///
/// # Examples
///
/// ```
/// use agenticforge::catalog::{self, Kind};
///
/// let entry = catalog::find(1)?;
/// assert_eq!((entry.kind, entry.name), (Kind::Rule, "android"));
/// assert!(catalog::find(0).is_err());
/// # Ok::<(), catalog::Error>(())
/// ```
pub fn find(number: u32) -> Result<&'static Entry, Error> {
    CATALOG.find(number)
}

/// The MCP servers of [`CATALOG`], in the order of their modules' numbers, as
/// [`Catalog::servers`] gives them.
pub fn servers() -> impl Iterator<Item = Server> {
    CATALOG.servers()
}

/// Returns the entry with `number` from `entries` and `retired`, each in the order of their
/// numbers, as [`Catalog::find`] does. The `doctrina` server's tests pass fixture entries.
pub(crate) fn find_in(
    entries: &'static [Entry],
    retired: &'static [Retired],
    number: u32,
) -> Result<&'static Entry, Error> {
    if let Ok(index) = entries.binary_search_by_key(&number, |entry| entry.number) {
        return Ok(&entries[index]);
    }
    match retired.binary_search_by_key(&number, |retired| retired.number) {
        Ok(index) => Err(Error::Retired(&retired[index])),
        Err(_) => Err(Error::Unknown(number)),
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::{AGENTS, REVIEWER, WRITER};
    use super::*;
    use crate::mcp::{Args, Context, ToolError};

    static FIXTURE_ENTRIES: &[Entry] = &[
        Entry {
            number: 1,
            kind: Kind::Rule,
            name: "rust",
            summary: "Rust",
            paths: &[],
            files: &[],
        },
        Entry {
            number: 3,
            kind: Kind::Skill,
            name: "next-task",
            summary: "Next",
            paths: &[],
            files: &[],
        },
    ];

    static FIXTURE_RETIRED: &[Retired] = &[Retired {
        number: 2,
        kind: Kind::Rule,
        name: "c",
    }];

    #[test]
    fn finds_an_entry_a_retired_number_and_an_unknown_one() {
        let find = |number| find_in(FIXTURE_ENTRIES, FIXTURE_RETIRED, number);
        assert_eq!(find(1), Ok(&FIXTURE_ENTRIES[0]));
        assert_eq!(find(3), Ok(&FIXTURE_ENTRIES[1]));
        assert_eq!(find(2), Err(Error::Retired(&FIXTURE_RETIRED[0])));
        for unknown in [0, 4, u32::MAX] {
            assert_eq!(find(unknown), Err(Error::Unknown(unknown)));
        }
    }

    #[test]
    fn finds_the_module_of_an_entry_by_its_kind_and_name() {
        let version = |entry: &Entry| AGENTS.module(entry).map(|module| module.version);
        assert_eq!(version(&REVIEWER), Some("0.2.0"));
        assert_eq!(version(&WRITER), Some("1.0.0"));
        for kind in [Kind::Rule, Kind::Skill, Kind::McpServer] {
            assert_eq!(version(&Entry { kind, ..REVIEWER }), None, "{kind}");
        }
        let name = "missing";
        assert_eq!(version(&Entry { name, ..REVIEWER }), None);
        // Every module of the binary's catalog is found, and only an entry that is one has one.
        for entry in ENTRIES {
            assert_eq!(
                CATALOG.module(entry).map(|module| module.name),
                entry.kind.is_module().then_some(entry.name)
            );
        }
    }

    #[test]
    fn gives_an_agent_s_profile_from_its_module_its_description_and_its_agent_md() {
        let reviewer = AGENTS.profile(&REVIEWER).unwrap();
        assert_eq!(
            (
                reviewer.name,
                reviewer.description,
                reviewer.instructions,
                reviewer.agent.abilities,
            ),
            (
                "reviewer",
                "Reviews \"code\". Use it before merging.",
                "You review code.\n\nSay \"none\" when you find nothing.\n",
                &[] as &[Ability],
            )
        );
        assert!(!reviewer.agent.clients.contains(&Client::Codex));
        let tools: Vec<&str> = reviewer.tools.iter().map(|tool| tool.name).collect();
        assert_eq!(tools, ["scan", "explain"]);
        let writer = AGENTS.profile(&WRITER).unwrap();
        assert_eq!(
            (writer.name, writer.description, writer.instructions),
            ("writer", "Writes code.", "You write code.\n")
        );
        assert!(writer.tools.is_empty());
    }

    #[test]
    fn gives_no_profile_for_an_agent_that_the_catalog_lacks_a_part_of() {
        let without_module = Catalog {
            modules: &[],
            ..AGENTS
        };
        let without_descriptions = Catalog {
            descriptions: &[],
            ..AGENTS
        };
        let without_agent_md = Entry {
            files: &REVIEWER.files[..1],
            ..REVIEWER
        };
        let without_instructions = Entry {
            files: &[File {
                path: "agent.md",
                text: "---\nname: \"reviewer\"\n---\n",
            }],
            ..REVIEWER
        };
        for (catalog, entry) in [
            (without_module, REVIEWER),
            (without_descriptions, REVIEWER),
            (AGENTS, without_agent_md),
            (AGENTS, without_instructions),
        ] {
            assert!(catalog.profile(&entry).is_none(), "{catalog:?}, {entry:?}");
        }
    }

    #[test]
    fn gives_no_profile_for_an_entry_that_is_not_an_agent() {
        for entry in ENTRIES.iter().filter(|entry| entry.kind != Kind::Agent) {
            assert!(CATALOG.profile(entry).is_none(), "{}", entry.name);
        }
    }

    #[test]
    fn serves_the_tools_of_an_agent_that_has_some() {
        let servers: Vec<Server> = AGENTS.servers().collect();
        assert_eq!(
            servers.iter().map(|server| server.name).collect::<Vec<_>>(),
            ["reviewer"]
        );
        assert_eq!(servers[0].version, "0.2.0");
        for tool in servers[0].tools {
            assert_eq!(
                (tool.call)(&Context::new("."), &Args::default()),
                Err(ToolError::new("the reviewer's tool")),
                "{}",
                tool.name
            );
        }
    }

    #[test]
    fn describes_each_error() {
        assert_eq!(Error::Unknown(99).to_string(), "no entry has the number 99");
        assert_eq!(
            Error::Retired(&FIXTURE_RETIRED[0]).to_string(),
            "number 2 belonged to the rule c, which was removed from the catalog"
        );
        assert_eq!(
            (Kind::Rule.to_string(), Kind::Skill.to_string()),
            ("rule".to_owned(), "skill".to_owned())
        );
    }

    #[test]
    fn names_every_kind_in_the_order_list_groups_them() {
        let names = ["rule", "skill", "agent", "mcp-server"];
        assert_eq!(Kind::ALL.map(Kind::name), names);
        assert_eq!(Kind::ALL.map(|kind| kind.to_string()), names);
        assert_eq!(Kind::ALL.map(Kind::is_module), [false, false, true, true]);
    }

    #[test]
    fn every_entry_has_its_main_file() {
        for entry in ENTRIES {
            let expected = match entry.kind {
                Kind::Rule => format!("{}.md", entry.name),
                Kind::Skill => "SKILL.md".to_owned(),
                Kind::Agent | Kind::McpServer => "README.md".to_owned(),
            };
            assert_eq!(
                entry.main_file().map(|file| file.path),
                Some(expected.as_str()),
                "{}",
                entry.name
            );
        }
    }

    #[test]
    fn finds_a_skills_main_file_among_its_other_files() {
        static FILES: &[File] = &[
            File {
                path: "1-setup.md",
                text: "setup",
            },
            File {
                path: "SKILL.md",
                text: "skill",
            },
            File {
                path: "scripts/run.sh",
                text: "run",
            },
        ];
        let skill = Entry {
            number: 3,
            kind: Kind::Skill,
            name: "next-task",
            summary: "Next",
            paths: &[],
            files: FILES,
        };
        assert_eq!(skill.main_file(), Some(&FILES[1]));
    }

    #[test]
    fn finds_a_module_s_readme_as_its_main_file() {
        static FILES: &[File] = &[
            File {
                path: "CHANGELOG.md",
                text: "changes",
            },
            File {
                path: "README.md",
                text: "readme",
            },
            File {
                path: "agent.md",
                text: "agent",
            },
        ];
        for kind in [Kind::Agent, Kind::McpServer] {
            let module = Entry {
                number: 4,
                kind,
                name: "reviewer",
                summary: "Reviews",
                paths: &[],
                files: FILES,
            };
            assert_eq!(module.main_file(), Some(&FILES[1]), "{kind}");
            let without = Entry {
                files: &FILES[..1],
                ..module
            };
            assert_eq!(without.main_file(), None, "{kind}");
        }
    }

    #[test]
    fn finds_no_main_file_when_the_index_lacks_it() {
        static OTHER: &[File] = &[File {
            path: "README.md",
            text: "readme",
        }];
        static NAMED_AFTER_ANOTHER: &[File] = &[File {
            path: "go.md",
            text: "go",
        }];
        assert_eq!(FIXTURE_ENTRIES[0].main_file(), None);
        let skill = Entry {
            files: OTHER,
            ..FIXTURE_ENTRIES[1]
        };
        assert_eq!(skill.main_file(), None);
        let rule = Entry {
            files: NAMED_AFTER_ANOTHER,
            ..FIXTURE_ENTRIES[0]
        };
        assert_eq!(rule.main_file(), None);
    }

    #[test]
    fn numbers_every_entry_and_retired_number_once_from_one() {
        let mut numbers: Vec<u32> = ENTRIES
            .iter()
            .map(|entry| entry.number)
            .chain(RETIRED.iter().map(|retired| retired.number))
            .collect();
        assert!(ENTRIES.is_sorted_by_key(|entry| entry.number));
        assert!(RETIRED.is_sorted_by_key(|retired| retired.number));
        numbers.sort_unstable();
        let expected: Vec<u32> = (1..).take(numbers.len()).collect();
        assert_eq!(numbers, expected);
    }

    #[test]
    fn keeps_the_numbers_of_the_first_entries() {
        // Numbers never change (ADR-0005), so these hold in every release.
        let first: Vec<(u32, Kind, &str)> = [1, 25, 26, 38]
            .into_iter()
            .map(|number| {
                let entry = find(number).unwrap();
                (entry.number, entry.kind, entry.name)
            })
            .collect();
        assert_eq!(
            first,
            [
                (1, Kind::Rule, "android"),
                (25, Kind::Rule, "writing"),
                (26, Kind::Skill, "add-roadmap-tasks"),
                (38, Kind::Skill, "sweep-code"),
            ]
        );
    }

    #[test]
    fn embeds_each_file_of_an_entry_as_the_catalog_holds_it() {
        let catalog = concat!(env!("CARGO_MANIFEST_DIR"), "/catalog");
        let root = format!("{catalog}/doctrina");
        for entry in ENTRIES {
            assert!(!entry.files.is_empty(), "{}", entry.name);
            assert!(
                !entry.summary.is_empty() && !entry.summary.contains('\n'),
                "{}",
                entry.name
            );
            for file in entry.files {
                let path = match entry.kind {
                    Kind::Rule => format!("{root}/rules/{}", file.path),
                    Kind::Skill => format!("{root}/skills/{}/{}", entry.name, file.path),
                    Kind::Agent => format!("{catalog}/agents/{}/{}", entry.name, file.path),
                    Kind::McpServer => {
                        format!("{catalog}/mcp-servers/{}/{}", entry.name, file.path)
                    }
                };
                assert_eq!(file.text, std::fs::read_to_string(&path).unwrap(), "{path}");
            }
        }
        let skill = find(33).unwrap();
        assert_eq!((skill.name, skill.files[0].path), ("next-task", "SKILL.md"));
        assert_eq!(
            DOCTRINA_LICENSE,
            std::fs::read_to_string(format!("{root}/LICENSE")).unwrap()
        );
        assert_eq!(
            format!("https://github.com/jabbott-iii/Doctrina {DOCTRINA_COMMIT}\n"),
            std::fs::read_to_string(format!("{root}/SOURCE")).unwrap()
        );
    }
}
