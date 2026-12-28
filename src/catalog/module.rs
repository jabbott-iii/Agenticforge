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

//! What an agent or MCP server module says about itself: the [`Module`] that each module's
//! `mod.rs` exports as `MODULE`, and the [`Version`] that heads its `CHANGELOG.md`
//! (`docs/subsystems/modules.md`; ADR-0007, agents and MCP servers are modules).

use std::fmt;

use super::{Agent, Kind};
use crate::mcp::{Server, Tool};

/// An agent or an MCP server that Agenticforge carries: one folder under `catalog/agents/` or
/// `catalog/mcp-servers/`, whose `mod.rs` exports this description as `MODULE`.
///
/// `cargo xtask catalog` numbers the module by its folder's name and compiles its `mod.rs` into
/// the binary; [`MODULES`](super::MODULES) lists every one. A test checks that `name` is the
/// folder's name, that `kind` matches the folder it is in, and that `version` heads its
/// `CHANGELOG.md`.
#[derive(Debug)]
pub struct Module {
    /// The module's name, which is its folder's name: 1 to 64 lowercase ASCII letters, digits,
    /// and `-`, with no `-` at either end and no two in a row.
    pub name: &'static str,
    /// Its version, as SemVer writes a release, such as `0.1.0`. A change to what it installs
    /// needs a higher one, and a section of that version in its `CHANGELOG.md`.
    pub version: &'static str,
    /// One sentence on one line that says what the module does, which `agenticforge list` shows.
    pub summary: &'static str,
    /// Whether it is an agent or an MCP server.
    pub kind: ModuleKind,
    /// The MCP tools it serves, in the order `tools/list` gives them. An agent with none has no
    /// server.
    pub tools: &'static [Tool],
}

/// Whether a module is an agent or an MCP server, with what an agent's files need besides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleKind {
    /// An agent: instructions in its `agent.md` that a client runs as an assistant of its own,
    /// with the module's tools, if it has any, for the clients and with the abilities given here.
    Agent(Agent),
    /// An MCP server, which serves the module's tools.
    McpServer,
}

impl ModuleKind {
    /// The catalog's kind for a module of this kind.
    #[must_use]
    pub const fn kind(self) -> Kind {
        match self {
            ModuleKind::Agent(_) => Kind::Agent,
            ModuleKind::McpServer => Kind::McpServer,
        }
    }
}

impl Module {
    /// The MCP server that serves the module's tools, under the module's name and version, which
    /// `agenticforge mcp <name>` runs. An MCP server module always has one, even before it has a
    /// tool; an agent has one only when it has tools.
    #[must_use]
    pub const fn server(&self) -> Option<Server> {
        match self.kind {
            ModuleKind::Agent(_) if self.tools.is_empty() => None,
            ModuleKind::Agent(_) | ModuleKind::McpServer => Some(Server {
                name: self.name,
                version: self.version,
                tools: self.tools,
            }),
        }
    }
}

/// A module's version: three numbers, as SemVer writes a release, with no pre-release or build
/// part. Versions compare by their major number, then their minor number, then their patch number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    /// The major number, which a change that breaks what users rely on raises.
    pub major: u64,
    /// The minor number, which a change that adds something raises.
    pub minor: u64,
    /// The patch number, which a fix raises.
    pub patch: u64,
}

impl Version {
    /// Reads a version written as SemVer writes a release: three numbers separated by `.`, each
    /// `0` or digits that don't start with `0`. Returns `None` for anything else, such as
    /// `1.0`, `01.0.0`, or `1.0.0-rc.1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use agenticforge::catalog::Version;
    ///
    /// let version = Version::parse("0.10.2");
    /// assert_eq!(version.map(|version| version.to_string()).as_deref(), Some("0.10.2"));
    /// assert!(Version::parse("0.9.9") < version);
    /// assert_eq!(Version::parse("1.0"), None);
    /// ```
    #[must_use]
    pub fn parse(text: &str) -> Option<Version> {
        let mut numbers = text.split('.').map(|number| {
            let digits = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
            let leading_zero = number.len() > 1 && number.starts_with('0');
            (digits && !leading_zero)
                .then(|| number.parse().ok())
                .flatten()
        });
        match (
            numbers.next(),
            numbers.next(),
            numbers.next(),
            numbers.next(),
        ) {
            (Some(Some(major)), Some(Some(minor)), Some(Some(patch)), None) => Some(Version {
                major,
                minor,
                patch,
            }),
            _ => None,
        }
    }

    /// The version of the newest section of `changelog`, the text of a module's `CHANGELOG.md`:
    /// the first line that starts with `## `, which must hold only the version. Returns `None`
    /// when there is no such line, or when it holds anything else.
    ///
    /// # Examples
    ///
    /// ```
    /// use agenticforge::catalog::Version;
    ///
    /// let changelog = "# Changelog\n\n## 0.2.0\n\n- Adds a tool.\n\n## 0.1.0\n\n- The first.\n";
    /// assert_eq!(Version::newest(changelog), Version::parse("0.2.0"));
    /// assert_eq!(Version::newest("# Changelog\n\n## Unreleased\n"), None);
    /// ```
    #[must_use]
    pub fn newest(changelog: &str) -> Option<Version> {
        changelog
            .lines()
            .find_map(|line| line.strip_prefix("## "))
            .and_then(Version::parse)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

// The scaffolds that `cargo xtask new` writes, compiled here as they are, so a template that
// doesn't build, or whose description is wrong, fails the library's tests. Their placeholders are
// in string literals and comments, so each template is Rust as it stands.
#[cfg(test)]
#[path = "../../xtask/templates/agent/mod.rs"]
mod agent_template;
#[cfg(test)]
#[path = "../../xtask/templates/mcp-server/mod.rs"]
mod mcp_server_template;

#[cfg(test)]
mod tests {
    use super::super::{Ability, Client, ENTRIES, File, MODULES, servers};
    use super::*;
    use crate::mcp::{Args, Context, ToolError};

    /// The fixture's one tool, which always fails with its own message, so a test can tell that
    /// a server calls the module's tool and not another.
    fn lookup(_: &Context, _: &Args) -> Result<String, ToolError> {
        Err(ToolError::new("the fixture's lookup"))
    }

    const TOOLS: &[Tool] = &[Tool {
        name: "lookup",
        description: "A tool",
        input_schema: r#"{"type": "object"}"#,
        call: lookup,
    }];

    const AGENT: ModuleKind = ModuleKind::Agent(Agent {
        clients: &[Client::ClaudeCode],
        abilities: &[Ability::Edit],
    });

    const fn module(kind: ModuleKind, tools: &'static [Tool]) -> Module {
        Module {
            name: "fixture",
            version: "1.2.3",
            summary: "A fixture",
            kind,
            tools,
        }
    }

    /// The name, version, and tool names of a server, which has no `PartialEq` of its own.
    fn described(
        server: Option<Server>,
    ) -> Option<(&'static str, &'static str, Vec<&'static str>)> {
        server.map(|server| {
            let tools = server.tools.iter().map(|tool| tool.name).collect();
            (server.name, server.version, tools)
        })
    }

    #[test]
    fn an_mcp_server_has_a_server_even_without_tools() {
        let expected = |tools| Some(("fixture", "1.2.3", tools));
        assert_eq!(
            described(module(ModuleKind::McpServer, &[]).server()),
            expected(vec![])
        );
        assert_eq!(
            described(module(ModuleKind::McpServer, TOOLS).server()),
            expected(vec!["lookup"])
        );
    }

    #[test]
    fn a_module_s_server_calls_the_module_s_own_tools() {
        let server = module(ModuleKind::McpServer, TOOLS).server().unwrap();
        assert_eq!(
            (server.tools[0].call)(&Context::new("."), &Args::default()),
            Err(ToolError::new("the fixture's lookup"))
        );
    }

    #[test]
    fn an_agent_has_a_server_only_with_tools() {
        assert_eq!(described(module(AGENT, &[]).server()), None);
        assert_eq!(
            described(module(AGENT, TOOLS).server()),
            Some(("fixture", "1.2.3", vec!["lookup"]))
        );
    }

    #[test]
    fn each_module_kind_is_a_kind_of_the_catalog() {
        assert_eq!(AGENT.kind(), Kind::Agent);
        assert_eq!(ModuleKind::McpServer.kind(), Kind::McpServer);
    }

    #[test]
    fn reads_a_version_of_three_numbers() {
        let version = |major, minor, patch| {
            Some(Version {
                major,
                minor,
                patch,
            })
        };
        assert_eq!(Version::parse("0.1.0"), version(0, 1, 0));
        assert_eq!(Version::parse("10.20.30"), version(10, 20, 30));
        let max = u64::MAX;
        assert_eq!(
            Version::parse(&format!("{max}.{max}.{max}")),
            version(max, max, max)
        );
        for text in [
            "",
            "1",
            "1.0",
            "1.0.0.0",
            "01.0.0",
            "1.00.0",
            "1.0.01",
            "1..0",
            ".1.0",
            "1.0.",
            "-1.0.0",
            "+1.0.0",
            "1.0.0-rc.1",
            "1.0.0+build",
            " 1.0.0",
            "1.0.0 ",
            "v1.0.0",
            "1.0.x",
            "١.0.0",
            "18446744073709551616.0.0",
        ] {
            assert_eq!(Version::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn compares_versions_by_major_then_minor_then_patch() {
        let parse = |text| Version::parse(text).unwrap();
        assert!(parse("0.1.0") < parse("0.1.1"));
        assert!(parse("0.1.9") < parse("0.2.0"));
        assert!(parse("0.9.9") < parse("1.0.0"));
        assert!(parse("1.2.10") > parse("1.2.9"));
        assert_eq!(parse("1.2.3"), parse("1.2.3"));
        assert_eq!(parse("1.20.3").to_string(), "1.20.3");
    }

    #[test]
    fn the_newest_version_heads_the_first_section() {
        let newest = |text| Version::newest(text).map(|version| version.to_string());
        assert_eq!(
            newest("# Changelog\n\n## 0.2.0\n\n- New.\n\n## 0.1.0\n").as_deref(),
            Some("0.2.0")
        );
        assert_eq!(newest("## 1.0.0").as_deref(), Some("1.0.0"));
        // A heading of another level isn't a section, and the first section must hold a version.
        assert_eq!(newest("### 0.3.0\n## 0.2.0\n").as_deref(), Some("0.2.0"));
        for text in [
            "",
            "# Changelog\n",
            "## Unreleased\n\n## 0.1.0\n",
            "## 0.1.0 (2026-12-09)\n",
            "##0.1.0\n",
            " ## 0.1.0\n",
            "## [0.1.0]\n",
        ] {
            assert_eq!(newest(text), None, "{text:?}");
        }
    }

    /// Each module's entry in the index: the entry of its kind with its name.
    fn entry_of(module: &Module) -> Option<&'static super::super::Entry> {
        ENTRIES
            .iter()
            .find(|entry| entry.kind == module.kind.kind() && entry.name == module.name)
    }

    /// The text of the file at `path` in `files`.
    fn text_of(files: &[File], path: &str) -> Option<&'static str> {
        files
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.text)
    }

    #[test]
    fn every_module_is_the_entry_of_its_folder_and_its_version_heads_its_changelog() {
        let numbers: Vec<u32> = MODULES
            .iter()
            .map(|module| {
                let entry = entry_of(module)
                    .unwrap_or_else(|| panic!("{} has no entry of its kind", module.name));
                assert_eq!(entry.summary, module.summary, "{}", module.name);
                let changelog = text_of(entry.files, "CHANGELOG.md").unwrap();
                assert!(Version::parse(module.version).is_some(), "{}", module.name);
                assert_eq!(
                    Version::newest(changelog),
                    Version::parse(module.version),
                    "{}",
                    module.name
                );
                entry.number
            })
            .collect();
        assert!(numbers.is_sorted(), "{numbers:?}");
        let modules = ENTRIES
            .iter()
            .filter(|entry| matches!(entry.kind, Kind::Agent | Kind::McpServer));
        assert_eq!(modules.count(), MODULES.len());
    }

    #[test]
    fn every_module_s_server_passes_its_check_and_has_its_own_name() {
        let servers: Vec<Server> = servers().collect();
        for (index, server) in servers.iter().enumerate() {
            assert_eq!(server.check(), Ok(()), "{}", server.name);
            assert!(
                servers
                    .iter()
                    .take(index)
                    .all(|other| other.name != server.name),
                "two servers are named {:?}",
                server.name
            );
        }
    }

    #[test]
    fn the_scaffolds_describe_a_first_version_of_their_kind() {
        let scaffolds = [
            (
                &agent_template::MODULE,
                include_str!("../../xtask/templates/agent/CHANGELOG.md"),
                ModuleKind::Agent(Agent {
                    clients: &[
                        Client::ClaudeCode,
                        Client::Cursor,
                        Client::Antigravity,
                        Client::Copilot,
                    ],
                    abilities: &[],
                }),
                None,
            ),
            (
                &mcp_server_template::MODULE,
                include_str!("../../xtask/templates/mcp-server/CHANGELOG.md"),
                ModuleKind::McpServer,
                Some(("{{name}}", "0.1.0", vec![])),
            ),
        ];
        for (module, changelog, kind, server) in scaffolds {
            assert_eq!(
                (module.name, module.version, module.kind),
                ("{{name}}", "0.1.0", kind)
            );
            assert_eq!(Version::newest(changelog), Version::parse(module.version));
            assert_eq!(described(module.server()), server);
            assert!(
                module
                    .server()
                    .is_none_or(|server| server.check() == Ok(()))
            );
        }
    }
}
