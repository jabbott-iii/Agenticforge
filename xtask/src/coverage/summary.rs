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

//! Reading what the coverage tools print: the test programs that Cargo built, from its JSON
//! messages, and the counts that `llvm-cov export --summary-only` gives for each file and in
//! total (LLVM-COV and CARGO-TEST in `docs/specs.md`).

use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};

use agenticforge::formats::json::{self, Value};

use super::Error;

/// The name that messages give the build of the tests.
pub(super) const BUILD: &str = "cargo test --no-run";

/// The name that messages give the export of the counts.
pub(super) const EXPORT: &str = "llvm-cov export";

/// The `type` of the JSON that `llvm-cov export` writes.
const EXPORT_TYPE: &str = "llvm.coverage.json.export";

/// One of the things `llvm-cov` counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Measure {
    /// Source lines with code on them.
    Lines,
    /// Each way a condition can go: two for each `if`, `while`, or `&&`.
    Branches,
    /// Spans of code that run as one, such as the arms of a `match`.
    Regions,
    /// Functions, each counted once however many times it was instantiated.
    Functions,
}

impl Measure {
    /// Every measure, in the order the report prints them.
    pub(super) const ALL: [Measure; 4] = [
        Measure::Lines,
        Measure::Branches,
        Measure::Regions,
        Measure::Functions,
    ];

    /// The measure's key in the JSON of `llvm-cov export`, which the report also uses as its
    /// column heading.
    pub(super) fn key(self) -> &'static str {
        match self {
            Measure::Lines => "lines",
            Measure::Branches => "branches",
            Measure::Regions => "regions",
            Measure::Functions => "functions",
        }
    }

    /// The measure's name in a sentence: "line coverage".
    pub(super) fn name(self) -> &'static str {
        match self {
            Measure::Lines => "line",
            Measure::Branches => "branch",
            Measure::Regions => "region",
            Measure::Functions => "function",
        }
    }

    fn index(self) -> usize {
        match self {
            Measure::Lines => 0,
            Measure::Branches => 1,
            Measure::Regions => 2,
            Measure::Functions => 3,
        }
    }
}

/// How many of the things a measure counts the tests ran, out of how many there are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Counts {
    pub(super) covered: u64,
    pub(super) count: u64,
}

impl Counts {
    /// The percent covered in hundredths, rounded down, so that 99.996% is 9,999 and never
    /// 10,000; or `None` when there is nothing to cover.
    pub(super) fn hundredths(self) -> Option<u128> {
        (self.count > 0).then(|| u128::from(self.covered) * 10_000 / u128::from(self.count))
    }

    /// Whether at least `floor` percent is covered. Nothing to cover meets every floor.
    pub(super) fn meets(self, floor: u64) -> bool {
        u128::from(self.covered) * 100 >= u128::from(floor) * u128::from(self.count)
    }
}

/// The counts of every measure.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Summary([Counts; 4]);

impl Summary {
    pub(super) fn get(self, measure: Measure) -> Counts {
        self.0[measure.index()]
    }

    #[cfg(test)]
    pub(super) fn new(lines: Counts, branches: Counts, regions: Counts, functions: Counts) -> Self {
        Summary([lines, branches, regions, functions])
    }
}

/// The counts that `llvm-cov export --summary-only` gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Export {
    /// Each file, relative to the repository root with `/` between folders and each `folder/..`
    /// removed, with its counts, in the order `llvm-cov` gave them.
    pub(super) files: Vec<(String, Summary)>,
    pub(super) totals: Summary,
}

/// Returns the program that each `compiler-artifact` message in `output` names as its
/// `executable`, in order. `output` is what `cargo test --no-run --message-format=json-render-
/// diagnostics` printed: one JSON object on each line.
///
/// # Errors
///
/// - [`Error::Json`] for a line that isn't JSON.
/// - [`Error::Shape`] for an `executable` that is neither a string nor `null`.
pub(super) fn executables(output: &str) -> Result<Vec<PathBuf>, Error> {
    let mut programs = Vec::new();
    for line in output.lines().filter(|line| !line.is_empty()) {
        let message = json::parse(line.as_bytes()).map_err(|source| Error::Json {
            command: BUILD,
            source,
        })?;
        if message.get("reason").and_then(Value::as_str) != Some("compiler-artifact") {
            continue;
        }
        match message.get("executable") {
            Some(Value::String(program)) => programs.push(PathBuf::from(program)),
            Some(Value::Null) => {}
            _ => {
                return Err(Error::Shape {
                    command: BUILD,
                    field: "executable".to_owned(),
                });
            }
        }
    }
    Ok(programs)
}

/// Reads `output`, the JSON that `llvm-cov export --summary-only` printed, and names each file
/// relative to `root`.
///
/// # Errors
///
/// - [`Error::Json`] when `output` isn't JSON.
/// - [`Error::Shape`] when it isn't an export with one entry in `data`, or a count is missing,
///   isn't a whole number, or has more covered than there are.
pub(super) fn export(output: &str, root: &Path) -> Result<Export, Error> {
    let shape = |field: &str| Error::Shape {
        command: EXPORT,
        field: field.to_owned(),
    };
    let value = json::parse(output.as_bytes()).map_err(|source| Error::Json {
        command: EXPORT,
        source,
    })?;
    if value.get("type").and_then(Value::as_str) != Some(EXPORT_TYPE) {
        return Err(shape("type"));
    }
    let Some([data]) = value.get("data").and_then(Value::as_array) else {
        return Err(shape("data"));
    };
    let mut files = Vec::new();
    for file in data
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| shape("data[].files"))?
    {
        let name = file
            .get("filename")
            .and_then(Value::as_str)
            .ok_or_else(|| shape("data[].files[].filename"))?;
        files.push((
            relative(root, name),
            summary(file.get("summary"), "data[].files[].summary")?,
        ));
    }
    let totals = summary(data.get("totals"), "data[].totals")?;
    Ok(Export { files, totals })
}

/// Reads the counts of every measure in `value`, which `field` names in messages.
fn summary(value: Option<&Value>, field: &str) -> Result<Summary, Error> {
    let mut counts = [Counts::default(); 4];
    for measure in Measure::ALL {
        let number = |key| {
            value
                .and_then(|summary| summary.get(measure.key()))
                .and_then(|counts| counts.get(key))
                .and_then(Value::as_u64)
        };
        match (number("covered"), number("count")) {
            (Some(covered), Some(count)) if covered <= count => {
                counts[measure.index()] = Counts { covered, count };
            }
            _ => {
                return Err(Error::Shape {
                    command: EXPORT,
                    field: format!("{field}.{}", measure.key()),
                });
            }
        }
    }
    Ok(Summary(counts))
}

/// Names `file` relative to `root`, with `/` between folders, or gives it whole when it is
/// outside `root`. A folder followed by `..` drops out with it, so the module that the library
/// includes as `src/../catalog/mcp-servers/doctrina/mod.rs` is named
/// `catalog/mcp-servers/doctrina/mod.rs`.
fn relative(root: &Path, file: &str) -> String {
    let Ok(path) = Path::new(file).strip_prefix(root) else {
        return file.to_owned();
    };
    let mut parts: Vec<Cow<'_, str>> = Vec::new();
    for part in path.components() {
        match part {
            Component::ParentDir if parts.last().is_some_and(|last| last != "..") => {
                parts.pop();
            }
            _ => parts.push(part.as_os_str().to_string_lossy()),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(covered: u64, count: u64) -> Counts {
        Counts { covered, count }
    }

    /// The JSON of one file's or the total's counts, with `covered` of `count` for every measure.
    fn summary_json(covered: u64, count: u64) -> String {
        Measure::ALL
            .iter()
            .map(|measure| {
                format!(
                    r#""{}":{{"count":{count},"covered":{covered},"percent":0.5}}"#,
                    measure.key()
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    fn uniform(covered: u64, count: u64) -> Summary {
        Summary([counts(covered, count); 4])
    }

    #[test]
    fn rounds_the_percent_down_to_hundredths() {
        assert_eq!(counts(7652, 7795).hundredths(), Some(9816));
        assert_eq!(counts(99_996, 100_000).hundredths(), Some(9999));
        assert_eq!(counts(5, 5).hundredths(), Some(10_000));
        assert_eq!(counts(0, 5).hundredths(), Some(0));
    }

    #[test]
    fn gives_no_percent_when_there_is_nothing_to_cover() {
        assert_eq!(counts(0, 0).hundredths(), None);
    }

    #[test]
    fn keeps_the_largest_counts_without_overflow() {
        assert_eq!(counts(u64::MAX, u64::MAX).hundredths(), Some(10_000));
        assert!(counts(u64::MAX, u64::MAX).meets(100));
        assert!(!counts(u64::MAX - 1, u64::MAX).meets(100));
    }

    #[test]
    fn meets_a_floor_exactly_and_fails_one_below_it() {
        assert!(counts(98, 100).meets(98));
        assert!(!counts(97, 100).meets(98));
        assert!(counts(0, 0).meets(100));
    }

    #[test]
    fn names_and_orders_every_measure() {
        let names: Vec<_> = Measure::ALL
            .iter()
            .map(|measure| (measure.key(), measure.name()))
            .collect();
        assert_eq!(
            names,
            [
                ("lines", "line"),
                ("branches", "branch"),
                ("regions", "region"),
                ("functions", "function"),
            ]
        );
        let summary = Summary::new(counts(1, 2), counts(3, 4), counts(5, 6), counts(7, 8));
        let got: Vec<_> = Measure::ALL.iter().map(|&m| summary.get(m)).collect();
        assert_eq!(
            got,
            [counts(1, 2), counts(3, 4), counts(5, 6), counts(7, 8)]
        );
    }

    #[test]
    fn lists_the_executables_cargo_built_and_skips_the_rest() {
        let output = concat!(
            r#"{"reason":"compiler-artifact","executable":null,"fresh":true}"#,
            "\n",
            r#"{"reason":"compiler-artifact","executable":"/t/debug/deps/lib-1","fresh":false}"#,
            "\n\n",
            r#"{"reason":"build-script-executed","executable":7}"#,
            "\n",
            r#"{"reason":"compiler-artifact","executable":"/t/debug/agenticforge"}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#,
            "\n",
        );
        assert_eq!(
            executables(output).unwrap(),
            [
                PathBuf::from("/t/debug/deps/lib-1"),
                PathBuf::from("/t/debug/agenticforge"),
            ]
        );
    }

    #[test]
    fn lists_no_executables_from_no_output() {
        assert_eq!(executables("").unwrap(), Vec::<PathBuf>::new());
    }

    #[test]
    fn rejects_a_build_line_that_is_not_json() {
        let error = executables("Compiling agenticforge\n").unwrap_err();
        assert!(
            matches!(error, Error::Json { command: BUILD, .. }),
            "{error:?}"
        );
    }

    #[test]
    fn rejects_an_executable_that_is_not_a_string() {
        for executable in ["7", "[]"] {
            let line = format!(r#"{{"reason":"compiler-artifact","executable":{executable}}}"#);
            let error = executables(&line).unwrap_err();
            assert!(
                matches!(&error, Error::Shape { command: BUILD, field } if field == "executable"),
                "{error:?}"
            );
        }
        let error = executables(r#"{"reason":"compiler-artifact"}"#).unwrap_err();
        assert!(
            matches!(&error, Error::Shape { command: BUILD, field } if field == "executable"),
            "{error:?}"
        );
    }

    #[test]
    fn reads_each_file_and_the_totals_relative_to_the_root() {
        let root = Path::new("/repo");
        let output = format!(
            r#"{{"data":[{{"files":[
                {{"filename":"/repo/src/lib.rs","summary":{{{}}}}},
                {{"filename":"/repo/xtask/src/main.rs","summary":{{{}}}}},
                {{"filename":"/repo/src/../catalog/mcp-servers/doctrina/mod.rs","summary":{{{}}}}},
                {{"filename":"/elsewhere/lib.rs","summary":{{{}}}}}
            ],"totals":{{{}}}}}],"type":"llvm.coverage.json.export","version":"3.1.0"}}"#,
            summary_json(1, 2),
            summary_json(3, 3),
            summary_json(2, 2),
            summary_json(0, 0),
            summary_json(6, 7),
        );
        assert_eq!(
            export(&output, root).unwrap(),
            Export {
                files: vec![
                    ("src/lib.rs".to_owned(), uniform(1, 2)),
                    ("xtask/src/main.rs".to_owned(), uniform(3, 3)),
                    (
                        "catalog/mcp-servers/doctrina/mod.rs".to_owned(),
                        uniform(2, 2)
                    ),
                    ("/elsewhere/lib.rs".to_owned(), uniform(0, 0)),
                ],
                totals: uniform(6, 7),
            }
        );
    }

    #[test]
    fn removes_each_folder_that_a_parent_component_follows() {
        let root = Path::new("/repo");
        assert_eq!(
            relative(root, "/repo/src/../catalog/a/mod.rs"),
            "catalog/a/mod.rs"
        );
        assert_eq!(relative(root, "/repo/a/b/../../c.rs"), "c.rs");
        assert_eq!(relative(root, "/repo/../other/c.rs"), "../other/c.rs");
        assert_eq!(relative(root, "/repo/../../c.rs"), "../../c.rs");
    }

    #[test]
    fn rejects_an_export_that_is_not_json() {
        let error = export("not json", Path::new("/repo")).unwrap_err();
        assert!(
            matches!(
                error,
                Error::Json {
                    command: EXPORT,
                    ..
                }
            ),
            "{error:?}"
        );
    }

    /// Asserts that `export` refuses `output`, naming `field`.
    fn assert_shape(output: &str, field: &str) {
        let error = export(output, Path::new("/repo")).unwrap_err();
        assert!(
            matches!(&error, Error::Shape { command: EXPORT, field: got } if got == field),
            "{error:?}"
        );
    }

    #[test]
    fn rejects_an_export_of_another_type() {
        assert_shape(r#"{"data":[],"type":"something.else"}"#, "type");
        assert_shape(r#"{"data":[]}"#, "type");
    }

    #[test]
    fn rejects_an_export_without_exactly_one_entry_in_data() {
        let totals = format!(r#"{{"files":[],"totals":{{{}}}}}"#, summary_json(0, 0));
        for data in [String::new(), format!("{totals},{totals}")] {
            let output = format!(r#"{{"data":[{data}],"type":"{EXPORT_TYPE}"}}"#);
            assert_shape(&output, "data");
        }
        assert_shape(&format!(r#"{{"type":"{EXPORT_TYPE}"}}"#), "data");
    }

    #[test]
    fn rejects_an_export_without_files_or_filenames() {
        let totals = summary_json(0, 0);
        assert_shape(
            &format!(r#"{{"data":[{{"totals":{{{totals}}}}}],"type":"{EXPORT_TYPE}"}}"#),
            "data[].files",
        );
        assert_shape(
            &format!(
                r#"{{"data":[{{"files":[{{"summary":{{{totals}}}}}],"totals":{{{totals}}}}}],"type":"{EXPORT_TYPE}"}}"#
            ),
            "data[].files[].filename",
        );
    }

    #[test]
    fn rejects_a_missing_or_impossible_count() {
        let lines = r#""lines":{"count":2,"covered":1}"#;
        let rest = r#""regions":{"count":2,"covered":1},"functions":{"count":2,"covered":1}"#;
        for (branches, field) in [
            ("", "data[].totals.branches"),
            (r#""branches":{"count":2},"#, "data[].totals.branches"),
            (
                r#""branches":{"count":2,"covered":3},"#,
                "data[].totals.branches",
            ),
            (
                r#""branches":{"count":2,"covered":-1},"#,
                "data[].totals.branches",
            ),
            (
                r#""branches":{"count":2.5,"covered":1},"#,
                "data[].totals.branches",
            ),
        ] {
            let output = format!(
                r#"{{"data":[{{"files":[],"totals":{{{lines},{branches}{rest}}}}}],"type":"{EXPORT_TYPE}"}}"#
            );
            assert_shape(&output, field);
        }
        let output = format!(
            r#"{{"data":[{{"files":[{{"filename":"/repo/a.rs"}}],"totals":{{{}}}}}],"type":"{EXPORT_TYPE}"}}"#,
            summary_json(0, 0)
        );
        assert_shape(&output, "data[].files[].summary.lines");
    }
}
