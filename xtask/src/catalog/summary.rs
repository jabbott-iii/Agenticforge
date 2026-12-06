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

//! The one-line summary of each entry, which `agenticforge list` will show, as "Summaries" in
//! `docs/subsystems/catalog.md` describes.
//!
//! A summary is one sentence on one line: the text is joined into one line, with each run of
//! spaces and line breaks made one space, and cut before its first period that ends a sentence,
//! a `.` followed by a space or by the end of the text. A period inside a word, such as in
//! `Node.js` or `.ts`, doesn't end the sentence.

use std::collections::BTreeMap;

/// Returns the summary of each rule that the "Rules" list of Doctrina's README describes, by the
/// rule's name: the first sentence after the colon of the rule's bullet,
/// ``- [`rules/<name>.md`](rules/<name>.md): <text>``. A bullet can wrap onto lines indented
/// under it. When two bullets link to one rule, the first wins.
pub(super) fn readme_rules(readme: &str) -> BTreeMap<String, String> {
    let section = readme
        .lines()
        .skip_while(|line| line.trim_end() != "## Rules")
        .skip(1)
        .take_while(|line| !line.starts_with("# ") && !line.starts_with("## "));
    let mut bullets = Vec::new();
    let mut current: Option<String> = None;
    for line in section {
        if let Some(text) = line.strip_prefix("- ") {
            bullets.extend(current.replace(text.to_owned()));
        } else if line.starts_with(' ')
            && let Some(bullet) = current.as_mut()
        {
            bullet.push(' ');
            bullet.push_str(line.trim());
        } else {
            bullets.extend(current.take());
        }
    }
    bullets.extend(current);
    let mut rules = BTreeMap::new();
    for (name, text) in bullets.iter().filter_map(|bullet| rule_bullet(bullet)) {
        rules
            .entry(name.to_owned())
            .or_insert_with(|| first_sentence(text));
    }
    rules
}

/// Reads a bullet of the "Rules" list, without its `- `, as the rule's name and the text after
/// the colon. Returns `None` for a bullet that doesn't start with a link to `rules/<name>.md`
/// followed by a colon.
fn rule_bullet(bullet: &str) -> Option<(&str, &str)> {
    let (_, rest) = bullet.strip_prefix('[')?.split_once("](rules/")?;
    let (file, rest) = rest.split_once(')')?;
    Some((file.strip_suffix(".md")?, rest.strip_prefix(':')?))
}

/// Returns the first paragraph of a Markdown file: its first lines that aren't blank or a
/// heading, after any front matter, up to the next blank line, joined with spaces.
pub(super) fn first_paragraph(markdown: &str) -> String {
    let mut lines = markdown.lines().peekable();
    if lines.next_if_eq(&"---").is_some() {
        lines.by_ref().find(|line| *line == "---");
    }
    lines
        .skip_while(|line| line.trim().is_empty() || line.starts_with('#'))
        .take_while(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Returns the first sentence of `text`, on one line and without its period.
pub(super) fn first_sentence(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let end = line.find(". ").unwrap_or(line.len());
    let sentence = &line[..end];
    sentence.strip_suffix('.').unwrap_or(sentence).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_the_first_sentence_on_one_line() {
        let cases = [
            ("One. Two.", "One"),
            ("One.", "One"),
            ("One", "One"),
            ("  One\n  line,\ttwo  lines.\nNext.", "One line, two lines"),
            (
                "Runs `.ts` files on Node.js 24. More.",
                "Runs `.ts` files on Node.js 24",
            ),
            ("Lua 5.1, 5.4, and LuaJIT.", "Lua 5.1, 5.4, and LuaJIT"),
            ("", ""),
            (" \n ", ""),
            (".", ""),
        ];
        for (text, sentence) in cases {
            assert_eq!(first_sentence(text), sentence, "{text:?}");
        }
    }

    #[test]
    fn reads_the_first_paragraph_after_front_matter_and_headings() {
        let rule = "---\npaths:\n  - \"**/*.rs\"\n---\n\n# Rust\n\n## Scope\n\nThese rules cover \
                    Rust.\nThey apply to\ncrates.\n\nSecond paragraph.\n";
        assert_eq!(
            first_paragraph(rule),
            "These rules cover Rust. They apply to crates."
        );
        assert_eq!(first_paragraph("# Title\n\nText.\n"), "Text.");
        assert_eq!(
            first_paragraph("Text\nhere.\n# Heading\n"),
            "Text here. # Heading"
        );
        assert_eq!(first_paragraph("# Title\n"), "");
        assert_eq!(first_paragraph(""), "");
        // Front matter that never closes leaves nothing.
        assert_eq!(first_paragraph("---\nname: x\n\nText.\n"), "");
    }

    #[test]
    fn reads_the_summary_of_each_rule_in_the_rules_list() {
        let readme = "# Doctrina\n\n\
                      - [`rules/before.md`](rules/before.md): not in the list.\n\n\
                      ## Rules\n\n\
                      - [`rules/writing.md`](rules/writing.md): spelling, grammar, and\n  \
                      numbers. It covers all prose.\n\
                      - [`rules/rust.md`](rules/rust.md): how to write Rust, on Node.js\n\n  \
                      an indented line after a blank one isn't part of the bullet.\n\
                      - [`rules/writing.md`](rules/writing.md): the second bullet.\n\
                      - [`rules/empty.md`](rules/empty.md):\n\
                      - [`rules/no-colon.md`](rules/no-colon.md) has no colon.\n\
                      - [`skills/next-task/`](skills/next-task/SKILL.md): a skill.\n\
                      - Text, [`rules/later.md`](rules/later.md): a link later on.\n\
                      - [`rules/other.txt`](rules/other.txt): not a rule.\n\
                      - [`rules/open.md`](rules/open.md\n\
                      Not a bullet.\n\
                      ## Skills\n\n\
                      - [`rules/after.md`](rules/after.md): not in the list.\n";
        let rules = readme_rules(readme);
        let expected: BTreeMap<String, String> = [
            ("empty", ""),
            ("rust", "how to write Rust, on Node.js"),
            ("writing", "spelling, grammar, and numbers"),
        ]
        .into_iter()
        .map(|(name, summary)| (name.to_owned(), summary.to_owned()))
        .collect();
        assert_eq!(rules, expected);
    }

    #[test]
    fn ends_the_rules_list_at_a_heading_of_either_level() {
        let readme = "## Rules\n\n- [`rules/a.md`](rules/a.md): a.\n# Next\n\n\
                      - [`rules/b.md`](rules/b.md): b.\n";
        assert_eq!(
            readme_rules(readme),
            BTreeMap::from([("a".to_owned(), "a".to_owned())])
        );
    }

    #[test]
    fn reads_no_rules_from_a_readme_without_the_list() {
        assert_eq!(
            readme_rules("# Doctrina\n\n- [`rules/a.md`](rules/a.md): a.\n"),
            BTreeMap::new()
        );
    }
}
