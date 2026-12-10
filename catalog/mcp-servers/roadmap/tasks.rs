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

//! The tasks of a roadmap kept as Doctrina's `roadmap-and-docs.md` rule describes, and the state
//! of each one.
//!
//! The reader looks only at what the tools need:
//!
//! - **A task** is a line that starts, at its first column, with `- [ ] **` or `- [x] **` (or
//!   `- [X] **`), then its heading and `**`. The heading is the task's ID, ` — ` (an em dash
//!   with a space on each side), and its title, such as `M1.2 — cli: the prompt`. A line that
//!   starts like a task but has no ID before ` — `, or a space in the ID, isn't a task.
//! - **A task's text** is its line and every line after it that is blank or indented, up to the
//!   next line that isn't, without the blank lines at its end.
//! - **Its `Depends` line** is the first line of its text that starts, after its indentation,
//!   with `- Depends:`, with the lines after it that are indented deeper and don't start a
//!   bullet. Each item between commas names a task by its first word, and `none` names none.
//! - **Its milestone** is the ID of the heading of level 2 above it, the text before ` — `, such
//!   as `M1` for `## M1 — A clean workspace`; a heading of level 1 starts a part with none.
//! - **Code fences** are read as `formats::markdown` reads them. Nothing inside one is a task or
//!   a heading, and one that never closes is refused, because it would hide every task after it.
//!
//! The roadmap is read from the user's project, so it is hostile input. The reader looks at each
//! line once and never recurses, and `install::Project::read` limits the text to 1 MiB.

use std::collections::BTreeMap;
use std::fmt;

use crate::formats::markdown::Fence;

/// The tasks of a roadmap, in the order of the file.
#[derive(Debug)]
pub(super) struct Roadmap<'a> {
    tasks: Vec<Task<'a>>,
    /// Each task's ID, with its index in `tasks`.
    index: BTreeMap<&'a str, usize>,
}

/// One task of a roadmap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Task<'a> {
    /// Its ID, such as `M1.2`.
    pub(super) id: &'a str,
    /// Its heading: the ID, ` — `, and the title, as the file has them.
    pub(super) heading: &'a str,
    /// Whether its box is ticked.
    pub(super) ticked: bool,
    /// The ID of its milestone, or `None` when no heading of level 2 is above it.
    pub(super) milestone: Option<&'a str>,
    /// The line it starts on, counted from 1.
    pub(super) line: usize,
    /// Its text, as the file has it, without the line break at its end.
    pub(super) text: &'a str,
    /// The IDs its `Depends` line names, in its order.
    pub(super) depends: Vec<&'a str>,
}

/// Whether a task is done, can start, or waits on others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum State<'a> {
    /// Its box is ticked.
    Ticked,
    /// It isn't ticked, and every task its `Depends` line names is.
    Unblocked,
    /// It isn't ticked, and it waits on these, in the order its `Depends` line names them.
    Blocked(Vec<Wait<'a>>),
}

/// A task that another one waits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Wait<'a> {
    /// A task of the roadmap that isn't ticked.
    Unticked(&'a str),
    /// An ID that no task of the roadmap has, so it can never be ticked.
    Missing(&'a str),
}

/// The states a task can be in, without what a blocked task waits on, as `list_tasks` takes
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StateKind {
    /// [`State::Ticked`].
    Ticked,
    /// [`State::Unblocked`].
    Unblocked,
    /// [`State::Blocked`].
    Blocked,
}

impl StateKind {
    /// Every kind, in the order `list_tasks`'s schema names them.
    pub(super) const ALL: [Self; 3] = [Self::Ticked, Self::Unblocked, Self::Blocked];

    /// The word `list_tasks` takes for it.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Ticked => "ticked",
            Self::Unblocked => "unblocked",
            Self::Blocked => "blocked",
        }
    }
}

impl State<'_> {
    /// Its kind.
    pub(super) const fn kind(&self) -> StateKind {
        match self {
            Self::Ticked => StateKind::Ticked,
            Self::Unblocked => StateKind::Unblocked,
            Self::Blocked(_) => StateKind::Blocked,
        }
    }
}

impl fmt::Display for State<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let waits = match self {
            Self::Ticked => return f.write_str("ticked"),
            Self::Unblocked => return f.write_str("unblocked"),
            Self::Blocked(waits) => waits,
        };
        f.write_str("blocked by ")?;
        for (index, wait) in waits.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            match wait {
                Wait::Unticked(id) => f.write_str(id)?,
                Wait::Missing(id) => write!(f, "{id} (no such task)")?,
            }
        }
        Ok(())
    }
}

/// Why a roadmap's tasks can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum RoadmapError {
    /// A code fence opens on this line, counted from 1, and never closes.
    UnclosedFence {
        /// The line.
        line: usize,
    },
    /// Two tasks have this ID.
    RepeatedTask {
        /// The ID.
        id: String,
        /// The line of the first, counted from 1.
        first: usize,
        /// The line of the second.
        second: usize,
    },
}

impl fmt::Display for RoadmapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnclosedFence { line } => write!(
                f,
                "a code fence opens on line {line} and never closes, which would hide every task \
                 after it"
            ),
            Self::RepeatedTask { id, first, second } => write!(
                f,
                "two tasks are {id}, on lines {first} and {second}; a task's ID is never reused"
            ),
        }
    }
}

impl std::error::Error for RoadmapError {}

/// One line of a file.
#[derive(Clone, Copy, Debug)]
pub(super) struct Line<'a> {
    /// Its number, counted from 1.
    pub(super) number: usize,
    /// Its text, without its line break: `\n`, or `\r\n`.
    pub(super) text: &'a str,
    /// Where it starts in the file, in bytes.
    pub(super) start: usize,
}

impl Line<'_> {
    /// Where its text ends in the file, in bytes, before its line break.
    pub(super) const fn end(&self) -> usize {
        self.start + self.text.len()
    }

    /// Whether it holds nothing but spaces and tabs.
    pub(super) fn is_blank(&self) -> bool {
        self.text.trim_matches([' ', '\t']).is_empty()
    }
}

/// The lines of `text`, each ended by `\n`, `\r\n`, or the end of the text.
pub(super) fn lines(text: &str) -> impl Iterator<Item = Line<'_>> {
    let mut start = 0;
    text.split_inclusive('\n')
        .enumerate()
        .map(move |(index, raw)| {
            let without_feed = raw.strip_suffix('\n').unwrap_or(raw);
            let line = Line {
                number: index + 1,
                text: without_feed.strip_suffix('\r').unwrap_or(without_feed),
                start,
            };
            start += raw.len();
            line
        })
}

/// The task being read: everything but its text, which ends with its last line that isn't
/// blank.
struct Open<'a> {
    task: Task<'a>,
    start: usize,
    end: usize,
    /// How its `Depends` line is being read.
    depends: Depends,
}

/// How far a task's `Depends` line has been read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Depends {
    /// No line of the task has started it yet.
    NotYet,
    /// It started on a line with this indentation, in bytes, and a line indented deeper that
    /// doesn't start a bullet goes on with it.
    Reading(usize),
    /// It ended, so no later line is read as part of it.
    Done,
}

impl<'a> Open<'a> {
    /// Adds `line`, which is blank or indented, or inside a code fence that opened in the task,
    /// to the task. `in_fence` says whether the line is inside or opens a code fence, which can't
    /// be part of the `Depends` line.
    fn push(&mut self, line: Line<'a>, in_fence: bool) {
        if line.is_blank() {
            if self.depends != Depends::NotYet {
                self.depends = Depends::Done;
            }
            return;
        }
        self.end = line.end();
        if in_fence {
            if let Depends::Reading(_) = self.depends {
                self.depends = Depends::Done;
            }
            return;
        }
        let trimmed = line.text.trim_start_matches([' ', '\t']);
        let indent = line.text.len() - trimmed.len();
        match self.depends {
            Depends::NotYet => {
                if let Some(items) = trimmed.strip_prefix("- Depends:") {
                    self.read_depends(items);
                    self.depends = Depends::Reading(indent);
                }
            }
            Depends::Reading(depends_indent)
                if indent > depends_indent && !trimmed.starts_with("- ") && trimmed != "-" =>
            {
                self.read_depends(trimmed);
            }
            Depends::Reading(_) => self.depends = Depends::Done,
            Depends::Done => {}
        }
    }

    /// Adds the IDs that `items`, text of the `Depends` line, names.
    fn read_depends(&mut self, items: &'a str) {
        for item in items.split(',') {
            let Some(word) = item.split_whitespace().next() else {
                continue;
            };
            let id = word.trim_end_matches('.');
            if !id.is_empty() && !id.eq_ignore_ascii_case("none") {
                self.task.depends.push(id);
            }
        }
    }

    /// The task, with its text from `roadmap`.
    fn finish(mut self, roadmap: &'a str) -> Task<'a> {
        // `start` and `end` are the start of a line and the end of a later line's text, both on
        // character boundaries.
        self.task.text = roadmap.get(self.start..self.end).unwrap_or_default();
        self.task
    }
}

/// Reads the task that `line` starts, if it starts one: whether it is ticked, its heading, and
/// its ID.
fn task_line(line: &str) -> Option<(bool, &str, &str)> {
    let (ticked, rest) = if let Some(rest) = line.strip_prefix("- [ ] **") {
        (false, rest)
    } else {
        let rest = line
            .strip_prefix("- [x] **")
            .or_else(|| line.strip_prefix("- [X] **"))?;
        (true, rest)
    };
    let (heading, _) = rest.split_once("**")?;
    let (id, title) = heading.split_once(" — ")?;
    if id.is_empty() || id.contains(char::is_whitespace) || title.trim().is_empty() {
        return None;
    }
    Some((ticked, heading, id))
}

/// A heading of level 1 or 2, which starts a part of the roadmap.
struct TopHeading<'a> {
    /// The ID of the milestone that a heading of level 2 names, or `None` for a heading of level
    /// 1 or one with no text.
    milestone: Option<&'a str>,
}

/// Reads the heading that `line` is, if it is one of level 1 or 2.
fn top_heading(line: &str) -> Option<TopHeading<'_>> {
    let text_after = |marks: &str| {
        line.strip_prefix(marks)
            .filter(|rest| rest.is_empty() || rest.starts_with(' '))
    };
    if let Some(text) = text_after("##") {
        let id = text.split_once(" — ").map_or(text, |(id, _)| id).trim();
        return Some(TopHeading {
            milestone: (!id.is_empty()).then_some(id),
        });
    }
    text_after("#").map(|_| TopHeading { milestone: None })
}

/// Reads the tasks of `roadmap`, the text of a roadmap.
///
/// # Errors
///
/// - [`RoadmapError::UnclosedFence`] for a code fence that never closes.
/// - [`RoadmapError::RepeatedTask`] for the second task with an ID.
pub(super) fn parse(roadmap: &str) -> Result<Roadmap<'_>, RoadmapError> {
    let mut tasks = Vec::new();
    let mut milestone = None;
    let mut fence: Option<(Fence, usize)> = None;
    let mut open: Option<Open<'_>> = None;
    for line in lines(roadmap) {
        if let Some((current, _)) = &fence {
            if current.closes(line.text) {
                fence = None;
            }
            if let Some(task) = &mut open {
                task.push(line, true);
            }
            continue;
        }
        let opens = Fence::open(line.text);
        if let Some(task) = &mut open
            && (line.is_blank() || line.text.starts_with([' ', '\t']))
        {
            task.push(line, opens.is_some());
            fence = opens.map(|opened| (opened, line.number));
            continue;
        }
        if let Some(task) = open.take() {
            tasks.push(task.finish(roadmap));
        }
        if let Some(opened) = opens {
            fence = Some((opened, line.number));
        } else if let Some(heading) = top_heading(line.text) {
            milestone = heading.milestone;
        } else if let Some((ticked, heading, id)) = task_line(line.text) {
            open = Some(Open {
                task: Task {
                    id,
                    heading,
                    ticked,
                    milestone,
                    line: line.number,
                    text: "",
                    depends: Vec::new(),
                },
                start: line.start,
                end: line.end(),
                depends: Depends::NotYet,
            });
        }
    }
    if let Some((_, line)) = fence {
        return Err(RoadmapError::UnclosedFence { line });
    }
    if let Some(task) = open {
        tasks.push(task.finish(roadmap));
    }
    let mut first_lines = BTreeMap::new();
    for task in &tasks {
        if let Some(first) = first_lines.insert(task.id, task.line) {
            return Err(RoadmapError::RepeatedTask {
                id: task.id.to_owned(),
                first,
                second: task.line,
            });
        }
    }
    let index = tasks
        .iter()
        .enumerate()
        .map(|(position, task)| (task.id, position))
        .collect();
    Ok(Roadmap { tasks, index })
}

impl<'a> Roadmap<'a> {
    /// The tasks, in the order of the file.
    pub(super) fn tasks(&self) -> &[Task<'a>] {
        &self.tasks
    }

    /// The task with the ID `id`.
    pub(super) fn find(&self, id: &str) -> Option<&Task<'a>> {
        self.index
            .get(id)
            .and_then(|&position| self.tasks.get(position))
    }

    /// The state of `task`, one of this roadmap's tasks.
    pub(super) fn state(&self, task: &Task<'a>) -> State<'a> {
        if task.ticked {
            return State::Ticked;
        }
        let waits: Vec<Wait<'a>> = task
            .depends
            .iter()
            .filter_map(|&id| match self.find(id) {
                Some(other) if other.ticked => None,
                Some(_) => Some(Wait::Unticked(id)),
                None => Some(Wait::Missing(id)),
            })
            .collect();
        if waits.is_empty() {
            State::Unblocked
        } else {
            State::Blocked(waits)
        }
    }

    /// The first task in the file that is unblocked.
    pub(super) fn next(&self) -> Option<&Task<'a>> {
        self.tasks
            .iter()
            .find(|task| self.state(task) == State::Unblocked)
    }

    /// The milestones that hold tasks, each once, in the order of the file.
    pub(super) fn milestones(&self) -> Vec<&'a str> {
        let mut milestones: Vec<&'a str> = Vec::new();
        for milestone in self.tasks.iter().filter_map(|task| task.milestone) {
            if !milestones.contains(&milestone) {
                milestones.push(milestone);
            }
        }
        milestones
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A roadmap with two milestones, a ticked task, an unblocked one, a blocked one, and a task
    /// that waits on an ID no task has.
    const ROADMAP: &str = "\
# Roadmap

Intro text, with a [link](x.md).

## M1 — The first milestone

- [x] **M1.1 — repo: the start**
  - Depends: none
  - Do: write it.

- [ ] **M1.2 — cli: the prompt**
  - Note: started.
  - Depends: M1.1
  - Accept: it works.

**Exit criteria (M1):** a person checks.

---

## M2 — The second milestone

- [ ] **M2.1 — cli: list**
  - Depends: M1.1, M1.2
- [X] **M2.2 — docs: the reference**
- [ ] **M2.3 — install: writes**
  - Depends: M9.9.
";

    fn task<'a>(roadmap: &'a Roadmap<'a>, id: &str) -> &'a Task<'a> {
        roadmap.find(id).unwrap()
    }

    #[test]
    fn reads_each_task_with_its_heading_state_milestone_line_and_text() {
        let roadmap = parse(ROADMAP).unwrap();
        assert_eq!(
            roadmap.tasks(),
            [
                Task {
                    id: "M1.1",
                    heading: "M1.1 — repo: the start",
                    ticked: true,
                    milestone: Some("M1"),
                    line: 7,
                    text: "- [x] **M1.1 — repo: the start**\n  - Depends: none\n  - Do: write it.",
                    depends: vec![],
                },
                Task {
                    id: "M1.2",
                    heading: "M1.2 — cli: the prompt",
                    ticked: false,
                    milestone: Some("M1"),
                    line: 11,
                    text: "- [ ] **M1.2 — cli: the prompt**\n  - Note: started.\n  - Depends: \
                           M1.1\n  - Accept: it works.",
                    depends: vec!["M1.1"],
                },
                Task {
                    id: "M2.1",
                    heading: "M2.1 — cli: list",
                    ticked: false,
                    milestone: Some("M2"),
                    line: 22,
                    text: "- [ ] **M2.1 — cli: list**\n  - Depends: M1.1, M1.2",
                    depends: vec!["M1.1", "M1.2"],
                },
                Task {
                    id: "M2.2",
                    heading: "M2.2 — docs: the reference",
                    ticked: true,
                    milestone: Some("M2"),
                    line: 24,
                    text: "- [X] **M2.2 — docs: the reference**",
                    depends: vec![],
                },
                Task {
                    id: "M2.3",
                    heading: "M2.3 — install: writes",
                    ticked: false,
                    milestone: Some("M2"),
                    line: 25,
                    text: "- [ ] **M2.3 — install: writes**\n  - Depends: M9.9.",
                    depends: vec!["M9.9"],
                },
            ]
        );
    }

    #[test]
    fn gives_each_task_s_state_from_its_depends() {
        let roadmap = parse(ROADMAP).unwrap();
        let state = |id| roadmap.state(task(&roadmap, id));
        assert_eq!(state("M1.1"), State::Ticked);
        assert_eq!(state("M1.2"), State::Unblocked);
        assert_eq!(state("M2.1"), State::Blocked(vec![Wait::Unticked("M1.2")]));
        assert_eq!(state("M2.2"), State::Ticked);
        assert_eq!(state("M2.3"), State::Blocked(vec![Wait::Missing("M9.9")]));
    }

    #[test]
    fn the_next_task_is_the_first_unblocked_one() {
        let roadmap = parse(ROADMAP).unwrap();
        assert_eq!(roadmap.next().map(|task| task.id), Some("M1.2"));
        let all_ticked = parse("- [x] **A — a**\n- [x] **B — b**\n").unwrap();
        assert_eq!(all_ticked.next(), None);
        let all_blocked =
            parse("- [ ] **A — a**\n  - Depends: B\n- [ ] **B — b**\n  - Depends: A\n").unwrap();
        assert_eq!(all_blocked.next(), None);
    }

    #[test]
    fn lists_the_milestones_that_hold_tasks_once_each_in_order() {
        let roadmap = parse(ROADMAP).unwrap();
        assert_eq!(roadmap.milestones(), ["M1", "M2"]);
        let roadmap = parse(
            "- [ ] **A — before any heading**\n## Backlog\n## M3\n- [ ] **B — b**\n## M4 — x\n\
             - [ ] **C — c**\n## M3 — again\n- [ ] **D — d**\n",
        )
        .unwrap();
        assert_eq!(roadmap.milestones(), ["M3", "M4"]);
        assert_eq!(task(&roadmap, "A").milestone, None);
        assert_eq!(task(&roadmap, "D").milestone, Some("M3"));
    }

    #[test]
    fn a_heading_of_level_1_leaves_the_milestone_and_a_deeper_one_keeps_it() {
        let roadmap = parse(
            "## M1 — a\n### Part\n- [ ] **A — a**\n# Appendix\n- [ ] **B — b**\n#\n##\n- [ ] **C — c**\n",
        )
        .unwrap();
        assert_eq!(task(&roadmap, "A").milestone, Some("M1"));
        assert_eq!(task(&roadmap, "B").milestone, None);
        assert_eq!(
            task(&roadmap, "C").milestone,
            None,
            "a heading with no text has no ID"
        );
    }

    #[test]
    fn reads_only_lines_in_the_shape_of_a_task_as_tasks() {
        let roadmap = parse(
            "- [ ] **A — a**\n\
             - [ ] **B c — a space in the ID**\n\
             - [ ] ** — no ID**\n\
             - [ ] **D — **\n\
             - [ ] **E - a hyphen**\n\
             - [ ] **F — no closing marks\n\
             - [y] **G — another mark**\n\
             -  [ ] **H — two spaces**\n\
             \x20- [ ] **I — indented**\n\
             - [x]**J — no space**\n",
        )
        .unwrap();
        assert_eq!(
            roadmap
                .tasks()
                .iter()
                .map(|task| task.id)
                .collect::<Vec<_>>(),
            ["A"]
        );
    }

    #[test]
    fn a_task_s_text_ends_at_the_first_line_at_the_first_column_without_its_blank_lines() {
        let roadmap = parse(
            "- [ ] **A — a**\n\n  - Note: after a blank line.\n\t- Tabbed.\n\n\nText.\n- [ ] **B — b**\n  \n",
        )
        .unwrap();
        assert_eq!(
            task(&roadmap, "A").text,
            "- [ ] **A — a**\n\n  - Note: after a blank line.\n\t- Tabbed."
        );
        assert_eq!(task(&roadmap, "B").text, "- [ ] **B — b**");
    }

    #[test]
    fn reads_windows_line_endings_and_keeps_them_inside_a_task_s_text() {
        let roadmap = parse("- [ ] **A — a**\r\n  - Depends: B\r\n- [x] **B — b**\r\n").unwrap();
        assert_eq!(
            task(&roadmap, "A").text,
            "- [ ] **A — a**\r\n  - Depends: B"
        );
        assert_eq!(task(&roadmap, "A").depends, ["B"]);
        assert_eq!(task(&roadmap, "B").text, "- [x] **B — b**");
    }

    #[test]
    fn reads_the_first_word_of_each_item_of_the_depends_line() {
        let roadmap =
            parse("- [ ] **A — a**\n  - Depends: B (for its parser), , C.,D  ,NONE, none., ...\n")
                .unwrap();
        assert_eq!(
            task(&roadmap, "A").depends,
            ["B", "C", "D"],
            "an item of only dots names no task"
        );
    }

    #[test]
    fn reads_a_depends_line_that_goes_on_to_deeper_lines() {
        let roadmap =
            parse("- [ ] **A — a**\n  - Depends: B,\n    C, D\n  - Do: E.\n    F, G\n").unwrap();
        assert_eq!(task(&roadmap, "A").depends, ["B", "C", "D"]);
        let roadmap = parse("- [ ] **A — a**\n  - Depends: B\n    - C\n  D\n").unwrap();
        assert_eq!(task(&roadmap, "A").depends, ["B"]);
        let roadmap = parse("- [ ] **A — a**\n  - Depends: B\n\n    C\n").unwrap();
        assert_eq!(task(&roadmap, "A").depends, ["B"], "a blank line ends it");
        let roadmap = parse("- [ ] **A — a**\n  - Depends: B\n    -\n    C\n").unwrap();
        assert_eq!(
            task(&roadmap, "A").depends,
            ["B"],
            "an empty bullet ends it"
        );
    }

    #[test]
    fn reads_only_the_first_depends_line() {
        let roadmap = parse("- [ ] **A — a**\n  - Depends: B\n  - Depends: C\n").unwrap();
        assert_eq!(task(&roadmap, "A").depends, ["B"]);
        let roadmap = parse("- [ ] **A — a**\n  - Do: it.\n  - Depends: C\n").unwrap();
        assert_eq!(task(&roadmap, "A").depends, ["C"]);
    }

    #[test]
    fn ignores_tasks_headings_and_depends_lines_inside_code_fences() {
        let roadmap = parse(
            "## M1 — a\n\
             ```markdown\n\
             ## M9 — not a milestone\n\
             - [ ] **X — not a task**\n\
             ```\n\
             - [ ] **A — a**\n\
             \x20 ~~~text\n\
             \x20 - Depends: Y\n\
             - [ ] **Z — inside the fence, so part of A**\n\
             \x20 ~~~\n\
             \x20 - Depends: B\n\
             - [x] **B — b**\n",
        )
        .unwrap();
        assert_eq!(
            roadmap
                .tasks()
                .iter()
                .map(|task| task.id)
                .collect::<Vec<_>>(),
            ["A", "B"]
        );
        let a = task(&roadmap, "A");
        assert_eq!(a.milestone, Some("M1"));
        assert_eq!(a.depends, ["B"]);
        assert!(a.text.ends_with("  ~~~\n  - Depends: B"), "{:?}", a.text);
    }

    #[test]
    fn a_fence_ends_the_depends_line() {
        let roadmap = parse("- [ ] **A — a**\n  - Depends: B\n    ```\n    C\n    ```\n").unwrap();
        assert_eq!(task(&roadmap, "A").depends, ["B"]);
    }

    #[test]
    fn a_fence_at_the_first_column_ends_a_task() {
        let roadmap =
            parse("- [ ] **A — a**\n  - Depends: B\n```\n- [ ] **X — x**\n```\n").unwrap();
        assert_eq!(task(&roadmap, "A").text, "- [ ] **A — a**\n  - Depends: B");
        assert_eq!(roadmap.tasks().len(), 1);
    }

    #[test]
    fn refuses_a_fence_that_never_closes() {
        assert_eq!(
            parse("- [ ] **A — a**\n\n```\n- [ ] **B — b**\n").unwrap_err(),
            RoadmapError::UnclosedFence { line: 3 }
        );
        assert_eq!(
            parse("- [ ] **A — a**\n  ````\n  ```\n").unwrap_err(),
            RoadmapError::UnclosedFence { line: 2 }
        );
    }

    #[test]
    fn refuses_a_task_id_used_twice() {
        assert_eq!(
            parse("- [ ] **A — a**\n- [ ] **B — b**\n- [x] **A — again**\n").unwrap_err(),
            RoadmapError::RepeatedTask {
                id: "A".to_owned(),
                first: 1,
                second: 3,
            }
        );
    }

    #[test]
    fn reads_a_roadmap_with_no_tasks_and_one_without_a_final_line_break() {
        assert_eq!(parse("").unwrap().tasks(), []);
        assert_eq!(parse("# Roadmap\n\nNothing yet.\n").unwrap().tasks(), []);
        let roadmap = parse("- [ ] **A — a**\n  - Depends: B").unwrap();
        assert_eq!(task(&roadmap, "A").text, "- [ ] **A — a**\n  - Depends: B");
    }

    #[test]
    fn a_task_may_wait_on_itself() {
        let roadmap = parse("- [ ] **A — a**\n  - Depends: A\n").unwrap();
        assert_eq!(
            roadmap.state(task(&roadmap, "A")),
            State::Blocked(vec![Wait::Unticked("A")])
        );
    }

    #[test]
    fn shows_each_state_and_its_kind() {
        let blocked = State::Blocked(vec![Wait::Unticked("M1.2"), Wait::Missing("M9.9")]);
        assert_eq!(State::Ticked.to_string(), "ticked");
        assert_eq!(State::Unblocked.to_string(), "unblocked");
        assert_eq!(blocked.to_string(), "blocked by M1.2, M9.9 (no such task)");
        assert_eq!(
            [State::Ticked, State::Unblocked, blocked].map(|state| state.kind()),
            StateKind::ALL
        );
        assert_eq!(
            StateKind::ALL.map(StateKind::name),
            ["ticked", "unblocked", "blocked"]
        );
    }

    #[test]
    fn describes_each_error() {
        assert_eq!(
            RoadmapError::UnclosedFence { line: 3 }.to_string(),
            "a code fence opens on line 3 and never closes, which would hide every task after it"
        );
        assert_eq!(
            RoadmapError::RepeatedTask {
                id: "M1.2".to_owned(),
                first: 4,
                second: 9,
            }
            .to_string(),
            "two tasks are M1.2, on lines 4 and 9; a task's ID is never reused"
        );
    }

    #[test]
    fn numbers_each_line_and_finds_its_text_and_start() {
        let found: Vec<(usize, &str, usize)> = lines("a\r\nb\n\nc")
            .map(|line| (line.number, line.text, line.start))
            .collect();
        assert_eq!(found, [(1, "a", 0), (2, "b", 3), (3, "", 5), (4, "c", 6)]);
        assert_eq!(lines("").count(), 0);
    }
}
