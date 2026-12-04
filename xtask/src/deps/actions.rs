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

//! The action check: every `uses:` in a workflow names an allowed action, pinned to a commit.
//!
//! The pins are recorded in the `uses:` lines themselves, as a full commit hash followed by a
//! comment that names the version, such as `# v7.0.1`. Dependabot updates both. This was the
//! maintainer's choice on 2026-12-04, over GitHub's workflow lockfile, which needs a GitHub CLI
//! extension that `dependencies.md` doesn't list.
//!
//! The check reads lines, not a YAML document, so it reports every `uses:` it can't read instead
//! of skipping it. It reads a `uses` key at the start of a line, after an optional `- `, with a
//! plain or quoted value on the same line. Any other `uses:` is unreadable: one inside a flow
//! mapping (`{uses: …}`), a value on the next line, a quoted value with escapes, and an alias or
//! a tag. It doesn't decode YAML escapes in key names, which only a full YAML parser could do.

use super::{Location, Problem, Report};

/// The organizations whose every action is allowed (`dependencies.md`, **Platform**).
const ALLOWED_OWNERS: [&str; 2] = ["actions", "github"];

/// The actions allowed from other organizations (`dependencies.md`, **Platform**).
const ALLOWED_ACTIONS: [(&str, &str); 1] = [("rust-lang", "crates-io-auth-action")];

/// Says whether `file`, a path from the repository root, is a workflow: a `.yml` or `.yaml` file
/// directly in `.github/workflows/`, where GitHub Actions looks for them.
pub(super) fn is_workflow(file: &str) -> bool {
    file.strip_prefix(".github/workflows/").is_some_and(|name| {
        !name.contains('/')
            && [".yml", ".yaml"]
                .iter()
                .any(|extension| name.len() > extension.len() && name.ends_with(extension))
    })
}

/// Checks every `uses:` in `text`, the contents of the workflow `file`.
pub(super) fn check_workflow(file: &str, text: &str, report: &mut Report) {
    for (index, line) in text.lines().enumerate() {
        let location = || Location {
            file: file.to_owned(),
            line: index + 1,
        };
        let action = match find_uses(line) {
            Uses::Absent => continue,
            Uses::Unreadable => {
                report.problems.push(Problem::UnreadableUses(location()));
                continue;
            }
            Uses::Value(action) => action,
        };
        report.actions += 1;
        let problem = match judge(action) {
            Verdict::Allowed => continue,
            Verdict::ThirdParty => Problem::ThirdPartyAction {
                location: location(),
                action: action.to_owned(),
            },
            Verdict::Unpinned => Problem::UnpinnedAction {
                location: location(),
                action: action.to_owned(),
            },
            Verdict::Local => Problem::LocalAction {
                location: location(),
                action: action.to_owned(),
            },
        };
        report.problems.push(problem);
    }
}

/// What one line holds.
#[derive(Debug, PartialEq, Eq)]
enum Uses<'a> {
    /// No `uses:`.
    Absent,
    /// A `uses:` key with this value.
    Value(&'a str),
    /// A `uses:` that the check can't read.
    Unreadable,
}

fn find_uses(line: &str) -> Uses<'_> {
    let content = line.trim_start_matches([' ', '\t']);
    if content.starts_with('#') {
        return Uses::Absent;
    }
    let content = match content.strip_prefix('-') {
        Some(rest) if rest.starts_with([' ', '\t']) => rest.trim_start_matches([' ', '\t']),
        _ => content,
    };
    if let Some(value) = strip_uses_key(content) {
        return read_value(value);
    }
    if mentions_uses_key(line) {
        Uses::Unreadable
    } else {
        Uses::Absent
    }
}

/// Returns the text after the colon when `content` starts with a `uses` key, plain or quoted.
fn strip_uses_key(content: &str) -> Option<&str> {
    ["uses", "\"uses\"", "'uses'"].iter().find_map(|key| {
        let value = content
            .strip_prefix(key)?
            .trim_start_matches([' ', '\t'])
            .strip_prefix(':')?;
        (value.is_empty() || value.starts_with([' ', '\t'])).then_some(value)
    })
}

/// Says whether `line` has `uses`, maybe quoted, followed by a colon, anywhere a key could be.
fn mentions_uses_key(line: &str) -> bool {
    line.match_indices("uses").any(|(start, word)| {
        let before = line.get(..start).unwrap_or_default();
        let before = before.strip_suffix(['"', '\'']).unwrap_or(before);
        let starts_a_word = before
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '-'));
        let after = line.get(start + word.len()..).unwrap_or_default();
        let after = after.strip_prefix(['"', '\'']).unwrap_or(after);
        starts_a_word && after.trim_start_matches([' ', '\t']).starts_with(':')
    })
}

/// Reads the value of a `uses` key: a plain scalar, or a quoted one without escapes, then an
/// optional comment.
fn read_value(value: &str) -> Uses<'_> {
    let value = value.trim_matches([' ', '\t']);
    let (scalar, rest) = match value.chars().next() {
        None => return Uses::Unreadable,
        Some(quote @ ('"' | '\'')) => {
            let inner = value.get(1..).unwrap_or_default();
            let Some((scalar, rest)) = inner.split_once(quote) else {
                return Uses::Unreadable;
            };
            // A backslash starts an escape in double quotes, and `''` is a quote in single
            // quotes; the check reads neither.
            if (quote == '"' && scalar.contains('\\')) || rest.starts_with('\'') {
                return Uses::Unreadable;
            }
            (scalar, rest)
        }
        // An anchor, alias, tag, block scalar, flow collection, or reserved character.
        Some('&' | '*' | '!' | '|' | '>' | '{' | '[' | '%' | '@' | '`') => {
            return Uses::Unreadable;
        }
        Some(_) => match comment_start(value) {
            Some(start) => (value.get(..start).unwrap_or_default(), ""),
            None => (value, ""),
        },
    };
    let scalar = scalar.trim_end_matches([' ', '\t']);
    let rest = rest.trim_start_matches([' ', '\t']);
    if scalar.is_empty() || !(rest.is_empty() || rest.starts_with('#')) {
        return Uses::Unreadable;
    }
    Uses::Value(scalar)
}

/// The byte offset of the comment in a plain scalar: a `#` at its start or after a space or tab.
fn comment_start(value: &str) -> Option<usize> {
    value
        .match_indices('#')
        .map(|(start, _)| start)
        .find(|&start| {
            value
                .get(..start)
                .and_then(|before| before.chars().next_back())
                .is_none_or(|c| c == ' ' || c == '\t')
        })
}

/// Whether an action reference is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Allowed,
    ThirdParty,
    Unpinned,
    Local,
}

/// Judges `action`, the value of a `uses:`.
fn judge(action: &str) -> Verdict {
    if let Some(path) = action
        .strip_prefix("./")
        .or_else(|| action.strip_prefix("$/"))
    {
        return if is_workflow(path) {
            Verdict::Allowed
        } else {
            Verdict::Local
        };
    }
    let (path, reference) = match action.split_once('@') {
        Some((path, reference)) => (path, Some(reference)),
        None => (action, None),
    };
    let segments: Vec<&str> = path.split('/').collect();
    // A path with an empty, `.`, or `..` segment isn't a plain `owner/repo/path`, so the check
    // doesn't trust its first two segments to name the repository.
    let well_formed = segments
        .iter()
        .all(|segment| !matches!(*segment, "" | "." | ".."));
    let allowed = well_formed
        && match segments.as_slice() {
            [owner, repository, ..] => {
                ALLOWED_OWNERS.contains(owner) || ALLOWED_ACTIONS.contains(&(*owner, *repository))
            }
            [_] | [] => false,
        };
    if !allowed {
        Verdict::ThirdParty
    } else if reference.is_some_and(is_commit_hash) {
        Verdict::Allowed
    } else {
        Verdict::Unpinned
    }
}

/// Says whether `reference` is a full commit hash: 40 lowercase hexadecimal digits.
fn is_commit_hash(reference: &str) -> bool {
    reference.len() == 40
        && reference
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "3d3c42e5aac5ba805825da76410c181273ba90b1";
    const FILE: &str = ".github/workflows/ci.yml";

    fn check(text: &str) -> Report {
        let mut report = Report::default();
        check_workflow(FILE, text, &mut report);
        report
    }

    fn at(line: usize) -> Location {
        Location {
            file: FILE.to_owned(),
            line,
        }
    }

    #[test]
    fn finds_workflows_only_directly_in_the_workflows_folder() {
        assert!(is_workflow(".github/workflows/ci.yml"));
        assert!(is_workflow(".github/workflows/release.yaml"));
        assert!(!is_workflow(".github/workflows/.yml"));
        assert!(!is_workflow(".github/workflows/notes.md"));
        assert!(!is_workflow(".github/workflows/old/ci.yml"));
        assert!(!is_workflow(".github/dependabot.yml"));
        assert!(!is_workflow("docs/.github/workflows/ci.yml"));
    }

    #[test]
    fn accepts_pinned_actions_of_the_allowed_owners() {
        let text = format!(
            "jobs:\n\
             \x20 a:\n\
             \x20   steps:\n\
             \x20     - uses: actions/checkout@{HASH} # v7.0.1\n\
             \x20     - name: Analyze\n\
             \x20       uses: github/codeql-action/analyze@{HASH}\n\
             \x20     - uses: rust-lang/crates-io-auth-action@{HASH}\n\
             \x20     -\tuses:\t\"actions/cache@{HASH}\"\t# quoted\n\
             \x20     - 'uses' : 'actions/attest@{HASH}'\n"
        );
        assert_eq!(
            check(&text),
            Report {
                actions: 5,
                ..Report::default()
            }
        );
    }

    #[test]
    fn accepts_local_reusable_workflows() {
        let text = "jobs:\n  a:\n    uses: ./.github/workflows/build.yml\n  b:\n    uses: $/.github/workflows/test.yaml\n";
        assert_eq!(
            check(text),
            Report {
                actions: 2,
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_third_party_actions() {
        let text = format!(
            "- uses: someone/action@{HASH}\n\
             - uses: rust-lang/other-action@{HASH}\n\
             - uses: actionsx/checkout@{HASH}\n\
             - uses: docker://alpine:3.22\n\
             - uses: docker://ghcr.io/github/image@sha256:{HASH}\n\
             - uses: actions/../someone/evil@{HASH}\n\
             - uses: actions@{HASH}\n"
        );
        let problems: Vec<Problem> = text
            .lines()
            .enumerate()
            .map(|(index, line)| Problem::ThirdPartyAction {
                location: at(index + 1),
                action: line.trim_start_matches("- uses: ").to_owned(),
            })
            .collect();
        assert_eq!(
            check(&text),
            Report {
                actions: 7,
                problems,
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_actions_pinned_to_a_tag_a_branch_or_nothing() {
        let short = &HASH[..39];
        let upper = HASH.to_uppercase();
        let text = format!(
            "- uses: actions/checkout@v7.0.1\n\
             - uses: actions/checkout@main\n\
             - uses: actions/checkout\n\
             - uses: actions/checkout@{short}\n\
             - uses: actions/checkout@{upper}\n\
             - uses: actions/checkout@{HASH}0\n"
        );
        let problems: Vec<Problem> = text
            .lines()
            .enumerate()
            .map(|(index, line)| Problem::UnpinnedAction {
                location: at(index + 1),
                action: line.trim_start_matches("- uses: ").to_owned(),
            })
            .collect();
        assert_eq!(
            check(&text),
            Report {
                actions: 6,
                problems,
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_local_actions() {
        let text = "- uses: ./.github/actions/setup\n\
                    - uses: $/tools/action\n\
                    - uses: ./.github/workflows/sub/ci.yml\n\
                    - uses: ./.github/workflows/ci.yml@main\n";
        let problems: Vec<Problem> = text
            .lines()
            .enumerate()
            .map(|(index, line)| Problem::LocalAction {
                location: at(index + 1),
                action: line.trim_start_matches("- uses: ").to_owned(),
            })
            .collect();
        assert_eq!(
            check(text),
            Report {
                actions: 4,
                problems,
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_uses_it_cannot_read() {
        let text = "- {uses: someone/action@v1}\n\
                    - name: a\n  \"uses\":someone/action@v1\n\
                    - uses:\n    someone/action@v1\n\
                    - uses: \"actions/checkout\\x40main\"\n\
                    - uses: 'it''s'\n\
                    - uses: \"unterminated\n\
                    - uses: \"actions/checkout@v1\" trailing\n\
                    - uses: *step\n\
                    - uses: !!str someone/action@v1\n\
                    - uses: |\n\
                    - uses: # only a comment\n\
                    - run: echo hi; uses: someone/action@v1\n";
        let problems = [1, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14]
            .into_iter()
            .map(|line| Problem::UnreadableUses(at(line)))
            .collect();
        assert_eq!(
            check(text),
            Report {
                problems,
                ..Report::default()
            }
        );
    }

    #[test]
    fn ignores_comments_and_words_that_contain_uses() {
        let text = "# uses: someone/action@v1\n\
                    \x20 # - uses: someone/action@v1\n\
                    - name: reuses: nothing\n\
                    - causes: nothing\n\
                    - uses_cache: true\n\
                    - name: the build uses rustc\n";
        assert_eq!(check(text), Report::default());
    }

    #[test]
    fn reads_values_with_comments_and_spacing() {
        assert_eq!(find_uses("uses: a/b@c # v1"), Uses::Value("a/b@c"));
        assert_eq!(
            find_uses("uses: a/b@c#not-a-comment"),
            Uses::Value("a/b@c#not-a-comment")
        );
        assert_eq!(find_uses("uses : a/b@c"), Uses::Value("a/b@c"));
        assert_eq!(find_uses("  -   uses: 'a/b@c'  "), Uses::Value("a/b@c"));
        assert_eq!(find_uses("uses: \"a/b@c\" # v1"), Uses::Value("a/b@c"));
        assert_eq!(find_uses("uses: ''"), Uses::Unreadable);
        assert_eq!(find_uses("-uses: a/b@c"), Uses::Absent);
        assert_eq!(find_uses("usesx: a"), Uses::Absent);
        assert_eq!(find_uses(""), Uses::Absent);
    }

    #[test]
    fn counts_lines_with_windows_line_endings() {
        let text = format!("name: ci\r\nsteps:\r\n  - uses: someone/action@{HASH}\r\n");
        assert_eq!(
            check(&text).problems,
            vec![Problem::ThirdPartyAction {
                location: at(3),
                action: format!("someone/action@{HASH}"),
            }]
        );
    }
}
