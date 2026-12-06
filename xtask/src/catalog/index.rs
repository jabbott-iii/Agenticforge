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
//! and nobody has to format a generated file. Three of rustfmt's choices depend on the content,
//! and [`render`] makes the same ones: an empty array is `&[]`; an array of one struct opens the
//! struct on the array's line, `&[File {`; and an `include_str!` line longer than 100 columns,
//! rustfmt's `max_width`, puts the path on a line of its own. rustfmt never breaks a string
//! literal, so a long summary stays on one line.

use std::fmt::Write as _;

use super::Found;
use super::register::Line;

/// The license header that every Rust file in the repository carries (task M1.4).
const LICENSE_HEADER: &str = "\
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
//! The catalog's index: every entry with its number, summary, and files, and every retired
//! number with the entry it belonged to.
//!
//! `cargo xtask catalog` writes this file from `catalog/numbers.txt` and the files in
//! `catalog/`. Never edit it by hand: `cargo xtask catalog --check` fails when it differs from
//! what the command would write.

use super::{Entry, File, Kind, Retired};
";

/// The longest line that rustfmt keeps whole, its default `max_width`.
const MAX_WIDTH: usize = 100;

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
                    ("summary", Value::Plain(format!("{:?}", found.summary))),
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
    out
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
    }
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
            summary: summary.to_owned(),
            files: files
                .iter()
                .map(|(path, source)| ((*path).to_owned(), (*source).to_owned()))
                .collect(),
        }
    }

    /// Returns the part of the index after the license header and the preamble.
    fn body(index: &str) -> &str {
        index
            .strip_prefix(LICENSE_HEADER)
            .and_then(|rest| rest.strip_prefix(PREAMBLE))
            .unwrap()
    }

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
"
            )
        );
    }

    #[test]
    fn opens_the_only_struct_of_an_array_on_the_array_s_line() {
        let rule = line(1, Status::Active, Kind::Rule, "rust");
        let rust = found(
            "how to write \"Rust\" \\ well — on Node.js",
            &[("rust.md", "catalog/doctrina/rules/rust.md")],
        );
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
"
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
"
            )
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
}
