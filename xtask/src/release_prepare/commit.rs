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

//! Reads a commit message as a Conventional Commit, and sorts it into the section of the
//! changelog it belongs in, if any (CONVENTIONAL-COMMITS in `docs/specs.md`).
//!
//! A message is a Conventional Commit when its first line is `<type>[(<scope>)][!]: <summary>`:
//! a type of ASCII letters, an optional scope in parentheses, an optional `!`, a colon and a
//! space, and a summary that isn't empty. A breaking change has the `!`, or a footer line that
//! starts with `BREAKING CHANGE: ` or its synonym `BREAKING-CHANGE: `, in capitals. Types and
//! scopes are compared without regard to case, as the specification asks.

/// The sections of a version's notes in `CHANGELOG.md`, in the order they appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Section {
    /// A breaking change, of any type.
    Breaking,
    /// A `feat` commit.
    Features,
    /// A `fix` commit.
    Fixes,
    /// A `perf` commit.
    Performance,
}

impl Section {
    /// Every section, in the order they appear.
    pub(super) const ALL: [Section; 4] = [
        Section::Breaking,
        Section::Features,
        Section::Fixes,
        Section::Performance,
    ];

    /// The section's heading, without its `### `.
    pub(super) fn heading(self) -> &'static str {
        match self {
            Section::Breaking => "Breaking changes",
            Section::Features => "Features",
            Section::Fixes => "Fixes",
            Section::Performance => "Performance",
        }
    }
}

/// The scopes of commits that never change the published `agenticforge` package, which the
/// changelog leaves out: the development tool and the agents' rules and skills
/// (`.claude/rules/commits.md`, **Scopes**; the maintainer's choice on 2026-12-11).
const LEFT_OUT_SCOPES: [&str; 2] = ["xtask", "claude"];

/// The footer tokens that mark a breaking change. Only capitals count.
const BREAKING_TOKENS: [&str; 2] = ["BREAKING CHANGE: ", "BREAKING-CHANGE: "];

/// Where a commit goes in the changelog.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Sorted {
    /// An entry of `section`, with the text that follows its `- `.
    Entry(Section, String),
    /// A Conventional Commit that the changelog leaves out: its type is none of `feat`, `fix`,
    /// and `perf` and it doesn't break anything, or its scope is one of [`LEFT_OUT_SCOPES`].
    LeftOut,
    /// A message that isn't a Conventional Commit.
    NotConventional,
}

/// Sorts `message`, a whole commit message, into its section of the changelog.
///
/// An entry's text is the summary, after the scope in bold when there is one, such as
/// ``**cli:** add `list` and `show` ``. A breaking change with a footer has the footer's text in
/// place of the summary.
pub(super) fn sort(message: &str) -> Sorted {
    let Some(commit) = parse(message) else {
        return Sorted::NotConventional;
    };
    let kind = commit.kind.to_ascii_lowercase();
    let left_out = commit.scope.is_some_and(|scope| {
        LEFT_OUT_SCOPES
            .iter()
            .any(|left_out| scope.eq_ignore_ascii_case(left_out))
    });
    let section = match (&commit.breaking, kind.as_str()) {
        _ if left_out => return Sorted::LeftOut,
        (Breaking::Marked | Breaking::Noted(_), _) => Section::Breaking,
        (Breaking::No, "feat") => Section::Features,
        (Breaking::No, "fix") => Section::Fixes,
        (Breaking::No, "perf") => Section::Performance,
        (Breaking::No, _) => return Sorted::LeftOut,
    };
    let text = match commit.breaking {
        Breaking::Noted(note) => note,
        Breaking::No | Breaking::Marked => commit.summary.to_owned(),
    };
    match commit.scope {
        Some(scope) => Sorted::Entry(section, format!("**{scope}:** {text}")),
        None => Sorted::Entry(section, text),
    }
}

/// A commit message read as a Conventional Commit.
#[derive(Debug, PartialEq, Eq)]
struct Commit<'a> {
    /// The type, as written.
    kind: &'a str,
    /// The scope, as written, without its parentheses.
    scope: Option<&'a str>,
    /// The summary after `: `, without the spaces around it.
    summary: &'a str,
    /// Whether the commit breaks anything, and what its footer says about it.
    breaking: Breaking,
}

/// Whether a commit breaks anything.
#[derive(Debug, PartialEq, Eq)]
enum Breaking {
    /// It doesn't.
    No,
    /// It does, as a `!`, or a breaking-change footer with no text, marks it.
    Marked,
    /// It does, as its first breaking-change footer, which has this text, says.
    Noted(String),
}

/// Reads `message` as a Conventional Commit, or returns `None` when it isn't one.
fn parse(message: &str) -> Option<Commit<'_>> {
    let first = message.lines().next()?;
    let (head, summary) = first.split_once(": ")?;
    let summary = summary.trim();
    let (head, marked) = match head.strip_suffix('!') {
        Some(head) => (head, true),
        None => (head, false),
    };
    let (kind, scope) = match head.split_once('(') {
        Some((kind, rest)) => {
            let scope = rest.strip_suffix(')')?;
            let allowed = |c: char| !c.is_whitespace() && c != '(' && c != ')';
            if scope.is_empty() || !scope.chars().all(allowed) {
                return None;
            }
            (kind, Some(scope))
        }
        None => (head, None),
    };
    if summary.is_empty() || kind.is_empty() || !kind.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let breaking = match (marked, breaking_footer(message)) {
        (true, Breaking::No) => Breaking::Marked,
        (_, footer) => footer,
    };
    Some(Commit {
        kind,
        scope,
        summary,
        breaking,
    })
}

/// What the first breaking-change footer in `message`, after its first line, says: [`Breaking::No`]
/// when there is none, and [`Breaking::Marked`] when it has no text after its token.
///
/// The footer's text runs to the next line that starts another footer, or to the end of the
/// message, as the specification says a footer's value may hold newlines. Its lines are trimmed
/// and joined with spaces, so the entry stays one list item.
fn breaking_footer(message: &str) -> Breaking {
    let mut lines = message.lines().skip(1);
    let Some(first) = lines.find_map(|line| {
        BREAKING_TOKENS
            .iter()
            .find_map(|token| line.strip_prefix(token))
    }) else {
        return Breaking::No;
    };
    let rest = lines.take_while(|line| !starts_footer(line));
    let lines: Vec<&str> = std::iter::once(first)
        .chain(rest)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        Breaking::Marked
    } else {
        Breaking::Noted(lines.join(" "))
    }
}

/// Whether `line` starts a footer: a token of ASCII letters, digits, and `-`, or
/// `BREAKING CHANGE`, followed by `: ` or ` #`, such as `Refs: M2.4` or `Closes #12`.
fn starts_footer(line: &str) -> bool {
    let token_end = line
        .bytes()
        .position(|b| !(b.is_ascii_alphanumeric() || b == b'-'))
        .unwrap_or(line.len());
    let rest = line.get(token_end..).unwrap_or_default();
    let token = token_end > 0 && (rest.starts_with(": ") || rest.starts_with(" #"));
    token || line.starts_with(BREAKING_TOKENS[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(section: Section, text: &str) -> Sorted {
        Sorted::Entry(section, text.to_owned())
    }

    #[test]
    fn sorts_each_listed_type_into_its_section() {
        let cases = [
            (
                "feat: add `remove`",
                entry(Section::Features, "add `remove`"),
            ),
            (
                "feat(cli): add `list` and `show` (M2.4)",
                entry(Section::Features, "**cli:** add `list` and `show` (M2.4)"),
            ),
            (
                "fix(catalog): sync Doctrina at d1320e92b6bf",
                entry(Section::Fixes, "**catalog:** sync Doctrina at d1320e92b6bf"),
            ),
            (
                "perf: read the index once\n\nBefore: 3 ms. After: 1 ms.\n",
                entry(Section::Performance, "read the index once"),
            ),
        ];
        for (message, sorted) in cases {
            assert_eq!(sort(message), sorted, "{message:?}");
        }
    }

    #[test]
    fn compares_types_and_scopes_without_regard_to_case() {
        assert_eq!(
            sort("FEAT(CLI): add a flag"),
            entry(Section::Features, "**CLI:** add a flag")
        );
        assert_eq!(sort("Fix: a typo"), entry(Section::Fixes, "a typo"));
        assert_eq!(sort("feat(XTask): add a check"), Sorted::LeftOut);
        assert_eq!(sort("fix(Claude): a rule"), Sorted::LeftOut);
    }

    #[test]
    fn marks_a_breaking_change_with_a_bang_in_any_type() {
        assert_eq!(
            sort("refactor!: drop the `--all` flag"),
            entry(Section::Breaking, "drop the `--all` flag")
        );
        assert_eq!(
            sort("feat(cli)!: number the prompt from 0"),
            entry(Section::Breaking, "**cli:** number the prompt from 0")
        );
    }

    #[test]
    fn uses_the_text_of_a_breaking_change_footer() {
        let message = "feat(cli): add exit code 5\n\
                       \n\
                       A body that says why.\n\
                       \n\
                       BREAKING CHANGE: `remove` exits with 5\n\
                       \x20 when a file changed,\r\n\
                       \n\
                       and asks first.\n\
                       Refs: M3.3\n\
                       BREAKING CHANGE: a second footer, not used\n";
        assert_eq!(
            sort(message),
            entry(
                Section::Breaking,
                "**cli:** `remove` exits with 5 when a file changed, and asks first."
            )
        );
        assert_eq!(
            sort("docs: rename the record file\n\nBREAKING-CHANGE: the record moved"),
            entry(Section::Breaking, "the record moved")
        );
        assert_eq!(
            sort("fix!: drop a flag\n\nBREAKING CHANGE: the flag is gone\n"),
            entry(Section::Breaking, "the flag is gone")
        );
    }

    #[test]
    fn marks_a_breaking_change_whose_footer_has_no_text_with_its_summary() {
        assert_eq!(
            sort("fix: drop a flag\n\nBREAKING CHANGE: \nRefs: M3.3\n"),
            entry(Section::Breaking, "drop a flag")
        );
    }

    #[test]
    fn reads_only_a_footer_in_capitals_after_the_first_line() {
        assert_eq!(
            sort("feat: add a flag\n\nbreaking change: not in capitals\n"),
            entry(Section::Features, "add a flag")
        );
        assert_eq!(
            sort("feat: add a flag\n\nBreaking-Change: not in capitals\n"),
            entry(Section::Features, "add a flag")
        );
        assert_eq!(
            sort("feat: add a flag\n\nA BREAKING CHANGE: not at the start\n"),
            entry(Section::Features, "add a flag")
        );
        assert_eq!(
            sort("BREAKING CHANGE: on the first line"),
            Sorted::NotConventional
        );
    }

    #[test]
    fn leaves_out_the_other_types() {
        for kind in [
            "docs", "test", "refactor", "style", "build", "ci", "chore", "revert", "wip",
        ] {
            let message = format!("{kind}: change something");
            assert_eq!(sort(&message), Sorted::LeftOut, "{message}");
            let message = format!("{kind}(deps): change something");
            assert_eq!(sort(&message), Sorted::LeftOut, "{message}");
        }
    }

    #[test]
    fn leaves_out_the_scopes_outside_the_package_even_when_breaking() {
        for message in [
            "feat(xtask): add `cargo xtask release prepare`",
            "fix(xtask): leave the Cursor copies out",
            "chore(claude): sync the rules",
            "feat(xtask)!: rename `deps`",
            "fix(claude): a rule\n\nBREAKING CHANGE: the rule moved\n",
        ] {
            assert_eq!(sort(message), Sorted::LeftOut, "{message}");
        }
    }

    #[test]
    fn rejects_a_message_that_is_not_a_conventional_commit() {
        for message in [
            "",
            "\n\nfeat: after blank lines",
            "Merge pull request #9 from jabbott-iii/dependabot",
            "Revert \"feat: add `remove`\"",
            "feat:add without a space",
            "feat: ",
            "feat:    ",
            ": no type",
            "feat x: a space in the type",
            "fe-at: a hyphen in the type",
            "feat2: a digit in the type",
            "feat (cli): a space before the scope",
            "feat(): an empty scope",
            "feat(a b): a space in the scope",
            "feat((cli)): nested parentheses",
            "feat(a)(b): two scopes",
            "feat(cli: no closing parenthesis",
            "feat!(cli): the bang before the scope",
            "feat(cli)!!: two bangs",
        ] {
            assert_eq!(sort(message), Sorted::NotConventional, "{message:?}");
        }
    }

    #[test]
    fn trims_the_summary_and_reads_windows_line_endings() {
        assert_eq!(
            sort("fix:   spaced out  \r\n\r\nBody.\r\n"),
            entry(Section::Fixes, "spaced out")
        );
        assert_eq!(
            sort("fix(cli): a colon: in the summary"),
            entry(Section::Fixes, "**cli:** a colon: in the summary")
        );
    }

    #[test]
    fn knows_where_a_footer_starts() {
        for line in [
            "Refs: M2.4",
            "Closes #12",
            "Reviewed-by: Z",
            "BREAKING CHANGE: x",
            "BREAKING-CHANGE: x",
        ] {
            assert!(starts_footer(line), "{line:?}");
        }
        for line in [
            "",
            "plain text",
            ": no token",
            " #12",
            "Refs:M2.4",
            "Two words: no",
            "BREAKING CHANGE:x",
        ] {
            assert!(!starts_footer(line), "{line:?}");
        }
    }

    #[test]
    fn lists_the_sections_in_order_with_their_headings() {
        assert_eq!(
            Section::ALL.map(Section::heading),
            ["Breaking changes", "Features", "Fixes", "Performance"]
        );
    }
}
