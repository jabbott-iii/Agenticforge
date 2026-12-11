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

//! `cargo xtask release build --target <target> --out <dir>`: builds the `agenticforge` binary for
//! one of the six release targets, smoke-tests it, and writes its archive, as "Build" in
//! `docs/subsystems/release.md` describes.
//!
//! 1. Reads the version from the root `Cargo.toml`, as `release plan` does, and from
//!    `cargo metadata` the packages that the binary compiles in, for the archive's `NOTICE`
//!    ([`notice`]).
//! 2. Builds the binary with `cargo build --locked --profile dist --target <target>`.
//! 3. Stages the archive's files in `target/release-build/agenticforge-<version>-<target>/`: the
//!    binary, `LICENSE`, Doctrina's license as `LICENSE-DOCTRINA`, `NOTICE`, and `README.md`.
//! 4. Runs the smoke test on the staged binary, from an empty folder ([`smoke`]).
//! 5. Writes the archive of that folder in the `--out` folder: a `.tar.gz` that the runner's `tar`
//!    writes, or for Windows a stored `.zip` that [`zip`] writes.
//! 6. Writes the archive's file name and the sizes of the binary and the archive on standard
//!    output, as `name=value` lines that the workflow can append to `$GITHUB_OUTPUT`. Everything
//!    meant for people goes to standard error.

mod notice;
mod smoke;
mod zip;

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use agenticforge::formats::json::{self, Value};

use crate::release_plan;
use crate::repo::{self, CommandError};

/// The command's usage.
const USAGE: &str = "usage: cargo xtask release build --target <target> --out <dir>";

/// The exit code for a command line that `release build` can't use.
const USAGE_ERROR: u8 = 2;

/// The six targets that a release builds, in the order of the table in ADR-0011 (targets and
/// channels).
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

/// The profile of every published binary, `[profile.dist]` in the root `Cargo.toml`
/// (`docs/05-release.md`, "Build profiles").
const PROFILE: &str = "dist";

/// What messages call the run of `cargo metadata`.
const METADATA: &str = "cargo metadata";

/// What messages call the build.
const BUILD: &str = "cargo build --profile dist";

/// What messages call the run of `tar`.
const TAR: &str = "tar";

/// The files of the repository that every archive carries, from the repository root, each with
/// its name in the archive.
const FILES: [(&str, &str); 3] = [
    ("LICENSE", "LICENSE"),
    ("catalog/doctrina/LICENSE", "LICENSE-DOCTRINA"),
    ("README.md", "README.md"),
];

/// The name of the `NOTICE` file in an archive.
const NOTICE: &str = "NOTICE";

/// The folder under `target/` in which the archives' files are staged and the smoke test runs.
const WORK: &str = "release-build";

/// One of the [`TARGETS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Target(&'static str);

impl Target {
    /// The target named `name`, if it is one of the [`TARGETS`].
    fn parse(name: &str) -> Option<Target> {
        TARGETS
            .into_iter()
            .find(|target| *target == name)
            .map(Target)
    }

    /// Whether the target is Windows, whose archive is a `.zip` and whose binary ends in `.exe`.
    fn is_windows(self) -> bool {
        self.0.ends_with("-windows-msvc")
    }

    /// Whether the target is Linux, whose smoke test also holds an MCP conversation.
    fn is_linux(self) -> bool {
        self.0.ends_with("-linux-musl")
    }

    /// The file name of the binary.
    fn binary(self) -> &'static str {
        if self.is_windows() {
            "agenticforge.exe"
        } else {
            "agenticforge"
        }
    }

    /// The files an archive holds, in the order a `.zip` lists them: the binary, the repository's
    /// [`FILES`], and [`NOTICE`].
    fn files(self) -> [&'static str; 5] {
        let [license, doctrina, readme] = FILES.map(|(_, name)| name);
        [self.binary(), license, doctrina, NOTICE, readme]
    }
}

/// The programs that the command runs, so that its tests can stand in for Cargo, `tar`, and the
/// built binary. The command takes it as `dyn Programs`, as `bench` and `coverage` do, so that
/// its code is compiled once.
trait Programs {
    /// Runs `command`, which messages call `name`, with `input` on its standard input, and returns
    /// the bytes it printed on standard output.
    ///
    /// # Errors
    ///
    /// The [`CommandError`] for a command that can't start or that fails.
    fn output(
        &mut self,
        name: &'static str,
        command: &mut Command,
        input: &[u8],
    ) -> Result<Vec<u8>, CommandError>;
}

/// The programs themselves.
struct System;

impl Programs for System {
    fn output(
        &mut self,
        name: &'static str,
        command: &mut Command,
        input: &[u8],
    ) -> Result<Vec<u8>, CommandError> {
        if input.is_empty() {
            return repo::output_bytes(name, command);
        }
        let spawn = |source| CommandError::Spawn {
            command: name,
            source,
        };
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(spawn)?;
        // The input is a few hundred bytes, far less than a pipe holds, so writing all of it
        // before reading the output can't block. Dropping the pipe ends the input.
        let written = child
            .stdin
            .take()
            .map_or(Ok(()), |mut stdin| stdin.write_all(input));
        let output = child.wait_with_output().map_err(spawn)?;
        if !output.status.success() {
            return Err(CommandError::Failed {
                command: name,
                status: output.status,
                stderr: String::from_utf8_lossy(&output.stderr)
                    .trim_end()
                    .to_owned(),
            });
        }
        written.map_err(spawn)?;
        Ok(output.stdout)
    }
}

/// Why the command couldn't build, smoke-test, or archive the binary.
#[derive(Debug)]
enum Error {
    /// The version couldn't be read from the root `Cargo.toml`.
    Version(release_plan::Error),
    /// A program couldn't start, failed, or printed text that isn't UTF-8.
    Command(CommandError),
    /// A program printed a line that isn't JSON.
    Json {
        command: &'static str,
        source: json::Error,
    },
    /// The output of `cargo metadata` lacks this field, or has it with another type.
    Metadata(&'static str),
    /// The output of `cargo metadata` names no workspace member `agenticforge`.
    NoPackage,
    /// The binary compiles in a package whose license isn't Apache-2.0, or that gives none.
    License {
        name: String,
        version: String,
        license: Option<String>,
    },
    /// A package's source has more than one `NOTICE` file.
    Notices { name: String, files: Vec<String> },
    /// A `compiler-artifact` message from the build has no `executable`, or one that is neither
    /// a string nor `null`.
    BuildShape,
    /// The build printed no message with the binary's path.
    NoBinary,
    /// A file or folder couldn't be read, listed, written, created, or removed.
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    /// A path that should be a file is something else, such as a symbolic link.
    NotAFile(PathBuf),
    /// A file that should be text isn't UTF-8.
    NotUtf8(PathBuf),
    /// A run of the smoke test printed something other than what it should.
    Smoke {
        run: &'static str,
        expected: String,
        found: String,
    },
    /// The ZIP archive couldn't be written.
    Zip(zip::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Version(_) => write!(f, "couldn't read the version from Cargo.toml"),
            Error::Command(error) => error.fmt(f),
            Error::Json { command, .. } => write!(f, "couldn't read the output of `{command}`"),
            Error::Metadata(field) => write!(
                f,
                "the output of `{METADATA}` has no `{field}` of the type `release build` reads"
            ),
            Error::NoPackage => write!(
                f,
                "the output of `{METADATA}` names no `agenticforge` package in the workspace"
            ),
            Error::License {
                name,
                version,
                license,
            } => {
                let license = license
                    .as_deref()
                    .map_or("no license".to_owned(), |license| format!("`{license}`"));
                write!(
                    f,
                    "the binary compiles in {name} {version}, under {license}, but an archive \
                     carries the license text of Apache-2.0 alone: decide how it carries this \
                     package's license before building"
                )
            }
            Error::Notices { name, files } => {
                let files: Vec<&str> = files.iter().map(String::as_str).collect();
                write!(
                    f,
                    "the source of {name} has more than one NOTICE file, {}: decide which the \
                     archive's NOTICE carries before building",
                    repo::list(&files)
                )
            }
            Error::BuildShape => write!(
                f,
                "the output of `{BUILD}` has an `executable` that is neither a string nor null"
            ),
            Error::NoBinary => write!(f, "`{BUILD}` named no `agenticforge` binary"),
            Error::Io { action, path, .. } => write!(f, "couldn't {action} {}", path.display()),
            Error::NotAFile(path) => write!(
                f,
                "{} isn't a file; it may be a symbolic link, which `release build` never reads",
                path.display()
            ),
            Error::NotUtf8(path) => write!(f, "{} isn't UTF-8 text", path.display()),
            Error::Smoke {
                run,
                expected,
                found,
            } => write!(
                f,
                "the smoke test failed: `{run}` printed {found}, where it should print {expected}"
            ),
            Error::Zip(_) => write!(f, "couldn't write the ZIP archive"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Version(source) => Some(source),
            // `Command` shows the command's error as its own, so its cause comes next.
            Error::Command(error) => error.source(),
            Error::Json { source, .. } => Some(source),
            Error::Io { source, .. } => Some(source),
            Error::Zip(source) => Some(source),
            Error::Metadata(_)
            | Error::NoPackage
            | Error::License { .. }
            | Error::Notices { .. }
            | Error::BuildShape
            | Error::NoBinary
            | Error::NotAFile(_)
            | Error::NotUtf8(_)
            | Error::Smoke { .. } => None,
        }
    }
}

impl From<CommandError> for Error {
    fn from(error: CommandError) -> Self {
        Error::Command(error)
    }
}

/// Lets the tests compare an error with the one they expect, whole. `io::Error` and the errors
/// that hold one have no `PartialEq`, so two errors are equal when their debug forms are.
#[cfg(test)]
impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

/// What a build wrote.
#[derive(Debug, PartialEq, Eq)]
struct Built {
    /// The archive's file name, in the `--out` folder.
    archive: String,
    /// The size of the binary, in bytes.
    binary_size: u64,
    /// The size of the archive, in bytes.
    archive_size: u64,
}

/// Builds, smoke-tests, and archives the binary for the target that the command line `args`
/// names, writes the report, and returns the exit code: 0 when the archive is written, 1 when
/// any step failed, and 2 for a command line it can't use.
pub(crate) fn run(
    mut args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    let (target, out) = match parse_args(&mut args) {
        Ok(parsed) => parsed,
        Err(problem) => {
            // Ignoring a failed write is correct: with standard error gone, nothing is left to
            // report it on.
            let _ = writeln!(stderr, "cargo xtask release build: {problem}\n{USAGE}");
            return USAGE_ERROR;
        }
    };
    // Cargo sets `CARGO` for the programs it runs, so the build uses the same Cargo.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    run_with(
        repo::root(),
        &cargo,
        target,
        &out,
        &mut System,
        stdout,
        stderr,
    )
}

/// Reads the command line: `--target <target>`, one of the [`TARGETS`], and `--out <dir>`, once
/// each, in either order.
///
/// It takes `dyn Iterator`, so that one copy of it is compiled: `llvm-cov` counts each copy of a
/// generic function on its own, and the copy for the real command line's type would show as
/// unrun.
fn parse_args(args: &mut dyn Iterator<Item = OsString>) -> Result<(Target, PathBuf), String> {
    let (mut target, mut out) = (None, None);
    while let Some(arg) = args.next() {
        let Some(flag @ ("--target" | "--out")) = arg.to_str() else {
            return Err(format!("unexpected argument `{}`", arg.display()));
        };
        let given = if flag == "--target" {
            target.is_some()
        } else {
            out.is_some()
        };
        if given {
            return Err(format!("`{flag}` is given twice"));
        }
        let value = args
            .next()
            .ok_or_else(|| format!("`{flag}` needs a value"))?;
        if flag == "--target" {
            let found = value.to_str().and_then(Target::parse).ok_or_else(|| {
                format!(
                    "`{}` isn't a release target; the targets are {}",
                    value.display(),
                    repo::list(&TARGETS)
                )
            })?;
            target = Some(found);
        } else if value.is_empty() {
            return Err("`--out` needs a folder".to_owned());
        } else {
            out = Some(PathBuf::from(value));
        }
    }
    match (target, out) {
        (Some(target), Some(out)) => Ok((target, out)),
        (None, _) => Err("`--target <target>` is missing".to_owned()),
        (Some(_), None) => Err("`--out <dir>` is missing".to_owned()),
    }
}

/// Builds, smoke-tests, and archives the binary for `target` from the workspace at `root`, with
/// `cargo` and `programs`, writes the archive in `out`, and reports, as [`run`] does.
fn run_with(
    root: &Path,
    cargo: &OsStr,
    target: Target,
    out: &Path,
    programs: &mut dyn Programs,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let _ = writeln!(
        stderr,
        "cargo xtask release build: building `agenticforge` for {} with the `{PROFILE}` profile",
        target.0
    );
    match build(root, cargo, target, out, programs) {
        Ok(built) => {
            let _ = write!(
                stdout,
                "archive={}\nbinary_size={}\narchive_size={}\n",
                built.archive, built.binary_size, built.archive_size
            );
            let _ = writeln!(
                stderr,
                "cargo xtask release build: the smoke test passed; wrote {}, {} bytes, with a \
                 binary of {} bytes",
                out.join(&built.archive).display(),
                grouped(built.archive_size),
                grouped(built.binary_size)
            );
            0
        }
        Err(error) => {
            let _ = writeln!(
                stderr,
                "cargo xtask release build: {}",
                repo::describe(&error)
            );
            1
        }
    }
}

/// Builds, smoke-tests, and archives the binary for `target`, as the module's docs describe.
fn build(
    root: &Path,
    cargo: &OsStr,
    target: Target,
    out: &Path,
    programs: &mut dyn Programs,
) -> Result<Built, Error> {
    let version = release_plan::read_version(root).map_err(Error::Version)?;
    let metadata = programs.output(
        METADATA,
        Command::new(cargo).current_dir(root).args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--filter-platform",
            target.0,
        ]),
        &[],
    )?;
    let metadata = json::parse(&metadata).map_err(|source| Error::Json {
        command: METADATA,
        source,
    })?;
    let notice = notice::text(&notice::packages(&metadata)?);

    let messages = programs.output(
        BUILD,
        Command::new(cargo).current_dir(root).args([
            "build",
            "--locked",
            "--profile",
            PROFILE,
            "--target",
            target.0,
            "--package",
            "agenticforge",
            "--bin",
            "agenticforge",
            "--message-format=json-render-diagnostics",
        ]),
        &[],
    )?;
    let built = binary(&messages)?;

    let name = format!("agenticforge-{version}-{}", target.0);
    let work = root.join("target").join(WORK);
    let stage = work.join(&name);
    let smoke = work.join(format!("smoke-{}", target.0));
    fresh(&stage)?;
    fresh(&smoke)?;
    let binary = stage.join(target.binary());
    copy(&built, &binary)?;
    for (from, to) in FILES {
        copy(&root.join(from), &stage.join(to))?;
    }
    write_file(&stage.join(NOTICE), notice.as_bytes())?;

    smoke::test(programs, &binary, &smoke, &version, target)?;

    fs::create_dir_all(out).map_err(|source| io_error("create", out, source))?;
    let out = std::path::absolute(out).map_err(|source| io_error("find", out, source))?;
    let archive = if target.is_windows() {
        let file = format!("{name}.zip");
        write_file(&out.join(&file), &zip_archive(&stage, &name, target)?)?;
        file
    } else {
        let file = format!("{name}.tar.gz");
        let mut tar = Command::new("tar");
        tar.arg("-czf")
            .arg(out.join(&file))
            .arg("-C")
            .arg(&work)
            .arg(&name);
        programs.output(TAR, &mut tar, &[])?;
        file
    };
    Ok(Built {
        binary_size: size(&binary)?,
        archive_size: size(&out.join(&archive))?,
        archive,
    })
}

/// Finds the path of the binary in `messages`, the JSON messages that the build printed, one on
/// each line: the `executable` of the first `compiler-artifact` message that has one. The build
/// names one binary, so only its message has one; the library's `executable` is `null`
/// (CARGO-TEST in `docs/specs.md`).
fn binary(messages: &[u8]) -> Result<PathBuf, Error> {
    for line in messages
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        let message = json::parse(line).map_err(|source| Error::Json {
            command: BUILD,
            source,
        })?;
        if message.get("reason").and_then(Value::as_str) != Some("compiler-artifact") {
            continue;
        }
        match message.get("executable") {
            Some(Value::String(path)) => return Ok(PathBuf::from(path)),
            Some(Value::Null) => {}
            _ => return Err(Error::BuildShape),
        }
    }
    Err(Error::NoBinary)
}

/// Writes the stored `.zip` of the files of a Windows `target` in `stage`, each under the folder
/// `name`, in the order of [`Target::files`].
fn zip_archive(stage: &Path, name: &str, target: Target) -> Result<Vec<u8>, Error> {
    let files = target.files();
    let mut contents = Vec::with_capacity(files.len());
    for file in files {
        contents.push((format!("{name}/{file}"), read_file(&stage.join(file))?));
    }
    let entries: Vec<zip::Entry<'_>> = contents
        .iter()
        .map(|(name, data)| zip::Entry { name, data })
        .collect();
    zip::write(&entries).map_err(Error::Zip)
}

/// Removes `folder` with everything in it, if it exists, and creates it empty. The folder is
/// under `target/`, which only builds write.
fn fresh(folder: &Path) -> Result<(), Error> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            return Err(io_error("remove", folder, error));
        }
        _ => {}
    }
    fs::create_dir_all(folder).map_err(|source| io_error("create", folder, source))
}

/// Copies the file `from` to `to`, with its permissions, so the binary stays executable. It
/// refuses a symbolic link instead of following it.
fn copy(from: &Path, to: &Path) -> Result<(), Error> {
    check_file(from)?;
    fs::copy(from, to).map_err(|source| io_error("write", to, source))?;
    Ok(())
}

/// Reads the file at `path`, refusing a symbolic link instead of following it.
fn read_file(path: &Path) -> Result<Vec<u8>, Error> {
    check_file(path)?;
    fs::read(path).map_err(|source| io_error("read", path, source))
}

/// Checks that `path` is a file, and not a symbolic link or a folder.
fn check_file(path: &Path) -> Result<(), Error> {
    let metadata = fs::symlink_metadata(path).map_err(|source| io_error("read", path, source))?;
    if metadata.is_file() {
        Ok(())
    } else {
        Err(Error::NotAFile(path.to_owned()))
    }
}

/// Writes `bytes` to the file at `path`.
fn write_file(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    fs::write(path, bytes).map_err(|source| io_error("write", path, source))
}

/// The size of the file at `path`, in bytes.
fn size(path: &Path) -> Result<u64, Error> {
    fs::metadata(path)
        .map(|metadata| metadata.len())
        .map_err(|source| io_error("read", path, source))
}

/// The error for `action` on `path` that failed with `source`.
fn io_error(action: &'static str, path: &Path, source: io::Error) -> Error {
    Error::Io {
        action,
        path: path.to_owned(),
        source,
    }
}

/// `count` with a comma between each group of three digits, as in `5,123,456`.
fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests;
