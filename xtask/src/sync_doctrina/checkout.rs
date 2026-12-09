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

//! Reads the files to copy from a Doctrina checkout, through Git.
//!
//! The files come from the commit at the checkout's `HEAD`, as Git stores them, not from the
//! working tree. So the copy is that commit byte for byte, whatever the working tree's line
//! endings, and a symbolic link is seen as the link Git records, never followed. The checkout is
//! untrusted input (`.claude/rules/rust.md`): every path, size, and text is checked before it
//! reaches the copy.
//!
//! The copy leaves out `rules/<name>.mdc`, the copy of a rule in Cursor's format that Doctrina
//! writes from the rule and its entry in the README, because Agenticforge installs rules in a
//! layout of its own (`docs/subsystems/clients.md`). Such a file is still checked like the others,
//! and must sit beside its rule, `rules/<name>.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use super::{Error, MAX_FILE_BYTES, MAX_FILES};
use crate::front_matter::{self, FrontMatter, Value};
use crate::repo;

/// The paths of a Doctrina checkout that the copy holds.
const PATHS: [&str; 4] = ["LICENSE", "README.md", "rules", "skills"];

/// What the copy takes from one Doctrina commit.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Doctrina {
    /// The commit's full hash.
    pub(super) commit: String,
    /// The text of `LICENSE`.
    pub(super) license: String,
    /// The text of `README.md`, as the commit holds it.
    pub(super) readme: String,
    /// Each file of the rules and skills, by its path from the checkout's root, with its text.
    pub(super) entries: BTreeMap<String, String>,
}

/// A file in the commit's tree, as `git ls-tree` lists it.
#[derive(Debug, PartialEq, Eq)]
struct TreeFile {
    path: String,
    /// The hash of the file's contents in Git.
    object: String,
}

/// Reads the files to copy from the commit at the `HEAD` of the Doctrina checkout in `checkout`.
pub(super) fn read(checkout: &Path) -> Result<Doctrina, Error> {
    let commit = parse_commit(&repo::output(
        "git rev-parse",
        git(checkout).args(["rev-parse", "--verify", "HEAD^{commit}"]),
    )?)?;
    let status = repo::output(
        "git status",
        git(checkout)
            .args([
                "status",
                "--porcelain=v1",
                "-z",
                "--untracked-files=all",
                "--",
            ])
            .args(PATHS),
    )?;
    let uncommitted = changed_paths(&status);
    if !uncommitted.is_empty() {
        return Err(Error::Uncommitted(uncommitted));
    }
    let tree = repo::output(
        "git ls-tree",
        git(checkout)
            .args(["ls-tree", "-r", "-z", "-l", "--full-tree", &commit, "--"])
            .args(PATHS),
    )?;
    let mut texts = BTreeMap::new();
    for file in tree_files(&tree)? {
        let bytes = repo::output_bytes(
            "git cat-file",
            git(checkout).args(["cat-file", "blob", &file.object]),
        )?;
        let text = String::from_utf8(bytes).map_err(|_| Error::NotUtf8(file.path.clone()))?;
        check_front_matter(&file.path, &text)?;
        texts.insert(file.path, text);
    }
    let mut take = |path: &str| texts.remove(path).ok_or(Error::Missing(path.to_owned()));
    let (license, readme) = (take("LICENSE")?, take("README.md")?);
    Ok(Doctrina {
        commit,
        license,
        readme,
        entries: texts,
    })
}

/// Returns a `git` command that runs in `checkout`.
fn git(checkout: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(checkout);
    command
}

/// Reads the commit hash that `git rev-parse` printed: 40 hexadecimal digits, or 64 in a
/// repository that uses SHA-256.
fn parse_commit(output: &str) -> Result<String, Error> {
    let hash = output.trim_end();
    let is_hash = matches!(hash.len(), 40 | 64)
        && hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    if is_hash {
        Ok(hash.to_owned())
    } else {
        Err(Error::Commit(hash.to_owned()))
    }
}

/// Returns the paths that `git status --porcelain=v1 -z` lists. Each entry is two status letters,
/// a space, and a path; a rename or a copy follows it with the original path, in a field of its
/// own.
fn changed_paths(status: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut fields = status.split('\0').filter(|field| !field.is_empty());
    while let Some(field) = fields.next() {
        paths.push(field.get(3..).unwrap_or_default().to_owned());
        if field.get(..2).is_some_and(|code| code.contains(['R', 'C'])) {
            fields.next();
        }
    }
    paths
}

/// Reads the files that `git ls-tree -r -z -l` lists, and checks that each one is a file the
/// catalog can hold, within the limits, and that the files the copy needs are there. Returns the
/// files to copy, without the Cursor copies of rules, each of which must sit beside its rule.
fn tree_files(tree: &str) -> Result<Vec<TreeFile>, Error> {
    let mut files = Vec::new();
    let mut cursor_copies = Vec::new();
    for entry in tree.split('\0').filter(|entry| !entry.is_empty()) {
        let file = tree_file(entry)?;
        match cursor_copy_of(&file.path) {
            Some(rule) => cursor_copies.push((file.path, rule)),
            None => files.push(file),
        }
    }
    if files.len() > MAX_FILES {
        return Err(Error::TooMany(files.len()));
    }
    let paths: BTreeSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    for (copy, rule) in cursor_copies {
        if !paths.contains(rule.as_str()) {
            return Err(Error::CursorCopyWithoutRule(copy));
        }
    }
    let skills: BTreeSet<&str> = paths
        .iter()
        .filter_map(|path| path.strip_prefix("skills/")?.split_once('/'))
        .map(|(skill, _)| skill)
        .collect();
    let required = ["LICENSE".to_owned(), "README.md".to_owned()]
        .into_iter()
        .chain(
            skills
                .iter()
                .map(|skill| format!("skills/{skill}/SKILL.md")),
        );
    for path in required {
        if !paths.contains(path.as_str()) {
            return Err(Error::Missing(path));
        }
    }
    Ok(files)
}

/// Reads one entry of `git ls-tree -l`: the mode, the type, the object, and the size, then a tab
/// and the path.
fn tree_file(entry: &str) -> Result<TreeFile, Error> {
    let unreadable = || Error::Tree(entry.to_owned());
    let (meta, path) = entry.split_once('\t').ok_or_else(unreadable)?;
    let fields: Vec<&str> = meta.split_whitespace().collect();
    let [mode, kind, object, size] = fields.as_slice() else {
        return Err(unreadable());
    };
    match (*mode, *kind) {
        ("120000", _) => return Err(Error::SymbolicLink(path.to_owned())),
        ("100644" | "100755", "blob") => {}
        _ => return Err(Error::NotAFile(path.to_owned())),
    }
    let bytes: u64 = size.parse().map_err(|_| unreadable())?;
    if !fits_catalog(path) && cursor_copy_of(path).is_none() {
        return Err(Error::BadName(path.to_owned()));
    }
    if bytes > MAX_FILE_BYTES {
        return Err(Error::TooLarge {
            file: path.to_owned(),
            bytes,
        });
    }
    Ok(TreeFile {
        path: path.to_owned(),
        object: (*object).to_owned(),
    })
}

/// Says whether the catalog can hold the file at `path`: `LICENSE`, `README.md`,
/// `rules/<name>.md`, `skills/<name>/SKILL.md`, or another file in a skill's folder, whose folders
/// are names and whose own name is a name with an optional extension.
pub(crate) fn fits_catalog(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    match parts.as_slice() {
        ["LICENSE" | "README.md"] => true,
        ["rules", file] => file.strip_suffix(".md").is_some_and(is_name),
        ["skills", skill, rest @ ..] => is_name(skill) && fits_skill(rest),
        _ => false,
    }
}

/// Returns the path of the rule that the file at `path` copies in Cursor's format:
/// `rules/<name>.md` for `rules/<name>.mdc`, or `None` for any other path.
fn cursor_copy_of(path: &str) -> Option<String> {
    let name = path.strip_prefix("rules/")?.strip_suffix(".mdc")?;
    is_name(name).then(|| format!("rules/{name}.md"))
}

/// Says whether `parts`, a path inside a skill's folder, names a file the catalog can hold.
fn fits_skill(parts: &[&str]) -> bool {
    match parts {
        ["SKILL.md"] => true,
        [folders @ .., file] => folders.iter().all(|folder| is_name(folder)) && is_file_name(file),
        [] => false,
    }
}

/// Says whether `text` is a name: lowercase ASCII letters, digits, and `-`.
pub(crate) fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

/// Says whether `text` is a name, or a name, a `.`, and an extension of lowercase ASCII letters
/// and digits.
fn is_file_name(text: &str) -> bool {
    match text.split_once('.') {
        None => is_name(text),
        Some((stem, extension)) => {
            is_name(stem)
                && !extension.is_empty()
                && extension
                    .bytes()
                    .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9'))
        }
    }
}

/// Reads the front matter of a rule or of a skill's `SKILL.md`, and checks a skill's `name` and
/// `description`, which Agent Skills requires (SKILLS in `docs/specs.md`). Other files aren't
/// read for front matter.
fn check_front_matter(path: &str, text: &str) -> Result<(), Error> {
    let parts: Vec<&str> = path.split('/').collect();
    let skill = match parts.as_slice() {
        ["rules", _] => None,
        ["skills", skill, "SKILL.md"] => Some(*skill),
        _ => return Ok(()),
    };
    let parsed = front_matter::parse(text).map_err(|source| Error::FrontMatter {
        file: path.to_owned(),
        source,
    })?;
    match skill {
        Some(skill) => check_skill(skill, parsed.as_ref()),
        None => Ok(()),
    }
}

/// Checks that the front matter of the skill in `skills/<skill>/` gives its folder's name as
/// `name`, and a `description` that isn't empty.
fn check_skill(skill: &str, parsed: Option<&FrontMatter>) -> Result<(), Error> {
    let text = |key| match parsed.and_then(|front_matter| front_matter.get(key)) {
        Some(Value::Text(text)) => Some(text.as_str()),
        _ => None,
    };
    let name = text("name");
    if name != Some(skill) {
        return Err(Error::SkillName {
            skill: skill.to_owned(),
            name: name.map(str::to_owned),
        });
    }
    if text("description").is_none_or(str::is_empty) {
        return Err(Error::SkillDescription(skill.to_owned()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "3a1670f175afca65f1bb948bfcd3eb90d7a9d16d";

    /// Returns a line of `git ls-tree -l` for a file at `path`.
    fn entry(mode: &str, kind: &str, size: &str, path: &str) -> String {
        format!("{mode} {kind} {HASH} {size:>7}\t{path}")
    }

    #[test]
    fn reads_a_sha1_or_sha256_commit_hash() {
        assert_eq!(parse_commit(&format!("{HASH}\n")).unwrap(), HASH);
        let sha256 = "0123456789abcdef".repeat(4);
        assert_eq!(parse_commit(&sha256).unwrap(), sha256);
    }

    #[test]
    fn refuses_output_that_is_not_a_commit_hash() {
        for output in [
            "",
            "HEAD",
            &HASH.to_uppercase(),
            &HASH[..39],
            &format!("{HASH}0"),
        ] {
            assert_eq!(
                parse_commit(output).unwrap_err(),
                Error::Commit(output.to_owned())
            );
        }
    }

    #[test]
    fn lists_changed_paths_and_skips_the_original_of_a_rename() {
        let status = " M rules/rust.md\0?? skills/new/SKILL.md\0R  rules/b.md\0rules/a.md\0\
                      C  rules/c.md\0rules/b.md\0 D LICENSE\0";
        assert_eq!(
            changed_paths(status),
            [
                "rules/rust.md",
                "skills/new/SKILL.md",
                "rules/b.md",
                "rules/c.md",
                "LICENSE"
            ]
        );
        assert_eq!(changed_paths(""), Vec::<String>::new());
    }

    #[test]
    fn reads_the_files_of_a_tree() {
        let tree = [
            entry("100644", "blob", "1081", "LICENSE"),
            entry("100644", "blob", "9", "README.md"),
            entry("100644", "blob", "100", "rules/rust.md"),
            entry("100755", "blob", "1048576", "skills/sweep-code/SKILL.md"),
            entry("100644", "blob", "0", "skills/sweep-code/scripts/run"),
            entry(
                "100644",
                "blob",
                "7",
                "skills/sweep-code/references/c4-model.md",
            ),
        ]
        .join("\0");
        let files = tree_files(&format!("{tree}\0")).unwrap();
        let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "LICENSE",
                "README.md",
                "rules/rust.md",
                "skills/sweep-code/SKILL.md",
                "skills/sweep-code/scripts/run",
                "skills/sweep-code/references/c4-model.md"
            ]
        );
        assert!(files.iter().all(|file| file.object == HASH));
    }

    #[test]
    fn finds_the_rule_that_a_cursor_copy_copies() {
        assert_eq!(
            cursor_copy_of("rules/rust.mdc").as_deref(),
            Some("rules/rust.md")
        );
        for path in [
            "rules/rust.md",
            "rules/Rust.mdc",
            "rules/sub/rust.mdc",
            "rules/rust.md.mdc",
            "rules/.mdc",
            "skills/next-task/run.mdc",
            "rust.mdc",
        ] {
            assert_eq!(cursor_copy_of(path), None, "{path}");
        }
    }

    #[test]
    fn leaves_out_a_cursor_copy_beside_its_rule() {
        let tree = [
            entry("100644", "blob", "1081", "LICENSE"),
            entry("100644", "blob", "9", "README.md"),
            entry("100644", "blob", "200", "rules/rust.mdc"),
            entry("100644", "blob", "100", "rules/rust.md"),
            entry("100644", "blob", "50", "skills/a/SKILL.md"),
            entry("100644", "blob", "60", "skills/a/run.mdc"),
        ]
        .join("\0");
        let files = tree_files(&tree).unwrap();
        let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "LICENSE",
                "README.md",
                "rules/rust.md",
                "skills/a/SKILL.md",
                "skills/a/run.mdc"
            ]
        );
    }

    #[test]
    fn refuses_a_cursor_copy_without_its_rule() {
        let tree = [
            entry("100644", "blob", "1081", "LICENSE"),
            entry("100644", "blob", "9", "README.md"),
            entry("100644", "blob", "100", "rules/rust.md"),
            entry("100644", "blob", "200", "rules/go.mdc"),
        ]
        .join("\0");
        assert_eq!(
            tree_files(&tree).unwrap_err(),
            Error::CursorCopyWithoutRule("rules/go.mdc".to_owned())
        );
    }

    #[test]
    fn checks_a_cursor_copy_like_any_other_file() {
        assert_eq!(
            tree_file(&entry("120000", "blob", "10", "rules/rust.mdc")).unwrap_err(),
            Error::SymbolicLink("rules/rust.mdc".to_owned())
        );
        assert_eq!(
            tree_file(&entry("160000", "commit", "-", "rules/rust.mdc")).unwrap_err(),
            Error::NotAFile("rules/rust.mdc".to_owned())
        );
        assert_eq!(
            tree_file(&entry("100644", "blob", "1048577", "rules/rust.mdc")).unwrap_err(),
            Error::TooLarge {
                file: "rules/rust.mdc".to_owned(),
                bytes: 1_048_577,
            }
        );
    }

    #[test]
    fn counts_only_the_files_it_copies_against_the_limit() {
        let tree_of = |rules: usize| {
            let mut entries = vec![
                entry("100644", "blob", "1", "LICENSE"),
                entry("100644", "blob", "1", "README.md"),
            ];
            for rule in 0..rules {
                entries.push(entry("100644", "blob", "1", &format!("rules/r{rule}.md")));
                entries.push(entry("100644", "blob", "1", &format!("rules/r{rule}.mdc")));
            }
            entries.join("\0")
        };
        assert_eq!(
            tree_files(&tree_of(MAX_FILES - 2)).unwrap().len(),
            MAX_FILES
        );
        assert_eq!(
            tree_files(&tree_of(MAX_FILES - 1)).unwrap_err(),
            Error::TooMany(MAX_FILES + 1)
        );
    }

    #[test]
    fn refuses_one_file_past_the_limit_on_the_count() {
        let tree = vec![entry("100644", "blob", "1", "rules/a.md"); MAX_FILES + 1].join("\0");
        assert_eq!(
            tree_files(&tree).unwrap_err(),
            Error::TooMany(MAX_FILES + 1)
        );
    }

    #[test]
    fn refuses_one_byte_past_the_limit_on_a_file() {
        assert_eq!(
            tree_file(&entry("100644", "blob", "1048577", "rules/big.md")).unwrap_err(),
            Error::TooLarge {
                file: "rules/big.md".to_owned(),
                bytes: 1_048_577,
            }
        );
    }

    #[test]
    fn refuses_a_symbolic_link_and_anything_else_that_is_not_a_file() {
        assert_eq!(
            tree_file(&entry("120000", "blob", "10", "rules/link.md")).unwrap_err(),
            Error::SymbolicLink("rules/link.md".to_owned())
        );
        for (mode, kind) in [("160000", "commit"), ("100644", "tree"), ("040000", "tree")] {
            assert_eq!(
                tree_file(&entry(mode, kind, "-", "skills/sub")).unwrap_err(),
                Error::NotAFile("skills/sub".to_owned())
            );
        }
    }

    #[test]
    fn refuses_an_entry_it_cannot_read() {
        let entries = [
            "100644 blob 1 rules/a.md".to_owned(),
            format!("100644 blob {HASH}\trules/a.md"),
            format!("100644 blob {HASH} 1 extra\trules/a.md"),
            entry("100644", "blob", "-1", "rules/a.md"),
        ];
        for text in entries {
            assert_eq!(tree_file(&text).unwrap_err(), Error::Tree(text.clone()));
        }
    }

    #[test]
    fn refuses_a_path_the_catalog_cannot_hold() {
        for path in [
            "rules",
            "rules/Rust.md",
            "rules/rust.txt",
            "rules/rust",
            "rules/.md",
            "rules/sub/rust.md",
            "rules/rust_lang.md",
            "rules/Rust.mdc",
            "rules/rust.MDC",
            "rules/sub/rust.mdc",
            "rules/rust.md.mdc",
            "skills",
            "skills/next-task",
            "skills/README.md",
            "skills/Next/SKILL.md",
            "skills/next-task/README.md",
            "skills/next-task/sub/SKILL.md",
            "skills/next-task/Scripts/run.py",
            "skills/next-task/run.",
            "skills/next-task/run.PY",
            "skills/next-task/.hidden",
            "LICENSE.md",
            "license",
        ] {
            assert_eq!(
                tree_file(&entry("100644", "blob", "1", path)).unwrap_err(),
                Error::BadName(path.to_owned())
            );
        }
    }

    #[test]
    fn needs_the_license_the_readme_and_each_skill_file() {
        let base = [
            entry("100644", "blob", "1", "LICENSE"),
            entry("100644", "blob", "1", "README.md"),
            entry("100644", "blob", "1", "skills/a/SKILL.md"),
            entry("100644", "blob", "1", "skills/b/scripts/run.py"),
        ];
        let cases = [
            (&base[1..], "LICENSE"),
            (&[base[0].clone(), base[2].clone()][..], "README.md"),
            (&base[..], "skills/b/SKILL.md"),
        ];
        for (entries, missing) in cases {
            assert_eq!(
                tree_files(&entries.join("\0")).unwrap_err(),
                Error::Missing(missing.to_owned())
            );
        }
    }

    #[test]
    fn reads_the_front_matter_of_rules_and_skill_files_only() {
        let bad = "---\npaths: |\n---\n";
        assert_eq!(
            check_front_matter("rules/rust.md", bad).unwrap_err(),
            Error::FrontMatter {
                file: "rules/rust.md".to_owned(),
                source: front_matter::Error {
                    line: 2,
                    problem: front_matter::Problem::Unsupported("a block scalar"),
                },
            }
        );
        check_front_matter("rules/commits.md", "# Commits\n").unwrap();
        check_front_matter("skills/a/references/notes.md", bad).unwrap();
        check_front_matter("README.md", bad).unwrap();
    }

    #[test]
    fn needs_a_skill_to_give_its_folder_as_its_name_and_a_description() {
        let skill = |front_matter: &str| format!("---\n{front_matter}---\n\n# Skill\n");
        check_front_matter(
            "skills/a/SKILL.md",
            &skill("name: a\ndescription: \"Does a.\"\n"),
        )
        .unwrap();
        let cases = [
            ("# Skill\n".to_owned(), None),
            (skill("description: Does a.\n"), None),
            (skill("name: [a]\ndescription: Does a.\n"), None),
            (skill("name: b\ndescription: Does a.\n"), Some("b")),
        ];
        for (text, found) in cases {
            assert_eq!(
                check_front_matter("skills/a/SKILL.md", &text).unwrap_err(),
                Error::SkillName {
                    skill: "a".to_owned(),
                    name: found.map(str::to_owned),
                }
            );
        }
        for text in [skill("name: a\n"), skill("name: a\ndescription: \"\"\n")] {
            assert_eq!(
                check_front_matter("skills/a/SKILL.md", &text).unwrap_err(),
                Error::SkillDescription("a".to_owned())
            );
        }
    }
}
