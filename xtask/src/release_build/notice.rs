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

//! The `NOTICE` file of a release archive. Section 4(d) of the Apache License 2.0 asks that a
//! distribution carry the attribution notices in the `NOTICE` file of each Apache-licensed work in
//! it, and the binary compiles in `cargobay-codec`, which has one (ADR-0016, `cargobay-codec`
//! reads and writes JSON and TOML).
//!
//! The maintainer chose on 2026-12-11 to write the file from what Cargo builds, so it can't drift
//! from `Cargo.lock`: Agenticforge's name and copyright, which license covers which files, and
//! each package the binary compiles in, with its version, its license, and its own `NOTICE` text
//! unchanged. A package compiled in under any license other than Apache-2.0 stops the build,
//! because the archive carries no other license text for them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use agenticforge::formats::json::Value;

use super::{Error, read_file};

/// The package whose binary the archive holds.
const PACKAGE: &str = "agenticforge";

/// The license that every package compiled in must have: the one license, besides Doctrina's
/// MIT License, whose text an archive carries, in `LICENSE`.
const LICENSE: &str = "Apache-2.0";

/// The first lines of every `NOTICE`: the project and its copyright, as the headers of its
/// source files give them (ADR-0003, Apache-2.0 only), and the license of each part of the
/// archive.
const HEADER: &str = "Agenticforge\n\
                      Copyright 2026 Joseph Anthony Abbott III\n\
                      \n\
                      Agenticforge is licensed under the Apache License, Version 2.0, which is in\n\
                      LICENSE. The rules and skills of Doctrina that it carries are licensed under\n\
                      the MIT License, which is in LICENSE-DOCTRINA.\n";

/// What comes before the packages, when the binary compiles any in.
const PACKAGES: &str = "\n\
                        The agenticforge binary also compiles in the packages below, each under the\n\
                        Apache License, Version 2.0. Each one's own NOTICE text, if it has one,\n\
                        follows its name, as section 4(d) of that license asks.\n";

/// A package that the binary compiles in, as the `NOTICE` lists it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Package {
    pub(super) name: String,
    pub(super) version: String,
    /// The text of its `NOTICE` file, if it has one.
    pub(super) notice: Option<String>,
}

/// A package that the binary compiles in, as `cargo metadata` lists it.
struct Compiled<'a> {
    name: &'a str,
    version: &'a str,
    /// Its `license`, or `None` when the manifest gives none.
    license: Option<&'a str>,
    /// The folder of its source, which holds its manifest.
    folder: &'a Path,
}

/// Lists the packages that the `agenticforge` binary compiles in, sorted by name and version,
/// each with the text of its `NOTICE` file, from `metadata`, the output of
/// `cargo metadata --filter-platform <target>` (CARGO-METADATA in `docs/specs.md`).
///
/// A package is compiled in when `agenticforge` reaches it through normal dependencies, those
/// whose `dep_kinds` include one with a `null` `kind`. A dev dependency serves only the tests, and
/// a build dependency only the build script, so neither is in the binary.
///
/// # Errors
///
/// - [`Error::Metadata`] when `metadata` lacks a field this reads, naming it.
/// - [`Error::NoPackage`] when no workspace member is `agenticforge`.
/// - [`Error::License`] for the first package, in that order, not under [`LICENSE`].
/// - The errors of [`notice_of`] for a package's `NOTICE`.
pub(super) fn packages(metadata: &Value) -> Result<Vec<Package>, Error> {
    let compiled = compiled_in(metadata)?;
    if let Some(package) = compiled
        .iter()
        .find(|package| package.license != Some(LICENSE))
    {
        return Err(Error::License {
            name: package.name.to_owned(),
            version: package.version.to_owned(),
            license: package.license.map(str::to_owned),
        });
    }
    compiled
        .iter()
        .map(|package| {
            Ok(Package {
                name: package.name.to_owned(),
                version: package.version.to_owned(),
                notice: notice_of(package.name, package.folder)?,
            })
        })
        .collect()
}

/// Lists the packages that `agenticforge` reaches through normal dependencies in `metadata`,
/// sorted by name and version.
fn compiled_in(metadata: &Value) -> Result<Vec<Compiled<'_>>, Error> {
    let mut packages = BTreeMap::new();
    for package in array(metadata, "packages")? {
        packages.insert(string(package, "id")?, package);
    }
    let root = array(metadata, "workspace_members")?
        .iter()
        .filter_map(Value::as_str)
        .find(|id| {
            packages
                .get(id)
                .and_then(|package| package.get("name"))
                .and_then(Value::as_str)
                == Some(PACKAGE)
        })
        .ok_or(Error::NoPackage)?;
    let mut nodes = BTreeMap::new();
    for node in array(field(metadata, "resolve")?, "nodes")? {
        nodes.insert(string(node, "id")?, array(node, "deps")?);
    }

    // Each package enters `reached` once, so the walk ends even if the graph had a cycle.
    let (mut reached, mut queue) = (BTreeSet::new(), vec![root]);
    while let Some(id) = queue.pop() {
        for dep in nodes.get(id).copied().ok_or(Error::Metadata("nodes"))? {
            let pkg = string(dep, "pkg")?;
            if is_normal(dep)? && pkg != root && reached.insert(pkg) {
                queue.push(pkg);
            }
        }
    }

    let mut compiled = Vec::with_capacity(reached.len());
    for id in reached {
        let package = packages.get(id).ok_or(Error::Metadata("packages"))?;
        let license = match field(package, "license")? {
            Value::String(license) => Some(license.as_str()),
            Value::Null => None,
            _ => return Err(Error::Metadata("license")),
        };
        let manifest = Path::new(string(package, "manifest_path")?);
        compiled.push(Compiled {
            name: string(package, "name")?,
            version: string(package, "version")?,
            license,
            folder: manifest.parent().ok_or(Error::Metadata("manifest_path"))?,
        });
    }
    compiled.sort_by_key(|package| (package.name, package.version));
    Ok(compiled)
}

/// Whether `dep`, an entry of a node's `deps`, is a normal dependency for some platform.
fn is_normal(dep: &Value) -> Result<bool, Error> {
    for kind in array(dep, "dep_kinds")? {
        if field(kind, "kind")?.is_null() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Reads the `NOTICE` file of the package `name`, whose source is in `folder`: the one file
/// there whose name starts with `NOTICE`, in any case, such as `NOTICE` or `notice.txt`.
///
/// # Errors
///
/// - [`Error::Io`] when `folder` can't be listed.
/// - [`Error::Notices`] when more than one file matches, because which to carry is a decision.
/// - [`Error::NotAFile`] when the one that matches isn't a file, such as a symbolic link.
/// - [`Error::NotUtf8`] when it isn't UTF-8 text.
fn notice_of(name: &str, folder: &Path) -> Result<Option<String>, Error> {
    let listing = |source| Error::Io {
        action: "list",
        path: folder.to_owned(),
        source,
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(listing)? {
        let file = entry.map_err(listing)?.file_name();
        let file = file.to_string_lossy();
        if file.to_ascii_uppercase().starts_with("NOTICE") {
            files.push(file.into_owned());
        }
    }
    files.sort();
    match files.as_slice() {
        [] => Ok(None),
        [file] => {
            let path = folder.join(file);
            String::from_utf8(read_file(&path)?)
                .map(Some)
                .map_err(|_| Error::NotUtf8(path))
        }
        _ => Err(Error::Notices {
            name: name.to_owned(),
            files,
        }),
    }
}

/// Writes the text of the `NOTICE` file for an archive whose binary compiles in `packages`.
pub(super) fn text(packages: &[Package]) -> String {
    let mut text = HEADER.to_owned();
    if !packages.is_empty() {
        text.push_str(PACKAGES);
    }
    for package in packages {
        // Writing to a `String` can't fail.
        let _ = write!(
            text,
            "\n{} {}\n  License: {LICENSE}\n",
            package.name, package.version
        );
        match &package.notice {
            None => text.push_str("  NOTICE: none\n"),
            Some(notice) => {
                text.push_str("  NOTICE:\n");
                for line in notice.lines() {
                    if !line.is_empty() {
                        text.push_str("    ");
                        text.push_str(line);
                    }
                    text.push('\n');
                }
            }
        }
    }
    text
}

/// The member `key` of `value`.
fn field<'a>(value: &'a Value, key: &'static str) -> Result<&'a Value, Error> {
    value.get(key).ok_or(Error::Metadata(key))
}

/// The string member `key` of `value`.
fn string<'a>(value: &'a Value, key: &'static str) -> Result<&'a str, Error> {
    field(value, key)?.as_str().ok_or(Error::Metadata(key))
}

/// The array member `key` of `value`.
fn array<'a>(value: &'a Value, key: &'static str) -> Result<&'a [Value], Error> {
    field(value, key)?.as_array().ok_or(Error::Metadata(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use agenticforge::formats::json;

    /// `cargo metadata` output whose `agenticforge` depends on `deps`, with the workspace members
    /// `agenticforge` and `xtask`, and the packages `deps` names. Each dependency is a package id,
    /// its `dep_kinds` as JSON, and its package's `license` as JSON.
    fn metadata(deps: &[(&str, &str, &str)], nodes: &str) -> Value {
        let packages = deps
            .iter()
            .map(|(id, _, license)| {
                format!(
                    r#",{{"id":"{id}","name":"{id}","version":"1.0.0","license":{license},"manifest_path":"/registry/{id}/Cargo.toml"}}"#
                )
            })
            .collect::<Vec<_>>()
            .concat();
        let root_deps: Vec<String> = deps
            .iter()
            .map(|(id, kinds, _)| format!(r#"{{"pkg":"{id}","dep_kinds":{kinds}}}"#))
            .collect();
        let text = format!(
            r#"{{"packages":[{{"id":"root","name":"agenticforge","version":"0.1.0","license":"Apache-2.0","manifest_path":"/repo/Cargo.toml"}},{{"id":"xtask","name":"xtask","version":"0.0.0","license":"Apache-2.0","manifest_path":"/repo/xtask/Cargo.toml"}}{packages}],"workspace_members":["xtask","root"],"resolve":{{"nodes":[{{"id":"root","deps":[{}]}},{{"id":"xtask","deps":[{{"pkg":"root","dep_kinds":[{{"kind":null}}]}}]}}{nodes}]}}}}"#,
            root_deps.join(",")
        );
        json::parse(text.as_bytes()).unwrap()
    }

    fn names(compiled: &[Compiled<'_>]) -> Vec<(String, Option<String>, String)> {
        compiled
            .iter()
            .map(|package| {
                (
                    package.name.to_owned(),
                    package.license.map(str::to_owned),
                    package.folder.display().to_string(),
                )
            })
            .collect()
    }

    #[test]
    fn follows_normal_dependencies_and_skips_dev_and_build_ones() {
        let metadata = metadata(
            &[
                (
                    "codec",
                    r#"[{"kind":null,"target":null}]"#,
                    r#""Apache-2.0""#,
                ),
                (
                    "tests-only",
                    r#"[{"kind":"dev","target":null}]"#,
                    r#""MIT""#,
                ),
                ("build-only", r#"[{"kind":"build","target":null}]"#, "null"),
                (
                    "inner",
                    r#"[{"kind":"dev","target":null},{"kind":null,"target":"cfg(unix)"}]"#,
                    r#""Apache-2.0""#,
                ),
                ("deep", "[]", r#""Apache-2.0""#),
            ],
            r#",{"id":"codec","deps":[{"pkg":"deep","dep_kinds":[{"kind":null}]},{"pkg":"inner","dep_kinds":[{"kind":null}]},{"pkg":"root","dep_kinds":[{"kind":null}]}]},{"id":"inner","deps":[]},{"id":"deep","deps":[]},{"id":"tests-only","deps":[{"pkg":"never","dep_kinds":[{"kind":null}]}]},{"id":"build-only","deps":[]}"#,
        );
        // The fixture's `manifest_path` minus its file name, spelled as the fixture spells it:
        // `Path::join` would add `\` on Windows, which `Path::parent` never does.
        let folder = |id: &str| format!("/registry/{id}");
        assert_eq!(
            names(&compiled_in(&metadata).unwrap()),
            [
                (
                    "codec".to_owned(),
                    Some("Apache-2.0".to_owned()),
                    folder("codec")
                ),
                (
                    "deep".to_owned(),
                    Some("Apache-2.0".to_owned()),
                    folder("deep")
                ),
                (
                    "inner".to_owned(),
                    Some("Apache-2.0".to_owned()),
                    folder("inner")
                ),
            ]
        );
    }

    #[test]
    fn lists_no_package_for_a_binary_with_no_dependencies() {
        assert!(compiled_in(&metadata(&[], "")).unwrap().is_empty());
    }

    #[test]
    fn refuses_a_package_not_under_apache_2_or_with_no_license() {
        for (license, expected) in [
            (r#""MIT OR Apache-2.0""#, Some("MIT OR Apache-2.0")),
            ("null", None),
        ] {
            let metadata = metadata(
                &[("codec", r#"[{"kind":null}]"#, license)],
                r#",{"id":"codec","deps":[]}"#,
            );
            assert_eq!(
                packages(&metadata),
                Err(Error::License {
                    name: "codec".to_owned(),
                    version: "1.0.0".to_owned(),
                    license: expected.map(str::to_owned),
                })
            );
        }
    }

    #[test]
    fn refuses_metadata_with_no_agenticforge_in_the_workspace() {
        let metadata = json::parse(
            br#"{"packages":[{"id":"x","name":"xtask"}],"workspace_members":["x","gone"],"resolve":{"nodes":[]}}"#,
        )
        .unwrap();
        assert_eq!(compiled_in(&metadata).err(), Some(Error::NoPackage));
    }

    /// Checks that [`compiled_in`] refuses each metadata text with the [`Error::Metadata`] of the
    /// field its case names.
    fn assert_lacks(cases: &[(String, &'static str)]) {
        for (text, missing) in cases {
            let metadata = json::parse(text.as_bytes()).unwrap();
            assert_eq!(
                compiled_in(&metadata).err(),
                Some(Error::Metadata(missing)),
                "{text}"
            );
        }
    }

    /// Metadata whose `agenticforge`, `root`, depends on `codec`, the package `codec(fields)`
    /// writes.
    fn with_codec(fields: &str) -> String {
        format!(
            r#"{{"packages":[{{"id":"root","name":"agenticforge"}},{{"id":"codec",{fields}}}],"workspace_members":["root"],"resolve":{{"nodes":[{{"id":"root","deps":[{{"pkg":"codec","dep_kinds":[{{"kind":null}}]}}]}},{{"id":"codec","deps":[]}}]}}}}"#
        )
    }

    #[test]
    fn names_each_field_that_the_dependency_graph_lacks() {
        let root = r#"{"id":"root","name":"agenticforge"}"#;
        let members = format!(r#""packages":[{root}],"workspace_members":["root"]"#);
        let nodes = |nodes: &str| format!(r#"{{{members},"resolve":{{"nodes":[{nodes}]}}}}"#);
        assert_lacks(&[
            ("{}".to_owned(), "packages"),
            (r#"{"packages":[{}]}"#.to_owned(), "id"),
            (format!(r#"{{"packages":[{root}]}}"#), "workspace_members"),
            (format!("{{{members}}}"), "resolve"),
            (format!(r#"{{{members},"resolve":{{}}}}"#), "nodes"),
            (nodes("{}"), "id"),
            (nodes(r#"{"id":"root"}"#), "deps"),
            (nodes(""), "nodes"),
            (nodes(r#"{"id":"root","deps":[{}]}"#), "pkg"),
            (
                nodes(r#"{"id":"root","deps":[{"pkg":"codec"}]}"#),
                "dep_kinds",
            ),
            (
                nodes(r#"{"id":"root","deps":[{"pkg":"codec","dep_kinds":[{}]}]}"#),
                "kind",
            ),
            (
                nodes(r#"{"id":"root","deps":[{"pkg":"codec","dep_kinds":[{"kind":null}]}]}"#),
                "nodes",
            ),
            (
                nodes(
                    r#"{"id":"root","deps":[{"pkg":"codec","dep_kinds":[{"kind":null}]}]},{"id":"codec","deps":[]}"#,
                ),
                "packages",
            ),
        ]);
    }

    #[test]
    fn names_each_field_that_a_compiled_in_package_lacks() {
        assert_lacks(&[
            (with_codec(r#""name":"codec""#), "license"),
            (with_codec(r#""license":1"#), "license"),
            (with_codec(r#""license":null"#), "manifest_path"),
            (
                with_codec(r#""license":null,"manifest_path":"","name":"codec","version":"1.0.0""#),
                "manifest_path",
            ),
            (
                with_codec(r#""license":null,"manifest_path":"/r/Cargo.toml""#),
                "name",
            ),
            (
                with_codec(r#""license":null,"manifest_path":"/r/Cargo.toml","name":"codec""#),
                "version",
            ),
        ]);
        // The complete package passes, so each case above failed for the field it names.
        let full = with_codec(
            r#""name":"codec","version":"1.0.0","license":"Apache-2.0","manifest_path":"/r/codec/Cargo.toml""#,
        );
        assert_eq!(
            compiled_in(&json::parse(full.as_bytes()).unwrap())
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn writes_the_header_alone_for_a_binary_with_no_packages() {
        assert_eq!(
            text(&[]),
            "Agenticforge\n\
             Copyright 2026 Joseph Anthony Abbott III\n\
             \n\
             Agenticforge is licensed under the Apache License, Version 2.0, which is in\n\
             LICENSE. The rules and skills of Doctrina that it carries are licensed under\n\
             the MIT License, which is in LICENSE-DOCTRINA.\n"
        );
    }

    #[test]
    fn indents_each_notice_and_keeps_its_blank_lines_blank() {
        let packages = [
            Package {
                name: "cargobay-codec".to_owned(),
                version: "0.1.0".to_owned(),
                notice: Some(
                    "Cargobay\r\nCopyright 2026 Joseph Anthony Abbott III\n\n  Indented."
                        .to_owned(),
                ),
            },
            Package {
                name: "plain".to_owned(),
                version: "2.0.0".to_owned(),
                notice: None,
            },
        ];
        assert_eq!(
            text(&packages),
            format!(
                "{HEADER}\n\
                 The agenticforge binary also compiles in the packages below, each under the\n\
                 Apache License, Version 2.0. Each one's own NOTICE text, if it has one,\n\
                 follows its name, as section 4(d) of that license asks.\n\
                 \n\
                 cargobay-codec 0.1.0\n\
                 \x20 License: Apache-2.0\n\
                 \x20 NOTICE:\n\
                 \x20   Cargobay\n\
                 \x20   Copyright 2026 Joseph Anthony Abbott III\n\
                 \n\
                 \x20     Indented.\n\
                 \n\
                 plain 2.0.0\n\
                 \x20 License: Apache-2.0\n\
                 \x20 NOTICE: none\n"
            )
        );
    }
}
