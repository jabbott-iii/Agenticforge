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

//! `cargo xtask coverage`: measures how much of the workspace its tests run, as "`coverage`" in
//! `docs/subsystems/xtask.md` describes.
//!
//! It builds and runs every test of the workspace, the doctests included, with [`TOOLCHAIN`], a
//! dated nightly, because branch coverage needs `-Z coverage-options=branch`, which only a
//! nightly compiler accepts (ADR-0017). It merges the profiles that the tests write with that
//! toolchain's `llvm-profdata`, reads the counts with its `llvm-cov`, and prints line, branch,
//! region, and function coverage for each file and in total. It also writes a line-by-line HTML
//! report, and it fails when a total is below its floor in [`FLOORS`].
//!
//! Everything it writes is under `target/coverage/`. Each run first removes the profiles, the
//! doctest programs, and the HTML report of the last one, so stale files can't change the counts.
//! The build stays, so the next run compiles only what changed.

mod summary;

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use agenticforge::formats::json;

use crate::repo::{self, CommandError};
use summary::{Counts, Export, Measure, Summary};

/// The toolchain that builds and runs the instrumented tests: a dated nightly, so every run uses
/// the same compiler (ADR-0017). The `coverage` job in `.github/workflows/ci.yml` reads this line
/// with `sed` to install the toolchain, so keep it on one line, in this form.
const TOOLCHAIN: &str = "nightly-2026-12-04";

/// The lowest total that the command accepts for each measure, in whole percents: the totals of
/// task M1.10's change rounded down, the maintainer's choice on 2026-12-05 and, for branches,
/// on 2026-12-06. Raise a floor when coverage rises above it, so coverage can't slip back.
const FLOORS: [(Measure, u64); 4] = [
    (Measure::Lines, 98),
    (Measure::Branches, 85),
    (Measure::Regions, 97),
    (Measure::Functions, 98),
];

/// The compiler flags that instrument the code: `-C instrument-coverage` counts the regions,
/// and `-Z coverage-options=branch` adds a counter for each way a condition can go.
const INSTRUMENT: [&str; 2] = ["-Cinstrument-coverage", "-Zcoverage-options=branch"];

/// The folders whose files the report covers, relative to the repository root: the code of both
/// packages, the integration tests, and the agent and MCP server modules in `catalog/`, which the
/// library compiles in.
const SOURCES: [&str; 4] = ["src", "xtask/src", "tests", "catalog"];

/// The separator between flags in `CARGO_ENCODED_RUSTFLAGS` and `CARGO_ENCODED_RUSTDOCFLAGS`,
/// which keeps a path with spaces in one flag.
const FLAG_SEPARATOR: &str = "\u{1f}";

/// Measures the coverage of this repository's tests, writes the report, and returns the exit
/// code: 0 when every total meets its floor, and 1 when one doesn't or the measuring failed.
pub(crate) fn run(stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    run_with(&workspace_root(), &mut System, stdout, stderr)
}

/// Measures the coverage of the workspace at `root`, running `programs`, as [`run`] does.
fn run_with(
    root: &Path,
    programs: &mut dyn Programs,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    let layout = Layout::new(root);
    // Ignoring a failed write is correct: with standard error gone, nothing is left to report it on.
    let _ = writeln!(
        stderr,
        "cargo xtask coverage: building and running the tests with {TOOLCHAIN}"
    );
    let result = measure(root, &layout, programs);
    finish(result, &layout.html.join("index.html"), stdout, stderr)
}

/// The repository root, without the `..` that [`repo::root`] keeps, because `llvm-cov` compares
/// the folders in [`SOURCES`] with the absolute paths that the compiler recorded.
fn workspace_root() -> PathBuf {
    // `xtask` is a folder of the root, so its manifest's folder always has a parent.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap_or(repo::root()).to_path_buf()
}

/// The files and folders that the command writes, under `target/coverage/` in the repository.
struct Layout {
    /// The target folder of the instrumented build, kept between runs.
    build: PathBuf,
    /// The raw profiles that the test programs write.
    profiles: PathBuf,
    /// The doctest programs that rustdoc keeps.
    doctests: PathBuf,
    /// The merged profile.
    profdata: PathBuf,
    /// The line-by-line report.
    html: PathBuf,
}

impl Layout {
    fn new(root: &Path) -> Self {
        let dir = root.join("target").join("coverage");
        Layout {
            build: dir.join("build"),
            profiles: dir.join("profiles"),
            doctests: dir.join("doctests"),
            profdata: dir.join("coverage.profdata"),
            html: dir.join("html"),
        }
    }

    /// Removes what the last run left, except the build, and creates the folder for the
    /// profiles.
    fn clear(&self) -> Result<(), Error> {
        for dir in [&self.profiles, &self.doctests, &self.html] {
            match fs::remove_dir_all(dir) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(source) => return Err(io_error("remove", dir, source)),
            }
        }
        fs::create_dir_all(&self.profiles)
            .map_err(|source| io_error("create", &self.profiles, source))
    }
}

/// The programs that the command runs, so that its tests can stand in for the toolchain. The
/// command takes it as `dyn Programs`, so that its code is compiled once, and the coverage it
/// reports is the coverage its tests give.
trait Programs {
    /// Runs `command`, which messages call `name`, and returns what it printed on standard
    /// output, as [`repo::output`] does.
    fn output(&mut self, name: &'static str, command: &mut Command)
    -> Result<String, CommandError>;

    /// Runs `command`, which messages call `name`, with its output on this process's standard
    /// error, and returns whether it succeeded.
    fn run(&mut self, name: &'static str, command: &mut Command) -> Result<bool, CommandError>;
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

    fn run(&mut self, name: &'static str, command: &mut Command) -> Result<bool, CommandError> {
        // The tests' output goes to standard error, so standard output carries only the report.
        command
            .stdin(Stdio::null())
            .stdout(io::stderr())
            .status()
            .map(|status| status.success())
            .map_err(|source| CommandError::Spawn {
                command: name,
                source,
            })
    }
}

/// Why the command couldn't measure the coverage.
#[derive(Debug)]
pub(crate) enum Error {
    /// `rustup` couldn't run [`TOOLCHAIN`], usually because it isn't installed.
    Toolchain(CommandError),
    /// `rustc -vV` printed no `host:` line.
    NoHost,
    /// The toolchain lacks a program of its `llvm-tools` component.
    LlvmTools(PathBuf),
    /// A command gave no output to use.
    Command(CommandError),
    /// The build of the tests listed no program.
    NoPrograms,
    /// A test failed.
    TestsFailed,
    /// The tests wrote no profile to this folder.
    NoProfiles(PathBuf),
    /// A file or folder under `target/coverage/` couldn't be removed, created, or read.
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    /// What a command printed isn't JSON.
    Json {
        command: &'static str,
        source: json::Error,
    },
    /// What a command printed lacks a field the command reads, or has it with another type.
    Shape {
        command: &'static str,
        field: String,
    },
    /// `llvm-cov` found no file of the workspace in the profile.
    NoSources,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Toolchain(_) => write!(
                f,
                "couldn't run {TOOLCHAIN}, the toolchain that measures coverage; install it with \
                 `rustup toolchain install {TOOLCHAIN} --profile minimal --component llvm-tools`"
            ),
            Error::NoHost => write!(f, "`rustc -vV` printed no `host:` line"),
            Error::LlvmTools(path) => write!(
                f,
                "{TOOLCHAIN} has no {}; add it with \
                 `rustup component add llvm-tools --toolchain {TOOLCHAIN}`",
                path.display()
            ),
            Error::Command(error) => error.fmt(f),
            Error::NoPrograms => write!(f, "`{}` listed no test program", summary::BUILD),
            Error::TestsFailed => write!(f, "a test failed; its output is above"),
            Error::NoProfiles(dir) => {
                write!(
                    f,
                    "the tests wrote no coverage profile to {}",
                    dir.display()
                )
            }
            Error::Io { action, path, .. } => write!(f, "couldn't {action} {}", path.display()),
            Error::Json { command, .. } => write!(f, "couldn't read the output of `{command}`"),
            Error::Shape { command, field } => write!(
                f,
                "the output of `{command}` has no `{field}` of the expected type"
            ),
            Error::NoSources => write!(
                f,
                "`{}` found no file under src/, xtask/src/, tests/, or catalog/ in the profile",
                summary::EXPORT
            ),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Toolchain(error) => Some(error),
            // `Command` shows the command's error as its own, so its cause comes next.
            Error::Command(error) => error.source(),
            Error::Io { source, .. } => Some(source),
            Error::Json { source, .. } => Some(source),
            Error::NoHost
            | Error::LlvmTools(_)
            | Error::NoPrograms
            | Error::TestsFailed
            | Error::NoProfiles(_)
            | Error::Shape { .. }
            | Error::NoSources => None,
        }
    }
}

impl From<CommandError> for Error {
    fn from(error: CommandError) -> Self {
        Error::Command(error)
    }
}

fn io_error(action: &'static str, path: &Path, source: io::Error) -> Error {
    Error::Io {
        action,
        path: path.to_path_buf(),
        source,
    }
}

/// Builds and runs the tests of the workspace at `root` with instrumentation, writing in
/// `layout`, and reads the counts.
fn measure(root: &Path, layout: &Layout, programs: &mut dyn Programs) -> Result<Export, Error> {
    let version = programs
        .output("rustc -vV", rustup("rustc").arg("-vV"))
        .map_err(Error::Toolchain)?;
    let host = version
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .ok_or(Error::NoHost)?;
    let sysroot = programs
        .output(
            "rustc --print sysroot",
            rustup("rustc").args(["--print", "sysroot"]),
        )
        .map_err(Error::Toolchain)?;
    let tools = Path::new(sysroot.trim_end())
        .join("lib")
        .join("rustlib")
        .join(host)
        .join("bin");
    let profdata_tool = tool(&tools, "llvm-profdata")?;
    let cov_tool = tool(&tools, "llvm-cov")?;

    layout.clear()?;
    let build = programs.output(
        summary::BUILD,
        cargo_test(root, layout, host)
            .args(["--no-run", "--message-format=json-render-diagnostics"]),
    )?;
    let mut objects = summary::executables(&build)?;
    if objects.is_empty() {
        return Err(Error::NoPrograms);
    }
    let passed = programs.run(
        "cargo test",
        cargo_test(root, layout, host)
            .arg("--no-fail-fast")
            .env("LLVM_PROFILE_FILE", layout.profiles.join("%m_%p.profraw")),
    )?;
    if !passed {
        return Err(Error::TestsFailed);
    }
    objects.extend(doctests(&layout.doctests)?);
    let profiles = profiles(&layout.profiles)?;
    if profiles.is_empty() {
        return Err(Error::NoProfiles(layout.profiles.clone()));
    }

    programs.output(
        "llvm-profdata merge",
        Command::new(profdata_tool)
            .args(["merge", "--sparse", "-o"])
            .arg(&layout.profdata)
            .args(&profiles),
    )?;
    let export = programs.output(
        summary::EXPORT,
        &mut llvm_cov(
            &cov_tool,
            "export",
            &["--format=text", "--summary-only"],
            root,
            layout,
            &objects,
        ),
    )?;
    let export = summary::export(&export, root)?;
    if export.files.is_empty() {
        return Err(Error::NoSources);
    }
    let mut output_dir = OsString::from("--output-dir=");
    output_dir.push(&layout.html);
    programs.output(
        "llvm-cov show",
        &mut llvm_cov(
            &cov_tool,
            "show",
            &[
                OsStr::new("--format=html"),
                OsStr::new("--show-branches=count"),
                OsStr::new("--show-line-counts-or-regions"),
                output_dir.as_os_str(),
            ],
            root,
            layout,
            &objects,
        ),
    )?;
    Ok(export)
}

/// A command that runs `program` from [`TOOLCHAIN`]. `rustup run` sets `RUSTUP_TOOLCHAIN`, which
/// wins over `rust-toolchain.toml`, so the programs that `program` runs come from it too.
fn rustup(program: &str) -> Command {
    let mut command = Command::new("rustup");
    command.args(["run", TOOLCHAIN, program]);
    command
}

/// Returns the path of the LLVM tool `name` in `dir`, the toolchain's folder of them.
fn tool(dir: &Path, name: &str) -> Result<PathBuf, Error> {
    let path = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    if path.is_file() {
        Ok(path)
    } else {
        Err(Error::LlvmTools(path))
    }
}

/// A `cargo test` of the workspace at `root` for `host`, instrumented, with its build in
/// `layout`.
///
/// Naming the target keeps the flags away from build scripts and procedural macros, which Cargo
/// would otherwise instrument too, and which would then write profiles while the code builds.
fn cargo_test(root: &Path, layout: &Layout, host: &str) -> Command {
    let mut rustdoc_flags = OsString::new();
    for flag in INSTRUMENT
        .iter()
        .chain(&["-Zunstable-options", "--persist-doctests"])
    {
        rustdoc_flags.push(flag);
        rustdoc_flags.push(FLAG_SEPARATOR);
    }
    rustdoc_flags.push(&layout.doctests);

    let mut command = rustup("cargo");
    command
        .current_dir(root)
        .args([
            "test",
            "--workspace",
            "--locked",
            "--target",
            host,
            "--target-dir",
        ])
        .arg(&layout.build)
        // Without these, a compiler or rustdoc that the environment names would replace the
        // toolchain's.
        .env_remove("RUSTC")
        .env_remove("RUSTDOC")
        // The encoded flags win over `RUSTFLAGS`, `RUSTDOCFLAGS`, and Cargo's configuration.
        .env("CARGO_ENCODED_RUSTFLAGS", INSTRUMENT.join(FLAG_SEPARATOR))
        .env("CARGO_ENCODED_RUSTDOCFLAGS", rustdoc_flags);
    command
}

/// An `llvm-cov` command, `subcommand` with `options`, that reads the merged profile in `layout`
/// and the coverage maps in `objects`, and covers the files in [`SOURCES`].
///
/// `src/modules.rs` includes each module by a path through `src/..`, and the compiler records
/// that path as it is, so on its own `llvm-cov` finds no module under the folders in
/// [`SOURCES`]. Mapping `root` to itself with `--path-equivalence` makes it match those paths to
/// `catalog/` (LLVM-COV in `docs/specs.md`). The value is two paths split at a comma, so a `root`
/// with a comma in its path leaves the modules out of the report and keeps the rest.
fn llvm_cov(
    tool: &Path,
    subcommand: &str,
    options: &[impl AsRef<OsStr>],
    root: &Path,
    layout: &Layout,
    objects: &[PathBuf],
) -> Command {
    let mut equivalence = OsString::from("--path-equivalence=");
    equivalence.push(root);
    equivalence.push(",");
    equivalence.push(root);
    let mut command = Command::new(tool);
    command
        .arg(subcommand)
        .args(options)
        .arg(equivalence)
        .arg("--instr-profile")
        .arg(&layout.profdata);
    // The first program is a positional argument, and every other one follows `--object`.
    for (index, object) in objects.iter().enumerate() {
        if index > 0 {
            command.arg("--object");
        }
        command.arg(object);
    }
    command.args(SOURCES.map(|source| root.join(source)));
    command
}

/// Lists the doctest programs that rustdoc kept in `dir`, one in each folder, sorted.
fn doctests(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let program = format!("rust_out{}", std::env::consts::EXE_SUFFIX);
    Ok(entries(dir)?
        .into_iter()
        .map(|folder| folder.join(&program))
        .filter(|path| fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file()))
        .collect())
}

/// Lists the profiles in `dir`, the files whose names end in `.profraw`, sorted.
fn profiles(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    Ok(entries(dir)?
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "profraw")
        })
        .collect())
}

/// Lists what `dir` holds, sorted, or nothing when it doesn't exist.
fn entries(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let list = fs::read_dir(dir).and_then(|list| {
        list.map(|entry| entry.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()
    });
    match list {
        Ok(mut paths) => {
            paths.sort();
            Ok(paths)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(io_error("read", dir, source)),
    }
}

/// Writes the outcome of a run, which put its HTML report at `html`, and returns its exit code.
fn finish(
    result: Result<Export, Error>,
    html: &Path,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let export = match result {
        Ok(export) => export,
        Err(error) => {
            let _ = writeln!(stderr, "cargo xtask coverage: {}", repo::describe(&error));
            return 1;
        }
    };
    let floors = FLOORS
        .iter()
        .map(|(measure, floor)| format!("{} {floor}%", measure.key()))
        .collect::<Vec<_>>()
        .join(", ");
    let _ = write!(
        stdout,
        "{}\nfloors: {floors}\nline by line: {}\n",
        table(&export),
        html.display()
    );
    let mut below = 0;
    for &(measure, floor) in &FLOORS {
        let counts = export.totals.get(measure);
        if !counts.meets(floor) {
            below += 1;
            let _ = writeln!(
                stderr,
                "cargo xtask coverage: {} coverage, {} ({} of {}), is below its floor of {floor}%",
                measure.name(),
                percent(counts),
                counts.covered,
                counts.count
            );
        }
    }
    if below == 0 {
        let _ = writeln!(
            stdout,
            "cargo xtask coverage: passed; every total meets its floor"
        );
        0
    } else {
        let _ = writeln!(
            stderr,
            "cargo xtask coverage: failed; add tests for the code that the HTML report shows \
             unrun, or ask the maintainer to change a floor"
        );
        1
    }
}

/// The report's table: a row for each file and one for the totals, with the covered count, the
/// total count, and the percent for each measure.
fn table(export: &Export) -> String {
    let row = |name: &str, summary: Summary| -> Vec<String> {
        let mut cells = vec![name.to_owned()];
        cells.extend(Measure::ALL.iter().map(|&measure| {
            let counts = summary.get(measure);
            format!("{}/{} {}", counts.covered, counts.count, percent(counts))
        }));
        cells
    };
    let mut rows = vec![
        std::iter::once("file")
            .chain(Measure::ALL.iter().map(|measure| measure.key()))
            .map(str::to_owned)
            .collect::<Vec<_>>(),
    ];
    rows.extend(
        export
            .files
            .iter()
            .map(|(file, summary)| row(file, *summary)),
    );
    rows.push(row("total", export.totals));

    let mut widths = [0; 5];
    for cells in &rows {
        for (width, cell) in widths.iter_mut().zip(cells) {
            *width = (*width).max(cell.chars().count());
        }
    }
    let mut text = String::new();
    for cells in &rows {
        // The file names align left, and the counts right.
        let line = cells
            .iter()
            .zip(&widths)
            .enumerate()
            .map(|(column, (cell, &width))| {
                if column == 0 {
                    format!("{cell:<width$}")
                } else {
                    format!("{cell:>width$}")
                }
            })
            .collect::<Vec<_>>()
            .join("  ");
        text.push_str(&line);
        text.push('\n');
    }
    text
}

/// The percent that `counts` covers, rounded down to hundredths, or `-` when there is nothing
/// to cover.
fn percent(counts: Counts) -> String {
    match counts.hundredths() {
        Some(hundredths) => format!("{}.{:02}%", hundredths / 100, hundredths % 100),
        None => "-".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::TempDir;

    const HOST: &str = "x86_64-unknown-linux-gnu";
    const EXE: &str = std::env::consts::EXE_SUFFIX;

    /// Stands in for `rustup`, Cargo, and the LLVM tools: it returns set outputs, writes what an
    /// instrumented test run would, and records each command it is given.
    struct Fake {
        root: PathBuf,
        version: String,
        build: String,
        export: String,
        passes: bool,
        writes_profile: bool,
        writes_doctests: bool,
        /// The name of the one command that can't start, if any.
        fails: Option<&'static str>,
        calls: Vec<String>,
    }

    impl Fake {
        /// A fake whose every command succeeds, with a sysroot in `dir` that holds the LLVM
        /// tools, two test programs, and an export of two files in `dir`.
        fn new(dir: &TempDir) -> Fake {
            for name in ["llvm-profdata", "llvm-cov"] {
                dir.write(&format!("sysroot/lib/rustlib/{HOST}/bin/{name}{EXE}"), "");
            }
            let files = [("src/lib.rs", 1, 2), ("tests/cli.rs", 3, 3)]
                .map(|(file, covered, count)| {
                    format!(
                        r#"{{"filename":{},"summary":{}}}"#,
                        json_string(&dir.0.join(file)),
                        summary_json(covered, count)
                    )
                })
                .join(",");
            Fake {
                root: dir.0.clone(),
                version: format!("rustc 1.102.0-nightly\nbinary: rustc\nhost: {HOST}\n"),
                build: concat!(
                    r#"{"reason":"compiler-artifact","executable":"/t/tests-1"}"#,
                    "\n",
                    r#"{"reason":"compiler-artifact","executable":"/t/agenticforge"}"#,
                    "\n",
                    r#"{"reason":"build-finished","success":true}"#,
                    "\n",
                )
                .to_owned(),
                export: format!(
                    r#"{{"data":[{{"files":[{files}],"totals":{}}}],"type":"llvm.coverage.json.export","version":"3.1.0"}}"#,
                    summary_json(4, 5)
                ),
                passes: true,
                writes_profile: true,
                writes_doctests: true,
                fails: None,
                calls: Vec::new(),
            }
        }

        fn record(&mut self, name: &'static str, command: &Command) -> Result<(), CommandError> {
            self.calls.push(render(command, &self.root));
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
            self.record(name, command)?;
            Ok(match name {
                "rustc -vV" => self.version.clone(),
                "rustc --print sysroot" => format!("{}\n", self.root.join("sysroot").display()),
                summary::BUILD => self.build.clone(),
                summary::EXPORT => self.export.clone(),
                "llvm-profdata merge" | "llvm-cov show" => String::new(),
                _ => panic!("unexpected command `{name}`"),
            })
        }

        fn run(&mut self, name: &'static str, command: &mut Command) -> Result<bool, CommandError> {
            self.record(name, command)?;
            let layout = Layout::new(&self.root);
            if self.writes_profile {
                fs::write(layout.profiles.join("123_456.profraw"), "").unwrap();
            }
            // Only the `.profraw` files are profiles, and only a folder's `rust_out` is a
            // doctest program.
            fs::write(layout.profiles.join("notes.txt"), "").unwrap();
            if self.writes_doctests {
                for folder in ["merged_doctest_2024_0", "src_lib_rs_12_0", "empty"] {
                    fs::create_dir_all(layout.doctests.join(folder)).unwrap();
                }
                for folder in ["merged_doctest_2024_0", "src_lib_rs_12_0"] {
                    let program = layout.doctests.join(folder).join(format!("rust_out{EXE}"));
                    fs::write(program, "").unwrap();
                }
                fs::write(layout.doctests.join("stray"), "").unwrap();
            }
            Ok(self.passes)
        }
    }

    /// `path` as a JSON string.
    fn json_string(path: &Path) -> String {
        json::to_string_compact(&json::Value::String(path.to_string_lossy().into_owned()))
    }

    /// The JSON of counts with `covered` of `count` for every measure.
    fn summary_json(covered: u64, count: u64) -> String {
        let measures = Measure::ALL
            .iter()
            .map(|measure| {
                format!(
                    r#""{}":{{"count":{count},"covered":{covered},"percent":0.0}}"#,
                    measure.key()
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("{{{measures}}}")
    }

    /// `command` on one line: its folder, its environment changes sorted by name, its program,
    /// and its arguments, with `root` written as `<root>`, `/` between folders, and `|` for the
    /// flag separator.
    fn render(command: &Command, root: &Path) -> String {
        let root = root.to_string_lossy().replace('\\', "/");
        let text = |value: &OsStr| {
            value
                .to_string_lossy()
                .replace('\\', "/")
                .replace(&root, "<root>")
                .replace(FLAG_SEPARATOR, "|")
        };
        let mut parts = Vec::new();
        if let Some(dir) = command.get_current_dir() {
            parts.push(format!("in {}:", text(dir.as_os_str())));
        }
        let mut envs: Vec<_> = command.get_envs().collect();
        envs.sort_by_key(|&(key, _)| key);
        parts.extend(envs.into_iter().map(|(key, value)| match value {
            Some(value) => format!("{}={}", text(key), text(value)),
            None => format!("-{}", text(key)),
        }));
        parts.push(text(command.get_program()));
        parts.extend(command.get_args().map(text));
        parts.join(" ")
    }

    fn measure_with(dir: &TempDir, fake: &mut dyn Programs) -> Result<Export, Error> {
        measure(&dir.0, &Layout::new(&dir.0), fake)
    }

    fn counts(covered: u64, count: u64) -> Counts {
        Counts { covered, count }
    }

    fn uniform(covered: u64, count: u64) -> Summary {
        Summary::new(
            counts(covered, count),
            counts(covered, count),
            counts(covered, count),
            counts(covered, count),
        )
    }

    #[test]
    fn measures_the_workspace_with_the_pinned_toolchain() {
        let dir = TempDir::new("coverage-measures");
        let mut fake = Fake::new(&dir);
        let export = measure_with(&dir, &mut fake).unwrap();
        assert_eq!(
            export,
            Export {
                files: vec![
                    ("src/lib.rs".to_owned(), uniform(1, 2)),
                    ("tests/cli.rs".to_owned(), uniform(3, 3)),
                ],
                totals: uniform(4, 5),
            }
        );

        let tools = format!("<root>/sysroot/lib/rustlib/{HOST}/bin");
        let cargo = "in <root>: \
             CARGO_ENCODED_RUSTDOCFLAGS=-Cinstrument-coverage|-Zcoverage-options=branch|\
             -Zunstable-options|--persist-doctests|<root>/target/coverage/doctests \
             CARGO_ENCODED_RUSTFLAGS=-Cinstrument-coverage|-Zcoverage-options=branch";
        let test = format!(
            "rustup run {TOOLCHAIN} cargo test --workspace --locked --target {HOST} \
             --target-dir <root>/target/coverage/build"
        );
        let objects = format!(
            "--path-equivalence=<root>,<root> \
             --instr-profile <root>/target/coverage/coverage.profdata /t/tests-1 \
             --object /t/agenticforge \
             --object <root>/target/coverage/doctests/merged_doctest_2024_0/rust_out{EXE} \
             --object <root>/target/coverage/doctests/src_lib_rs_12_0/rust_out{EXE} \
             <root>/src <root>/xtask/src <root>/tests <root>/catalog"
        );
        assert_eq!(
            fake.calls,
            [
                format!("rustup run {TOOLCHAIN} rustc -vV"),
                format!("rustup run {TOOLCHAIN} rustc --print sysroot"),
                format!(
                    "{cargo} -RUSTC -RUSTDOC {test} --no-run --message-format=json-render-diagnostics"
                ),
                format!(
                    "{cargo} LLVM_PROFILE_FILE=<root>/target/coverage/profiles/%m_%p.profraw \
                     -RUSTC -RUSTDOC {test} --no-fail-fast"
                ),
                format!(
                    "{tools}/llvm-profdata{EXE} merge --sparse -o \
                     <root>/target/coverage/coverage.profdata \
                     <root>/target/coverage/profiles/123_456.profraw"
                ),
                format!("{tools}/llvm-cov{EXE} export --format=text --summary-only {objects}"),
                format!(
                    "{tools}/llvm-cov{EXE} show --format=html --show-branches=count \
                     --show-line-counts-or-regions --output-dir=<root>/target/coverage/html \
                     {objects}"
                ),
            ]
        );
    }

    #[test]
    fn removes_what_the_last_run_left_but_keeps_the_build() {
        let dir = TempDir::new("coverage-clears");
        dir.write("target/coverage/profiles/old.profraw", "");
        dir.write(&format!("target/coverage/doctests/old/rust_out{EXE}"), "");
        dir.write("target/coverage/html/index.html", "");
        dir.write("target/coverage/build/kept", "");
        let mut fake = Fake::new(&dir);
        measure_with(&dir, &mut fake).unwrap();

        let layout = Layout::new(&dir.0);
        assert!(!layout.profiles.join("old.profraw").exists());
        assert!(!layout.doctests.join("old").exists());
        assert!(!layout.html.exists());
        assert!(layout.build.join("kept").exists());
        assert!(fake.calls[4].ends_with("/target/coverage/profiles/123_456.profraw"));
    }

    #[test]
    fn measures_a_workspace_without_doctests() {
        let dir = TempDir::new("coverage-no-doctests");
        let mut fake = Fake::new(&dir);
        fake.writes_doctests = false;
        measure_with(&dir, &mut fake).unwrap();
        assert!(
            fake.calls[5].contains(
                "/t/tests-1 --object /t/agenticforge <root>/src <root>/xtask/src <root>/tests \
                 <root>/catalog"
            ),
            "{}",
            fake.calls[5]
        );
    }

    #[test]
    fn announces_the_toolchain_then_prints_the_report() {
        let dir = TempDir::new("coverage-run");
        let mut fake = Fake::new(&dir);
        fake.export = format!(
            r#"{{"data":[{{"files":[{{"filename":{},"summary":{}}}],"totals":{}}}],"type":"llvm.coverage.json.export"}}"#,
            json_string(&dir.0.join("src/lib.rs")),
            summary_json(5, 5),
            summary_json(5, 5)
        );
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = run_with(&dir.0, &mut fake, &mut stdout, &mut stderr);
        let export = Export {
            files: vec![("src/lib.rs".to_owned(), uniform(5, 5))],
            totals: uniform(5, 5),
        };
        assert_eq!(
            (
                code,
                String::from_utf8(stdout).unwrap(),
                String::from_utf8(stderr).unwrap()
            ),
            (
                0,
                format!(
                    "{}\nfloors: lines 98%, branches 85%, regions 97%, functions 98%\n\
                     line by line: {}\n\
                     cargo xtask coverage: passed; every total meets its floor\n",
                    table(&export),
                    Layout::new(&dir.0).html.join("index.html").display()
                ),
                format!("cargo xtask coverage: building and running the tests with {TOOLCHAIN}\n"),
            )
        );
    }

    #[test]
    fn finds_the_workspace_root_without_a_parent_component() {
        let root = workspace_root();
        assert!(root.join("Cargo.toml").is_file());
        assert!(root.join("xtask").join("Cargo.toml").is_file());
        assert!(
            !root
                .components()
                .any(|part| part == std::path::Component::ParentDir),
            "{}",
            root.display()
        );
    }

    #[test]
    fn system_returns_what_a_program_prints() {
        let mut git = Command::new("git");
        git.arg("--version");
        let output = System.output("git --version", &mut git).unwrap();
        assert!(output.starts_with("git version "), "{output}");
    }

    #[test]
    fn system_reports_whether_a_program_succeeded() {
        // `git diff --quiet --no-index` prints nothing, and exits with 0 when two files match.
        let dir = TempDir::new("coverage-system");
        dir.write("a", "same");
        dir.write("b", "same");
        dir.write("c", "other");
        let diff = |other: &str| {
            let mut git = Command::new("git");
            git.args(["diff", "--quiet", "--no-index", "--"])
                .arg(dir.0.join("a"))
                .arg(dir.0.join(other));
            System.run("git diff", &mut git).unwrap()
        };
        assert!(diff("b"));
        assert!(!diff("c"));
    }

    #[test]
    fn system_reports_a_program_that_cannot_start() {
        let mut command = Command::new("agenticforge-xtask-no-such-program");
        let error = System.run("no such program", &mut command).unwrap_err();
        assert!(
            matches!(&error, CommandError::Spawn { command: "no such program", source }
                if source.kind() == io::ErrorKind::NotFound),
            "{error:?}"
        );
    }

    #[test]
    fn advises_installing_the_toolchain_when_rustup_cannot_run_it() {
        for step in ["rustc -vV", "rustc --print sysroot"] {
            let dir = TempDir::new("coverage-toolchain");
            let mut fake = Fake::new(&dir);
            fake.fails = Some(step);
            let error = measure_with(&dir, &mut fake).unwrap_err();
            assert!(
                matches!(&error, Error::Toolchain(CommandError::Spawn { command, .. }) if *command == step),
                "{error:?}"
            );
        }
    }

    #[test]
    fn fails_when_rustc_names_no_host() {
        let dir = TempDir::new("coverage-host");
        let mut fake = Fake::new(&dir);
        fake.version = "rustc 1.102.0-nightly\n".to_owned();
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(matches!(error, Error::NoHost), "{error:?}");
        assert_eq!(fake.calls.len(), 1);
    }

    #[test]
    fn advises_adding_llvm_tools_when_a_tool_is_missing() {
        let dir = TempDir::new("coverage-tools");
        let mut fake = Fake::new(&dir);
        let tools = dir.0.join(format!("sysroot/lib/rustlib/{HOST}/bin"));
        fs::remove_file(tools.join(format!("llvm-cov{EXE}"))).unwrap();
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(
            matches!(&error, Error::LlvmTools(path) if *path == tools.join(format!("llvm-cov{EXE}"))),
            "{error:?}"
        );
        assert!(!dir.0.join("target").exists());
    }

    #[test]
    fn fails_when_a_command_cannot_run() {
        for step in [
            summary::BUILD,
            "cargo test",
            "llvm-profdata merge",
            summary::EXPORT,
            "llvm-cov show",
        ] {
            let dir = TempDir::new("coverage-command");
            let mut fake = Fake::new(&dir);
            fake.fails = Some(step);
            let error = measure_with(&dir, &mut fake).unwrap_err();
            assert!(
                matches!(&error, Error::Command(CommandError::Spawn { command, .. }) if *command == step),
                "{error:?}"
            );
        }
    }

    #[test]
    fn fails_when_the_build_lists_no_program() {
        let dir = TempDir::new("coverage-programs");
        let mut fake = Fake::new(&dir);
        fake.build = r#"{"reason":"build-finished","success":true}"#.to_owned();
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(matches!(error, Error::NoPrograms), "{error:?}");
    }

    #[test]
    fn fails_when_a_test_fails() {
        let dir = TempDir::new("coverage-tests");
        let mut fake = Fake::new(&dir);
        fake.passes = false;
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(matches!(error, Error::TestsFailed), "{error:?}");
        assert_eq!(fake.calls.len(), 4);
    }

    #[test]
    fn fails_when_the_tests_write_no_profile() {
        let dir = TempDir::new("coverage-profiles");
        let mut fake = Fake::new(&dir);
        fake.writes_profile = false;
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(
            matches!(&error, Error::NoProfiles(path) if *path == Layout::new(&dir.0).profiles),
            "{error:?}"
        );
    }

    #[test]
    fn fails_when_the_export_names_no_file() {
        let dir = TempDir::new("coverage-sources");
        let mut fake = Fake::new(&dir);
        fake.export = format!(
            r#"{{"data":[{{"files":[],"totals":{}}}],"type":"llvm.coverage.json.export"}}"#,
            summary_json(0, 0)
        );
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(matches!(error, Error::NoSources), "{error:?}");
        assert_eq!(fake.calls.len(), 6);
    }

    #[test]
    fn fails_when_the_export_is_not_one() {
        let dir = TempDir::new("coverage-export");
        let mut fake = Fake::new(&dir);
        fake.export = "{}".to_owned();
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(
            matches!(&error, Error::Shape { command: summary::EXPORT, field } if field == "type"),
            "{error:?}"
        );
    }

    #[test]
    fn fails_when_the_folder_for_profiles_cannot_be_made() {
        let dir = TempDir::new("coverage-folder");
        // A file where the folders should be. Which step fails, removing or creating, depends on
        // the operating system, so the test checks only where.
        dir.write("target", "");
        let mut fake = Fake::new(&dir);
        let error = measure_with(&dir, &mut fake).unwrap_err();
        assert!(
            matches!(&error, Error::Io { path, .. } if path.starts_with(dir.0.join("target"))),
            "{error:?}"
        );
    }

    /// A [`Fake`] whose test run leaves a file where rustdoc keeps the doctests.
    struct FileForDoctests(Fake);

    impl Programs for FileForDoctests {
        fn output(
            &mut self,
            name: &'static str,
            command: &mut Command,
        ) -> Result<String, CommandError> {
            self.0.output(name, command)
        }

        fn run(&mut self, name: &'static str, command: &mut Command) -> Result<bool, CommandError> {
            let passed = self.0.run(name, command)?;
            let doctests = Layout::new(&self.0.root).doctests;
            fs::remove_dir_all(&doctests).unwrap();
            fs::write(&doctests, "").unwrap();
            Ok(passed)
        }
    }

    #[test]
    fn fails_when_the_doctests_folder_cannot_be_read() {
        let dir = TempDir::new("coverage-doctests");
        let mut programs = FileForDoctests(Fake::new(&dir));
        let error = measure(&dir.0, &Layout::new(&dir.0), &mut programs).unwrap_err();
        assert!(
            matches!(&error, Error::Io { action: "read", path, .. } if *path == Layout::new(&dir.0).doctests),
            "{error:?}"
        );
    }

    /// Runs `finish` on `result` and returns its exit code, standard output, and standard error.
    fn finish_on(result: Result<Export, Error>) -> (u8, String, String) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = finish(
            result,
            Path::new("/repo/target/coverage/html/index.html"),
            &mut stdout,
            &mut stderr,
        );
        (
            code,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    const TABLE: &str = "\
file                     lines        branches           regions       functions
src/lib.rs     223/223 100.00%           0/0 -   250/250 100.00%   39/39 100.00%
tests/cli.rs    101/139 72.66%     9/10 90.00%    110/131 83.96%   14/14 100.00%
total         7652/7795 98.16%  626/726 86.22%  9033/9249 97.66%  954/973 98.04%
";

    fn export(totals: Summary) -> Export {
        Export {
            files: vec![
                (
                    "src/lib.rs".to_owned(),
                    Summary::new(
                        counts(223, 223),
                        counts(0, 0),
                        counts(250, 250),
                        counts(39, 39),
                    ),
                ),
                (
                    "tests/cli.rs".to_owned(),
                    Summary::new(
                        counts(101, 139),
                        counts(9, 10),
                        counts(110, 131),
                        counts(14, 14),
                    ),
                ),
            ],
            totals,
        }
    }

    #[test]
    fn prints_the_report_and_passes_when_every_total_meets_its_floor() {
        let totals = Summary::new(
            counts(7652, 7795),
            counts(626, 726),
            counts(9033, 9249),
            counts(954, 973),
        );
        let (code, stdout, stderr) = finish_on(Ok(export(totals)));
        assert_eq!(code, 0);
        assert_eq!(
            stdout,
            format!(
                "{TABLE}\nfloors: lines 98%, branches 85%, regions 97%, functions 98%\n\
                 line by line: /repo/target/coverage/html/index.html\n\
                 cargo xtask coverage: passed; every total meets its floor\n"
            )
        );
        assert_eq!(stderr, "");
    }

    #[test]
    fn fails_and_names_each_total_below_its_floor() {
        let totals = Summary::new(
            counts(7639, 7795),
            counts(616, 726),
            counts(8971, 9249),
            counts(954, 973),
        );
        let (code, _, stderr) = finish_on(Ok(export(totals)));
        assert_eq!(code, 1);
        assert_eq!(
            stderr,
            "cargo xtask coverage: line coverage, 97.99% (7639 of 7795), is below its floor of 98%\n\
             cargo xtask coverage: branch coverage, 84.84% (616 of 726), is below its floor of 85%\n\
             cargo xtask coverage: region coverage, 96.99% (8971 of 9249), is below its floor of 97%\n\
             cargo xtask coverage: failed; add tests for the code that the HTML report shows unrun, \
             or ask the maintainer to change a floor\n"
        );
    }

    #[test]
    fn reports_an_error_without_a_report() {
        let (code, stdout, stderr) = finish_on(Err(Error::NoHost));
        assert_eq!(
            (code, stdout.as_str(), stderr.as_str()),
            (
                1,
                "",
                "cargo xtask coverage: `rustc -vV` printed no `host:` line\n"
            )
        );
    }

    #[test]
    fn describes_each_error() {
        let spawn = || CommandError::Spawn {
            command: "rustc -vV",
            source: io::Error::new(io::ErrorKind::NotFound, "not found"),
        };
        let cases = [
            (
                Error::Toolchain(spawn()),
                format!(
                    "couldn't run {TOOLCHAIN}, the toolchain that measures coverage; install it \
                     with `rustup toolchain install {TOOLCHAIN} --profile minimal --component \
                     llvm-tools`: couldn't run `rustc -vV`: not found"
                ),
            ),
            (
                Error::LlvmTools(PathBuf::from("/sysroot/bin/llvm-cov")),
                format!(
                    "{TOOLCHAIN} has no /sysroot/bin/llvm-cov; add it with `rustup component add \
                     llvm-tools --toolchain {TOOLCHAIN}`"
                ),
            ),
            (
                Error::Command(spawn()),
                "couldn't run `rustc -vV`: not found".to_owned(),
            ),
            (
                Error::NoPrograms,
                "`cargo test --no-run` listed no test program".to_owned(),
            ),
            (
                Error::TestsFailed,
                "a test failed; its output is above".to_owned(),
            ),
            (
                Error::NoProfiles(PathBuf::from("/repo/target/coverage/profiles")),
                "the tests wrote no coverage profile to /repo/target/coverage/profiles".to_owned(),
            ),
            (
                io_error(
                    "remove",
                    Path::new("/repo/target/coverage/html"),
                    io::Error::new(io::ErrorKind::PermissionDenied, "denied"),
                ),
                "couldn't remove /repo/target/coverage/html: denied".to_owned(),
            ),
            (
                Error::Json {
                    command: summary::EXPORT,
                    source: json::parse(b"").unwrap_err(),
                },
                format!(
                    "couldn't read the output of `llvm-cov export`: {}",
                    json::parse(b"").unwrap_err()
                ),
            ),
            (
                Error::Shape {
                    command: summary::EXPORT,
                    field: "data[].totals.lines".to_owned(),
                },
                "the output of `llvm-cov export` has no `data[].totals.lines` of the expected type"
                    .to_owned(),
            ),
            (
                Error::NoSources,
                "`llvm-cov export` found no file under src/, xtask/src/, tests/, or catalog/ in the \
                 profile"
                    .to_owned(),
            ),
        ];
        for (error, message) in cases {
            assert_eq!(repo::describe(&error), message);
        }
    }
}
