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

//! What the checks share: the repository root, the files they read, running a command, and
//! where a problem is.

use std::fmt;
use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus};

/// The repository root. `xtask` is a folder of the root, so this holds wherever cargo runs from.
pub(crate) fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
}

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

/// Why a command gave no output to use.
#[derive(Debug)]
pub(crate) enum CommandError {
    /// The command couldn't start.
    Spawn {
        command: &'static str,
        source: io::Error,
    },
    /// The command exited with an error.
    Failed {
        command: &'static str,
        status: ExitStatus,
        stderr: String,
    },
    /// The command printed text that isn't UTF-8.
    NotUtf8 { command: &'static str },
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::Spawn { command, .. } => write!(f, "couldn't run `{command}`"),
            CommandError::Failed {
                command,
                status,
                stderr,
            } => write!(f, "`{command}` failed ({status}): {stderr}"),
            CommandError::NotUtf8 { command } => {
                write!(f, "`{command}` printed text that isn't UTF-8")
            }
        }
    }
}

impl std::error::Error for CommandError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CommandError::Spawn { source, .. } => Some(source),
            CommandError::Failed { .. } | CommandError::NotUtf8 { .. } => None,
        }
    }
}

/// Returns `error`'s message, followed by the message of each of its causes, joined with `: `.
pub(crate) fn describe(error: &dyn std::error::Error) -> String {
    let mut message = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    message
}

/// Runs `command`, which messages call `name`, and returns what it printed on standard output.
pub(crate) fn output(name: &'static str, command: &mut Command) -> Result<String, CommandError> {
    String::from_utf8(output_bytes(name, command)?)
        .map_err(|_| CommandError::NotUtf8 { command: name })
}

/// Runs `command`, which messages call `name`, and returns the bytes it printed on standard
/// output, which need not be text.
pub(crate) fn output_bytes(
    name: &'static str,
    command: &mut Command,
) -> Result<Vec<u8>, CommandError> {
    let output = command.output().map_err(|source| CommandError::Spawn {
        command: name,
        source,
    })?;
    if !output.status.success() {
        return Err(CommandError::Failed {
            command: name,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr)
                .trim_end()
                .to_owned(),
        });
    }
    Ok(output.stdout)
}

/// Joins `items` into a list for a message: `a`, `a and b`, or `a, b, and c`.
pub(crate) fn list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

/// Lists the files under `root` that Git tracks, and the files it doesn't track that `.gitignore`
/// doesn't exclude, as paths relative to `root` with `/` between folders.
///
/// A new file is checked before it is committed, and `target/` and `.claude/worktrees/` are never
/// read. A tracked file deleted from the working tree is still listed.
pub(crate) fn list_files(root: &Path) -> Result<Vec<String>, CommandError> {
    let mut list = Command::new("git");
    list.arg("-C").arg(root).args([
        "ls-files",
        "-z",
        "--cached",
        "--others",
        "--exclude-standard",
    ]);
    let files = output("git ls-files", &mut list)?;
    Ok(files
        .split('\0')
        .filter(|file| !file.is_empty())
        .map(str::to_owned)
        .collect())
}

/// A temporary folder for one test, removed when the test ends.
#[cfg(test)]
pub(crate) struct TempDir(pub(crate) std::path::PathBuf);

#[cfg(test)]
impl TempDir {
    /// Creates an empty folder named after `test`, which must be unique among the crate's tests,
    /// because they run at the same time in one process.
    pub(crate) fn new(test: &str) -> TempDir {
        let path =
            std::env::temp_dir().join(format!("agenticforge-xtask-{test}-{}", std::process::id()));
        // A folder left by an earlier run that crashed would make the test read stale files.
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    /// Writes `text`, which need not be UTF-8, to `file`, a path relative to the folder, creating
    /// its parent folders.
    pub(crate) fn write(&self, file: &str, text: impl AsRef<[u8]>) {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

#[cfg(test)]
impl Drop for TempDir {
    fn drop(&mut self) {
        // Best effort: a folder left in the temporary directory harms nothing.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_a_command_that_cannot_start() {
        let mut command = Command::new("agenticforge-xtask-no-such-program");
        let error = output("no such program", &mut command).unwrap_err();
        assert!(
            matches!(&error, CommandError::Spawn { command: "no such program", source }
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
        let CommandError::Failed {
            command: "cargo",
            status,
            stderr,
        } = &error
        else {
            panic!("expected `CommandError::Failed` from cargo, got {error:?}");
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
    fn lists_the_files_of_this_repository() {
        let files = list_files(root()).unwrap();
        assert!(files.iter().any(|file| file == "xtask/src/repo.rs"));
        assert!(!files.iter().any(|file| file.starts_with("target/")));
    }

    #[test]
    fn joins_items_into_a_list_with_a_serial_comma() {
        assert_eq!(list(&[]), "");
        assert_eq!(list(&["a"]), "a");
        assert_eq!(list(&["a", "b"]), "a and b");
        assert_eq!(list(&["a", "b", "c"]), "a, b, and c");
        assert_eq!(list(&["a", "b", "c", "d"]), "a, b, c, and d");
    }

    #[test]
    fn describes_each_command_error() {
        let cases = [
            (
                CommandError::Spawn {
                    command: "git ls-files",
                    source: io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
                },
                "couldn't run `git ls-files`",
                true,
            ),
            (
                CommandError::NotUtf8 {
                    command: "git ls-files",
                },
                "`git ls-files` printed text that isn't UTF-8",
                false,
            ),
        ];
        for (error, message, has_source) in cases {
            assert_eq!(error.to_string(), message);
            assert_eq!(std::error::Error::source(&error).is_some(), has_source);
        }
    }
}
