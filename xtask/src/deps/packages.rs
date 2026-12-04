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

//! The package check: every package in the tree is a workspace member or a first-party crate.
//!
//! `cargo metadata` without `--filter-platform` lists the packages for every target, and it
//! lists normal, build, and dev dependencies alike, so a dependency that only Windows or only the
//! tests use is checked too.

use agenticforge::formats::json::Value;

use super::{Error, Problem, Report};

/// The crates from crates.io that `deps` accepts besides the workspace members.
///
/// A crate belongs here only when every owner that crates.io lists is one of the **Allowed
/// publishers** in `.claude/rules/dependencies.md`, and the build-or-buy register in
/// `docs/02-dependency-policy.md` gives the date its owners were checked. Task M1.9 adopted
/// `cargobay-codec` (ADR-0016, `cargobay-codec` reads and writes JSON and TOML).
pub(super) const FIRST_PARTY_CRATES: &[&str] = &["cargobay-codec"];

/// The `source` that `cargo metadata` gives a package from crates.io. Cargo writes this value
/// even when it reads crates.io through its sparse index.
const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// Checks every package in `metadata`, the output of `cargo metadata --format-version 1`, and
/// accepts the workspace members and the crates.io crates named in `first_party`.
///
/// # Errors
///
/// Returns [`Error::MetadataShape`] when `metadata` lacks a field the check reads.
pub(super) fn check(
    metadata: &Value,
    first_party: &[&str],
    report: &mut Report,
) -> Result<(), Error> {
    let members = metadata
        .get("workspace_members")
        .and_then(Value::as_array)
        .ok_or(Error::MetadataShape("workspace_members"))?
        .iter()
        .map(|member| {
            member
                .as_str()
                .ok_or(Error::MetadataShape("workspace_members[]"))
        })
        .collect::<Result<Vec<&str>, Error>>()?;
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or(Error::MetadataShape("packages"))?;
    for package in packages {
        let field = |name: &'static str, shape: &'static str| {
            package
                .get(name)
                .and_then(Value::as_str)
                .ok_or(Error::MetadataShape(shape))
        };
        let id = field("id", "packages[].id")?;
        let name = field("name", "packages[].name")?;
        let version = field("version", "packages[].version")?;
        let source = match package.get("source") {
            Some(Value::String(source)) => Some(source.as_str()),
            Some(Value::Null) => None,
            _ => return Err(Error::MetadataShape("packages[].source")),
        };
        report.packages += 1;
        let first_party_crate = source == Some(CRATES_IO) && first_party.contains(&name);
        if !(members.contains(&id) || first_party_crate) {
            report.problems.push(Problem::ThirdPartyPackage {
                name: name.to_owned(),
                version: version.to_owned(),
                source: source.map(str::to_owned),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use agenticforge::formats::json;

    const MEMBER: &str = "path+file:///repo#agenticforge@0.1.0";

    /// `cargo metadata` output with the workspace member above and `packages`, each written as
    /// `(id, name, version, source)`, where `source` is a JSON value.
    fn metadata(packages: &[(&str, &str, &str, &str)]) -> Value {
        let packages: Vec<String> = packages
            .iter()
            .map(|(id, name, version, source)| {
                format!(
                    r#"{{"id": "{id}", "name": "{name}", "version": "{version}", "source": {source}, "dependencies": []}}"#
                )
            })
            .collect();
        json::parse(
            format!(
                r#"{{"packages": [{}], "workspace_members": ["{MEMBER}"], "version": 1}}"#,
                packages.join(", ")
            )
            .as_bytes(),
        )
        .unwrap()
    }

    fn crates_io(name: &str, version: &str) -> (String, String) {
        (
            format!("{CRATES_IO}#{name}@{version}"),
            format!("\"{CRATES_IO}\""),
        )
    }

    fn run(metadata: &Value, first_party: &[&str]) -> Result<Report, Error> {
        let mut report = Report::default();
        check(metadata, first_party, &mut report).map(|()| report)
    }

    #[test]
    fn accepts_workspace_members() {
        let metadata = metadata(&[(MEMBER, "agenticforge", "0.1.0", "null")]);
        assert_eq!(
            run(&metadata, &[]).unwrap(),
            Report {
                packages: 1,
                ..Report::default()
            }
        );
    }

    #[test]
    fn accepts_a_first_party_crate_from_crates_io() {
        let (id, source) = crates_io("lunaferra-json", "0.1.0");
        let metadata = metadata(&[
            (MEMBER, "agenticforge", "0.1.0", "null"),
            (&id, "lunaferra-json", "0.1.0", &source),
        ]);
        assert_eq!(
            run(&metadata, &["lunaferra-json"]).unwrap(),
            Report {
                packages: 2,
                ..Report::default()
            }
        );
    }

    #[test]
    fn accepts_cargobay_codec_from_crates_io_on_the_real_list() {
        let (id, source) = crates_io("cargobay-codec", "0.1.0");
        let metadata = metadata(&[
            (MEMBER, "agenticforge", "0.1.0", "null"),
            (&id, "cargobay-codec", "0.1.0", &source),
        ]);
        assert_eq!(
            run(&metadata, FIRST_PARTY_CRATES).unwrap(),
            Report {
                packages: 2,
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_a_crate_not_on_the_first_party_list() {
        let (id, source) = crates_io("serde", "1.0.228");
        let metadata = metadata(&[(&id, "serde", "1.0.228", &source)]);
        assert_eq!(
            run(&metadata, &["lunaferra-json"]).unwrap().problems,
            vec![Problem::ThirdPartyPackage {
                name: "serde".to_owned(),
                version: "1.0.228".to_owned(),
                source: Some(CRATES_IO.to_owned()),
            }]
        );
    }

    #[test]
    fn rejects_a_listed_name_from_another_source() {
        let git = "git+https://github.com/someone/lunaferra-json?rev=1#0123456789abcdef";
        let other_registry = "sparse+https://registry.example/index/";
        let metadata = metadata(&[
            ("git-id", "lunaferra-json", "0.1.0", &format!("\"{git}\"")),
            (
                "registry-id",
                "lunaferra-json",
                "0.1.0",
                &format!("\"{other_registry}\""),
            ),
            ("path-id", "lunaferra-json", "0.1.0", "null"),
        ]);
        let problem = |source: Option<&str>| Problem::ThirdPartyPackage {
            name: "lunaferra-json".to_owned(),
            version: "0.1.0".to_owned(),
            source: source.map(str::to_owned),
        };
        assert_eq!(
            run(&metadata, &["lunaferra-json"]).unwrap().problems,
            vec![
                problem(Some(git)),
                problem(Some(other_registry)),
                problem(None),
            ]
        );
    }

    #[test]
    fn rejects_a_name_one_character_away_from_a_listed_one() {
        let (id, source) = crates_io("lunaferra-jsn", "0.1.0");
        let metadata = metadata(&[(&id, "lunaferra-jsn", "0.1.0", &source)]);
        assert_eq!(
            run(&metadata, &["lunaferra-json"]).unwrap().problems,
            vec![Problem::ThirdPartyPackage {
                name: "lunaferra-jsn".to_owned(),
                version: "0.1.0".to_owned(),
                source: Some(CRATES_IO.to_owned()),
            }]
        );
    }

    #[test]
    fn reads_real_cargo_metadata_output() {
        // Trimmed from `cargo metadata --format-version 1` for this workspace with Cargo 1.100.0.
        let text = r#"{"packages":[{"name":"agenticforge","version":"0.1.0","id":"path+file:///repo#agenticforge@0.1.0","license":"Apache-2.0","license_file":null,"description":null,"source":null,"dependencies":[],"targets":[{"kind":["lib"],"crate_types":["lib"],"name":"agenticforge","src_path":"/repo/src/lib.rs","edition":"2024","doc":true,"doctest":true,"test":true}],"features":{},"manifest_path":"/repo/Cargo.toml","metadata":null,"publish":null,"authors":[],"categories":[],"keywords":[],"readme":"README.md","repository":null,"homepage":null,"documentation":null,"edition":"2024","links":null,"default_run":null,"rust_version":"1.100"},{"name":"xtask","version":"0.0.0","id":"path+file:///repo/xtask#0.0.0","license":"Apache-2.0","license_file":null,"description":null,"source":null,"dependencies":[],"targets":[],"features":{},"manifest_path":"/repo/xtask/Cargo.toml","metadata":null,"publish":[],"authors":[],"categories":[],"keywords":[],"readme":null,"repository":null,"homepage":null,"documentation":null,"edition":"2024","links":null,"default_run":null,"rust_version":"1.100"}],"workspace_members":["path+file:///repo/xtask#0.0.0","path+file:///repo#agenticforge@0.1.0"],"workspace_default_members":["path+file:///repo/xtask#0.0.0","path+file:///repo#agenticforge@0.1.0"],"resolve":{"nodes":[],"root":"path+file:///repo#agenticforge@0.1.0"},"target_directory":"/repo/target","build_directory":"/repo/target","version":1,"workspace_root":"/repo","metadata":null}"#;
        assert_eq!(
            run(&json::parse(text.as_bytes()).unwrap(), FIRST_PARTY_CRATES).unwrap(),
            Report {
                packages: 2,
                ..Report::default()
            }
        );
    }

    #[test]
    fn rejects_metadata_without_the_fields_it_reads() {
        let cases = [
            (r#"{"packages": []}"#, "workspace_members"),
            (
                r#"{"packages": [], "workspace_members": [1]}"#,
                "workspace_members[]",
            ),
            (r#"{"workspace_members": []}"#, "packages"),
            (r#"{"packages": {}, "workspace_members": []}"#, "packages"),
            (
                r#"{"packages": [{"name": "a", "version": "1", "source": null}], "workspace_members": []}"#,
                "packages[].id",
            ),
            (
                r#"{"packages": [{"id": "a", "version": "1", "source": null}], "workspace_members": []}"#,
                "packages[].name",
            ),
            (
                r#"{"packages": [{"id": "a", "name": "a", "source": null}], "workspace_members": []}"#,
                "packages[].version",
            ),
            (
                r#"{"packages": [{"id": "a", "name": "a", "version": "1"}], "workspace_members": []}"#,
                "packages[].source",
            ),
            (
                r#"{"packages": [{"id": "a", "name": "a", "version": "1", "source": 1}], "workspace_members": []}"#,
                "packages[].source",
            ),
        ];
        for (text, field) in cases {
            let error = run(&json::parse(text.as_bytes()).unwrap(), &[]).unwrap_err();
            assert!(
                matches!(error, Error::MetadataShape(f) if f == field),
                "{text}: {error:?}"
            );
        }
    }
}
