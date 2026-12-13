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

//! `cargo xtask release notes`: prints the notes of the release that the root `Cargo.toml`
//! names, the text of its version's section in `CHANGELOG.md`, as "Publish" in
//! `docs/subsystems/release.md` describes. The release workflow gives them to the GitHub Release.
//!
//! It reads the section with [`release_plan::section`], the rule that `release plan` checks
//! before a release and `release prepare` writes by, so the notes are the section that the plan
//! accepted. Standard output holds only the notes; what it says to people goes to standard error.

use std::ffi::OsString;
use std::fmt;
use std::io::Write;
use std::path::Path;

use crate::release_plan::{self, CHANGELOG, SectionProblem};
use crate::repo;

/// The command's usage.
const USAGE: &str = "usage: cargo xtask release notes";

/// The exit code for a command line that `release notes` can't use.
const USAGE_ERROR: u8 = 2;

/// Why `release notes` couldn't print the notes. The tests compare errors whole, through the
/// `PartialEq` that `release_plan::Error` has in tests.
#[derive(Debug)]
#[cfg_attr(test, derive(PartialEq))]
pub(crate) enum Error {
    /// `Cargo.toml` or [`CHANGELOG`] couldn't be read, by the rules of `release plan`.
    Read(release_plan::Error),
    /// There is no [`CHANGELOG`].
    NoChangelog { version: String },
    /// The version has no usable section in [`CHANGELOG`].
    Section {
        version: String,
        problem: SectionProblem,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Read(_) => write!(f, "couldn't read the release's version and notes"),
            Error::NoChangelog { version } => write!(
                f,
                "{CHANGELOG} doesn't exist: the notes of {version} are its section `## {version}`"
            ),
            Error::Section { version, problem } => match problem {
                SectionProblem::Missing => write!(
                    f,
                    "{CHANGELOG} has no section `## {version}`, which holds the notes of {version}"
                ),
                SectionProblem::Empty => write!(
                    f,
                    "the section `## {version}` in {CHANGELOG} is empty, so {version} has no notes"
                ),
                SectionProblem::Repeated(count) => write!(
                    f,
                    "{CHANGELOG} has {count} sections `## {version}`: the notes of {version} need \
                     exactly one"
                ),
            },
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Read(source) => Some(source),
            Error::NoChangelog { .. } | Error::Section { .. } => None,
        }
    }
}

/// Prints the notes, as the command line `args` asks, and returns the exit code: 0 when the notes
/// are printed, 1 when they can't be read, and 2 for a command line it can't use.
pub(crate) fn run(
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    run_in(repo::root(), args, stdout, stderr)
}

/// Runs `release notes` for the repository at `root`.
fn run_in(
    root: &Path,
    mut args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    if let Some(arg) = args.next() {
        let _ = writeln!(
            stderr,
            "cargo xtask release notes: unexpected argument `{}`\n{USAGE}",
            arg.display()
        );
        return USAGE_ERROR;
    }
    match notes(root) {
        Ok((version, notes)) => {
            let _ = stdout.write_all(notes.as_bytes());
            let _ = writeln!(
                stderr,
                "cargo xtask release notes: the notes of {version}, from its section in {CHANGELOG}"
            );
            0
        }
        Err(error) => {
            let _ = writeln!(
                stderr,
                "cargo xtask release notes: {}",
                repo::describe(&error)
            );
            1
        }
    }
}

/// Returns the version in the root `Cargo.toml` under `root`, and its notes: the lines of its
/// section in [`CHANGELOG`], each ended by a newline.
fn notes(root: &Path) -> Result<(String, String), Error> {
    let version = release_plan::read_version(root).map_err(Error::Read)?;
    let Some(changelog) = release_plan::read_text(root, CHANGELOG).map_err(Error::Read)? else {
        return Err(Error::NoChangelog { version });
    };
    match release_plan::section(&changelog, &version) {
        Ok(lines) => {
            // `section` returns at least one line, so each line, the last one too, gets its
            // newline.
            let mut notes = lines.join("\n");
            notes.push('\n');
            Ok((version, notes))
        }
        Err(problem) => Err(Error::Section { version, problem }),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::repo::TempDir;

    /// A repository root with a manifest at version 0.2.0 and a changelog with a section for it,
    /// in a temporary folder of the test's own.
    struct Fixture {
        dir: TempDir,
    }

    impl Fixture {
        fn new(test: &str) -> Fixture {
            let fixture = Fixture {
                dir: TempDir::new(&format!("release-notes-{test}")),
            };
            fixture.write(
                "Cargo.toml",
                "[package]\nname = \"agenticforge\"\nversion = \"0.2.0\"\n",
            );
            fixture.write(
                CHANGELOG,
                "# Changelog\n\n## 0.2.0\n\n### Features\n\n- `release notes`.\n\n## 0.1.0\n\n\
                 - The first version.\n",
            );
            fixture
        }

        fn root(&self) -> &Path {
            &self.dir.0
        }

        fn write(&self, file: &str, text: impl AsRef<[u8]>) {
            self.dir.write(file, text);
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

    #[test]
    fn prints_only_the_version_s_section_without_its_heading() {
        let fixture = Fixture::new("section");
        assert_eq!(
            fixture.run(&[]),
            (
                0,
                "### Features\n\n- `release notes`.\n".to_owned(),
                "cargo xtask release notes: the notes of 0.2.0, from its section in \
                 CHANGELOG.md\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn ends_every_line_with_a_newline_whatever_the_changelog_used() {
        let fixture = Fixture::new("line-endings");
        fixture.write(
            CHANGELOG,
            "## 0.2.0\r\n\r\n- One.\r\n\r\n- Two.  \r\n\r\n## 0.1.0\r\n",
        );
        assert_eq!(notes(fixture.root()).unwrap().1, "- One.\n\n- Two.  \n");
        fixture.write(CHANGELOG, "## 0.2.0\n- The last line, with no newline");
        assert_eq!(
            notes(fixture.root()).unwrap().1,
            "- The last line, with no newline\n"
        );
    }

    #[test]
    fn refuses_a_changelog_with_no_usable_section_and_prints_nothing() {
        let fixture = Fixture::new("problems");
        let cases = [
            (
                "## 0.1.0\n\n- Old.\n",
                "CHANGELOG.md has no section `## 0.2.0`, which holds the notes of 0.2.0",
            ),
            (
                "## 0.2.0\n\n \n## 0.1.0\n\n- Old.\n",
                "the section `## 0.2.0` in CHANGELOG.md is empty, so 0.2.0 has no notes",
            ),
            (
                "## 0.2.0\n\n- One.\n\n## 0.2.0\n\n- Two.\n",
                "CHANGELOG.md has 2 sections `## 0.2.0`: the notes of 0.2.0 need exactly one",
            ),
        ];
        for (changelog, message) in cases {
            fixture.write(CHANGELOG, changelog);
            assert_eq!(
                fixture.run(&[]),
                (
                    1,
                    String::new(),
                    format!("cargo xtask release notes: {message}\n")
                ),
                "{changelog:?}"
            );
        }
    }

    #[test]
    fn refuses_a_release_without_a_changelog() {
        let fixture = Fixture::new("no-changelog");
        fs::remove_file(fixture.root().join(CHANGELOG)).unwrap();
        assert_eq!(
            notes(fixture.root()),
            Err(Error::NoChangelog {
                version: "0.2.0".to_owned()
            })
        );
        assert_eq!(
            fixture.run(&[]),
            (
                1,
                String::new(),
                "cargo xtask release notes: CHANGELOG.md doesn't exist: the notes of 0.2.0 are \
                 its section `## 0.2.0`\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn reports_a_version_or_a_changelog_it_cannot_read() {
        let fixture = Fixture::new("unreadable");
        fixture.write(CHANGELOG, b"## 0.2.0\n\n- \xFF\n");
        assert_eq!(
            notes(fixture.root()),
            Err(Error::Read(release_plan::Error::NotUtf8("CHANGELOG.md")))
        );
        fs::remove_file(fixture.root().join("Cargo.toml")).unwrap();
        assert_eq!(
            notes(fixture.root()),
            Err(Error::Read(release_plan::Error::Missing("Cargo.toml")))
        );
        assert_eq!(
            fixture.run(&[]),
            (
                1,
                String::new(),
                "cargo xtask release notes: couldn't read the release's version and notes: \
                 Cargo.toml doesn't exist\n"
                    .to_owned()
            )
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_symbolic_link_instead_of_following_it() {
        let fixture = Fixture::new("link");
        let outside = fixture.root().join("outside.md");
        fs::write(&outside, "## 0.2.0\n\n- From outside.\n").unwrap();
        fs::remove_file(fixture.root().join(CHANGELOG)).unwrap();
        std::os::unix::fs::symlink(&outside, fixture.root().join(CHANGELOG)).unwrap();
        assert_eq!(
            notes(fixture.root()),
            Err(Error::Read(release_plan::Error::NotAFile("CHANGELOG.md")))
        );
    }

    #[test]
    fn rejects_any_argument() {
        let fixture = Fixture::new("usage");
        for arg in ["--version", "0.2.0", ""] {
            assert_eq!(
                fixture.run(&[arg]),
                (
                    2,
                    String::new(),
                    format!("cargo xtask release notes: unexpected argument `{arg}`\n{USAGE}\n")
                ),
                "{arg:?}"
            );
        }
    }

    #[test]
    fn gives_a_source_only_for_a_read_error() {
        let read = Error::Read(release_plan::Error::NoVersion);
        assert_eq!(
            repo::describe(&read),
            "couldn't read the release's version and notes: Cargo.toml has no `version` string \
             in `[package]`"
        );
        assert!(std::error::Error::source(&read).is_some());
        let missing = Error::NoChangelog {
            version: "0.2.0".to_owned(),
        };
        let section = Error::Section {
            version: "0.2.0".to_owned(),
            problem: SectionProblem::Empty,
        };
        assert!(std::error::Error::source(&missing).is_none());
        assert!(std::error::Error::source(&section).is_none());
    }
}
