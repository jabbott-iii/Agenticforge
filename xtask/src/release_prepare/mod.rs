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

//! `cargo xtask release prepare [--dry-run]`: chooses the version of the next release from the
//! Conventional Commits since the last one, and writes it with its notes, as "Prepare" in
//! `docs/subsystems/release.md` describes.
//!
//! 1. Reads the version in the root `Cargo.toml`, and finds the last release: the highest tag
//!    `v<major>.<minor>.<patch>` that `HEAD` reaches. A pre-release tag, such as `v0.2.0-rc.1`,
//!    doesn't count.
//! 2. With no release yet, the version is the one in `Cargo.toml`, and its notes are
//!    `- The first version.` Otherwise `Cargo.toml` must still hold the last release's version,
//!    and the next one comes from the commits since that tag, which [`commit`] sorts: in 0.x, a
//!    breaking change raises the minor number and anything else the patch number; from 1.0.0, a
//!    breaking change raises the major number, a feature the minor number, and a fix or a
//!    performance change the patch number.
//! 3. Writes the version to `Cargo.toml`, runs `cargo update --workspace --offline` so that
//!    `Cargo.lock` follows it, and adds the version's section at the head of `CHANGELOG.md`.
//!    With `--dry-run`, it writes nothing.
//!
//! The section goes to standard output in both modes, for the maintainer to read. Everything else
//! meant for people goes to standard error.

mod commit;

use std::ffi::OsString;
use std::fmt::{self, Write as _};
use std::fs;
use std::io::{self, Write};
use std::ops::Range;
use std::path::Path;
use std::process::Command;

use agenticforge::catalog::Version;
use agenticforge::formats::toml::{self, Document, ValueKind};

use crate::release_plan::{self, SectionProblem};
use crate::repo::{self, CommandError};

use commit::{Section, Sorted};

/// The command's usage.
const USAGE: &str = "usage: cargo xtask release prepare [--dry-run]";

/// The manifest that holds the `agenticforge` package's version, from the repository root.
const MANIFEST: &str = "Cargo.toml";

/// The changelog that gets a section for each version, from the repository root.
const CHANGELOG: &str = "CHANGELOG.md";

/// The exit code for a command line that `release prepare` can't use.
const USAGE_ERROR: u8 = 2;

/// The notes of the first release, as each module's first section has them (the maintainer's
/// choice on 2026-12-11).
const FIRST_NOTES: &str = "- The first version.\n";

/// The start of a new `CHANGELOG.md`, before its first section.
const CHANGELOG_START: &str = "# Changelog of `agenticforge`\n\
                               \n\
                               Each version of the `agenticforge` package, newest first. \
                               `cargo xtask release prepare`\n\
                               writes each section from the Conventional Commits since the last \
                               release.\n";

/// What messages call the update of `Cargo.lock`.
const CARGO_UPDATE: &str = "cargo update --workspace --offline";

/// The number of hexadecimal digits of a commit hash that messages show.
const SHORT_HASH: usize = 12;

/// Whether `release prepare` writes what it chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Writes the version and the section.
    Write,
    /// Writes nothing.
    DryRun,
}

/// A release: its tag and its version.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Release {
    tag: String,
    version: Version,
}

/// A commit since the last release that isn't a Conventional Commit, which the notes leave out.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Unread {
    /// The commit's hash, shortened to [`SHORT_HASH`] digits.
    hash: String,
    /// The first line of its message.
    summary: String,
}

/// The commits since the last release, sorted.
#[derive(Debug, Default, PartialEq, Eq)]
struct Commits {
    /// Each entry of the notes with its section, in the order of the commits, oldest first.
    entries: Vec<(Section, String)>,
    /// How many Conventional Commits the notes leave out.
    left_out: usize,
    /// The commits that aren't Conventional Commits.
    unread: Vec<Unread>,
}

impl Commits {
    /// How many commits there are.
    fn len(&self) -> usize {
        self.entries.len() + self.left_out + self.unread.len()
    }

    /// How many entries `section` has.
    fn count(&self, section: Section) -> usize {
        self.entries.iter().filter(|(of, _)| *of == section).count()
    }
}

/// What `release prepare` chose.
#[derive(Debug, PartialEq, Eq)]
struct Proposal {
    /// The last release, or `None` when this is the first.
    last: Option<Release>,
    /// The version of the release.
    version: Version,
    /// The version's section of `CHANGELOG.md`, from its heading on.
    section: String,
    /// The commits since the last release, which are none for the first.
    commits: Commits,
}

/// What `release prepare` came to: a proposal, or every reason it is refused.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Prepared(Proposal),
    Refused(Vec<Refusal>),
}

/// Why `release prepare` writes nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Refusal {
    /// [`MANIFEST`] holds another version than the last release's, which happens once
    /// `release prepare` has written one.
    NotLastRelease { manifest: Version, last: Release },
    /// None of the commits since the last release goes in the notes.
    NothingToRelease {
        tag: String,
        commits: usize,
        unread: usize,
    },
    /// [`CHANGELOG`] has a section for the version already.
    SectionExists(Version),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NotLastRelease { manifest, last } => write!(
                f,
                "{MANIFEST} has the version {manifest}, but the last release, {}, is {}: \
                 `release prepare` may have run already. Commit what it wrote, or set the version \
                 back to {}",
                last.tag, last.version, last.version
            ),
            Refusal::NothingToRelease {
                tag,
                commits,
                unread,
            } => write!(
                f,
                "nothing to release since {tag}: no commit since it is a feature, a fix, a \
                 performance change, or a breaking change outside the `xtask` and `claude` scopes \
                 (commits: {commits}; not Conventional Commits: {unread})"
            ),
            Refusal::SectionExists(version) => write!(
                f,
                "{CHANGELOG} has a section `## {version}` already: `release prepare` may have run \
                 already"
            ),
        }
    }
}

/// Why `release prepare` couldn't choose a version or write it.
#[derive(Debug)]
enum Error {
    /// A file couldn't be read.
    Read {
        file: &'static str,
        source: io::Error,
    },
    /// A path that should be a file is something else, such as a symbolic link.
    NotAFile(&'static str),
    /// [`MANIFEST`] doesn't exist.
    NoManifest,
    /// A file isn't UTF-8 text.
    NotUtf8(&'static str),
    /// [`MANIFEST`] isn't TOML that the `formats` module reads.
    Manifest(toml::Error),
    /// [`MANIFEST`] has no string at `package.version`.
    NoVersion,
    /// The version in [`MANIFEST`] isn't `<major>.<minor>.<patch>`.
    Version(String),
    /// Git couldn't list the tags or the commits.
    Git(CommandError),
    /// The next version has a number past `u64::MAX`.
    TooLarge(Version),
    /// A file couldn't be written.
    Write {
        file: &'static str,
        source: io::Error,
    },
    /// `cargo update` failed, and [`MANIFEST`] was put back as it was.
    Lock(CommandError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Read { file, .. } => write!(f, "couldn't read {file}"),
            Error::NotAFile(file) => write!(
                f,
                "{file} isn't a file; it may be a symbolic link, which `release prepare` never \
                 reads"
            ),
            Error::NoManifest => write!(f, "{MANIFEST} doesn't exist"),
            Error::NotUtf8(file) => write!(f, "{file} isn't UTF-8 text"),
            Error::Manifest(_) => write!(f, "couldn't read {MANIFEST} as TOML"),
            Error::NoVersion => write!(f, "{MANIFEST} has no `version` string in `[package]`"),
            Error::Version(version) => write!(
                f,
                "the version in {MANIFEST}, {version:?}, isn't <major>.<minor>.<patch>: set it \
                 to the last release's version"
            ),
            Error::Git(_) => write!(f, "couldn't read the tags and commits from Git"),
            Error::TooLarge(version) => write!(
                f,
                "the version after {version} has a number larger than {}",
                u64::MAX
            ),
            Error::Write { file, .. } => write!(f, "couldn't write {file}"),
            Error::Lock(_) => write!(
                f,
                "couldn't update Cargo.lock, so {MANIFEST} is back as it was"
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Read { source, .. } | Error::Write { source, .. } => Some(source),
            Error::Manifest(source) => Some(source),
            Error::Git(source) | Error::Lock(source) => Some(source),
            Error::NotAFile(_)
            | Error::NoManifest
            | Error::NotUtf8(_)
            | Error::NoVersion
            | Error::Version(_)
            | Error::TooLarge(_) => None,
        }
    }
}

/// Lets the tests compare an error with the one they expect, whole. `io::Error`, `toml::Error`,
/// and `CommandError` have no `PartialEq`, so two errors are equal when their debug forms are.
#[cfg(test)]
impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

/// Prepares the next release as the command line `args` asks, and returns the exit code: 0 when
/// it chose a version, and wrote it unless `--dry-run` was given, 1 when it is refused or failed,
/// and 2 for a command line it can't use.
pub(crate) fn run(
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    run_in(repo::root(), args, stdout, stderr)
}

/// Runs `release prepare` for the repository at `root`.
fn run_in(
    root: &Path,
    mut args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let mode = match parse_args(&mut args) {
        Ok(mode) => mode,
        Err(problem) => {
            let _ = writeln!(stderr, "cargo xtask release prepare: {problem}\n{USAGE}");
            return USAGE_ERROR;
        }
    };
    match prepare(root, mode) {
        Ok(Outcome::Prepared(proposal)) => {
            let _ = write!(stdout, "{}", proposal.section);
            let _ = write!(stderr, "{}", report(&proposal, mode));
            0
        }
        Ok(Outcome::Refused(refusals)) => {
            for refusal in &refusals {
                let _ = writeln!(stderr, "cargo xtask release prepare: {refusal}");
            }
            let _ = writeln!(
                stderr,
                "cargo xtask release prepare: refused; problems: {}. Nothing was written",
                refusals.len()
            );
            1
        }
        Err(error) => {
            let _ = writeln!(
                stderr,
                "cargo xtask release prepare: {}",
                repo::describe(&error)
            );
            1
        }
    }
}

/// Reads the command line: nothing, or `--dry-run` once.
///
/// It takes `dyn Iterator`, so that one copy of it is compiled: `llvm-cov` counts each copy of a
/// generic function on its own, and the copy for the real command line's type would show as
/// unrun.
fn parse_args(args: &mut dyn Iterator<Item = OsString>) -> Result<Mode, String> {
    let mut mode = Mode::Write;
    for arg in args {
        match (arg.to_str(), mode) {
            (Some("--dry-run"), Mode::Write) => mode = Mode::DryRun,
            (Some("--dry-run"), Mode::DryRun) => return Err("`--dry-run` is given twice".into()),
            _ => return Err(format!("unexpected argument `{}`", arg.display())),
        }
    }
    Ok(mode)
}

/// What `release prepare` tells people on standard error once it has chosen: each commit it
/// couldn't read, the version and where it came from, and what it wrote.
fn report(proposal: &Proposal, mode: Mode) -> String {
    let mut text = String::new();
    let version = proposal.version;
    // Writing to a `String` can't fail.
    for unread in &proposal.commits.unread {
        let _ = writeln!(
            text,
            "cargo xtask release prepare: left out {}, which isn't a Conventional Commit: {}",
            unread.hash, unread.summary
        );
    }
    let _ = match &proposal.last {
        None => writeln!(
            text,
            "cargo xtask release prepare: {version} is the first release: no tag \
             v<major>.<minor>.<patch> is reachable from HEAD"
        ),
        Some(last) => {
            let commits = &proposal.commits;
            writeln!(
                text,
                "cargo xtask release prepare: {version} follows {}; commits: {}, breaking \
                 changes: {}, features: {}, fixes: {}, performance: {}, left out: {}",
                last.tag,
                commits.len(),
                commits.count(Section::Breaking),
                commits.count(Section::Features),
                commits.count(Section::Fixes),
                commits.count(Section::Performance),
                commits.left_out + commits.unread.len()
            )
        }
    };
    let _ = match (mode, &proposal.last) {
        (Mode::DryRun, _) => writeln!(
            text,
            "cargo xtask release prepare: wrote nothing, because of `--dry-run`"
        ),
        (Mode::Write, None) => writeln!(
            text,
            "cargo xtask release prepare: wrote the section of {version} to {CHANGELOG}, and left \
             {MANIFEST} at {version}. Review it, commit it, and push the tag v{version} once it is \
             on `main`"
        ),
        (Mode::Write, Some(_)) => writeln!(
            text,
            "cargo xtask release prepare: wrote {version} to {MANIFEST} and Cargo.lock, and its \
             section to {CHANGELOG}. Review them, commit them, and push the tag v{version} once \
             they are on `main`"
        ),
    };
    text
}

/// Chooses the next release's version and notes in the repository at `root`, and writes them
/// unless `mode` is [`Mode::DryRun`] or there is a reason to refuse.
fn prepare(root: &Path, mode: Mode) -> Result<Outcome, Error> {
    let manifest = Manifest::read(root)?;
    let changelog = read_text(root, CHANGELOG)?;
    let last = last_release(root)?;
    let mut refusals = Vec::new();
    let (version, commits) = match &last {
        None => (Some(manifest.version), Commits::default()),
        Some(last) => {
            if manifest.version != last.version {
                refusals.push(Refusal::NotLastRelease {
                    manifest: manifest.version,
                    last: last.clone(),
                });
            }
            let commits = sort_commits(commits_since(root, &last.tag)?);
            let version = next_version(last.version, &commits.entries)?;
            if version.is_none() {
                refusals.push(Refusal::NothingToRelease {
                    tag: last.tag.clone(),
                    commits: commits.len(),
                    unread: commits.unread.len(),
                });
            }
            (version, commits)
        }
    };
    if let (Some(version), Some(changelog)) = (version, &changelog)
        && has_section(changelog, version)
    {
        refusals.push(Refusal::SectionExists(version));
    }
    let Some(version) = version.filter(|_| refusals.is_empty()) else {
        return Ok(Outcome::Refused(refusals));
    };
    let section = match last {
        None => format!("## {version}\n\n{FIRST_NOTES}"),
        Some(_) => section(version, &commits.entries),
    };
    if mode == Mode::Write {
        if version != manifest.version {
            manifest.write_version(root, version)?;
        }
        write_text(
            root,
            CHANGELOG,
            &with_section(changelog.as_deref(), &section),
        )?;
    }
    Ok(Outcome::Prepared(Proposal {
        last,
        version,
        section,
        commits,
    }))
}

/// The root `Cargo.toml`: its text, and the `agenticforge` package's version, with where the
/// version's string is in the text.
#[derive(Debug)]
struct Manifest {
    text: String,
    version: Version,
    at: Range<usize>,
}

impl Manifest {
    /// Reads [`MANIFEST`] under `root`.
    fn read(root: &Path) -> Result<Manifest, Error> {
        let text = read_text(root, MANIFEST)?.ok_or(Error::NoManifest)?;
        let document = Document::parse(text.as_bytes()).map_err(Error::Manifest)?;
        let Some((ValueKind::String(written), span)) = document
            .get(&["package", "version"])
            .map(|value| (&value.kind, &value.span))
        else {
            return Err(Error::NoVersion);
        };
        let version = Version::parse(written).ok_or_else(|| Error::Version(written.clone()))?;
        let at = span.start..span.end;
        Ok(Manifest { text, version, at })
    }

    /// The text with `version` in place of the old version's string.
    fn with_version(&self, version: Version) -> String {
        let mut text = self.text.clone();
        // The span is the codec's own, so it starts and ends on character boundaries.
        text.replace_range(self.at.clone(), &format!("\"{version}\""));
        text
    }

    /// Writes `version` to [`MANIFEST`] under `root`, then runs `cargo update`, so that
    /// `Cargo.lock` has it too. When `cargo update` fails, it writes the old text back.
    fn write_version(&self, root: &Path, version: Version) -> Result<(), Error> {
        write_text(root, MANIFEST, &self.with_version(version))?;
        // Cargo sets `CARGO` for the programs it runs, so the update uses the same Cargo.
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut update = Command::new(cargo);
        update
            .current_dir(root)
            .args(["update", "--workspace", "--offline"]);
        if let Err(source) = repo::output_bytes(CARGO_UPDATE, &mut update) {
            write_text(root, MANIFEST, &self.text)?;
            return Err(Error::Lock(source));
        }
        Ok(())
    }
}

/// Returns a `git` command for the repository at `root`.
fn git(root: &Path) -> Command {
    let mut git = Command::new("git");
    git.arg("-C").arg(root);
    git
}

/// Finds the last release in the repository at `root`: of the tags that `HEAD` reaches, the one
/// with the highest version among those named `v<major>.<minor>.<patch>`.
fn last_release(root: &Path) -> Result<Option<Release>, Error> {
    let mut tags = git(root);
    tags.args(["tag", "--list", "v*", "--merged", "HEAD"]);
    let listed = repo::output("git tag", &mut tags).map_err(Error::Git)?;
    Ok(listed
        .lines()
        .filter_map(|tag| {
            let version = Version::parse(tag.strip_prefix('v')?)?;
            Some(Release {
                tag: tag.to_owned(),
                version,
            })
        })
        .max_by_key(|release| release.version))
}

/// Lists the commits that `HEAD` reaches and the tag `tag` doesn't, oldest first, leaving out
/// merge commits, each as its hash and its whole message.
fn commits_since(root: &Path, tag: &str) -> Result<Vec<(String, String)>, Error> {
    let mut log = git(root);
    log.args(["log", "--no-merges", "--reverse", "-z", "--format=%H%n%B"])
        .arg(format!("refs/tags/{tag}..HEAD"))
        .arg("--");
    let listed = repo::output("git log", &mut log).map_err(Error::Git)?;
    Ok(listed
        .split('\0')
        .map(|record| record.trim_start_matches('\n'))
        .filter(|record| !record.is_empty())
        .map(|record| {
            let (hash, message) = record.split_once('\n').unwrap_or((record, ""));
            (hash.to_owned(), message.to_owned())
        })
        .collect())
}

/// Sorts `commits`, each a hash and a message, into the entries of the notes, the ones left out,
/// and the ones that aren't Conventional Commits.
fn sort_commits(commits: Vec<(String, String)>) -> Commits {
    let mut sorted = Commits::default();
    for (hash, message) in commits {
        match commit::sort(&message) {
            Sorted::Entry(section, text) => sorted.entries.push((section, text)),
            Sorted::LeftOut => sorted.left_out += 1,
            Sorted::NotConventional => sorted.unread.push(Unread {
                hash: hash.get(..SHORT_HASH).unwrap_or(&hash).to_owned(),
                summary: message.lines().next().unwrap_or_default().to_owned(),
            }),
        }
    }
    sorted
}

/// The version after `last` for a release with `entries`, as "Versioning" in
/// `docs/05-release.md` says, or `None` when there are no entries.
fn next_version(last: Version, entries: &[(Section, String)]) -> Result<Option<Version>, Error> {
    let has = |section| entries.iter().any(|(of, _)| *of == section);
    let raise = |number: u64| number.checked_add(1).ok_or(Error::TooLarge(last));
    let Version {
        major,
        minor,
        patch,
    } = last;
    let next = match (major, has(Section::Breaking), has(Section::Features)) {
        _ if entries.is_empty() => return Ok(None),
        // A breaking change in 0.x, or a feature from 1.0.0.
        (0, true, _) | (1.., false, true) => Version {
            major,
            minor: raise(minor)?,
            patch: 0,
        },
        (1.., true, _) => Version {
            major: raise(major)?,
            minor: 0,
            patch: 0,
        },
        (_, false, _) => Version {
            major,
            minor,
            patch: raise(patch)?,
        },
    };
    Ok(Some(next))
}

/// The section of `CHANGELOG.md` for `version`: its heading, then a heading of level three for
/// each section with entries, in the order of [`Section::ALL`], each followed by its entries.
fn section(version: Version, entries: &[(Section, String)]) -> String {
    let mut text = format!("## {version}\n");
    for section in Section::ALL {
        let mut listed = entries.iter().filter(|(of, _)| *of == section).peekable();
        if listed.peek().is_none() {
            continue;
        }
        // Writing to a `String` can't fail.
        let _ = write!(text, "\n### {}\n\n", section.heading());
        for (_, entry) in listed {
            let _ = writeln!(text, "- {entry}");
        }
    }
    text
}

/// Whether `changelog` has a section for `version` already, by the rule `release plan` reads it
/// with.
fn has_section(changelog: &str, version: Version) -> bool {
    release_plan::check_section(changelog, &version.to_string()) != Err(SectionProblem::Missing)
}

/// `changelog`, the text of [`CHANGELOG`] or `None` when it doesn't exist, with `section` before
/// its first heading of level two, or at its end when it has none, after a blank line. A missing
/// or blank changelog starts with [`CHANGELOG_START`].
fn with_section(changelog: Option<&str>, section: &str) -> String {
    let text = match changelog {
        Some(text) if !text.trim().is_empty() => text,
        _ => return format!("{CHANGELOG_START}\n{section}"),
    };
    let mut at = text.len();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if is_level_two(line) {
            at = offset;
            break;
        }
        offset += line.len();
    }
    let (before, after) = text.split_at(at);
    let mut out = String::with_capacity(text.len() + section.len() + 3);
    out.push_str(before);
    while !out.is_empty() && !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str(section);
    if !after.is_empty() {
        out.push('\n');
    }
    out.push_str(after);
    out
}

/// Whether `line` is a Markdown heading of level two.
fn is_level_two(line: &str) -> bool {
    let line = line.trim_end_matches(['\n', '\r']);
    line == "##" || line.starts_with("## ") || line.starts_with("##\t")
}

/// Reads `file`, from `root`, or returns `None` when it doesn't exist. It refuses a symbolic link
/// instead of following it.
fn read_text(root: &Path, file: &'static str) -> Result<Option<String>, Error> {
    let path = root.join(file);
    let read_error = |source| Error::Read { file, source };
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(read_error(error)),
        Ok(metadata) if !metadata.is_file() => Err(Error::NotAFile(file)),
        Ok(_) => {
            let bytes = fs::read(&path).map_err(read_error)?;
            String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| Error::NotUtf8(file))
        }
    }
}

/// Writes `text` to `file`, from `root`.
fn write_text(root: &Path, file: &'static str, text: &str) -> Result<(), Error> {
    fs::write(root.join(file), text).map_err(|source| Error::Write { file, source })
}

#[cfg(test)]
mod tests;
