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

//! `cargo xtask links`: checks the links in the repository's Markdown files without fetching
//! anything, as "`links`" in `docs/subsystems/xtask.md` describes.
//!
//! - Every relative link names a file or folder in the repository. A path that starts with `/`
//!   starts at the repository root, as on GitHub.
//! - Every absolute link to a file on this repository's `main` branch, such as
//!   `https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md`, does too.
//! - Every `#anchor` in a link to a Markdown file is the anchor of one of its headings, as
//!   [`markdown`] makes them.
//! - The root `README.md` has no relative links, because crates.io and the release archives show
//!   it without the rest of the repository.
//!
//! It reads the Markdown files, named `*.md`, among the files that Git tracks and the files it
//! doesn't track that `.gitignore` doesn't exclude, and a link names a file only if it is one of
//! those files and is present. A link whose whole destination is `…` is a placeholder in an
//! example, such as the one in `.claude/rules/writing.md`, and isn't checked (the maintainer's
//! choice on 2026-12-04).

pub(crate) mod markdown;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::repo::{self, CommandError, Location};
use markdown::{Document, Issue, Link};

/// The file that must hold only absolute links.
const README: &str = "README.md";

/// The destination of a placeholder link in an example.
pub(crate) const PLACEHOLDER: &str = "…";

/// A broken link, or something `links` can't read and so can't show holds no broken link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Problem {
    /// A link to a path that isn't a file or folder in the repository.
    MissingFile {
        location: Location,
        link: String,
        target: String,
    },
    /// A link to an anchor that none of the target file's headings has.
    MissingAnchor {
        location: Location,
        link: String,
        target: String,
        anchor: String,
    },
    /// A relative link whose `..` leads above the repository root.
    OutsideRepository { location: Location, link: String },
    /// A relative link in the root `README.md`.
    RelativeInReadme { location: Location, link: String },
    /// A link whose percent-encoding doesn't decode to UTF-8.
    BadEncoding { location: Location, link: String },
    /// A code fence that never closes.
    UnclosedFence(Location),
    /// A link reference definition whose destination isn't on the label's line.
    UnreadableDefinition(Location),
    /// A Markdown file that is a symbolic link, which `links` doesn't follow.
    SymbolicLink(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::MissingFile {
                location,
                link,
                target,
            } => write!(
                f,
                "{location}: `{link}` names {target}, which isn't a file or folder in the \
                 repository"
            ),
            Problem::MissingAnchor {
                location,
                link,
                target,
                anchor,
            } => write!(
                f,
                "{location}: `{link}` names the anchor `{anchor}`, which no heading in {target} has"
            ),
            Problem::OutsideRepository { location, link } => {
                write!(f, "{location}: `{link}` leads outside the repository")
            }
            Problem::RelativeInReadme { location, link } => write!(
                f,
                "{location}: `{link}` is a relative link; the root README.md uses only absolute \
                 links, such as https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md, \
                 because crates.io and the release archives show it without the rest of the \
                 repository"
            ),
            Problem::BadEncoding { location, link } => write!(
                f,
                "{location}: `{link}` has percent-encoding that doesn't decode to UTF-8"
            ),
            Problem::UnclosedFence(location) => write!(
                f,
                "{location}: this code fence never closes, so links reads nothing after it; close \
                 it with a run of the same character, at least as long"
            ),
            Problem::UnreadableDefinition(location) => write!(
                f,
                "{location}: links can't read this link reference definition; put its \
                 destination on the same line as its label"
            ),
            Problem::SymbolicLink(file) => write!(
                f,
                "{file} is a symbolic link, which links doesn't follow; replace it with the file"
            ),
        }
    }
}

/// What a run of `links` checked, and every problem it found.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The Markdown files read.
    pub(crate) files: usize,
    /// The links checked against the repository: relative links, and absolute links to a file on
    /// its `main` branch.
    pub(crate) links: usize,
    pub(crate) problems: Vec<Problem>,
}

/// Why `links` couldn't finish its checks.
#[derive(Debug)]
pub(crate) enum Error {
    /// `git ls-files` gave no list of files to use.
    Command(CommandError),
    /// A file couldn't be read, or a Markdown file isn't UTF-8.
    Read { file: String, source: io::Error },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Command(error) => error.fmt(f),
            Error::Read { file, .. } => write!(f, "couldn't read {file}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // `Command` shows the command's error as its own, so its cause comes next.
            Error::Command(error) => error.source(),
            Error::Read { source, .. } => Some(source),
        }
    }
}

impl From<CommandError> for Error {
    fn from(error: CommandError) -> Self {
        Error::Command(error)
    }
}

/// Checks the links in this repository, writes the result, and returns the exit code: 0 when
/// nothing is wrong, and 1 when there is a problem or the check couldn't run.
pub(crate) fn run(stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    finish(check_repository(repo::root()), stdout, stderr)
}

/// Writes the outcome of a run, and returns its exit code.
fn finish(result: Result<Report, Error>, stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    match result {
        Ok(report) if report.problems.is_empty() => {
            let _ = writeln!(
                stdout,
                "cargo xtask links: passed; checked Markdown files: {}, links within the \
                 repository: {}",
                report.files, report.links
            );
            0
        }
        Ok(report) => {
            for problem in &report.problems {
                let _ = writeln!(stderr, "cargo xtask links: {problem}");
            }
            let _ = writeln!(
                stderr,
                "cargo xtask links: failed; problems: {}. \"`links`\" in docs/subsystems/xtask.md \
                 says what it checks",
                report.problems.len()
            );
            1
        }
        Err(error) => {
            let _ = writeln!(stderr, "cargo xtask links: {}", repo::describe(&error));
            1
        }
    }
}

/// Checks the links in the Markdown files of the repository at `root`.
fn check_repository(root: &Path) -> Result<Report, Error> {
    check_files(root, &repo::list_files(root)?)
}

/// Checks the links in the Markdown files among `files`, paths relative to `root` with `/`
/// between folders. A link may name any of `files` that is present.
fn check_files(root: &Path, files: &[String]) -> Result<Report, Error> {
    let mut report = Report::default();
    let mut present = BTreeSet::new();
    let mut documents = BTreeMap::new();
    for file in files {
        let path = root.join(file);
        let read_error = |source| Error::Read {
            file: file.clone(),
            source,
        };
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            // A tracked file deleted from the working tree isn't there to link to.
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(source) => return Err(read_error(source)),
        };
        present.insert(file.as_str());
        if !is_markdown(file) {
            continue;
        }
        if metadata.file_type().is_symlink() {
            report.problems.push(Problem::SymbolicLink(file.clone()));
        } else if metadata.is_file() {
            let text = fs::read_to_string(&path).map_err(read_error)?;
            documents.insert(file.as_str(), markdown::parse(&text));
        }
    }
    let repository = Repository {
        folders: folders(&present),
        present,
        documents: &documents,
    };
    for (&file, document) in &documents {
        report.files += 1;
        let location = |line| Location {
            file: file.to_owned(),
            line,
        };
        for issue in &document.issues {
            report.problems.push(match *issue {
                Issue::UnclosedFence(line) => Problem::UnclosedFence(location(line)),
                Issue::UnreadableDefinition(line) => Problem::UnreadableDefinition(location(line)),
            });
        }
        for link in &document.links {
            repository.check(file, link, &mut report);
        }
    }
    Ok(report)
}

/// Says whether `file` is a Markdown file, by its extension.
fn is_markdown(file: &str) -> bool {
    Path::new(file)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

/// Returns every folder that holds one of `files`, as a path from the root without the root
/// itself.
fn folders(files: &BTreeSet<&str>) -> BTreeSet<String> {
    let mut folders = BTreeSet::new();
    for file in files {
        // Each `/` ends a folder. It is ASCII, so the text before it ends on a character boundary.
        for (end, _) in file.match_indices('/') {
            folders.insert(file.get(..end).unwrap_or_default().to_owned());
        }
    }
    folders
}

/// What a link's destination points to.
enum Kind<'a> {
    /// The placeholder of an example, which names nothing.
    Placeholder,
    /// Another site, or a part of GitHub other than this repository's files on `main`.
    External,
    /// A path from the folder of the file that holds the link, then any query and fragment.
    Relative(&'a str),
    /// A path from the repository root, then any query and fragment: the part of an absolute
    /// link after `blob/main/` or `tree/main/`.
    Repository(&'a str),
}

/// Sorts `destination` into the [`Kind`] of thing it points to.
fn classify(destination: &str) -> Kind<'_> {
    if destination == PLACEHOLDER {
        Kind::Placeholder
    } else if has_scheme(destination) {
        repository_path(destination).map_or(Kind::External, Kind::Repository)
    } else if destination.starts_with("//") {
        Kind::External
    } else {
        Kind::Relative(destination)
    }
}

/// Says whether `destination` starts with a URI scheme and a colon (RFC 3986): an ASCII letter,
/// then letters, digits, `+`, `-`, or `.`.
pub(crate) fn has_scheme(destination: &str) -> bool {
    destination.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
    })
}

/// Returns what follows `blob/main` or `tree/main` and a `/` in a link to this repository, whose
/// scheme, host, owner, and name match in any case, as GitHub's do.
fn repository_path(url: &str) -> Option<&str> {
    let strip = |text: &'_ str, prefix: &str| -> Option<usize> {
        text.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
            .then_some(prefix.len())
    };
    let scheme = strip(url, "https://").or_else(|| strip(url, "http://"))?;
    let rest = url.get(scheme..)?;
    let rest = rest.get(strip(rest, "github.com/jabbott-iii/agenticforge/")?..)?;
    let after = rest
        .strip_prefix("blob/main")
        .or_else(|| rest.strip_prefix("tree/main"))?;
    if after.is_empty() {
        Some(after)
    } else {
        after.strip_prefix('/')
    }
}

/// The files a link may name, and what the check knows about them.
struct Repository<'a> {
    present: BTreeSet<&'a str>,
    folders: BTreeSet<String>,
    documents: &'a BTreeMap<&'a str, Document>,
}

impl Repository<'_> {
    /// Checks `link`, in `file`, and adds what it finds to `report`.
    fn check(&self, file: &str, link: &Link, report: &mut Report) {
        let destination = link.destination.as_str();
        let location = || Location {
            file: file.to_owned(),
            line: link.line,
        };
        let (folder, reference) = match classify(destination) {
            Kind::Placeholder | Kind::External => return,
            Kind::Relative(_) if file == README => {
                report.problems.push(Problem::RelativeInReadme {
                    location: location(),
                    link: destination.to_owned(),
                });
                return;
            }
            Kind::Relative(reference) => (Some(parent(file)), reference),
            Kind::Repository(reference) => (None, reference),
        };
        report.links += 1;
        let problem = match self.find(file, folder, reference) {
            Ok(()) => return,
            Err(Failure::Missing(target)) => Problem::MissingFile {
                location: location(),
                link: destination.to_owned(),
                target,
            },
            Err(Failure::MissingAnchor { target, anchor }) => Problem::MissingAnchor {
                location: location(),
                link: destination.to_owned(),
                target,
                anchor,
            },
            Err(Failure::Outside) => Problem::OutsideRepository {
                location: location(),
                link: destination.to_owned(),
            },
            Err(Failure::BadEncoding) => Problem::BadEncoding {
                location: location(),
                link: destination.to_owned(),
            },
        };
        report.problems.push(problem);
    }

    /// Finds what `reference` names. A relative reference starts in `folder`, the folder of
    /// `file`, and one from an absolute link, with no `folder`, starts at the root. An empty path
    /// names `file` itself in a relative link, and the root in an absolute one.
    fn find(&self, file: &str, folder: Option<&str>, reference: &str) -> Result<(), Failure> {
        let (path, fragment) = reference.split_once('#').unwrap_or((reference, ""));
        let path = path.split_once('?').map_or(path, |(path, _)| path);
        let path = percent_decode(path).ok_or(Failure::BadEncoding)?;
        let fragment = percent_decode(fragment).ok_or(Failure::BadEncoding)?;
        let target = match (folder, path.strip_prefix('/')) {
            (Some(_), _) if path.is_empty() => file.to_owned(),
            (Some(folder), None) => join(folder, &path).ok_or(Failure::Outside)?,
            (_, Some(from_root)) => join("", from_root).ok_or(Failure::Outside)?,
            (None, None) => join("", &path).ok_or(Failure::Outside)?,
        };
        let names_file = !path.ends_with('/') && self.present.contains(target.as_str());
        if target.is_empty() || self.folders.contains(&target) {
            // A fragment on a folder link isn't checked.
            return Ok(());
        }
        if !names_file {
            return Err(Failure::Missing(target));
        }
        // Only a Markdown file's fragments are checked: other files' anchors, such as `#L10` on a
        // source file, aren't headings.
        if let Some(document) = self.documents.get(target.as_str())
            && !fragment.is_empty()
            && !document.anchors.contains(&fragment)
        {
            return Err(Failure::MissingAnchor {
                target,
                anchor: fragment,
            });
        }
        Ok(())
    }
}

/// Why a link names nothing in the repository.
enum Failure {
    Missing(String),
    MissingAnchor { target: String, anchor: String },
    Outside,
    BadEncoding,
}

/// Returns the folder that holds `file`, or `""` for the root.
fn parent(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Joins `path` to `folder`, both relative to the root, resolving `.` and `..`. Returns `None`
/// when a `..` would lead above the root.
pub(crate) fn join(folder: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Decodes the `%XX` escapes in `text`, keeping a `%` that isn't followed by two hexadecimal
/// digits, as browsers do. Returns `None` when the result isn't UTF-8.
pub(crate) fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while let Some(&byte) = bytes.get(index) {
        let escaped = if byte == b'%' {
            bytes.get(index + 1..index + 3).and_then(hex_byte)
        } else {
            None
        };
        if let Some(value) = escaped {
            decoded.push(value);
            index += 3;
        } else {
            decoded.push(byte);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// Returns the byte that two hexadecimal digits, such as `2F`, spell.
fn hex_byte(digits: &[u8]) -> Option<u8> {
    let [high, low] = digits else {
        return None;
    };
    let digit = |byte: u8| char::from(byte).to_digit(16);
    u8::try_from(digit(*high)? * 16 + digit(*low)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::TempDir;

    fn location(file: &str, line: usize) -> Location {
        Location {
            file: file.to_owned(),
            line,
        }
    }

    /// Writes `files`, each a path and its text, into a new folder, and checks them.
    fn check(test: &str, files: &[(&str, &str)]) -> Report {
        let dir = TempDir::new(&format!("links-{test}"));
        for (file, text) in files {
            dir.write(file, text);
        }
        let names: Vec<String> = files.iter().map(|(file, _)| (*file).to_owned()).collect();
        check_files(&dir.0, &names).unwrap()
    }

    #[test]
    fn passes_links_that_resolve() {
        let report = check(
            "resolve",
            &[
                (
                    "README.md",
                    "# Project\n\
                     [Roadmap](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md#m1--first)\n\
                     [Records](https://github.com/jabbott-iii/Agenticforge/tree/main/docs/adr)\n\
                     [Root](https://GitHub.com/JAbbott-III/agenticforge/tree/main) and \
                     [plain](https://github.com/jabbott-iii/Agenticforge/blob/main/src/lib.rs?plain=1#L3)\n\
                     [Issues](https://github.com/jabbott-iii/Agenticforge/issues) \
                     [Doctrina](https://github.com/jabbott-iii/Doctrina/blob/main/missing.md)\n\
                     [example](…) <mailto:me@example.com> [net](//example.com/x)\n",
                ),
                (
                    "docs/roadmap.md",
                    "# Roadmap\n## M1 — First\n[Up](../README.md#project) [Self](#roadmap) \
                     [Same](roadmap.md) [Top](#)\n\
                     [Rooted](/src/lib.rs#L1) [Folder](adr/) [Folder](./adr) [Root](..) \
                     [Space](my%20notes.md) [Query](roadmap.md?x=1#m1--first)\n",
                ),
                ("docs/my notes.md", "notes\n"),
                (
                    "docs/adr/0001-first.md",
                    "[Back](../roadmap.md#m1--first)\n",
                ),
                ("src/lib.rs", "\n"),
            ],
        );
        assert_eq!(
            report,
            Report {
                files: 4,
                links: 15,
                problems: vec![],
            }
        );
    }

    #[test]
    fn reports_a_link_to_a_missing_file() {
        let report = check(
            "missing-file",
            &[(
                "docs/a.md",
                "[x](b.md)\n[y](../src/)\n[z](https://github.com/jabbott-iii/Agenticforge/blob/main/docs/c.md)\n",
            )],
        );
        assert_eq!(
            report.problems,
            vec![
                Problem::MissingFile {
                    location: location("docs/a.md", 1),
                    link: "b.md".to_owned(),
                    target: "docs/b.md".to_owned(),
                },
                Problem::MissingFile {
                    location: location("docs/a.md", 2),
                    link: "../src/".to_owned(),
                    target: "src".to_owned(),
                },
                Problem::MissingFile {
                    location: location("docs/a.md", 3),
                    link: "https://github.com/jabbott-iii/Agenticforge/blob/main/docs/c.md"
                        .to_owned(),
                    target: "docs/c.md".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn reports_a_folder_link_to_a_file() {
        let report = check("folder-slash", &[("a.md", "[x](b.md/)\n"), ("b.md", "\n")]);
        assert_eq!(
            report.problems,
            vec![Problem::MissingFile {
                location: location("a.md", 1),
                link: "b.md/".to_owned(),
                target: "b.md".to_owned(),
            }]
        );
    }

    #[test]
    fn reports_a_link_to_a_missing_anchor() {
        let report = check(
            "missing-anchor",
            &[
                ("a.md", "# A\n[x](b.md#nowhere) [y](#a) [z](#B)\n"),
                ("b.md", "# B\n"),
            ],
        );
        assert_eq!(
            report.problems,
            vec![
                Problem::MissingAnchor {
                    location: location("a.md", 2),
                    link: "b.md#nowhere".to_owned(),
                    target: "b.md".to_owned(),
                    anchor: "nowhere".to_owned(),
                },
                Problem::MissingAnchor {
                    location: location("a.md", 2),
                    link: "#B".to_owned(),
                    target: "a.md".to_owned(),
                    anchor: "B".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn checks_a_percent_encoded_anchor() {
        let report = check(
            "encoded-anchor",
            &[("a.md", "## Café\n[x](#caf%C3%A9) [y](#caf%C3)\n")],
        );
        assert_eq!(
            report.problems,
            vec![Problem::BadEncoding {
                location: location("a.md", 2),
                link: "#caf%C3".to_owned(),
            }]
        );
    }

    #[test]
    fn ignores_the_fragment_of_a_link_to_a_file_that_is_not_markdown() {
        let report = check(
            "other-fragment",
            &[("a.md", "[x](src/lib.rs#L99)\n"), ("src/lib.rs", "\n")],
        );
        assert_eq!(report.problems, vec![]);
    }

    #[test]
    fn reports_a_relative_link_in_the_root_readme() {
        let report = check(
            "readme",
            &[
                ("README.md", "# Title\n[a](docs/a.md) [b](#title)\n"),
                ("docs/a.md", "\n"),
                ("docs/README.md", "[a](a.md)\n"),
            ],
        );
        assert_eq!(
            report.problems,
            vec![
                Problem::RelativeInReadme {
                    location: location("README.md", 2),
                    link: "docs/a.md".to_owned(),
                },
                Problem::RelativeInReadme {
                    location: location("README.md", 2),
                    link: "#title".to_owned(),
                },
            ]
        );
        assert_eq!(report.links, 1);
    }

    #[test]
    fn reports_a_link_that_leads_outside_the_repository() {
        let report = check(
            "outside",
            &[("docs/a.md", "[x](../../secret.md) [y](/../b.md)\n")],
        );
        assert_eq!(
            report.problems,
            vec![
                Problem::OutsideRepository {
                    location: location("docs/a.md", 1),
                    link: "../../secret.md".to_owned(),
                },
                Problem::OutsideRepository {
                    location: location("docs/a.md", 1),
                    link: "/../b.md".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn reports_what_the_reader_cannot_read() {
        let report = check(
            "unreadable",
            &[("a.md", "[label]:\n  b.md\n\n```text\n[c](c.md)\n")],
        );
        assert_eq!(
            report.problems,
            vec![
                Problem::UnreadableDefinition(location("a.md", 1)),
                Problem::UnclosedFence(location("a.md", 4)),
            ]
        );
    }

    #[test]
    fn skips_a_tracked_file_that_was_deleted() {
        let dir = TempDir::new("links-deleted");
        dir.write("a.md", "[x](b.md)\n");
        let files = ["a.md".to_owned(), "b.md".to_owned()];
        let report = check_files(&dir.0, &files).unwrap();
        assert_eq!(
            report.problems,
            vec![Problem::MissingFile {
                location: location("a.md", 1),
                link: "b.md".to_owned(),
                target: "b.md".to_owned(),
            }]
        );
    }

    #[test]
    fn reads_only_markdown_files() {
        let report = check(
            "only-markdown",
            &[
                ("notes.txt", "[x](missing.md)\n"),
                ("A.MD", "[y](notes.txt)\n"),
            ],
        );
        assert_eq!(
            report,
            Report {
                files: 1,
                links: 1,
                problems: vec![],
            }
        );
    }

    #[test]
    fn reports_a_markdown_file_that_is_not_utf8() {
        let dir = TempDir::new("links-not-utf8");
        fs::write(dir.0.join("a.md"), b"[x](\xff.md)\n").unwrap();
        let error = check_files(&dir.0, &["a.md".to_owned()]).unwrap_err();
        assert!(
            matches!(&error, Error::Read { file, source }
                if file == "a.md" && source.kind() == io::ErrorKind::InvalidData),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_markdown_file_that_is_a_symbolic_link_without_following_it() {
        let dir = TempDir::new("links-symlink");
        dir.write("elsewhere.txt", "[x](missing.md)\n");
        std::os::unix::fs::symlink(dir.0.join("elsewhere.txt"), dir.0.join("a.md")).unwrap();
        dir.write("b.md", "[y](a.md#anchor)\n");
        let files = ["a.md".to_owned(), "b.md".to_owned()];
        assert_eq!(
            check_files(&dir.0, &files).unwrap(),
            Report {
                files: 1,
                links: 1,
                problems: vec![Problem::SymbolicLink("a.md".to_owned())],
            }
        );
    }

    #[test]
    fn every_link_in_this_repository_resolves() {
        let report = check_repository(repo::root()).unwrap();
        assert_eq!(report.problems, vec![]);
        assert!(report.files > 0 && report.links > 0, "{report:?}");
    }

    #[test]
    fn decodes_percent_escapes_and_keeps_a_bare_percent() {
        assert_eq!(
            percent_decode("a%20b%2fc%zz%+1%4"),
            Some("a b/c%zz%+1%4".to_owned())
        );
        assert_eq!(percent_decode("%C3%A9"), Some("é".to_owned()));
        assert_eq!(percent_decode("%FF"), None);
    }

    #[test]
    fn joins_paths_and_refuses_to_leave_the_root() {
        assert_eq!(
            join("docs/adr", "../a/./b.md"),
            Some("docs/a/b.md".to_owned())
        );
        assert_eq!(join("", ".."), None);
        assert_eq!(join("docs", "x//y/"), Some("docs/x/y".to_owned()));
    }

    #[test]
    fn lists_every_folder_that_holds_a_file() {
        let files = BTreeSet::from(["a/b/c.md", "a/d.md", "e.md"]);
        assert_eq!(
            folders(&files),
            BTreeSet::from(["a".to_owned(), "a/b".to_owned()])
        );
    }

    #[test]
    fn lists_folders_whose_names_are_not_ascii() {
        let files = BTreeSet::from(["é/ü/x.md"]);
        assert_eq!(
            folders(&files),
            BTreeSet::from(["é".to_owned(), "é/ü".to_owned()])
        );
    }

    #[test]
    fn sorts_destinations_by_what_they_point_to() {
        let repository = |kind: Kind<'_>| match kind {
            Kind::Repository(path) => Some(path.to_owned()),
            _ => None,
        };
        assert!(matches!(classify("…"), Kind::Placeholder));
        assert!(matches!(
            classify("https://example.com/a.md"),
            Kind::External
        ));
        assert!(matches!(classify("mailto:me@example.com"), Kind::External));
        assert!(matches!(classify("//example.com"), Kind::External));
        assert!(matches!(
            classify("docs/a:b.md"),
            Kind::Relative("docs/a:b.md")
        ));
        assert!(matches!(classify("1a:b"), Kind::Relative("1a:b")));
        assert_eq!(
            repository(classify(
                "http://github.com/jabbott-iii/Agenticforge/blob/main"
            )),
            Some(String::new())
        );
        assert_eq!(
            repository(classify(
                "https://github.com/jabbott-iii/Agenticforge/tree/main/docs#x"
            )),
            Some("docs#x".to_owned())
        );
        assert!(matches!(
            classify("https://github.com/jabbott-iii/Agenticforge/blob/mainline/a.md"),
            Kind::External
        ));
        assert!(matches!(
            classify("https://github.com/jabbott-iii/Agenticforge/blob/0123abc/a.md"),
            Kind::External
        ));
        assert!(matches!(
            classify("https://github.com/jabbott-iii/AgenticforgeX/blob/main/a.md"),
            Kind::External
        ));
    }

    fn finish_on(result: Result<Report, Error>) -> (u8, String, String) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = finish(result, &mut stdout, &mut stderr);
        (
            code,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    #[test]
    fn passes_with_the_counts_when_nothing_is_wrong() {
        let report = Report {
            files: 70,
            links: 250,
            problems: vec![],
        };
        assert_eq!(
            finish_on(Ok(report)),
            (
                0,
                "cargo xtask links: passed; checked Markdown files: 70, links within the \
                 repository: 250\n"
                    .to_owned(),
                String::new()
            )
        );
    }

    #[test]
    fn fails_and_lists_every_problem() {
        let report = Report {
            files: 2,
            links: 3,
            problems: vec![
                Problem::SymbolicLink("a.md".to_owned()),
                Problem::OutsideRepository {
                    location: location("b.md", 4),
                    link: "../x.md".to_owned(),
                },
            ],
        };
        assert_eq!(
            finish_on(Ok(report)),
            (
                1,
                String::new(),
                "cargo xtask links: a.md is a symbolic link, which links doesn't follow; replace \
                 it with the file\n\
                 cargo xtask links: b.md:4: `../x.md` leads outside the repository\n\
                 cargo xtask links: failed; problems: 2. \"`links`\" in docs/subsystems/xtask.md \
                 says what it checks\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn fails_with_the_error_and_its_causes_when_the_check_cannot_run() {
        let error = Error::Read {
            file: "a.md".to_owned(),
            source: io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
        };
        assert_eq!(
            finish_on(Err(error)),
            (
                1,
                String::new(),
                "cargo xtask links: couldn't read a.md: denied\n".to_owned()
            )
        );
    }

    #[test]
    fn describes_each_problem() {
        let at = || location("docs/a.md", 3);
        let cases = [
            (
                Problem::MissingFile {
                    location: at(),
                    link: "b.md".to_owned(),
                    target: "docs/b.md".to_owned(),
                },
                "docs/a.md:3: `b.md` names docs/b.md, which isn't a file or folder in the \
                 repository",
            ),
            (
                Problem::MissingAnchor {
                    location: at(),
                    link: "b.md#x".to_owned(),
                    target: "docs/b.md".to_owned(),
                    anchor: "x".to_owned(),
                },
                "docs/a.md:3: `b.md#x` names the anchor `x`, which no heading in docs/b.md has",
            ),
            (
                Problem::RelativeInReadme {
                    location: location("README.md", 1),
                    link: "docs/a.md".to_owned(),
                },
                "README.md:1: `docs/a.md` is a relative link; the root README.md uses only \
                 absolute links, such as \
                 https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md, because \
                 crates.io and the release archives show it without the rest of the repository",
            ),
            (
                Problem::BadEncoding {
                    location: at(),
                    link: "%FF.md".to_owned(),
                },
                "docs/a.md:3: `%FF.md` has percent-encoding that doesn't decode to UTF-8",
            ),
            (
                Problem::UnclosedFence(at()),
                "docs/a.md:3: this code fence never closes, so links reads nothing after it; \
                 close it with a run of the same character, at least as long",
            ),
            (
                Problem::UnreadableDefinition(at()),
                "docs/a.md:3: links can't read this link reference definition; put its \
                 destination on the same line as its label",
            ),
        ];
        for (problem, message) in cases {
            assert_eq!(problem.to_string(), message);
        }
    }

    #[test]
    fn describes_each_error() {
        let command = Error::Command(CommandError::NotUtf8 {
            command: "git ls-files",
        });
        assert_eq!(
            command.to_string(),
            "`git ls-files` printed text that isn't UTF-8"
        );
        assert!(std::error::Error::source(&command).is_none());
    }
}
