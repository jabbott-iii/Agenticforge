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

//! The tests of client detection and the layout of each kind of entry and the block.

use std::error::Error as _;

use super::*;
use crate::catalog::fixture::{AGENTS as AGENT_CATALOG, REVIEWER, WRITER};
use crate::catalog::{Ability, CATALOG, ENTRIES, File, Module, ModuleKind};
use crate::temp_project::TempProject;

static RUST_FILES: &[File] = &[File {
    path: "rust.md",
    text: "---\npaths:\n  - \"**/*.rs\"\n---\n\n# Rust\n",
}];

static SKILL_FILES: &[File] = &[
    File {
        path: "SKILL.md",
        text: "---\nname: next-task\n---\n\n# Next task\n",
    },
    File {
        path: "references/steps.md",
        text: "Steps.\n",
    },
];

const RUST: Entry = Entry {
    number: 19,
    kind: Kind::Rule,
    name: "rust",
    summary: "Rust",
    paths: &["**/*.rs"],
    files: RUST_FILES,
};

const NEXT_TASK: Entry = Entry {
    number: 33,
    kind: Kind::Skill,
    name: "next-task",
    summary: "Next",
    paths: &[],
    files: SKILL_FILES,
};

/// Makes `marker` in `project`: a folder when its last part has no extension, such as `.codex`,
/// and otherwise an empty file.
fn make_marker(project: &TempProject, marker: &str) {
    let name = marker.rsplit('/').next().unwrap_or(marker);
    if name.trim_start_matches('.').contains('.') {
        project.write(marker, "");
    } else {
        project.folder(marker);
    }
}

fn detected(project: &TempProject) -> BTreeSet<Client> {
    detect(&Project::new(project.root())).unwrap()
}

/// Each change in `plan` as its kind and path.
fn changes(plan: &Plan) -> Vec<String> {
    plan.changes
        .iter()
        .map(|change| match change {
            Change::CreateFile { path, .. } => format!("create {path}"),
            Change::ReplaceFile { path, .. } => format!("replace {path}"),
            Change::UpdateBlock { path, .. } => format!("block {path}"),
            Change::RemoveFile { path, .. } => format!("remove {path}"),
            Change::EditConfig { path, .. } => format!("edit {path}"),
        })
        .collect()
}

/// The changes that install [`RUST`] and [`NEXT_TASK`] for a project that doesn't use Claude
/// Code: the standard layout alone.
const STANDARD: [&str; 4] = [
    "create .claude/rules/rust.md",
    "create .agents/skills/next-task/SKILL.md",
    "create .agents/skills/next-task/references/steps.md",
    "block AGENTS.md",
];

#[test]
fn names_every_client_as_client_takes_it() {
    assert_eq!(
        Client::ALL.map(Client::name),
        ["claude-code", "codex", "cursor", "antigravity", "copilot"]
    );
    assert_eq!(Client::Antigravity.to_string(), "antigravity");
}

#[test]
fn no_marker_is_a_path_that_agenticforge_writes() {
    // The folder of a bridge can be its client's own marker, as `.github/agents` is Copilot's,
    // since a bridge is written only in a project that uses the client.
    let written = [RULES, SKILLS, CLAUDE_SKILLS, AGENTS, AGENTS_MD, MCP_JSON];
    for client in Client::ALL {
        for marker in client.markers() {
            let path = RelPath::fixed(marker).unwrap();
            for folder in written {
                let lower = marker.to_ascii_lowercase();
                assert!(
                    lower != folder.to_ascii_lowercase()
                        && !lower.starts_with(&format!("{}/", folder.to_ascii_lowercase()))
                        && !folder
                            .to_ascii_lowercase()
                            .starts_with(&format!("{lower}/")),
                    "{client}: {path} overlaps {folder}"
                );
            }
        }
    }
}

#[test]
fn detects_each_client_by_each_of_its_markers() {
    for client in Client::ALL {
        for marker in client.markers() {
            let project = TempProject::new();
            make_marker(&project, marker);
            assert_eq!(detected(&project), BTreeSet::from([client]), "{marker}");
        }
    }
}

#[test]
fn detects_every_client_a_project_uses() {
    let project = TempProject::new();
    for client in Client::ALL {
        make_marker(&project, client.markers()[0]);
    }
    assert_eq!(detected(&project), BTreeSet::from(Client::ALL));
}

#[test]
fn detects_no_client_from_the_files_agenticforge_writes() {
    let project = TempProject::new();
    assert_eq!(detected(&project), BTreeSet::new());
    // Even with every bridge planned, a project that had no marker still has none, so a later
    // `add` plans the same files.
    let plan = plan(&CATALOG, &[&RUST, &NEXT_TASK], &BTreeSet::from(Client::ALL)).unwrap();
    Project::new(project.root()).apply(&plan).unwrap();
    assert_eq!(detected(&project), BTreeSet::new());
}

#[test]
fn detects_no_client_from_a_marker_in_another_case_or_a_parent_folder_alone() {
    let project = TempProject::new();
    project.write("claude.md", "");
    project.write("Gemini.md", "");
    project.folder(".github/workflows");
    project.write(".claude/rules/rust.md", "");
    assert_eq!(detected(&project), BTreeSet::new());
}

#[test]
fn detects_no_client_from_gemini_cli_s_settings() {
    let project = TempProject::new();
    project.write(".gemini/settings.json", "{}");
    assert_eq!(detected(&project), BTreeSet::new());
}

#[test]
fn plans_exactly_the_layout_for_a_project_with_each_client_s_markers_and_with_none() {
    let mut cases: Vec<(Option<Client>, Vec<&str>)> = vec![(None, STANDARD.to_vec())];
    for client in Client::ALL {
        let expected = match client {
            Client::ClaudeCode => vec![
                "create .claude/rules/rust.md",
                "create .agents/skills/next-task/SKILL.md",
                "create .agents/skills/next-task/references/steps.md",
                "create .claude/skills/next-task/SKILL.md",
                "create .claude/skills/next-task/references/steps.md",
                "block AGENTS.md",
            ],
            Client::Codex | Client::Cursor | Client::Antigravity | Client::Copilot => {
                STANDARD.to_vec()
            }
        };
        cases.push((Some(client), expected));
    }
    for (client, expected) in cases {
        let project = TempProject::new();
        for marker in client.map_or(&[][..], Client::markers) {
            make_marker(&project, marker);
        }
        let clients = detected(&project);
        assert_eq!(clients, client.into_iter().collect(), "{client:?}");
        let plan = plan(&CATALOG, &[&RUST, &NEXT_TASK], &clients).unwrap();
        assert_eq!(changes(&plan), expected, "{client:?}");
    }
}

#[test]
fn plans_each_file_s_text_and_the_block_of_every_entry() {
    let plan = plan(
        &CATALOG,
        &[&NEXT_TASK, &RUST],
        &BTreeSet::from([Client::ClaudeCode]),
    )
    .unwrap();
    let texts: Vec<(&str, &str)> = plan
        .changes
        .iter()
        .map(|change| match change {
            Change::CreateFile { path, content } => (path.as_str(), content.as_str()),
            Change::UpdateBlock { path, block } => (path.as_str(), block.as_str()),
            Change::ReplaceFile { path, .. } => (path.as_str(), "a replacement"),
            Change::RemoveFile { path, .. } => (path.as_str(), "a removal"),
            Change::EditConfig { path, .. } => (path.as_str(), "an edit"),
        })
        .collect();
    let block = block(&[&RUST, &NEXT_TASK]);
    assert_eq!(
        texts,
        [
            (".claude/rules/rust.md", RUST_FILES[0].text),
            (".agents/skills/next-task/SKILL.md", SKILL_FILES[0].text),
            (
                ".agents/skills/next-task/references/steps.md",
                SKILL_FILES[1].text
            ),
            (".claude/skills/next-task/SKILL.md", SKILL_FILES[0].text),
            (
                ".claude/skills/next-task/references/steps.md",
                SKILL_FILES[1].text
            ),
            ("AGENTS.md", block.as_str()),
        ]
    );
}

#[test]
fn plans_each_entry_once() {
    let twice = plan(&CATALOG, &[&RUST, &RUST, &NEXT_TASK], &BTreeSet::new()).unwrap();
    assert_eq!(changes(&twice), STANDARD);
}

#[test]
fn plans_no_file_for_an_mcp_server() {
    for clients in [BTreeSet::new(), Client::ALL.into_iter().collect()] {
        assert_eq!(files(&CATALOG, &DOCS, &clients).unwrap(), vec![]);
    }
}

/// The path of each file of `entry`, an entry of `catalog`, for a project that uses `clients`.
fn paths(catalog: &Catalog, entry: &Entry, clients: &BTreeSet<Client>) -> Vec<String> {
    files(catalog, entry, clients)
        .unwrap()
        .into_iter()
        .map(|(path, _)| path.to_string())
        .collect()
}

/// The file of the agent `name` for each client that has one of its own.
fn agent_paths(name: &str) -> [(Client, String); 4] {
    [
        (Client::ClaudeCode, format!(".claude/agents/{name}.md")),
        (Client::Codex, format!(".codex/agents/{name}.toml")),
        (Client::Antigravity, format!(".agents/agents/{name}.md")),
        (Client::Copilot, format!(".github/agents/{name}.agent.md")),
    ]
}

#[test]
fn an_agent_has_a_file_for_each_client_that_the_project_uses_and_its_module_lists() {
    // `writer` is for every client, and `reviewer` for every client but Codex. The file in the
    // standard layout, Claude Code's, is in every project.
    for (agent, listed) in [
        (&WRITER, Client::ALL.to_vec()),
        (
            &REVIEWER,
            vec![
                Client::ClaudeCode,
                Client::Cursor,
                Client::Antigravity,
                Client::Copilot,
            ],
        ),
    ] {
        let mut projects = vec![BTreeSet::new(), BTreeSet::from(Client::ALL)];
        projects.extend(Client::ALL.map(|client| BTreeSet::from([client])));
        for used in projects {
            let expected: Vec<String> = agent_paths(agent.name)
                .into_iter()
                .filter(|(client, _)| {
                    listed.contains(client)
                        && (*client == Client::ClaudeCode || used.contains(client))
                })
                .map(|(_, path)| path)
                .collect();
            assert_eq!(
                paths(&AGENT_CATALOG, agent, &used),
                expected,
                "{} for {used:?}",
                agent.name
            );
        }
    }
}

/// The fixture's catalog with [`REVIEWER`] only, for `clients` and with `tools` of its own.
fn reviewer_for(clients: &[Client], tools: &'static [crate::mcp::Tool]) -> Catalog {
    let agent = Agent {
        clients: clients.to_vec().leak(),
        abilities: &[],
    };
    let module = Module {
        name: REVIEWER.name,
        version: "0.2.0",
        summary: REVIEWER.summary,
        kind: ModuleKind::Agent(agent),
        tools,
    };
    Catalog {
        modules: vec![module].leak(),
        ..AGENT_CATALOG
    }
}

#[test]
fn an_agent_has_no_file_for_a_client_its_module_does_not_list() {
    let used = BTreeSet::from(Client::ALL);
    for (client, path) in agent_paths("reviewer") {
        let catalog = reviewer_for(&[client], &[]);
        assert_eq!(paths(&catalog, &REVIEWER, &used), [path], "{client}");
    }
    // Cursor reads Claude Code's file, so it has none of its own.
    let cursor = reviewer_for(&[Client::Cursor], &[]);
    assert_eq!(paths(&cursor, &REVIEWER, &used), [] as [String; 0]);
}

#[test]
fn plans_an_agent_s_files_before_the_block_that_lists_it() {
    let plan = plan(
        &AGENT_CATALOG,
        &[&WRITER, &REVIEWER],
        &BTreeSet::from([Client::Copilot]),
    )
    .unwrap();
    assert_eq!(
        changes(&plan),
        [
            "create .claude/agents/reviewer.md",
            "create .github/agents/reviewer.agent.md",
            "create .claude/agents/writer.md",
            "create .github/agents/writer.agent.md",
            "block AGENTS.md",
        ]
    );
}

#[test]
fn refuses_an_agent_that_the_catalog_has_no_profile_for() {
    // The binary's own catalog has neither of the fixture's agents.
    for clients in [BTreeSet::new(), BTreeSet::from(Client::ALL)] {
        let error = files(&CATALOG, &REVIEWER, &clients).unwrap_err();
        assert!(matches!(error, Error::Agent("reviewer")), "{error:?}");
        let error = server_entries(&CATALOG, &REVIEWER, &clients).unwrap_err();
        assert!(matches!(error, Error::Agent("reviewer")), "{error:?}");
    }
}

/// The most characters of instructions that Copilot takes (COPILOT-AGENTS in `docs/specs.md`).
const COPILOT_INSTRUCTIONS: usize = 30_000;

/// The first reason that `profile` is wrong for one of the clients its module lists, if any.
fn problem(profile: &Profile) -> Option<&'static str> {
    let agent = profile.agent;
    let edits = agent.may(Ability::Edit);
    if !agent.clients.contains(&Client::ClaudeCode) {
        return Some("Claude Code isn't listed, and the standard file is Claude Code's");
    }
    agent.clients.iter().find_map(|client| match client {
        Client::Codex if !edits => Some("Codex can't take away the tool that edits files"),
        Client::Cursor if edits != agent.may(Ability::Run) => {
            Some("Cursor can't take away only edits or only commands")
        }
        Client::Copilot if profile.instructions.chars().count() > COPILOT_INSTRUCTIONS => {
            Some("Copilot takes at most 30,000 characters of instructions")
        }
        Client::ClaudeCode
        | Client::Codex
        | Client::Cursor
        | Client::Antigravity
        | Client::Copilot => None,
    })
}

#[test]
fn every_agent_is_only_for_clients_that_can_hold_it_to_what_it_may_do() {
    for entry in ENTRIES.iter().filter(|entry| entry.kind == Kind::Agent) {
        let profile = CATALOG
            .profile(entry)
            .unwrap_or_else(|| panic!("the catalog lacks a part of {}", entry.name));
        assert_eq!(problem(&profile), None, "{}", entry.name);
    }
    for entry in [REVIEWER, WRITER] {
        assert_eq!(problem(&AGENT_CATALOG.profile(&entry).unwrap()), None);
    }
}

#[test]
fn the_check_of_an_agent_s_clients_names_each_one_that_can_not_hold_it() {
    use Ability::{Edit, Run, Web};
    const NO_CLAUDE: &str = "Claude Code isn't listed, and the standard file is Claude Code's";
    const CODEX: &str = "Codex can't take away the tool that edits files";
    const CURSOR: &str = "Cursor can't take away only edits or only commands";
    let checked = |client, abilities, instructions| {
        problem(&Profile {
            agent: Agent {
                clients: match client {
                    Client::ClaudeCode => &[Client::ClaudeCode],
                    Client::Codex => &[Client::ClaudeCode, Client::Codex],
                    Client::Cursor => &[Client::ClaudeCode, Client::Cursor],
                    Client::Antigravity => &[Client::ClaudeCode, Client::Antigravity],
                    Client::Copilot => &[Client::Copilot, Client::ClaudeCode],
                },
                abilities,
            },
            instructions,
            ..AGENT_CATALOG.profile(&REVIEWER).unwrap()
        })
    };
    let each: [(&'static [Ability], Option<&str>, Option<&str>); 8] = [
        (&[], Some(CODEX), None),
        (&[Web], Some(CODEX), None),
        (&[Run], Some(CODEX), Some(CURSOR)),
        (&[Run, Web], Some(CODEX), Some(CURSOR)),
        (&[Edit], None, Some(CURSOR)),
        (&[Edit, Web], None, Some(CURSOR)),
        (&[Edit, Run], None, None),
        (&[Edit, Run, Web], None, None),
    ];
    for (abilities, codex, cursor) in each {
        assert_eq!(
            checked(Client::Codex, abilities, ""),
            codex,
            "{abilities:?}"
        );
        assert_eq!(
            checked(Client::Cursor, abilities, ""),
            cursor,
            "{abilities:?}"
        );
        for client in [Client::ClaudeCode, Client::Antigravity, Client::Copilot] {
            assert_eq!(checked(client, abilities, ""), None, "{abilities:?}");
        }
    }
    // The limit counts characters, not bytes: `é` is one, of two bytes.
    let (most, over) = ("é".repeat(30_000).leak(), "é".repeat(30_001).leak());
    assert_eq!(checked(Client::Copilot, &[], most), None);
    assert_eq!(
        checked(Client::Copilot, &[], over),
        Some("Copilot takes at most 30,000 characters of instructions")
    );
    assert_eq!(checked(Client::Antigravity, &[], over), None);
    let elsewhere = reviewer_for(&[Client::Copilot], &[]).profile(&REVIEWER);
    assert_eq!(problem(&elsewhere.unwrap()), Some(NO_CLAUDE));
}

#[test]
fn plans_only_the_block_for_no_entries() {
    let plan = plan(&CATALOG, &[], &BTreeSet::from(Client::ALL)).unwrap();
    assert_eq!(changes(&plan), ["block AGENTS.md"]);
}

#[test]
fn refuses_an_entry_whose_name_or_file_cannot_be_a_path() {
    static SPACED: &[File] = &[File {
        path: "a b.md",
        text: "",
    }];
    let badly_named = Entry {
        name: "Next",
        ..NEXT_TASK
    };
    let spaced = Entry {
        files: SPACED,
        ..RUST
    };
    for (entry, name, part) in [(&badly_named, "Next", "Next"), (&spaced, "rust", "a b.md")] {
        let error = plan(&CATALOG, &[entry], &BTreeSet::new()).unwrap_err();
        assert!(
            matches!(&error, Error::Path { name: found, source }
                if *found == name && source.part() == part),
            "{error:?}"
        );
    }
}

#[test]
fn makes_each_of_its_own_paths_and_names_one_it_can_not_make() {
    let own = [
        RULES,
        SKILLS,
        CLAUDE_SKILLS,
        AGENTS,
        COPILOT_AGENTS,
        ANTIGRAVITY_AGENTS,
        CODEX_AGENTS,
        AGENTS_MD,
        MCP_JSON,
        CODEX_CONFIG,
        CURSOR_MCP,
        ANTIGRAVITY_MCP,
    ];
    for path in own.into_iter().chain(
        Client::ALL
            .iter()
            .flat_map(|client| client.markers().iter().copied()),
    ) {
        assert_eq!(fixed(path).unwrap().as_str(), path);
    }
    let error = fixed(".claude/a b").unwrap_err();
    assert!(
        matches!(&error, Error::Path { name: ".claude/a b", source } if source.part() == "a b"),
        "{error:?}"
    );
}

#[test]
fn installs_every_catalog_entry_for_every_client() {
    let project = TempProject::new();
    make_marker(&project, "CLAUDE.md");
    let entries: Vec<&Entry> = ENTRIES.iter().collect();
    let clients = detected(&project);
    let plan = plan(&CATALOG, &entries, &clients).unwrap();
    let skills = ENTRIES.iter().filter(|entry| entry.kind == Kind::Skill);
    let rules = ENTRIES
        .iter()
        .filter(|entry| entry.kind == Kind::Rule)
        .count();
    let skill_files: usize = skills.map(|skill| skill.files.len()).sum();
    // The project uses Claude Code only, so each agent has one file.
    let agents: Vec<&Entry> = ENTRIES
        .iter()
        .filter(|entry| entry.kind == Kind::Agent)
        .collect();
    assert_eq!(
        plan.changes.len(),
        rules + 2 * skill_files + agents.len() + 1
    );
    Project::new(project.root()).apply(&plan).unwrap();
    for entry in ENTRIES {
        for file in entry.files {
            let paths = match entry.kind {
                Kind::Rule => vec![format!(".claude/rules/{}", file.path)],
                Kind::Skill => vec![
                    format!(".agents/skills/{}/{}", entry.name, file.path),
                    format!(".claude/skills/{}/{}", entry.name, file.path),
                ],
                Kind::Agent | Kind::McpServer => vec![],
            };
            for path in paths {
                assert_eq!(
                    std::fs::read_to_string(project.path(&path)).unwrap(),
                    file.text,
                    "{path}"
                );
            }
        }
    }
    for agent in agents {
        assert!(
            project
                .path(&format!(".claude/agents/{}.md", agent.name))
                .is_file(),
            "{}",
            agent.name
        );
    }
    let agents = std::fs::read_to_string(project.path("AGENTS.md")).unwrap();
    assert_eq!(
        agents,
        format!(
            "<!-- agenticforge:begin -->\n{}<!-- agenticforge:end -->\n",
            block(&entries)
        )
    );
    let rust = crate::catalog::find(19).unwrap();
    assert_eq!(rust.name, "rust");
    assert!(agents.contains("| `rust` | `.claude/rules/rust.md` | `**/*.rs`, "));
}

#[cfg(unix)]
#[test]
fn reports_a_project_it_can_not_read() {
    // The project is a folder in the temporary one, so its mode can be restored.
    let temporary = TempProject::new();
    temporary.folder("p");
    temporary.set_mode("p", 0o311);
    let result = detect(&Project::new(temporary.path("p")));
    temporary.set_mode("p", 0o755);
    let error = result.unwrap_err();
    assert!(
        matches!(&error, Error::Project(install::Error::Io { path, .. }) if path == "."),
        "{error:?}"
    );
}

#[test]
fn errors_say_what_failed_and_keep_the_cause() {
    let path = Error::Path {
        name: "Next",
        source: RelPath::fixed(".claude/skills")
            .unwrap()
            .join_name("Next", "")
            .unwrap_err(),
    };
    assert_eq!(
        path.to_string(),
        "couldn't make a path in the project for Next"
    );
    assert_eq!(
        path.source().unwrap().to_string(),
        "the path part \"Next\" holds 'N', which a path part may not hold"
    );
    let project = Error::Project(install::Error::NotAFolder(
        RelPath::fixed(".github").unwrap(),
    ));
    assert_eq!(
        project.to_string(),
        "couldn't look for the clients' files in the project"
    );
    assert_eq!(
        project.source().unwrap().to_string(),
        "\".github\" isn't a folder"
    );
    let key = Error::Key("a.b");
    assert_eq!(
        key.to_string(),
        "couldn't make a key in a client's configuration file for a.b"
    );
    assert!(key.source().is_none());
    let agent = Error::Agent("reviewer");
    assert_eq!(
        agent.to_string(),
        "the catalog lacks the module, the description, or the instructions of the agent reviewer"
    );
    assert!(agent.source().is_none());
}

const DOCS: Entry = Entry {
    number: 41,
    kind: Kind::McpServer,
    name: "docs",
    summary: "Docs",
    paths: &[],
    files: &[],
};

/// The entry of `docs` in the file at `path`, under `table`, with `fields`.
fn docs_entry(path: &'static str, table: &str, fields: Vec<(&'static str, Field)>) -> ServerEntry {
    ServerEntry {
        path: RelPath::fixed(path).unwrap(),
        key: ConfigKey::new(&[table, "docs"]).unwrap(),
        fields: Fields::new(fields),
    }
}

/// The fields of an entry that runs `agenticforge` with `args`.
fn runs(args: &[&str]) -> Vec<(&'static str, Field)> {
    vec![
        ("command", Field::Text("agenticforge".to_owned())),
        (
            "args",
            Field::List(args.iter().map(|&arg| arg.to_owned()).collect()),
        ),
    ]
}

#[test]
fn an_mcp_server_has_an_entry_in_mcp_json_and_in_the_file_of_each_client_that_has_one() {
    let mut cursor = vec![("type", Field::Text("stdio".to_owned()))];
    cursor.extend(runs(&["mcp", "docs", "--root", "${workspaceFolder}"]));
    assert_eq!(
        server_entries(&CATALOG, &DOCS, &BTreeSet::from(Client::ALL)).unwrap(),
        [
            docs_entry(".mcp.json", "mcpServers", runs(&["mcp", "docs"])),
            docs_entry(".codex/config.toml", "mcp_servers", runs(&["mcp", "docs"])),
            docs_entry(".cursor/mcp.json", "mcpServers", cursor),
            docs_entry(
                ".agents/mcp_config.json",
                "mcpServers",
                runs(&["mcp", "docs"])
            ),
        ]
    );
}

#[test]
fn an_mcp_server_has_only_its_entry_in_mcp_json_for_claude_code_copilot_or_no_client() {
    let only = [docs_entry(
        ".mcp.json",
        "mcpServers",
        runs(&["mcp", "docs"]),
    )];
    for clients in [
        BTreeSet::new(),
        BTreeSet::from([Client::ClaudeCode]),
        BTreeSet::from([Client::Copilot]),
    ] {
        assert_eq!(
            server_entries(&CATALOG, &DOCS, &clients).unwrap(),
            only,
            "{clients:?}"
        );
    }
}

/// The entry of the fixture's `reviewer` in the file of each client that has one, for a project
/// that uses every client. Copilot reads Claude Code's.
fn reviewer_entries() -> [(Client, ServerEntry); 4] {
    let args = ["mcp", "reviewer"];
    let entry = |path: &'static str, table, fields| ServerEntry {
        key: ConfigKey::new(&[table, "reviewer"]).unwrap(),
        ..docs_entry(path, table, fields)
    };
    let mut cursor = vec![("type", Field::Text("stdio".to_owned()))];
    cursor.extend(runs(&["mcp", "reviewer", "--root", "${workspaceFolder}"]));
    [
        (
            Client::ClaudeCode,
            entry(".mcp.json", "mcpServers", runs(&args)),
        ),
        (
            Client::Codex,
            entry(".codex/config.toml", "mcp_servers", runs(&args)),
        ),
        (
            Client::Cursor,
            entry(".cursor/mcp.json", "mcpServers", cursor),
        ),
        (
            Client::Antigravity,
            entry(".agents/mcp_config.json", "mcpServers", runs(&args)),
        ),
    ]
}

#[test]
fn an_agent_with_tools_has_a_server_entry_for_each_client_the_project_uses_and_its_module_lists() {
    let mut projects = vec![BTreeSet::new(), BTreeSet::from(Client::ALL)];
    projects.extend(Client::ALL.map(|client| BTreeSet::from([client])));
    for used in projects {
        // `reviewer` is for every client but Codex, and `.mcp.json` is in every project.
        let expected: Vec<ServerEntry> = reviewer_entries()
            .into_iter()
            .filter(|(client, _)| {
                *client == Client::ClaudeCode || (*client != Client::Codex && used.contains(client))
            })
            .map(|(_, entry)| entry)
            .collect();
        assert_eq!(
            server_entries(&AGENT_CATALOG, &REVIEWER, &used).unwrap(),
            expected,
            "{used:?}"
        );
    }
}

#[test]
fn an_agent_has_no_server_entry_for_a_client_its_module_does_not_list() {
    let used = BTreeSet::from(Client::ALL);
    let tools = AGENT_CATALOG.profile(&REVIEWER).unwrap().tools;
    let [claude_code, codex, cursor, antigravity] = reviewer_entries().map(|(_, entry)| entry);
    for (client, expected) in [
        (Client::ClaudeCode, claude_code.clone()),
        (Client::Copilot, claude_code),
        (Client::Codex, codex),
        (Client::Cursor, cursor),
        (Client::Antigravity, antigravity),
    ] {
        let catalog = reviewer_for(&[client], tools);
        assert_eq!(
            server_entries(&catalog, &REVIEWER, &used).unwrap(),
            [expected],
            "{client}"
        );
    }
}

#[test]
fn a_rule_a_skill_and_an_agent_without_tools_have_no_server_entries() {
    let clients = BTreeSet::from(Client::ALL);
    for entry in [RUST, NEXT_TASK, WRITER] {
        assert_eq!(
            server_entries(&AGENT_CATALOG, &entry, &clients).unwrap(),
            [],
            "{}",
            entry.name
        );
    }
}

#[test]
fn an_mcp_server_whose_name_can_not_be_a_key_is_refused() {
    let entry = Entry {
        name: "docs.v2",
        ..DOCS
    };
    let error = server_entries(&CATALOG, &entry, &BTreeSet::new()).unwrap_err();
    assert!(matches!(error, Error::Key("docs.v2")), "{error:?}");
}
