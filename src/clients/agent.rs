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

//! The file that gives a client an agent, written from the agent's [`Profile`] ("Rendering an
//! agent" in the design).
//!
//! The clients agree on what an agent is, a name, a description, and instructions, but not on how
//! a file says what it may do. Each has its own names for the tools, and its own fields, so each
//! has a function here. The names and fields are the ones that CC-AGENT, CODEX-SUBAGENTS,
//! CURSOR-AGENTS, ANTIGRAVITY-AGENTS, and COPILOT-AGENTS in `docs/specs.md` give.

use std::fmt::Write as _;

use super::{AGENTS, ANTIGRAVITY_AGENTS, CODEX_AGENTS, COMMAND, COPILOT_AGENTS, Error, named};
use crate::catalog::{Ability, Agent, Client, Profile};
use crate::install::RelPath;

/// Returns the file that gives `client` the agent `profile`: its path in the project, and its text.
/// Returns `None` for Cursor, which reads Claude Code's.
pub(super) fn file(profile: &Profile, client: Client) -> Result<Option<(RelPath, String)>, Error> {
    let (folder, suffix, text) = match client {
        Client::ClaudeCode => (AGENTS, ".md", claude_code(profile)),
        Client::Codex => (CODEX_AGENTS, ".toml", codex(profile)),
        Client::Cursor => return Ok(None),
        Client::Antigravity => (ANTIGRAVITY_AGENTS, ".md", antigravity(profile)),
        Client::Copilot => (COPILOT_AGENTS, ".agent.md", copilot(profile)),
    };
    Ok(Some((named(folder, profile.name, suffix)?, text)))
}

/// A client's own names for the tools an agent may use.
struct Names {
    /// The tools that read and search files, which every agent has.
    read: &'static [&'static str],
    /// The tools for [`Ability::Edit`].
    edit: &'static [&'static str],
    /// The tools for [`Ability::Run`].
    run: &'static [&'static str],
    /// The tools for [`Ability::Web`].
    web: &'static [&'static str],
}

/// Claude Code's names. It leaves out a tool it doesn't have where it runs: `PowerShell` where
/// PowerShell isn't set up, and `Grep` and `Glob` on Linux and macOS for an agent with `Bash`,
/// which searches with commands instead.
const CLAUDE_CODE: Names = Names {
    read: &["Read", "Grep", "Glob"],
    edit: &["Edit", "Write", "NotebookEdit"],
    run: &["Bash", "PowerShell"],
    web: &["WebFetch", "WebSearch"],
};

/// Copilot's names, each for a group of tools.
const COPILOT: Names = Names {
    read: &["read", "search"],
    edit: &["edit"],
    run: &["execute"],
    web: &["web"],
};

/// Antigravity's names. A name it doesn't know can stop the agent from answering, so each one was
/// checked in it. It has no tool that searches or lists files for an agent that can't run commands:
/// that agent opens each file by its path.
const ANTIGRAVITY: Names = Names {
    read: &["read_file"],
    edit: &["edit_file", "write_file"],
    run: &["run_command", "manage_task"],
    web: &["search_web"],
};

impl Names {
    /// The names of the tools `agent` may use, without those of its own.
    fn of(&self, agent: &Agent) -> Vec<String> {
        let given = Ability::ALL
            .into_iter()
            .filter(|&ability| agent.may(ability))
            .flat_map(|ability| match ability {
                Ability::Edit => self.edit,
                Ability::Run => self.run,
                Ability::Web => self.web,
            });
        self.read
            .iter()
            .chain(given)
            .map(|&name| name.to_owned())
            .collect()
    }
}

/// The file for Claude Code, whose `tools` lists every tool the agent may use. Cursor and Visual
/// Studio Code read it too, so the names are separated by commas, the only form that Visual Studio
/// Code documents for this file.
fn claude_code(profile: &Profile) -> String {
    let mut tools = CLAUDE_CODE.of(&profile.agent);
    let own = profile.tools.iter();
    tools.extend(own.map(|tool| format!("mcp__{}__{}", profile.name, tool.name)));
    let mut fields = vec![("tools", tools.join(", "))];
    // Cursor's one limit, which Claude Code ignores: no edits, and no command that changes
    // anything. So it fits only an agent that may do neither.
    if !profile.agent.may(Ability::Edit) && !profile.agent.may(Ability::Run) {
        fields.push(("readonly", "true".to_owned()));
    }
    markdown(profile, &fields)
}

/// The file for GitHub Copilot, whose `tools` lists every tool the agent may use. Without
/// `strict-tools-list`, Copilot's CLI may add its default tools to the list.
fn copilot(profile: &Profile) -> String {
    let mut tools = COPILOT.of(&profile.agent);
    let own = profile.tools.iter();
    tools.extend(own.map(|tool| format!("{}/{}", profile.name, tool.name)));
    let fields = [
        ("tools", list(&tools)),
        ("strict-tools-list", "true".to_owned()),
    ];
    markdown(profile, &fields)
}

/// The file for Antigravity, whose `tools` can't name an MCP server's tools. An agent there has the
/// tools of every server in the project unless `inheritMcp` is false, and then those of the servers
/// in its own `mcpServers`, so an agent with tools of its own names its server there.
fn antigravity(profile: &Profile) -> String {
    let mut fields = vec![
        ("tools", list(&ANTIGRAVITY.of(&profile.agent))),
        ("inheritMcp", "false".to_owned()),
    ];
    if !profile.tools.is_empty() {
        let name = quoted(profile.name);
        let command = quoted(COMMAND);
        fields.push((
            "mcpServers",
            format!(r#"[{{"name": {name}, "command": {command}, "args": ["mcp", {name}]}}]"#),
        ));
    }
    markdown(profile, &fields)
}

/// The file for Codex, a TOML one. Codex can take away an agent's shell, but not the tool that
/// edits files, the web, or a server's tools.
fn codex(profile: &Profile) -> String {
    let mut out = format!(
        "name = {}\ndescription = {}\ndeveloper_instructions = \"\"\"\n{}\n\"\"\"\n",
        quoted(profile.name),
        quoted(profile.description),
        escaped(profile.instructions.trim_end_matches('\n'), Lines::Kept)
    );
    if !profile.agent.may(Ability::Run) {
        out.push_str("\n[features]\nshell_tool = false\n");
    }
    out
}

/// The Markdown file of an agent: front matter with its name, its description, and then `fields`,
/// each with its value as YAML, and its instructions after it.
fn markdown(profile: &Profile, fields: &[(&str, String)]) -> String {
    let mut out = format!(
        "---\nname: {}\ndescription: {}\n",
        quoted(profile.name),
        quoted(profile.description)
    );
    // Writing to a `String` can't fail.
    for (name, value) in fields {
        let _ = writeln!(out, "{name}: {value}");
    }
    let _ = writeln!(
        out,
        "---\n\n{}",
        profile.instructions.trim_end_matches('\n')
    );
    out
}

/// `items` as a list of strings, which YAML reads.
fn list(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|item| quoted(item)).collect();
    format!("[{}]", items.join(", "))
}

/// `text` as a string in double quotes on one line, which YAML and TOML read alike.
fn quoted(text: &str) -> String {
    format!("\"{}\"", escaped(text, Lines::Escaped))
}

/// What [`escaped`] does with the line breaks and tabs of a text.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lines {
    /// Writes them as `\n` and `\t`, so the text stays on one line.
    Escaped,
    /// Leaves them, for a string of several lines between `"""` in TOML.
    Kept,
}

/// `text` with each `"`, `\`, and control character escaped, for a string in double quotes. YAML
/// and TOML read every escape it uses alike.
fn escaped(text: &str, lines: Lines) -> String {
    let mut out = String::with_capacity(text.len());
    // Writing to a `String` can't fail.
    for character in text.chars() {
        match character {
            '\n' | '\t' if lines == Lines::Kept => out.push(character),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '"' | '\\' => {
                let _ = write!(out, "\\{character}");
            }
            _ if character.is_control() => {
                let _ = write!(out, "\\u{:04x}", u32::from(character));
            }
            _ => out.push(character),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::fixture::{AGENTS as AGENT_CATALOG, REVIEWER, WRITER};
    use crate::formats::json;
    use crate::formats::toml::{Document, ValueKind};
    use crate::test_rng::TestRng;

    /// Each client that has a file of its own for an agent.
    const WITH_A_FILE: [Client; 4] = [
        Client::ClaudeCode,
        Client::Codex,
        Client::Antigravity,
        Client::Copilot,
    ];

    /// An agent that only reads and searches, with two tools of its own.
    fn reviewer() -> Profile {
        AGENT_CATALOG.profile(&REVIEWER).unwrap()
    }

    /// An agent that may do everything, with no tools of its own.
    fn writer() -> Profile {
        AGENT_CATALOG.profile(&WRITER).unwrap()
    }

    /// [`writer`] with only `abilities`.
    fn able(abilities: &'static [Ability]) -> Profile {
        let mut profile = writer();
        profile.agent.abilities = abilities;
        profile
    }

    /// The path and the text of the file of `profile` for `client`.
    fn written(profile: &Profile, client: Client) -> (String, String) {
        let (path, text) = file(profile, client).unwrap().unwrap();
        (path.to_string(), text)
    }

    #[track_caller]
    fn assert_written(profile: &Profile, client: Client, path: &str, text: &str) {
        assert_eq!(
            written(profile, client),
            (path.to_owned(), text.to_owned()),
            "{client}"
        );
    }

    #[test]
    fn claude_code_s_file_lists_the_tools_and_says_when_the_agent_only_reads() {
        assert_written(
            &reviewer(),
            Client::ClaudeCode,
            ".claude/agents/reviewer.md",
            r#"---
name: "reviewer"
description: "Reviews \"code\". Use it before merging."
tools: Read, Grep, Glob, mcp__reviewer__scan, mcp__reviewer__explain
readonly: true
---

You review code.

Say "none" when you find nothing.
"#,
        );
        assert_written(
            &writer(),
            Client::ClaudeCode,
            ".claude/agents/writer.md",
            r#"---
name: "writer"
description: "Writes code."
tools: Read, Grep, Glob, Edit, Write, NotebookEdit, Bash, PowerShell, WebFetch, WebSearch
---

You write code.
"#,
        );
    }

    #[test]
    fn copilot_s_file_lists_the_tools_and_lets_copilot_add_none() {
        assert_written(
            &reviewer(),
            Client::Copilot,
            ".github/agents/reviewer.agent.md",
            r#"---
name: "reviewer"
description: "Reviews \"code\". Use it before merging."
tools: ["read", "search", "reviewer/scan", "reviewer/explain"]
strict-tools-list: true
---

You review code.

Say "none" when you find nothing.
"#,
        );
        assert_written(
            &writer(),
            Client::Copilot,
            ".github/agents/writer.agent.md",
            r#"---
name: "writer"
description: "Writes code."
tools: ["read", "search", "edit", "execute", "web"]
strict-tools-list: true
---

You write code.
"#,
        );
    }

    #[test]
    fn antigravity_s_file_lists_the_tools_and_gives_the_agent_only_its_own_server() {
        assert_written(
            &reviewer(),
            Client::Antigravity,
            ".agents/agents/reviewer.md",
            r#"---
name: "reviewer"
description: "Reviews \"code\". Use it before merging."
tools: ["read_file"]
inheritMcp: false
mcpServers: [{"name": "reviewer", "command": "agenticforge", "args": ["mcp", "reviewer"]}]
---

You review code.

Say "none" when you find nothing.
"#,
        );
        assert_written(
            &writer(),
            Client::Antigravity,
            ".agents/agents/writer.md",
            r#"---
name: "writer"
description: "Writes code."
tools: ["read_file", "edit_file", "write_file", "run_command", "manage_task", "search_web"]
inheritMcp: false
---

You write code.
"#,
        );
    }

    #[test]
    fn codex_s_file_takes_the_shell_from_an_agent_that_may_not_run_commands() {
        assert_written(
            &reviewer(),
            Client::Codex,
            ".codex/agents/reviewer.toml",
            r#"name = "reviewer"
description = "Reviews \"code\". Use it before merging."
developer_instructions = """
You review code.

Say \"none\" when you find nothing.
"""

[features]
shell_tool = false
"#,
        );
        assert_written(
            &writer(),
            Client::Codex,
            ".codex/agents/writer.toml",
            r#"name = "writer"
description = "Writes code."
developer_instructions = """
You write code.
"""
"#,
        );
    }

    #[test]
    fn cursor_has_no_file_of_its_own() {
        for profile in [reviewer(), writer()] {
            assert!(file(&profile, Client::Cursor).unwrap().is_none());
        }
    }

    #[test]
    fn each_ability_adds_its_own_tools_and_no_others() {
        use Ability::{Edit, Run, Web};
        for (abilities, claude_code, copilot, antigravity) in [
            (
                &[] as &[Ability],
                "Read, Grep, Glob",
                r#"["read", "search"]"#,
                r#"["read_file"]"#,
            ),
            (
                &[Edit],
                "Read, Grep, Glob, Edit, Write, NotebookEdit",
                r#"["read", "search", "edit"]"#,
                r#"["read_file", "edit_file", "write_file"]"#,
            ),
            (
                &[Run],
                "Read, Grep, Glob, Bash, PowerShell",
                r#"["read", "search", "execute"]"#,
                r#"["read_file", "run_command", "manage_task"]"#,
            ),
            (
                &[Web],
                "Read, Grep, Glob, WebFetch, WebSearch",
                r#"["read", "search", "web"]"#,
                r#"["read_file", "search_web"]"#,
            ),
            // The tools are in the same order whatever the order of the abilities.
            (
                &[Web, Edit],
                "Read, Grep, Glob, Edit, Write, NotebookEdit, WebFetch, WebSearch",
                r#"["read", "search", "edit", "web"]"#,
                r#"["read_file", "edit_file", "write_file", "search_web"]"#,
            ),
        ] {
            for (client, tools) in [
                (Client::ClaudeCode, claude_code),
                (Client::Copilot, copilot),
                (Client::Antigravity, antigravity),
            ] {
                let (_, text) = written(&able(abilities), client);
                let lines: Vec<&str> = text
                    .lines()
                    .filter(|line| line.starts_with("tools:"))
                    .collect();
                assert_eq!(lines, [format!("tools: {tools}")], "{client}");
            }
        }
    }

    #[test]
    fn only_an_agent_that_may_neither_edit_nor_run_commands_is_read_only_in_cursor() {
        use Ability::{Edit, Run, Web};
        let read_only = |abilities| {
            written(&able(abilities), Client::ClaudeCode)
                .1
                .contains("\nreadonly: true\n---\n")
        };
        for abilities in [&[] as &[Ability], &[Web]] {
            assert!(read_only(abilities), "{abilities:?}");
        }
        for abilities in [
            &[Edit] as &[Ability],
            &[Run],
            &[Edit, Run],
            &[Edit, Web],
            &[Run, Web],
            &[Edit, Run, Web],
        ] {
            assert!(!read_only(abilities), "{abilities:?}");
        }
    }

    #[test]
    fn only_an_agent_that_may_not_run_commands_has_no_shell_in_codex() {
        use Ability::{Edit, Run, Web};
        let without_shell = |abilities| {
            let (_, text) = written(&able(abilities), Client::Codex);
            let document = Document::parse(text.as_bytes()).unwrap();
            document
                .get(&["features", "shell_tool"])
                .map(|value| value.kind.clone())
        };
        for abilities in [&[] as &[Ability], &[Edit], &[Web], &[Edit, Web]] {
            assert_eq!(
                without_shell(abilities),
                Some(ValueKind::Boolean(false)),
                "{abilities:?}"
            );
        }
        for abilities in [&[Run] as &[Ability], &[Edit, Run], &[Edit, Run, Web]] {
            assert_eq!(without_shell(abilities), None, "{abilities:?}");
        }
    }

    #[test]
    fn a_name_that_can_not_be_part_of_a_path_is_refused() {
        for name in ["", "../reviewer", "a/b"] {
            let profile = Profile { name, ..reviewer() };
            for client in WITH_A_FILE {
                let error = file(&profile, client).unwrap_err();
                assert!(
                    matches!(&error, Error::Path { name: refused, .. } if *refused == name),
                    "{client}: {error:?}"
                );
            }
        }
    }

    #[test]
    fn the_instructions_end_with_one_line_break() {
        for (instructions, body) in [
            ("Read.", "Read.\n"),
            ("Read.\n\n\n", "Read.\n"),
            (
                "Read.  \n\n---\n\n    code\n",
                "Read.  \n\n---\n\n    code\n",
            ),
        ] {
            let profile = Profile {
                instructions,
                ..writer()
            };
            for client in [Client::ClaudeCode, Client::Antigravity, Client::Copilot] {
                let (_, text) = written(&profile, client);
                let (_, after) = text[4..].split_once("\n---\n\n").unwrap();
                assert_eq!(after, body, "{client}");
            }
            let (_, text) = written(&profile, Client::Codex);
            assert_eq!(
                text_at(&text, "developer_instructions"),
                body,
                "{instructions:?}"
            );
        }
    }

    /// The string at `key` in `text`, the TOML file of an agent.
    #[track_caller]
    fn text_at(text: &str, key: &str) -> String {
        let document = Document::parse(text.as_bytes()).unwrap();
        match document.get(&[key]).map(|value| &value.kind) {
            Some(ValueKind::String(found)) => found.clone(),
            other => panic!("{key} is {other:?} in {text}"),
        }
    }

    /// The description in `text`, the Markdown file of an agent. Nothing in the library reads
    /// YAML, so the JSON reader stands in: YAML reads each escape used here as JSON does.
    #[track_caller]
    fn description(text: &str) -> String {
        let line = text.lines().nth(2).unwrap();
        let value = line.strip_prefix("description: ").unwrap();
        match json::parse(value.as_bytes()).unwrap() {
            json::Value::String(found) => found,
            other => panic!("{other:?} isn't a string"),
        }
    }

    #[test]
    fn escapes_what_can_not_stand_for_itself_between_double_quotes() {
        assert_eq!(
            quoted("a \"b\" \\ c\nd\te\r\0\u{1b}\u{7f}\u{85} é 😀 #: '"),
            "\"a \\\"b\\\" \\\\ c\\nd\\te\\u000d\\u0000\\u001b\\u007f\\u0085 é 😀 #: '\""
        );
        assert_eq!(
            escaped("a \"\"\"b\"\"\" \\ c\nd\te\r", Lines::Kept),
            "a \\\"\\\"\\\"b\\\"\\\"\\\" \\\\ c\nd\te\\u000d"
        );
    }

    #[test]
    fn a_description_and_instructions_are_read_back_as_they_were() {
        const CHARACTERS: [char; 20] = [
            '"', '"', '\\', '\\', '\n', '\t', '\r', '\0', '\u{1b}', '\u{7f}', '\u{85}', '\'', ':',
            '#', '-', ' ', 'n', 'u', 'é', '😀',
        ];
        for seed in 0..500 {
            let mut rng = TestRng::new(seed);
            let mut text = || -> &'static str {
                let length = 1 + rng.below(24);
                let text: String = (0..length).map(|_| *rng.pick(&CHARACTERS)).collect();
                text.leak()
            };
            let profile = Profile {
                description: text(),
                instructions: text(),
                ..writer()
            };
            for client in [Client::ClaudeCode, Client::Antigravity, Client::Copilot] {
                let (_, text) = written(&profile, client);
                assert_eq!(description(&text), profile.description, "seed {seed}");
            }
            let (_, text) = written(&profile, Client::Codex);
            assert_eq!(text_at(&text, "name"), "writer", "seed {seed}");
            assert_eq!(
                text_at(&text, "description"),
                profile.description,
                "seed {seed}"
            );
            assert_eq!(
                text_at(&text, "developer_instructions"),
                format!("{}\n", profile.instructions.trim_end_matches('\n')),
                "seed {seed}"
            );
        }
    }
}
