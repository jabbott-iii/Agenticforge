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

//! The **Project details** section of a Doctrina rule, and the values in it.
//!
//! A Doctrina rule is a Markdown file. Its `## Project details` section holds the values that a
//! project fills in when it adopts the rule, each a bullet of the form `- **Name:** value`, and
//! the rest of the rule is general text. [`project_details`] splits a rule at the values of the
//! section, so that an update can carry a project's values into the rule's new text
//! ([`install::merge_rule`](crate::install::merge_rule)). "Markdown sections" in
//! `docs/subsystems/formats.md` is the design.
//!
//! The reader is written here, for exactly this shape, rather than taken from a Markdown parser
//! (ADR-0002, no third-party code). It reads only what the section's limits depend on:
//!
//! - **Lines** end with `\n` or `\r\n`.
//! - **Code fences** are runs of three or more backticks or tildes, which open and close at any
//!   indentation, so a fence inside a list item counts. A closing fence is a run of the same
//!   character, at least as long, with nothing after it but spaces and tabs. Nothing inside a
//!   fence is a heading or a bullet, and a fence that never closes is refused.
//! - **The section** starts at the line `## Project details`, which may end with spaces or tabs,
//!   and runs to the next heading of level 1 or 2: a line that is `#` or `##`, or starts with `# `
//!   or `## `.
//! - **A value** starts at a line of the section that starts with `- `, or is `-`, and runs to the
//!   next such line or the end of the section, less the blank lines at its end. Its line must
//!   start with `- **`, then the value's name, then `:**`. The name has no `*`, and doesn't start
//!   or end with whitespace, which would keep Markdown from showing it in bold.
//!
//! The text is hostile input, read from a user's project. The reader looks at each line once and
//! never recurses, so its time and memory grow in proportion to the text, which the caller limits.

use std::collections::BTreeMap;
use std::fmt;

/// The line that starts the section.
pub const HEADING: &str = "## Project details";

/// A rule split at the values of its **Project details**: for each value, the text before it and
/// the value, then the rest of the rule. Joined in that order, they give back the rule, byte for
/// byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectDetails<'a> {
    values: Vec<Value<'a>>,
    rest: &'a str,
}

impl<'a> ProjectDetails<'a> {
    /// The values, in the order of the text.
    #[must_use]
    pub fn values(&self) -> &[Value<'a>] {
        &self.values
    }

    /// The text after the last value, or the whole rule when the section has no values.
    #[must_use]
    pub const fn rest(&self) -> &'a str {
        self.rest
    }
}

/// One value of the section, `- **Name:** value`, with the text before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Value<'a> {
    before: &'a str,
    name: &'a str,
    text: &'a str,
}

impl<'a> Value<'a> {
    /// The text from the end of the value before this one, or the start of the rule, to the
    /// start of this value: general text, or the line break and blank lines after the last
    /// value, then `- **Name:**`.
    #[must_use]
    pub const fn before(&self) -> &'a str {
        self.before
    }

    /// The value's name, between `- **` and `:**`, such as `Toolchain`.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    /// The value itself: the text after `:**` to the end of its last line that isn't blank,
    /// without that line's line break. It usually starts with a space, and the lines after the
    /// first keep their indentation and line endings.
    #[must_use]
    pub const fn text(&self) -> &'a str {
        self.text
    }
}

/// Why the values of a rule's **Project details** can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// No line outside a code fence is [`HEADING`].
    NoSection,
    /// Two lines outside a code fence are [`HEADING`]: these, counted from 1.
    SecondSection {
        /// The line of the first heading.
        first: usize,
        /// The line of the second.
        second: usize,
    },
    /// A line of the section, counted from 1, starts a bullet that isn't `- **Name:** value`.
    NotAValue {
        /// The line.
        line: usize,
    },
    /// Two values of the section have the same name.
    SecondValue {
        /// The name.
        name: String,
        /// The line of the first value, counted from 1.
        first: usize,
        /// The line of the second.
        second: usize,
    },
    /// A code fence opens on this line, counted from 1, and never closes.
    UnclosedFence {
        /// The line.
        line: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSection => write!(f, "the text has no line `{HEADING}` outside a code block"),
            Self::SecondSection { first, second } => write!(
                f,
                "the text has the line `{HEADING}` twice, on lines {first} and {second}"
            ),
            Self::NotAValue { line } => write!(
                f,
                "line {line} starts a bullet in Project details that isn't `- **Name:** value`"
            ),
            Self::SecondValue {
                name,
                first,
                second,
            } => write!(
                f,
                "Project details give the value {name:?} twice, on lines {first} and {second}"
            ),
            Self::UnclosedFence { line } => {
                write!(f, "line {line} opens a code block that never closes")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Splits `rule` at the values of its **Project details** section.
///
/// # Errors
///
/// Returns [`Error::UnclosedFence`] for a code fence that never closes, [`Error::SecondSection`]
/// for a second [`HEADING`], [`Error::NotAValue`] for a bullet of the section that isn't a value,
/// [`Error::SecondValue`] for a name given twice, and [`Error::NoSection`] when the rule has no
/// [`HEADING`]. When the text has more than one problem, the error is for the first line that has
/// one: for a fence that never closes, the line that opens it, since the fence hides every line
/// after it.
///
/// # Examples
///
/// ```
/// use agenticforge::formats::markdown;
///
/// # fn main() -> Result<(), markdown::Error> {
/// let rule = "# Rust standards\n\n## Project details\n\n\
///             - **Toolchain:** Rust 1.100.0, pinned in\n  `rust-toolchain.toml`.\n\
///             - **Crates:** [FILL IN: the crates]\n\n## Ownership\n";
/// let details = markdown::project_details(rule)?;
/// let [toolchain, crates] = details.values() else {
///     panic!("expected two values");
/// };
/// assert_eq!(toolchain.name(), "Toolchain");
/// assert_eq!(toolchain.text(), " Rust 1.100.0, pinned in\n  `rust-toolchain.toml`.");
/// assert_eq!(crates.before(), "\n- **Crates:**");
/// assert_eq!(crates.text(), " [FILL IN: the crates]");
/// assert_eq!(details.rest(), "\n\n## Ownership\n");
/// # Ok(())
/// # }
/// ```
pub fn project_details(rule: &str) -> Result<ProjectDetails<'_>, Error> {
    let mut reader = Reader::default();
    let mut start = 0;
    for (index, line) in rule.split_inclusive('\n').enumerate() {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let content = content.strip_suffix('\r').unwrap_or(content);
        reader.read(rule, index + 1, start, content)?;
        start += line.len();
    }
    reader.finish(rule)
}

/// The state of [`project_details`] between lines.
#[derive(Default)]
struct Reader<'a> {
    /// The code fence the last line was in, with the line that opened it.
    fence: Option<(Fence, usize)>,
    /// The line of the section's heading, once it was seen.
    heading: Option<usize>,
    /// Whether the last line was in the section.
    in_section: bool,
    /// The value the last line was in.
    open: Option<Open<'a>>,
    /// Every value that ended, in the order of the text.
    values: Vec<Value<'a>>,
    /// The line of each name given so far.
    names: BTreeMap<&'a str, usize>,
    /// Where the text of the last value that ended ends in the rule, or 0.
    copied: usize,
}

/// A value whose end isn't known yet.
struct Open<'a> {
    name: &'a str,
    /// Where its text starts in the rule.
    start: usize,
    /// Where the last line of it that isn't blank ends, without its line break.
    end: usize,
}

impl<'a> Reader<'a> {
    /// Reads the line `content`, without its line break, which is line `number` of `rule` and
    /// starts at byte `start`.
    fn read(
        &mut self,
        rule: &'a str,
        number: usize,
        start: usize,
        content: &'a str,
    ) -> Result<(), Error> {
        if let Some((fence, _)) = &self.fence {
            if fence.closes(content) {
                self.fence = None;
            }
            self.extend(start, content);
            return Ok(());
        }
        if let Some(fence) = Fence::open(content) {
            self.fence = Some((fence, number));
            self.extend(start, content);
            return Ok(());
        }
        if is_top_heading(content) {
            self.close(rule);
            self.in_section = content.trim_end_matches([' ', '\t']) == HEADING;
            if self.in_section {
                if let Some(first) = self.heading {
                    return Err(Error::SecondSection {
                        first,
                        second: number,
                    });
                }
                self.heading = Some(number);
            }
            return Ok(());
        }
        if !self.in_section {
            return Ok(());
        }
        if content == "-" || content.starts_with("- ") {
            self.close(rule);
            let (name, offset) = value_line(content).ok_or(Error::NotAValue { line: number })?;
            if let Some(&first) = self.names.get(name) {
                return Err(Error::SecondValue {
                    name: name.to_owned(),
                    first,
                    second: number,
                });
            }
            self.names.insert(name, number);
            self.open = Some(Open {
                name,
                start: start + offset,
                end: start + content.len(),
            });
            return Ok(());
        }
        self.extend(start, content);
        Ok(())
    }

    /// Makes the open value, if there is one, run to the end of `content`, unless the line is
    /// blank.
    fn extend(&mut self, start: usize, content: &str) {
        if let Some(open) = &mut self.open
            && !content.trim_matches([' ', '\t']).is_empty()
        {
            open.end = start + content.len();
        }
    }

    /// Ends the open value, if there is one.
    fn close(&mut self, rule: &'a str) {
        if let Some(open) = self.open.take() {
            // Each offset is the start or end of a line of `rule`, or the end of the `:**`
            // after a name in a line, and none comes before the one before it, so each range is a
            // part of `rule` that starts and ends between characters, and `get` never fails.
            self.values.push(Value {
                before: rule.get(self.copied..open.start).unwrap_or_default(),
                name: open.name,
                text: rule.get(open.start..open.end).unwrap_or_default(),
            });
            self.copied = open.end;
        }
    }

    /// Ends the last value and returns the rule's pieces, or the reason they can't be read.
    fn finish(mut self, rule: &'a str) -> Result<ProjectDetails<'a>, Error> {
        if let Some((_, line)) = self.fence {
            return Err(Error::UnclosedFence { line });
        }
        if self.heading.is_none() {
            return Err(Error::NoSection);
        }
        self.close(rule);
        Ok(ProjectDetails {
            rest: rule.get(self.copied..).unwrap_or_default(),
            values: self.values,
        })
    }
}

/// Whether `line` is a heading of level 1 or 2: `#` or `##`, alone or followed by a space.
fn is_top_heading(line: &str) -> bool {
    ["#", "##"].iter().any(|marks| {
        line.strip_prefix(marks)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
    })
}

/// The name of the value that `line` starts, and where its text starts in the line, or `None`
/// when the line isn't `- **Name:**` followed by anything.
fn value_line(line: &str) -> Option<(&str, usize)> {
    let rest = line.strip_prefix("- **")?;
    let (name, _) = rest.split_once(":**")?;
    if name.is_empty() || name.contains('*') || name.trim() != name {
        return None;
    }
    Some((name, "- **".len() + name.len() + ":**".len()))
}

/// A code fence: a run of at least three backticks or tildes. The `roadmap` MCP server reads
/// fences in a roadmap and its decision records the same way.
pub(crate) struct Fence {
    marker: u8,
    length: usize,
}

impl Fence {
    /// Returns the fence that `line` opens, if it opens one. A backtick in the text after a run of
    /// backticks means the line is inline code, not a fence.
    pub(crate) fn open(line: &str) -> Option<Self> {
        let rest = line.trim_start_matches([' ', '\t']);
        let marker = *rest.as_bytes().first()?;
        if marker != b'`' && marker != b'~' {
            return None;
        }
        let after = rest.trim_start_matches(char::from(marker));
        let length = rest.len() - after.len();
        if length < 3 || (marker == b'`' && after.contains('`')) {
            return None;
        }
        Some(Self { marker, length })
    }

    /// Whether `line` closes this fence: a run of the same character, at least as long, with
    /// nothing after it but spaces and tabs.
    pub(crate) fn closes(&self, line: &str) -> bool {
        let rest = line.trim_start_matches([' ', '\t']);
        let after = rest.trim_start_matches(char::from(self.marker));
        rest.len() - after.len() >= self.length && after.trim_matches([' ', '\t']).is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pieces of `rule`, joined in their order, which must give back `rule`.
    fn joined(details: &ProjectDetails<'_>) -> String {
        let mut text = String::new();
        for value in details.values() {
            text.push_str(value.before());
            text.push_str(value.text());
        }
        text.push_str(details.rest());
        text
    }

    /// Each value of `rule` as its name and text, after checking that the pieces join back
    /// into `rule`.
    fn values(rule: &str) -> Vec<(&str, &str)> {
        let details = project_details(rule).unwrap();
        assert_eq!(joined(&details), rule);
        details
            .values()
            .iter()
            .map(|value| (value.name(), value.text()))
            .collect()
    }

    #[test]
    fn reads_each_value_with_its_lines_and_its_place_in_the_rule() {
        let rule = "# Rule\n\nGeneral text.\n\n## Project details\n\nHow to fill it in.\n\n\
                    - **One:** a value\n  on two lines\n- **Two:**\n- **Three:** [FILL IN: x]\n\n\
                    ## Next\n\n- **Four:** not in the section\n";
        let details = project_details(rule).unwrap();
        assert_eq!(
            details
                .values()
                .iter()
                .map(|value| (value.before(), value.name(), value.text()))
                .collect::<Vec<_>>(),
            [
                (
                    "# Rule\n\nGeneral text.\n\n## Project details\n\nHow to fill it in.\n\n- **One:**",
                    "One",
                    " a value\n  on two lines"
                ),
                ("\n- **Two:**", "Two", ""),
                ("\n- **Three:**", "Three", " [FILL IN: x]"),
            ]
        );
        assert_eq!(
            details.rest(),
            "\n\n## Next\n\n- **Four:** not in the section\n"
        );
        assert_eq!(joined(&details), rule);
    }

    #[test]
    fn reads_a_section_with_no_values_as_the_rest_alone() {
        for rule in ["## Project details\n\nNothing yet.\n", "## Project details"] {
            let details = project_details(rule).unwrap();
            assert_eq!(details.values(), []);
            assert_eq!(details.rest(), rule);
        }
    }

    #[test]
    fn reads_a_section_that_ends_the_text_without_a_line_break() {
        assert_eq!(
            values("## Project details\n- **A:** one\n  two"),
            [("A", " one\n  two")]
        );
    }

    #[test]
    fn leaves_the_blank_lines_at_the_end_of_a_value_out_and_keeps_those_inside_it() {
        let rule =
            "## Project details\n- **A:** one\n\n  two\n \t\n\n- **B:** three\n\n\n## Next\n";
        assert_eq!(values(rule), [("A", " one\n\n  two"), ("B", " three")]);
    }

    #[test]
    fn keeps_nested_bullets_and_unindented_lines_in_the_value() {
        let rule = "## Project details\n- **A:** these:\n  - one\n    more\n  - two\nlazy line\n\
                    * a star list\n1. a numbered list\n- **B:** b\n";
        assert_eq!(
            values(rule),
            [
                (
                    "A",
                    " these:\n  - one\n    more\n  - two\nlazy line\n* a star list\n1. a numbered list"
                ),
                ("B", " b")
            ]
        );
    }

    #[test]
    fn ends_the_section_at_the_next_heading_of_level_one_or_two() {
        for next in ["## Next", "##", "# Title", "#"] {
            let rule = format!("## Project details\n- **A:** a\n{next}\n- **B:** b\n");
            assert_eq!(values(&rule), [("A", " a")], "{next}");
        }
    }

    #[test]
    fn keeps_a_deeper_heading_or_a_line_starting_with_hashes_in_the_value() {
        let rule = "## Project details\n- **A:** a\n### Deeper\n#hash\n##hash\n- **B:** b\n";
        assert_eq!(
            values(rule),
            [("A", " a\n### Deeper\n#hash\n##hash"), ("B", " b")]
        );
    }

    #[test]
    fn finds_the_heading_only_as_a_whole_line_at_the_start_of_one() {
        for heading in [
            "### Project details",
            "## Project details and more",
            " ## Project details",
            "## project details",
            "##Project details",
        ] {
            let rule = format!("# Rule\n{heading}\n- **A:** a\n");
            assert_eq!(project_details(&rule), Err(Error::NoSection), "{heading}");
        }
    }

    #[test]
    fn finds_the_heading_with_spaces_or_tabs_after_it() {
        assert_eq!(values("## Project details \t\n- **A:** a\n"), [("A", " a")]);
    }

    #[test]
    fn reads_windows_line_endings_and_keeps_them_inside_a_value() {
        let rule = "# Rule\r\n## Project details\r\n- **A:** one\r\n  two\r\n\r\n- **B:** b\r\n## Next\r\n";
        assert_eq!(values(rule), [("A", " one\r\n  two"), ("B", " b")]);
    }

    #[test]
    fn ignores_headings_and_bullets_inside_code_fences() {
        let rule = "# Rule\n\
                    ```markdown\n## Project details\n- **Fake:** before\n```\n\
                    ## Project details\n\
                    ~~~~text\n- **Example:** in the intro\n~~~\n~~~~~\n\
                    - **A:** with code:\n  ```text\n- not a value\n## Not a heading\n\n  ```\n\n\
                    - **B:** b\n````\n```\n- **C:** in a fence\n````\n\
                    ## Next\n```\n## Project details\n```\n";
        assert_eq!(
            values(rule),
            [
                (
                    "A",
                    " with code:\n  ```text\n- not a value\n## Not a heading\n\n  ```"
                ),
                ("B", " b\n````\n```\n- **C:** in a fence\n````")
            ]
        );
    }

    #[test]
    fn takes_a_line_with_backticks_after_the_run_for_inline_code() {
        let rule = "## Project details\n- **A:** a\n```not`a fence```\n- **B:** b\n";
        assert_eq!(values(rule), [("A", " a\n```not`a fence```"), ("B", " b")]);
    }

    #[test]
    fn closes_a_fence_only_with_a_long_enough_run_of_its_own_character() {
        let rule = "## Project details\n- **A:** a\n````\n```\n~~~~\n```` x\n- **B:** in it\n \t````` \t\n- **C:** c\n";
        assert_eq!(
            values(rule),
            [
                (
                    "A",
                    " a\n````\n```\n~~~~\n```` x\n- **B:** in it\n \t````` \t"
                ),
                ("C", " c")
            ]
        );
    }

    #[test]
    fn closes_a_fence_only_with_its_own_character() {
        for (open, other) in [("````", "~~~~"), ("~~~", "```")] {
            let rule = format!(
                "## Project details\n- **A:** a\n{open}\n{other}\n- **B:** in it\n{open}\n- **C:** c\n"
            );
            assert_eq!(
                values(&rule),
                [
                    (
                        "A",
                        format!(" a\n{open}\n{other}\n- **B:** in it\n{open}").as_str()
                    ),
                    ("C", " c")
                ],
                "{open}"
            );
        }
    }

    #[test]
    fn takes_a_run_of_two_for_text_not_a_fence() {
        let rule = "## Project details\n- **A:** a\n``\n- **B:** b\n";
        assert_eq!(values(rule), [("A", " a\n``"), ("B", " b")]);
    }

    #[test]
    fn refuses_a_rule_without_the_section() {
        assert_eq!(project_details(""), Err(Error::NoSection));
        assert_eq!(
            project_details("# Rule\n\n## Other\n- **A:** a\n"),
            Err(Error::NoSection)
        );
    }

    #[test]
    fn refuses_a_rule_with_the_section_twice() {
        let rule = "# Rule\n## Project details\n- **A:** a\n## Other\n\n## Project details\n";
        assert_eq!(
            project_details(rule),
            Err(Error::SecondSection {
                first: 2,
                second: 6
            })
        );
    }

    #[test]
    fn refuses_a_bullet_of_the_section_that_is_not_a_value() {
        for bullet in [
            "- a plain bullet",
            "-",
            "- **Bold**: colon outside",
            "- **:** no name",
            "- **A*B:** a star in the name",
            "- **No colon** at all",
            "- ** :** a space for a name",
            "- ** A:** a space before the name",
            "- **A :** a space after the name",
        ] {
            let rule = format!("## Project details\n\n- **A:** a\n{bullet}\n- **B:** b\n");
            assert_eq!(
                project_details(&rule),
                Err(Error::NotAValue { line: 4 }),
                "{bullet}"
            );
        }
    }

    #[test]
    fn refuses_a_bullet_in_the_text_before_the_first_value() {
        let rule = "## Project details\n\nIntro.\n- not a value\n";
        assert_eq!(project_details(rule), Err(Error::NotAValue { line: 4 }));
    }

    #[test]
    fn reads_bullets_outside_the_section_as_general_text() {
        let rule = "- a bullet\n## Project details\n- **A:** a\n## Next\n- another\n-\n";
        assert_eq!(values(rule), [("A", " a")]);
    }

    #[test]
    fn refuses_a_name_given_twice() {
        let rule = "## Project details\n- **A:** a\n- **B:** b\n- **A:** again\n";
        assert_eq!(
            project_details(rule),
            Err(Error::SecondValue {
                name: "A".to_owned(),
                first: 2,
                second: 4
            })
        );
    }

    #[test]
    fn refuses_a_fence_that_never_closes_wherever_it_opens() {
        for (rule, line) in [
            ("```\n## Project details\n- **A:** a\n", 1),
            ("## Project details\n- **A:** a\n  ~~~\n- **B:** b\n", 3),
            ("## Project details\n- **A:** a\n## Next\n````\n```\n", 4),
        ] {
            assert_eq!(
                project_details(rule),
                Err(Error::UnclosedFence { line }),
                "{rule}"
            );
        }
    }

    #[test]
    fn reports_the_problem_on_the_first_line_that_has_one() {
        let rule = "## Project details\n- **A:** a\n- **A:** b\n## Project details\n";
        assert_eq!(
            project_details(rule),
            Err(Error::SecondValue {
                name: "A".to_owned(),
                first: 2,
                second: 3
            })
        );
        let rule = "## Project details\n## Project details\n- not a value\n";
        assert_eq!(
            project_details(rule),
            Err(Error::SecondSection {
                first: 1,
                second: 2
            })
        );
    }

    #[test]
    fn reads_names_and_values_in_any_script() {
        let rule = "## Project details\n- **Größe:** 1 µs — ✓\n- **名前:** 値\n";
        assert_eq!(values(rule), [("Größe", " 1 µs — ✓"), ("名前", " 値")]);
    }

    #[test]
    fn says_what_is_wrong_and_where() {
        let cases = [
            (
                Error::NoSection,
                "the text has no line `## Project details` outside a code block",
            ),
            (
                Error::SecondSection {
                    first: 3,
                    second: 9,
                },
                "the text has the line `## Project details` twice, on lines 3 and 9",
            ),
            (
                Error::NotAValue { line: 12 },
                "line 12 starts a bullet in Project details that isn't `- **Name:** value`",
            ),
            (
                Error::SecondValue {
                    name: "Toolchain".to_owned(),
                    first: 4,
                    second: 7,
                },
                "Project details give the value \"Toolchain\" twice, on lines 4 and 7",
            ),
            (
                Error::UnclosedFence { line: 5 },
                "line 5 opens a code block that never closes",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
            assert!(std::error::Error::source(&error).is_none());
        }
    }
}
