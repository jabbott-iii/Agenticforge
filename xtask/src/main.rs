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

//! The repository's development tool, run as `cargo xtask <command>` through the alias in
//! `.cargo/config.toml`.
//!
//! Its commands so far are `bench`, the timing of `agenticforge list` in [`bench`](mod@bench),
//! `catalog`, the number register and the generated files in [`catalog`], `coverage`, the coverage
//! measurement in [`coverage`], `deps`, the dependency check in [`deps`], `links`, the link check
//! in [`links`], `new`, the module scaffold in [`new`](mod@new), `release build`, the build,
//! smoke test, and archive of the binary for one target in [`release_build`],
//! `release notes`, the notes of a release from its section of `CHANGELOG.md` in
//! [`release_notes`], `release plan`, the plan of a release workflow run in [`release_plan`],
//! `release prepare`, the next release's version and its section of `CHANGELOG.md` in
//! [`release_prepare`], and `sync-doctrina`, the Doctrina copy in [`sync_doctrina`].
//! `docs/subsystems/xtask.md` lists the planned commands, each with the task that adds it. Any
//! other command line is a usage error, so that a planned command, such as one of the release
//! channels' commands, can't appear to pass before it exists.

mod bench;
mod catalog;
mod coverage;
mod deps;
mod front_matter;
mod links;
mod new;
mod release_build;
mod release_notes;
mod release_plan;
mod release_prepare;
mod repo;
mod sync_doctrina;

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

/// The exit code for a command line that names no known command.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    let code = run(
        std::env::args_os().skip(1),
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    );
    ExitCode::from(code)
}

/// Runs the command that `args` names, writes its output to `stdout` and `stderr`, and returns
/// the exit code.
fn run(
    mut args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    let problem = match args.next() {
        Some(command) => match (command.to_str(), args.next()) {
            (Some("catalog"), first) => {
                return catalog::run(first.into_iter().chain(args), stdout, stderr);
            }
            (Some("new"), first) => {
                return new::run(first.into_iter().chain(args), stdout, stderr);
            }
            (Some("release"), Some(sub)) if sub == "build" => {
                return release_build::run(args, stdout, stderr);
            }
            (Some("release"), Some(sub)) if sub == "notes" => {
                return release_notes::run(args, stdout, stderr);
            }
            (Some("release"), Some(sub)) if sub == "plan" => {
                return release_plan::run(args, stdout, stderr);
            }
            (Some("release"), Some(sub)) if sub == "prepare" => {
                return release_prepare::run(args, stdout, stderr);
            }
            (Some("release"), Some(sub)) => {
                format!("unknown command `release {}`", sub.display())
            }
            (Some("release"), None) => "`release` needs a command".to_owned(),
            (Some("sync-doctrina"), first) => {
                return sync_doctrina::run(first.into_iter().chain(args), stdout, stderr);
            }
            (Some("bench"), None) => return bench::run(stdout, stderr),
            (Some("coverage"), None) => return coverage::run(stdout, stderr),
            (Some("deps"), None) => return deps::run(stdout, stderr),
            (Some("links"), None) => return links::run(stdout, stderr),
            (Some(name @ ("bench" | "coverage" | "deps" | "links")), Some(extra)) => {
                format!("unexpected argument `{}` after `{name}`", extra.display())
            }
            _ => format!("unknown command `{}`", command.display()),
        },
        None => "no command given".to_owned(),
    };
    // Ignoring a failed write is correct: with standard error gone, nothing is left to report it on.
    let _ = writeln!(
        stderr,
        "cargo xtask: {problem}\n\
         usage: cargo xtask <command>\n\
         commands:\n\
         \x20 bench            time `agenticforge list` and fail above its budget\n\
         \x20 catalog          number the catalog and write its index, or --check them\n\
         \x20 coverage         measure the tests' line and branch coverage with a pinned nightly\n\
         \x20 deps             check the packages, actions, and base images against dependencies.md\n\
         \x20 links            check the links and anchors in the Markdown files\n\
         \x20 new              write an agent or MCP server module from its template, and number it\n\
         \x20 release build    build, smoke-test, and archive the binary for one release target\n\
         \x20 release notes    print the release's notes, its version's section of CHANGELOG.md\n\
         \x20 release plan     decide whether a release workflow run is a dry run or a release\n\
         \x20 release prepare  choose the next version, and write it and its CHANGELOG.md section\n\
         \x20 sync-doctrina    copy a Doctrina checkout into catalog/doctrina/, or --check the copy\n\
         docs/subsystems/xtask.md lists the planned commands"
    );
    USAGE_ERROR
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `run` on `args` and returns its exit code and what it wrote to standard error. None of
    /// these command lines runs a command, so nothing goes to standard output.
    fn run_on(args: Vec<OsString>) -> (u8, String) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = run(args.into_iter(), &mut stdout, &mut stderr);
        assert_eq!(stdout, Vec::<u8>::new());
        (code, String::from_utf8(stderr).unwrap())
    }

    fn message(problem: &str) -> String {
        format!(
            "cargo xtask: {problem}\n\
             usage: cargo xtask <command>\n\
             commands:\n\
             \x20 bench            time `agenticforge list` and fail above its budget\n\
             \x20 catalog          number the catalog and write its index, or --check them\n\
             \x20 coverage         measure the tests' line and branch coverage with a pinned nightly\n\
             \x20 deps             check the packages, actions, and base images against dependencies.md\n\
             \x20 links            check the links and anchors in the Markdown files\n\
             \x20 new              write an agent or MCP server module from its template, and number it\n\
             \x20 release build    build, smoke-test, and archive the binary for one release target\n\
             \x20 release notes    print the release's notes, its version's section of CHANGELOG.md\n\
             \x20 release plan     decide whether a release workflow run is a dry run or a release\n\
             \x20 release prepare  choose the next version, and write it and its CHANGELOG.md section\n\
             \x20 sync-doctrina    copy a Doctrina checkout into catalog/doctrina/, or --check the copy\n\
             docs/subsystems/xtask.md lists the planned commands\n"
        )
    }

    #[test]
    fn rejects_a_missing_command_as_a_usage_error() {
        assert_eq!(run_on(vec![]), (2, message("no command given")));
    }

    #[test]
    fn rejects_an_unknown_command() {
        assert_eq!(
            run_on(vec!["publish".into()]),
            (2, message("unknown command `publish`"))
        );
    }

    #[test]
    fn rejects_a_planned_release_command_as_unknown() {
        assert_eq!(
            run_on(vec!["release".into(), "verify".into(), "--dry-run".into()]),
            (2, message("unknown command `release verify`"))
        );
    }

    #[test]
    fn passes_the_arguments_after_release_prepare_to_it() {
        assert_eq!(
            run_on(vec!["release".into(), "prepare".into(), "--check".into()]),
            (
                2,
                "cargo xtask release prepare: unexpected argument `--check`\n\
                 usage: cargo xtask release prepare [--dry-run]\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn passes_the_arguments_after_release_build_to_it() {
        assert_eq!(
            run_on(vec!["release".into(), "build".into(), "--target".into()]),
            (
                2,
                "cargo xtask release build: `--target` needs a value\n\
                 usage: cargo xtask release build --target <target> --out <dir>\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn passes_the_arguments_after_release_notes_to_it() {
        assert_eq!(
            run_on(vec!["release".into(), "notes".into(), "--check".into()]),
            (
                2,
                "cargo xtask release notes: unexpected argument `--check`\n\
                 usage: cargo xtask release notes\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn rejects_release_without_a_command() {
        assert_eq!(
            run_on(vec!["release".into()]),
            (2, message("`release` needs a command"))
        );
    }

    #[test]
    fn passes_the_arguments_after_release_plan_to_it() {
        assert_eq!(
            run_on(vec!["release".into(), "plan".into(), "--event".into()]),
            (
                2,
                "cargo xtask release plan: `--event` needs a value\n\
                 usage: cargo xtask release plan --event <event> --ref <ref>\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn rejects_an_argument_after_bench() {
        assert_eq!(
            run_on(vec!["bench".into(), "--check".into()]),
            (2, message("unexpected argument `--check` after `bench`"))
        );
    }

    #[test]
    fn rejects_an_argument_after_coverage() {
        assert_eq!(
            run_on(vec!["coverage".into(), "--check".into()]),
            (2, message("unexpected argument `--check` after `coverage`"))
        );
    }

    #[test]
    fn rejects_an_argument_after_deps() {
        assert_eq!(
            run_on(vec!["deps".into(), "--check".into()]),
            (2, message("unexpected argument `--check` after `deps`"))
        );
    }

    #[test]
    fn passes_the_arguments_after_sync_doctrina_to_it() {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let args: Vec<OsString> = vec!["sync-doctrina".into(), "--check".into()];
        let code = run(args.into_iter(), &mut stdout, &mut stderr);
        assert_eq!(
            (
                code,
                String::from_utf8(stdout).unwrap(),
                String::from_utf8(stderr).unwrap()
            ),
            (
                2,
                String::new(),
                "cargo xtask sync-doctrina: `--from <checkout>` is missing\n\
                 usage: cargo xtask sync-doctrina [--check] --from <checkout>\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn passes_the_arguments_after_catalog_to_it() {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let args: Vec<OsString> = vec!["catalog".into(), "--fix".into()];
        let code = run(args.into_iter(), &mut stdout, &mut stderr);
        assert_eq!(
            (
                code,
                String::from_utf8(stdout).unwrap(),
                String::from_utf8(stderr).unwrap()
            ),
            (
                2,
                String::new(),
                "cargo xtask catalog: unexpected argument `--fix`\n\
                 usage: cargo xtask catalog [--check | --rename <old> <new>...]\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn passes_the_arguments_after_new_to_it() {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let args: Vec<OsString> = vec!["new".into(), "agents".into(), "reviewer".into()];
        let code = run(args.into_iter(), &mut stdout, &mut stderr);
        assert_eq!(
            (
                code,
                String::from_utf8(stdout).unwrap(),
                String::from_utf8(stderr).unwrap()
            ),
            (
                2,
                String::new(),
                "cargo xtask new: unknown kind `agents`; a module is an `agent` or an \
                 `mcp-server`\n\
                 usage: cargo xtask new <agent | mcp-server> <name>\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn rejects_an_argument_after_links() {
        assert_eq!(
            run_on(vec!["links".into(), "--check".into()]),
            (2, message("unexpected argument `--check` after `links`"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn names_a_command_that_is_not_utf8_without_panicking() {
        use std::os::unix::ffi::OsStringExt;

        let command = OsString::from_vec(vec![b'd', 0xFF]);
        assert_eq!(
            run_on(vec![command]),
            (2, message("unknown command `d\u{FFFD}`"))
        );
    }

    #[cfg(windows)]
    #[test]
    fn names_a_command_that_is_not_utf16_without_panicking() {
        use std::os::windows::ffi::OsStringExt;

        let command = OsString::from_wide(&[u16::from(b'd'), 0xD800]);
        assert_eq!(
            run_on(vec![command]),
            (2, message("unknown command `d\u{FFFD}`"))
        );
    }
}
