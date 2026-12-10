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

//! [`RelPath`], the only kind of path Agenticforge writes in a project.
//!
//! A path is checked once, when it is made, so the code that writes never checks it again. Its
//! parts come from three places only: fixed text in the program, such as `.claude/rules`, which
//! [`RelPath::fixed`] and [`RelPath::join`] take as `&'static str`; the names of catalog entries,
//! such as `rust`, which [`RelPath::join_name`] checks against a narrower set; and the paths that
//! the record of installed entries lists, which `RelPath::recorded` checks as it checks fixed
//! text, for `agenticforge remove` to remove.

use std::fmt;
use std::path::{Path, PathBuf};

/// A path inside the project root, such as `.claude/rules/rust.md`.
///
/// It has at least one part, and every part is safe to join to the root on Linux, macOS, and
/// Windows: no part is empty, no part ends with `.` (so neither `.` nor `..` can appear), and
/// each part holds only the ASCII letters, digits, `.`, `_`, and `-`. With no `/`, `\`, or `:`
/// in a part, the path can't start at a root or a drive, as `/etc` or `C:\` would.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RelPath {
    /// The parts, joined with `/`.
    text: String,
}

impl RelPath {
    /// Makes a path from fixed text in the program, with its parts separated by `/`, such as
    /// `.claude/rules` or `AGENTS.md`.
    ///
    /// # Errors
    ///
    /// Returns a [`PathError`] for the first part that is empty, holds a character outside
    /// `A`–`Z`, `a`–`z`, `0`–`9`, `.`, `_`, and `-`, or ends with `.`.
    pub fn fixed(path: &'static str) -> Result<Self, PathError> {
        path.split('/').try_for_each(check_fixed)?;
        Ok(Self {
            text: path.to_owned(),
        })
    }

    /// Returns this path followed by `path`, more fixed text, such as `SKILL.md`.
    ///
    /// # Errors
    ///
    /// Returns a [`PathError`] for the first part of `path` that [`RelPath::fixed`] would refuse.
    pub fn join(&self, path: &'static str) -> Result<Self, PathError> {
        let tail = Self::fixed(path)?;
        Ok(Self {
            text: format!("{}/{}", self.text, tail.text),
        })
    }

    /// Returns this path followed by one more part: the catalog name `name`, then the fixed
    /// `suffix`, such as `.md`, or `""` for none.
    ///
    /// # Errors
    ///
    /// Returns a [`PathError`] when `name` is empty or holds a character outside `a`–`z`,
    /// `0`–`9`, and `-`, and when the part with its suffix would be refused by
    /// [`RelPath::fixed`].
    pub fn join_name(&self, name: &str, suffix: &'static str) -> Result<Self, PathError> {
        check_name(name)?;
        let part = format!("{name}{suffix}");
        check_fixed(&part)?;
        Ok(Self {
            text: format!("{}/{part}", self.text),
        })
    }

    /// Makes a path from one that the record of installed entries lists, with its parts
    /// separated by `/`, such as `.agents/skills/next-task/SKILL.md`. The record comes from the
    /// project, so its paths are checked as [`RelPath::fixed`] checks fixed text.
    pub(crate) fn recorded(path: &str) -> Result<Self, PathError> {
        path.split('/').try_for_each(check_fixed)?;
        Ok(Self {
            text: path.to_owned(),
        })
    }

    /// Returns this path followed by `name`, the name of an entry found in the folder it leads
    /// to, checked as [`RelPath::fixed`] checks fixed text.
    pub(crate) fn child(&self, name: &str) -> Result<Self, PathError> {
        check_fixed(name)?;
        Ok(Self {
            text: format!("{}/{name}", self.text),
        })
    }

    /// The path as text, with its parts separated by `/`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The parts, from the root down.
    pub(crate) fn parts(&self) -> impl Iterator<Item = &str> {
        self.text.split('/')
    }

    /// The last part: the name of the file or folder the path leads to.
    pub(crate) fn file_name(&self) -> &str {
        self.text.rsplit('/').next().unwrap_or(&self.text)
    }

    /// The folders the path goes through, from the root down: `.claude` and `.claude/rules` for
    /// `.claude/rules/rust.md`.
    pub(crate) fn folders(&self) -> impl Iterator<Item = Self> + '_ {
        // Each `/` ends a folder. It is ASCII, so the text before it ends on a character boundary.
        self.text.match_indices('/').map(|(end, _)| Self {
            text: self.text[..end].to_owned(),
        })
    }

    /// The folders the path goes through, then the path itself.
    pub(crate) fn prefixes(&self) -> impl Iterator<Item = Self> + '_ {
        self.folders().chain(std::iter::once(self.clone()))
    }

    /// The text of the path to `name` in this path's folder, as errors show it.
    pub(crate) fn sibling(&self, name: &str) -> String {
        match self.text.rsplit_once('/') {
            Some((folder, _)) => format!("{folder}/{name}"),
            None => name.to_owned(),
        }
    }

    /// The path on disk: `root` followed by each part.
    pub(crate) fn to_path(&self, root: &Path) -> PathBuf {
        let mut path = root.to_path_buf();
        path.extend(self.parts());
        path
    }
}

impl fmt::Display for RelPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// Why a path couldn't be made: which part was refused, and what is wrong with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathError {
    part: String,
    problem: PathProblem,
}

impl PathError {
    /// The part that was refused, as the program gave it.
    #[must_use]
    pub fn part(&self) -> &str {
        &self.part
    }

    /// What is wrong with the part.
    #[must_use]
    pub const fn problem(&self) -> PathProblem {
        self.problem
    }
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let part = &self.part;
        match self.problem {
            PathProblem::Empty => f.write_str("a path has an empty part"),
            PathProblem::Character(character) => write!(
                f,
                "the path part {part:?} holds {character:?}, which a path part may not hold"
            ),
            PathProblem::EndsWithDot => write!(f, "the path part {part:?} ends with a dot"),
        }
    }
}

impl std::error::Error for PathError {}

/// What is wrong with a part of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PathProblem {
    /// The part is empty: the path starts or ends with `/`, or holds `//`.
    Empty,
    /// The part holds this character, which isn't allowed in it.
    Character(char),
    /// The part ends with `.`, as `.` and `..` do. Windows also drops trailing dots from names,
    /// so `rust.` there would name `rust`.
    EndsWithDot,
}

/// Checks a part of fixed text from the program, or of a path that the record of installed
/// entries lists.
pub(super) fn check_fixed(part: &str) -> Result<(), PathError> {
    let refuse = |problem| {
        Err(PathError {
            part: part.to_owned(),
            problem,
        })
    };
    if part.is_empty() {
        return refuse(PathProblem::Empty);
    }
    if let Some(character) = part
        .chars()
        .find(|&c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
    {
        return refuse(PathProblem::Character(character));
    }
    if part.ends_with('.') {
        return refuse(PathProblem::EndsWithDot);
    }
    Ok(())
}

/// Checks the name of a catalog entry: one or more of `a`–`z`, `0`–`9`, and `-`.
fn check_name(name: &str) -> Result<(), PathError> {
    let refuse = |problem| {
        Err(PathError {
            part: name.to_owned(),
            problem,
        })
    };
    if name.is_empty() {
        return refuse(PathProblem::Empty);
    }
    match name
        .chars()
        .find(|&c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
    {
        Some(character) => refuse(PathProblem::Character(character)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(part: &str, problem: PathProblem) -> Result<RelPath, PathError> {
        Err(PathError {
            part: part.to_owned(),
            problem,
        })
    }

    fn rules() -> RelPath {
        RelPath::fixed(".claude/rules").unwrap()
    }

    #[test]
    fn makes_a_path_from_fixed_parts() {
        assert_eq!(rules().as_str(), ".claude/rules");
        assert_eq!(RelPath::fixed("AGENTS.md").unwrap().as_str(), "AGENTS.md");
        assert_eq!(
            RelPath::fixed("A-z_0.9").unwrap().as_str(),
            "A-z_0.9",
            "every allowed character"
        );
    }

    #[test]
    fn joins_a_catalog_name_and_a_suffix() {
        let rule = rules().join_name("rust", ".md").unwrap();
        assert_eq!(rule.as_str(), ".claude/rules/rust.md");
        let skill = RelPath::fixed(".agents/skills")
            .unwrap()
            .join_name("next-task-2", "")
            .unwrap()
            .join("SKILL.md")
            .unwrap();
        assert_eq!(skill.as_str(), ".agents/skills/next-task-2/SKILL.md");
    }

    #[test]
    fn makes_a_path_from_one_the_record_lists() {
        assert_eq!(
            RelPath::recorded(".agents/skills/next-task/SKILL.md")
                .unwrap()
                .as_str(),
            ".agents/skills/next-task/SKILL.md"
        );
        let text = String::from("AGENTS.md");
        assert_eq!(RelPath::recorded(&text).unwrap().as_str(), "AGENTS.md");
    }

    #[test]
    fn rejects_a_recorded_path_that_could_leave_the_root() {
        for (path, part, problem) in [
            ("../outside", "..", PathProblem::EndsWithDot),
            (".claude/./rules", ".", PathProblem::EndsWithDot),
            ("/etc/passwd", "", PathProblem::Empty),
            ("", "", PathProblem::Empty),
            ("C:", "C:", PathProblem::Character(':')),
            ("a\\b", "a\\b", PathProblem::Character('\\')),
            ("caf\u{e9}", "caf\u{e9}", PathProblem::Character('\u{e9}')),
        ] {
            assert_eq!(RelPath::recorded(path), refused(part, problem), "{path:?}");
        }
    }

    #[test]
    fn joins_the_name_of_an_entry_found_in_a_folder() {
        let adr = RelPath::fixed("docs/adr").unwrap();
        assert_eq!(
            adr.child("0001-Use_Rust.md").unwrap().as_str(),
            "docs/adr/0001-Use_Rust.md"
        );
        for (name, problem) in [
            ("..", PathProblem::EndsWithDot),
            ("a/b", PathProblem::Character('/')),
            ("with space.md", PathProblem::Character(' ')),
            ("", PathProblem::Empty),
        ] {
            assert_eq!(adr.child(name), refused(name, problem), "{name:?}");
        }
    }

    #[test]
    fn rejects_dot_dot_as_a_part() {
        assert_eq!(
            RelPath::fixed("../outside"),
            refused("..", PathProblem::EndsWithDot)
        );
        assert_eq!(
            RelPath::fixed(".claude/../../outside"),
            refused("..", PathProblem::EndsWithDot)
        );
        assert_eq!(rules().join(".."), refused("..", PathProblem::EndsWithDot));
    }

    #[test]
    fn rejects_dot_dot_in_a_catalog_name() {
        assert_eq!(
            rules().join_name("..", ".md"),
            refused("..", PathProblem::Character('.'))
        );
        assert_eq!(
            rules().join_name("../../outside", ""),
            refused("../../outside", PathProblem::Character('.'))
        );
    }

    #[test]
    fn rejects_a_single_dot_and_a_trailing_dot() {
        assert_eq!(
            RelPath::fixed("./AGENTS.md"),
            refused(".", PathProblem::EndsWithDot)
        );
        assert_eq!(
            rules().join("rust."),
            refused("rust.", PathProblem::EndsWithDot)
        );
        assert_eq!(
            rules().join_name("rust", "."),
            refused("rust.", PathProblem::EndsWithDot)
        );
    }

    #[test]
    fn rejects_an_empty_part() {
        assert_eq!(RelPath::fixed(""), refused("", PathProblem::Empty));
        assert_eq!(
            RelPath::fixed("/etc/passwd"),
            refused("", PathProblem::Empty)
        );
        assert_eq!(RelPath::fixed(".claude/"), refused("", PathProblem::Empty));
        assert_eq!(
            RelPath::fixed(".claude//rules"),
            refused("", PathProblem::Empty)
        );
        assert_eq!(
            rules().join_name("", ".md"),
            refused("", PathProblem::Empty)
        );
    }

    #[test]
    fn rejects_a_root_or_a_drive_in_fixed_text() {
        assert_eq!(
            RelPath::fixed("C:"),
            refused("C:", PathProblem::Character(':'))
        );
        assert_eq!(
            RelPath::fixed("\\\\server\\share"),
            refused("\\\\server\\share", PathProblem::Character('\\'))
        );
    }

    #[test]
    fn rejects_other_characters_in_fixed_text() {
        for (part, character) in [
            ("a b", ' '),
            ("a\0b", '\0'),
            ("a\nb", '\n'),
            ("caf\u{e9}", '\u{e9}'),
            ("a*b", '*'),
        ] {
            assert_eq!(
                RelPath::fixed(part),
                refused(part, PathProblem::Character(character)),
                "{part:?}"
            );
        }
    }

    #[test]
    fn rejects_characters_outside_a_catalog_name() {
        for (name, character) in [
            ("Rust", 'R'),
            ("a_b", '_'),
            ("a.b", '.'),
            ("a/b", '/'),
            ("a\\b", '\\'),
            ("a:b", ':'),
            ("a\0b", '\0'),
            ("\u{212a}otlin", '\u{212a}'),
        ] {
            assert_eq!(
                rules().join_name(name, ".md"),
                refused(name, PathProblem::Character(character)),
                "{name:?}"
            );
        }
    }

    #[test]
    fn rejects_a_suffix_with_a_bad_character() {
        assert_eq!(
            rules().join_name("rust", ".m d"),
            refused("rust.m d", PathProblem::Character(' '))
        );
    }

    #[test]
    fn splits_into_parts_prefixes_and_siblings() {
        let path = rules().join_name("rust", ".md").unwrap();
        assert_eq!(
            path.parts().collect::<Vec<_>>(),
            [".claude", "rules", "rust.md"]
        );
        assert_eq!(path.file_name(), "rust.md");
        let claude = RelPath::fixed(".claude").unwrap();
        assert_eq!(
            path.folders().collect::<Vec<_>>(),
            [claude.clone(), rules()]
        );
        assert_eq!(
            path.prefixes().collect::<Vec<_>>(),
            [claude, rules(), path.clone()]
        );
        assert_eq!(path.sibling(".tmp"), ".claude/rules/.tmp");

        let top = RelPath::fixed("AGENTS.md").unwrap();
        assert_eq!(top.file_name(), "AGENTS.md");
        assert_eq!(top.folders().count(), 0);
        assert_eq!(
            top.prefixes().collect::<Vec<_>>(),
            std::slice::from_ref(&top)
        );
        assert_eq!(top.sibling(".tmp"), ".tmp");
    }

    #[test]
    fn joins_each_part_to_the_root() {
        let root = Path::new("project");
        let path = rules().join_name("rust", ".md").unwrap();
        assert_eq!(
            path.to_path(root),
            root.join(".claude").join("rules").join("rust.md")
        );
    }

    #[test]
    fn errors_name_the_part_and_the_problem() {
        let message = |result: Result<RelPath, PathError>| result.unwrap_err().to_string();
        assert_eq!(message(RelPath::fixed("a//b")), "a path has an empty part");
        assert_eq!(
            message(rules().join_name("a\nb", "")),
            "the path part \"a\\nb\" holds '\\n', which a path part may not hold"
        );
        assert_eq!(
            message(RelPath::fixed("..")),
            "the path part \"..\" ends with a dot"
        );
    }

    #[test]
    fn an_error_gives_its_part_and_problem() {
        let error = rules().join_name("Rust", ".md").unwrap_err();
        assert_eq!(error.part(), "Rust");
        assert_eq!(error.problem(), PathProblem::Character('R'));
    }
}
