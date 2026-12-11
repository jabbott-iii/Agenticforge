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

//! The `roadmap` MCP server, which `agenticforge mcp roadmap` runs: tools that read the roadmap
//! and the decision records of the project it serves, kept as Doctrina's `roadmap-and-docs.md`
//! rule describes (`docs/subsystems/mcp.md`, "The `roadmap` server").
//!
//! The server reads two fixed layouts and no other, the maintainer's choice on 2026-12-10: the
//! roadmap in `docs/roadmap.md`, and the decision records in `docs/adr/`, one file each, or, when
//! that folder is missing, in `docs/decisions.md`. It reads them under the root that
//! `agenticforge mcp roadmap --root <dir>` names, or the current folder, only through
//! `install::Project`, which refuses symbolic links and reads at most 1 MiB of a file. No tool
//! writes a file or opens a connection.
//!
//! [`tasks`] reads the tasks of a roadmap, and [`decisions`] finds a decision record. Each tool
//! reads the files again when it is called, so an agent sees the roadmap as it is, even after it
//! ticks a task. The runtime checks only that the arguments are an object, so each tool checks
//! its own and refuses one it doesn't know.

mod decisions;
mod tasks;

use std::fmt::Write as _;

use decisions::DecisionId;
use tasks::{Roadmap, StateKind, Task};

use crate::catalog::{Module, ModuleKind};
use crate::formats::json::Value;
use crate::install::{self, MAX_SHARED_FILE, Project, RelPath};
use crate::mcp::{Args, Tool, ToolError};

/// The module's description, which `src/modules.rs` lists.
pub(crate) const MODULE: Module = Module {
    name: "roadmap",
    version: "0.1.1",
    summary: "Reads a project's roadmap tasks and decision records for agents",
    kind: ModuleKind::McpServer,
    tools: TOOLS,
};

/// Where the roadmap is, under the project's root.
const ROADMAP: &str = "docs/roadmap.md";

/// The folder of decision records, one file each, under the project's root.
const ADR_FOLDER: &str = "docs/adr";

/// The file of decision records, one section each, which the server reads when [`ADR_FOLDER`] is
/// missing.
const DECISIONS_FILE: &str = "docs/decisions.md";

/// The longest ID or milestone that a tool takes, in characters. IDs such as `M12.34` and
/// `ADR-0123` are far shorter, and the limit keeps an error that quotes one short.
const MAX_ID_CHARS: usize = 100;

/// The tools the server serves, in the order `tools/list` gives them.
///
/// The input schemas use only `type`, `properties`, `description`, `enum`, `required`, and, for
/// the tool with no arguments, `additionalProperties`, as MCP recommends for one (MCP-SPEC in
/// `docs/specs.md`). Each tool checks the rest itself, so a client that drops a keyword gets the
/// same answers.
const TOOLS: &[Tool] = &[
    Tool {
        name: "next_task",
        description: "Gives the first task of the project's docs/roadmap.md that isn't ticked and \
                      whose Depends tasks are all ticked: its ID, its line, and its whole text. \
                      When no task is unblocked, says which tasks the first unticked one waits on.",
        input_schema: r#"{"type": "object", "additionalProperties": false}"#,
        call: |context, args| next_task(&Project::new(context.root()), args),
    },
    Tool {
        name: "get_task",
        description: "Gives one task of the project's docs/roadmap.md by its \"id\": whether it \
                      is ticked, unblocked, or blocked and by which tasks, its line, and its \
                      whole text.",
        input_schema: r#"{"type": "object", "properties": {"id": {"type": "string", "description": "The task's ID, such as \"M1.2\""}}, "required": ["id"]}"#,
        call: |context, args| get_task(&Project::new(context.root()), args),
    },
    Tool {
        name: "list_tasks",
        description: "Lists the tasks of the project's docs/roadmap.md, one to a line: each \
                      one's ID and title, then whether it is ticked, unblocked, or blocked and by \
                      which tasks. Give \"milestone\" or \"state\" to list only some.",
        input_schema: r#"{"type": "object", "properties": {"milestone": {"type": "string", "description": "List only the tasks under this milestone's heading, such as \"M2\""}, "state": {"type": "string", "enum": ["ticked", "unblocked", "blocked"], "description": "List only the tasks in this state"}}}"#,
        call: |context, args| list_tasks(&Project::new(context.root()), args),
    },
    Tool {
        name: "get_decision",
        description: "Gives the whole text of one decision record of the project by its \"id\": \
                      the file docs/adr/<number>-<title>.md, or, when docs/adr/ is missing, the \
                      section of docs/decisions.md whose heading starts with the ID.",
        input_schema: r#"{"type": "object", "properties": {"id": {"type": "string", "description": "The record's ID, such as \"ADR-0008\""}}, "required": ["id"]}"#,
        call: |context, args| get_decision(&Project::new(context.root()), args),
    },
];

/// `path`, one of this module's own paths, as a path in the project. A test checks that each is
/// one that [`RelPath::fixed`] accepts.
fn fixed(path: &'static str) -> Result<RelPath, ToolError> {
    RelPath::fixed(path).map_err(|error| {
        ToolError::new(format!(
            "the roadmap server's path {path:?} is refused, which is a bug in Agenticforge: \
             {error}"
        ))
    })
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

/// The string argument `name`, or `None` when the client didn't send it.
fn text_argument<'a>(args: &'a Args, name: &str) -> Result<Option<&'a str>, ToolError> {
    let Some(value) = args.get(name) else {
        return Ok(None);
    };
    let Some(text) = value.as_str() else {
        return Err(ToolError::new(format!("{name:?} must be a string")));
    };
    if text.is_empty() || text.chars().nth(MAX_ID_CHARS).is_some() {
        return Err(ToolError::new(format!(
            "{name:?} must be 1 to {MAX_ID_CHARS} characters"
        )));
    }
    Ok(Some(text))
}

/// The message for an error of [`Project::read`] or [`Project::list`], in words that fit a
/// server that only reads.
fn unreadable(error: &install::Error) -> ToolError {
    ToolError::new(match error {
        install::Error::SymbolicLink(path) => {
            format!("\"{path}\" is a symbolic link, which the roadmap server doesn't follow")
        }
        install::Error::TooLarge(path) => format!(
            "\"{path}\" is larger than {MAX_SHARED_FILE} bytes, the most the roadmap server reads \
             of a file"
        ),
        install::Error::NotUtf8(path) => format!("\"{path}\" isn't UTF-8 text"),
        install::Error::Io { source, .. } => format!("{error}: {source}"),
        install::Error::NotAFolder(_)
        | install::Error::NotAFile(_)
        | install::Error::CaseClash { .. }
        | install::Error::Exists(_)
        | install::Error::Missing(_)
        | install::Error::Changed(_)
        | install::Error::Markers(_)
        | install::Error::Config { .. }
        | install::Error::Entry { .. }
        | install::Error::Overlap(..)
        | install::Error::TemporaryNamesTaken(_) => error.to_string(),
    })
}

/// Reads the roadmap of `project`, then calls `answer` with its tasks.
///
/// # Errors
///
/// When the roadmap is missing or can't be read, its tasks can't be read, or it has none, and
/// whatever `answer` returns.
fn with_roadmap(
    project: &Project,
    answer: impl FnOnce(&Roadmap<'_>) -> Result<String, ToolError>,
) -> Result<String, ToolError> {
    let text = match project.read(&fixed(ROADMAP)?) {
        Ok(Some(text)) => text,
        Ok(None) => {
            return Err(ToolError::new(format!(
                "found no {ROADMAP} under the project root \"{}\"; the roadmap server reads a \
                 roadmap there, kept as Doctrina's roadmap-and-docs.md rule describes",
                project.root().display()
            )));
        }
        Err(error) => return Err(unreadable(&error)),
    };
    let roadmap = tasks::parse(&text)
        .map_err(|error| ToolError::new(format!("can't read the tasks of {ROADMAP}: {error}")))?;
    if roadmap.tasks().is_empty() {
        return Err(ToolError::new(format!(
            "{ROADMAP} has no tasks; the roadmap server reads each line that starts with \
             \"- [ ] **<ID> — <title>**\", or \"- [x]\" for a ticked one"
        )));
    }
    answer(&roadmap)
}

/// What `next_task` and `get_task` give for `task`: its state and line, then its text.
fn described(roadmap: &Roadmap<'_>, task: &Task<'_>) -> String {
    format!(
        "{} is {}; it starts on line {} of {ROADMAP}.\n\n{}\n",
        task.id,
        roadmap.state(task),
        task.line,
        task.text
    )
}

/// `next_task`: the first unblocked task of `project`'s roadmap.
fn next_task(project: &Project, args: &Args) -> Result<String, ToolError> {
    refuse_unknown(args, "next_task", &[], "no arguments")?;
    with_roadmap(project, |roadmap| {
        if let Some(task) = roadmap.next() {
            return Ok(described(roadmap, task));
        }
        Ok(match roadmap.tasks().iter().find(|task| !task.ticked) {
            Some(first) => format!(
                "No task of {ROADMAP} is unblocked. The first unticked task, {}, is {}.\n",
                first.id,
                roadmap.state(first)
            ),
            None => format!("Every task of {ROADMAP} is ticked.\n"),
        })
    })
}

/// `get_task`: the task of `project`'s roadmap with the `id` asked for.
fn get_task(project: &Project, args: &Args) -> Result<String, ToolError> {
    refuse_unknown(args, "get_task", &["id"], r#"only "id""#)?;
    let Some(id) = text_argument(args, "id")? else {
        return Err(ToolError::new(
            r#"get_task needs "id", a task's ID such as "M1.2""#,
        ));
    };
    with_roadmap(project, |roadmap| match roadmap.find(id) {
        Some(task) => Ok(described(roadmap, task)),
        None => Err(ToolError::new(format!(
            "{ROADMAP} has no task {id:?}; list_tasks gives each task's ID"
        ))),
    })
}

/// `list_tasks`: each task of `project`'s roadmap, or those of the `milestone` or in the `state`
/// asked for.
fn list_tasks(project: &Project, args: &Args) -> Result<String, ToolError> {
    refuse_unknown(
        args,
        "list_tasks",
        &["milestone", "state"],
        r#"only "milestone" and "state""#,
    )?;
    let milestone = text_argument(args, "milestone")?;
    let state = match args.get("state").map(Value::as_str) {
        None => None,
        Some(name) => Some(
            StateKind::ALL
                .into_iter()
                .find(|kind| name == Some(kind.name()))
                .ok_or_else(|| {
                    ToolError::new(r#""state" must be "ticked", "unblocked", or "blocked""#)
                })?,
        ),
    };
    with_roadmap(project, |roadmap| {
        if let Some(milestone) = milestone {
            let milestones = roadmap.milestones();
            if !milestones.contains(&milestone) {
                return Err(ToolError::new(format!(
                    "{ROADMAP} has no milestone {milestone:?} with tasks; its milestones are {}",
                    milestones.join(", ")
                )));
            }
        }
        let mut text = String::new();
        for task in roadmap.tasks() {
            let task_state = roadmap.state(task);
            if milestone.is_none_or(|milestone| task.milestone == Some(milestone))
                && state.is_none_or(|kind| task_state.kind() == kind)
            {
                // Writing to a `String` can't fail.
                let _ = writeln!(text, "{} — {task_state}", task.heading);
            }
        }
        if text.is_empty() {
            // Only a state leaves nothing out: each milestone checked above holds a task.
            let state = state.map_or("", StateKind::name);
            text = match milestone {
                Some(milestone) => format!("No task of milestone {milestone} is {state}.\n"),
                None => format!("No task is {state}.\n"),
            };
        }
        Ok(text)
    })
}

/// `get_decision`: the decision record of `project` with the `id` asked for, from
/// [`ADR_FOLDER`], or from [`DECISIONS_FILE`] when that folder is missing.
fn get_decision(project: &Project, args: &Args) -> Result<String, ToolError> {
    refuse_unknown(args, "get_decision", &["id"], r#"only "id""#)?;
    let Some(text) = text_argument(args, "id")? else {
        return Err(ToolError::new(
            r#"get_decision needs "id", a decision record's ID such as "ADR-0008""#,
        ));
    };
    let Some(id) = DecisionId::parse(text) else {
        return Err(ToolError::new(format!(
            "{text:?} isn't a decision record's ID: \"ADR-\" and its number, 4 to 9 digits, such \
             as \"ADR-0008\""
        )));
    };
    let folder = fixed(ADR_FOLDER)?;
    let paths = project
        .list(&folder, |name| id.names_file(name))
        .map_err(|error| unreadable(&error))?;
    match paths.as_deref() {
        None => from_decisions_file(project, id),
        Some([]) => Err(ToolError::new(format!(
            "{ADR_FOLDER} has no record {}: no file in it is named {}-<title>.md",
            id.as_str(),
            id.digits()
        ))),
        Some([path]) => match project.read(path) {
            Ok(Some(record)) => Ok(format!(
                "{} is {path}.\n\n{}\n",
                id.as_str(),
                record.trim_end()
            )),
            Ok(None) => Err(ToolError::new(format!(
                "\"{path}\" was removed while the roadmap server read it"
            ))),
            Err(error) => Err(unreadable(&error)),
        },
        Some(paths) => {
            let names: Vec<&str> = paths.iter().map(RelPath::as_str).collect();
            Err(ToolError::new(format!(
                "{ADR_FOLDER} has more than one record {}: {}; a record's number is never reused",
                id.as_str(),
                names.join(", ")
            )))
        }
    }
}

/// The record `id` from [`DECISIONS_FILE`], which the server reads when [`ADR_FOLDER`] is
/// missing.
fn from_decisions_file(project: &Project, id: DecisionId<'_>) -> Result<String, ToolError> {
    let text = match project.read(&fixed(DECISIONS_FILE)?) {
        Ok(Some(text)) => text,
        Ok(None) => {
            return Err(ToolError::new(format!(
                "found neither {ADR_FOLDER}/ nor {DECISIONS_FILE} under the project root \"{}\"; \
                 the roadmap server reads decision records from one of them",
                project.root().display()
            )));
        }
        Err(error) => return Err(unreadable(&error)),
    };
    match decisions::section(&text, id) {
        Ok(Some((line, record))) => Ok(format!(
            "{} starts on line {line} of {DECISIONS_FILE}.\n\n{record}\n",
            id.as_str()
        )),
        Ok(None) => Err(ToolError::new(format!(
            "{DECISIONS_FILE} has no record {}: no heading starts with it",
            id.as_str()
        ))),
        Err(error) => Err(ToolError::new(format!(
            "can't read the records of {DECISIONS_FILE}: {error}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::formats::json;
    use crate::mcp::Context;
    use crate::temp_project::TempProject;

    /// A roadmap with a ticked task, an unblocked one, and a blocked one, in two milestones.
    const ROADMAP_TEXT: &str = "\
# Roadmap

## M1 — First

- [x] **M1.1 — repo: start**
  - Depends: none

- [ ] **M1.2 — cli: prompt**
  - Depends: M1.1

## M2 — Second

- [ ] **M2.1 — cli: list**
  - Depends: M1.2, M9.9
";

    /// A project with [`ROADMAP_TEXT`] and nothing else.
    fn with_roadmap_text(text: &str) -> TempProject {
        let project = TempProject::new();
        project.write(ROADMAP, text);
        project
    }

    /// The arguments in `json`, an object.
    fn args(json: &str) -> Args {
        match json::parse(json.as_bytes()).unwrap() {
            Value::Object(members) => Args::from(members),
            other => panic!("not an object: {other:?}"),
        }
    }

    /// Calls the server's tool `name` on the project at `project`, as `agenticforge mcp
    /// roadmap --root <project>` does.
    fn call(project: &TempProject, name: &str, json: &str) -> Result<String, ToolError> {
        let tool = MODULE.tools.iter().find(|tool| tool.name == name).unwrap();
        (tool.call)(&Context::new(project.root()), &args(json))
    }

    fn error(message: &str) -> Result<String, ToolError> {
        Err(ToolError::new(message))
    }

    #[test]
    fn each_of_its_paths_is_one_a_project_path_can_be_and_another_is_refused() {
        for path in [ROADMAP, ADR_FOLDER, DECISIONS_FILE] {
            assert_eq!(
                fixed(path).map(|path| path.to_string()),
                Ok(path.to_owned())
            );
        }
        assert_eq!(
            fixed("docs/../roadmap.md"),
            Err(ToolError::new(
                "the roadmap server's path \"docs/../roadmap.md\" is refused, which is a bug in \
                 Agenticforge: the path part \"..\" ends with a dot"
            ))
        );
    }

    #[test]
    fn serves_its_four_tools_in_order() {
        let server = MODULE.server().unwrap();
        assert_eq!((server.name, server.version), ("roadmap", "0.1.1"));
        let names: Vec<&str> = server.tools.iter().map(|tool| tool.name).collect();
        assert_eq!(
            names,
            ["next_task", "get_task", "list_tasks", "get_decision"]
        );
        assert_eq!(server.check(), Ok(()));
    }

    #[test]
    fn next_task_gives_the_first_unblocked_task_with_its_text() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        assert_eq!(
            call(&project, "next_task", "{}"),
            Ok(
                "M1.2 is unblocked; it starts on line 8 of docs/roadmap.md.\n\n\
                - [ ] **M1.2 — cli: prompt**\n  - Depends: M1.1\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn next_task_says_what_the_first_unticked_task_waits_on_when_none_is_unblocked() {
        let project = with_roadmap_text(
            "- [x] **A — a**\n- [ ] **B — b**\n  - Depends: C, Z\n- [ ] **C — c**\n  - Depends: B\n",
        );
        assert_eq!(
            call(&project, "next_task", "{}"),
            Ok(
                "No task of docs/roadmap.md is unblocked. The first unticked task, B, is blocked \
                by C, Z (no such task).\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn next_task_says_when_every_task_is_ticked() {
        let project = with_roadmap_text("- [x] **A — a**\n- [X] **B — b**\n");
        assert_eq!(
            call(&project, "next_task", "{}"),
            Ok("Every task of docs/roadmap.md is ticked.\n".to_owned())
        );
    }

    #[test]
    fn next_task_takes_no_arguments() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        assert_eq!(
            call(&project, "next_task", r#"{"id": "M1.2"}"#),
            error(r#"next_task has no argument "id"; it takes no arguments"#)
        );
    }

    #[test]
    fn get_task_gives_each_state_with_the_task_s_text() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        assert_eq!(
            call(&project, "get_task", r#"{"id": "M1.1"}"#),
            Ok(
                "M1.1 is ticked; it starts on line 5 of docs/roadmap.md.\n\n\
                - [x] **M1.1 — repo: start**\n  - Depends: none\n"
                    .to_owned()
            )
        );
        assert_eq!(
            call(&project, "get_task", r#"{"id": "M2.1"}"#),
            Ok(
                "M2.1 is blocked by M1.2, M9.9 (no such task); it starts on line 13 of \
                docs/roadmap.md.\n\n- [ ] **M2.1 — cli: list**\n  - Depends: M1.2, M9.9\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn get_task_refuses_an_id_no_task_has() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        assert_eq!(
            call(&project, "get_task", r#"{"id": "m1.2"}"#),
            error(r#"docs/roadmap.md has no task "m1.2"; list_tasks gives each task's ID"#)
        );
        assert_eq!(
            call(&project, "get_task", r#"{"id": "M1.2\n"}"#),
            error(r#"docs/roadmap.md has no task "M1.2\n"; list_tasks gives each task's ID"#)
        );
    }

    #[test]
    fn get_task_checks_its_arguments() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        let longest = "a".repeat(MAX_ID_CHARS);
        let too_long = "é".repeat(MAX_ID_CHARS + 1);
        let cases = [
            (
                "{}",
                r#"get_task needs "id", a task's ID such as "M1.2""#.to_owned(),
            ),
            (r#"{"id": 12}"#, r#""id" must be a string"#.to_owned()),
            (r#"{"id": null}"#, r#""id" must be a string"#.to_owned()),
            (
                r#"{"id": ""}"#,
                r#""id" must be 1 to 100 characters"#.to_owned(),
            ),
            (
                &format!(r#"{{"id": "{too_long}"}}"#),
                r#""id" must be 1 to 100 characters"#.to_owned(),
            ),
            (
                &format!(r#"{{"id": "{longest}"}}"#),
                format!("docs/roadmap.md has no task {longest:?}; list_tasks gives each task's ID"),
            ),
            (
                r#"{"id": "M1.2", "name": "x"}"#,
                r#"get_task has no argument "name"; it takes only "id""#.to_owned(),
            ),
        ];
        for (json, message) in cases {
            assert_eq!(
                call(&project, "get_task", json),
                Err(ToolError::new(message)),
                "{json}"
            );
        }
    }

    #[test]
    fn list_tasks_lists_each_task_with_its_state() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        assert_eq!(
            call(&project, "list_tasks", "{}"),
            Ok("M1.1 — repo: start — ticked\n\
                M1.2 — cli: prompt — unblocked\n\
                M2.1 — cli: list — blocked by M1.2, M9.9 (no such task)\n"
                .to_owned())
        );
    }

    #[test]
    fn list_tasks_lists_only_a_milestone_or_a_state_or_both() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        let list = |json| call(&project, "list_tasks", json).unwrap();
        assert_eq!(
            list(r#"{"milestone": "M1"}"#),
            "M1.1 — repo: start — ticked\nM1.2 — cli: prompt — unblocked\n"
        );
        assert_eq!(
            list(r#"{"state": "blocked"}"#),
            "M2.1 — cli: list — blocked by M1.2, M9.9 (no such task)\n"
        );
        assert_eq!(
            list(r#"{"milestone": "M1", "state": "ticked"}"#),
            "M1.1 — repo: start — ticked\n"
        );
        assert_eq!(
            list(r#"{"milestone": "M2", "state": "ticked"}"#),
            "No task of milestone M2 is ticked.\n"
        );
        let project = with_roadmap_text("- [x] **A — a**\n");
        assert_eq!(
            call(&project, "list_tasks", r#"{"state": "unblocked"}"#),
            Ok("No task is unblocked.\n".to_owned())
        );
    }

    #[test]
    fn list_tasks_checks_its_arguments() {
        let project = with_roadmap_text(ROADMAP_TEXT);
        let state_error = r#""state" must be "ticked", "unblocked", or "blocked""#;
        let cases = [
            (
                r#"{"milestone": "M3"}"#,
                r#"docs/roadmap.md has no milestone "M3" with tasks; its milestones are M1, M2"#,
            ),
            (r#"{"milestone": 1}"#, r#""milestone" must be a string"#),
            (
                r#"{"milestone": ""}"#,
                r#""milestone" must be 1 to 100 characters"#,
            ),
            (r#"{"state": "Ticked"}"#, state_error),
            (r#"{"state": "done"}"#, state_error),
            (r#"{"state": true}"#, state_error),
            (
                r#"{"kind": "rule"}"#,
                r#"list_tasks has no argument "kind"; it takes only "milestone" and "state""#,
            ),
        ];
        for (json, message) in cases {
            assert_eq!(call(&project, "list_tasks", json), error(message), "{json}");
        }
    }

    #[test]
    fn the_task_tools_say_when_the_roadmap_is_missing_or_has_no_tasks() {
        let project = TempProject::new();
        let missing = format!(
            "found no docs/roadmap.md under the project root \"{}\"; the roadmap server reads a \
             roadmap there, kept as Doctrina's roadmap-and-docs.md rule describes",
            project.root().display()
        );
        let empty = "docs/roadmap.md has no tasks; the roadmap server reads each line that starts \
                     with \"- [ ] **<ID> — <title>**\", or \"- [x]\" for a ticked one";
        for (tool, json) in [
            ("next_task", "{}"),
            ("get_task", r#"{"id": "M1.1"}"#),
            ("list_tasks", "{}"),
        ] {
            assert_eq!(call(&project, tool, json), error(&missing), "{tool}");
            project.write(ROADMAP, "# Roadmap\n\n- [ ] M1.1 — not in bold\n");
            assert_eq!(call(&project, tool, json), error(empty), "{tool}");
            fs::remove_file(project.path(ROADMAP)).unwrap();
        }
    }

    #[test]
    fn the_task_tools_refuse_a_roadmap_they_cannot_read() {
        let project = with_roadmap_text("- [ ] **A — a**\n```\n");
        assert_eq!(
            call(&project, "next_task", "{}"),
            error(
                "can't read the tasks of docs/roadmap.md: a code fence opens on line 2 and never \
                 closes, which would hide every task after it"
            )
        );
        let project = with_roadmap_text("- [ ] **A — a**\n- [ ] **A — b**\n");
        assert_eq!(
            call(&project, "list_tasks", "{}"),
            error(
                "can't read the tasks of docs/roadmap.md: two tasks are A, on lines 1 and 2; a \
                 task's ID is never reused"
            )
        );
    }

    #[test]
    fn the_tools_refuse_a_symbolic_link_a_large_file_and_text_that_is_not_utf8() {
        let outside = TempProject::new();
        outside.write("roadmap.md", ROADMAP_TEXT);
        let project = TempProject::new();
        project.folder("docs");
        project.link_file(ROADMAP, &outside.path("roadmap.md"));
        assert_eq!(
            call(&project, "next_task", "{}"),
            error(
                "\"docs/roadmap.md\" is a symbolic link, which the roadmap server doesn't follow"
            )
        );

        let project = TempProject::new();
        project.link_folder("docs", outside.root());
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            error("\"docs\" is a symbolic link, which the roadmap server doesn't follow")
        );

        let limit = usize::try_from(MAX_SHARED_FILE).unwrap();
        let project = with_roadmap_text(&"a".repeat(limit + 1));
        assert_eq!(
            call(&project, "list_tasks", "{}"),
            error(
                "\"docs/roadmap.md\" is larger than 1048576 bytes, the most the roadmap server \
                 reads of a file"
            )
        );

        let project = TempProject::new();
        project.folder("docs");
        fs::write(project.path(ROADMAP), b"- [ ] **A \xe9 a**\n").unwrap();
        assert_eq!(
            call(&project, "next_task", "{}"),
            error("\"docs/roadmap.md\" isn't UTF-8 text")
        );
    }

    #[test]
    fn the_tools_refuse_a_folder_where_a_file_goes_and_a_file_where_a_folder_goes() {
        let project = TempProject::new();
        project.folder(ROADMAP);
        assert_eq!(
            call(&project, "next_task", "{}"),
            error("\"docs/roadmap.md\" isn't a regular file")
        );
        let project = TempProject::new();
        project.write("docs", "");
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            error("\"docs\" isn't a folder")
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_tools_report_a_folder_they_cannot_list_with_its_cause() {
        let project = TempProject::new();
        project.folder("docs/adr");
        project.set_mode("docs/adr", 0o000);
        let result = call(&project, "get_decision", r#"{"id": "ADR-0001"}"#);
        project.set_mode("docs/adr", 0o755);
        assert_eq!(
            result,
            Err(ToolError::new(format!(
                "couldn't list the folder \"docs/adr\": {}",
                std::io::Error::from_raw_os_error(13)
            )))
        );
    }

    #[test]
    fn get_decision_gives_a_record_from_docs_adr() {
        let project = TempProject::new();
        project.write(
            "docs/adr/0001-use-rust.md",
            "# ADR-0001 — Use Rust\n\nText.\n\n",
        );
        project.write("docs/adr/0002-no-crates.md", "# ADR-0002 — No crates\n");
        project.write("docs/decisions.md", "## ADR-0001 — Not read\n");
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            Ok(
                "ADR-0001 is docs/adr/0001-use-rust.md.\n\n# ADR-0001 — Use Rust\n\nText.\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn get_decision_refuses_a_record_docs_adr_does_not_have_or_has_twice() {
        let project = TempProject::new();
        project.write("docs/adr/0001-a.md", "");
        project.write("docs/adr/0001-b.md", "");
        project.write("docs/adr/0003.md", "");
        project.write("docs/decisions.md", "## ADR-0003 — only here\n");
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0003"}"#),
            error("docs/adr has no record ADR-0003: no file in it is named 0003-<title>.md")
        );
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            error(
                "docs/adr has more than one record ADR-0001: docs/adr/0001-a.md, \
                 docs/adr/0001-b.md; a record's number is never reused"
            )
        );
    }

    #[test]
    fn get_decision_refuses_a_record_file_it_cannot_read() {
        let project = TempProject::new();
        project.folder("docs/adr/0001-a-folder.md");
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            error("\"docs/adr/0001-a-folder.md\" isn't a regular file")
        );
    }

    #[test]
    fn get_decision_reads_docs_decisions_md_when_docs_adr_is_missing() {
        let project = TempProject::new();
        project.write(
            "docs/decisions.md",
            "# Decisions\n\n## ADR-0001 — Rust\n\nText.\n\n## ADR-0002 — No crates\n",
        );
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            Ok(
                "ADR-0001 starts on line 3 of docs/decisions.md.\n\n## ADR-0001 — Rust\n\nText.\n"
                    .to_owned()
            )
        );
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0009"}"#),
            error("docs/decisions.md has no record ADR-0009: no heading starts with it")
        );
        project.write("docs/decisions.md", "## ADR-0001\n~~~\n");
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            error(
                "can't read the records of docs/decisions.md: a code fence opens on line 2 and \
                 never closes, which would hide every heading after it"
            )
        );
    }

    #[test]
    fn get_decision_says_when_neither_layout_is_there() {
        let project = TempProject::new();
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            Err(ToolError::new(format!(
                "found neither docs/adr/ nor docs/decisions.md under the project root \"{}\"; the \
                 roadmap server reads decision records from one of them",
                project.root().display()
            )))
        );
        project.folder("docs/decisions.md");
        assert_eq!(
            call(&project, "get_decision", r#"{"id": "ADR-0001"}"#),
            error("\"docs/decisions.md\" isn't a regular file")
        );
    }

    #[test]
    fn get_decision_checks_its_arguments() {
        let project = TempProject::new();
        let cases = [
            (
                "{}",
                r#"get_decision needs "id", a decision record's ID such as "ADR-0008""#,
            ),
            (r#"{"id": 8}"#, r#""id" must be a string"#),
            (
                r#"{"id": "0008"}"#,
                r#""0008" isn't a decision record's ID: "ADR-" and its number, 4 to 9 digits, such as "ADR-0008""#,
            ),
            (
                r#"{"id": "ADR-8"}"#,
                r#""ADR-8" isn't a decision record's ID: "ADR-" and its number, 4 to 9 digits, such as "ADR-0008""#,
            ),
            (
                r#"{"id": "ADR-0008", "number": 8}"#,
                r#"get_decision has no argument "number"; it takes only "id""#,
            ),
        ];
        for (json, message) in cases {
            assert_eq!(
                call(&project, "get_decision", json),
                error(message),
                "{json}"
            );
        }
    }
}
