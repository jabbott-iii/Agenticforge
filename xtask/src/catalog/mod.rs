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

//! `cargo xtask catalog`: numbers the catalog's entries in the register, `catalog/numbers.txt`,
//! and writes the generated index, `src/catalog/index.rs`, and the list of modules,
//! `src/modules.rs`, or checks them, as "Entries and numbers", "Summaries", and "The generated
//! index" in `docs/subsystems/catalog.md` and "Versions" in `docs/subsystems/modules.md`
//! describe (ADR-0005, entry numbers never change and are never reused).
//!
//! - `cargo xtask catalog` reads the Doctrina copy in `catalog/doctrina/`, the agent and MCP
//!   server modules in `catalog/agents/` and `catalog/mcp-servers/` ([`module`]), and the
//!   register ([`register`]). It gives each new entry the next number, retires each entry that
//!   left the catalog, and gives a returning entry its number back. Each `--rename <old> <new>`
//!   keeps the number of an entry that was renamed. It then writes the register, the index
//!   ([`index`]), and the list of modules, each only when it differs.
//! - `cargo xtask catalog --check` writes nothing. It fails when the register, the index, or the
//!   list of modules differs from what the command would write, when a number in the register on
//!   `origin/main` is gone from the register or belongs to another entry, or when a module
//!   changed since `origin/main` without a version above the one it had there.

mod index;
mod module;
mod register;
mod summary;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

use crate::front_matter::{self, Value};
use crate::repo::{self, CommandError, list};
use crate::sync_doctrina::checkout::fits_catalog;
use crate::sync_doctrina::compare::read_copy;
use crate::sync_doctrina::{self, COPY, DOCTRINA, SOURCE};
use module::{MODULES_RS, Modules, Unbumped};
pub(crate) use module::{ModuleProblem, is_module_name, module_kinds};
use register::{Change, Kind, Line, Moved, Register, Rename, Status};

/// The register, from the repository root.
const NUMBERS: &str = "catalog/numbers.txt";

/// The generated index, from the repository root.
const INDEX: &str = "src/catalog/index.rs";

/// The branch whose register `--check` compares with. A pull request is checked against the
/// `main` it would merge into, so CI's `catalog` job fetches it.
const BASE: &str = "origin/main";

/// The exit code for a command line that `catalog` can't use.
const USAGE_ERROR: u8 = 2;

/// Whether a run writes the register and the index or only checks them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Write,
    Check,
}

/// What the catalog holds for an entry: its summary; for a rule, the patterns of its `paths`
/// front matter; its files, each as its path in the entry and its path from the repository root;
/// and for an agent, the `description` in the front matter of its `agent.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    summary: Summary,
    paths: Vec<String>,
    files: Vec<(String, String)>,
    description: Option<String>,
}

/// Where an entry's summary comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Summary {
    /// A rule's or a skill's summary, which the catalog reads from Doctrina.
    Text(String),
    /// A module's, which its `mod.rs` gives, so the index reads it from there.
    Module,
}

/// The catalog's entries, by kind and name.
type Catalog = BTreeMap<(Kind, String), Found>;

/// Why `catalog` couldn't number the catalog or check it.
#[derive(Debug)]
pub(crate) enum Error {
    /// The Doctrina copy couldn't be read.
    Copy(sync_doctrina::Error),
    /// A file in the Doctrina copy that the catalog can't hold.
    Unexpected(String),
    /// A path that should be a file is something else, such as a symbolic link.
    NotAFile(String),
    /// A path that should be a folder is something else, such as a symbolic link.
    NotAFolder(String),
    /// A module's folder, or a file in it, that `docs/subsystems/modules.md` doesn't allow.
    Module {
        path: String,
        problem: ModuleProblem,
    },
    /// An agent and an MCP server have this name.
    SharedName(String),
    /// A file in the Doctrina copy isn't UTF-8 text.
    NotUtf8(String),
    /// The Doctrina copy has no `SOURCE`, `LICENSE`, or `README.md`.
    Missing(String),
    /// `SOURCE` isn't Doctrina's URL and a commit hash on one line.
    Source,
    /// A rule's or a skill's front matter is outside the subset that [`front_matter`] reads.
    FrontMatter {
        file: String,
        source: front_matter::Error,
    },
    /// A rule's `paths` front matter isn't a list of patterns that the `AGENTS.md` block can show.
    Paths { file: String, problem: PathsProblem },
    /// An entry has no summary.
    Summary { kind: Kind, name: String },
    /// A register isn't one that [`Register::parse`] reads.
    Register {
        file: String,
        source: register::ParseError,
    },
    /// A `--rename` that doesn't name exactly one renamed entry.
    Rename(Rename),
    /// The register on [`BASE`] couldn't be read.
    NoBase(CommandError),
    /// The module files that changed since [`BASE`] couldn't be listed, or a module's
    /// `CHANGELOG.md` there couldn't be read.
    Changes(CommandError),
    /// The register or the index couldn't be read.
    Read { file: String, source: io::Error },
    /// The register or the index couldn't be written.
    Write { file: String, source: io::Error },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Copy(error) => error.fmt(f),
            Error::Unexpected(file) => write!(
                f,
                "the catalog can't hold {file}: {COPY}/ holds {SOURCE}, LICENSE, README.md, \
                 rules/<name>.md, and skills/<name>/; run `cargo xtask sync-doctrina` to rewrite it"
            ),
            Error::NotAFile(file) => write!(
                f,
                "{file} isn't a file; it may be a symbolic link, which the catalog never reads"
            ),
            Error::NotAFolder(path) => write!(
                f,
                "{path} isn't a folder; it may be a symbolic link, which the catalog never follows"
            ),
            Error::Module { path, problem } => problem.describe(f, path),
            Error::SharedName(name) => write!(
                f,
                "an agent and an MCP server are both named {name}; rename one of them, because \
                 `agenticforge mcp <name>` finds a module's server by its name"
            ),
            Error::NotUtf8(file) => write!(f, "{file} isn't UTF-8 text"),
            Error::Missing(file) => write!(
                f,
                "the catalog has no {file}; run `cargo xtask sync-doctrina` to copy Doctrina"
            ),
            Error::Source => write!(
                f,
                "{COPY}/{SOURCE} isn't one line with Doctrina's URL and a commit hash; run \
                 `cargo xtask sync-doctrina` to rewrite it"
            ),
            Error::FrontMatter { file, .. } => {
                write!(f, "couldn't read the front matter of {file}")
            }
            Error::Paths { file, problem } => match problem {
                PathsProblem::NotAList => write!(
                    f,
                    "the `paths` front matter of {file} isn't a list; write each glob pattern as \
                     an item of its own"
                ),
                PathsProblem::Pattern(pattern) => write!(
                    f,
                    "the `AGENTS.md` block can't show the `paths` pattern {pattern:?} in {file}: \
                     a pattern holds printable ASCII other than a backtick and `|`, and doesn't \
                     start or end with a space"
                ),
            },
            Error::Summary { kind, name } => write!(
                f,
                "{kind} {name} has no summary: a rule needs text after the colon of its bullet in \
                 the \"Rules\" list of README.md, or a first paragraph, and a skill needs a \
                 `description` in its front matter"
            ),
            Error::Register { file, source } => {
                write!(f, "{file}:{}: {}", source.line, source.problem)
            }
            Error::Rename(Rename { old, new }) => write!(
                f,
                "`--rename {old} {new}` needs one entry named {old} in {NUMBERS} that left the \
                 catalog, and an entry of the same kind named {new} that has no number yet"
            ),
            Error::NoBase(_) => write!(
                f,
                "couldn't read {NUMBERS} on {BASE}, which `--check` compares with; fetch it with \
                 `git fetch origin main`, then check again"
            ),
            Error::Changes(_) => write!(
                f,
                "couldn't compare the modules with {BASE}, which `--check` does to find each \
                 module that changed without a new version; fetch it with `git fetch origin \
                 main`, then check again"
            ),
            Error::Read { file, .. } => write!(f, "couldn't read {file}"),
            Error::Write { file, .. } => write!(f, "couldn't write {file}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // `Copy` shows the copy's error as its own, so its cause comes next.
            Error::Copy(error) => error.source(),
            Error::FrontMatter { source, .. } => Some(source),
            Error::NoBase(source) | Error::Changes(source) => Some(source),
            Error::Read { source, .. } | Error::Write { source, .. } => Some(source),
            Error::Unexpected(_)
            | Error::NotAFile(_)
            | Error::NotAFolder(_)
            | Error::Module { .. }
            | Error::SharedName(_)
            | Error::NotUtf8(_)
            | Error::Missing(_)
            | Error::Source
            | Error::Paths { .. }
            | Error::Summary { .. }
            | Error::Register { .. }
            | Error::Rename(_) => None,
        }
    }
}

/// Lets the tests compare an error with the one they expect, whole. `io::Error` and
/// `CommandError` have no `PartialEq`, so two errors are equal when their debug forms are.
#[cfg(test)]
impl PartialEq for Error {
    fn eq(&self, other: &Self) -> bool {
        format!("{self:?}") == format!("{other:?}")
    }
}

/// What a run found: how many entries and retired numbers the register holds, what changed in
/// it, which of the generated files differ from what the command writes, and, for `--check`,
/// each number that moved since [`BASE`] and each module that changed since then without a new
/// version.
#[derive(Debug, PartialEq, Eq)]
struct Report {
    entries: usize,
    retired: usize,
    changes: Vec<Change>,
    stale: Vec<&'static str>,
    moved: Vec<Moved>,
    unbumped: Vec<Unbumped>,
}

/// The generated files, in the order the command writes them.
const GENERATED: [&str; 3] = [NUMBERS, INDEX, MODULES_RS];

/// Numbers the catalog or checks it as the command line `args` asks, writes the result, and
/// returns the exit code: 0 when the files were written or match, 1 when they differ or the run
/// failed, and 2 for a command line it can't use.
pub(crate) fn run(
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    run_in(repo::root(), args, stdout, stderr)
}

/// Runs `catalog` for the repository at `root`.
pub(crate) fn run_in(
    root: &Path,
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let (mode, renames) = match parse_args(args) {
        Ok(parsed) => parsed,
        Err(problem) => {
            let _ = writeln!(
                stderr,
                "cargo xtask catalog: {problem}\n\
                 usage: cargo xtask catalog [--check | --rename <old> <new>...]"
            );
            return USAGE_ERROR;
        }
    };
    let report = match catalog(root, mode, &renames) {
        Ok(report) => report,
        Err(error) => {
            let _ = writeln!(stderr, "cargo xtask catalog: {}", repo::describe(&error));
            return 1;
        }
    };
    let counts = format!("entries: {}, retired: {}", report.entries, report.retired);
    let changes = report.changes.iter().map(ToString::to_string);
    match mode {
        Mode::Write => {
            for change in changes {
                let _ = writeln!(stdout, "cargo xtask catalog: {change}");
            }
            let _ = if report.stale.is_empty() {
                writeln!(
                    stdout,
                    "cargo xtask catalog: {} already match the catalog; {counts}",
                    list(&GENERATED)
                )
            } else {
                writeln!(
                    stdout,
                    "cargo xtask catalog: wrote {}; {counts}, changes: {}",
                    list(&report.stale),
                    report.changes.len()
                )
            };
            0
        }
        Mode::Check
            if report.stale.is_empty() && report.moved.is_empty() && report.unbumped.is_empty() =>
        {
            let _ = writeln!(
                stdout,
                "cargo xtask catalog: passed; {} match the catalog, every number on {BASE} keeps \
                 its entry, and every module that changed since then has a new version; {counts}",
                list(&GENERATED)
            );
            0
        }
        Mode::Check => {
            let stale = report
                .stale
                .iter()
                .map(|file| format!("{file} differs from what `cargo xtask catalog` would write"));
            let moved = report.moved.iter().map(describe_moved);
            let unbumped = report.unbumped.iter().map(ToString::to_string);
            for line in changes.chain(stale).chain(moved).chain(unbumped) {
                let _ = writeln!(stderr, "cargo xtask catalog: {line}");
            }
            let _ = writeln!(
                stderr,
                "cargo xtask catalog: failed; problems: {}. `cargo xtask catalog` rewrites the \
                 files, a number keeps its entry for life (ADR-0005), and a module that changed \
                 needs a new version (ADR-0007)",
                report.stale.len() + report.moved.len() + report.unbumped.len()
            );
            1
        }
    }
}

/// Says which entry a number had on [`BASE`], and what became of it.
fn describe_moved(moved: &Moved) -> String {
    let Moved { base, now } = moved;
    let was = format!(
        "number {} is {} {} on {BASE}",
        base.number, base.kind, base.name
    );
    match now {
        Some(now) => format!("{was} but {} {} here", now.kind, now.name),
        None => format!("{was} but isn't in {NUMBERS}"),
    }
}

/// Reads the command line: `--check`, or any number of `--rename <old> <new>`.
fn parse_args(mut args: impl Iterator<Item = OsString>) -> Result<(Mode, Vec<Rename>), String> {
    let (mut mode, mut renames) = (Mode::Write, Vec::new());
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--check") if mode == Mode::Write => mode = Mode::Check,
            Some("--check") => return Err("`--check` is given twice".to_owned()),
            Some("--rename") => {
                let (Some(old), Some(new)) = (args.next(), args.next()) else {
                    return Err("`--rename` needs the old name and the new name".to_owned());
                };
                renames.push(Rename {
                    old: old.to_string_lossy().into_owned(),
                    new: new.to_string_lossy().into_owned(),
                });
            }
            _ => return Err(format!("unexpected argument `{}`", arg.display())),
        }
    }
    if mode == Mode::Check && !renames.is_empty() {
        return Err("`--rename` changes the register, so it can't go with `--check`".to_owned());
    }
    Ok((mode, renames))
}

/// What the generated files would be: the register as it is, the modules, each generated file
/// as the command would write it, with what changed, and which of the files differ.
struct Plan {
    current: Register,
    modules: Modules,
    report: Report,
    files: [(&'static str, String); 3],
}

/// Numbers the catalog under `root`, or checks it, as `mode` says.
fn catalog(root: &Path, mode: Mode, renames: &[Rename]) -> Result<Report, Error> {
    let Plan {
        current,
        modules,
        mut report,
        files,
    } = plan(root, renames)?;
    match mode {
        Mode::Check => {
            report.moved = history(root, &current)?;
            report.unbumped = module::unbumped(root, &modules)?;
        }
        Mode::Write => {
            for (file, text) in &files {
                if report.stale.contains(file) {
                    write_text(root, file, text)?;
                }
            }
        }
    }
    Ok(report)
}

/// Works out the generated files for the catalog under `root`, with `renames` applied, and
/// compares them with the files there, without writing anything.
fn plan(root: &Path, renames: &[Rename]) -> Result<Plan, Error> {
    let (commit, catalog, modules) = read_catalog(root)?;
    let numbers = read_text(root, NUMBERS)?;
    let current = match &numbers {
        Some(text) => Register::parse(text).map_err(|source| Error::Register {
            file: NUMBERS.to_owned(),
            source,
        })?,
        None => Register::default(),
    };
    let names: BTreeSet<(Kind, String)> = catalog.keys().cloned().collect();
    let (register, changes) = register::assign(&current, &names, renames).map_err(Error::Rename)?;
    let files = [
        (NUMBERS, register.to_text()),
        (INDEX, write_index(&commit, &catalog, &register)),
        (MODULES_RS, write_modules(&catalog, &register)),
    ];
    let index = read_text(root, INDEX)?;
    let modules_rs = read_text(root, MODULES_RS)?;
    let stale = [
        (NUMBERS, &numbers),
        (INDEX, &index),
        (MODULES_RS, &modules_rs),
    ]
    .into_iter()
    .zip(&files)
    .filter(|((_, now), (_, new))| now.as_deref() != Some(new.as_str()))
    .map(|((file, _), _)| file)
    .collect();
    let retired = register
        .lines
        .iter()
        .filter(|line| line.status == Status::Retired)
        .count();
    Ok(Plan {
        current,
        modules,
        report: Report {
            entries: register.lines.len() - retired,
            retired,
            changes,
            stale,
            moved: Vec::new(),
            unbumped: Vec::new(),
        },
        files,
    })
}

/// Returns the generated files under `root` that differ from what `cargo xtask catalog` would
/// write, in the order the command writes them, without writing anything. Unlike `--check`, it
/// reads only the working tree, not Git, so it needs no `origin/main`. `cargo xtask release plan`
/// refuses a run when any differs (task M5.1).
pub(crate) fn stale(root: &Path) -> Result<Vec<&'static str>, Error> {
    Ok(plan(root, &[])?.report.stale)
}

/// Returns the register's lines of the entries in `catalog`, each with what the catalog holds
/// for it, in the order of their numbers. A number whose entry isn't in `catalog` is left out.
fn numbered<'a>(catalog: &'a Catalog, register: &'a Register) -> Vec<(&'a Line, &'a Found)> {
    register
        .lines
        .iter()
        .filter(|line| line.status == Status::Active)
        .filter_map(|line| {
            catalog
                .get(&(line.kind, line.name.clone()))
                .map(|found| (line, found))
        })
        .collect()
}

/// Returns the index for `catalog`, a copy of Doctrina at `commit` and the modules, with the
/// numbers that `register` gives. A number whose entry isn't in `catalog` is left out.
fn write_index(commit: &str, catalog: &Catalog, register: &Register) -> String {
    let retired: Vec<&Line> = register
        .lines
        .iter()
        .filter(|line| line.status == Status::Retired)
        .collect();
    let entries = numbered(catalog, register);
    index::write(commit, &format!("{COPY}/LICENSE"), &entries, &retired)
}

/// Returns `src/modules.rs` for the modules in `catalog`, with the numbers that `register` gives.
/// A module without a number is left out.
fn write_modules(catalog: &Catalog, register: &Register) -> String {
    let lines: Vec<&Line> = numbered(catalog, register)
        .into_iter()
        .map(|(line, _)| line)
        .collect();
    module::write(&lines)
}

/// Returns the index for `copy`, the files that `cargo xtask sync-doctrina` is about to write in
/// the Doctrina copy, by their path in the copy, and the modules under `root`, with the numbers
/// of the register under `root` as it is. It numbers nothing: an entry that the register doesn't
/// number yet stays out of the index until `cargo xtask catalog` numbers it, and so does a
/// numbered entry whose files the copy no longer has, until `cargo xtask catalog` retires its
/// number. So the library, which embeds every file the index names, still compiles after a sync
/// that removes one.
///
/// Returns `None` when `root` has no index to keep in step, or when its index already matches.
pub(crate) fn refreshed_index(
    root: &Path,
    copy: &BTreeMap<String, String>,
) -> Result<Option<String>, Error> {
    let Some(index) = read_text(root, INDEX)? else {
        return Ok(None);
    };
    let (commit, mut catalog) = catalog_of(copy)?;
    catalog.extend(found_of(module::read_modules(root)?));
    let register = match read_text(root, NUMBERS)? {
        Some(text) => Register::parse(&text).map_err(|source| Error::Register {
            file: NUMBERS.to_owned(),
            source,
        })?,
        None => Register::default(),
    };
    let refreshed = write_index(&commit, &catalog, &register);
    Ok((refreshed != index).then_some(refreshed))
}

/// Writes `text`, from [`refreshed_index`], to the index under `root`.
pub(crate) fn write_refreshed_index(root: &Path, text: &str) -> Result<(), Error> {
    write_text(root, INDEX, text)
}

/// Reads the Doctrina copy and the modules under `root`, and returns the commit that `SOURCE`
/// records, the catalog's entries, each with its summary and files, and the modules.
fn read_catalog(root: &Path) -> Result<(String, Catalog, Modules), Error> {
    let mut texts = BTreeMap::new();
    for (path, bytes) in read_copy(root).map_err(Error::Copy)? {
        let file = format!("{COPY}/{path}");
        if path != SOURCE && !fits_catalog(&path) {
            return Err(Error::Unexpected(file));
        }
        let bytes = bytes.ok_or_else(|| Error::NotAFile(file.clone()))?;
        let text = String::from_utf8(bytes).map_err(|_| Error::NotUtf8(file))?;
        texts.insert(path, text);
    }
    let (commit, mut catalog) = catalog_of(&texts)?;
    let modules = module::read_modules(root)?;
    catalog.extend(found_of(modules.clone()));
    Ok((commit, catalog, modules))
}

/// Returns what the catalog holds for each of `modules`.
fn found_of(modules: Modules) -> impl Iterator<Item = ((Kind, String), Found)> {
    modules.into_iter().map(|(key, module)| (key, module.found))
}

/// Returns the commit that `SOURCE` records and the rules and skills of `texts`, the files of a
/// Doctrina copy by their path in the copy, each with its summary and files.
fn catalog_of(texts: &BTreeMap<String, String>) -> Result<(String, Catalog), Error> {
    let needed = |path: &str| {
        texts
            .get(path)
            .ok_or_else(|| Error::Missing(format!("{COPY}/{path}")))
    };
    let commit = parse_source(needed(SOURCE)?)?;
    let rule_summaries = summary::readme_rules(needed("README.md")?);
    // The index embeds the license, so it must be there too.
    needed("LICENSE")?;
    let mut catalog = Catalog::new();
    for (path, text) in texts {
        let source = format!("{COPY}/{path}");
        match path.splitn(3, '/').collect::<Vec<_>>().as_slice() {
            ["rules", file] => {
                let name = file.trim_end_matches(".md");
                let summary =
                    Summary::Text(rule_summaries.get(name).cloned().unwrap_or_else(|| {
                        summary::first_sentence(&summary::first_paragraph(text))
                    }));
                let paths = rule_paths(&source, text)?;
                let files = vec![((*file).to_owned(), source)];
                catalog.insert(
                    (Kind::Rule, name.to_owned()),
                    Found {
                        summary,
                        paths,
                        files,
                        description: None,
                    },
                );
            }
            ["skills", skill, inner] => {
                let found = catalog
                    .entry((Kind::Skill, (*skill).to_owned()))
                    .or_insert_with(|| Found {
                        summary: Summary::Text(String::new()),
                        paths: Vec::new(),
                        files: Vec::new(),
                        description: None,
                    });
                if *inner == "SKILL.md" {
                    found.summary = Summary::Text(skill_summary(&source, text)?);
                }
                found.files.push(((*inner).to_owned(), source));
            }
            _ => {}
        }
    }
    let unsummarized = Summary::Text(String::new());
    if let Some(((kind, name), _)) = catalog
        .iter()
        .find(|(_, found)| found.summary == unsummarized)
    {
        return Err(Error::Summary {
            kind: *kind,
            name: name.clone(),
        });
    }
    Ok((commit, catalog))
}

/// Reads the commit hash from `text`, the contents of `SOURCE`.
fn parse_source(text: &str) -> Result<String, Error> {
    text.strip_prefix(DOCTRINA)
        .and_then(|rest| rest.strip_prefix(' '))
        .and_then(|rest| rest.strip_suffix('\n'))
        .filter(|commit| {
            matches!(commit.len(), 40 | 64)
                && commit
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        })
        .map(str::to_owned)
        .ok_or(Error::Source)
}

/// Returns the patterns of the `paths` front matter of `text`, the rule at `file`, in the order
/// the rule gives them, or none when it has no `paths`.
///
/// The `AGENTS.md` block shows each pattern in a code span in a Markdown table, so a pattern must
/// be printable ASCII with no backtick or `|`, and can't start or end with a space. Claude Code
/// also reads `paths` as one string of patterns separated by commas, which Doctrina doesn't use,
/// so a string is refused.
fn rule_paths(file: &str, text: &str) -> Result<Vec<String>, Error> {
    let refuse = |problem| Error::Paths {
        file: file.to_owned(),
        problem,
    };
    let parsed = parse_front_matter(file, text)?;
    let patterns = match parsed.as_ref().and_then(|parsed| parsed.get("paths")) {
        None => return Ok(Vec::new()),
        Some(Value::List(patterns)) => patterns,
        Some(Value::Text(_) | Value::Map(_)) => return Err(refuse(PathsProblem::NotAList)),
    };
    match patterns.iter().find(|pattern| !shows_in_the_block(pattern)) {
        Some(pattern) => Err(refuse(PathsProblem::Pattern(pattern.clone()))),
        None => Ok(patterns.clone()),
    }
}

/// Whether `pattern` can be shown in a code span in a Markdown table cell as it is: it isn't
/// empty; it holds only printable ASCII other than a backtick, which would end the span, and
/// `|`, which would end the cell; and it doesn't start or end with a space, which a code span
/// can drop.
fn shows_in_the_block(pattern: &str) -> bool {
    !pattern.is_empty()
        && !pattern.starts_with(' ')
        && !pattern.ends_with(' ')
        && pattern
            .bytes()
            .all(|byte| matches!(byte, b' '..=b'~') && !matches!(byte, b'`' | b'|'))
}

/// Why a rule's `paths` front matter was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PathsProblem {
    /// `paths` is a string or a map, not a list.
    NotAList,
    /// This pattern is empty, starts or ends with a space, or holds a character that the
    /// `AGENTS.md` block can't show.
    Pattern(String),
}

/// Reads the front matter of `text`, the file at `file`.
fn parse_front_matter(file: &str, text: &str) -> Result<Option<front_matter::FrontMatter>, Error> {
    front_matter::parse(text).map_err(|source| Error::FrontMatter {
        file: file.to_owned(),
        source,
    })
}

/// Returns the first sentence of the `description` in the front matter of `text`, the skill's
/// `SKILL.md` at `file`, or nothing when it has none.
fn skill_summary(file: &str, text: &str) -> Result<String, Error> {
    let parsed = parse_front_matter(file, text)?;
    Ok(
        match parsed.as_ref().and_then(|parsed| parsed.get("description")) {
            Some(Value::Text(description)) => summary::first_sentence(description),
            _ => String::new(),
        },
    )
}

/// Returns each number of the register on [`BASE`] that `now` gives to another entry or no
/// longer holds. A register that isn't on [`BASE`] yet has no numbers to keep.
fn history(root: &Path, now: &Register) -> Result<Vec<Moved>, Error> {
    let mut list = git(root);
    list.args(["ls-tree", BASE, "--", NUMBERS]);
    if repo::output("git ls-tree", &mut list)
        .map_err(Error::NoBase)?
        .is_empty()
    {
        return Ok(Vec::new());
    }
    let mut show = git(root);
    show.arg("show").arg(format!("{BASE}:{NUMBERS}"));
    let text = repo::output("git show", &mut show).map_err(Error::NoBase)?;
    let base = Register::parse(&text).map_err(|source| Error::Register {
        file: format!("{BASE}:{NUMBERS}"),
        source,
    })?;
    Ok(register::moved(&base, now))
}

/// Returns a `git` command for the repository at `root`.
fn git(root: &Path) -> Command {
    let mut git = Command::new("git");
    git.arg("-C").arg(root);
    git
}

/// Reads `file`, from `root`, or returns `None` when it doesn't exist. It refuses a symbolic link
/// instead of following it.
fn read_text(root: &Path, file: &str) -> Result<Option<String>, Error> {
    let path = root.join(file);
    let read_error = |source| Error::Read {
        file: file.to_owned(),
        source,
    };
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(read_error(error)),
        Ok(metadata) if !metadata.is_file() => Err(Error::NotAFile(file.to_owned())),
        Ok(_) => fs::read_to_string(&path).map(Some).map_err(read_error),
    }
}

/// Writes `text` to `file`, from `root`, creating its folder when it has none.
fn write_text(root: &Path, file: &str, text: &str) -> Result<(), Error> {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap_or(root))
        .and_then(|()| fs::write(&path, text))
        .map_err(|source| Error::Write {
            file: file.to_owned(),
            source,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::TempDir;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    /// The files of the fixture's catalog. The README's "Rules" list describes `writing` but not
    /// `rust`, whose summary comes from its first paragraph.
    fn files() -> [(&'static str, String); 7] {
        [
            (
                "catalog/doctrina/SOURCE",
                format!("https://github.com/jabbott-iii/Doctrina {COMMIT}\n"),
            ),
            ("catalog/doctrina/LICENSE", "MIT License\n".to_owned()),
            (
                "catalog/doctrina/README.md",
                "# Doctrina\n\n## Rules\n\n\
                 - [`rules/writing.md`](rules/writing.md): how to write. It covers prose.\n\n\
                 ## Skills\n"
                    .to_owned(),
            ),
            (
                "catalog/doctrina/rules/rust.md",
                "---\npaths:\n  - \"**/*.rs\"\n---\n\n# Rust\n\nThese rules cover Rust. More.\n"
                    .to_owned(),
            ),
            (
                "catalog/doctrina/rules/writing.md",
                "# Writing\n\nWrite plainly.\n".to_owned(),
            ),
            (
                "catalog/doctrina/skills/next-task/SKILL.md",
                "---\nname: next-task\ndescription: \"Work the next task. Then report.\"\n---\n\n\
                 # Next task\n"
                    .to_owned(),
            ),
            (
                "catalog/doctrina/skills/next-task/references/steps.md",
                "Steps.\n".to_owned(),
            ),
        ]
    }

    /// The register that the first run writes for [`files`].
    const NUMBERED: &str = "# Written by `cargo xtask catalog`. Never edit by hand.\n\
                            1 rule rust\n\
                            2 rule writing\n\
                            3 skill next-task\n";

    /// A repository root with the catalog of [`files`], in a temporary folder of the test's own.
    struct Fixture {
        dir: TempDir,
    }

    impl Fixture {
        fn new(test: &str) -> Fixture {
            let fixture = Fixture {
                dir: TempDir::new(&format!("catalog-{test}")),
            };
            for (file, text) in files() {
                fixture.dir.write(file, text);
            }
            fixture
        }

        fn root(&self) -> &Path {
            &self.dir.0
        }

        fn write(&self, file: &str, text: impl AsRef<[u8]>) {
            self.dir.write(file, text);
        }

        fn read(&self, file: &str) -> String {
            fs::read_to_string(self.root().join(file)).unwrap()
        }

        fn remove(&self, file: &str) {
            fs::remove_file(self.root().join(file)).unwrap();
        }

        fn catalog(&self, mode: Mode, renames: &[Rename]) -> Result<Report, Error> {
            catalog(self.root(), mode, renames)
        }

        /// Runs `git` in the fixture, away from the user's and the system's settings.
        fn git(&self, args: &[&str]) {
            let output = Command::new("git")
                .arg("-C")
                .arg(self.root())
                .args([
                    "-c",
                    "user.name=Fixture",
                    "-c",
                    "user.email=fixture@example.com",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", self.root().join("no-gitconfig"))
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        /// Commits the fixture as it is, and makes the commit `origin/main`.
        fn commit_as_base(&self) {
            self.git(&["init", "-q"]);
            self.git(&["add", "-A"]);
            self.git(&["commit", "-q", "--no-verify", "-m", "base"]);
            self.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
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

    fn numbered(number: usize, kind: Kind, name: &str) -> Change {
        Change::Numbered {
            number,
            kind,
            name: name.to_owned(),
        }
    }

    fn rename(old: &str, new: &str) -> Rename {
        Rename {
            old: old.to_owned(),
            new: new.to_owned(),
        }
    }

    fn line(number: usize, status: Status, kind: Kind, name: &str) -> Line {
        Line {
            number,
            status,
            kind,
            name: name.to_owned(),
            was: None,
        }
    }

    #[test]
    fn numbers_the_catalog_and_writes_the_register_and_the_index() {
        let fixture = Fixture::new("first");
        let report = fixture.catalog(Mode::Write, &[]).unwrap();
        assert_eq!(
            report,
            Report {
                entries: 3,
                retired: 0,
                changes: vec![
                    numbered(1, Kind::Rule, "rust"),
                    numbered(2, Kind::Rule, "writing"),
                    numbered(3, Kind::Skill, "next-task"),
                ],
                stale: vec![NUMBERS, INDEX, MODULES_RS],
                moved: vec![],
                unbumped: vec![],
            }
        );
        assert_eq!(fixture.read(NUMBERS), NUMBERED);
        let index = fixture.read(INDEX);
        let body = index.split_once("\n/// Every entry").unwrap().1;
        assert_eq!(
            body,
            " in the catalog, in the order of their numbers.
pub static ENTRIES: &[Entry] = &[
    Entry {
        number: 1,
        kind: Kind::Rule,
        name: \"rust\",
        summary: \"These rules cover Rust\",
        paths: &[\"**/*.rs\"],
        files: &[File {
            path: \"rust.md\",
            text: include_str!(\"../../catalog/doctrina/rules/rust.md\"),
        }],
    },
    Entry {
        number: 2,
        kind: Kind::Rule,
        name: \"writing\",
        summary: \"how to write\",
        paths: &[],
        files: &[File {
            path: \"writing.md\",
            text: include_str!(\"../../catalog/doctrina/rules/writing.md\"),
        }],
    },
    Entry {
        number: 3,
        kind: Kind::Skill,
        name: \"next-task\",
        summary: \"Work the next task\",
        paths: &[],
        files: &[
            File {
                path: \"SKILL.md\",
                text: include_str!(\"../../catalog/doctrina/skills/next-task/SKILL.md\"),
            },
            File {
                path: \"references/steps.md\",
                text: include_str!(\"../../catalog/doctrina/skills/next-task/references/steps.md\"),
            },
        ],
    },
];

/// Every retired number, in order, with the entry it belonged to. A retired number is
/// never given to another entry.
pub static RETIRED: &[Retired] = &[];

/// Every agent's description, from the front matter of its `agent.md`, in the order of the
/// agents' numbers.
pub static DESCRIPTIONS: &[Description] = &[];
"
        );
        assert!(index.contains(&format!(
            "pub const DOCTRINA_COMMIT: &str = \"{COMMIT}\";\n"
        )));
        assert!(index.contains(
            "pub const DOCTRINA_LICENSE: &str = include_str!(\"../../catalog/doctrina/LICENSE\");\n"
        ));
    }

    #[test]
    fn writes_nothing_when_the_register_and_the_index_match() {
        let fixture = Fixture::new("current");
        fixture.catalog(Mode::Write, &[]).unwrap();
        let unchanged = Report {
            entries: 3,
            retired: 0,
            changes: vec![],
            stale: vec![],
            moved: vec![],
            unbumped: vec![],
        };
        assert_eq!(fixture.catalog(Mode::Write, &[]).unwrap(), unchanged);
    }

    #[test]
    fn numbers_a_new_entry_after_the_highest_and_retires_one_that_left() {
        let fixture = Fixture::new("later");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.remove("catalog/doctrina/rules/writing.md");
        fixture.write("catalog/doctrina/rules/go.md", "# Go\n\nWrite Go.\n");
        let report = fixture.catalog(Mode::Write, &[]).unwrap();
        assert_eq!(
            (report.entries, report.retired, report.changes),
            (
                3,
                1,
                vec![
                    Change::Retired {
                        number: 2,
                        kind: Kind::Rule,
                        name: "writing".to_owned()
                    },
                    numbered(4, Kind::Rule, "go"),
                ]
            )
        );
        assert_eq!(
            fixture.read(NUMBERS),
            "# Written by `cargo xtask catalog`. Never edit by hand.\n\
             1 rule rust\n\
             2 retired rule writing\n\
             3 skill next-task\n\
             4 rule go\n"
        );
        assert!(fixture.read(INDEX).ends_with(
            "pub static RETIRED: &[Retired] = &[Retired {\n    number: 2,\n    kind: Kind::Rule,\n    \
             name: \"writing\",\n}];\n\n\
             /// Every agent's description, from the front matter of its `agent.md`, in the order of the\n\
             /// agents' numbers.\n\
             pub static DESCRIPTIONS: &[Description] = &[];\n"
        ));
    }

    #[test]
    fn keeps_the_number_of_an_entry_renamed_with_rename() {
        let fixture = Fixture::new("rename");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.remove("catalog/doctrina/rules/writing.md");
        fixture.write(
            "catalog/doctrina/rules/prose.md",
            "# Prose\n\nWrite prose.\n",
        );
        let renames = [rename("writing", "prose")];
        let report = fixture.catalog(Mode::Write, &renames).unwrap();
        assert_eq!(
            report.changes,
            [Change::Renamed {
                number: 2,
                kind: Kind::Rule,
                old: "writing".to_owned(),
                new: "prose".to_owned()
            }]
        );
        assert_eq!(
            fixture.read(NUMBERS),
            NUMBERED.replace("2 rule writing", "2 rule prose was writing")
        );
        assert_eq!(
            fixture.catalog(Mode::Write, &renames).unwrap_err(),
            Error::Rename(rename("writing", "prose"))
        );
    }

    #[test]
    fn check_passes_when_everything_matches_and_writes_nothing() {
        let fixture = Fixture::new("check-pass");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.commit_as_base();
        let report = fixture.catalog(Mode::Check, &[]).unwrap();
        assert_eq!(
            report,
            Report {
                entries: 3,
                retired: 0,
                changes: vec![],
                stale: vec![],
                moved: vec![],
                unbumped: vec![],
            }
        );
    }

    #[test]
    fn check_reports_each_stale_file_and_writes_nothing() {
        let fixture = Fixture::new("check-stale");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.commit_as_base();
        let index = fixture.read(INDEX);
        fixture.write("catalog/doctrina/rules/go.md", "# Go\n\nWrite Go.\n");
        let report = fixture.catalog(Mode::Check, &[]).unwrap();
        assert_eq!(
            (report.changes, report.stale, report.moved),
            (
                vec![numbered(4, Kind::Rule, "go")],
                vec![NUMBERS, INDEX],
                vec![]
            )
        );
        assert_eq!(
            (fixture.read(NUMBERS), fixture.read(INDEX)),
            (NUMBERED.to_owned(), index)
        );
    }

    #[test]
    fn lists_the_stale_generated_files_without_git_or_writing() {
        let fixture = Fixture::new("stale");
        fixture.catalog(Mode::Write, &[]).unwrap();
        assert_eq!(stale(fixture.root()).unwrap(), Vec::<&str>::new());
        let index = fixture.read(INDEX);
        fixture.write("catalog/doctrina/rules/go.md", "# Go\n\nWrite Go.\n");
        fixture.remove(MODULES_RS);
        assert_eq!(
            stale(fixture.root()).unwrap(),
            vec![NUMBERS, INDEX, MODULES_RS]
        );
        assert_eq!(
            (
                fixture.read(NUMBERS),
                fixture.read(INDEX),
                fixture.root().join(MODULES_RS).exists()
            ),
            (NUMBERED.to_owned(), index, false)
        );
        fixture.remove("catalog/doctrina/SOURCE");
        assert_eq!(
            stale(fixture.root()).unwrap_err(),
            Error::Missing("catalog/doctrina/SOURCE".to_owned())
        );
    }

    #[test]
    fn check_fails_when_a_number_changes_or_is_reused_since_the_base() {
        let fixture = Fixture::new("check-moved");
        fixture.write("catalog/doctrina/rules/go.md", "# Go\n\nWrite Go.\n");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.remove("catalog/doctrina/rules/go.md");
        fixture.catalog(Mode::Write, &[]).unwrap();
        // On the base, go has 1, retired, rust 2, writing 3, and next-task 4.
        fixture.commit_as_base();
        // Here the retired 1 goes to a new rule, cpp, and rust and writing trade numbers.
        fixture.write("catalog/doctrina/rules/cpp.md", "# C++\n\nWrite C++.\n");
        fixture.write(
            NUMBERS,
            "1 rule cpp\n2 rule writing\n3 rule rust\n4 skill next-task\n",
        );
        let report = fixture.catalog(Mode::Check, &[]).unwrap();
        assert_eq!(
            report.moved,
            [
                Moved {
                    base: line(1, Status::Retired, Kind::Rule, "go"),
                    now: Some(line(1, Status::Active, Kind::Rule, "cpp")),
                },
                Moved {
                    base: line(2, Status::Active, Kind::Rule, "rust"),
                    now: Some(line(2, Status::Active, Kind::Rule, "writing")),
                },
                Moved {
                    base: line(3, Status::Active, Kind::Rule, "writing"),
                    now: Some(line(3, Status::Active, Kind::Rule, "rust")),
                },
            ]
        );
        assert_eq!(
            describe_moved(&report.moved[0]),
            "number 1 is rule go on origin/main but rule cpp here"
        );
        // A number that is gone from the register fails too.
        fixture.write(NUMBERS, "1 retired rule go\n");
        let report = fixture.catalog(Mode::Check, &[]).unwrap();
        let moved: Vec<String> = report.moved.iter().map(describe_moved).collect();
        assert_eq!(
            moved,
            [
                "number 2 is rule rust on origin/main but isn't in catalog/numbers.txt",
                "number 3 is rule writing on origin/main but isn't in catalog/numbers.txt",
                "number 4 is skill next-task on origin/main but isn't in catalog/numbers.txt",
            ]
        );
    }

    #[test]
    fn check_has_nothing_to_compare_when_the_base_has_no_register() {
        let fixture = Fixture::new("check-new");
        fixture.commit_as_base();
        let report = fixture.catalog(Mode::Check, &[]).unwrap();
        assert_eq!(
            (report.stale, report.moved, report.unbumped),
            (vec![NUMBERS, INDEX, MODULES_RS], vec![], vec![])
        );
    }

    #[test]
    fn check_needs_the_base_branch() {
        let fixture = Fixture::new("check-no-base");
        fixture.catalog(Mode::Write, &[]).unwrap();
        let error = fixture.catalog(Mode::Check, &[]).unwrap_err();
        assert!(
            matches!(
                &error,
                Error::NoBase(CommandError::Failed {
                    command: "git ls-tree",
                    ..
                })
            ),
            "{error:?}"
        );
    }

    #[test]
    fn check_refuses_a_register_on_the_base_that_it_cannot_read() {
        let fixture = Fixture::new("check-bad-base");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.write(NUMBERS, "1 rule rust\n1 rule writing\n");
        fixture.commit_as_base();
        fixture.write(NUMBERS, NUMBERED);
        assert_eq!(
            fixture.catalog(Mode::Check, &[]).unwrap_err(),
            Error::Register {
                file: "origin/main:catalog/numbers.txt".to_owned(),
                source: register::ParseError {
                    line: 2,
                    problem: register::Problem::Number { expected: 2 }
                }
            }
        );
    }

    /// The fixture's copy, by path in the copy, as `cargo xtask sync-doctrina` would hand it over.
    fn copy() -> BTreeMap<String, String> {
        files()
            .into_iter()
            .map(|(file, text)| {
                (
                    file.strip_prefix("catalog/doctrina/").unwrap().to_owned(),
                    text,
                )
            })
            .collect()
    }

    #[test]
    fn refreshes_the_index_for_a_new_copy_without_numbering_anything() {
        let fixture = Fixture::new("refresh");
        fixture.catalog(Mode::Write, &[]).unwrap();
        assert_eq!(refreshed_index(fixture.root(), &copy()).unwrap(), None);
        // A sync that drops `writing` and adds `go`: the index leaves out both, until
        // `cargo xtask catalog` retires the one and numbers the other.
        let mut new_copy = copy();
        new_copy.remove("rules/writing.md");
        new_copy.insert("rules/go.md".to_owned(), "# Go\n\nWrite Go.\n".to_owned());
        let index = fixture.read(INDEX);
        let writing = "    Entry {
        number: 2,
        kind: Kind::Rule,
        name: \"writing\",
        summary: \"how to write\",
        paths: &[],
        files: &[File {
            path: \"writing.md\",
            text: include_str!(\"../../catalog/doctrina/rules/writing.md\"),
        }],
    },
";
        assert!(index.contains(writing));
        let refreshed = refreshed_index(fixture.root(), &new_copy).unwrap().unwrap();
        assert_eq!(refreshed, index.replace(writing, ""));
        // Working it out writes nothing; writing it changes only the index.
        assert_eq!(
            (fixture.read(NUMBERS), fixture.read(INDEX)),
            (NUMBERED.to_owned(), index)
        );
        write_refreshed_index(fixture.root(), &refreshed).unwrap();
        assert_eq!(
            (fixture.read(NUMBERS), fixture.read(INDEX)),
            (NUMBERED.to_owned(), refreshed)
        );
    }

    #[test]
    fn refreshes_no_index_where_there_is_none() {
        let fixture = Fixture::new("refresh-none");
        assert_eq!(refreshed_index(fixture.root(), &copy()).unwrap(), None);
        assert!(!fixture.root().join(INDEX).exists());
    }

    #[test]
    fn refreshes_the_index_to_no_entries_without_a_register() {
        let fixture = Fixture::new("refresh-unnumbered");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.remove(NUMBERS);
        let refreshed = refreshed_index(fixture.root(), &copy()).unwrap().unwrap();
        assert!(refreshed.ends_with(
            "pub static ENTRIES: &[Entry] = &[];\n\n\
             /// Every retired number, in order, with the entry it belonged to. A retired number is\n\
             /// never given to another entry.\n\
             pub static RETIRED: &[Retired] = &[];\n\n\
             /// Every agent's description, from the front matter of its `agent.md`, in the order of the\n\
             /// agents' numbers.\n\
             pub static DESCRIPTIONS: &[Description] = &[];\n"
        ));
    }

    #[test]
    fn refresh_refuses_a_copy_or_a_register_it_cannot_read() {
        let fixture = Fixture::new("refresh-bad-register");
        fixture.catalog(Mode::Write, &[]).unwrap();
        let mut no_source = copy();
        no_source.remove(SOURCE);
        assert_eq!(
            refreshed_index(fixture.root(), &no_source).unwrap_err(),
            Error::Missing("catalog/doctrina/SOURCE".to_owned())
        );
        fixture.write(NUMBERS, "1 rule rust\n1 rule writing\n");
        assert_eq!(
            refreshed_index(fixture.root(), &copy()).unwrap_err(),
            Error::Register {
                file: NUMBERS.to_owned(),
                source: register::ParseError {
                    line: 2,
                    problem: register::Problem::Number { expected: 2 }
                }
            }
        );
        fixture.remove(NUMBERS);
        fs::create_dir(fixture.root().join(NUMBERS)).unwrap();
        assert_eq!(
            refreshed_index(fixture.root(), &copy()).unwrap_err(),
            Error::NotAFile(NUMBERS.to_owned())
        );
    }

    #[test]
    fn refuses_a_register_it_cannot_read() {
        let fixture = Fixture::new("bad-register");
        fixture.write(NUMBERS, "# A comment\n1 rule rust\n2 rule rust\n");
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::Register {
                file: NUMBERS.to_owned(),
                source: register::ParseError {
                    line: 3,
                    problem: register::Problem::Duplicate { number: 1 }
                }
            }
        );
    }

    #[test]
    fn refuses_a_copy_the_catalog_cannot_hold() {
        let cases: [(&str, &[u8], Error); 3] = [
            (
                "catalog/doctrina/notes.txt",
                b"Notes.\n",
                Error::Unexpected("catalog/doctrina/notes.txt".to_owned()),
            ),
            (
                "catalog/doctrina/rules/bad.md",
                b"# Bad \xFF\n",
                Error::NotUtf8("catalog/doctrina/rules/bad.md".to_owned()),
            ),
            (
                "catalog/doctrina/SOURCE",
                b"https://github.com/jabbott-iii/Doctrina 0123abc\n",
                Error::Source,
            ),
        ];
        for (test, (file, text, error)) in cases.into_iter().enumerate() {
            let fixture = Fixture::new(&format!("bad-copy-{test}"));
            fixture.write(file, text);
            assert_eq!(fixture.catalog(Mode::Write, &[]).unwrap_err(), error);
            assert!(!fixture.root().join(NUMBERS).exists());
        }
    }

    #[test]
    fn needs_the_source_the_license_and_the_readme() {
        for (test, file) in ["SOURCE", "LICENSE", "README.md"].into_iter().enumerate() {
            let fixture = Fixture::new(&format!("missing-{test}"));
            fixture.remove(&format!("catalog/doctrina/{file}"));
            assert_eq!(
                fixture.catalog(Mode::Write, &[]).unwrap_err(),
                Error::Missing(format!("catalog/doctrina/{file}"))
            );
        }
    }

    #[test]
    fn reads_the_commit_from_source() {
        let sha256 = "a".repeat(64);
        let cases = [
            (format!("{DOCTRINA} {COMMIT}\n"), Some(COMMIT.to_owned())),
            (format!("{DOCTRINA} {sha256}\n"), Some(sha256.clone())),
            (format!("{DOCTRINA} {COMMIT}"), None),
            (format!("{DOCTRINA}  {COMMIT}\n"), None),
            (format!("https://example.com {COMMIT}\n"), None),
            (format!("{DOCTRINA} {}\n", COMMIT.to_uppercase()), None),
            (format!("{DOCTRINA} {}g\n", &COMMIT[..39]), None),
        ];
        for (text, commit) in cases {
            assert_eq!(parse_source(&text).ok(), commit, "{text:?}");
        }
    }

    #[test]
    fn needs_a_summary_for_every_entry() {
        let cases = [
            (
                "catalog/doctrina/rules/rust.md",
                "# Rust\n",
                Kind::Rule,
                "rust",
            ),
            (
                "catalog/doctrina/skills/next-task/SKILL.md",
                "---\nname: next-task\n---\n",
                Kind::Skill,
                "next-task",
            ),
            (
                "catalog/doctrina/skills/next-task/SKILL.md",
                "# No front matter\n",
                Kind::Skill,
                "next-task",
            ),
            (
                "catalog/doctrina/skills/next-task/SKILL.md",
                "---\nname: next-task\ndescription: [a, b]\n---\n",
                Kind::Skill,
                "next-task",
            ),
        ];
        for (test, (file, text, kind, name)) in cases.into_iter().enumerate() {
            let fixture = Fixture::new(&format!("summary-{test}"));
            fixture.write(file, text);
            assert_eq!(
                fixture.catalog(Mode::Write, &[]).unwrap_err(),
                Error::Summary {
                    kind,
                    name: name.to_owned()
                }
            );
        }
        // A skill folder without its `SKILL.md` has no summary either.
        let fixture = Fixture::new("summary-no-skill-md");
        fixture.remove("catalog/doctrina/skills/next-task/SKILL.md");
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::Summary {
                kind: Kind::Skill,
                name: "next-task".to_owned()
            }
        );
    }

    #[test]
    fn refuses_front_matter_it_cannot_read() {
        let fixture = Fixture::new("front-matter");
        fixture.write(
            "catalog/doctrina/skills/next-task/SKILL.md",
            "---\nname: next-task\n",
        );
        let error = fixture.catalog(Mode::Write, &[]).unwrap_err();
        assert!(
            matches!(&error, Error::FrontMatter { file, source }
                if file == "catalog/doctrina/skills/next-task/SKILL.md"
                    && source.problem == front_matter::Problem::Unclosed),
            "{error:?}"
        );
        assert_eq!(
            error.to_string(),
            "couldn't read the front matter of catalog/doctrina/skills/next-task/SKILL.md"
        );
        assert!(std::error::Error::source(&error).is_some());
    }

    #[test]
    fn refuses_a_rule_s_front_matter_it_cannot_read() {
        let fixture = Fixture::new("rule-front-matter");
        fixture.write("catalog/doctrina/rules/rust.md", "---\npaths:\n");
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::FrontMatter {
                file: "catalog/doctrina/rules/rust.md".to_owned(),
                source: front_matter::Error {
                    line: 1,
                    problem: front_matter::Problem::Unclosed,
                },
            }
        );
    }

    #[test]
    fn reads_a_rule_s_paths_in_their_order_and_none_without_them() {
        let read = |text: &str| rule_paths("rules/a.md", text).unwrap();
        assert_eq!(read("# A\n"), Vec::<String>::new());
        assert_eq!(read("---\nname: a\n---\n# A\n"), Vec::<String>::new());
        assert_eq!(
            read("---\npaths:\n  - \"src/**\"\n  - \"*.md\"\n  - \"a b/~!\"\n---\n"),
            ["src/**", "*.md", "a b/~!"]
        );
        assert_eq!(read("---\npaths: [\"z\", \"a\"]\n---\n"), ["z", "a"]);
    }

    #[test]
    fn refuses_paths_that_are_not_a_list() {
        for text in [
            "---\npaths: \"**/*.rs, **/*.toml\"\n---\n",
            "---\npaths:\n  rust: \"**/*.rs\"\n---\n",
        ] {
            assert_eq!(
                rule_paths("rules/a.md", text).unwrap_err(),
                Error::Paths {
                    file: "rules/a.md".to_owned(),
                    problem: PathsProblem::NotAList,
                },
                "{text:?}"
            );
        }
    }

    #[test]
    fn refuses_the_first_pattern_the_block_cannot_show() {
        // Each pattern as YAML text in double quotes, then as the reader decodes it.
        for (yaml, pattern) in [
            ("", ""),
            (" a", " a"),
            ("a ", "a "),
            ("a`b", "a`b"),
            ("a|b", "a|b"),
            ("caf\u{e9}", "caf\u{e9}"),
            ("a\\tb", "a\tb"),
            ("a\\nb", "a\nb"),
            ("a\u{7f}", "a\u{7f}"),
        ] {
            let text = format!("---\npaths:\n  - \"**/*.rs\"\n  - \"{yaml}\"\n  - \"|\"\n---\n");
            assert_eq!(
                rule_paths("rules/a.md", &text).unwrap_err(),
                Error::Paths {
                    file: "rules/a.md".to_owned(),
                    problem: PathsProblem::Pattern(pattern.to_owned()),
                },
                "{yaml:?}"
            );
        }
    }

    #[test]
    fn the_catalog_refuses_a_rule_whose_paths_the_block_cannot_show() {
        let fixture = Fixture::new("bad-paths");
        fixture.write(
            "catalog/doctrina/rules/rust.md",
            "---\npaths:\n  - \"`*.rs`\"\n---\n\n# Rust\n\nRust.\n",
        );
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::Paths {
                file: "catalog/doctrina/rules/rust.md".to_owned(),
                problem: PathsProblem::Pattern("`*.rs`".to_owned()),
            }
        );
        assert!(!fixture.root().join(NUMBERS).exists(), "nothing written");
    }

    #[test]
    fn refuses_a_copy_that_is_a_file() {
        let fixture = Fixture::new("copy-file");
        fs::remove_dir_all(fixture.root().join(COPY)).unwrap();
        fixture.write(COPY, "not a folder\n");
        let error = fixture.catalog(Mode::Write, &[]).unwrap_err();
        assert_eq!(
            error,
            Error::Copy(sync_doctrina::Error::NotAFolder(COPY.to_owned()))
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_symbolic_link_instead_of_following_it() {
        let fixture = Fixture::new("links");
        let outside = fixture.root().join("outside.md");
        fs::write(&outside, "# Outside\n").unwrap();
        let link = fixture.root().join("catalog/doctrina/rules/rust.md");
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::NotAFile("catalog/doctrina/rules/rust.md".to_owned())
        );
        fs::remove_file(&link).unwrap();
        fixture.write("catalog/doctrina/rules/rust.md", "# Rust\n\nRust.\n");
        fs::create_dir_all(fixture.root().join("catalog")).unwrap();
        std::os::unix::fs::symlink(&outside, fixture.root().join(NUMBERS)).unwrap();
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::NotAFile(NUMBERS.to_owned())
        );
        assert_eq!(fs::read_to_string(&outside).unwrap(), "# Outside\n");
    }

    #[test]
    fn reports_a_register_it_cannot_read() {
        let fixture = Fixture::new("read-error");
        fixture.write(NUMBERS, b"1 rule \xFF\n");
        let error = fixture.catalog(Mode::Write, &[]).unwrap_err();
        assert!(
            matches!(&error, Error::Read { file, source }
                if file == NUMBERS && source.kind() == io::ErrorKind::InvalidData),
            "{error:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn reports_an_index_it_cannot_look_at() {
        let fixture = Fixture::new("look-error");
        // A file named `src` makes looking at `src/catalog/index.rs` fail with "not a directory".
        fixture.write("src", "a file\n");
        let error = fixture.catalog(Mode::Write, &[]).unwrap_err();
        assert!(
            matches!(&error, Error::Read { file, source }
                if file == INDEX && source.kind() == io::ErrorKind::NotADirectory),
            "{error:?}"
        );
    }

    // Unix only, like the test above: on Windows, making a symbolic link needs Developer Mode or
    // an administrator, and no run there has shown that a link to nothing stops `src/catalog/`
    // from being made.
    #[cfg(unix)]
    #[test]
    fn reports_an_index_it_cannot_write() {
        let fixture = Fixture::new("write-error");
        // `src` leads nowhere, so the index reads as missing, but its folder can't be made.
        std::os::unix::fs::symlink(fixture.root().join("missing"), fixture.root().join("src"))
            .unwrap();
        let error = fixture.catalog(Mode::Write, &[]).unwrap_err();
        assert!(
            matches!(&error, Error::Write { file, .. } if file == INDEX),
            "{error:?}"
        );
        // The register was written before the index failed.
        assert_eq!(fixture.read(NUMBERS), NUMBERED);
    }

    #[test]
    fn describes_each_error() {
        let io = || io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        let failed = || CommandError::NotUtf8 {
            command: "git ls-tree",
        };
        let cases = [
            (
                Error::Copy(sync_doctrina::Error::NotAFolder(COPY.to_owned())),
                "catalog/doctrina isn't a folder; it may be a symbolic link. Replace it with a \
                 folder, then sync again",
                false,
            ),
            (
                Error::Unexpected("catalog/doctrina/notes.txt".to_owned()),
                "the catalog can't hold catalog/doctrina/notes.txt: catalog/doctrina/ holds \
                 SOURCE, LICENSE, README.md, rules/<name>.md, and skills/<name>/; run `cargo \
                 xtask sync-doctrina` to rewrite it",
                false,
            ),
            (
                Error::NotAFile(NUMBERS.to_owned()),
                "catalog/numbers.txt isn't a file; it may be a symbolic link, which the catalog \
                 never reads",
                false,
            ),
            (
                Error::NotUtf8("catalog/doctrina/rules/a.md".to_owned()),
                "catalog/doctrina/rules/a.md isn't UTF-8 text",
                false,
            ),
            (
                Error::Missing("catalog/doctrina/LICENSE".to_owned()),
                "the catalog has no catalog/doctrina/LICENSE; run `cargo xtask sync-doctrina` to \
                 copy Doctrina",
                false,
            ),
            (
                Error::Source,
                "catalog/doctrina/SOURCE isn't one line with Doctrina's URL and a commit hash; \
                 run `cargo xtask sync-doctrina` to rewrite it",
                false,
            ),
            (
                Error::Summary {
                    kind: Kind::Skill,
                    name: "next-task".to_owned(),
                },
                "skill next-task has no summary: a rule needs text after the colon of its bullet \
                 in the \"Rules\" list of README.md, or a first paragraph, and a skill needs a \
                 `description` in its front matter",
                false,
            ),
            (
                Error::Register {
                    file: NUMBERS.to_owned(),
                    source: register::ParseError {
                        line: 3,
                        problem: register::Problem::Number { expected: 2 },
                    },
                },
                "catalog/numbers.txt:3: the line should hold the number 2: numbers start at 1 \
                 and go up by one, line by line",
                false,
            ),
            (
                Error::Rename(rename("writing", "prose")),
                "`--rename writing prose` needs one entry named writing in catalog/numbers.txt \
                 that left the catalog, and an entry of the same kind named prose that has no \
                 number yet",
                false,
            ),
            (
                Error::NoBase(failed()),
                "couldn't read catalog/numbers.txt on origin/main, which `--check` compares \
                 with; fetch it with `git fetch origin main`, then check again",
                true,
            ),
            (
                Error::Read {
                    file: NUMBERS.to_owned(),
                    source: io(),
                },
                "couldn't read catalog/numbers.txt",
                true,
            ),
            (
                Error::Write {
                    file: INDEX.to_owned(),
                    source: io(),
                },
                "couldn't write src/catalog/index.rs",
                true,
            ),
        ];
        for (error, message, has_source) in cases {
            assert_eq!(error.to_string(), message);
            assert_eq!(std::error::Error::source(&error).is_some(), has_source);
        }
    }

    #[test]
    fn describes_each_problem_with_a_rule_s_paths() {
        let cases = [
            (
                Error::Paths {
                    file: "catalog/doctrina/rules/rust.md".to_owned(),
                    problem: PathsProblem::NotAList,
                },
                "the `paths` front matter of catalog/doctrina/rules/rust.md isn't a list; write \
                 each glob pattern as an item of its own",
                false,
            ),
            (
                Error::Paths {
                    file: "catalog/doctrina/rules/rust.md".to_owned(),
                    problem: PathsProblem::Pattern("a|b".to_owned()),
                },
                "the `AGENTS.md` block can't show the `paths` pattern \"a|b\" in \
                 catalog/doctrina/rules/rust.md: a pattern holds printable ASCII other than a \
                 backtick and `|`, and doesn't start or end with a space",
                false,
            ),
        ];
        for (error, message, has_source) in cases {
            assert_eq!(error.to_string(), message);
            assert_eq!(std::error::Error::source(&error).is_some(), has_source);
        }
    }

    #[test]
    fn writes_the_register_and_the_index_from_the_command_line() {
        let fixture = Fixture::new("cli-write");
        assert_eq!(
            fixture.run(&[]),
            (
                0,
                "cargo xtask catalog: new rule rust: number 1\n\
                 cargo xtask catalog: new rule writing: number 2\n\
                 cargo xtask catalog: new skill next-task: number 3\n\
                 cargo xtask catalog: wrote catalog/numbers.txt, src/catalog/index.rs, and \
                 src/modules.rs; entries: 3, retired: 0, changes: 3\n"
                    .to_owned(),
                String::new()
            )
        );
        assert_eq!(
            fixture.run(&[]),
            (
                0,
                "cargo xtask catalog: catalog/numbers.txt, src/catalog/index.rs, and \
                 src/modules.rs already match the catalog; entries: 3, retired: 0\n"
                    .to_owned(),
                String::new()
            )
        );
    }

    #[test]
    fn checks_from_the_command_line() {
        let fixture = Fixture::new("cli-check");
        fixture.run(&[]);
        fixture.commit_as_base();
        assert_eq!(
            fixture.run(&["--check"]),
            (
                0,
                "cargo xtask catalog: passed; catalog/numbers.txt, src/catalog/index.rs, and \
                 src/modules.rs match the catalog, every number on origin/main keeps its entry, \
                 and every module that changed since then has a new version; entries: 3, \
                 retired: 0\n"
                    .to_owned(),
                String::new()
            )
        );
        // A new rule takes a number of the base's, so the index is stale and two numbers moved.
        fixture.write("catalog/doctrina/rules/go.md", "# Go\n\nWrite Go.\n");
        fixture.write(
            NUMBERS,
            "1 rule rust\n2 rule go\n3 rule writing\n4 skill next-task\n",
        );
        assert_eq!(
            fixture.run(&["--check"]),
            (
                1,
                String::new(),
                "cargo xtask catalog: catalog/numbers.txt differs from what `cargo xtask \
                 catalog` would write\n\
                 cargo xtask catalog: src/catalog/index.rs differs from what `cargo xtask \
                 catalog` would write\n\
                 cargo xtask catalog: number 2 is rule writing on origin/main but rule go here\n\
                 cargo xtask catalog: number 3 is skill next-task on origin/main but rule \
                 writing here\n\
                 cargo xtask catalog: failed; problems: 4. `cargo xtask catalog` rewrites the \
                 files, a number keeps its entry for life (ADR-0005), and a module that changed \
                 needs a new version (ADR-0007)\n"
                    .to_owned()
            )
        );
        assert_eq!(
            fixture.read(NUMBERS),
            "1 rule rust\n2 rule go\n3 rule writing\n4 skill next-task\n"
        );
    }

    #[test]
    fn lists_what_would_change_when_check_fails() {
        let fixture = Fixture::new("cli-check-change");
        fixture.run(&[]);
        fixture.commit_as_base();
        fixture.write("catalog/doctrina/rules/go.md", "# Go\n\nWrite Go.\n");
        let (code, stdout, stderr) = fixture.run(&["--check"]);
        assert_eq!((code, stdout), (1, String::new()));
        assert_eq!(
            stderr.lines().next(),
            Some("cargo xtask catalog: new rule go: number 4")
        );
    }

    #[test]
    fn reports_a_failed_run_from_the_command_line() {
        let fixture = Fixture::new("cli-fail");
        fixture.remove("catalog/doctrina/LICENSE");
        assert_eq!(
            fixture.run(&["--check"]),
            (
                1,
                String::new(),
                "cargo xtask catalog: the catalog has no catalog/doctrina/LICENSE; run `cargo \
                 xtask sync-doctrina` to copy Doctrina\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn check_lists_each_moved_number_even_when_the_files_are_current() {
        let fixture = Fixture::new("cli-moved");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.commit_as_base();
        // A register edited by hand that swaps two numbers, and the index written for it.
        fixture.write(NUMBERS, "1 rule writing\n2 rule rust\n3 skill next-task\n");
        assert_eq!(fixture.run(&[]).0, 0);
        let (code, stdout, stderr) = fixture.run(&["--check"]);
        assert_eq!(
            (code, stdout.as_str(), stderr.as_str()),
            (
                1,
                "",
                "cargo xtask catalog: number 1 is rule rust on origin/main but rule writing here\n\
                 cargo xtask catalog: number 2 is rule writing on origin/main but rule rust here\n\
                 cargo xtask catalog: failed; problems: 2. `cargo xtask catalog` rewrites the \
                 files, a number keeps its entry for life (ADR-0005), and a module that changed \
                 needs a new version (ADR-0007)\n"
            )
        );
    }

    #[test]
    fn rejects_a_command_line_it_cannot_use() {
        let usage = "usage: cargo xtask catalog [--check | --rename <old> <new>...]\n";
        let cases: [(&[&str], &str); 5] = [
            (&["--check", "--check"], "`--check` is given twice"),
            (
                &["--rename", "old"],
                "`--rename` needs the old name and the new name",
            ),
            (
                &["--rename"],
                "`--rename` needs the old name and the new name",
            ),
            (
                &["--check", "--rename", "old", "new"],
                "`--rename` changes the register, so it can't go with `--check`",
            ),
            (&["--fix"], "unexpected argument `--fix`"),
        ];
        let fixture = Fixture::new("cli-usage");
        for (args, problem) in cases {
            assert_eq!(
                fixture.run(args),
                (
                    2,
                    String::new(),
                    format!("cargo xtask catalog: {problem}\n{usage}")
                ),
                "{args:?}"
            );
        }
        assert!(!fixture.root().join(NUMBERS).exists());
    }

    #[test]
    fn reads_several_renames_from_the_command_line() {
        let args = ["--rename", "a", "b", "--rename", "c", "d"].map(OsString::from);
        assert_eq!(
            parse_args(args.into_iter()),
            Ok((Mode::Write, vec![rename("a", "b"), rename("c", "d")]))
        );
    }

    /// The `CHANGELOG.md` of a module at its first version.
    const CHANGELOG: &str = "# Changelog\n\n## 0.1.0\n\n- The first version.\n";

    /// Writes a module of `kind` named `name` that the catalog accepts, and returns its folder.
    fn write_module(fixture: &Fixture, kind: Kind, name: &str) -> String {
        let folder = format!("{}/{name}", module::home_of(kind).unwrap().folder);
        fixture.write(&format!("{folder}/README.md"), format!("# {name}\n"));
        fixture.write(&format!("{folder}/CHANGELOG.md"), CHANGELOG);
        fixture.write(&format!("{folder}/mod.rs"), "// The module.\n");
        if kind == Kind::Agent {
            fixture.write(
                &format!("{folder}/agent.md"),
                format!("---\nname: \"{name}\"\ndescription: \"Reviews code.\"\n---\n\nReview.\n"),
            );
        }
        folder
    }

    #[test]
    fn reads_a_module_and_numbers_it_after_the_skills() {
        let fixture = Fixture::new("modules");
        write_module(&fixture, Kind::McpServer, "doctrina");
        write_module(&fixture, Kind::Agent, "reviewer");
        fixture.write(
            "catalog/agents/reviewer/tools/secret_scan.rs",
            "// A tool.\n",
        );
        let report = fixture.catalog(Mode::Write, &[]).unwrap();
        assert_eq!(
            report.changes,
            [
                numbered(1, Kind::Rule, "rust"),
                numbered(2, Kind::Rule, "writing"),
                numbered(3, Kind::Skill, "next-task"),
                numbered(4, Kind::Agent, "reviewer"),
                numbered(5, Kind::McpServer, "doctrina"),
            ]
        );
        let modules = fixture.read(MODULES_RS);
        assert_eq!(
            modules
                .split_once("use crate::catalog::Module;\n")
                .unwrap()
                .1,
            "
#[path = \"../catalog/agents/reviewer/mod.rs\"]
pub(crate) mod m4;

#[path = \"../catalog/mcp-servers/doctrina/mod.rs\"]
pub(crate) mod m5;

/// Every module, in the order of their numbers.
pub static MODULES: &[Module] = &[m4::MODULE, m5::MODULE];
"
        );
        assert!(fixture.read(INDEX).contains(
            "    Entry {
        number: 4,
        kind: Kind::Agent,
        name: \"reviewer\",
        summary: crate::modules::m4::MODULE.summary,
        paths: &[],
        files: &[
            File {
                path: \"CHANGELOG.md\",
                text: include_str!(\"../../catalog/agents/reviewer/CHANGELOG.md\"),
            },
            File {
                path: \"README.md\",
                text: include_str!(\"../../catalog/agents/reviewer/README.md\"),
            },
            File {
                path: \"agent.md\",
                text: include_str!(\"../../catalog/agents/reviewer/agent.md\"),
            },
        ],
    },
"
        ));
        assert!(fixture.read(INDEX).ends_with(
            "pub static DESCRIPTIONS: &[Description] = &[Description {
    number: 4,
    text: \"Reviews code.\",
}];
"
        ));
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap().stale,
            Vec::<&str>::new()
        );
    }

    #[test]
    fn takes_a_module_s_markdown_file_at_the_size_limit() {
        let fixture = Fixture::new("module-limit");
        let folder = write_module(&fixture, Kind::McpServer, "doctrina");
        fixture.write(&format!("{folder}/README.md"), "a".repeat(1024 * 1024));
        assert_eq!(fixture.catalog(Mode::Write, &[]).unwrap().entries, 4);
    }

    /// Writes `text` to `file`, or removes `file` when `text` is `None`, in a fixture named
    /// `fixture_name` with the MCP server `doctrina` and the agent `reviewer`, and returns the
    /// error that stops the catalog before it writes anything.
    fn refused(fixture_name: &str, file: &str, text: Option<&[u8]>) -> Error {
        let fixture = Fixture::new(fixture_name);
        write_module(&fixture, Kind::McpServer, "doctrina");
        write_module(&fixture, Kind::Agent, "reviewer");
        match text {
            Some(text) => fixture.write(file, text),
            None => fixture.remove(file),
        }
        let error = fixture.catalog(Mode::Write, &[]).unwrap_err();
        assert!(!fixture.root().join(NUMBERS).exists(), "{file}");
        error
    }

    fn module_error(path: &str, problem: ModuleProblem) -> Error {
        Error::Module {
            path: path.to_owned(),
            problem,
        }
    }

    #[test]
    fn refuses_a_module_folder_without_its_files_or_with_others() {
        let server = "catalog/mcp-servers/doctrina";
        let cases: [(&str, Option<&[u8]>, Error); 8] = [
            // Not `Doctrina`: a file system that ignores case, as macOS and Windows have by
            // default, would write that path in the fixture's `doctrina` folder.
            (
                "catalog/mcp-servers/Search/mod.rs",
                Some(b""),
                module_error("catalog/mcp-servers/Search", ModuleProblem::Name),
            ),
            (
                "catalog/mcp-servers/doctrina/mod.rs",
                None,
                module_error(server, ModuleProblem::Missing("mod.rs")),
            ),
            (
                "catalog/mcp-servers/doctrina/README.md",
                None,
                module_error(server, ModuleProblem::Missing("README.md")),
            ),
            (
                "catalog/agents/reviewer/agent.md",
                None,
                module_error(
                    "catalog/agents/reviewer",
                    ModuleProblem::Missing("agent.md"),
                ),
            ),
            (
                "catalog/mcp-servers/doctrina/notes.txt",
                Some(b""),
                module_error(
                    "catalog/mcp-servers/doctrina/notes.txt",
                    ModuleProblem::Unexpected,
                ),
            ),
            (
                "catalog/mcp-servers/doctrina/agent.md",
                Some(b""),
                module_error(
                    "catalog/mcp-servers/doctrina/agent.md",
                    ModuleProblem::Unexpected,
                ),
            ),
            (
                "catalog/mcp-servers/doctrina/Tools/mod.rs",
                Some(b""),
                module_error(
                    "catalog/mcp-servers/doctrina/Tools/mod.rs",
                    ModuleProblem::Unexpected,
                ),
            ),
            (
                "catalog/agents/README.md",
                Some(b"# Agents\n"),
                Error::NotAFolder("catalog/agents/README.md".to_owned()),
            ),
        ];
        for (test, (file, text, error)) in cases.into_iter().enumerate() {
            assert_eq!(
                refused(&format!("module-folder-{test}"), file, text),
                error,
                "{file}"
            );
        }
        let fixture = Fixture::new("agents-file");
        fixture.write("catalog/agents", "not a folder\n");
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::NotAFolder("catalog/agents".to_owned())
        );
    }

    #[test]
    fn refuses_a_module_s_markdown_that_the_index_cannot_embed() {
        let too_large = vec![b'a'; 1024 * 1024 + 1];
        let cases: [(&str, &[u8], Error); 3] = [
            (
                "catalog/mcp-servers/doctrina/README.md",
                b"# \xFF\n",
                Error::NotUtf8("catalog/mcp-servers/doctrina/README.md".to_owned()),
            ),
            (
                "catalog/mcp-servers/doctrina/README.md",
                &too_large,
                module_error(
                    "catalog/mcp-servers/doctrina/README.md",
                    ModuleProblem::TooLarge(1024 * 1024 + 1),
                ),
            ),
            (
                "catalog/mcp-servers/doctrina/CHANGELOG.md",
                b"# Changelog\n\n## Next\n",
                module_error(
                    "catalog/mcp-servers/doctrina/CHANGELOG.md",
                    ModuleProblem::NoVersion,
                ),
            ),
        ];
        for (test, (file, text, error)) in cases.into_iter().enumerate() {
            assert_eq!(
                refused(&format!("module-markdown-{test}"), file, Some(text)),
                error,
                "{file}"
            );
        }
    }

    #[test]
    fn refuses_an_agent_md_without_the_agent_s_name_and_a_description() {
        let agent = "catalog/agents/reviewer/agent.md";
        let cases: [(&str, Error); 6] = [
            (
                "---\nname: \"other\"\ndescription: \"Reviews.\"\n---\n",
                module_error(agent, ModuleProblem::AgentName),
            ),
            (
                "# No front matter\n",
                module_error(agent, ModuleProblem::AgentName),
            ),
            (
                "---\nname: [reviewer]\n---\n",
                module_error(agent, ModuleProblem::AgentName),
            ),
            (
                "---\nname: reviewer\n---\n",
                module_error(agent, ModuleProblem::AgentDescription),
            ),
            (
                "---\nname: reviewer\ndescription: \" \"\n---\n",
                module_error(agent, ModuleProblem::AgentDescription),
            ),
            (
                "---\nname: reviewer\n",
                Error::FrontMatter {
                    file: agent.to_owned(),
                    source: front_matter::Error {
                        line: 1,
                        problem: front_matter::Problem::Unclosed,
                    },
                },
            ),
        ];
        for (test, (text, error)) in cases.into_iter().enumerate() {
            assert_eq!(
                refused(&format!("agent-md-{test}"), agent, Some(text.as_bytes())),
                error,
                "{text:?}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn reports_a_module_folder_or_file_it_cannot_read() {
        use std::os::unix::fs::PermissionsExt;
        let set_mode = |fixture: &Fixture, path: &str, mode: u32| {
            fs::set_permissions(fixture.root().join(path), fs::Permissions::from_mode(mode))
                .unwrap();
        };
        for (path, restore) in [
            ("catalog/mcp-servers", 0o755),
            ("catalog/mcp-servers/doctrina/README.md", 0o644),
        ] {
            let fixture = Fixture::new(&format!("unreadable-{}", path.len()));
            write_module(&fixture, Kind::McpServer, "doctrina");
            set_mode(&fixture, path, 0o000);
            let error = fixture.catalog(Mode::Write, &[]).unwrap_err();
            set_mode(&fixture, path, restore);
            assert!(
                matches!(&error, Error::Read { file, source }
                    if file == path && source.kind() == io::ErrorKind::PermissionDenied),
                "{error:?}"
            );
        }
    }

    #[test]
    fn refuses_an_agent_and_an_mcp_server_of_one_name() {
        let fixture = Fixture::new("shared-name");
        write_module(&fixture, Kind::Agent, "example");
        write_module(&fixture, Kind::McpServer, "example");
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::SharedName("example".to_owned())
        );
    }

    #[cfg(unix)]
    #[test]
    fn refuses_a_symbolic_link_where_a_module_or_its_files_belong() {
        let fixture = Fixture::new("module-links");
        write_module(&fixture, Kind::McpServer, "doctrina");
        let outside = fixture.root().join("outside");
        fs::create_dir(&outside).unwrap();
        fs::write(outside.join("tools.rs"), "// Outside.\n").unwrap();
        let link = fixture.root().join("catalog/mcp-servers/doctrina/tools.rs");
        std::os::unix::fs::symlink(outside.join("tools.rs"), &link).unwrap();
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::NotAFile("catalog/mcp-servers/doctrina/tools.rs".to_owned())
        );
        fs::remove_file(&link).unwrap();
        let module = fixture.root().join("catalog/mcp-servers/linked");
        std::os::unix::fs::symlink(&outside, &module).unwrap();
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::NotAFolder("catalog/mcp-servers/linked".to_owned())
        );
        fs::remove_file(&module).unwrap();
        let servers = fixture.root().join("catalog/mcp-servers");
        fs::rename(&servers, fixture.root().join("servers")).unwrap();
        std::os::unix::fs::symlink(fixture.root().join("servers"), &servers).unwrap();
        assert_eq!(
            fixture.catalog(Mode::Write, &[]).unwrap_err(),
            Error::NotAFolder("catalog/mcp-servers".to_owned())
        );
    }

    #[test]
    fn check_needs_a_new_version_for_a_change_to_what_a_module_installs() {
        let fixture = Fixture::new("check-versions");
        let mut folders = BTreeMap::new();
        for name in [
            "same", "code", "docs", "added", "removed", "lowered", "bumped", "gone",
        ] {
            folders.insert(name, write_module(&fixture, Kind::McpServer, name));
        }
        let staged = write_module(&fixture, Kind::Agent, "staged");
        fixture.write(&format!("{}/tools.rs", folders["removed"]), "// Tools.\n");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.commit_as_base();
        let changed = "// Changed.\n";
        fixture.write(&format!("{}/mod.rs", folders["code"]), changed);
        fixture.write(&format!("{}/README.md", folders["docs"]), "# Reworded\n");
        fixture.write(
            &format!("{}/CHANGELOG.md", folders["docs"]),
            CHANGELOG.replace("version.", "version, reworded."),
        );
        fixture.write(&format!("{}/tools.rs", folders["added"]), "// Tools.\n");
        fixture.remove(&format!("{}/tools.rs", folders["removed"]));
        fixture.write(&format!("{}/mod.rs", folders["lowered"]), changed);
        fixture.write(
            &format!("{}/CHANGELOG.md", folders["lowered"]),
            CHANGELOG.replace("0.1.0", "0.0.9"),
        );
        fixture.write(&format!("{}/mod.rs", folders["bumped"]), changed);
        fixture.write(
            &format!("{}/CHANGELOG.md", folders["bumped"]),
            CHANGELOG.replace("## 0.1.0", "## 0.2.0\n\n- Changed.\n\n## 0.1.0"),
        );
        fs::remove_dir_all(fixture.root().join(&folders["gone"])).unwrap();
        write_module(&fixture, Kind::McpServer, "fresh");
        fixture.write(&format!("{staged}/mod.rs"), changed);
        fixture.git(&["add", &format!("{staged}/mod.rs")]);
        let version = |text: &str| agenticforge::catalog::Version::parse(text).unwrap();
        let unbumped = |kind, name: &str, now| Unbumped {
            kind,
            name: name.to_owned(),
            base: version("0.1.0"),
            now: version(now),
        };
        let report = fixture.catalog(Mode::Check, &[]).unwrap();
        assert_eq!(
            report.unbumped,
            [
                unbumped(Kind::Agent, "staged", "0.1.0"),
                unbumped(Kind::McpServer, "added", "0.1.0"),
                unbumped(Kind::McpServer, "code", "0.1.0"),
                unbumped(Kind::McpServer, "lowered", "0.0.9"),
                unbumped(Kind::McpServer, "removed", "0.1.0"),
            ]
        );
        let (code, _, stderr) = fixture.run(&["--check"]);
        assert_eq!(code, 1);
        assert!(
            stderr.contains(
                "\ncargo xtask catalog: mcp-server code changed since origin/main but its \
                 version, 0.1.0, isn't above 0.1.0 there; raise it in its mod.rs and add a \
                 section for it at the head of its CHANGELOG.md\n"
            ),
            "{stderr}"
        );
    }

    #[test]
    fn check_passes_a_module_whose_only_change_is_a_new_version() {
        let fixture = Fixture::new("check-bump");
        let folder = write_module(&fixture, Kind::McpServer, "doctrina");
        fixture.catalog(Mode::Write, &[]).unwrap();
        fixture.commit_as_base();
        fixture.write(&format!("{folder}/mod.rs"), "// Changed.\n");
        fixture.write(
            &format!("{folder}/CHANGELOG.md"),
            CHANGELOG.replace("## 0.1.0", "## 0.1.1\n\n- Fixed.\n\n## 0.1.0"),
        );
        assert_eq!(
            fixture.run(&["--check"]).0,
            0,
            "{:?}",
            fixture.run(&["--check"])
        );
    }

    #[test]
    fn refreshes_the_index_with_the_modules_as_they_are() {
        let fixture = Fixture::new("refresh-modules");
        write_module(&fixture, Kind::McpServer, "doctrina");
        fixture.catalog(Mode::Write, &[]).unwrap();
        assert!(
            fixture
                .read(INDEX)
                .contains("summary: crate::modules::m4::MODULE.summary")
        );
        assert_eq!(refreshed_index(fixture.root(), &copy()).unwrap(), None);
    }

    #[test]
    fn describes_each_error_with_the_modules() {
        let cases = [
            (
                Error::NotAFolder("catalog/agents".to_owned()),
                "catalog/agents isn't a folder; it may be a symbolic link, which the catalog never \
                 follows",
                false,
            ),
            (
                Error::Module {
                    path: "catalog/agents/Reviewer".to_owned(),
                    problem: ModuleProblem::Name,
                },
                "the module folder catalog/agents/Reviewer needs a name of 1 to 64 lowercase ASCII \
                 letters, digits, and hyphens, with no hyphen at either end or next to another",
                false,
            ),
            (
                Error::SharedName("example".to_owned()),
                "an agent and an MCP server are both named example; rename one of them, because \
                 `agenticforge mcp <name>` finds a module's server by its name",
                false,
            ),
            (
                Error::Changes(CommandError::NotUtf8 {
                    command: "git diff",
                }),
                "couldn't compare the modules with origin/main, which `--check` does to find \
                 each module that changed without a new version; fetch it with `git fetch origin \
                 main`, then check again",
                true,
            ),
        ];
        for (error, message, has_source) in cases {
            assert_eq!(error.to_string(), message);
            assert_eq!(std::error::Error::source(&error).is_some(), has_source);
        }
    }

    #[test]
    fn describes_each_problem_with_a_module() {
        let at = |path: &str, problem| {
            Error::Module {
                path: path.to_owned(),
                problem,
            }
            .to_string()
        };
        let folder = "catalog/agents/reviewer";
        assert_eq!(
            at(folder, ModuleProblem::Missing("agent.md")),
            "the module catalog/agents/reviewer has no agent.md: a module has README.md, \
             CHANGELOG.md, and mod.rs, and an agent also has agent.md"
        );
        assert_eq!(
            at(
                "catalog/agents/reviewer/notes.txt",
                ModuleProblem::Unexpected
            ),
            "catalog/agents/reviewer/notes.txt can't be in a module: a module's folder holds its \
             README.md, CHANGELOG.md, and mod.rs, an agent's agent.md, and other Rust files, \
             whose folders and names are lowercase Rust names"
        );
        assert_eq!(
            at(
                "catalog/agents/reviewer/README.md",
                ModuleProblem::TooLarge(1_048_577)
            ),
            "catalog/agents/reviewer/README.md is 1048577 bytes, over the limit of 1 MiB \
             (1,048,576 bytes)"
        );
        assert_eq!(
            at(
                "catalog/agents/reviewer/CHANGELOG.md",
                ModuleProblem::NoVersion
            ),
            "catalog/agents/reviewer/CHANGELOG.md names no version in its first `## ` heading, \
             such as `## 0.1.0`, which gives the module's newest version"
        );
        assert_eq!(
            at("catalog/agents/reviewer/agent.md", ModuleProblem::AgentName),
            "the front matter of catalog/agents/reviewer/agent.md needs a `name` that is its \
             folder's name"
        );
        assert_eq!(
            at(
                "catalog/agents/reviewer/agent.md",
                ModuleProblem::AgentDescription
            ),
            "the front matter of catalog/agents/reviewer/agent.md needs a `description` that \
             says what the agent does and when to use it"
        );
    }

    #[test]
    fn this_repository_s_register_and_index_are_current() {
        let plan = plan(repo::root(), &[]).unwrap();
        assert_eq!(
            (plan.report.changes, plan.report.stale),
            (vec![], vec![]),
            "run `cargo xtask catalog`"
        );
    }
}
