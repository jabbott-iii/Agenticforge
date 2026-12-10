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

//! The `doctrina` MCP server, which `agenticforge mcp doctrina` runs: tools that list, read, and
//! search the rules and skills of Doctrina that the binary carries (`docs/subsystems/mcp.md`,
//! "The `doctrina` server").
//!
//! Each tool reads only the catalog compiled into the binary, so an agent can look up a rule or a
//! skill that its project hasn't installed, and no tool reads a file or opens a connection. The
//! tools cover Doctrina's rules and skills only. Agenticforge's own agents and MCP servers, this
//! one included, are modules, which `agenticforge list` shows.
//!
//! The runtime checks only that the arguments are an object, and a client may not hold an agent to
//! a tool's input schema, so each tool checks its own arguments and refuses one it doesn't know.

use std::fmt::Write as _;

use crate::catalog::{self, Entry, Kind, Module, ModuleKind, Retired};
use crate::formats::json::Value;
use crate::mcp::{Args, Tool, ToolError};

/// The module's description, which `src/modules.rs` lists.
pub(crate) const MODULE: Module = Module {
    name: "doctrina",
    version: "0.1.1",
    summary: "Lists, reads, and searches Doctrina's rules and skills for agents",
    kind: ModuleKind::McpServer,
    tools: TOOLS,
};

/// The longest `query` that `search` takes, in characters. Doctrina wraps its lines at 100
/// columns, so a longer query could match only a long table row.
const MAX_QUERY_CHARS: usize = 1_000;

/// The most matching lines that `search` shows for one entry. It counts the rest, so the result
/// stays short when a query matches most lines, and `get_entry` gives the whole text.
const MAX_LINES_PER_ENTRY: usize = 5;

/// The most characters of one line that `search` shows. It cuts a longer line, such as a wide
/// table row, and ends it with `…`.
const MAX_LINE_CHARS: usize = 200;

/// The tools the server serves, in the order `tools/list` gives them.
///
/// The input schemas use only `type`, `properties`, `description`, `enum`, and `required`, and
/// each tool checks the rest itself, so a client that drops other keywords gets the same answers.
const TOOLS: &[Tool] = &[
    Tool {
        name: "list_entries",
        description: "Lists the rules and skills of Doctrina that this Agenticforge carries, one \
                      to a line: each one's number, kind, name, and summary. Give \"kind\" to list \
                      only the rules or only the skills.",
        input_schema: r#"{"type": "object", "properties": {"kind": {"type": "string", "enum": ["rule", "skill"], "description": "List only the entries of this kind"}}}"#,
        call: |_, args| list_entries(catalog::ENTRIES, args),
    },
    Tool {
        name: "get_entry",
        description: "Gives the whole text of one of Doctrina's rules or skills: a rule's \
                      Markdown file, or a skill's SKILL.md, front matter included. A skill with \
                      more files gives each one after a line \"==> <path> <==\". Name the entry by \
                      its \"number\" or its \"name\", as list_entries gives them, not both.",
        input_schema: r#"{"type": "object", "properties": {"number": {"type": "integer", "description": "The entry's number, such as 19"}, "name": {"type": "string", "description": "The entry's name, such as \"rust\""}}}"#,
        call: |_, args| get_entry(catalog::ENTRIES, catalog::RETIRED, args),
    },
    Tool {
        name: "search",
        description: "Finds the rules and skills of Doctrina whose name or text contains \
                      \"query\", ignoring case. Gives each one as list_entries does, then up to 5 \
                      of its matching lines, each with its file and line number.",
        input_schema: r#"{"type": "object", "properties": {"query": {"type": "string", "description": "The text to find within one line, 1 to 1000 characters"}}, "required": ["query"]}"#,
        call: |_, args| search(catalog::ENTRIES, args),
    },
];

/// The rules and skills of Doctrina among `entries`: every entry that isn't a module.
fn doctrina(entries: &'static [Entry]) -> impl Iterator<Item = &'static Entry> {
    entries.iter().filter(|entry| !entry.kind.is_module())
}

/// Refuses the first argument whose name isn't in `known`. `tool` is the tool's name, and `takes`
/// says what it takes, for the message.
fn refuse_unknown(args: &Args, tool: &str, known: &[&str], takes: &str) -> Result<(), ToolError> {
    match args.names().find(|name| !known.contains(name)) {
        Some(name) => Err(ToolError::new(format!(
            "{tool} has no argument {name:?}; it takes {takes}"
        ))),
        None => Ok(()),
    }
}

/// Writes the line that gives `entry` in `list_entries` and `search`: its number, kind, name,
/// and summary.
fn write_heading(text: &mut String, entry: &Entry) {
    // Writing to a `String` can't fail.
    let _ = writeln!(
        text,
        "{} {} {}: {}",
        entry.number, entry.kind, entry.name, entry.summary
    );
}

/// `list_entries`: each rule and skill in `entries`, or only those of the `kind` asked for.
fn list_entries(entries: &'static [Entry], args: &Args) -> Result<String, ToolError> {
    refuse_unknown(args, "list_entries", &["kind"], r#"only "kind""#)?;
    let kind = match args.get("kind").map(Value::as_str) {
        None => None,
        Some(Some("rule")) => Some(Kind::Rule),
        Some(Some("skill")) => Some(Kind::Skill),
        Some(_) => return Err(ToolError::new(r#""kind" must be "rule" or "skill""#)),
    };
    let mut text = String::new();
    for entry in doctrina(entries).filter(|entry| kind.is_none_or(|kind| entry.kind == kind)) {
        write_heading(&mut text, entry);
    }
    Ok(text)
}

/// `get_entry`: the whole text of the rule or skill in `entries` with the `number` or the `name`
/// asked for. `retired` holds the numbers whose entries left the catalog.
fn get_entry(
    entries: &'static [Entry],
    retired: &'static [Retired],
    args: &Args,
) -> Result<String, ToolError> {
    refuse_unknown(
        args,
        "get_entry",
        &["number", "name"],
        r#""number" or "name""#,
    )?;
    let entry = match (args.get("number"), args.get("name")) {
        (Some(number), None) => by_number(entries, retired, number)?,
        (None, Some(name)) => by_name(entries, name)?,
        (Some(_), Some(_)) => return Err(ToolError::new(r#"give "number" or "name", not both"#)),
        (None, None) => {
            return Err(ToolError::new(r#"give the entry's "number" or its "name""#));
        }
    };
    Ok(whole_text(entry))
}

/// The rule or skill whose number is `number`.
fn by_number(
    entries: &'static [Entry],
    retired: &'static [Retired],
    number: &Value,
) -> Result<&'static Entry, ToolError> {
    let Some(number) = number
        .as_u64()
        .and_then(|number| u32::try_from(number).ok())
    else {
        return Err(ToolError::new(
            r#""number" must be a whole number from 0 to 4294967295"#,
        ));
    };
    let entry = catalog::find_in(entries, retired, number).map_err(|error| {
        ToolError::new(format!("{error}; call list_entries to see each number"))
    })?;
    if entry.kind.is_module() {
        return Err(ToolError::new(format!(
            "number {} is the {} {}, not a rule or a skill; call list_entries to see each number",
            entry.number, entry.kind, entry.name
        )));
    }
    Ok(entry)
}

/// The rule or skill whose name is `name`. A rule and a skill may share a name, since each kind
/// has its own, so a name that is both is refused with both numbers.
fn by_name(entries: &'static [Entry], name: &Value) -> Result<&'static Entry, ToolError> {
    let Some(name) = name.as_str() else {
        return Err(ToolError::new(r#""name" must be a string"#));
    };
    let mut named = doctrina(entries).filter(|entry| entry.name == name);
    match (named.next(), named.next()) {
        (Some(entry), None) => Ok(entry),
        (None, _) => Err(ToolError::new(format!(
            "no rule or skill is named {name:?}; call list_entries to see each name"
        ))),
        (Some(first), Some(second)) => Err(ToolError::new(format!(
            "{name:?} names both the {} numbered {} and the {} numbered {}; give \"number\" \
             instead",
            first.kind, first.number, second.kind, second.number
        ))),
    }
}

/// The whole text of `entry`: its one file's text, or, when it has more than one, each file after
/// a line `==> <path> <==`, as `head` writes several files, its main file first and the others
/// in the order of their paths.
fn whole_text(entry: &Entry) -> String {
    if let [file] = entry.files {
        return file.text.to_owned();
    }
    let main = entry.main_file();
    let others = entry
        .files
        .iter()
        .filter(|file| main.is_none_or(|main| file.path != main.path));
    let mut text = String::new();
    for file in main.into_iter().chain(others) {
        if !text.is_empty() {
            text.push('\n');
        }
        // Writing to a `String` can't fail.
        let _ = writeln!(text, "==> {} <==", file.path);
        text.push_str(file.text);
        if !file.text.ends_with('\n') {
            text.push('\n');
        }
    }
    text
}

/// `search`: each rule and skill in `entries` whose name or text contains `query`, ignoring
/// case, with up to [`MAX_LINES_PER_ENTRY`] of its matching lines and the count of the rest.
fn search(entries: &'static [Entry], args: &Args) -> Result<String, ToolError> {
    refuse_unknown(args, "search", &["query"], r#"only "query""#)?;
    let query = match args.get("query").map(Value::as_str) {
        Some(Some(query)) => query,
        Some(None) => return Err(ToolError::new(r#""query" must be a string"#)),
        None => return Err(ToolError::new(r#"give the text to find as "query""#)),
    };
    if query.is_empty() {
        return Err(ToolError::new(r#""query" is empty; give the text to find"#));
    }
    if query.chars().count() > MAX_QUERY_CHARS {
        return Err(ToolError::new(format!(
            "\"query\" is longer than {MAX_QUERY_CHARS} characters"
        )));
    }
    let lowercase = query.to_lowercase();
    let mut text = String::new();
    for entry in doctrina(entries) {
        let mut shown = Vec::with_capacity(MAX_LINES_PER_ENTRY);
        let mut more = 0_usize;
        for file in entry.files {
            for (number, line) in (1_usize..).zip(file.text.lines()) {
                if !line.to_lowercase().contains(&lowercase) {
                    continue;
                }
                if shown.len() < MAX_LINES_PER_ENTRY {
                    shown.push((file.path, number, line));
                } else {
                    more += 1;
                }
            }
        }
        if shown.is_empty() && !entry.name.to_lowercase().contains(&lowercase) {
            continue;
        }
        write_heading(&mut text, entry);
        // Writing to a `String` can't fail.
        for (path, number, line) in shown {
            let (start, cut) = cut_line(line);
            let _ = writeln!(text, "  {path}:{number}: {start}{cut}");
        }
        if more > 0 {
            let _ = writeln!(text, "  … and {more} more");
        }
    }
    if text.is_empty() {
        return Ok(format!("No rule or skill contains {query:?}.\n"));
    }
    Ok(text)
}

/// The first [`MAX_LINE_CHARS`] characters of `line`, and `…` when it had more.
fn cut_line(line: &str) -> (&str, &str) {
    match line.char_indices().nth(MAX_LINE_CHARS) {
        // `char_indices` gives the start of a character, so the slice ends on a boundary.
        Some((end, _)) => (&line[..end], "…"),
        None => (line, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::File;
    use crate::formats::json;
    use crate::mcp::Context;

    const fn entry(
        number: u32,
        kind: Kind,
        name: &'static str,
        summary: &'static str,
        files: &'static [File],
    ) -> Entry {
        Entry {
            number,
            kind,
            name,
            summary,
            paths: &[],
            files,
        }
    }

    const fn file(path: &'static str, text: &'static str) -> File {
        File { path, text }
    }

    /// A catalog with a rule, a skill of several files, a rule and a skill of one name, a module
    /// whose text mentions Rust, and a retired number between them.
    static ENTRIES: &[Entry] = &[
        entry(
            1,
            Kind::Rule,
            "rust",
            "how to write Rust",
            &[file(
                "rust.md",
                "# Rust\n\nWrite Rust as a senior engineer.\nRun `cargo fmt` on each change.\n",
            )],
        ),
        entry(
            3,
            Kind::Skill,
            "next-task",
            "Pick the next task",
            &[
                file("1-steps.md", "Step one: pick the task.\nStep two: do it."),
                file(
                    "SKILL.md",
                    "---\nname: next-task\n---\n\n# Work the next task\n",
                ),
                file("scripts/pick.sh", "echo pick\n"),
            ],
        ),
        entry(
            4,
            Kind::Rule,
            "review",
            "how to look at a change",
            &[file(
                "review.md",
                "Check the diff.\nCHECK the tests.\nThen the docs.\ncheck the names.\n\
                 Check the errors.\nCheck the logs.\nCheck the links.\nCheck twice.\n",
            )],
        ),
        entry(
            5,
            Kind::Skill,
            "review",
            "Review a change",
            &[file(
                "SKILL.md",
                "# Review\n\nWrite a RÉSUMÉ of the change.\n",
            )],
        ),
        entry(
            6,
            Kind::McpServer,
            "doctrina",
            "Serves rules",
            &[file("README.md", "# doctrina\n\nServes the Rust rule.\n")],
        ),
    ];

    static RETIRED: &[Retired] = &[Retired {
        number: 2,
        kind: Kind::Rule,
        name: "c",
    }];

    /// The arguments in `json`, an object.
    fn args(json: &str) -> Args {
        let Ok(Value::Object(members)) = json::parse(json.as_bytes()) else {
            panic!("{json} isn't an object");
        };
        Args::from(members)
    }

    fn list(json: &str) -> Result<String, ToolError> {
        list_entries(ENTRIES, &args(json))
    }

    fn get(json: &str) -> Result<String, ToolError> {
        get_entry(ENTRIES, RETIRED, &args(json))
    }

    fn find(json: &str) -> Result<String, ToolError> {
        search(ENTRIES, &args(json))
    }

    fn error(message: &str) -> Result<String, ToolError> {
        Err(ToolError::new(message))
    }

    /// Calls the server's tool `name`, as `agenticforge mcp doctrina` does. The tools read no
    /// project, so the root is one that doesn't exist.
    fn call(name: &str, json: &str) -> Result<String, ToolError> {
        let tool = MODULE.tools.iter().find(|tool| tool.name == name).unwrap();
        (tool.call)(&Context::new("no-such-project"), &args(json))
    }

    #[test]
    fn serves_its_three_tools_in_order() {
        let server = MODULE.server().unwrap();
        assert_eq!((server.name, server.version), ("doctrina", "0.1.1"));
        let names: Vec<&str> = server.tools.iter().map(|tool| tool.name).collect();
        assert_eq!(names, ["list_entries", "get_entry", "search"]);
        assert_eq!(server.check(), Ok(()));
    }

    #[test]
    fn the_descriptions_name_the_search_limits() {
        assert!(TOOLS[2].description.contains(&format!(
            " up to {MAX_LINES_PER_ENTRY} of its matching lines"
        )));
        assert!(
            TOOLS[2]
                .input_schema
                .contains(&format!(", 1 to {MAX_QUERY_CHARS} characters\""))
        );
    }

    #[test]
    fn list_entries_gives_every_rule_and_skill_and_no_module() {
        assert_eq!(
            list("{}").as_deref(),
            Ok("1 rule rust: how to write Rust\n\
                3 skill next-task: Pick the next task\n\
                4 rule review: how to look at a change\n\
                5 skill review: Review a change\n")
        );
    }

    #[test]
    fn list_entries_with_a_kind_gives_only_that_kind() {
        assert_eq!(
            list(r#"{"kind": "rule"}"#).as_deref(),
            Ok("1 rule rust: how to write Rust\n4 rule review: how to look at a change\n")
        );
        assert_eq!(
            list(r#"{"kind": "skill"}"#).as_deref(),
            Ok("3 skill next-task: Pick the next task\n5 skill review: Review a change\n")
        );
    }

    #[test]
    fn list_entries_with_a_kind_that_has_no_entries_gives_nothing() {
        static ONLY_RULES: &[Entry] = &[entry(1, Kind::Rule, "rust", "Rust", &[])];
        assert_eq!(
            list_entries(ONLY_RULES, &args(r#"{"kind": "skill"}"#)).as_deref(),
            Ok("")
        );
    }

    #[test]
    fn list_entries_refuses_any_other_kind() {
        for kind in [
            r#""agent""#,
            r#""mcp-server""#,
            r#""Rule""#,
            r#""""#,
            "7",
            "null",
            r#"["rule"]"#,
        ] {
            assert_eq!(
                list(&format!(r#"{{"kind": {kind}}}"#)),
                error(r#""kind" must be "rule" or "skill""#),
                "{kind}"
            );
        }
    }

    #[test]
    fn list_entries_refuses_an_argument_it_does_not_know() {
        assert_eq!(
            list(r#"{"kind": "rule", "kinds": "rule"}"#),
            error(r#"list_entries has no argument "kinds"; it takes only "kind""#)
        );
    }

    #[test]
    fn list_entries_gives_each_of_doctrina_s_rules_and_skills_in_the_binary() {
        let text = call("list_entries", "{}").unwrap();
        let expected: Vec<String> = catalog::ENTRIES
            .iter()
            .filter(|entry| matches!(entry.kind, Kind::Rule | Kind::Skill))
            .map(|entry| {
                format!(
                    "{} {} {}: {}",
                    entry.number, entry.kind, entry.name, entry.summary
                )
            })
            .collect();
        assert_eq!(text.lines().collect::<Vec<_>>(), expected);
        let first = catalog::find(1).unwrap();
        assert_eq!(
            text.lines().next(),
            Some(format!("1 rule android: {}", first.summary).as_str())
        );
        assert!(!text.contains(" mcp-server doctrina: "), "{text}");
    }

    #[test]
    fn get_entry_by_number_gives_a_rule_s_file() {
        assert_eq!(
            get(r#"{"number": 1}"#).as_deref(),
            Ok("# Rust\n\nWrite Rust as a senior engineer.\nRun `cargo fmt` on each change.\n")
        );
    }

    #[test]
    fn get_entry_gives_each_file_of_a_skill_after_its_path_with_skill_md_first() {
        let expected = "==> SKILL.md <==\n\
                        ---\nname: next-task\n---\n\n# Work the next task\n\
                        \n\
                        ==> 1-steps.md <==\n\
                        Step one: pick the task.\nStep two: do it.\n\
                        \n\
                        ==> scripts/pick.sh <==\n\
                        echo pick\n";
        assert_eq!(get(r#"{"name": "next-task"}"#).as_deref(), Ok(expected));
        assert_eq!(get(r#"{"number": 3}"#).as_deref(), Ok(expected));
    }

    #[test]
    fn get_entry_gives_the_files_in_order_when_the_index_lacks_the_main_file() {
        static WITHOUT_MAIN: &[Entry] = &[entry(
            7,
            Kind::Skill,
            "loose",
            "Loose",
            &[file("a.md", "a\n"), file("b.md", "")],
        )];
        assert_eq!(
            get_entry(WITHOUT_MAIN, &[], &args(r#"{"number": 7}"#)).as_deref(),
            Ok("==> a.md <==\na\n\n==> b.md <==\n\n")
        );
    }

    #[test]
    fn get_entry_refuses_a_number_that_is_not_a_rule_or_a_skill() {
        let cases = [
            (
                "6",
                "number 6 is the mcp-server doctrina, not a rule or a skill; call list_entries to \
                 see each number",
            ),
            (
                "2",
                "number 2 belonged to the rule c, which was removed from the catalog; call \
                 list_entries to see each number",
            ),
            (
                "0",
                "no entry has the number 0; call list_entries to see each number",
            ),
            (
                "7",
                "no entry has the number 7; call list_entries to see each number",
            ),
            (
                "4294967295",
                "no entry has the number 4294967295; call list_entries to see each number",
            ),
        ];
        for (number, message) in cases {
            assert_eq!(
                get(&format!(r#"{{"number": {number}}}"#)),
                error(message),
                "{number}"
            );
        }
    }

    #[test]
    fn get_entry_refuses_a_number_that_is_not_a_whole_number_in_range() {
        for number in [
            "-1",
            "1.0",
            "1.5",
            "1e0",
            r#""1""#,
            "null",
            "true",
            "4294967296",
            "18446744073709551615",
        ] {
            assert_eq!(
                get(&format!(r#"{{"number": {number}}}"#)),
                error(r#""number" must be a whole number from 0 to 4294967295"#),
                "{number}"
            );
        }
    }

    #[test]
    fn get_entry_refuses_a_name_that_is_not_one_rule_or_skill() {
        for name in ["c", "Rust", "rust ", "", "doctrina"] {
            assert_eq!(
                get(&format!(r#"{{"name": {name:?}}}"#)),
                Err(ToolError::new(format!(
                    "no rule or skill is named {name:?}; call list_entries to see each name"
                ))),
                "{name:?}"
            );
        }
        assert_eq!(
            get(r#"{"name": "review"}"#),
            error(
                r#""review" names both the rule numbered 4 and the skill numbered 5; give "number" instead"#
            )
        );
        for name in ["1", "null", r#"["rust"]"#] {
            assert_eq!(
                get(&format!(r#"{{"name": {name}}}"#)),
                error(r#""name" must be a string"#),
                "{name}"
            );
        }
    }

    #[test]
    fn get_entry_needs_a_number_or_a_name_and_nothing_else() {
        assert_eq!(
            get(r#"{"number": 1, "name": "rust"}"#),
            error(r#"give "number" or "name", not both"#)
        );
        assert_eq!(
            get("{}"),
            error(r#"give the entry's "number" or its "name""#)
        );
        assert_eq!(
            get(r#"{"number": 1, "id": 1}"#),
            error(r#"get_entry has no argument "id"; it takes "number" or "name""#)
        );
    }

    #[test]
    fn get_entry_gives_the_main_file_of_doctrina_s_entries_in_the_binary() {
        for (json, number) in [(r#"{"number": 19}"#, 19), (r#"{"name": "next-task"}"#, 33)] {
            let entry = catalog::find(number).unwrap();
            assert_eq!(entry.files.len(), 1, "{}", entry.name);
            assert_eq!(
                call("get_entry", json).as_deref(),
                Ok(entry.main_file().unwrap().text),
                "{json}"
            );
        }
        assert_eq!(
            call("get_entry", r#"{"number": 39}"#),
            error(
                "number 39 is the mcp-server doctrina, not a rule or a skill; call list_entries \
                 to see each number"
            )
        );
    }

    #[test]
    fn search_gives_each_matching_line_with_its_file_and_number_ignoring_case() {
        assert_eq!(
            find(r#"{"query": "RUST"}"#).as_deref(),
            Ok("1 rule rust: how to write Rust\n  \
                rust.md:1: # Rust\n  \
                rust.md:3: Write Rust as a senior engineer.\n")
        );
        assert_eq!(
            find(r#"{"query": "pick"}"#).as_deref(),
            Ok("3 skill next-task: Pick the next task\n  \
                1-steps.md:1: Step one: pick the task.\n  \
                scripts/pick.sh:1: echo pick\n")
        );
    }

    #[test]
    fn search_ignores_the_case_of_letters_outside_ascii() {
        assert_eq!(
            find(r#"{"query": "résumé"}"#).as_deref(),
            Ok("5 skill review: Review a change\n  SKILL.md:3: Write a RÉSUMÉ of the change.\n")
        );
    }

    #[test]
    fn search_gives_an_entry_whose_name_matches_without_lines() {
        assert_eq!(
            find(r#"{"query": "REVI"}"#).as_deref(),
            Ok("4 rule review: how to look at a change\n\
                5 skill review: Review a change\n  \
                SKILL.md:1: # Review\n")
        );
    }

    #[test]
    fn search_shows_five_lines_of_an_entry_and_counts_the_rest() {
        assert_eq!(
            find(r#"{"query": "check"}"#).as_deref(),
            Ok("4 rule review: how to look at a change\n  \
                review.md:1: Check the diff.\n  \
                review.md:2: CHECK the tests.\n  \
                review.md:4: check the names.\n  \
                review.md:5: Check the errors.\n  \
                review.md:6: Check the logs.\n  \
                … and 2 more\n")
        );
    }

    #[test]
    fn search_cuts_a_line_after_200_characters() {
        let whole = "é".repeat(MAX_LINE_CHARS);
        let long = format!("{whole}x");
        let text: &'static str = Box::leak(format!("{whole}\n{long}\n").into_boxed_str());
        let files: &'static [File] = Box::leak(Box::new([file("wide.md", text)]));
        let entries: &'static [Entry] =
            Box::leak(Box::new([entry(1, Kind::Rule, "wide", "Wide", files)]));
        assert_eq!(
            search(entries, &args(r#"{"query": "é"}"#)),
            Ok(format!(
                "1 rule wide: Wide\n  wide.md:1: {whole}\n  wide.md:2: {whole}…\n"
            ))
        );
    }

    #[test]
    fn search_says_when_no_rule_or_skill_matches() {
        assert_eq!(
            find(r#"{"query": "zebra"}"#).as_deref(),
            Ok("No rule or skill contains \"zebra\".\n")
        );
        // Only the module's name and text hold these, and modules aren't searched.
        for query in ["doctrina", "Serves"] {
            assert_eq!(
                find(&format!(r#"{{"query": {query:?}}}"#)),
                Ok(format!("No rule or skill contains {query:?}.\n")),
                "{query}"
            );
        }
    }

    #[test]
    fn search_takes_a_query_of_up_to_1000_characters() {
        let longest = "é".repeat(MAX_QUERY_CHARS);
        assert_eq!(
            find(&format!(r#"{{"query": "{longest}"}}"#)),
            Ok(format!("No rule or skill contains {longest:?}.\n"))
        );
        assert_eq!(
            find(&format!(r#"{{"query": "{longest}é"}}"#)),
            error(r#""query" is longer than 1000 characters"#)
        );
    }

    #[test]
    fn search_refuses_a_query_that_is_missing_empty_or_not_a_string() {
        assert_eq!(find("{}"), error(r#"give the text to find as "query""#));
        assert_eq!(
            find(r#"{"query": ""}"#),
            error(r#""query" is empty; give the text to find"#)
        );
        for query in ["7", "null", r#"["rust"]"#] {
            assert_eq!(
                find(&format!(r#"{{"query": {query}}}"#)),
                error(r#""query" must be a string"#),
                "{query}"
            );
        }
        assert_eq!(
            find(r#"{"query": "rust", "limit": 3}"#),
            error(r#"search has no argument "limit"; it takes only "query""#)
        );
    }

    #[test]
    fn search_finds_doctrina_s_rules_in_the_binary() {
        let text = call("search", r#"{"query": "UNSAFE_OP_IN_UNSAFE_FN"}"#).unwrap();
        let rust = catalog::find(19).unwrap();
        let (number, line) = (1..)
            .zip(rust.files[0].text.lines())
            .find(|(_, line)| line.contains("unsafe_op_in_unsafe_fn"))
            .unwrap();
        let expected = format!(
            "19 rule rust: {}\n  rust.md:{number}: {line}\n",
            rust.summary
        );
        assert!(text.contains(&expected), "{text}");
        assert!(!text.contains("mcp-server"), "{text}");
    }
}
