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

//! `cargo xtask bench`: times `agenticforge list` and fails when its median wall time is over the
//! budget, as "`bench`" in `docs/subsystems/xtask.md` describes.
//!
//! It builds the release binary with Cargo, runs `agenticforge list` [`RUNS`] times, and compares
//! the median wall time of a run, from the start of the process to its exit, with [`LIMIT`], the
//! budget in `docs/00-overview.md`. The median, unlike the mean, isn't moved by the few runs that
//! something else slows down, such as a first run that reads the binary from disk.
//!
//! The limit holds on the hardware it was set for, [`HARDWARE`], so the maintainer runs the
//! command there. CI doesn't run it, because a runner's speed isn't that machine's.

use std::ffi::OsStr;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use agenticforge::formats::json::{self, Value};

use crate::repo::{self, CommandError};

/// How many times the command runs `agenticforge list`.
const RUNS: usize = 50;

/// The longest median wall time that passes: the budget in `docs/00-overview.md`, "20 ms or
/// less". A new budget is the maintainer's decision, never a way to make the command pass.
const LIMIT: Duration = Duration::from_millis(20);

/// The hardware that [`LIMIT`] was set for, which the report names: the maintainer's machine.
const HARDWARE: &str = "an Intel Core i7-11800H under Linux";

/// What messages call the build of the release binary.
const BUILD: &str = "cargo build --release";

/// What messages call one run of the binary.
const LIST: &str = "agenticforge list";

/// Builds the release binary, times `agenticforge list`, writes the report, and returns the exit
/// code: 0 when the median is within the limit, and 1 when it is over or the timing failed.
pub(crate) fn run(stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    // Cargo sets `CARGO` for the programs it runs, so `bench` builds with the same Cargo.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    run_with(repo::root(), &cargo, &mut System, stdout, stderr)
}

/// Times `agenticforge list` in the workspace at `root`, building it with `cargo` and running
/// `programs`, as [`run`] does.
fn run_with(
    root: &Path,
    cargo: &OsStr,
    programs: &mut dyn Programs,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    // Ignoring a failed write is correct: with standard error gone, nothing is left to report it on.
    let _ = writeln!(
        stderr,
        "cargo xtask bench: building the release binary, then running `{LIST}` {RUNS} times"
    );
    finish(measure(root, cargo, programs), stdout, stderr)
}

/// The programs that the command runs, so that its tests can stand in for Cargo, the binary, and
/// the clock. The command takes it as `dyn Programs`, as `coverage` does, so that its code is
/// compiled once.
trait Programs {
    /// Runs `command`, which messages call `name`, and returns what it printed on standard
    /// output, as [`repo::output`] does.
    fn output(&mut self, name: &'static str, command: &mut Command)
    -> Result<String, CommandError>;

    /// Runs `command`, which messages call `name`, and returns its wall time, from just before it
    /// starts to its exit.
    fn time(&mut self, name: &'static str, command: &mut Command)
    -> Result<Duration, CommandError>;
}

/// The programs themselves.
struct System;

impl Programs for System {
    fn output(
        &mut self,
        name: &'static str,
        command: &mut Command,
    ) -> Result<String, CommandError> {
        repo::output(name, command)
    }

    fn time(
        &mut self,
        name: &'static str,
        command: &mut Command,
    ) -> Result<Duration, CommandError> {
        // Standard output goes to the null device, so the time is the program's own and not a
        // terminal's. Standard error is kept, to report a run that fails.
        command.stdin(Stdio::null()).stdout(Stdio::null());
        let start = Instant::now();
        repo::output_bytes(name, command)?;
        Ok(start.elapsed())
    }
}

/// Why the command couldn't time `agenticforge list`.
#[derive(Debug)]
pub(crate) enum Error {
    /// The build or a run of the binary couldn't start or failed.
    Command(CommandError),
    /// A line that the build printed isn't JSON.
    Json(json::Error),
    /// A `compiler-artifact` message from the build has no `executable`, or one that is neither a
    /// string nor `null`.
    Shape,
    /// The build printed no message with the binary's path.
    NoBinary,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Command(error) => error.fmt(f),
            Error::Json(_) => write!(f, "couldn't read the output of `{BUILD}`"),
            Error::Shape => write!(
                f,
                "the output of `{BUILD}` has an `executable` that is neither a string nor null"
            ),
            Error::NoBinary => write!(f, "`{BUILD}` named no `agenticforge` binary"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // `Command` shows the command's error as its own, so its cause comes next.
            Error::Command(error) => error.source(),
            Error::Json(error) => Some(error),
            Error::Shape | Error::NoBinary => None,
        }
    }
}

impl From<CommandError> for Error {
    fn from(error: CommandError) -> Self {
        Error::Command(error)
    }
}

/// What the runs measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Times {
    median: Duration,
    fastest: Duration,
    slowest: Duration,
}

/// Builds the release binary of the workspace at `root` with `cargo`, runs `agenticforge list`
/// [`RUNS`] times, and returns what the runs measured. It stops at the first run that fails.
fn measure(root: &Path, cargo: &OsStr, programs: &mut dyn Programs) -> Result<Times, Error> {
    let messages = programs.output(
        BUILD,
        Command::new(cargo).current_dir(root).args([
            "build",
            "--release",
            "--locked",
            "--package",
            "agenticforge",
            "--bin",
            "agenticforge",
            "--message-format=json-render-diagnostics",
        ]),
    )?;
    let binary = binary(&messages)?;
    let mut times = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        times.push(programs.time(LIST, Command::new(&binary).arg("list").current_dir(root))?);
    }
    Ok(summarize(&mut times))
}

/// Finds the path of the binary in `messages`, the JSON messages that the build printed, one on
/// each line: the `executable` of the first `compiler-artifact` message that has one. The build
/// names one binary, so only its message has one; the library's `executable` is `null`.
///
/// # Errors
///
/// - [`Error::Json`] for a line that isn't JSON.
/// - [`Error::Shape`] for a `compiler-artifact` message without an `executable`, or with one that
///   is neither a string nor `null`.
/// - [`Error::NoBinary`] when no message has an `executable`.
fn binary(messages: &str) -> Result<PathBuf, Error> {
    for line in messages.lines().filter(|line| !line.is_empty()) {
        let message = json::parse(line.as_bytes()).map_err(Error::Json)?;
        if message.get("reason").and_then(Value::as_str) != Some("compiler-artifact") {
            continue;
        }
        match message.get("executable") {
            Some(Value::String(path)) => return Ok(PathBuf::from(path)),
            Some(Value::Null) => {}
            _ => return Err(Error::Shape),
        }
    }
    Err(Error::NoBinary)
}

/// Sorts `times` and returns their median, the fastest, and the slowest. With an even count, the
/// median is the mean of the two middle times. Each is zero when there are no times.
fn summarize(times: &mut [Duration]) -> Times {
    times.sort_unstable();
    let at = |index: usize| times.get(index).copied().unwrap_or_default();
    let middle = times.len() / 2;
    let median = if times.len().is_multiple_of(2) {
        // Halving the difference, not the sum, can't overflow. The times are sorted, so the
        // difference is never below zero and never saturates.
        let (lower, upper) = (at(middle.saturating_sub(1)), at(middle));
        lower + upper.saturating_sub(lower) / 2
    } else {
        at(middle)
    };
    Times {
        median,
        fastest: at(0),
        slowest: at(times.len().saturating_sub(1)),
    }
}

/// `duration` in milliseconds, rounded down to the microsecond, as in `0.519 ms`.
fn ms(duration: Duration) -> String {
    let micros = duration.as_micros();
    format!("{}.{:03} ms", micros / 1000, micros % 1000)
}

/// Writes the outcome of a run and returns its exit code.
fn finish(result: Result<Times, Error>, stdout: &mut dyn Write, stderr: &mut dyn Write) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let times = match result {
        Ok(times) => times,
        Err(error) => {
            let _ = writeln!(stderr, "cargo xtask bench: {}", repo::describe(&error));
            return 1;
        }
    };
    let _ = writeln!(
        stdout,
        "`{LIST}`, {RUNS} runs: median {}, fastest {}, slowest {}\n\
         limit: {} for the median, set for {HARDWARE} in docs/00-overview.md",
        ms(times.median),
        ms(times.fastest),
        ms(times.slowest),
        ms(LIMIT)
    );
    if times.median <= LIMIT {
        let _ = writeln!(
            stdout,
            "cargo xtask bench: passed; the median is within the limit"
        );
        0
    } else {
        let _ = writeln!(
            stderr,
            "cargo xtask bench: failed; the median, {}, is over the limit of {}; find the change \
             that made `{LIST}` slower, because a new limit is the maintainer's decision",
            ms(times.median),
            ms(LIMIT)
        );
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// The build's messages, as Cargo prints them for this package: the dependency, the library,
    /// and the binary, then the end of the build.
    const MESSAGES: &str = concat!(
        r#"{"reason":"compiler-artifact","target":{"name":"cargobay_codec"},"executable":null}"#,
        "\n",
        r#"{"reason":"compiler-artifact","target":{"name":"agenticforge"},"executable":null}"#,
        "\n",
        r#"{"reason":"compiler-artifact","target":{"name":"agenticforge"},"executable":"/t/agenticforge"}"#,
        "\n",
        r#"{"reason":"build-finished","success":true}"#,
        "\n",
    );

    /// Stands in for Cargo and the binary: it returns set messages and times, and records each
    /// command it is given.
    struct Fake {
        messages: String,
        /// The time of each run, in order.
        times: Vec<Duration>,
        /// The name of the one command that can't start, if any.
        fails: Option<&'static str>,
        calls: Vec<String>,
    }

    impl Fake {
        /// A fake whose build names the binary, and whose 50 runs take 5.0 ms down to 0.1 ms, in
        /// steps of 0.1 ms, so their median is 2.55 ms.
        fn new() -> Fake {
            Fake {
                messages: MESSAGES.to_owned(),
                times: (1..=50).rev().map(tenths_of_ms).collect(),
                fails: None,
                calls: Vec::new(),
            }
        }

        fn record(&mut self, name: &'static str, command: &Command) -> Result<(), CommandError> {
            self.calls.push(render(command));
            if self.fails == Some(name) {
                return Err(CommandError::Spawn {
                    command: name,
                    source: io::Error::new(io::ErrorKind::NotFound, "not found"),
                });
            }
            Ok(())
        }
    }

    impl Programs for Fake {
        fn output(
            &mut self,
            name: &'static str,
            command: &mut Command,
        ) -> Result<String, CommandError> {
            assert_eq!(name, BUILD);
            self.record(name, command)?;
            Ok(self.messages.clone())
        }

        fn time(
            &mut self,
            name: &'static str,
            command: &mut Command,
        ) -> Result<Duration, CommandError> {
            assert_eq!(name, LIST);
            self.record(name, command)?;
            Ok(self.times.remove(0))
        }
    }

    /// `command` on one line: its folder, its program, and its arguments. Every command that
    /// `bench` runs sets its folder, the repository root, so one without a folder fails the test.
    fn render(command: &Command) -> String {
        let dir = command
            .get_current_dir()
            .expect("every command sets its folder");
        let mut parts = vec![
            format!("in {}:", dir.display()),
            command.get_program().to_string_lossy().into_owned(),
        ];
        parts.extend(
            command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned()),
        );
        parts.join(" ")
    }

    fn tenths_of_ms(tenths: u64) -> Duration {
        Duration::from_micros(tenths * 100)
    }

    /// Runs the command with `fake` and returns its exit code, standard output, and standard
    /// error.
    fn run_on(fake: &mut Fake) -> (u8, String, String) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = run_with(
            Path::new("/repo"),
            OsStr::new("cargo"),
            fake,
            &mut stdout,
            &mut stderr,
        );
        (
            code,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    /// What the command writes on standard error before it measures anything.
    const START: &str = "cargo xtask bench: building the release binary, then running `agenticforge list` 50 times\n";

    /// The build's command line, as [`render`] writes it.
    const BUILD_CALL: &str = "in /repo: cargo build --release --locked --package agenticforge \
                              --bin agenticforge --message-format=json-render-diagnostics";

    /// A run's command line, as [`render`] writes it.
    const LIST_CALL: &str = "in /repo: /t/agenticforge list";

    #[test]
    fn builds_the_release_binary_then_runs_list_50_times_and_passes() {
        let mut fake = Fake::new();
        let mut calls = vec![BUILD_CALL.to_owned()];
        calls.extend(std::iter::repeat_n(LIST_CALL.to_owned(), 50));

        assert_eq!(
            run_on(&mut fake),
            (
                0,
                "`agenticforge list`, 50 runs: median 2.550 ms, fastest 0.100 ms, slowest \
                 5.000 ms\n\
                 limit: 20.000 ms for the median, set for an Intel Core i7-11800H under Linux \
                 in docs/00-overview.md\n\
                 cargo xtask bench: passed; the median is within the limit\n"
                    .to_owned(),
                START.to_owned()
            )
        );
        assert_eq!(fake.calls, calls);
    }

    #[test]
    fn passes_when_the_median_equals_the_limit_whatever_the_slowest_run() {
        let mut fake = Fake::new();
        fake.times = [Duration::from_millis(19), Duration::from_millis(21)]
            .into_iter()
            .flat_map(|time| std::iter::repeat_n(time, 25))
            .collect();

        let (code, stdout, stderr) = run_on(&mut fake);
        assert_eq!(code, 0);
        assert_eq!(
            stdout.lines().next(),
            Some(
                "`agenticforge list`, 50 runs: median 20.000 ms, fastest 19.000 ms, slowest 21.000 ms"
            )
        );
        assert_eq!(stderr, START);
    }

    #[test]
    fn fails_when_the_median_is_over_the_limit() {
        let mut fake = Fake::new();
        fake.times = [Duration::from_millis(20), Duration::from_micros(20_002)]
            .into_iter()
            .flat_map(|time| std::iter::repeat_n(time, 25))
            .collect();

        assert_eq!(
            run_on(&mut fake),
            (
                1,
                "`agenticforge list`, 50 runs: median 20.001 ms, fastest 20.000 ms, slowest \
                 20.002 ms\n\
                 limit: 20.000 ms for the median, set for an Intel Core i7-11800H under Linux \
                 in docs/00-overview.md\n"
                    .to_owned(),
                format!(
                    "{START}cargo xtask bench: failed; the median, 20.001 ms, is over the limit \
                     of 20.000 ms; find the change that made `agenticforge list` slower, \
                     because a new limit is the maintainer's decision\n"
                )
            )
        );
    }

    #[test]
    fn reports_a_build_that_fails_and_runs_nothing() {
        let mut fake = Fake::new();
        fake.fails = Some(BUILD);

        assert_eq!(
            run_on(&mut fake),
            (
                1,
                String::new(),
                format!(
                    "{START}cargo xtask bench: couldn't run `cargo build --release`: not found\n"
                )
            )
        );
        assert_eq!(fake.calls, [BUILD_CALL]);
    }

    #[test]
    fn reports_a_run_that_fails_and_stops_there() {
        let mut fake = Fake::new();
        fake.fails = Some(LIST);

        assert_eq!(
            run_on(&mut fake),
            (
                1,
                String::new(),
                format!("{START}cargo xtask bench: couldn't run `agenticforge list`: not found\n")
            )
        );
        assert_eq!(fake.calls, [BUILD_CALL, LIST_CALL]);
    }

    #[test]
    fn reports_a_build_that_names_no_binary() {
        let mut fake = Fake::new();
        fake.messages = r#"{"reason":"build-finished","success":true}"#.to_owned();

        assert_eq!(
            run_on(&mut fake),
            (
                1,
                String::new(),
                format!(
                    "{START}cargo xtask bench: `cargo build --release` named no `agenticforge` binary\n"
                )
            )
        );
        assert_eq!(fake.calls, [BUILD_CALL]);
    }

    #[test]
    fn finds_the_binary_after_the_library_and_other_messages() {
        assert_eq!(
            binary(&format!("\n{MESSAGES}")).unwrap(),
            PathBuf::from("/t/agenticforge")
        );
    }

    #[test]
    fn rejects_a_line_that_is_not_json() {
        let error = binary("{\"reason\":").unwrap_err();
        assert!(matches!(error, Error::Json(_)), "{error:?}");
    }

    #[test]
    fn rejects_an_executable_that_is_neither_a_string_nor_null() {
        for messages in [
            r#"{"reason":"compiler-artifact","executable":7}"#,
            r#"{"reason":"compiler-artifact"}"#,
        ] {
            let error = binary(messages).unwrap_err();
            assert!(matches!(error, Error::Shape), "{messages}: {error:?}");
        }
    }

    #[test]
    fn finds_no_binary_when_no_artifact_has_an_executable() {
        for messages in [
            "",
            r#"{"reason":"compiler-artifact","executable":null}"#,
            r#"{"reason":"build-script-executed","executable":"/t/build-script-build"}"#,
        ] {
            let error = binary(messages).unwrap_err();
            assert!(matches!(error, Error::NoBinary), "{messages}: {error:?}");
        }
    }

    #[test]
    fn summarizes_an_odd_count_by_its_middle_time() {
        let mut times = [7, 1, 3].map(tenths_of_ms);
        assert_eq!(
            summarize(&mut times),
            Times {
                median: tenths_of_ms(3),
                fastest: tenths_of_ms(1),
                slowest: tenths_of_ms(7),
            }
        );
    }

    #[test]
    fn summarizes_an_even_count_by_the_mean_of_its_two_middle_times() {
        let mut times = [Duration::from_nanos(4), Duration::from_nanos(1)];
        assert_eq!(
            summarize(&mut times),
            Times {
                median: Duration::from_nanos(2),
                fastest: Duration::from_nanos(1),
                slowest: Duration::from_nanos(4),
            }
        );
    }

    #[test]
    fn summarizes_one_time_as_all_three() {
        let time = tenths_of_ms(5);
        assert_eq!(
            summarize(&mut [time]),
            Times {
                median: time,
                fastest: time,
                slowest: time,
            }
        );
    }

    #[test]
    fn summarizes_no_times_as_zero() {
        assert_eq!(
            summarize(&mut []),
            Times {
                median: Duration::ZERO,
                fastest: Duration::ZERO,
                slowest: Duration::ZERO,
            }
        );
    }

    #[test]
    fn writes_milliseconds_rounded_down_to_the_microsecond() {
        let cases = [
            (Duration::ZERO, "0.000 ms"),
            (Duration::from_nanos(519_999), "0.519 ms"),
            (Duration::from_micros(1_002), "1.002 ms"),
            (LIMIT, "20.000 ms"),
            (Duration::from_secs(3), "3000.000 ms"),
        ];
        for (duration, text) in cases {
            assert_eq!(ms(duration), text);
        }
    }

    #[test]
    fn describes_each_error() {
        let spawn = || CommandError::Spawn {
            command: LIST,
            source: io::Error::new(io::ErrorKind::NotFound, "not found"),
        };
        let json = json::parse(b"{").unwrap_err();
        let json_message = json.to_string();
        let cases = [
            (
                Error::Command(spawn()),
                "couldn't run `agenticforge list`: not found".to_owned(),
            ),
            (
                Error::Json(json),
                format!("couldn't read the output of `cargo build --release`: {json_message}"),
            ),
            (
                Error::Shape,
                "the output of `cargo build --release` has an `executable` that is neither a \
                 string nor null"
                    .to_owned(),
            ),
            (
                Error::NoBinary,
                "`cargo build --release` named no `agenticforge` binary".to_owned(),
            ),
        ];
        for (error, message) in cases {
            assert_eq!(repo::describe(&error), message);
        }
        assert_eq!(
            Error::from(spawn()).to_string(),
            "couldn't run `agenticforge list`"
        );
    }

    #[test]
    fn the_system_runs_a_program_and_times_it() {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let version = System
            .output("cargo --version", Command::new(&cargo).arg("--version"))
            .unwrap();
        assert!(version.starts_with("cargo "), "{version}");
        let time = System
            .time("cargo --version", Command::new(&cargo).arg("--version"))
            .unwrap();
        assert!(time > Duration::ZERO);
    }

    #[test]
    fn the_system_reports_a_run_that_fails() {
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let error = System
            .time(
                "cargo",
                Command::new(cargo).arg("agenticforge-xtask-no-such-subcommand"),
            )
            .unwrap_err();
        assert!(
            matches!(
                error,
                CommandError::Failed {
                    command: "cargo",
                    ..
                }
            ),
            "{error:?}"
        );
    }
}
