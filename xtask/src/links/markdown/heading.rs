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

//! Heading anchors, as GitHub makes them (GH-ANCHORS in `docs/specs.md`).
//!
//! GitHub's documentation gives five rules: letters become lowercase; each space becomes a
//! hyphen, and other whitespace and punctuation is removed; leading and trailing whitespace is
//! removed; markup is removed, leaving its text; and a heading whose anchor an earlier heading
//! already has gets `-1`, `-2`, and so on. On 2,626 headings that GitHub rendered from this
//! repository and Doctrina on 2026-12-04, it also kept `_` and removed symbols such as `★`, so
//! the anchor keeps only letters, digits, `_`, and `-`, with each space turned into `-`.
//!
//! Not verified: whether letters outside ASCII become lowercase (GitHub's own example keeps `Θ`),
//! whether marks such as combining accents are kept, and which number a heading gets when the
//! numbered anchor is already taken. Emphasis with `_` is removed unless the `_` is inside a
//! word, which approximates GFM's rules.

use std::collections::{BTreeMap, BTreeSet};

use super::{code_span, escape_length, inline_destination, run_length};

/// The anchors of a file's headings, in the order the headings appear.
#[derive(Default)]
pub(super) struct Anchors {
    taken: BTreeSet<String>,
    /// How many headings have had each anchor before numbering.
    counts: BTreeMap<String, usize>,
}

impl Anchors {
    /// Adds the anchor of the heading whose text, with its markup removed, is `text`.
    pub(super) fn add(&mut self, text: &str) {
        let base = slug(text);
        let count = self.counts.entry(base.clone()).or_insert(0);
        loop {
            let candidate = if *count == 0 {
                base.clone()
            } else {
                format!("{base}-{count}")
            };
            *count += 1;
            if self.taken.insert(candidate) {
                return;
            }
        }
    }

    pub(super) fn into_set(self) -> BTreeSet<String> {
        self.taken
    }
}

/// Returns the text of a heading's content, with its inline markup removed: backslash escapes
/// decoded, code spans replaced by their code, link destinations removed, and `_` emphasis
/// removed.
pub(super) fn text(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut text = String::with_capacity(content.len());
    let mut openers = 0_usize;
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        match byte {
            b'\\' if escape_length(bytes, index) == 2 => {
                text.extend(bytes.get(index + 1).map(|&b| char::from(b)));
                index += 2;
                continue;
            }
            b'`' => {
                index = if let Some(span) = code_span(bytes, index) {
                    text.push_str(code(content.get(span.content).unwrap_or_default()));
                    span.end
                } else {
                    let run = run_length(bytes, index, b'`');
                    text.push_str(content.get(index..index + run).unwrap_or_default());
                    index + run
                };
                continue;
            }
            b'[' => openers += 1,
            b']' if openers > 0 => {
                openers -= 1;
                if bytes.get(index + 1) == Some(&b'(')
                    && let Some(found) = inline_destination(content, index + 1)
                {
                    text.push(']');
                    index = found.end;
                    continue;
                }
            }
            b'_' if !inside_word(content, index) => {
                index += 1;
                continue;
            }
            _ => {}
        }
        let Some(character) = content.get(index..).and_then(|rest| rest.chars().next()) else {
            break;
        };
        text.push(character);
        index += character.len_utf8();
    }
    text
}

/// Returns a code span's code: GFM removes one space from each end when both ends have one and
/// the code isn't only spaces.
fn code(content: &str) -> &str {
    match content.strip_prefix(' ').and_then(|c| c.strip_suffix(' ')) {
        Some(inner) if !content.bytes().all(|b| b == b' ') => inner,
        _ => content,
    }
}

/// Says whether the `_` at `index` has a letter or digit on both sides, which makes it part of
/// the text rather than emphasis.
fn inside_word(content: &str, index: usize) -> bool {
    let before = content
        .get(..index)
        .and_then(|before| before.chars().next_back());
    let after = content
        .get(index + 1..)
        .and_then(|after| after.chars().next());
    before.is_some_and(char::is_alphanumeric) && after.is_some_and(char::is_alphanumeric)
}

/// Returns the anchor of a heading whose text is `text`, before any number is added.
pub(super) fn slug(text: &str) -> String {
    let mut slug = String::with_capacity(text.len());
    for character in text.trim().chars() {
        if character == ' ' {
            slug.push('-');
        } else if character.is_alphanumeric() || character == '_' || character == '-' {
            slug.extend(character.to_lowercase());
        }
    }
    slug
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor(content: &str) -> String {
        slug(&text(content))
    }

    /// Headings from this repository and Doctrina, with the anchors GitHub gave them on
    /// 2026-12-04.
    #[test]
    fn makes_the_anchors_github_made() {
        let cases = [
            ("05 — Release", "05--release"),
            (
                "10. Code owners (`codeowners`)",
                "10-code-owners-codeowners",
            ),
            ("12. Record what's left", "12-record-whats-left"),
            (
                "ADR-0003 — License under the Apache License 2.0 only",
                "adr-0003--license-under-the-apache-license-20-only",
            ),
            (
                "CARGO-METADATA: `cargo metadata` output",
                "cargo-metadata-cargo-metadata-output",
            ),
            (
                "CRATES-TP: crates.io trusted publishing",
                "crates-tp-cratesio-trusted-publishing",
            ),
            ("C++ standards", "c-standards"),
            ("C# standards", "c-standards"),
            ("`csvstats.split_line(line)`", "csvstatssplit_lineline"),
            (
                "Exercise 10.1 (LO-10.1, ★, about 10 minutes)",
                "exercise-101-lo-101--about-10-minutes",
            ),
            ("Module 1: First steps [LO-1]", "module-1-first-steps-lo-1"),
            (
                "Backlog (each needs a trigger or a decision)",
                "backlog-each-needs-a-trigger-or-a-decision",
            ),
        ];
        for (content, expected) in cases {
            assert_eq!(anchor(content), expected, "{content}");
        }
    }

    /// The ASCII part of the example in GitHub's documentation, whose `Θ` isn't verified.
    #[test]
    fn removes_emphasis_and_punctuation_as_githubs_example_does() {
        assert_eq!(
            anchor("This'll be a _Helpful_ Section About the Greek Letter!"),
            "thisll-be-a-helpful-section-about-the-greek-letter"
        );
    }

    #[test]
    fn keeps_the_text_of_links_and_code() {
        assert_eq!(
            anchor("See [the `guide`](docs/guide.md \"Guide\") and ![a chart](chart.png)"),
            "see-the-guide-and-a-chart"
        );
    }

    #[test]
    fn keeps_an_underscore_inside_a_word_and_an_escaped_one() {
        assert_eq!(
            anchor("snake_case and \\_private and __init__"),
            "snake_case-and-_private-and-init"
        );
    }

    #[test]
    fn removes_one_space_from_each_end_of_code() {
        assert_eq!(text("`` `tick` `` and `  `"), "`tick` and   ");
    }

    #[test]
    fn keeps_unmatched_backticks_and_brackets_as_text() {
        assert_eq!(text("a ``b` c] d"), "a ``b` c] d");
    }

    #[test]
    fn trims_whitespace_and_turns_each_space_into_a_hyphen() {
        assert_eq!(slug("  Two  spaces\tand a tab  "), "two--spacesand-a-tab");
    }
}
