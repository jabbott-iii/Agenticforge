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

//! Checks that `docs/cli.md`, the user reference, agrees with the code: the same commands, each
//! with the same flags in the same order, and the same exit codes.
//!
//! The reference names a command in a level-two heading that is one code span, such as
//! `` ## `agenticforge` ``. The first column of a table headed `Flag` in that section lists its
//! flags, and the first column of the table headed `Code` under `## Exit codes` lists the exit
//! codes. Descriptions are checked by review, not here.

use agenticforge::cli::{COMMANDS, Exit};

/// The commands, flags, and exit codes, as the code or the reference lists them.
#[derive(Debug, PartialEq, Eq)]
struct Tree {
    /// Each command and its flags, in order.
    commands: Vec<(String, Vec<String>)>,
    /// The exit codes, in order.
    exit_codes: Vec<u8>,
}

/// The tree as the code has it.
fn from_code() -> Tree {
    Tree {
        commands: COMMANDS
            .iter()
            .map(|command| {
                let flags = command.flags.iter().map(|flag| flag.name.to_owned());
                (command.name.to_owned(), flags.collect())
            })
            .collect(),
        exit_codes: Exit::ALL.iter().map(|exit| exit.code()).collect(),
    }
}

/// The section of the reference a line is in.
enum Section {
    /// A command's section; its flags go to the last command in the tree.
    Command,
    ExitCodes,
    Other,
}

/// Reads the tree from the text of the reference. Panics, naming the line, on a row of a `Flag`
/// or `Code` table that doesn't hold what it should.
fn from_reference(text: &str) -> Tree {
    let mut tree = Tree {
        commands: Vec::new(),
        exit_codes: Vec::new(),
    };
    let mut section = Section::Other;
    let mut in_fence = false;
    // The first cell of the current table's header, and how many of its rows came before.
    let mut table: Option<(&str, usize)> = None;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if line.starts_with("```") {
            in_fence = !in_fence;
        }
        if in_fence || line.starts_with("```") {
            table = None;
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            section = match code_span(heading) {
                Some(name) if name == "agenticforge" || name.starts_with("agenticforge ") => {
                    tree.commands.push((name.to_owned(), Vec::new()));
                    Section::Command
                }
                _ if heading == "Exit codes" => Section::ExitCodes,
                _ => Section::Other,
            };
            table = None;
            continue;
        }
        let Some(row) = line.strip_prefix('|') else {
            table = None;
            continue;
        };
        let first = row.split('|').next().unwrap_or_default().trim();
        let (header, rows) = table.get_or_insert((first, 0));
        let is_body = *rows >= 2;
        *rows += 1;
        if !is_body {
            continue;
        }
        match (&section, *header) {
            (Section::Command, "Flag") => {
                let flag = code_span(first)
                    .unwrap_or_else(|| panic!("line {number}: a flag must be one code span"));
                let (_, flags) = tree.commands.last_mut().unwrap();
                flags.push(flag.to_owned());
            }
            (Section::ExitCodes, "Code") => {
                let code = first
                    .parse()
                    .unwrap_or_else(|_| panic!("line {number}: an exit code must be a number"));
                tree.exit_codes.push(code);
            }
            _ => {}
        }
    }
    tree
}

/// The text inside `text` when `text` is exactly one code span.
fn code_span(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('`')?.strip_suffix('`')?;
    (!inner.contains('`')).then_some(inner)
}

fn reference() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/cli.md")).unwrap()
}

/// The reference with its one copy of `from` replaced by `to`. Fails if `from` isn't there
/// exactly once, so a test can't pass because the reference changed under it.
fn edited(from: &str, to: &str) -> String {
    let text = reference();
    assert_eq!(text.matches(from).count(), 1, "{from:?} in docs/cli.md");
    text.replacen(from, to, 1)
}

/// The line of the reference that starts with `start`, with its line break.
fn line_starting(start: &str) -> String {
    let text = reference();
    let line = text.lines().find(|line| line.starts_with(start)).unwrap();
    format!("{line}\n")
}

#[test]
fn cli_doc_agrees_with_the_command_tree_and_the_exit_codes() {
    assert_eq!(from_reference(&reference()), from_code());
}

#[test]
fn cli_doc_check_catches_a_renamed_flag() {
    let mut expected = from_code();
    expected.commands[0].1[1] = "--verbose".to_owned();
    assert_eq!(
        from_reference(&edited("| `--version` |", "| `--verbose` |")),
        expected
    );
    assert_ne!(expected, from_code());
}

#[test]
fn cli_doc_check_catches_a_missing_flag() {
    let mut expected = from_code();
    expected.commands[0].1.remove(1);
    assert_eq!(
        from_reference(&edited(&line_starting("| `--version` |"), "")),
        expected
    );
    assert_ne!(expected, from_code());
}

#[test]
fn cli_doc_check_catches_flags_out_of_order() {
    let help = line_starting("| `--help` |");
    let version = line_starting("| `--version` |");
    let mut expected = from_code();
    expected.commands[0].1.swap(0, 1);
    assert_eq!(
        from_reference(&edited(
            &format!("{help}{version}"),
            &format!("{version}{help}")
        )),
        expected
    );
    assert_ne!(expected, from_code());
}

#[test]
fn cli_doc_check_catches_a_command_the_code_does_not_have() {
    let mut expected = from_code();
    expected
        .commands
        .push(("agenticforge frobnicate".to_owned(), Vec::new()));
    let text = format!("{}\n## `agenticforge frobnicate`\n", reference());
    assert_eq!(from_reference(&text), expected);
    assert_ne!(expected, from_code());
}

#[test]
fn cli_doc_check_catches_an_exit_code_the_code_does_not_have() {
    let mut expected = from_code();
    let last = line_starting(&format!("| {} |", expected.exit_codes.last().unwrap()));
    expected.exit_codes.push(9);
    assert_eq!(
        from_reference(&edited(&last, &format!("{last}| 9 | Invented |\n"))),
        expected
    );
    assert_ne!(expected, from_code());
}

#[test]
fn cli_doc_check_catches_a_missing_exit_code() {
    let mut expected = from_code();
    expected.exit_codes.retain(|&code| code != 1);
    assert_eq!(
        from_reference(&edited(&line_starting("| 1 |"), "")),
        expected
    );
    assert_ne!(expected, from_code());
}

#[test]
fn cli_doc_check_ignores_headings_and_tables_in_code_blocks() {
    let text = format!(
        "{}\n```markdown\n## `agenticforge frobnicate`\n\n| Flag | What it does |\n| --- | --- |\n| `--x` | x |\n```\n",
        reference()
    );
    assert_eq!(from_reference(&text), from_code());
}

#[test]
fn cli_doc_check_ignores_tables_with_other_headers() {
    let text = format!(
        "{}\n## `agenticforge frobnicate`\n\n| Example | Result |\n| --- | --- |\n| `--x` | x |\n",
        reference()
    );
    assert_eq!(
        from_reference(&text).commands.last(),
        Some(&("agenticforge frobnicate".to_owned(), Vec::new()))
    );
}

#[test]
#[should_panic(expected = "a flag must be one code span")]
fn cli_doc_check_rejects_a_flag_that_is_not_a_code_span() {
    from_reference(&edited("| `--version` |", "| --version |"));
}

#[test]
#[should_panic(expected = "an exit code must be a number")]
fn cli_doc_check_rejects_an_exit_code_that_is_not_a_number() {
    from_reference(&edited("| 2 |", "| two |"));
}
