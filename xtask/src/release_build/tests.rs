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

//! The tests of `release build`, run on a fixture repository with a fake for Cargo, `tar`, and the
//! built binary.

use super::*;
use crate::repo::TempDir;
use std::collections::BTreeMap;

const LINUX: Target = Target("x86_64-unknown-linux-musl");
const MACOS: Target = Target("aarch64-apple-darwin");
const WINDOWS: Target = Target("x86_64-pc-windows-msvc");

/// The `NOTICE` that the fixture's build gives, with `cargobay-codec` and its `NOTICE`.
const NOTICE_TEXT: &str = "Agenticforge\n\
                           Copyright 2026 Joseph Anthony Abbott III\n\
                           \n\
                           Agenticforge is licensed under the Apache License, Version 2.0, which is in\n\
                           LICENSE. The rules and skills of Doctrina that it carries are licensed under\n\
                           the MIT License, which is in LICENSE-DOCTRINA.\n\
                           \n\
                           The agenticforge binary also compiles in the packages below, each under the\n\
                           Apache License, Version 2.0. Each one's own NOTICE text, if it has one,\n\
                           follows its name, as section 4(d) of that license asks.\n\
                           \n\
                           cargobay-codec 0.1.0\n\
                           \x20 License: Apache-2.0\n\
                           \x20 NOTICE:\n\
                           \x20   Cargobay\n\
                           \x20   Copyright 2026 Joseph Anthony Abbott III\n";

/// What the fake `doctrina` server answers.
const ANSWERS_TEXT: &str = concat!(
    r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"doctrina","version":"0.1.1"}}}"#,
    "\n",
    r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"list_entries"}]}}"#,
    "\n",
);

/// What the fake `tar` writes as the archive.
const TAR_TEXT: &str = "a tar archive";

/// A JSON string that holds `path`, escaped, so a Windows path's `\` stays a `\`.
fn json_path(path: &Path) -> String {
    json::to_string_compact(&Value::String(path.display().to_string()))
}

/// A repository root at version 0.2.0 with the files an archive carries, a built binary for each
/// kind of target, and the source of `cargobay-codec` with its `NOTICE`, in a temporary folder of
/// the test's own.
struct Fixture {
    dir: TempDir,
}

impl Fixture {
    fn new(test: &str) -> Fixture {
        let dir = TempDir::new(&format!("release-build-{test}"));
        dir.write(
            "repo/Cargo.toml",
            "[package]\nname = \"agenticforge\"\nversion = \"0.2.0\"\n",
        );
        dir.write("repo/LICENSE", "Apache License\n");
        dir.write("repo/catalog/doctrina/LICENSE", "MIT License\n");
        dir.write("repo/README.md", "# Agenticforge\n");
        dir.write("build/agenticforge", "a binary");
        dir.write("build/agenticforge.exe", "a Windows binary");
        dir.write("registry/cargobay-codec-0.1.0/Cargo.toml", "");
        dir.write(
            "registry/cargobay-codec-0.1.0/NOTICE",
            "Cargobay\nCopyright 2026 Joseph Anthony Abbott III\n",
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let binary = dir.0.join("build/agenticforge");
            fs::set_permissions(binary, fs::Permissions::from_mode(0o755)).unwrap();
        }
        Fixture { dir }
    }

    fn root(&self) -> PathBuf {
        self.dir.0.join("repo")
    }

    fn out(&self) -> PathBuf {
        self.dir.0.join("dist")
    }

    fn work(&self) -> PathBuf {
        self.root().join("target").join(WORK)
    }

    fn stage(&self, target: Target) -> PathBuf {
        self.work().join(format!("agenticforge-0.2.0-{}", target.0))
    }

    fn smoke(&self, target: Target) -> PathBuf {
        self.work().join(format!("smoke-{}", target.0))
    }

    /// `cargo metadata` output in which `agenticforge` depends on `cargobay-codec`, whose
    /// `license` is `license`, a JSON value, and `xtask` depends on `agenticforge`.
    fn metadata(&self, license: &str) -> String {
        let manifest = json_path(&self.dir.0.join("registry/cargobay-codec-0.1.0/Cargo.toml"));
        format!(
            r#"{{"packages":[{{"id":"root","name":"agenticforge","version":"0.2.0","license":"Apache-2.0","manifest_path":"/repo/Cargo.toml"}},{{"id":"xtask","name":"xtask","version":"0.0.0","license":"Apache-2.0","manifest_path":"/repo/xtask/Cargo.toml"}},{{"id":"codec","name":"cargobay-codec","version":"0.1.0","license":{license},"manifest_path":{manifest}}}],"workspace_members":["xtask","root"],"resolve":{{"nodes":[{{"id":"root","deps":[{{"pkg":"codec","dep_kinds":[{{"kind":null,"target":null}}]}}]}},{{"id":"codec","deps":[]}},{{"id":"xtask","deps":[{{"pkg":"root","dep_kinds":[{{"kind":null,"target":null}}]}}]}}]}},"target_directory":"/repo/target","version":1}}"#
        )
    }

    /// The build's messages, as Cargo prints them, naming `binary` in the fixture's `build/`.
    fn messages(&self, binary: &str) -> String {
        format!(
            "{}\n{}\n{}\n",
            r#"{"reason":"compiler-artifact","target":{"name":"cargobay_codec"},"executable":null}"#,
            format_args!(
                r#"{{"reason":"compiler-artifact","target":{{"name":"agenticforge"}},"executable":{}}}"#,
                json_path(&self.dir.0.join("build").join(binary))
            ),
            r#"{"reason":"build-finished","success":true}"#,
        )
    }

    /// A fake whose every program gives what a good build of `target` gives.
    fn fake(&self, target: Target) -> Fake {
        let printed = [
            (METADATA, self.metadata(r#""Apache-2.0""#)),
            (BUILD, self.messages(target.binary())),
            (
                smoke::VERSION,
                "agenticforge 0.2.0\nDoctrina commit 0123456789abcdef\n".to_owned(),
            ),
            (
                smoke::LIST,
                "Rules:\n   1  writing  how to write\n".to_owned(),
            ),
            (smoke::MCP, ANSWERS_TEXT.to_owned()),
        ];
        Fake {
            printed: printed.into_iter().collect(),
            fails: None,
            calls: Vec::new(),
            inputs: Vec::new(),
        }
    }

    /// Runs the command for `target` on the fixture with `fake`, and returns the exit code and
    /// what was written to standard output and standard error.
    fn run(&self, target: Target, fake: &mut Fake) -> (u8, String, String) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = run_with(
            &self.root(),
            OsStr::new("cargo"),
            target,
            &self.out(),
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

    /// The commands that a good run for `target` gives, in order, through the last one named.
    fn calls(&self, target: Target, through: &'static str) -> Vec<String> {
        let root = self.root();
        let staged = self.stage(target).join(target.binary());
        let smoke = self.smoke(target);
        let name = format!("agenticforge-0.2.0-{}", target.0);
        let all = [
            (
                METADATA,
                format!(
                    "cargo metadata --format-version 1 --locked --filter-platform {} (in {})",
                    target.0,
                    root.display()
                ),
            ),
            (
                BUILD,
                format!(
                    "cargo build --locked --profile dist --target {} --package agenticforge --bin \
                     agenticforge --message-format=json-render-diagnostics (in {})",
                    target.0,
                    root.display()
                ),
            ),
            (
                smoke::VERSION,
                format!("{} --version (in {})", staged.display(), smoke.display()),
            ),
            (
                smoke::LIST,
                format!("{} list (in {})", staged.display(), smoke.display()),
            ),
            (
                smoke::MCP,
                format!("{} mcp doctrina (in {})", staged.display(), smoke.display()),
            ),
            (
                TAR,
                format!(
                    "tar -czf {} -C {} {name}",
                    self.out().join(format!("{name}.tar.gz")).display(),
                    self.work().display()
                ),
            ),
        ];
        let mut calls = Vec::new();
        for (name, call) in all {
            if (name == smoke::MCP && !target.is_linux()) || (name == TAR && target.is_windows()) {
                continue;
            }
            calls.push(call);
            if name == through {
                break;
            }
        }
        calls
    }
}

/// Stands in for Cargo, `tar`, and the built binary: it records each command and its input, and
/// returns what `printed` holds for the command's name. Its `tar` writes [`TAR_TEXT`] as the
/// archive.
struct Fake {
    printed: BTreeMap<&'static str, String>,
    /// The name of the one command that can't start, if any.
    fails: Option<&'static str>,
    calls: Vec<String>,
    /// The input of each command that had one, with the command's name.
    inputs: Vec<(&'static str, String)>,
}

impl Programs for Fake {
    fn output(
        &mut self,
        name: &'static str,
        command: &mut Command,
        input: &[u8],
    ) -> Result<Vec<u8>, CommandError> {
        self.calls.push(render(command));
        if !input.is_empty() {
            self.inputs
                .push((name, String::from_utf8(input.to_vec()).unwrap()));
        }
        if self.fails == Some(name) {
            return Err(CommandError::Spawn {
                command: name,
                source: io::Error::new(io::ErrorKind::NotFound, "not found"),
            });
        }
        if name == TAR {
            let archive = command.get_args().nth(1).unwrap();
            fs::write(archive, TAR_TEXT).unwrap();
        }
        Ok(self
            .printed
            .get(name)
            .cloned()
            .unwrap_or_default()
            .into_bytes())
    }
}

/// `command` as one line: the program, its arguments, and the folder it runs in.
fn render(command: &Command) -> String {
    let mut line = command.get_program().to_string_lossy().into_owned();
    for arg in command.get_args() {
        line.push(' ');
        line.push_str(&arg.to_string_lossy());
    }
    if let Some(dir) = command.get_current_dir() {
        line.push_str(" (in ");
        line.push_str(&dir.display().to_string());
        line.push(')');
    }
    line
}

/// The files in `folder`, sorted by name, with their contents.
fn listing(folder: &Path) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                fs::read_to_string(&path).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

/// Every file and folder under `folder`, sorted, each by its path from `folder` with `/` between
/// the parts, and each file with its contents.
fn tree(folder: &Path) -> Vec<(String, Option<String>)> {
    fn walk(folder: &Path, prefix: &str, entries: &mut Vec<(String, Option<String>)>) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = format!("{prefix}{}", path.file_name().unwrap().to_string_lossy());
            if path.is_dir() {
                walk(&path, &format!("{name}/"), entries);
                entries.push((name, None));
            } else {
                let contents = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
                entries.push((name, Some(contents)));
            }
        }
    }
    let mut entries = Vec::new();
    walk(folder, "", &mut entries);
    entries.sort();
    entries
}

/// The files that a good build stages, sorted by name, with `binary`'s name and text.
fn staged(binary: (&str, &str)) -> Vec<(String, String)> {
    let mut files = vec![
        ("LICENSE".to_owned(), "Apache License\n".to_owned()),
        ("LICENSE-DOCTRINA".to_owned(), "MIT License\n".to_owned()),
        ("NOTICE".to_owned(), NOTICE_TEXT.to_owned()),
        ("README.md".to_owned(), "# Agenticforge\n".to_owned()),
        (binary.0.to_owned(), binary.1.to_owned()),
    ];
    files.sort();
    files
}

/// Runs the build of `target` on `fixture` with `fake`, and returns its error.
fn build_error(fixture: &Fixture, target: Target, fake: &mut dyn Programs) -> Error {
    build(
        &fixture.root(),
        OsStr::new("cargo"),
        target,
        &fixture.out(),
        fake,
    )
    .unwrap_err()
}

/// What standard error holds when a run for `target` fails with `problem`.
fn failed(target: Target, problem: &str) -> String {
    format!(
        "cargo xtask release build: building `agenticforge` for {} with the `dist` profile\n\
         cargo xtask release build: {problem}\n",
        target.0
    )
}

#[test]
fn builds_smoke_tests_and_archives_a_linux_target_with_tar() {
    let fixture = Fixture::new("linux");
    let mut fake = fixture.fake(LINUX);
    let archive = fixture
        .out()
        .join("agenticforge-0.2.0-x86_64-unknown-linux-musl.tar.gz");
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            0,
            "archive=agenticforge-0.2.0-x86_64-unknown-linux-musl.tar.gz\n\
             binary_size=8\n\
             archive_size=13\n"
                .to_owned(),
            format!(
                "cargo xtask release build: building `agenticforge` for x86_64-unknown-linux-musl \
                 with the `dist` profile\n\
                 cargo xtask release build: the smoke test passed; wrote {}, 13 bytes, with a \
                 binary of 8 bytes\n",
                archive.display()
            )
        )
    );
    assert_eq!(fake.calls, fixture.calls(LINUX, TAR));
    assert_eq!(fake.inputs, [(smoke::MCP, smoke::CONVERSATION.to_owned())]);
    assert_eq!(
        listing(&fixture.stage(LINUX)),
        staged(("agenticforge", "a binary"))
    );
    assert_eq!(listing(&fixture.smoke(LINUX)), []);
    assert_eq!(fs::read_to_string(archive).unwrap(), TAR_TEXT);
}

#[cfg(unix)]
#[test]
fn keeps_the_binary_executable() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new("executable");
    let mut fake = fixture.fake(LINUX);
    assert_eq!(fixture.run(LINUX, &mut fake).0, 0);
    let staged = fixture.stage(LINUX).join("agenticforge");
    let mode = fs::metadata(staged).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o755);
}

#[test]
fn writes_only_the_archive_and_its_folders_under_target() {
    let fixture = Fixture::new("writes");
    let before = tree(&fixture.dir.0);
    let mut fake = fixture.fake(LINUX);
    assert_eq!(fixture.run(LINUX, &mut fake).0, 0);
    let after = tree(&fixture.dir.0);
    let kept: Vec<_> = before
        .iter()
        .filter(|entry| after.contains(entry))
        .collect();
    assert_eq!(kept.len(), before.len());
    let added: Vec<&str> = after
        .iter()
        .filter(|entry| !before.contains(entry))
        .map(|(path, _)| path.as_str())
        .collect();
    let stage = "repo/target/release-build/agenticforge-0.2.0-x86_64-unknown-linux-musl";
    assert_eq!(
        added,
        [
            "dist".to_owned(),
            "dist/agenticforge-0.2.0-x86_64-unknown-linux-musl.tar.gz".to_owned(),
            "repo/target".to_owned(),
            "repo/target/release-build".to_owned(),
            stage.to_owned(),
            format!("{stage}/LICENSE"),
            format!("{stage}/LICENSE-DOCTRINA"),
            format!("{stage}/NOTICE"),
            format!("{stage}/README.md"),
            format!("{stage}/agenticforge"),
            "repo/target/release-build/smoke-x86_64-unknown-linux-musl".to_owned(),
        ]
    );
}

#[test]
fn skips_the_mcp_conversation_for_macos() {
    let fixture = Fixture::new("macos");
    let mut fake = fixture.fake(MACOS);
    assert_eq!(fixture.run(MACOS, &mut fake).0, 0);
    assert_eq!(fake.calls, fixture.calls(MACOS, TAR));
    assert_eq!(fake.inputs, []);
}

#[test]
fn writes_a_stored_zip_for_a_windows_target() {
    let fixture = Fixture::new("windows");
    let mut fake = fixture.fake(WINDOWS);
    let (code, stdout, _) = fixture.run(WINDOWS, &mut fake);
    let name = "agenticforge-0.2.0-x86_64-pc-windows-msvc";
    let archive = fs::read(fixture.out().join(format!("{name}.zip"))).unwrap();
    assert_eq!(
        (code, stdout),
        (
            0,
            format!(
                "archive={name}.zip\nbinary_size=16\narchive_size={}\n",
                archive.len()
            )
        )
    );
    assert_eq!(fake.calls, fixture.calls(WINDOWS, smoke::LIST));
    let files = [
        ("agenticforge.exe", "a Windows binary"),
        ("LICENSE", "Apache License\n"),
        ("LICENSE-DOCTRINA", "MIT License\n"),
        ("NOTICE", NOTICE_TEXT),
        ("README.md", "# Agenticforge\n"),
    ];
    assert_eq!(
        zip::read(&archive),
        files
            .map(|(file, text)| (format!("{name}/{file}"), text.as_bytes().to_vec()))
            .to_vec()
    );
}

#[test]
fn replaces_what_an_earlier_run_left_in_its_folders() {
    let fixture = Fixture::new("rerun");
    fixture.dir.write(
        "repo/target/release-build/agenticforge-0.2.0-x86_64-unknown-linux-musl/old",
        "stale",
    );
    fixture.dir.write(
        "repo/target/release-build/smoke-x86_64-unknown-linux-musl/old",
        "stale",
    );
    fixture.dir.write(
        "dist/agenticforge-0.2.0-x86_64-unknown-linux-musl.tar.gz",
        "an old archive",
    );
    let mut fake = fixture.fake(LINUX);
    assert_eq!(fixture.run(LINUX, &mut fake).0, 0);
    assert_eq!(
        listing(&fixture.stage(LINUX)),
        staged(("agenticforge", "a binary"))
    );
    assert_eq!(listing(&fixture.smoke(LINUX)), []);
    assert_eq!(
        listing(&fixture.out()),
        [(
            "agenticforge-0.2.0-x86_64-unknown-linux-musl.tar.gz".to_owned(),
            TAR_TEXT.to_owned()
        )]
    );
}

#[test]
fn refuses_a_binary_that_prints_another_version_and_writes_no_archive() {
    let fixture = Fixture::new("version");
    let mut fake = fixture.fake(LINUX);
    fake.printed
        .insert(smoke::VERSION, "agenticforge 0.1.0\n".to_owned());
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "the smoke test failed: `agenticforge --version` printed `agenticforge 0.1.0`, \
                 where it should print `agenticforge 0.2.0` on its first line"
            )
        )
    );
    assert_eq!(fake.calls, fixture.calls(LINUX, smoke::VERSION));
    assert!(!fixture.out().exists());
}

#[test]
fn refuses_a_list_that_does_not_start_with_the_rules() {
    let fixture = Fixture::new("list");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(smoke::LIST, String::new());
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "the smoke test failed: `agenticforge list` printed ``, where it should print \
                 `Rules:` on its first line"
            )
        )
    );
    assert_eq!(fake.calls, fixture.calls(LINUX, smoke::LIST));
}

#[test]
fn refuses_an_mcp_conversation_that_does_not_answer() {
    let fixture = Fixture::new("mcp");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(smoke::MCP, String::new());
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "the smoke test failed: `agenticforge mcp doctrina` printed 0 lines, where it \
                 should print an `initialize` result from `doctrina`, then a `tools/list` result \
                 with at least one tool, one message to a line"
            )
        )
    );
    assert!(!fixture.out().exists());
}

#[test]
fn refuses_a_smoke_test_run_that_prints_text_that_is_not_utf8() {
    /// A binary that prints a byte that isn't UTF-8 for every run.
    struct NotUtf8;
    impl Programs for NotUtf8 {
        fn output(
            &mut self,
            _: &'static str,
            _: &mut Command,
            _: &[u8],
        ) -> Result<Vec<u8>, CommandError> {
            Ok(b"agenticforge \xFF\n".to_vec())
        }
    }
    let fixture = Fixture::new("smoke-utf8");
    let binary = fixture.dir.0.join("build/agenticforge");
    assert_eq!(
        smoke::test(&mut NotUtf8, &binary, &fixture.dir.0, "0.2.0", LINUX),
        Err(Error::Command(CommandError::NotUtf8 {
            command: smoke::VERSION
        }))
    );
}

#[test]
fn stops_when_a_program_cannot_run() {
    for (fails, through, problem) in [
        (
            METADATA,
            METADATA,
            "couldn't run `cargo metadata`: not found",
        ),
        (
            BUILD,
            BUILD,
            "couldn't run `cargo build --profile dist`: not found",
        ),
        (
            smoke::MCP,
            smoke::MCP,
            "couldn't run `agenticforge mcp doctrina`: not found",
        ),
        (TAR, TAR, "couldn't run `tar`: not found"),
    ] {
        let fixture = Fixture::new(&format!("cannot-run-{}", fails.replace(' ', "-")));
        let mut fake = fixture.fake(LINUX);
        fake.fails = Some(fails);
        assert_eq!(
            fixture.run(LINUX, &mut fake),
            (1, String::new(), failed(LINUX, problem)),
            "{fails}"
        );
        assert_eq!(fake.calls, fixture.calls(LINUX, through), "{fails}");
    }
}

#[test]
fn stops_before_building_when_a_package_is_not_under_apache_2() {
    let fixture = Fixture::new("license");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(METADATA, fixture.metadata(r#""MIT""#));
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "the binary compiles in cargobay-codec 0.1.0, under `MIT`, but an archive carries \
                 the license text of Apache-2.0 alone: decide how it carries this package's \
                 license before building"
            )
        )
    );
    assert_eq!(fake.calls, fixture.calls(LINUX, METADATA));
}

#[test]
fn names_a_package_that_gives_no_license() {
    let fixture = Fixture::new("no-license");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(METADATA, fixture.metadata("null"));
    let (code, _, stderr) = fixture.run(LINUX, &mut fake);
    assert_eq!(
        (code, stderr),
        (
            1,
            failed(
                LINUX,
                "the binary compiles in cargobay-codec 0.1.0, under no license, but an archive \
                 carries the license text of Apache-2.0 alone: decide how it carries this \
                 package's license before building"
            )
        )
    );
}

#[test]
fn refuses_a_package_with_more_than_one_notice_file() {
    let fixture = Fixture::new("notices");
    fixture
        .dir
        .write("registry/cargobay-codec-0.1.0/notice.md", "More notices\n");
    let mut fake = fixture.fake(LINUX);
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "the source of cargobay-codec has more than one NOTICE file, NOTICE and \
                 notice.md: decide which the archive's NOTICE carries before building"
            )
        )
    );
}

#[test]
fn reads_a_notice_file_under_another_name() {
    let fixture = Fixture::new("notice-txt");
    let registry = fixture.dir.0.join("registry/cargobay-codec-0.1.0");
    fs::rename(registry.join("NOTICE"), registry.join("Notice.txt")).unwrap();
    let mut fake = fixture.fake(LINUX);
    assert_eq!(fixture.run(LINUX, &mut fake).0, 0);
    assert_eq!(
        fs::read_to_string(fixture.stage(LINUX).join("NOTICE")).unwrap(),
        NOTICE_TEXT
    );
}

#[test]
fn writes_none_for_a_package_with_no_notice_file() {
    let fixture = Fixture::new("no-notice");
    fs::remove_file(fixture.dir.0.join("registry/cargobay-codec-0.1.0/NOTICE")).unwrap();
    let mut fake = fixture.fake(LINUX);
    assert_eq!(fixture.run(LINUX, &mut fake).0, 0);
    let notice = fs::read_to_string(fixture.stage(LINUX).join("NOTICE")).unwrap();
    assert!(notice.ends_with("\ncargobay-codec 0.1.0\n  License: Apache-2.0\n  NOTICE: none\n"));
}

#[test]
fn refuses_a_notice_file_that_is_not_utf8() {
    let fixture = Fixture::new("notice-utf8");
    fixture
        .dir
        .write("registry/cargobay-codec-0.1.0/NOTICE", b"Cargobay \xFF\n");
    let mut fake = fixture.fake(LINUX);
    // Joined to the source folder as the code joins it, so Windows puts `\` before `NOTICE`.
    let notice = fixture
        .dir
        .0
        .join("registry/cargobay-codec-0.1.0")
        .join("NOTICE");
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(LINUX, &format!("{} isn't UTF-8 text", notice.display()))
        )
    );
}

#[test]
fn refuses_a_package_whose_source_is_missing() {
    let fixture = Fixture::new("no-source");
    fs::remove_dir_all(fixture.dir.0.join("registry")).unwrap();
    let error = build_error(&fixture, LINUX, &mut fixture.fake(LINUX));
    let folder = fixture.dir.0.join("registry/cargobay-codec-0.1.0");
    assert!(
        matches!(&error, Error::Io { action: "list", path, source }
            if *path == folder && source.kind() == io::ErrorKind::NotFound),
        "{error:?}"
    );
}

#[cfg(unix)]
#[test]
fn refuses_a_notice_file_that_is_a_symbolic_link() {
    let fixture = Fixture::new("notice-link");
    let registry = fixture.dir.0.join("registry/cargobay-codec-0.1.0");
    fs::remove_file(registry.join("NOTICE")).unwrap();
    std::os::unix::fs::symlink(fixture.root().join("LICENSE"), registry.join("NOTICE")).unwrap();
    let mut fake = fixture.fake(LINUX);
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                &format!(
                    "{} isn't a file; it may be a symbolic link, which `release build` never reads",
                    registry.join("NOTICE").display()
                )
            )
        )
    );
}

#[test]
fn refuses_metadata_that_is_not_json() {
    let fixture = Fixture::new("metadata-json");
    let mut fake = fixture.fake(LINUX);
    fake.printed
        .insert(METADATA, "warning: not JSON".to_owned());
    let error = build_error(&fixture, LINUX, &mut fake);
    assert!(
        matches!(
            error,
            Error::Json {
                command: METADATA,
                ..
            }
        ),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "couldn't read the output of `cargo metadata`"
    );
}

#[test]
fn refuses_metadata_without_the_agenticforge_package() {
    let fixture = Fixture::new("metadata-package");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(
        METADATA,
        r#"{"packages":[],"workspace_members":[],"resolve":{"nodes":[]}}"#.to_owned(),
    );
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "the output of `cargo metadata` names no `agenticforge` package in the workspace"
            )
        )
    );
}

#[test]
fn refuses_metadata_that_lacks_a_field() {
    let fixture = Fixture::new("metadata-field");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(METADATA, "{}".to_owned());
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "the output of `cargo metadata` has no `packages` of the type `release build` \
                 reads"
            )
        )
    );
}

#[test]
fn stops_when_the_version_cannot_be_read() {
    let fixture = Fixture::new("version-missing");
    fs::remove_file(fixture.root().join("Cargo.toml")).unwrap();
    let mut fake = fixture.fake(LINUX);
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "couldn't read the version from Cargo.toml: Cargo.toml doesn't exist"
            )
        )
    );
    assert_eq!(fake.calls, Vec::<String>::new());
}

#[test]
fn reads_the_binarys_path_from_the_builds_messages() {
    let messages = concat!(
        r#"{"reason":"compiler-artifact","executable":null}"#,
        "\n\n",
        r#"{"reason":"build-script-executed"}"#,
        "\n",
        r#"{"reason":"compiler-artifact","executable":"/t/agenticforge"}"#,
        "\n",
    );
    assert_eq!(
        binary(messages.as_bytes()),
        Ok(PathBuf::from("/t/agenticforge"))
    );
}

#[test]
fn refuses_build_messages_without_a_usable_binary() {
    assert_eq!(
        binary(br#"{"reason":"build-finished","success":true}"#),
        Err(Error::NoBinary)
    );
    assert_eq!(binary(b""), Err(Error::NoBinary));
    assert_eq!(
        binary(br#"{"reason":"compiler-artifact"}"#),
        Err(Error::BuildShape)
    );
    assert_eq!(
        binary(br#"{"reason":"compiler-artifact","executable":1}"#),
        Err(Error::BuildShape)
    );
    let error = binary(b"Compiling agenticforge").unwrap_err();
    assert!(
        matches!(error, Error::Json { command: BUILD, .. }),
        "{error:?}"
    );
}

#[test]
fn names_a_build_that_names_no_binary() {
    let fixture = Fixture::new("no-binary");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(BUILD, String::new());
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                "`cargo build --profile dist` named no `agenticforge` binary"
            )
        )
    );
}

#[test]
fn refuses_a_file_it_should_copy_that_is_missing() {
    let fixture = Fixture::new("readme-missing");
    fs::remove_file(fixture.root().join("README.md")).unwrap();
    let mut fake = fixture.fake(LINUX);
    let error = build_error(&fixture, LINUX, &mut fake);
    let readme = fixture.root().join("README.md");
    assert!(
        matches!(&error, Error::Io { action: "read", path, source }
            if *path == readme && source.kind() == io::ErrorKind::NotFound),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        format!("couldn't read {}", readme.display())
    );
    assert_eq!(fake.calls, fixture.calls(LINUX, BUILD));
}

#[test]
fn refuses_a_file_it_should_copy_that_is_a_folder() {
    let fixture = Fixture::new("license-folder");
    fs::remove_file(fixture.root().join("LICENSE")).unwrap();
    fs::create_dir(fixture.root().join("LICENSE")).unwrap();
    let mut fake = fixture.fake(LINUX);
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                &format!(
                    "{} isn't a file; it may be a symbolic link, which `release build` never reads",
                    fixture.root().join("LICENSE").display()
                )
            )
        )
    );
}

#[test]
fn stops_when_the_out_folder_is_a_file() {
    let fixture = Fixture::new("out-file");
    fixture.dir.write("dist", "a file");
    let error = build_error(&fixture, LINUX, &mut fixture.fake(LINUX));
    assert!(
        matches!(&error, Error::Io { action: "create", path, .. } if *path == fixture.out()),
        "{error:?}"
    );
}

#[test]
fn stops_when_a_staging_folder_cannot_be_replaced() {
    let fixture = Fixture::new("stage-file");
    fixture.dir.write(
        "repo/target/release-build/agenticforge-0.2.0-x86_64-unknown-linux-musl",
        "a file",
    );
    let error = build_error(&fixture, LINUX, &mut fixture.fake(LINUX));
    assert!(
        matches!(&error, Error::Io { action: "remove", path, .. } if *path == fixture.stage(LINUX)),
        "{error:?}"
    );
}

#[test]
fn stops_when_tar_writes_no_archive() {
    struct NoArchive(Fake);
    impl Programs for NoArchive {
        fn output(
            &mut self,
            name: &'static str,
            command: &mut Command,
            input: &[u8],
        ) -> Result<Vec<u8>, CommandError> {
            if name == TAR {
                return Ok(Vec::new());
            }
            self.0.output(name, command, input)
        }
    }
    let fixture = Fixture::new("no-archive");
    let error = build_error(&fixture, LINUX, &mut NoArchive(fixture.fake(LINUX)));
    let archive = fixture
        .out()
        .join("agenticforge-0.2.0-x86_64-unknown-linux-musl.tar.gz");
    assert!(
        matches!(&error, Error::Io { action: "read", path, .. } if *path == archive),
        "{error:?}"
    );
}

#[test]
fn says_why_a_zip_archive_could_not_be_written() {
    let error = Error::Zip(zip::Error::TooLarge);
    assert_eq!(
        repo::describe(&error),
        "couldn't write the ZIP archive: a ZIP archive without ZIP64 holds less than 4 GiB"
    );
}

#[test]
fn reports_metadata_that_is_not_json_with_the_readers_reason() {
    let fixture = Fixture::new("metadata-cause");
    let mut fake = fixture.fake(LINUX);
    fake.printed
        .insert(METADATA, "warning: not JSON".to_owned());
    let reason = json::parse(b"warning: not JSON").unwrap_err();
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                &format!(
                    "couldn't read the output of `cargo metadata`: {}",
                    repo::describe(&reason)
                )
            )
        )
    );
}

#[test]
fn reports_a_missing_file_with_the_systems_reason() {
    let fixture = Fixture::new("readme-cause");
    let readme = fixture.root().join("README.md");
    fs::remove_file(&readme).unwrap();
    let reason = fs::symlink_metadata(&readme).unwrap_err();
    let mut fake = fixture.fake(LINUX);
    assert_eq!(
        fixture.run(LINUX, &mut fake),
        (
            1,
            String::new(),
            failed(
                LINUX,
                &format!("couldn't read {}: {reason}", readme.display())
            )
        )
    );
}

#[test]
fn stops_when_the_built_binary_is_missing() {
    let fixture = Fixture::new("binary-missing");
    let mut fake = fixture.fake(LINUX);
    fake.printed.insert(BUILD, fixture.messages("missing"));
    let error = build_error(&fixture, LINUX, &mut fake);
    let binary = fixture.dir.0.join("build").join("missing");
    assert!(
        matches!(&error, Error::Io { action: "read", path, source }
            if *path == binary && source.kind() == io::ErrorKind::NotFound),
        "{error:?}"
    );
    assert_eq!(fake.calls, fixture.calls(LINUX, BUILD));
}

#[test]
fn stops_when_the_smoke_folder_cannot_be_replaced() {
    let fixture = Fixture::new("smoke-file");
    fixture.dir.write(
        "repo/target/release-build/smoke-x86_64-unknown-linux-musl",
        "a file",
    );
    let mut fake = fixture.fake(LINUX);
    let error = build_error(&fixture, LINUX, &mut fake);
    assert!(
        matches!(&error, Error::Io { action: "remove", path, .. } if *path == fixture.smoke(LINUX)),
        "{error:?}"
    );
    assert_eq!(fake.calls, fixture.calls(LINUX, BUILD));
}

#[test]
fn stops_when_the_zip_archive_cannot_be_written() {
    let fixture = Fixture::new("zip-folder");
    let archive = fixture
        .out()
        .join("agenticforge-0.2.0-x86_64-pc-windows-msvc.zip");
    fs::create_dir_all(&archive).unwrap();
    let error = build_error(&fixture, WINDOWS, &mut fixture.fake(WINDOWS));
    assert!(
        matches!(&error, Error::Io { action: "write", path, .. } if *path == archive),
        "{error:?}"
    );
}

#[test]
fn reads_a_command_line_in_either_order() {
    let parse = |args: &[&str]| parse_args(&mut args.iter().map(OsString::from));
    assert_eq!(
        parse(&["--target", "aarch64-pc-windows-msvc", "--out", "dist"]),
        Ok((Target("aarch64-pc-windows-msvc"), PathBuf::from("dist")))
    );
    assert_eq!(
        parse(&[
            "--out",
            "/tmp/dist",
            "--target",
            "aarch64-unknown-linux-musl"
        ]),
        Ok((
            Target("aarch64-unknown-linux-musl"),
            PathBuf::from("/tmp/dist")
        ))
    );
}

#[test]
fn accepts_each_of_the_six_targets_and_no_other() {
    for target in TARGETS {
        assert_eq!(Target::parse(target), Some(Target(target)));
    }
    for other in [
        "x86_64-unknown-linux-gnu",
        "wasm32-unknown-unknown",
        "",
        "X86_64-apple-darwin",
    ] {
        assert_eq!(Target::parse(other), None, "{other}");
    }
}

#[test]
fn rejects_a_command_line_it_cannot_use() {
    let parse = |args: &[&str]| parse_args(&mut args.iter().map(OsString::from)).unwrap_err();
    let cases: [(&[&str], &str); 8] = [
        (&[], "`--target <target>` is missing"),
        (
            &["--target", "x86_64-apple-darwin"],
            "`--out <dir>` is missing",
        ),
        (&["--out", "dist"], "`--target <target>` is missing"),
        (&["--target"], "`--target` needs a value"),
        (&["--out", "dist", "--out"], "`--out` is given twice"),
        (
            &[
                "--target",
                "x86_64-apple-darwin",
                "--target",
                "x86_64-apple-darwin",
            ],
            "`--target` is given twice",
        ),
        (&["--out", ""], "`--out` needs a folder"),
        (&["--release"], "unexpected argument `--release`"),
    ];
    for (args, problem) in cases {
        assert_eq!(parse(args), problem, "{args:?}");
    }
    assert_eq!(
        parse(&["--target", "x86_64-unknown-linux-gnu"]),
        "`x86_64-unknown-linux-gnu` isn't a release target; the targets are \
         x86_64-unknown-linux-musl, aarch64-unknown-linux-musl, x86_64-apple-darwin, \
         aarch64-apple-darwin, x86_64-pc-windows-msvc, and aarch64-pc-windows-msvc"
    );
}

#[test]
fn writes_the_usage_for_a_command_line_it_cannot_use() {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let args = ["--target", "x86_64-apple-darwin"].map(OsString::from);
    let code = run(args.into_iter(), &mut stdout, &mut stderr);
    assert_eq!(
        (code, stdout, String::from_utf8(stderr).unwrap()),
        (
            2,
            Vec::new(),
            "cargo xtask release build: `--out <dir>` is missing\n\
             usage: cargo xtask release build --target <target> --out <dir>\n"
                .to_owned()
        )
    );
}

#[test]
fn groups_the_digits_of_a_size_in_threes() {
    let cases = [
        (0, "0"),
        (999, "999"),
        (1_000, "1,000"),
        (65_535, "65,535"),
        (2_500_872, "2,500,872"),
        (u64::MAX, "18,446,744,073,709,551,615"),
    ];
    for (count, text) in cases {
        assert_eq!(grouped(count), text);
    }
}

#[test]
fn says_what_each_error_means() {
    let cases = [
        (
            Error::BuildShape,
            "the output of `cargo build --profile dist` has an `executable` that is neither a string nor null",
        ),
        (
            Error::NotUtf8(PathBuf::from("NOTICE")),
            "NOTICE isn't UTF-8 text",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
        assert!(std::error::Error::source(&error).is_none());
    }
}

#[cfg(unix)]
#[test]
fn gives_a_program_its_input_and_returns_its_output() {
    let mut command = Command::new("cat");
    assert_eq!(
        System.output("cat", &mut command, b"hello\n").unwrap(),
        b"hello\n"
    );
}

#[cfg(unix)]
#[test]
fn reports_a_program_that_fails_after_reading_its_input() {
    let mut command = Command::new("sh");
    command.args(["-c", "cat >/dev/null; echo broken >&2; exit 3"]);
    let error = System.output("sh", &mut command, b"input\n").unwrap_err();
    assert!(
        matches!(&error, CommandError::Failed { command: "sh", status, stderr }
            if status.code() == Some(3) && stderr == "broken"),
        "{error:?}"
    );
}

#[cfg(unix)]
#[test]
fn reports_input_that_a_program_exits_without_reading() {
    // More than a pipe holds, so the write still waits when `true` exits, and then fails.
    let input = vec![b'x'; 1 << 20];
    let error = System
        .output("true", &mut Command::new("true"), &input)
        .unwrap_err();
    assert!(
        matches!(&error, CommandError::Spawn { command: "true", source }
            if source.kind() == io::ErrorKind::BrokenPipe),
        "{error:?}"
    );
}

#[cfg(unix)]
#[test]
fn reports_a_program_with_input_that_cannot_start() {
    let mut command = Command::new("agenticforge-xtask-no-such-program");
    let error = System.output("none", &mut command, b"input\n").unwrap_err();
    assert!(
        matches!(&error, CommandError::Spawn { command: "none", source }
            if source.kind() == io::ErrorKind::NotFound),
        "{error:?}"
    );
}

/// Runs the runner's own `tar` on a staged folder, as a build of a Linux or macOS target does, and
/// lists the archive with it, so the command line is checked against GNU tar on Linux and bsdtar
/// on macOS in CI.
#[cfg(unix)]
#[test]
fn archives_the_staged_folder_with_the_runners_tar() {
    let dir = TempDir::new("release-build-tar");
    let name = "agenticforge-0.2.0-x86_64-unknown-linux-musl";
    for (file, text) in staged(("agenticforge", "a binary")) {
        dir.write(&format!("work/{name}/{file}"), text);
    }
    let archive = dir.0.join(format!("{name}.tar.gz"));
    let mut tar = Command::new("tar");
    tar.arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(dir.0.join("work"))
        .arg(name);
    System.output(TAR, &mut tar, &[]).unwrap();

    let mut list = Command::new("tar");
    list.arg("-tzf").arg(&archive);
    let listed = String::from_utf8(System.output(TAR, &mut list, &[]).unwrap()).unwrap();
    let mut listed: Vec<&str> = listed.lines().collect();
    listed.sort_unstable();
    assert_eq!(
        listed,
        [
            format!("{name}/"),
            format!("{name}/LICENSE"),
            format!("{name}/LICENSE-DOCTRINA"),
            format!("{name}/NOTICE"),
            format!("{name}/README.md"),
            format!("{name}/agenticforge"),
        ]
    );
}
