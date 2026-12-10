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

//! Decision records: their IDs, the file of one in `docs/adr/`, and the section of one in
//! `docs/decisions.md`, the two layouts the server reads.
//!
//! In `docs/adr/`, the record `ADR-0008` is the file whose name is its number, `-`, a title, and
//! `.md` in any case, such as `0008-mcp-over-stdio-in-the-binary.md`. In `docs/decisions.md`, it
//! is the section whose heading, of any level, starts with `ADR-0008` and not a longer number,
//! such as `## ADR-0008 — MCP over stdio`, up to the next heading of the same level or higher.
//! Headings inside code fences don't count, as in [`tasks`](super::tasks).

use std::fmt;
use std::path::Path;

use super::tasks::lines;
use crate::formats::markdown::Fence;

/// The fewest digits of a record's number: Doctrina's rule pads numbers to four.
const MIN_DIGITS: usize = 4;

/// The most digits of a record's number, which keeps an ID short enough to quote in an error.
const MAX_DIGITS: usize = 9;

/// A decision record's ID, such as `ADR-0008`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DecisionId<'a> {
    text: &'a str,
    digits: &'a str,
}

impl<'a> DecisionId<'a> {
    /// Reads `text` as an ID: `ADR-`, then 4 to 9 of the digits 0 to 9.
    pub(super) fn parse(text: &'a str) -> Option<Self> {
        let digits = text.strip_prefix("ADR-")?;
        ((MIN_DIGITS..=MAX_DIGITS).contains(&digits.len())
            && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then_some(Self { text, digits })
    }

    /// The ID, such as `ADR-0008`.
    pub(super) const fn as_str(self) -> &'a str {
        self.text
    }

    /// The number's digits, as a file name in `docs/adr/` starts with them, such as `0008`.
    pub(super) const fn digits(self) -> &'a str {
        self.digits
    }

    /// Whether `name`, the name of a file in `docs/adr/`, is this record's: its digits, `-`, and
    /// anything, with the extension `md` in any case.
    pub(super) fn names_file(self, name: &str) -> bool {
        name.strip_prefix(self.digits)
            .is_some_and(|rest| rest.starts_with('-'))
            && Path::new(name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
    }
}

/// Why the records of `docs/decisions.md` can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SectionError {
    /// A code fence opens on this line, counted from 1, and never closes.
    UnclosedFence {
        /// The line.
        line: usize,
    },
    /// Two headings start with the ID, on these lines, counted from 1.
    RepeatedRecord {
        /// The line of the first.
        first: usize,
        /// The line of the second.
        second: usize,
    },
}

impl fmt::Display for SectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnclosedFence { line } => write!(
                f,
                "a code fence opens on line {line} and never closes, which would hide every \
                 heading after it"
            ),
            Self::RepeatedRecord { first, second } => write!(
                f,
                "two headings name the record, on lines {first} and {second}; a record's number \
                 is never reused"
            ),
        }
    }
}

impl std::error::Error for SectionError {}

/// The level of the heading that `line` is, 1 to 6, and its text, or `None` when it isn't one.
fn heading_of(line: &str) -> Option<(usize, &str)> {
    let text = line.trim_start_matches('#');
    let level = line.len() - text.len();
    ((1..=6).contains(&level) && (text.is_empty() || text.starts_with(' ')))
        .then(|| (level, text.trim_start_matches(' ')))
}

/// Whether `text`, a heading's, starts with `id` and not a longer ID, such as `ADR-00081`.
fn names(text: &str, id: DecisionId<'_>) -> bool {
    text.strip_prefix(id.as_str())
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric()))
}

/// A section found so far: where its heading is, and where its last line that isn't blank ends.
struct Found {
    level: usize,
    line: usize,
    start: usize,
    end: usize,
    /// Whether a heading of its level or higher ended it.
    closed: bool,
}

/// Finds the record `id` in `text`, the text of `docs/decisions.md`: the line its heading is on,
/// counted from 1, and its section, without the blank lines at its end.
///
/// # Errors
///
/// - [`SectionError::UnclosedFence`] for a code fence that never closes.
/// - [`SectionError::RepeatedRecord`] for a second heading that starts with `id`.
pub(super) fn section<'a>(
    text: &'a str,
    id: DecisionId<'_>,
) -> Result<Option<(usize, &'a str)>, SectionError> {
    let mut found: Option<Found> = None;
    let mut fence: Option<(Fence, usize)> = None;
    for line in lines(text) {
        let in_fence = if let Some((current, _)) = &fence {
            if current.closes(line.text) {
                fence = None;
            }
            true
        } else {
            fence = Fence::open(line.text).map(|opened| (opened, line.number));
            fence.is_some()
        };
        let heading = if in_fence {
            None
        } else {
            heading_of(line.text)
        };
        if let Some((level, heading_text)) = heading {
            if names(heading_text, id) {
                if let Some(first) = &found {
                    return Err(SectionError::RepeatedRecord {
                        first: first.line,
                        second: line.number,
                    });
                }
                found = Some(Found {
                    level,
                    line: line.number,
                    start: line.start,
                    end: line.end(),
                    closed: false,
                });
                continue;
            }
            if let Some(section) = &mut found
                && level <= section.level
            {
                section.closed = true;
            }
        }
        if let Some(section) = &mut found
            && !section.closed
            && !line.is_blank()
        {
            section.end = line.end();
        }
    }
    if let Some((_, line)) = fence {
        return Err(SectionError::UnclosedFence { line });
    }
    Ok(found.map(|section| {
        // `start` is the start of a line and `end` the end of a line's text, both on character
        // boundaries.
        let text = text.get(section.start..section.end).unwrap_or_default();
        (section.line, text)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> DecisionId<'_> {
        DecisionId::parse(text).unwrap()
    }

    /// A decision log with three records, one holding a fenced example of a heading.
    const DECISIONS: &str = "\
# Decisions

## ADR-0001 — Rust

- **Status:** Accepted

### Context

Speed.

## ADR-0002 — No crates

```markdown
## ADR-0003 — an example inside a fence
```

## ADR-00021 — a longer number

## ADR-0003 — Last

The end.

";

    #[test]
    fn reads_an_id_of_4_to_9_digits_after_adr() {
        for text in ["ADR-0001", "ADR-0008", "ADR-123456789"] {
            assert_eq!(DecisionId::parse(text).map(DecisionId::as_str), Some(text));
        }
        for text in [
            "",
            "ADR-",
            "ADR-001",
            "ADR-1234567890",
            "adr-0008",
            "ADR0008",
            "ADR-00a8",
            " ADR-0008",
            "ADR-0008 ",
            "ADR-٠٠٠٨",
        ] {
            assert_eq!(DecisionId::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn an_id_gives_its_digits_and_the_files_that_are_its_own() {
        let adr = id("ADR-0008");
        assert_eq!(adr.digits(), "0008");
        assert!(adr.names_file("0008-mcp-over-stdio.md"));
        assert!(adr.names_file("0008-MCP.MD"));
        assert!(adr.names_file("0008-.md"));
        for name in [
            "0008.md",
            "0008-mcp.txt",
            "00081-mcp.md",
            "008-mcp.md",
            "10008-mcp.md",
            "0008_mcp.md",
        ] {
            assert!(!adr.names_file(name), "{name:?}");
        }
    }

    #[test]
    fn finds_a_record_s_section_up_to_the_next_heading_of_its_level() {
        assert_eq!(
            section(DECISIONS, id("ADR-0001")),
            Ok(Some((
                3,
                "## ADR-0001 — Rust\n\n- **Status:** Accepted\n\n### Context\n\nSpeed."
            )))
        );
        assert_eq!(
            section(DECISIONS, id("ADR-0002")),
            Ok(Some((
                11,
                "## ADR-0002 — No crates\n\n```markdown\n## ADR-0003 — an example inside a \
                 fence\n```"
            )))
        );
        assert_eq!(
            section(DECISIONS, id("ADR-0003")),
            Ok(Some((19, "## ADR-0003 — Last\n\nThe end.")))
        );
    }

    #[test]
    fn a_longer_number_is_another_record() {
        assert_eq!(
            section(DECISIONS, id("ADR-00021")),
            Ok(Some((17, "## ADR-00021 — a longer number")))
        );
        assert_eq!(section(DECISIONS, id("ADR-0004")), Ok(None));
    }

    #[test]
    fn a_heading_of_any_level_starts_a_record_and_a_higher_one_ends_it() {
        let text = "# ADR-0001: a\nText.\n## Part\nMore.\n# ADR-0002\n###### ADR-0003 x\n####### ADR-0004\n";
        assert_eq!(
            section(text, id("ADR-0001")),
            Ok(Some((1, "# ADR-0001: a\nText.\n## Part\nMore.")))
        );
        assert_eq!(
            section(text, id("ADR-0002")),
            Ok(Some((5, "# ADR-0002\n###### ADR-0003 x\n####### ADR-0004"))),
            "a deeper heading is part of the record, even one that names another"
        );
        assert_eq!(
            section(text, id("ADR-0003")),
            Ok(Some((6, "###### ADR-0003 x\n####### ADR-0004")))
        );
        assert_eq!(
            section(text, id("ADR-0004")),
            Ok(None),
            "7 marks aren't a heading"
        );
    }

    #[test]
    fn a_heading_needs_a_space_after_its_marks() {
        assert_eq!(section("##ADR-0001\n", id("ADR-0001")), Ok(None));
        assert_eq!(
            section("##   ADR-0001\nx\n##\ny\n", id("ADR-0001")),
            Ok(Some((1, "##   ADR-0001\nx")))
        );
    }

    #[test]
    fn keeps_windows_line_endings_inside_a_section() {
        assert_eq!(
            section(
                "## ADR-0001\r\nText.\r\n\r\n## ADR-0002\r\n",
                id("ADR-0001")
            ),
            Ok(Some((1, "## ADR-0001\r\nText.")))
        );
    }

    #[test]
    fn refuses_a_record_named_twice() {
        assert_eq!(
            section("## ADR-0001 a\n\n## ADR-0001 b\n", id("ADR-0001")),
            Err(SectionError::RepeatedRecord {
                first: 1,
                second: 3
            })
        );
    }

    #[test]
    fn refuses_a_fence_that_never_closes() {
        assert_eq!(
            section("## ADR-0001\n\n~~~\n## ADR-0002\n", id("ADR-0002")),
            Err(SectionError::UnclosedFence { line: 3 })
        );
    }

    #[test]
    fn describes_each_error() {
        assert_eq!(
            SectionError::UnclosedFence { line: 3 }.to_string(),
            "a code fence opens on line 3 and never closes, which would hide every heading after \
             it"
        );
        assert_eq!(
            SectionError::RepeatedRecord {
                first: 1,
                second: 3
            }
            .to_string(),
            "two headings name the record, on lines 1 and 3; a record's number is never reused"
        );
    }
}
