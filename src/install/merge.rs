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

//! [`merge_rule`], which carries the values a project filled in to a rule's new text, and
//! [`general_hash`], which tells an edit to a rule's general text from those values.
//!
//! When Doctrina changes a rule, an update replaces the rule's general text and keeps the values
//! the project filled in under **Project details** (ADR-0006, Doctrina is embedded from a pinned
//! commit, and updates keep each rule's **Project details**). "Updating a rule" in
//! `docs/subsystems/install.md` is the design, and [`markdown`] reads the section.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::hash::Fnv1a;
use crate::formats::markdown;

/// What a value starts with, after any whitespace, until a project fills it in.
const PLACEHOLDER: &str = "[FILL IN";

/// A rule's new text with the values a project filled in, from [`merge_rule`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merged {
    /// The new rule, in which each value of **Project details** that the installed rule filled
    /// in, under the same name, replaces the new rule's own. Every other byte is the new rule's.
    /// The values taken from the installed rule have `\n` line endings, as the catalog's text
    /// has.
    pub text: String,
    /// Each value the installed rule filled in whose name the new rule doesn't have, in the order
    /// of the installed rule. [`Merged::text`] leaves them out, so an update shows them and drops
    /// them only when the user agrees.
    pub dropped: Vec<Dropped>,
}

/// A filled-in value whose name the new rule doesn't have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dropped {
    /// Its name, such as `Toolchain`.
    pub name: String,
    /// The value, as [`markdown::Value::text`] gives it, with `\n` line endings.
    pub text: String,
}

/// Which text of the rule [`merge_rule`] couldn't read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleText {
    /// The rule installed in the project.
    Installed,
    /// The rule's new text, from the catalog.
    New,
}

/// Why [`merge_rule`] can't merge a rule: the **Project details** of one of its texts can't be
/// read. The rule is left as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergeError {
    /// The text that can't be read.
    pub text: RuleText,
    /// What is wrong with it.
    pub problem: markdown::Error,
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.text {
            RuleText::Installed => "can't read the Project details of the installed rule",
            RuleText::New => "can't read the Project details of the rule's new text",
        })
    }
}

impl std::error::Error for MergeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.problem)
    }
}

/// Returns the `new` text of a rule with the values that the `installed` rule filled in.
///
/// The text before, between, and after the values is the new rule's. For each value of the new
/// rule's **Project details**, the installed rule's value of the same name takes its place,
/// unless that value still starts with `[FILL IN`, after any whitespace. A value only the new
/// rule has keeps its placeholder. A value the installed rule filled in that the new rule has no
/// name for is in [`Merged::dropped`], and a placeholder the new rule has no name for is left
/// out, since it holds nothing the project wrote. A renamed value is both: its new name gets the
/// new rule's placeholder, and its old value is dropped.
///
/// # Errors
///
/// Returns a [`MergeError`] when either text's **Project details** can't be read: the new text
/// first, then the installed one. Its `problem` is the error from
/// [`markdown::project_details`], such as [`markdown::Error::NoSection`] for a rule without the
/// section, and [`markdown::Error::SecondSection`] for one with it twice.
///
/// # Examples
///
/// ```
/// use agenticforge::install::{Dropped, merge_rule};
///
/// # fn main() -> Result<(), agenticforge::install::MergeError> {
/// let installed = "## Project details\n\
///                  \n\
///                  - **Toolchain:** Rust 1.100.0\n\
///                  - **Crates:** one, `agenticforge`\n";
/// let new = "## Project details\n\
///            \n\
///            New advice on filling it in.\n\
///            \n\
///            - **Crates:** [FILL IN: the crates]\n\
///            - **Languages:** [FILL IN: the languages]\n";
/// let merged = merge_rule(installed, new)?;
/// assert_eq!(
///     merged.text,
///     "## Project details\n\
///      \n\
///      New advice on filling it in.\n\
///      \n\
///      - **Crates:** one, `agenticforge`\n\
///      - **Languages:** [FILL IN: the languages]\n"
/// );
/// assert_eq!(
///     merged.dropped,
///     [Dropped { name: "Toolchain".to_owned(), text: " Rust 1.100.0".to_owned() }]
/// );
/// # Ok(())
/// # }
/// ```
pub fn merge_rule(installed: &str, new: &str) -> Result<Merged, MergeError> {
    let read = |text, which| {
        markdown::project_details(text).map_err(|problem| MergeError {
            text: which,
            problem,
        })
    };
    let new = read(new, RuleText::New)?;
    let installed = read(installed, RuleText::Installed)?;
    let filled: BTreeMap<&str, &str> = installed
        .values()
        .iter()
        .filter(|value| is_filled_in(value.text()))
        .map(|value| (value.name(), value.text()))
        .collect();
    let mut text = String::new();
    for value in new.values() {
        text.push_str(value.before());
        match filled.get(value.name()) {
            Some(own) => text.push_str(&own.replace("\r\n", "\n")),
            None => text.push_str(value.text()),
        }
    }
    text.push_str(new.rest());
    let names: BTreeSet<&str> = new.values().iter().map(markdown::Value::name).collect();
    let dropped = installed
        .values()
        .iter()
        .filter(|value| is_filled_in(value.text()) && !names.contains(value.name()))
        .map(|value| Dropped {
            name: value.name().to_owned(),
            text: value.text().replace("\r\n", "\n"),
        })
        .collect();
    Ok(Merged { text, dropped })
}

/// Returns the hash of a rule's general text: the rule with the text of each **Project details**
/// value left out, and with each `\r\n` read as `\n`.
///
/// The record of installed entries keeps it for each rule's file, beside the hash of the whole
/// file, so that an update can tell an edit to the general text, which it shows as a conflict,
/// from the values a project filled in, which [`merge_rule`] keeps. Each value's `- **Name:**`
/// stays in the general text, so a renamed value changes the hash. The hash is the 64-bit FNV-1a
/// of the text, as [`fnv1a`](super::fnv1a) computes it.
///
/// # Errors
///
/// Returns the error from [`markdown::project_details`] when the rule's **Project details** can't
/// be read, such as [`markdown::Error::NoSection`] for a rule without the section.
///
/// # Examples
///
/// ```
/// use agenticforge::install::general_hash;
///
/// # fn main() -> Result<(), agenticforge::formats::markdown::Error> {
/// let rule = "# Rule\n\n## Project details\n\n- **Crates:** [FILL IN: the crates]\n";
/// let filled_in = "# Rule\n\n## Project details\n\n- **Crates:** one, `agenticforge`\n";
/// let edited = "# My rule\n\n## Project details\n\n- **Crates:** [FILL IN: the crates]\n";
/// assert_eq!(general_hash(rule)?, general_hash(filled_in)?);
/// assert_eq!(general_hash(rule)?, general_hash(&rule.replace('\n', "\r\n"))?);
/// assert_ne!(general_hash(rule)?, general_hash(edited)?);
/// # Ok(())
/// # }
/// ```
pub fn general_hash(rule: &str) -> Result<u64, markdown::Error> {
    let rule = rule.replace("\r\n", "\n");
    let details = markdown::project_details(&rule)?;
    let mut hasher = Fnv1a::new();
    for value in details.values() {
        hasher.update(value.before().as_bytes());
    }
    hasher.update(details.rest().as_bytes());
    Ok(hasher.finish())
}

/// Whether a value's text holds something a project wrote, rather than its placeholder.
fn is_filled_in(text: &str) -> bool {
    !text.trim_start().starts_with(PLACEHOLDER)
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;
    use std::fmt::Write as _;

    use super::*;
    use crate::install::fnv1a;
    use crate::test_rng::TestRng;

    /// The general text around the section in the small fixtures.
    const TOP: &str = "---\npaths:\n  - \"**/*.rs\"\n---\n\n# Rule\n\nGeneral text.\n\n";
    const BOTTOM: &str = "\n## Next\n\nMore general text.\n";

    /// A small rule: [`TOP`], the section with `intro` and `values`, then [`BOTTOM`].
    fn rule(intro: &str, values: &[(&str, &str)]) -> String {
        let mut text = format!("{TOP}## Project details\n\n{intro}\n\n");
        for (name, value) in values {
            writeln!(text, "- **{name}:**{value}").unwrap();
        }
        text.push_str(BOTTOM);
        text
    }

    fn dropped(name: &str, text: &str) -> Dropped {
        Dropped {
            name: name.to_owned(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn merge_keeps_every_filled_in_value_and_takes_the_new_general_text() {
        let installed = rule(
            "Old advice.",
            &[
                ("Crates", " one, `agenticforge`,\n  and `xtask`"),
                ("Toolchain", " Rust 1.100.0"),
            ],
        )
        .replace("General text.", "Old general text.");
        let new = rule(
            "New advice.",
            &[
                ("Toolchain", " [FILL IN: the toolchain]"),
                ("Crates", " [FILL IN: the crates,\n  on two lines]"),
            ],
        );
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(
            merged.text,
            rule(
                "New advice.",
                &[
                    ("Toolchain", " Rust 1.100.0"),
                    ("Crates", " one, `agenticforge`,\n  and `xtask`"),
                ],
            )
        );
        assert_eq!(merged.dropped, []);
    }

    #[test]
    fn merge_gives_an_added_value_its_placeholder() {
        let installed = rule("Intro.", &[("Crates", " one")]);
        let new = rule(
            "Intro.",
            &[
                ("Crates", " [FILL IN: the crates]"),
                ("Languages", " [FILL IN: the languages]"),
            ],
        );
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(
            merged.text,
            rule(
                "Intro.",
                &[
                    ("Crates", " one"),
                    ("Languages", " [FILL IN: the languages]")
                ]
            )
        );
        assert_eq!(merged.dropped, []);
    }

    #[test]
    fn merge_drops_a_removed_value_only_from_the_text_and_lists_it() {
        let installed = rule(
            "Intro.",
            &[("Crates", " one"), ("Time", " the clock is\n  passed in")],
        );
        let new = rule("Intro.", &[("Crates", " [FILL IN: the crates]")]);
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(merged.text, rule("Intro.", &[("Crates", " one")]));
        assert_eq!(
            merged.dropped,
            [dropped("Time", " the clock is\n  passed in")]
        );
    }

    #[test]
    fn merge_gives_a_renamed_value_its_placeholder_and_lists_the_old_one() {
        let installed = rule("Intro.", &[("Crates", " one"), ("Logging", " none")]);
        let new = rule(
            "Intro.",
            &[
                ("Crates", " [FILL IN: the crates]"),
                ("Diagnostics", " [FILL IN: how code reports diagnostics]"),
            ],
        );
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(
            merged.text,
            rule(
                "Intro.",
                &[
                    ("Crates", " one"),
                    ("Diagnostics", " [FILL IN: how code reports diagnostics]")
                ]
            )
        );
        assert_eq!(merged.dropped, [dropped("Logging", " none")]);
    }

    #[test]
    fn merge_takes_the_new_placeholder_for_a_value_the_project_left_unfilled() {
        let installed = rule(
            "Intro.",
            &[
                ("A", " [FILL IN: old words]"),
                ("B", "\n  [FILL IN: on the next line]"),
                ("C", " [FILL IN: gone]"),
            ],
        );
        let new = rule(
            "Intro.",
            &[("A", " [FILL IN: new words]"), ("B", " [FILL IN: b]")],
        );
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(merged.text, new);
        assert_eq!(merged.dropped, []);
    }

    #[test]
    fn merge_keeps_a_value_that_only_mentions_a_placeholder_or_is_empty() {
        let installed = rule(
            "Intro.",
            &[
                ("A", " none yet, see [FILL IN: x]"),
                ("B", ""),
                ("C", " [FILL"),
            ],
        );
        let new = rule(
            "Intro.",
            &[
                ("A", " [FILL IN: a]"),
                ("B", " [FILL IN: b]"),
                ("C", " [FILL IN: c]"),
            ],
        );
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(merged.text, installed);
    }

    #[test]
    fn merge_follows_the_new_order_and_layout_of_the_values() {
        let installed = format!(
            "{TOP}## Project details\n\n- **B:** b\n\n\n- **A:** a\n  - nested\n\n## Next\n"
        );
        let new = format!(
            "{TOP}## Project details\n\nIntro.\n- **A:** [FILL IN: a]\n- **B:** [FILL IN: b]\n\
             - **C:** [FILL IN: c]\n\n## Next\n"
        );
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(
            merged.text,
            format!(
                "{TOP}## Project details\n\nIntro.\n- **A:** a\n  - nested\n- **B:** b\n\
                 - **C:** [FILL IN: c]\n\n## Next\n"
            )
        );
    }

    #[test]
    fn merge_writes_windows_line_endings_in_a_value_as_the_catalog_s() {
        let installed =
            rule("Intro.", &[("A", " one\n  two"), ("Gone", " x\n  y")]).replace('\n', "\r\n");
        let new = rule("Intro.", &[("A", " [FILL IN: a]"), ("B", " [FILL IN: b]")]);
        let merged = merge_rule(&installed, &new).unwrap();
        assert_eq!(
            merged.text,
            rule("Intro.", &[("A", " one\n  two"), ("B", " [FILL IN: b]")])
        );
        assert!(!merged.text.contains('\r'));
        assert_eq!(merged.dropped, [dropped("Gone", " x\n  y")]);
    }

    #[test]
    fn merge_refuses_a_rule_whose_section_can_not_be_read_and_says_which() {
        let good = rule("Intro.", &[("A", " a")]);
        let good = good.as_str();
        let no_section = "# Rule\n\nNo section.\n";
        let twice = format!("{good}\n## Project details\n");
        let twice = twice.as_str();
        let cases = [
            (good, no_section, RuleText::New, markdown::Error::NoSection),
            (
                no_section,
                good,
                RuleText::Installed,
                markdown::Error::NoSection,
            ),
            (
                twice,
                good,
                RuleText::Installed,
                markdown::Error::SecondSection {
                    first: 10,
                    second: 20,
                },
            ),
            (
                no_section,
                no_section,
                RuleText::New,
                markdown::Error::NoSection,
            ),
        ];
        for (installed, new, text, problem) in cases {
            assert_eq!(
                merge_rule(installed, new),
                Err(MergeError { text, problem }),
                "{installed}\n---\n{new}"
            );
        }
    }

    #[test]
    fn merge_errors_say_which_text_and_keep_the_problem_as_their_source() {
        let cases = [
            (
                RuleText::Installed,
                "can't read the Project details of the installed rule",
            ),
            (
                RuleText::New,
                "can't read the Project details of the rule's new text",
            ),
        ];
        for (text, message) in cases {
            let error = MergeError {
                text,
                problem: markdown::Error::NotAValue { line: 3 },
            };
            assert_eq!(error.to_string(), message);
            assert_eq!(
                error.source().unwrap().to_string(),
                markdown::Error::NotAValue { line: 3 }.to_string()
            );
        }
    }

    #[test]
    fn general_hash_is_the_hash_of_the_rule_without_its_values() {
        let filled = rule(
            "Intro.",
            &[("Crates", " one,\n  and two"), ("Toolchain", " Rust")],
        );
        let without = rule("Intro.", &[("Crates", ""), ("Toolchain", "")]);
        assert_eq!(general_hash(&filled), Ok(fnv1a(without.as_bytes())));
    }

    #[test]
    fn general_hash_reads_windows_line_endings_as_the_catalog_s() {
        let text = rule("Intro.", &[("Crates", " one\n  two")]);
        assert_eq!(
            general_hash(&text.replace('\n', "\r\n")),
            general_hash(&text)
        );
    }

    #[test]
    fn general_hash_changes_with_the_general_text_the_intro_or_a_name() {
        let text = rule("Intro.", &[("Crates", " one")]);
        let edits = [
            text.replace("General text.", "General text, edited."),
            text.replace("More general text.", "More."),
            text.replace("Intro.", "Intro, edited."),
            text.replace("**Crates:**", "**Crate:**"),
        ];
        for edited in edits {
            assert_ne!(general_hash(&edited), general_hash(&text), "{edited}");
        }
    }

    #[test]
    fn general_hash_refuses_a_rule_whose_section_can_not_be_read() {
        assert_eq!(
            general_hash("# Rule\n\nNo section.\n"),
            Err(markdown::Error::NoSection)
        );
        assert_eq!(
            general_hash("## Project details\n\n- not a value\n"),
            Err(markdown::Error::NotAValue { line: 3 })
        );
    }

    /// Names, values, and text that the property test puts together.
    const NAMES: &[&str] = &[
        "Crates",
        "Toolchain",
        "Check commands",
        "Languages",
        "Time",
        "Gate evidence",
        "Größe",
        "What is shared",
    ];
    const FILLED: &[&str] = &[
        " one line",
        "",
        " two\n  lines",
        " a list:\n  - one\n    more\n  - two",
        " with a blank line\n\n  inside",
        " code:\n  ```text\n- not a value\n## not a heading\n\n  ```",
        " trailing spaces  ",
        " mentions [FILL IN: x] later",
        "\n  on the next line",
    ];
    const PLACEHOLDERS: &[&str] = &[
        " [FILL IN: one line]",
        " [FILL IN: two\n  lines]",
        "\n  [FILL IN: on the next line]",
    ];
    const GENERAL: &[&str] = &[
        "",
        "General text.\n",
        "```markdown\n## Project details\n- **Crates:** an example\n```\n",
        "### Project details\n",
        "- a bullet\n",
    ];
    const GAPS: &[&str] = &["\n", "\n\n", "\n \t\n"];

    /// A generated rule: general text, the section with an intro, its values with a gap after
    /// each, then either the end of the text or a heading and more general text.
    fn generated(rng: &mut TestRng, values: &[(&str, String)]) -> String {
        let mut text = rng.pick(GENERAL).to_string();
        text.push_str("## Project details\n\n");
        text.push_str(rng.pick(&["", "Intro.\n\n", "```text\n- **Crates:** x\n```\n"]));
        for (name, value) in values {
            write!(text, "- **{name}:**{value}").unwrap();
            text.push_str(rng.pick(GAPS));
        }
        if let Some(heading) = rng.pick(&[None, Some("## Next\n"), Some("# Title\n")]) {
            text.push_str(heading);
            text.push_str(rng.pick(GENERAL));
        }
        text
    }

    /// Some of [`NAMES`], each at most once, in a shuffled order.
    fn some_names(rng: &mut TestRng) -> Vec<&'static str> {
        let mut names: Vec<&str> = NAMES.iter().copied().filter(|_| rng.below(3) > 0).collect();
        for index in (1..names.len()).rev() {
            names.swap(index, rng.below(index + 1));
        }
        names
    }

    #[test]
    fn merge_keeps_every_filled_in_value_of_generated_rules() {
        for seed in 0..512 {
            let mut rng = TestRng::new(seed);
            let installed_values: Vec<(&str, String)> = some_names(&mut rng)
                .into_iter()
                .map(|name| {
                    let value = if rng.below(4) == 0 {
                        rng.pick(PLACEHOLDERS)
                    } else {
                        rng.pick(FILLED)
                    };
                    (name, (*value).to_owned())
                })
                .collect();
            let new_values: Vec<(&str, String)> = some_names(&mut rng)
                .into_iter()
                .map(|name| (name, (*rng.pick(PLACEHOLDERS)).to_owned()))
                .collect();
            let mut installed = generated(&mut rng, &installed_values);
            if rng.below(4) == 0 {
                installed = installed.replace('\n', "\r\n");
            }
            let new_rng_state = rng.clone();
            let new = generated(&mut rng, &new_values);

            let own = |name: &str| {
                installed_values
                    .iter()
                    .find(|(installed, value)| *installed == name && is_filled_in(value))
                    .map(|(_, value)| value.clone())
            };
            let expected_values: Vec<(&str, String)> = new_values
                .iter()
                .map(|(name, placeholder)| {
                    (*name, own(name).unwrap_or_else(|| placeholder.clone()))
                })
                .collect();
            let expected = generated(&mut new_rng_state.clone(), &expected_values);
            let expected_dropped: Vec<Dropped> = installed_values
                .iter()
                .filter(|(name, value)| {
                    is_filled_in(value) && !new_values.iter().any(|(new, _)| new == name)
                })
                .map(|(name, value)| dropped(name, value))
                .collect();

            let merged = merge_rule(&installed, &new).unwrap();
            assert_eq!(merged.text, expected, "seed {seed}");
            assert_eq!(merged.dropped, expected_dropped, "seed {seed}");
            let again = merge_rule(&merged.text, &new).unwrap();
            assert_eq!(again.text, merged.text, "seed {seed}");
            // The merge takes all of its general text from the new rule.
            assert_eq!(
                general_hash(&merged.text),
                general_hash(&new),
                "seed {seed}"
            );
        }
    }
}
