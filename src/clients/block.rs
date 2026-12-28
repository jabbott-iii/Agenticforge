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

//! The text of the managed block in `AGENTS.md`, which tells any agent what is installed and
//! how to use it ("The `AGENTS.md` block" in the design). Coding agents read it as
//! instructions.

use std::fmt::Write as _;

use super::{AGENTS, COMMAND, RULES, SKILLS, by_number};
use crate::catalog::{Entry, Kind};

/// The block's heading.
const HEADING: &str = "## Installed by Agenticforge\n";

/// What the block says before the table of rules.
const RULES_INTRO: &str = "\
Read every rule below before you plan, edit, or run project checks. Follow a rule that applies to
every file throughout the task. Follow a rule with patterns only when your work touches a file
that one of them matches, including files added to the task later.
";

/// The table's header and the line under it.
const RULES_HEADER: &str = "| Rule | File | Applies to |\n| --- | --- | --- |\n";

/// Returns the lines that go between the block's markers for `entries`: a heading; a table of
/// the rules, each with its file and the patterns of its `paths` front matter, or "every file";
/// a line that names the skills and where they are; a line that names the agents and where they
/// are; and a line that names the MCP servers and the command that starts them. Each entry is
/// listed once, in the order of the numbers, and the text ends with `\n`.
///
/// # Examples
///
/// ```
/// use agenticforge::{catalog, clients};
///
/// # fn main() -> Result<(), catalog::Error> {
/// let text = clients::block(&[catalog::find(25)?, catalog::find(33)?]);
/// assert!(text.contains("| `writing` | `.claude/rules/writing.md` | every file |"));
/// assert!(text.ends_with("Skills are in `.agents/skills/`: `next-task`.\n"));
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn block(entries: &[&Entry]) -> String {
    let entries = by_number(entries);
    let mut parts = Vec::new();
    for kind in Kind::ALL {
        let of_kind: Vec<&Entry> = entries
            .values()
            .copied()
            .filter(|entry| entry.kind == kind)
            .collect();
        if of_kind.is_empty() {
            continue;
        }
        let names = listed(of_kind.iter().map(|entry| entry.name.to_owned()));
        parts.push(match kind {
            Kind::Rule => rules_table(&of_kind),
            Kind::Skill => format!("Skills are in `{SKILLS}/`: {names}.\n"),
            Kind::Agent => format!("Agents are in `{AGENTS}/<name>.md`: {names}.\n"),
            Kind::McpServer => {
                format!("MCP servers are started with `{COMMAND} mcp <name>`: {names}.\n")
            }
        });
    }
    if parts.is_empty() {
        parts.push("Nothing is installed.\n".to_owned());
    }
    format!("{HEADING}\n{}", parts.join("\n"))
}

/// The introduction and the table of `rules`.
fn rules_table(rules: &[&Entry]) -> String {
    let mut out = format!("{RULES_INTRO}\n{RULES_HEADER}");
    // Writing to a `String` can't fail.
    for rule in rules {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} |",
            rule.name,
            listed(
                rule.files
                    .iter()
                    .map(|file| format!("{RULES}/{}", file.path))
            ),
            applies_to(rule.paths),
        );
    }
    out
}

/// What a rule's "Applies to" cell says: its patterns, or "every file" when it has none.
fn applies_to(paths: &[&str]) -> String {
    if paths.is_empty() {
        "every file".to_owned()
    } else {
        listed(paths.iter().map(|pattern| (*pattern).to_owned()))
    }
}

/// `items`, each in a code span, separated by commas.
fn listed(items: impl Iterator<Item = String>) -> String {
    items
        .map(|item| format!("`{item}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::File;

    static RUST_FILES: &[File] = &[File {
        path: "rust.md",
        text: "# Rust\n",
    }];

    static WRITING_FILES: &[File] = &[File {
        path: "writing.md",
        text: "# Writing\n",
    }];

    static SKILL_FILES: &[File] = &[File {
        path: "SKILL.md",
        text: "---\nname: next-task\n---\n",
    }];

    const RUST: Entry = Entry {
        number: 19,
        kind: Kind::Rule,
        name: "rust",
        summary: "Rust",
        paths: &["**/*.rs", "**/Cargo.toml"],
        files: RUST_FILES,
    };

    const WRITING: Entry = Entry {
        number: 25,
        kind: Kind::Rule,
        name: "writing",
        summary: "Writing",
        paths: &[],
        files: WRITING_FILES,
    };

    const NEXT_TASK: Entry = Entry {
        number: 33,
        kind: Kind::Skill,
        name: "next-task",
        summary: "Next",
        paths: &[],
        files: SKILL_FILES,
    };

    const FIX: Entry = Entry {
        number: 30,
        name: "fix-doc-drift",
        ..NEXT_TASK
    };

    #[test]
    fn lists_rules_with_their_scope_then_skills_in_the_order_of_their_numbers() {
        assert_eq!(
            block(&[&NEXT_TASK, &WRITING, &FIX, &RUST]),
            "## Installed by Agenticforge

Read every rule below before you plan, edit, or run project checks. Follow a rule that applies to
every file throughout the task. Follow a rule with patterns only when your work touches a file
that one of them matches, including files added to the task later.

| Rule | File | Applies to |
| --- | --- | --- |
| `rust` | `.claude/rules/rust.md` | `**/*.rs`, `**/Cargo.toml` |
| `writing` | `.claude/rules/writing.md` | every file |

Skills are in `.agents/skills/`: `fix-doc-drift`, `next-task`.
"
        );
    }

    #[test]
    fn lists_each_entry_once() {
        assert_eq!(
            block(&[&RUST, &NEXT_TASK, &RUST, &NEXT_TASK]),
            block(&[&RUST, &NEXT_TASK])
        );
    }

    #[test]
    fn leaves_out_a_kind_with_nothing_installed() {
        let rules = block(&[&WRITING]);
        assert!(rules.ends_with("| `writing` | `.claude/rules/writing.md` | every file |\n"));
        assert!(!rules.contains("Skills"));
        assert_eq!(
            block(&[&NEXT_TASK]),
            "## Installed by Agenticforge\n\nSkills are in `.agents/skills/`: `next-task`.\n"
        );
    }

    const DOCS: Entry = Entry {
        number: 41,
        kind: Kind::McpServer,
        name: "docs",
        ..NEXT_TASK
    };

    const ROADMAP: Entry = Entry {
        number: 42,
        name: "roadmap",
        ..DOCS
    };

    const REVIEWER: Entry = Entry {
        number: 40,
        kind: Kind::Agent,
        name: "reviewer",
        ..NEXT_TASK
    };

    const WRITER: Entry = Entry {
        number: 43,
        name: "writer",
        ..REVIEWER
    };

    #[test]
    fn lists_agents_after_the_skills_with_the_file_each_one_has() {
        assert_eq!(
            block(&[&WRITER, &DOCS, &NEXT_TASK, &REVIEWER, &WRITING]),
            "## Installed by Agenticforge

Read every rule below before you plan, edit, or run project checks. Follow a rule that applies to
every file throughout the task. Follow a rule with patterns only when your work touches a file
that one of them matches, including files added to the task later.

| Rule | File | Applies to |
| --- | --- | --- |
| `writing` | `.claude/rules/writing.md` | every file |

Skills are in `.agents/skills/`: `next-task`.

Agents are in `.claude/agents/<name>.md`: `reviewer`, `writer`.

MCP servers are started with `agenticforge mcp <name>`: `docs`.
"
        );
        assert_eq!(
            block(&[&REVIEWER]),
            "## Installed by Agenticforge\n\nAgents are in `.claude/agents/<name>.md`: \
             `reviewer`.\n"
        );
    }

    #[test]
    fn lists_mcp_servers_last_with_the_command_that_starts_them() {
        assert_eq!(
            block(&[&ROADMAP, &WRITING, &DOCS, &NEXT_TASK]),
            "## Installed by Agenticforge

Read every rule below before you plan, edit, or run project checks. Follow a rule that applies to
every file throughout the task. Follow a rule with patterns only when your work touches a file
that one of them matches, including files added to the task later.

| Rule | File | Applies to |
| --- | --- | --- |
| `writing` | `.claude/rules/writing.md` | every file |

Skills are in `.agents/skills/`: `next-task`.

MCP servers are started with `agenticforge mcp <name>`: `docs`, `roadmap`.
"
        );
        assert_eq!(
            block(&[&DOCS]),
            "## Installed by Agenticforge\n\nMCP servers are started with `agenticforge mcp \
             <name>`: `docs`.\n"
        );
        assert!(block(&[&WRITING, &DOCS]).ends_with(
            "every file |\n\nMCP servers are started with `agenticforge mcp <name>`: `docs`.\n"
        ));
    }

    #[test]
    fn says_when_nothing_is_installed() {
        assert_eq!(
            block(&[]),
            "## Installed by Agenticforge\n\nNothing is installed.\n"
        );
    }
}
