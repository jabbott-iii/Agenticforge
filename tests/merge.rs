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

//! Merge tests on Doctrina's real rules: each rule in the catalog, each rule as Doctrina first
//! added it, from `tests/fixtures/rules/`, and this repository's own filled-in copies, in
//! `.claude/rules/`. Task M3.1 built the merge, `install::merge_rule`, and the section reader it
//! uses, `formats::markdown`.
//!
//! The unit tests beside those modules use small rules made up for each case. These tests are
//! here because the `formats` and `install` layers may not use `catalog`
//! (`docs/01-architecture.md`, "Layers"). Each test fills in an installed rule's values with
//! `fill`, which works on lines alone, apart from the code under test: a value is a line that
//! starts with `- **` and the lines after it that start with two spaces, which is how Doctrina
//! writes every value.

use std::fmt::Write as _;

use agenticforge::catalog::{self, Kind};
use agenticforge::formats::markdown;
use agenticforge::install::{Dropped, merge_rule};

/// Whether a value's text holds something a project wrote, rather than its placeholder, found
/// by text alone.
fn is_filled_in(text: &str) -> bool {
    !text.trim_start().starts_with("[FILL IN")
}

fn dropped(name: &str, text: &str) -> Dropped {
    Dropped {
        name: name.to_owned(),
        text: text.to_owned(),
    }
}

/// Each rule in the catalog.
fn rule_entries() -> Vec<&'static catalog::Entry> {
    let entries: Vec<_> = catalog::ENTRIES
        .iter()
        .filter(|entry| entry.kind == Kind::Rule)
        .collect();
    assert_ne!(entries.len(), 0);
    entries
}

/// The text of a rule entry.
fn main_text(entry: &catalog::Entry) -> &'static str {
    entry.main_file().unwrap().text
}

/// Each rule as Doctrina first added it, for the rules whose text has changed since, from
/// `tests/fixtures/rules/`.
const FIRST: &[(&str, &str)] = &[
    ("android", include_str!("fixtures/rules/android.md")),
    ("commits", include_str!("fixtures/rules/commits.md")),
    ("flutter", include_str!("fixtures/rules/flutter.md")),
    ("kotlin", include_str!("fixtures/rules/kotlin.md")),
    (
        "kotlin-multiplatform",
        include_str!("fixtures/rules/kotlin-multiplatform.md"),
    ),
    ("lua", include_str!("fixtures/rules/lua.md")),
    ("perl", include_str!("fixtures/rules/perl.md")),
    (
        "roadmap-and-docs",
        include_str!("fixtures/rules/roadmap-and-docs.md"),
    ),
    ("rust", include_str!("fixtures/rules/rust.md")),
    ("swift", include_str!("fixtures/rules/swift.md")),
    (
        "teaching-materials",
        include_str!("fixtures/rules/teaching-materials.md"),
    ),
    (
        "web-front-end",
        include_str!("fixtures/rules/web-front-end.md"),
    ),
];

/// The record of where [`FIRST`] came from.
const SOURCE: &str = include_str!("fixtures/rules/SOURCE");

/// This repository's own copies of the rules it adopted, with their values filled in.
const ADOPTED: &[(&str, &str)] = &[
    ("commits", include_str!("../.claude/rules/commits.md")),
    (
        "dependencies",
        include_str!("../.claude/rules/dependencies.md"),
    ),
    (
        "pair-programming",
        include_str!("../.claude/rules/pair-programming.md"),
    ),
    (
        "roadmap-and-docs",
        include_str!("../.claude/rules/roadmap-and-docs.md"),
    ),
    ("rust", include_str!("../.claude/rules/rust.md")),
    ("testing", include_str!("../.claude/rules/testing.md")),
    ("writing", include_str!("../.claude/rules/writing.md")),
];

/// The section of `rule`, from its heading to the next heading of level 2, found by text
/// alone: the line [`markdown::HEADING`], which every Doctrina rule has once.
fn section(rule: &str) -> std::ops::Range<usize> {
    let start = rule.find("\n## Project details\n").unwrap() + 1;
    let end = rule[start + 1..]
        .find("\n## ")
        .map_or(rule.len(), |at| start + 2 + at);
    start..end
}

/// Each value's name in the section of `rule`, in order, found by text alone.
fn names(rule: &str) -> Vec<&str> {
    rule[section(rule)]
        .lines()
        .filter_map(|line| line.strip_prefix("- **")?.split_once(":**"))
        .map(|(name, _)| name)
        .collect()
}

/// `rule` with the value of each name in the section replaced by what `value` returns for
/// it, if anything: the bullet's line and the lines after it that start with two spaces.
fn fill(rule: &str, value: impl Fn(&str) -> Option<String>) -> String {
    let section = section(rule);
    let mut text = rule[..section.start].to_owned();
    let mut replacing = false;
    for line in rule[section.clone()].split_inclusive('\n') {
        let bullet = line
            .strip_prefix("- **")
            .and_then(|rest| rest.split_once(":**"));
        match bullet.map(|(name, _)| (name, value(name))) {
            Some((name, Some(new))) => {
                writeln!(text, "- **{name}:**{new}").unwrap();
                replacing = true;
            }
            None if replacing && line.starts_with("  ") => {}
            Some((_, None)) | None => {
                text.push_str(line);
                replacing = false;
            }
        }
    }
    text.push_str(&rule[section.end..]);
    text
}

/// The value a test fills in for `name` in `rule`: several lines, a nested list, a code
/// block with a heading and a bullet at the start of lines in it, and a placeholder that
/// isn't at its start.
fn filled_value(rule: &str, name: &str) -> String {
    format!(
        " the {name} of a project that uses {rule},\n  on two lines, with a list:\n  \
         - one\n  - two, see [FILL IN: not a placeholder here]\n  ```text\n\
         ## not a heading\n- not a value\n  ```"
    )
}

#[test]
fn merge_of_each_rule_from_its_first_doctrina_version_keeps_every_filled_in_value() {
    for entry in rule_entries() {
        let current = main_text(entry);
        let older = FIRST
            .iter()
            .find(|(name, _)| *name == entry.name)
            .map_or(current, |(_, text)| *text);
        let older_names = names(older);
        let current_names = names(current);
        let installed = fill(older, |name| Some(filled_value(entry.name, name)));
        let merged = merge_rule(&installed, current).unwrap();
        let expected = fill(current, |name| {
            older_names
                .contains(&name)
                .then(|| filled_value(entry.name, name))
        });
        assert_eq!(merged.text, expected, "{}", entry.name);
        // Doctrina has removed no value yet, so the list is empty for every rule today.
        let gone: Vec<_> = older_names
            .iter()
            .filter_map(|name| {
                (!current_names.contains(name))
                    .then_some(dropped(name, &filled_value(entry.name, name)))
            })
            .collect();
        assert_eq!(merged.dropped, gone, "{}", entry.name);
    }
}

#[test]
fn merge_of_a_rule_from_its_first_version_adds_each_new_value_as_a_placeholder() {
    // The values Doctrina added to these rules after their first versions.
    let added = [
        ("kotlin", "Languages"),
        ("lua", "Languages"),
        ("roadmap-and-docs", "Gate evidence"),
        ("rust", "Languages"),
        ("web-front-end", "Languages"),
    ];
    for (rule, name) in added {
        let (_, older) = FIRST.iter().find(|(first, _)| *first == rule).unwrap();
        let entry = rule_entries().into_iter().find(|e| e.name == rule).unwrap();
        let current = main_text(entry);
        assert!(!names(older).contains(&name), "{rule}");
        let installed = fill(older, |name| Some(filled_value(rule, name)));
        let merged = merge_rule(&installed, current).unwrap();
        let placeholder = markdown::project_details(current)
            .unwrap()
            .values()
            .iter()
            .find(|value| value.name() == name)
            .unwrap()
            .text();
        assert!(placeholder.trim_start().starts_with("[FILL IN: "), "{rule}");
        assert!(
            merged
                .text
                .contains(&format!("- **{name}:**{placeholder}\n")),
            "{rule}"
        );
    }
}

#[test]
fn merge_fixtures_are_the_rules_that_changed_since_doctrina_first_added_them() {
    let listed: Vec<&str> = SOURCE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let (name, commit) = line.split_once(' ').unwrap();
            assert_eq!(commit.len(), 40, "{line}");
            assert!(
                commit.bytes().all(|byte| byte.is_ascii_hexdigit()),
                "{line}"
            );
            name
        })
        .collect();
    let fixtures: Vec<&str> = FIRST.iter().map(|(name, _)| *name).collect();
    assert_eq!(listed, fixtures);
    for (name, text) in FIRST {
        let entry = rule_entries()
            .into_iter()
            .find(|e| e.name == *name)
            .unwrap();
        assert_ne!(*text, main_text(entry), "{name}");
    }
}

#[test]
fn merge_of_this_repository_s_own_rules_keeps_each_value_it_filled_in() {
    for (name, installed) in ADOPTED {
        let entry = rule_entries()
            .into_iter()
            .find(|e| e.name == *name)
            .unwrap();
        let current = main_text(entry);
        let merged = merge_rule(installed, current).unwrap();
        let current_names = names(current);
        let read = markdown::project_details(installed).unwrap();
        let values = read.values();
        assert!(!values.is_empty(), "{name}");
        for value in values {
            assert!(is_filled_in(value.text()), "{name}: {}", value.name());
            let line = format!("- **{}:**{}\n", value.name(), value.text());
            assert_eq!(
                merged.text.contains(&line),
                current_names.contains(&value.name()),
                "{name}: {}",
                value.name()
            );
        }
        let gone: Vec<_> = values
            .iter()
            .filter_map(|value| {
                (!current_names.contains(&value.name()))
                    .then_some(dropped(value.name(), value.text()))
            })
            .collect();
        assert_eq!(merged.dropped, gone, "{name}");
    }
}

#[test]
fn merge_reads_every_rule_in_the_catalog_into_pieces_that_join_back() {
    for entry in rule_entries() {
        let text = main_text(entry);
        let details = markdown::project_details(text).unwrap();
        let mut joined = String::new();
        for value in details.values() {
            joined.push_str(value.before());
            joined.push_str(value.text());
        }
        joined.push_str(details.rest());
        assert_eq!(joined, text, "{}", entry.name);
        assert_ne!(details.values().len(), 0, "{}", entry.name);
        for value in details.values() {
            assert!(
                value.text().trim_start().starts_with("[FILL IN: "),
                "{}: {}",
                entry.name,
                value.name()
            );
            assert!(
                value.text().ends_with(']'),
                "{}: {}",
                entry.name,
                value.name()
            );
        }
    }
}

#[test]
fn merge_gives_back_the_new_text_for_an_installed_rule_with_nothing_filled_in() {
    for entry in rule_entries() {
        let text = main_text(entry);
        let merged = merge_rule(text, text).unwrap();
        assert_eq!(merged.text, text, "{}", entry.name);
        assert_eq!(merged.dropped, [], "{}", entry.name);
    }
}
