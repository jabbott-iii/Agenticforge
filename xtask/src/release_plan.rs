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

//! `cargo xtask release plan --event <event> --ref <ref>`: decides what a run of the release
//! workflow does, from the event that started the run and its Git ref, as "Plan" in
//! `docs/subsystems/release.md` describes.
//!
//! - A `pull_request`, and a `push` of `refs/heads/main`, get a dry run, which publishes nothing.
//! - A `push` of `refs/tags/v<version>` gets a release, when `<version>` is the `agenticforge`
//!   package's version in the root `Cargo.toml` and `CHANGELOG.md` has one section for it, under
//!   the heading `## <version>`, with text in it.
//! - Anything else is refused, and so is any run while a generated file of the catalog differs
//!   from what `cargo xtask catalog` would write.
//!
//! The plan goes to standard output as two `name=value` lines, `mode` and `version`, and nothing
//! else, so the workflow can append it to `$GITHUB_OUTPUT` whole. Everything meant for people goes
//! to standard error.
//!
//! `release plan` is the first of the `release` commands. `docs/subsystems/xtask.md` lists the
//! others, `build` and `prepare`, and the planned channel commands, each with the task that adds
//! it.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use agenticforge::formats::toml::{self, Document, ValueKind};

use crate::catalog;
use crate::repo;

/// The command's usage.
const USAGE: &str = "usage: cargo xtask release plan --event <event> --ref <ref>";

/// The manifest that holds the `agenticforge` package's version, from the repository root.
const MANIFEST: &str = "Cargo.toml";

/// The changelog that needs a section for each released version, from the repository root.
pub(crate) const CHANGELOG: &str = "CHANGELOG.md";

/// The ref of a push to `main`, which gets a dry run.
const MAIN: &str = "refs/heads/main";

/// The exit code for a command line that `release plan` can't use.
const USAGE_ERROR: u8 = 2;

/// What a run of the release workflow does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Builds and checks everything, and publishes nothing.
    DryRun,
    /// Builds everything again and publishes it.
    Release,
}

impl Mode {
    /// The value of the `mode` output.
    fn as_str(self) -> &'static str {
        match self {
            Mode::DryRun => "dry-run",
            Mode::Release => "release",
        }
    }
}

/// A run's plan: its mode, and the version it builds.
#[derive(Debug, PartialEq, Eq)]
struct Plan {
    mode: Mode,
    version: String,
}

/// What the plan came to: a plan, or every reason the run is refused.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Planned(Plan),
    Refused(Vec<Refusal>),
}

/// Why a run is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Refusal {
    /// An event that the release workflow doesn't run on.
    Event(String),
    /// A push of a branch other than `main`.
    Branch(String),
    /// A push of a ref that is neither a branch nor a tag.
    Ref(String),
    /// A tag other than `v` followed by the version in [`MANIFEST`].
    Tag { tag: String, version: String },
    /// A release with no [`CHANGELOG`].
    NoChangelog { version: String },
    /// A release whose version has no usable section in [`CHANGELOG`].
    Section {
        version: String,
        problem: SectionProblem,
    },
    /// A generated file of the catalog that differs from what `cargo xtask catalog` would write.
    Stale(&'static str),
}

/// What is wrong with a version's section in [`CHANGELOG`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SectionProblem {
    /// No line is the section's heading.
    Missing,
    /// The section has no text before the next heading of level one or two, or the end.
    Empty,
    /// This many lines are the section's heading.
    Repeated(usize),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Event(event) => write!(
                f,
                "the release workflow doesn't run on the event `{event}`: a dry run is for \
                 `pull_request` and for `push` to `{MAIN}`, and a release for `push` of a tag"
            ),
            Refusal::Branch(branch) => write!(
                f,
                "a push to the branch `{branch}` gets no run: a dry run is for a push to `{MAIN}`"
            ),
            Refusal::Ref(git_ref) => write!(
                f,
                "a push of `{git_ref}` gets no run: the ref is neither `refs/heads/<branch>` nor \
                 `refs/tags/<tag>`"
            ),
            Refusal::Tag { tag, version } => write!(
                f,
                "the tag `{tag}` doesn't match the version in {MANIFEST}, {version}: a release of \
                 it needs the tag `v{version}`"
            ),
            Refusal::NoChangelog { version } => write!(
                f,
                "{CHANGELOG} doesn't exist: a release of {version} needs a section `## {version}` \
                 in it"
            ),
            Refusal::Section { version, problem } => match problem {
                SectionProblem::Missing => write!(
                    f,
                    "{CHANGELOG} has no section `## {version}`, which a release of {version} needs"
                ),
                SectionProblem::Empty => write!(
                    f,
                    "the section `## {version}` in {CHANGELOG} is empty: a release needs the notes \
                     it holds"
                ),
                SectionProblem::Repeated(count) => write!(
                    f,
                    "{CHANGELOG} has {count} sections `## {version}`: a release needs exactly one, \
                     for its notes"
                ),
            },
            Refusal::Stale(file) => write!(
                f,
                "{file} differs from what `cargo xtask catalog` would write: run it and commit the \
                 result"
            ),
        }
    }
}

/// Why `release plan` couldn't decide on a plan, or `release build` couldn't read the version.
#[derive(Debug)]
pub(crate) enum Error {
    /// A file couldn't be read.
    Read {
        file: &'static str,
        source: io::Error,
    },
    /// A path that should be a file is something else, such as a symbolic link.
    NotAFile(&'static str),
    /// A file that must exist doesn't.
    Missing(&'static str),
    /// A file isn't UTF-8 text.
    NotUtf8(&'static str),
    /// [`MANIFEST`] isn't TOML that the `formats` module reads.
    Manifest(toml::Error),
    /// [`MANIFEST`] has no string at `package.version`.
    NoVersion,
    /// The version holds a character that SemVer doesn't allow.
    Version(String),
    /// The catalog's generated files couldn't be compared with the catalog.
    Catalog(catalog::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Read { file, .. } => write!(f, "couldn't read {file}"),
            Error::NotAFile(file) => write!(
                f,
                "{file} isn't a file; it may be a symbolic link, which `release plan` never reads"
            ),
            Error::Missing(file) => write!(f, "{file} doesn't exist"),
            Error::NotUtf8(file) => write!(f, "{file} isn't UTF-8 text"),
            Error::Manifest(_) => write!(f, "couldn't read {MANIFEST} as TOML"),
            Error::NoVersion => write!(f, "{MANIFEST} has no `version` string in `[package]`"),
            Error::Version(version) => write!(
                f,
                "the version in {MANIFEST}, {version:?}, holds a character that SemVer doesn't \
                 allow"
            ),
            Error::Catalog(_) => write!(f, "couldn't compare the catalog's generated files"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Read { source, .. } => Some(source),
            Error::Manifest(source) => Some(source),
            Error::Catalog(source) => Some(source),
            Error::NotAFile(_)
            | Error::Missing(_)
            | Error::NotUtf8(_)
            | Error::NoVersion
            | Error::Version(_) => None,
        }
    }
}

/// Lets the tests compare an error with the one they expect, whole. `io::Error` and
/// `catalog::Error` have no `PartialEq`, so two errors are equal when their debug forms are.
#[cfg(test)]
impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

/// Plans the run that the command line `args` describes, writes the plan, and returns the exit
/// code: 0 when the run has a plan, 1 when it is refused or the plan failed, and 2 for a command
/// line it can't use.
pub(crate) fn run(
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    run_in(repo::root(), args, stdout, stderr)
}

/// Runs `release plan` for the repository at `root`.
fn run_in(
    root: &Path,
    mut args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let (event, git_ref) = match parse_args(&mut args) {
        Ok(parsed) => parsed,
        Err(problem) => {
            let _ = writeln!(stderr, "cargo xtask release plan: {problem}\n{USAGE}");
            return USAGE_ERROR;
        }
    };
    match plan(root, &event, &git_ref) {
        Ok(Outcome::Planned(Plan { mode, version })) => {
            let _ = write!(stdout, "mode={}\nversion={version}\n", mode.as_str());
            let _ = match mode {
                Mode::DryRun => writeln!(
                    stderr,
                    "cargo xtask release plan: a dry run of {version}, for `{event}` of `{git_ref}`"
                ),
                Mode::Release => writeln!(
                    stderr,
                    "cargo xtask release plan: a release of {version}, for `{event}` of `{git_ref}`"
                ),
            };
            0
        }
        Ok(Outcome::Refused(refusals)) => {
            for refusal in &refusals {
                let _ = writeln!(stderr, "cargo xtask release plan: {refusal}");
            }
            let _ = writeln!(
                stderr,
                "cargo xtask release plan: refused; problems: {}. The run publishes nothing",
                refusals.len()
            );
            1
        }
        Err(error) => {
            let _ = writeln!(
                stderr,
                "cargo xtask release plan: {}",
                repo::describe(&error)
            );
            1
        }
    }
}

/// Reads the command line: `--event <event>` and `--ref <ref>`, once each, in either order.
///
/// It takes `dyn Iterator`, so that one copy of it is compiled: `llvm-cov` counts each copy of a
/// generic function on its own, and the copy for the real command line's type would show as
/// unrun.
fn parse_args(args: &mut dyn Iterator<Item = OsString>) -> Result<(String, String), String> {
    let (mut event, mut git_ref) = (None, None);
    while let Some(arg) = args.next() {
        let (flag, slot) = match arg.to_str() {
            Some("--event") => ("--event", &mut event),
            Some("--ref") => ("--ref", &mut git_ref),
            _ => return Err(format!("unexpected argument `{}`", arg.display())),
        };
        if slot.is_some() {
            return Err(format!("`{flag}` is given twice"));
        }
        let value = args
            .next()
            .ok_or_else(|| format!("`{flag}` needs a value"))?;
        let value = value.into_string().map_err(|value| {
            format!("the value of `{flag}`, `{}`, isn't UTF-8", value.display())
        })?;
        *slot = Some(value);
    }
    match (event, git_ref) {
        (Some(event), Some(git_ref)) => Ok((event, git_ref)),
        (None, _) => Err("`--event <event>` is missing".to_owned()),
        (Some(_), None) => Err("`--ref <ref>` is missing".to_owned()),
    }
}

/// What the event and the ref ask for, before the files are checked.
#[derive(Debug, PartialEq, Eq)]
enum Trigger<'a> {
    DryRun,
    /// A release of this tag, the ref without `refs/tags/`.
    Tag(&'a str),
}

/// Reads `event`, a GitHub Actions event name, and `git_ref`, the fully formed ref that GitHub
/// gives the run, such as `refs/tags/v0.1.0` (GHA-USES in `docs/specs.md`). A pull request's ref
/// doesn't matter, since its run publishes nothing.
fn trigger<'a>(event: &str, git_ref: &'a str) -> Result<Trigger<'a>, Refusal> {
    match event {
        "pull_request" => Ok(Trigger::DryRun),
        "push" if git_ref == MAIN => Ok(Trigger::DryRun),
        "push" => {
            if let Some(tag) = git_ref.strip_prefix("refs/tags/") {
                Ok(Trigger::Tag(tag))
            } else if let Some(branch) = git_ref.strip_prefix("refs/heads/") {
                Err(Refusal::Branch(branch.to_owned()))
            } else {
                Err(Refusal::Ref(git_ref.to_owned()))
            }
        }
        _ => Err(Refusal::Event(event.to_owned())),
    }
}

/// Plans the run for `event` and `git_ref` in the repository at `root`, collecting every reason
/// to refuse it.
fn plan(root: &Path, event: &str, git_ref: &str) -> Result<Outcome, Error> {
    let version = read_version(root)?;
    let mut refusals = Vec::new();
    let mode = match trigger(event, git_ref) {
        Ok(Trigger::DryRun) => Some(Mode::DryRun),
        Ok(Trigger::Tag(tag)) => {
            if tag != format!("v{version}") {
                refusals.push(Refusal::Tag {
                    tag: tag.to_owned(),
                    version: version.clone(),
                });
            }
            match read_text(root, CHANGELOG)? {
                None => refusals.push(Refusal::NoChangelog {
                    version: version.clone(),
                }),
                Some(changelog) => {
                    if let Err(problem) = check_section(&changelog, &version) {
                        refusals.push(Refusal::Section {
                            version: version.clone(),
                            problem,
                        });
                    }
                }
            }
            Some(Mode::Release)
        }
        Err(refusal) => {
            refusals.push(refusal);
            None
        }
    };
    let stale = catalog::stale(root).map_err(Error::Catalog)?;
    refusals.extend(stale.into_iter().map(Refusal::Stale));
    Ok(match mode {
        Some(mode) if refusals.is_empty() => Outcome::Planned(Plan { mode, version }),
        _ => Outcome::Refused(refusals),
    })
}

/// Reads the `agenticforge` package's version from [`MANIFEST`] under `root`.
///
/// Cargo already requires a SemVer version, so this only checks that every character is one
/// SemVer allows: ASCII letters, digits, `.`, `-`, and `+`. That keeps the `version` output on one
/// line, so no text in the manifest can add an output of its own.
pub(crate) fn read_version(root: &Path) -> Result<String, Error> {
    let text = read_text(root, MANIFEST)?.ok_or(Error::Missing(MANIFEST))?;
    let manifest = Document::parse(text.as_bytes()).map_err(Error::Manifest)?;
    let Some(ValueKind::String(version)) = manifest
        .get(&["package", "version"])
        .map(|value| &value.kind)
    else {
        return Err(Error::NoVersion);
    };
    let semver = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+');
    if version.is_empty() || !version.bytes().all(semver) {
        return Err(Error::Version(version.clone()));
    }
    Ok(version.clone())
}

/// Checks that `changelog`, the text of [`CHANGELOG`], has exactly one section for `version`, as
/// [`section`] reads it. `release prepare` reads the heading by the same rule.
pub(crate) fn check_section(changelog: &str, version: &str) -> Result<(), SectionProblem> {
    section(changelog, version).map(|_| ())
}

/// Returns the lines of `version`'s one section in `changelog`, the text of [`CHANGELOG`], without
/// its heading and without the blank lines that open and close it. The section is a line
/// `## <version>`, with nothing after it but spaces, then every line before the next heading of
/// level one or two, or the end, and needs at least one line with text. A heading of level three
/// or more, such as `### Fixes`, is part of the section. `release notes` prints what it returns.
pub(crate) fn section<'a>(
    changelog: &'a str,
    version: &str,
) -> Result<Vec<&'a str>, SectionProblem> {
    let heading = format!("## {version}");
    let lines: Vec<&str> = changelog.lines().collect();
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim_end() == heading)
        .map(|(at, _)| at)
        .collect();
    match starts.as_slice() {
        [] => Err(SectionProblem::Missing),
        [start] => {
            let body: Vec<&str> = lines
                .iter()
                .skip(start + 1)
                .take_while(|line| !ends_section(line))
                .copied()
                .collect();
            let blank = |line: &str| line.trim().is_empty();
            let mut text = body.as_slice();
            while let [first, rest @ ..] = text
                && blank(first)
            {
                text = rest;
            }
            while let [rest @ .., last] = text
                && blank(last)
            {
                text = rest;
            }
            if text.is_empty() {
                Err(SectionProblem::Empty)
            } else {
                Ok(text.to_vec())
            }
        }
        many => Err(SectionProblem::Repeated(many.len())),
    }
}

/// Whether `line` is a Markdown heading of level one or two, which ends a version's section.
fn ends_section(line: &str) -> bool {
    let hashes = line.bytes().take_while(|&byte| byte == b'#').count();
    let rest = line.get(hashes..).unwrap_or_default();
    (1..=2).contains(&hashes) && (rest.is_empty() || rest.starts_with([' ', '\t']))
}

/// Reads `file`, from `root`, or returns `None` when it doesn't exist. It refuses a symbolic link
/// instead of following it.
pub(crate) fn read_text(root: &Path, file: &'static str) -> Result<Option<String>, Error> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::TempDir;

    /// The fixture's manifest, at version 0.2.0.
    const MANIFEST_TEXT: &str = "[package]\nname = \"agenticforge\"\nversion = \"0.2.0\"\n";

    /// A changelog with a section for 0.2.0 and one for 0.1.0.
    const CHANGELOG_TEXT: &str = "# Changelog\n\n## 0.2.0\n\n### Features\n\n- `release plan`.\n\n\
                                  ## 0.1.0\n\n- The first version.\n";

    /// A repository root with a manifest, a changelog, and a catalog whose generated files match
    /// it, in a temporary folder of the test's own.
    struct Fixture {
        dir: TempDir,
    }

    impl Fixture {
        fn new(test: &str) -> Fixture {
            let fixture = Fixture {
                dir: TempDir::new(&format!("release-plan-{test}")),
            };
            fixture.write(MANIFEST, MANIFEST_TEXT);
            fixture.write(CHANGELOG, CHANGELOG_TEXT);
            fixture.write(
                "catalog/doctrina/SOURCE",
                "https://github.com/jabbott-iii/Doctrina 0123456789abcdef0123456789abcdef01234567\n",
            );
            fixture.write("catalog/doctrina/LICENSE", "MIT License\n");
            fixture.write("catalog/doctrina/README.md", "# Doctrina\n");
            fixture.write(
                "catalog/doctrina/rules/writing.md",
                "# Writing\n\nWrite plainly.\n",
            );
            let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
            let code =
                catalog::run_in(fixture.root(), std::iter::empty(), &mut stdout, &mut stderr);
            assert_eq!(code, 0, "{}", String::from_utf8_lossy(&stderr));
            fixture
        }

        fn root(&self) -> &Path {
            &self.dir.0
        }

        fn write(&self, file: &str, text: impl AsRef<[u8]>) {
            self.dir.write(file, text);
        }

        fn plan(&self, event: &str, git_ref: &str) -> Result<Outcome, Error> {
            plan(self.root(), event, git_ref)
        }

        /// Runs the command line `args` on the fixture, and returns the exit code and what was
        /// written to standard output and standard error.
        fn run(&self, args: &[&str]) -> (u8, String, String) {
            let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
            let code = run_in(
                self.root(),
                args.iter().map(OsString::from),
                &mut stdout,
                &mut stderr,
            );
            (
                code,
                String::from_utf8(stdout).unwrap(),
                String::from_utf8(stderr).unwrap(),
            )
        }
    }

    fn planned(mode: Mode, version: &str) -> Outcome {
        Outcome::Planned(Plan {
            mode,
            version: version.to_owned(),
        })
    }

    fn section(version: &str, problem: SectionProblem) -> Refusal {
        Refusal::Section {
            version: version.to_owned(),
            problem,
        }
    }

    #[test]
    fn plans_a_dry_run_for_a_pull_request_and_writes_only_the_outputs() {
        let fixture = Fixture::new("pull-request");
        assert_eq!(
            fixture.run(&["--event", "pull_request", "--ref", "refs/pull/12/merge"]),
            (
                0,
                "mode=dry-run\nversion=0.2.0\n".to_owned(),
                "cargo xtask release plan: a dry run of 0.2.0, for `pull_request` of \
                 `refs/pull/12/merge`\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn plans_a_dry_run_for_a_push_to_main() {
        let fixture = Fixture::new("main");
        assert_eq!(
            fixture.run(&["--ref", MAIN, "--event", "push"]),
            (
                0,
                "mode=dry-run\nversion=0.2.0\n".to_owned(),
                "cargo xtask release plan: a dry run of 0.2.0, for `push` of `refs/heads/main`\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn plans_a_release_for_a_tag_that_matches_the_version_and_the_changelog() {
        let fixture = Fixture::new("release");
        assert_eq!(
            fixture.run(&["--event", "push", "--ref", "refs/tags/v0.2.0"]),
            (
                0,
                "mode=release\nversion=0.2.0\n".to_owned(),
                "cargo xtask release plan: a release of 0.2.0, for `push` of `refs/tags/v0.2.0`\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn plans_a_release_of_a_pre_release_version() {
        let fixture = Fixture::new("pre-release");
        fixture.write(
            MANIFEST,
            "[package]\nname = \"agenticforge\"\nversion = \"0.2.0-rc.1+build.5\"\n",
        );
        fixture.write(CHANGELOG, "## 0.2.0-rc.1+build.5\n\n- A candidate.\n");
        assert_eq!(
            fixture.plan("push", "refs/tags/v0.2.0-rc.1+build.5"),
            Ok(planned(Mode::Release, "0.2.0-rc.1+build.5"))
        );
    }

    #[test]
    fn refuses_an_event_the_release_workflow_does_not_run_on() {
        let fixture = Fixture::new("event");
        for event in [
            "workflow_dispatch",
            "pull_request_target",
            "schedule",
            "release",
            "Push",
            "",
        ] {
            assert_eq!(
                fixture.plan(event, "refs/tags/v0.2.0"),
                Ok(Outcome::Refused(vec![Refusal::Event(event.to_owned())])),
                "{event}"
            );
        }
    }

    #[test]
    fn refuses_a_push_to_a_branch_other_than_main() {
        let fixture = Fixture::new("branch");
        for branch in ["develop", "main/next", "mainline", ""] {
            assert_eq!(
                fixture.plan("push", &format!("refs/heads/{branch}")),
                Ok(Outcome::Refused(vec![Refusal::Branch(branch.to_owned())])),
                "{branch}"
            );
        }
    }

    #[test]
    fn refuses_a_push_of_a_ref_that_is_neither_a_branch_nor_a_tag() {
        let fixture = Fixture::new("ref");
        for git_ref in ["refs/pull/12/merge", "main", "v0.2.0", "refs/tags", ""] {
            assert_eq!(
                fixture.plan("push", git_ref),
                Ok(Outcome::Refused(vec![Refusal::Ref(git_ref.to_owned())])),
                "{git_ref}"
            );
        }
    }

    #[test]
    fn refuses_a_tag_that_does_not_match_the_version() {
        let fixture = Fixture::new("tag");
        for tag in [
            "v0.1.0",
            "0.2.0",
            "v0.2.0.1",
            "v0.2.0-rc.1",
            "V0.2.0",
            "v",
            "",
        ] {
            assert_eq!(
                fixture.plan("push", &format!("refs/tags/{tag}")),
                Ok(Outcome::Refused(vec![Refusal::Tag {
                    tag: tag.to_owned(),
                    version: "0.2.0".to_owned()
                }])),
                "{tag}"
            );
        }
    }

    #[test]
    fn refuses_a_release_without_a_changelog() {
        let fixture = Fixture::new("no-changelog");
        fs::remove_file(fixture.root().join(CHANGELOG)).unwrap();
        assert_eq!(
            fixture.plan("push", "refs/tags/v0.2.0"),
            Ok(Outcome::Refused(vec![Refusal::NoChangelog {
                version: "0.2.0".to_owned()
            }]))
        );
        assert_eq!(
            fixture.plan("push", MAIN),
            Ok(planned(Mode::DryRun, "0.2.0")),
            "a dry run doesn't read the changelog"
        );
    }

    #[test]
    fn refuses_a_release_whose_changelog_has_no_usable_section() {
        let fixture = Fixture::new("section");
        let cases = [
            ("## 0.1.0\n\n- Old.\n", SectionProblem::Missing),
            ("## 0.2.0-rc.1\n\n- A candidate.\n", SectionProblem::Missing),
            ("### 0.2.0\n\n- Too deep.\n", SectionProblem::Missing),
            ("## v0.2.0\n\n- With a v.\n", SectionProblem::Missing),
            (
                "## 0.2.0 (2026-12-10)\n\n- Dated.\n",
                SectionProblem::Missing,
            ),
            ("", SectionProblem::Missing),
            ("## 0.2.0\n", SectionProblem::Empty),
            (
                "## 0.2.0\n\n \t\n## 0.1.0\n\n- Old.\n",
                SectionProblem::Empty,
            ),
            (
                "## 0.2.0\n\n# Next\n\n- Not in it.\n",
                SectionProblem::Empty,
            ),
            ("## 0.2.0\n##\n- Not in it.\n", SectionProblem::Empty),
            (
                "## 0.2.0\n\n- One.\n\n## 0.2.0\n\n- Two.\n",
                SectionProblem::Repeated(2),
            ),
        ];
        for (changelog, problem) in cases {
            fixture.write(CHANGELOG, changelog);
            assert_eq!(
                fixture.plan("push", "refs/tags/v0.2.0"),
                Ok(Outcome::Refused(vec![section("0.2.0", problem)])),
                "{changelog:?}"
            );
        }
    }

    #[test]
    fn finds_a_section_in_the_forms_markdown_allows() {
        let cases = [
            "## 0.2.0\n- One.\n",
            "## 0.2.0  \r\n\r\n- Windows line endings.\r\n",
            "## 0.2.0\n\n### Fixes\n",
            "## 0.2.0\n\n#### Fixes\n\n- One.\n## 0.1.0\n",
            "## 0.2.0\n\n#hashtag\n",
            "Intro.\n## 0.2.0\n\nLast line with no newline",
        ];
        for changelog in cases {
            assert_eq!(check_section(changelog, "0.2.0"), Ok(()), "{changelog:?}");
        }
    }

    #[test]
    fn returns_a_section_s_lines_without_its_heading_or_the_blank_lines_around_them() {
        // `section` alone names this module's helper that builds a refusal.
        let changelog = "# Changelog\n\n## 0.2.0\n\n \t\n### Features\n\n- One.\n  \n\
                         - Two.\n\n\n## 0.1.0\n\n- Old.\n";
        assert_eq!(
            super::section(changelog, "0.2.0"),
            Ok(vec!["### Features", "", "- One.", "  ", "- Two."])
        );
        assert_eq!(
            super::section("## 0.2.0\n- Only.", "0.2.0"),
            Ok(vec!["- Only."])
        );
        assert_eq!(
            super::section("## 0.2.0\n\n\n", "0.2.0"),
            Err(SectionProblem::Empty)
        );
    }

    #[test]
    fn ends_a_section_at_a_heading_of_level_one_or_two() {
        for line in ["#", "##", "# Title", "## 0.1.0", "##\tTab"] {
            assert!(ends_section(line), "{line:?}");
        }
        for line in [
            "",
            "###",
            "### Fixes",
            "#hashtag",
            " ## Indented",
            "- ## item",
        ] {
            assert!(!ends_section(line), "{line:?}");
        }
    }

    #[test]
    fn refuses_a_stale_catalog_in_every_mode() {
        let fixture = Fixture::new("stale");
        fixture.write("catalog/doctrina/rules/rust.md", "# Rust\n\nWrite Rust.\n");
        for git_ref in ["refs/pull/3/merge", MAIN] {
            let event = if git_ref == MAIN {
                "push"
            } else {
                "pull_request"
            };
            assert_eq!(
                fixture.plan(event, git_ref),
                Ok(Outcome::Refused(vec![
                    Refusal::Stale("catalog/numbers.txt"),
                    Refusal::Stale("src/catalog/index.rs"),
                ])),
                "{git_ref}"
            );
        }
        assert_eq!(
            fixture.plan("push", "refs/tags/v0.2.0"),
            Ok(Outcome::Refused(vec![
                Refusal::Stale("catalog/numbers.txt"),
                Refusal::Stale("src/catalog/index.rs"),
            ]))
        );
    }

    #[test]
    fn reports_every_reason_to_refuse_at_once_and_writes_no_output() {
        let fixture = Fixture::new("every-reason");
        fixture.write(CHANGELOG, "## 0.1.0\n\n- Old.\n");
        fs::remove_file(fixture.root().join("src/modules.rs")).unwrap();
        assert_eq!(
            fixture.run(&["--event", "push", "--ref", "refs/tags/v0.1.0"]),
            (
                1,
                String::new(),
                "cargo xtask release plan: the tag `v0.1.0` doesn't match the version in \
                 Cargo.toml, 0.2.0: a release of it needs the tag `v0.2.0`\n\
                 cargo xtask release plan: CHANGELOG.md has no section `## 0.2.0`, which a \
                 release of 0.2.0 needs\n\
                 cargo xtask release plan: src/modules.rs differs from what `cargo xtask catalog` \
                 would write: run it and commit the result\n\
                 cargo xtask release plan: refused; problems: 3. The run publishes nothing\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn describes_each_reason_to_refuse() {
        let version = || "0.2.0".to_owned();
        let cases = [
            (
                Refusal::Event("schedule".to_owned()),
                "the release workflow doesn't run on the event `schedule`: a dry run is for \
                 `pull_request` and for `push` to `refs/heads/main`, and a release for `push` of \
                 a tag",
            ),
            (
                Refusal::Branch("develop".to_owned()),
                "a push to the branch `develop` gets no run: a dry run is for a push to \
                 `refs/heads/main`",
            ),
            (
                Refusal::Ref("refs/pull/1/merge".to_owned()),
                "a push of `refs/pull/1/merge` gets no run: the ref is neither \
                 `refs/heads/<branch>` nor `refs/tags/<tag>`",
            ),
            (
                Refusal::NoChangelog { version: version() },
                "CHANGELOG.md doesn't exist: a release of 0.2.0 needs a section `## 0.2.0` in it",
            ),
            (
                section("0.2.0", SectionProblem::Empty),
                "the section `## 0.2.0` in CHANGELOG.md is empty: a release needs the notes it \
                 holds",
            ),
            (
                section("0.2.0", SectionProblem::Repeated(3)),
                "CHANGELOG.md has 3 sections `## 0.2.0`: a release needs exactly one, for its \
                 notes",
            ),
        ];
        for (refusal, message) in cases {
            assert_eq!(refusal.to_string(), message);
        }
    }

    #[test]
    fn refuses_a_manifest_it_cannot_use() {
        let fixture = Fixture::new("manifest");
        let cases = [
            ("[package]\nname = \"agenticforge\"\n", Error::NoVersion),
            ("[package]\nversion.workspace = true\n", Error::NoVersion),
            ("[package]\nversion = 1\n", Error::NoVersion),
            ("version = \"0.2.0\"\n", Error::NoVersion),
            (
                "[package]\nversion = \"0.2.0\\nmode=release\"\n",
                Error::Version("0.2.0\nmode=release".to_owned()),
            ),
            (
                "[package]\nversion = \"0.2.0 \"\n",
                Error::Version("0.2.0 ".to_owned()),
            ),
            ("[package]\nversion = \"\"\n", Error::Version(String::new())),
        ];
        for (manifest, error) in cases {
            fixture.write(MANIFEST, manifest);
            assert_eq!(fixture.plan("push", MAIN), Err(error), "{manifest:?}");
        }
        fixture.write(MANIFEST, "[package\n");
        let error = fixture.plan("push", MAIN).unwrap_err();
        assert!(
            matches!(&error, Error::Manifest(toml::Error::Malformed { at, .. })
                if at.line == 1),
            "{error:?}"
        );
        fs::remove_file(fixture.root().join(MANIFEST)).unwrap();
        assert_eq!(
            fixture.plan("push", MAIN),
            Err(Error::Missing("Cargo.toml"))
        );
    }

    #[test]
    fn refuses_a_file_that_is_not_utf8_or_not_a_file() {
        let fixture = Fixture::new("not-text");
        fixture.write(CHANGELOG, b"## 0.2.0\n\n- \xFF\n");
        assert_eq!(
            fixture.plan("push", "refs/tags/v0.2.0"),
            Err(Error::NotUtf8("CHANGELOG.md"))
        );
        fs::remove_file(fixture.root().join(CHANGELOG)).unwrap();
        fs::create_dir(fixture.root().join(CHANGELOG)).unwrap();
        assert_eq!(
            fixture.plan("push", "refs/tags/v0.2.0"),
            Err(Error::NotAFile("CHANGELOG.md"))
        );
        fixture.write(MANIFEST, b"[package]\nversion = \"0.2.0\" # \xFF\n");
        assert_eq!(
            fixture.plan("push", MAIN),
            Err(Error::NotUtf8("Cargo.toml"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_symbolic_link_instead_of_following_it() {
        let fixture = Fixture::new("link");
        let outside = fixture.root().join("outside.md");
        fs::write(&outside, CHANGELOG_TEXT).unwrap();
        fs::remove_file(fixture.root().join(CHANGELOG)).unwrap();
        std::os::unix::fs::symlink(&outside, fixture.root().join(CHANGELOG)).unwrap();
        assert_eq!(
            fixture.plan("push", "refs/tags/v0.2.0"),
            Err(Error::NotAFile("CHANGELOG.md"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_manifest_it_cannot_reach() {
        let fixture = Fixture::new("unreachable");
        let file = fixture.root().join("a-file");
        fs::write(&file, "").unwrap();
        let error = plan(&file, "push", MAIN).unwrap_err();
        assert!(
            matches!(&error, Error::Read { file: "Cargo.toml", source }
                if source.kind() == io::ErrorKind::NotADirectory),
            "{error:?}"
        );
    }

    #[test]
    fn reports_a_catalog_it_cannot_compare() {
        let fixture = Fixture::new("catalog");
        fs::remove_file(fixture.root().join("catalog/doctrina/SOURCE")).unwrap();
        let (code, stdout, stderr) = fixture.run(&["--event", "push", "--ref", MAIN]);
        assert_eq!(
            (code, stdout, stderr),
            (
                1,
                String::new(),
                "cargo xtask release plan: couldn't compare the catalog's generated files: the \
                 catalog has no catalog/doctrina/SOURCE; run `cargo xtask sync-doctrina` to copy \
                 Doctrina\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn describes_each_error_with_its_cause() {
        let cases = [
            (
                Error::Read {
                    file: "Cargo.toml",
                    source: io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
                },
                "couldn't read Cargo.toml: denied",
                true,
            ),
            (
                Error::NotAFile("CHANGELOG.md"),
                "CHANGELOG.md isn't a file; it may be a symbolic link, which `release plan` never \
                 reads",
                false,
            ),
            (
                Error::Missing("Cargo.toml"),
                "Cargo.toml doesn't exist",
                false,
            ),
            (
                Error::NotUtf8("CHANGELOG.md"),
                "CHANGELOG.md isn't UTF-8 text",
                false,
            ),
            (
                Error::Manifest(toml::Error::TooLarge { length: 9 }),
                &format!(
                    "couldn't read Cargo.toml as TOML: {}",
                    toml::Error::TooLarge { length: 9 }
                ),
                true,
            ),
            (
                Error::NoVersion,
                "Cargo.toml has no `version` string in `[package]`",
                false,
            ),
            (
                Error::Version("0.2.0\n".to_owned()),
                "the version in Cargo.toml, \"0.2.0\\n\", holds a character that SemVer doesn't \
                 allow",
                false,
            ),
        ];
        for (error, message, has_source) in cases {
            assert_eq!(repo::describe(&error), message);
            assert_eq!(std::error::Error::source(&error).is_some(), has_source);
        }
    }

    #[test]
    fn rejects_a_command_line_it_cannot_use() {
        let fixture = Fixture::new("usage");
        let cases: [(&[&str], &str); 7] = [
            (&[], "`--event <event>` is missing"),
            (&["--ref", MAIN], "`--event <event>` is missing"),
            (&["--event", "push"], "`--ref <ref>` is missing"),
            (
                &["--event", "push", "--event", "push", "--ref", MAIN],
                "`--event` is given twice",
            ),
            (&["--event", "push", "--ref"], "`--ref` needs a value"),
            (
                &["--event", "push", "--ref", MAIN, "--check"],
                "unexpected argument `--check`",
            ),
            (&["--event=push"], "unexpected argument `--event=push`"),
        ];
        for (args, problem) in cases {
            assert_eq!(
                fixture.run(args),
                (
                    2,
                    String::new(),
                    format!("cargo xtask release plan: {problem}\n{USAGE}\n")
                ),
                "{args:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn names_a_value_that_is_not_utf8_without_panicking() {
        use std::os::unix::ffi::OsStringExt;

        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let args = vec![
            OsString::from("--event"),
            OsString::from_vec(vec![b'p', 0xFF]),
        ];
        let code = run_in(
            Path::new("/nonexistent"),
            args.into_iter(),
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(
            (code, stdout, String::from_utf8(stderr).unwrap()),
            (
                2,
                Vec::new(),
                format!(
                    "cargo xtask release plan: the value of `--event`, `p\u{FFFD}`, isn't UTF-8\n\
                     {USAGE}\n"
                )
            )
        );
    }

    #[test]
    fn plans_this_repository_s_pull_requests() {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let args = ["--event", "pull_request", "--ref", "refs/pull/1/merge"];
        let code = run(args.iter().map(OsString::from), &mut stdout, &mut stderr);
        let stdout = String::from_utf8(stdout).unwrap();
        assert_eq!(code, 0, "{}", String::from_utf8_lossy(&stderr));
        assert_eq!(
            stdout,
            format!(
                "mode=dry-run\nversion={}\n",
                read_version(repo::root()).unwrap()
            )
        );
    }
}
