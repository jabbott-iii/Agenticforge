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

//! `cargo xtask deps`: checks everything the repository builds with against
//! `.claude/rules/dependencies.md`, as "`deps`" in `docs/subsystems/xtask.md` describes.
//!
//! It runs four checks, and reports every problem it finds before it fails:
//!
//! - [`packages`]: every package in `cargo metadata` is a workspace member or a first-party crate.
//! - [`actions`]: every `uses:` in `.github/workflows/` names a local workflow, or an action of
//!   the `actions` or `github` organizations or `rust-lang/crates-io-auth-action`, pinned to a
//!   full commit hash. The pins are recorded in the `uses:` lines themselves.
//! - [`images`]: every `FROM` line in a Dockerfile is `FROM scratch`.
//! - `.gitmodules` doesn't exist, because a Git submodule is a dependency too.
//!
//! It reads the files that Git tracks, and the files it doesn't track that `.gitignore` doesn't
//! exclude, so a new file fails the check before it is committed.

mod actions;
mod images;
mod packages;

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, ExitStatus};

use crate::json;

/// Where a problem is: a file, relative to the repository root, and a line in it, from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Location {
    pub(crate) file: String,
    pub(crate) line: usize,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// Something that `.claude/rules/dependencies.md` doesn't allow, or that `deps` can't read and so
/// can't show is allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Problem {
    /// A package that is neither a workspace member nor a crate on the first-party list.
    ThirdPartyPackage {
        name: String,
        version: String,
        /// The package's `source` in `cargo metadata`; `None` for a local path.
        source: Option<String>,
    },
    /// An action outside the `actions` and `github` organizations and
    /// `rust-lang/crates-io-auth-action`, including a container image (`docker://…`).
    ThirdPartyAction { location: Location, action: String },
    /// An allowed action pinned to a tag or a branch, or to nothing, instead of a commit hash.
    UnpinnedAction { location: Location, action: String },
    /// A local action (`./…` or `$/…`) that isn't a reusable workflow in `.github/workflows/`.
    /// `deps` doesn't read a local action's own `uses:` lines.
    LocalAction { location: Location, action: String },
    /// A `uses:` written in a form that `deps` can't read.
    UnreadableUses(Location),
    /// A `FROM` line with a base image other than `scratch`.
    BaseImage { location: Location, image: String },
    /// A `FROM` line that `deps` can't read.
    UnreadableFrom(Location),
    /// `.gitmodules` exists.
    Submodules,
    /// A workflow or a Dockerfile that is a symbolic link, which `deps` doesn't follow.
    SymbolicLink(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problem::ThirdPartyPackage {
                name,
                version,
                source,
            } => {
                let source = source.as_deref().unwrap_or("a local path");
                write!(
                    f,
                    "package `{name}` {version}, from {source}, is neither a workspace member nor \
                     a crate on the first-party list in xtask/src/deps/packages.rs"
                )
            }
            Problem::ThirdPartyAction { location, action } => write!(
                f,
                "{location}: `{action}` is not an action of the `actions` or `github` \
                 organizations or `rust-lang/crates-io-auth-action`"
            ),
            Problem::UnpinnedAction { location, action } => write!(
                f,
                "{location}: `{action}` is not pinned to a full 40-character commit hash"
            ),
            Problem::LocalAction { location, action } => write!(
                f,
                "{location}: `{action}` is a local action, whose own `uses:` lines deps doesn't \
                 read; only local reusable workflows in .github/workflows/ are allowed"
            ),
            Problem::UnreadableUses(location) => write!(
                f,
                "{location}: deps can't read this `uses:`; write it on one line as \
                 `uses: <owner>/<repo>@<commit hash>`, with an optional `# <version>` comment"
            ),
            Problem::BaseImage { location, image } => write!(
                f,
                "{location}: `FROM {image}` uses a base image; only `FROM scratch` is allowed"
            ),
            Problem::UnreadableFrom(location) => write!(
                f,
                "{location}: deps can't read this `FROM` line; write it on one line as \
                 `FROM scratch` or `FROM scratch AS <name>`"
            ),
            Problem::Submodules => write!(
                f,
                ".gitmodules exists, and a Git submodule is a dependency that \
                 dependencies.md doesn't allow"
            ),
            Problem::SymbolicLink(file) => write!(
                f,
                "{file} is a symbolic link, which deps doesn't follow; replace it with the file"
            ),
        }
    }
}

/// What a run of `deps` checked, and every problem it found.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Report {
    /// The packages in `cargo metadata`, workspace members included.
    pub(crate) packages: usize,
    /// The `uses:` lines that `deps` could read.
    pub(crate) actions: usize,
    /// The `FROM` lines.
    pub(crate) images: usize,
    pub(crate) problems: Vec<Problem>,
}

/// Why `deps` couldn't finish its checks.
#[derive(Debug)]
pub(crate) enum Error {
    /// A command couldn't start.
    Spawn {
        command: &'static str,
        source: io::Error,
    },
    /// A command exited with an error.
    Failed {
        command: &'static str,
        status: ExitStatus,
        stderr: String,
    },
    /// A command printed text that isn't UTF-8.
    NotUtf8 { command: &'static str },
    /// The output of `cargo metadata` isn't valid JSON.
    Json(json::Error),
    /// The output of `cargo metadata` lacks a field that `deps` reads, or has it with another type.
    MetadataShape(&'static str),
    /// A file couldn't be read.
    Read { file: String, source: io::Error },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Spawn { command, .. } => write!(f, "couldn't run `{command}`"),
            Error::Failed {
                command,
                status,
                stderr,
            } => write!(f, "`{command}` failed ({status}): {stderr}"),
            Error::NotUtf8 { command } => write!(f, "`{command}` printed text that isn't UTF-8"),
            Error::Json(_) => write!(f, "couldn't read the output of `cargo metadata`"),
            Error::MetadataShape(field) => write!(
                f,
                "the output of `cargo metadata` has no `{field}` of the expected type"
            ),
            Error::Read { file, .. } => write!(f, "couldn't read {file}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Spawn { source, .. } | Error::Read { source, .. } => Some(source),
            Error::Json(source) => Some(source),
            Error::Failed { .. } | Error::NotUtf8 { .. } | Error::MetadataShape(_) => None,
        }
    }
}

impl From<json::Error> for Error {
    fn from(error: json::Error) -> Self {
        Error::Json(error)
    }
}

/// Runs every check on this repository, writes the result, and returns the exit code: 0 when
/// nothing is wrong, and 1 when there is a problem or a check couldn't run.
pub(crate) fn run(stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    // `xtask` is a folder of the repository root, so this is the root wherever cargo runs from.
    let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
    finish(check_repository(root), stdout, stderr)
}

/// Writes the outcome of a run, and returns its exit code.
fn finish(result: Result<Report, Error>, stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    match result {
        Ok(report) if report.problems.is_empty() => {
            let _ = writeln!(
                stdout,
                "cargo xtask deps: passed; checked packages: {}, actions: {}, base images: {}",
                report.packages, report.actions, report.images
            );
            0
        }
        Ok(report) => {
            for problem in &report.problems {
                let _ = writeln!(stderr, "cargo xtask deps: {problem}");
            }
            let _ = writeln!(
                stderr,
                "cargo xtask deps: failed; problems: {}. .claude/rules/dependencies.md says what \
                 is allowed",
                report.problems.len()
            );
            1
        }
        Err(error) => {
            let mut message = error.to_string();
            let mut source = std::error::Error::source(&error);
            while let Some(cause) = source {
                message.push_str(": ");
                message.push_str(&cause.to_string());
                source = cause.source();
            }
            let _ = writeln!(stderr, "cargo xtask deps: {message}");
            1
        }
    }
}

/// Runs every check on the repository at `root`.
fn check_repository(root: &Path) -> Result<Report, Error> {
    let mut report = Report::default();

    // Cargo sets `CARGO` for the programs it runs, so `deps` asks the same Cargo for the tree.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut metadata = Command::new(cargo);
    metadata
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"));
    let metadata = json::parse(&output("cargo metadata", &mut metadata)?)?;
    packages::check(&metadata, packages::FIRST_PARTY_CRATES, &mut report)?;

    let mut list = Command::new("git");
    list.arg("-C").arg(root).args([
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ]);
    let files = output("git ls-files", &mut list)?;
    let files: Vec<&str> = files.split('\0').filter(|file| !file.is_empty()).collect();
    check_files(root, &files, &mut report)?;
    Ok(report)
}

/// Runs `command` and returns what it printed on standard output.
fn output(name: &'static str, command: &mut Command) -> Result<String, Error> {
    let output = command.output().map_err(|source| Error::Spawn {
        command: name,
        source,
    })?;
    if !output.status.success() {
        return Err(Error::Failed {
            command: name,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr)
                .trim_end()
                .to_owned(),
        });
    }
    String::from_utf8(output.stdout).map_err(|_| Error::NotUtf8 { command: name })
}

/// Checks the workflows and Dockerfiles among `files`, paths relative to `root` with `/` between
/// folders, and checks that `root` has no `.gitmodules`.
fn check_files(root: &Path, files: &[&str], report: &mut Report) -> Result<(), Error> {
    for &file in files {
        let check: fn(&str, &str, &mut Report) = if actions::is_workflow(file) {
            actions::check_workflow
        } else if images::is_dockerfile(file) {
            images::check_dockerfile
        } else {
            continue;
        };
        if let Some(text) = read(root, file, report)? {
            check(file, &text, report);
        }
    }
    match fs::symlink_metadata(root.join(".gitmodules")) {
        Ok(_) => report.problems.push(Problem::Submodules),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(source) => {
            return Err(Error::Read {
                file: ".gitmodules".to_owned(),
                source,
            });
        }
    }
    Ok(())
}

/// Reads `file`, or returns `None` when there is nothing to check: the file was deleted but Git
/// still tracks it, it isn't a regular file, or it is a symbolic link, which is a problem.
fn read(root: &Path, file: &str, report: &mut Report) -> Result<Option<String>, Error> {
    let path = root.join(file);
    let read_error = |source| Error::Read {
        file: file.to_owned(),
        source,
    };
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(read_error(source)),
    };
    if metadata.file_type().is_symlink() {
        report.problems.push(Problem::SymbolicLink(file.to_owned()));
        return Ok(None);
    }
    if !metadata.is_file() {
        return Ok(None);
    }
    fs::read_to_string(&path).map(Some).map_err(read_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const HASH: &str = "3d3c42e5aac5ba805825da76410c181273ba90b1";

    /// A temporary folder for one test, removed when the test ends.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(test: &str) -> TempDir {
            let path = std::env::temp_dir().join(format!(
                "agenticforge-xtask-deps-{test}-{}",
                std::process::id()
            ));
            // A folder left by an earlier run that crashed would make this test read stale files.
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }

        fn write(&self, file: &str, text: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            // Best effort: a folder left in the temporary directory harms nothing.
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn location(file: &str, line: usize) -> Location {
        Location {
            file: file.to_owned(),
            line,
        }
    }

    fn check(dir: &TempDir, files: &[&str]) -> Report {
        let mut report = Report::default();
        check_files(&dir.0, files, &mut report).unwrap();
        report
    }

    #[test]
    fn checks_workflows_and_dockerfiles_and_skips_other_files() {
        let dir = TempDir::new("kinds");
        let workflow = format!("steps:\n  - uses: actions/checkout@{HASH}\n");
        dir.write(".github/workflows/ci.yml", &workflow);
        dir.write("Dockerfile", "FROM scratch\n");
        dir.write("README.md", "uses: someone/else@v1\nFROM ubuntu\n");
        let report = check(
            &dir,
            &[".github/workflows/ci.yml", "Dockerfile", "README.md"],
        );
        assert_eq!(
            report,
            Report {
                packages: 0,
                actions: 1,
                images: 1,
                problems: vec![],
            }
        );
    }

    #[test]
    fn reports_problems_in_every_file() {
        let dir = TempDir::new("problems");
        dir.write(".github/workflows/a.yml", "- uses: someone/action@v1\n");
        dir.write(".github/workflows/b.yaml", "- uses: actions/checkout@v4\n");
        dir.write("images/Dockerfile", "FROM ubuntu:24.04\n");
        let report = check(
            &dir,
            &[
                ".github/workflows/a.yml",
                ".github/workflows/b.yaml",
                "images/Dockerfile",
            ],
        );
        assert_eq!(
            report.problems,
            vec![
                Problem::ThirdPartyAction {
                    location: location(".github/workflows/a.yml", 1),
                    action: "someone/action@v1".to_owned(),
                },
                Problem::UnpinnedAction {
                    location: location(".github/workflows/b.yaml", 1),
                    action: "actions/checkout@v4".to_owned(),
                },
                Problem::BaseImage {
                    location: location("images/Dockerfile", 1),
                    image: "ubuntu:24.04".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn fails_when_gitmodules_exists() {
        let dir = TempDir::new("gitmodules");
        dir.write(".gitmodules", "[submodule \"x\"]\n");
        assert_eq!(check(&dir, &[]).problems, vec![Problem::Submodules]);
    }

    #[test]
    fn skips_a_tracked_file_that_was_deleted() {
        let dir = TempDir::new("deleted");
        assert_eq!(check(&dir, &["Dockerfile"]), Report::default());
    }

    #[test]
    fn skips_a_folder_named_like_a_dockerfile() {
        let dir = TempDir::new("folder");
        fs::create_dir_all(dir.0.join("Dockerfile")).unwrap();
        assert_eq!(check(&dir, &["Dockerfile"]), Report::default());
    }

    #[test]
    fn reports_a_file_that_is_not_utf8() {
        let dir = TempDir::new("not-utf8");
        fs::write(dir.0.join("Dockerfile"), b"FROM \xff\n").unwrap();
        let mut report = Report::default();
        let error = check_files(&dir.0, &["Dockerfile"], &mut report).unwrap_err();
        assert!(
            matches!(&error, Error::Read { file, source }
                if file == "Dockerfile" && source.kind() == io::ErrorKind::InvalidData),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_symbolic_link_without_following_it() {
        let dir = TempDir::new("symlink");
        dir.write("elsewhere", "FROM ubuntu\n");
        std::os::unix::fs::symlink(dir.0.join("elsewhere"), dir.0.join("Dockerfile")).unwrap();
        assert_eq!(
            check(&dir, &["Dockerfile"]),
            Report {
                problems: vec![Problem::SymbolicLink("Dockerfile".to_owned())],
                ..Report::default()
            }
        );
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_gitmodules_that_is_a_dangling_symbolic_link() {
        let dir = TempDir::new("gitmodules-link");
        std::os::unix::fs::symlink(dir.0.join("missing"), dir.0.join(".gitmodules")).unwrap();
        assert_eq!(check(&dir, &[]).problems, vec![Problem::Submodules]);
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
            packages: 2,
            actions: 3,
            images: 0,
            problems: vec![],
        };
        assert_eq!(
            finish_on(Ok(report)),
            (
                0,
                "cargo xtask deps: passed; checked packages: 2, actions: 3, base images: 0\n"
                    .to_owned(),
                String::new()
            )
        );
    }

    #[test]
    fn fails_and_lists_every_problem() {
        let report = Report {
            packages: 1,
            actions: 0,
            images: 0,
            problems: vec![
                Problem::Submodules,
                Problem::UnreadableFrom(location("Dockerfile", 4)),
            ],
        };
        assert_eq!(
            finish_on(Ok(report)),
            (
                1,
                String::new(),
                "cargo xtask deps: .gitmodules exists, and a Git submodule is a dependency that \
                 dependencies.md doesn't allow\n\
                 cargo xtask deps: Dockerfile:4: deps can't read this `FROM` line; write it on one \
                 line as `FROM scratch` or `FROM scratch AS <name>`\n\
                 cargo xtask deps: failed; problems: 2. .claude/rules/dependencies.md says what is \
                 allowed\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn fails_with_the_error_and_its_causes_when_a_check_cannot_run() {
        let error = Error::Json(json::parse("[").unwrap_err());
        assert_eq!(
            finish_on(Err(error)),
            (
                1,
                String::new(),
                "cargo xtask deps: couldn't read the output of `cargo metadata`: the JSON ends \
                 early, at byte 1\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn reports_a_command_that_cannot_start() {
        let mut command = Command::new("agenticforge-xtask-no-such-program");
        let error = output("no such program", &mut command).unwrap_err();
        assert!(
            matches!(&error, Error::Spawn { command: "no such program", source }
                if source.kind() == io::ErrorKind::NotFound),
            "{error:?}"
        );
    }

    #[test]
    fn reports_a_command_that_fails() {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut command = Command::new(cargo);
        command.arg("agenticforge-xtask-no-such-subcommand");
        let error = output("cargo", &mut command).unwrap_err();
        let Error::Failed {
            command: "cargo",
            status,
            stderr,
        } = &error
        else {
            panic!("expected `Error::Failed` from cargo, got {error:?}");
        };
        // Cargo's wording isn't this repository's to fix, so the test checks only that the
        // message names the subcommand, with the trailing newline trimmed.
        assert!(!status.success());
        assert!(stderr.contains("agenticforge-xtask-no-such-subcommand"));
        assert_eq!(stderr.trim_end(), stderr);
        assert_eq!(
            error.to_string(),
            format!("`cargo` failed ({status}): {stderr}")
        );
    }

    #[test]
    fn describes_each_problem() {
        let at = || location(".github/workflows/ci.yml", 7);
        let cases = [
            (
                Problem::ThirdPartyPackage {
                    name: "serde".to_owned(),
                    version: "1.0.0".to_owned(),
                    source: Some(
                        "registry+https://github.com/rust-lang/crates.io-index".to_owned(),
                    ),
                },
                "package `serde` 1.0.0, from registry+https://github.com/rust-lang/crates.io-index, \
                 is neither a workspace member nor a crate on the first-party list in \
                 xtask/src/deps/packages.rs",
            ),
            (
                Problem::ThirdPartyPackage {
                    name: "local".to_owned(),
                    version: "0.1.0".to_owned(),
                    source: None,
                },
                "package `local` 0.1.0, from a local path, is neither a workspace member nor a \
                 crate on the first-party list in xtask/src/deps/packages.rs",
            ),
            (
                Problem::ThirdPartyAction {
                    location: at(),
                    action: "a/b@v1".to_owned(),
                },
                ".github/workflows/ci.yml:7: `a/b@v1` is not an action of the `actions` or \
                 `github` organizations or `rust-lang/crates-io-auth-action`",
            ),
            (
                Problem::UnpinnedAction {
                    location: at(),
                    action: "actions/checkout@v4".to_owned(),
                },
                ".github/workflows/ci.yml:7: `actions/checkout@v4` is not pinned to a full \
                 40-character commit hash",
            ),
            (
                Problem::LocalAction {
                    location: at(),
                    action: "./tools/setup".to_owned(),
                },
                ".github/workflows/ci.yml:7: `./tools/setup` is a local action, whose own \
                 `uses:` lines deps doesn't read; only local reusable workflows in \
                 .github/workflows/ are allowed",
            ),
            (
                Problem::UnreadableUses(at()),
                ".github/workflows/ci.yml:7: deps can't read this `uses:`; write it on one line \
                 as `uses: <owner>/<repo>@<commit hash>`, with an optional `# <version>` comment",
            ),
            (
                Problem::BaseImage {
                    location: location("Dockerfile", 1),
                    image: "alpine".to_owned(),
                },
                "Dockerfile:1: `FROM alpine` uses a base image; only `FROM scratch` is allowed",
            ),
            (
                Problem::SymbolicLink("Dockerfile".to_owned()),
                "Dockerfile is a symbolic link, which deps doesn't follow; replace it with the \
                 file",
            ),
        ];
        for (problem, message) in cases {
            assert_eq!(problem.to_string(), message);
        }
    }

    #[test]
    fn describes_each_error() {
        let io_error = || io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        let cases = [
            (
                Error::Spawn {
                    command: "git ls-files",
                    source: io_error(),
                },
                "couldn't run `git ls-files`",
            ),
            (
                Error::NotUtf8 {
                    command: "git ls-files",
                },
                "`git ls-files` printed text that isn't UTF-8",
            ),
            (
                Error::MetadataShape("packages"),
                "the output of `cargo metadata` has no `packages` of the expected type",
            ),
            (
                Error::Read {
                    file: "Dockerfile".to_owned(),
                    source: io_error(),
                },
                "couldn't read Dockerfile",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
            let has_source = !matches!(error, Error::NotUtf8 { .. } | Error::MetadataShape(_));
            assert_eq!(std::error::Error::source(&error).is_some(), has_source);
        }
    }
}
