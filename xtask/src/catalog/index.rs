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

//! Writes the text of `src/catalog/index.rs`, the generated index, as "The generated index" in
//! `docs/subsystems/catalog.md` describes.
//!
//! The text is laid out the way rustfmt lays it out, so `cargo fmt --check` accepts it unchanged
//! and nobody has to format a generated file. Four of rustfmt's choices depend on the content,
//! and [`render`] makes the same ones: an empty array is `&[]`; an array of one struct opens the
//! struct on the array's line, `&[File {`; an `include_str!` line longer than 100 columns,
//! rustfmt's `max_width`, puts the path on a line of its own; and an array of strings, a rule's
//! `paths`, takes one of three layouts, which [`Value::Strings`] describes. rustfmt never breaks a
//! string literal, so a long summary stays on one line.

use std::fmt::Write as _;

use super::module::rust_name;
use super::register::Line;
use super::{Found, Summary};

/// The license header that every Rust file in the repository carries (task M1.4).
pub(super) const LICENSE_HEADER: &str = "\
// Copyright 2026 Joseph Anthony Abbott III
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the \"License\");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an \"AS IS\" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
";

/// What the index says about itself, after the license header.
const PREAMBLE: &str = "
//! The catalog's index: every entry with its number, summary, and files, every retired number
//! with the entry it belonged to, and every agent's description.
//!
//! `cargo xtask catalog` writes this file from `catalog/numbers.txt` and the files in
//! `catalog/`. Never edit it by hand: `cargo xtask catalog --check` fails when it differs from
//! what the command would write.

use super::{Description, Entry, File, Kind, Retired};
";

/// The longest line that rustfmt keeps whole, its default `max_width`.
const MAX_WIDTH: usize = 100;

/// The widest that rustfmt keeps the items of an array of several items on one line, joined by
/// `, `: its `array_width`, 60% of [`MAX_WIDTH`] under the default `use_small_heuristics`.
pub(super) const ARRAY_WIDTH: usize = 60;

/// The widest item, a string literal with its quotes, that rustfmt counts as short: its
/// `short_array_element_width_threshold`. Only an array of short items is packed several to a
/// line.
const SHORT_ITEM: usize = 10;

/// The path from `src/catalog/`, where the index is, to the repository root.
const TO_ROOT: &str = "../../";

/// A Rust value in the index.
enum Value {
    /// Rust written as it is, such as a number, a path, or a string literal.
    Plain(String),
    /// `include_str!` of a file, by its path from the repository root.
    Include(String),
    /// A struct literal: the struct's name and each field with its value.
    Struct(&'static str, Vec<(&'static str, Value)>),
    /// A reference to an array, `&[…]`, of struct literals.
    Array(Vec<Value>),
    /// A reference to an array, `&[…]`, of string literals, laid out as rustfmt 1.11 lays them
    /// out:
    ///
    /// - on one line, when the array has one item, or when its items joined by `, ` fit in
    ///   [`ARRAY_WIDTH`], and the line fits in [`MAX_WIDTH`];
    /// - otherwise, when every item is at most [`SHORT_ITEM`] columns, packed as many to a line
    ///   as fit in [`MAX_WIDTH`];
    /// - otherwise, one item to a line.
    Strings(Vec<String>),
}

/// Returns the text of the index for `commit`, the Doctrina commit; `license`, the path of
/// Doctrina's license from the repository root; `entries`, the register's lines that are in the
/// catalog, each with what the catalog holds for it; and `retired`, its retired lines.
pub(super) fn write(
    commit: &str,
    license: &str,
    entries: &[(&Line, &Found)],
    retired: &[&Line],
) -> String {
    let descriptions = descriptions(entries);
    let entries = entries
        .iter()
        .map(|(line, found)| {
            let files = found
                .files
                .iter()
                .map(|(path, source)| {
                    Value::Struct(
                        "File",
                        vec![
                            ("path", Value::Plain(format!("{path:?}"))),
                            ("text", Value::Include(source.clone())),
                        ],
                    )
                })
                .collect();
            Value::Struct(
                "Entry",
                vec![
                    ("number", Value::Plain(line.number.to_string())),
                    (
                        "kind",
                        Value::Plain(format!("Kind::{}", line.kind.variant())),
                    ),
                    ("name", Value::Plain(format!("{:?}", line.name))),
                    ("summary", Value::Plain(summary(line, &found.summary))),
                    ("paths", Value::Strings(found.paths.clone())),
                    ("files", Value::Array(files)),
                ],
            )
        })
        .collect();
    let retired = retired
        .iter()
        .map(|line| {
            Value::Struct(
                "Retired",
                vec![
                    ("number", Value::Plain(line.number.to_string())),
                    (
                        "kind",
                        Value::Plain(format!("Kind::{}", line.kind.variant())),
                    ),
                    ("name", Value::Plain(format!("{:?}", line.name))),
                ],
            )
        })
        .collect();
    let mut out = format!("{LICENSE_HEADER}{PREAMBLE}");
    out.push_str(
        "\n/// The Doctrina commit that the catalog's rules and skills come from, as\n\
         /// `catalog/doctrina/SOURCE` records it.\n",
    );
    render(
        &mut out,
        0,
        "pub const DOCTRINA_COMMIT: &str = ",
        &Value::Plain(format!("{commit:?}")),
        ";",
    );
    out.push_str("\n/// Doctrina's license, which covers every rule and skill in the catalog.\n");
    render(
        &mut out,
        0,
        "pub const DOCTRINA_LICENSE: &str = ",
        &Value::Include(license.to_owned()),
        ";",
    );
    out.push_str("\n/// Every entry in the catalog, in the order of their numbers.\n");
    render(
        &mut out,
        0,
        "pub static ENTRIES: &[Entry] = ",
        &Value::Array(entries),
        ";",
    );
    out.push_str(
        "\n/// Every retired number, in order, with the entry it belonged to. A retired number is\n\
         /// never given to another entry.\n",
    );
    render(
        &mut out,
        0,
        "pub static RETIRED: &[Retired] = ",
        &Value::Array(retired),
        ";",
    );
    out.push_str(
        "\n/// Every agent's description, from the front matter of its `agent.md`, in the order of the\n\
         /// agents' numbers.\n",
    );
    render(
        &mut out,
        0,
        "pub static DESCRIPTIONS: &[Description] = ",
        &descriptions,
        ";",
    );
    out
}

/// Returns the table of the description that each agent among `entries` has.
fn descriptions(entries: &[(&Line, &Found)]) -> Value {
    let descriptions = entries.iter().filter_map(|(line, found)| {
        let description = found.description.as_ref()?;
        Some(Value::Struct(
            "Description",
            vec![
                ("number", Value::Plain(line.number.to_string())),
                ("text", Value::Plain(format!("{description:?}"))),
            ],
        ))
    });
    Value::Array(descriptions.collect())
}

/// Returns the Rust for the summary of the entry on `line`: a string literal for a rule or a
/// skill, and the summary in its `mod.rs` for a module, which `src/modules.rs` compiles.
fn summary(line: &Line, summary: &Summary) -> String {
    match summary {
        Summary::Text(text) => format!("{text:?}"),
        Summary::Module => format!("crate::modules::{}::MODULE.summary", rust_name(line.number)),
    }
}

/// Appends `value` to `out` as lines indented by `indent` spaces, with `prefix` before it on its
/// first line and `suffix` after it on its last, laid out as rustfmt would lay it out.
fn render(out: &mut String, indent: usize, prefix: &str, value: &Value, suffix: &str) {
    let pad = " ".repeat(indent);
    // Writing to a `String` can't fail.
    match value {
        Value::Plain(text) => {
            let _ = writeln!(out, "{pad}{prefix}{text}{suffix}");
        }
        Value::Include(path) => {
            let literal = format!("{:?}", format!("{TO_ROOT}{path}"));
            let line = format!("{pad}{prefix}include_str!({literal}){suffix}");
            if line.len() <= MAX_WIDTH {
                let _ = writeln!(out, "{line}");
            } else {
                let _ = writeln!(
                    out,
                    "{pad}{prefix}include_str!(\n{pad}    {literal}\n{pad}){suffix}"
                );
            }
        }
        Value::Struct(name, fields) => {
            let _ = writeln!(out, "{pad}{prefix}{name} {{");
            for (field, value) in fields {
                render(out, indent + 4, &format!("{field}: "), value, ",");
            }
            let _ = writeln!(out, "{pad}}}{suffix}");
        }
        Value::Array(items) => match items.as_slice() {
            [] => {
                let _ = writeln!(out, "{pad}{prefix}&[]{suffix}");
            }
            [item] => render(
                out,
                indent,
                &format!("{prefix}&["),
                item,
                &format!("]{suffix}"),
            ),
            items => {
                let _ = writeln!(out, "{pad}{prefix}&[");
                for item in items {
                    render(out, indent + 4, "", item, ",");
                }
                let _ = writeln!(out, "{pad}]{suffix}");
            }
        },
        Value::Strings(items) => render_strings(out, &pad, prefix, items, suffix),
    }
}

/// Appends `items` to `out` as an array of string literals, as [`Value::Strings`] describes,
/// with `pad` before each line, `prefix` before the array, and `suffix` after it.
fn render_strings(out: &mut String, pad: &str, prefix: &str, items: &[String], suffix: &str) {
    let literals: Vec<String> = items.iter().map(|item| format!("{item:?}")).collect();
    let joined = literals.join(", ");
    let line = format!("{pad}{prefix}&[{joined}]{suffix}");
    let one_line = literals.len() == 1 || joined.len() <= ARRAY_WIDTH;
    // Writing to a `String` can't fail.
    if literals.is_empty() || (one_line && line.len() <= MAX_WIDTH) {
        let _ = writeln!(out, "{line}");
        return;
    }
    let _ = writeln!(out, "{pad}{prefix}&[");
    let inner = format!("{pad}    ");
    if literals.iter().all(|literal| literal.len() <= SHORT_ITEM) {
        let mut current = String::new();
        for literal in &literals {
            // The line with this item next, and the comma after it.
            let wider = inner.len() + current.len() + literal.len() + 1;
            if !current.is_empty() && wider > MAX_WIDTH {
                let _ = writeln!(out, "{inner}{}", current.trim_end());
                current.clear();
            }
            let _ = write!(current, "{literal}, ");
        }
        let _ = writeln!(out, "{inner}{}", current.trim_end());
    } else {
        for literal in &literals {
            let _ = writeln!(out, "{inner}{literal},");
        }
    }
    let _ = writeln!(out, "{pad}]{suffix}");
}

#[cfg(test)]
mod tests {
    use super::super::register::{Kind, Status};
    use super::*;

    fn line(number: usize, status: Status, kind: Kind, name: &str) -> Line {
        Line {
            number,
            status,
            kind,
            name: name.to_owned(),
            was: None,
        }
    }

    fn found(summary: &str, files: &[(&str, &str)]) -> Found {
        Found {
            summary: Summary::Text(summary.to_owned()),
            paths: Vec::new(),
            files: files
                .iter()
                .map(|(path, source)| ((*path).to_owned(), (*source).to_owned()))
                .collect(),
            description: None,
        }
    }

    /// Returns the part of the index after the license header and the preamble.
    fn body(index: &str) -> &str {
        index
            .strip_prefix(LICENSE_HEADER)
            .and_then(|rest| rest.strip_prefix(PREAMBLE))
            .unwrap()
    }

    /// The end of every index in these tests whose catalog has no agent.
    const NO_AGENTS: &str = "
/// Every agent's description, from the front matter of its `agent.md`, in the order of the
/// agents' numbers.
pub static DESCRIPTIONS: &[Description] = &[];
";

    /// The constants at the top of every index in these tests.
    const CONSTANTS: &str = "
/// The Doctrina commit that the catalog's rules and skills come from, as
/// `catalog/doctrina/SOURCE` records it.
pub const DOCTRINA_COMMIT: &str = \"0123abc\";

/// Doctrina's license, which covers every rule and skill in the catalog.
pub const DOCTRINA_LICENSE: &str = include_str!(\"../../catalog/doctrina/LICENSE\");
";

    #[test]
    fn writes_an_empty_index() {
        let index = write("0123abc", "catalog/doctrina/LICENSE", &[], &[]);
        assert_eq!(
            body(&index),
            format!(
                "{CONSTANTS}
/// Every entry in the catalog, in the order of their numbers.
pub static ENTRIES: &[Entry] = &[];

/// Every retired number, in order, with the entry it belonged to. A retired number is
/// never given to another entry.
pub static RETIRED: &[Retired] = &[];
{NO_AGENTS}"
            )
        );
    }

    #[test]
    fn opens_the_only_struct_of_an_array_on_the_array_s_line() {
        let rule = line(1, Status::Active, Kind::Rule, "rust");
        let mut rust = found(
            "how to write \"Rust\" \\ well — on Node.js",
            &[("rust.md", "catalog/doctrina/rules/rust.md")],
        );
        rust.paths = vec!["**/*.rs".to_owned(), "**/Cargo.toml".to_owned()];
        let old = line(2, Status::Retired, Kind::Skill, "old");
        let index = write(
            "0123abc",
            "catalog/doctrina/LICENSE",
            &[(&rule, &rust)],
            &[&old],
        );
        assert_eq!(
            body(&index),
            format!(
                "{CONSTANTS}
/// Every entry in the catalog, in the order of their numbers.
pub static ENTRIES: &[Entry] = &[Entry {{
    number: 1,
    kind: Kind::Rule,
    name: \"rust\",
    summary: \"how to write \\\"Rust\\\" \\\\ well — on Node.js\",
    paths: &[\"**/*.rs\", \"**/Cargo.toml\"],
    files: &[File {{
        path: \"rust.md\",
        text: include_str!(\"../../catalog/doctrina/rules/rust.md\"),
    }}],
}}];

/// Every retired number, in order, with the entry it belonged to. A retired number is
/// never given to another entry.
pub static RETIRED: &[Retired] = &[Retired {{
    number: 2,
    kind: Kind::Skill,
    name: \"old\",
}}];
{NO_AGENTS}"
            )
        );
    }

    #[test]
    fn writes_each_struct_of_a_longer_array_on_lines_of_its_own() {
        let rule = line(1, Status::Active, Kind::Rule, "rust");
        let skill = line(3, Status::Active, Kind::Skill, "next-task");
        let rust = found("Rust", &[("rust.md", "catalog/doctrina/rules/rust.md")]);
        let next = found(
            "Next",
            &[
                ("SKILL.md", "catalog/doctrina/skills/next-task/SKILL.md"),
                ("a.md", "catalog/doctrina/skills/next-task/a.md"),
            ],
        );
        let (two, four) = (
            line(2, Status::Retired, Kind::Rule, "c"),
            line(4, Status::Retired, Kind::Rule, "go"),
        );
        let index = write(
            "0123abc",
            "catalog/doctrina/LICENSE",
            &[(&rule, &rust), (&skill, &next)],
            &[&two, &four],
        );
        assert_eq!(
            body(&index),
            format!(
                "{CONSTANTS}
/// Every entry in the catalog, in the order of their numbers.
pub static ENTRIES: &[Entry] = &[
    Entry {{
        number: 1,
        kind: Kind::Rule,
        name: \"rust\",
        summary: \"Rust\",
        paths: &[],
        files: &[File {{
            path: \"rust.md\",
            text: include_str!(\"../../catalog/doctrina/rules/rust.md\"),
        }}],
    }},
    Entry {{
        number: 3,
        kind: Kind::Skill,
        name: \"next-task\",
        summary: \"Next\",
        paths: &[],
        files: &[
            File {{
                path: \"SKILL.md\",
                text: include_str!(\"../../catalog/doctrina/skills/next-task/SKILL.md\"),
            }},
            File {{
                path: \"a.md\",
                text: include_str!(\"../../catalog/doctrina/skills/next-task/a.md\"),
            }},
        ],
    }},
];

/// Every retired number, in order, with the entry it belonged to. A retired number is
/// never given to another entry.
pub static RETIRED: &[Retired] = &[
    Retired {{
        number: 2,
        kind: Kind::Rule,
        name: \"c\",
    }},
    Retired {{
        number: 4,
        kind: Kind::Rule,
        name: \"go\",
    }},
];
{NO_AGENTS}"
            )
        );
    }

    #[test]
    fn reads_a_module_s_summary_from_its_mod_rs() {
        let server = line(39, Status::Active, Kind::McpServer, "doctrina");
        let mut doctrina = found(
            "",
            &[
                ("CHANGELOG.md", "catalog/mcp-servers/doctrina/CHANGELOG.md"),
                ("README.md", "catalog/mcp-servers/doctrina/README.md"),
            ],
        );
        doctrina.summary = Summary::Module;
        let index = write(
            "0123abc",
            "catalog/doctrina/LICENSE",
            &[(&server, &doctrina)],
            &[],
        );
        assert_eq!(
            body(&index),
            format!(
                "{CONSTANTS}
/// Every entry in the catalog, in the order of their numbers.
pub static ENTRIES: &[Entry] = &[Entry {{
    number: 39,
    kind: Kind::McpServer,
    name: \"doctrina\",
    summary: crate::modules::m39::MODULE.summary,
    paths: &[],
    files: &[
        File {{
            path: \"CHANGELOG.md\",
            text: include_str!(\"../../catalog/mcp-servers/doctrina/CHANGELOG.md\"),
        }},
        File {{
            path: \"README.md\",
            text: include_str!(\"../../catalog/mcp-servers/doctrina/README.md\"),
        }},
    ],
}}];

/// Every retired number, in order, with the entry it belonged to. A retired number is
/// never given to another entry.
pub static RETIRED: &[Retired] = &[];
{NO_AGENTS}"
            )
        );
    }

    #[test]
    fn writes_the_description_of_each_agent_after_the_retired_numbers() {
        let agent = |description: &str| {
            let mut agent = found("", &[]);
            agent.summary = Summary::Module;
            agent.description = Some(description.to_owned());
            agent
        };
        let descriptions = |entries: &[(&Line, &Found)]| {
            let index = write("0123abc", "catalog/doctrina/LICENSE", entries, &[]);
            let (_, end) = index
                .split_once("pub static RETIRED: &[Retired] = &[];\n")
                .unwrap();
            end.to_owned()
        };
        let rule = line(1, Status::Active, Kind::Rule, "rust");
        let rust = found("Rust", &[]);
        let reviewer = line(39, Status::Active, Kind::Agent, "reviewer");
        let writer = line(41, Status::Active, Kind::Agent, "writer");
        assert_eq!(
            descriptions(&[(&rule, &rust), (&reviewer, &agent("Reviews \"code\"."))]),
            "
/// Every agent's description, from the front matter of its `agent.md`, in the order of the
/// agents' numbers.
pub static DESCRIPTIONS: &[Description] = &[Description {
    number: 39,
    text: \"Reviews \\\"code\\\".\",
}];
"
        );
        // A line break in the text stays an escape, so the literal stays on one line.
        assert_eq!(
            descriptions(&[
                (&reviewer, &agent("Reviews code.")),
                (&rule, &rust),
                (&writer, &agent("Writes.\nThen checks.")),
            ]),
            "
/// Every agent's description, from the front matter of its `agent.md`, in the order of the
/// agents' numbers.
pub static DESCRIPTIONS: &[Description] = &[
    Description {
        number: 39,
        text: \"Reviews code.\",
    },
    Description {
        number: 41,
        text: \"Writes.\\nThen checks.\",
    },
];
"
        );
    }

    #[test]
    fn puts_the_path_of_an_include_line_over_100_columns_on_a_line_of_its_own() {
        // `            text: include_str!("../../<path>"),` is 41 columns around the path, so a
        // path of 59 characters makes a line of 100, and one of 60 a line of 101.
        let (fits, over) = (
            format!("catalog/doctrina/skills/s/{}.md", "a".repeat(30)),
            format!("catalog/doctrina/skills/s/{}.md", "a".repeat(31)),
        );
        assert_eq!((fits.len(), over.len()), (59, 60));
        let mut out = String::new();
        render(&mut out, 12, "text: ", &Value::Include(fits.clone()), ",");
        render(&mut out, 12, "text: ", &Value::Include(over.clone()), ",");
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(
            lines,
            [
                format!("            text: include_str!(\"../../{fits}\"),"),
                "            text: include_str!(".to_owned(),
                format!("                \"../../{over}\""),
                "            ),".to_owned(),
            ]
        );
        assert_eq!(lines[0].len(), 100);
    }

    /// Renders `items` as the `paths` field of an entry, indented by `indent` spaces, and returns
    /// the lines.
    fn strings(indent: usize, items: &[&str]) -> Vec<String> {
        let mut out = String::new();
        let items = items.iter().map(|item| (*item).to_owned()).collect();
        render(&mut out, indent, "paths: ", &Value::Strings(items), ",");
        out.lines().map(str::to_owned).collect()
    }

    // Each layout below is what rustfmt 1.11.0 wrote for the same array, at the same indent.

    #[test]
    fn writes_an_empty_array_of_strings_as_two_characters() {
        assert_eq!(strings(8, &[]), ["        paths: &[],"]);
    }

    #[test]
    fn keeps_strings_whose_items_fit_in_the_array_width_on_one_line() {
        // `"…27…", "…27…"` is 60 columns: the array width.
        let (a, b) = ("a".repeat(27), "b".repeat(27));
        assert_eq!(
            strings(8, &[&a, &b]),
            [format!("        paths: &[\"{a}\", \"{b}\"],")]
        );
        // 61 columns: one over, so one item to a line, though the line would fit in 100.
        let b = "b".repeat(28);
        assert_eq!(
            strings(8, &[&a, &b]),
            [
                "        paths: &[".to_owned(),
                format!("            \"{a}\","),
                format!("            \"{b}\","),
                "        ],".to_owned(),
            ]
        );
    }

    #[test]
    fn puts_strings_wider_than_the_array_width_one_to_a_line() {
        // On one line, these four would make a line of 98 columns.
        assert_eq!(
            strings(
                8,
                &[
                    "**/*.kt",
                    "**/AndroidManifest.xml",
                    "**/src/*/res/**",
                    "**/proguard-rules.pro"
                ]
            ),
            [
                "        paths: &[",
                "            \"**/*.kt\",",
                "            \"**/AndroidManifest.xml\",",
                "            \"**/src/*/res/**\",",
                "            \"**/proguard-rules.pro\",",
                "        ],",
            ]
        );
    }

    #[test]
    fn keeps_one_string_on_one_line_while_the_line_fits() {
        // A single item ignores the array width: 79 characters make a line of 100.
        let fits = "a".repeat(79);
        assert_eq!(
            strings(8, &[&fits]),
            [format!("        paths: &[\"{fits}\"],")]
        );
        assert_eq!(strings(8, &[&fits])[0].len(), 100);
        let over = "a".repeat(80);
        assert_eq!(
            strings(8, &[&over]),
            [
                "        paths: &[".to_owned(),
                format!("            \"{over}\","),
                "        ],".to_owned(),
            ]
        );
    }

    #[test]
    fn packs_short_strings_as_many_to_a_line_as_fit() {
        // Every item is at most 10 columns with its quotes, so they share lines, and the first
        // line ends at exactly 100 columns.
        let mut items = vec!["**/*.cc"; 7];
        items.push("**/*.ccc");
        items.push("**/*.c");
        let lines = strings(8, &items);
        assert_eq!(
            lines,
            [
                "        paths: &[",
                "            \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.ccc\",",
                "            \"**/*.c\",",
                "        ],",
            ]
        );
        assert_eq!(lines[1].len(), 100);
    }

    #[test]
    fn counts_escapes_in_the_width_of_a_short_string() {
        // `"a\\b\"c"` is 9 columns as Rust text, so it is still short.
        let mut items = vec!["a\\b\"c"];
        items.extend(["**/*.cc"; 8]);
        assert_eq!(
            strings(8, &items),
            [
                "        paths: &[",
                "            \"a\\\\b\\\"c\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\",",
                "            \"**/*.cc\",",
                "        ],",
            ]
        );
    }

    #[test]
    fn puts_strings_one_to_a_line_when_one_is_not_short() {
        // `"**/*.cccc"` is 11 columns, one over the limit for short items.
        let mut items = vec!["**/*.cccc"];
        items.extend(["**/*.ccc"; 8]);
        let lines = strings(8, &items);
        assert_eq!(lines.len(), 11);
        assert_eq!(lines[1], "            \"**/*.cccc\",");
        assert_eq!(lines[9], "            \"**/*.ccc\",");
    }

    #[test]
    fn breaks_strings_that_fit_the_array_width_but_not_the_line() {
        // Deep in a block, items that fit in the array width still make a line over 100, so the
        // short ones are packed and the others go one to a line.
        assert_eq!(
            strings(44, &["**/*.cc"; 5]),
            [
                format!("{}paths: &[", " ".repeat(44)),
                format!(
                    "{}\"**/*.cc\", \"**/*.cc\", \"**/*.cc\", \"**/*.cc\",",
                    " ".repeat(48)
                ),
                format!("{}\"**/*.cc\",", " ".repeat(48)),
                format!("{}],", " ".repeat(44)),
            ]
        );
        let (a, b) = ("a".repeat(21), "b".repeat(29));
        assert_eq!(
            strings(44, &[&a, &b]),
            [
                format!("{}paths: &[", " ".repeat(44)),
                format!("{}\"{a}\",", " ".repeat(48)),
                format!("{}\"{b}\",", " ".repeat(48)),
                format!("{}],", " ".repeat(44)),
            ]
        );
    }
}
