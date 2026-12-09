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

//! `cargo xtask new agent <name>` and `cargo xtask new mcp-server <name>`: write a module's folder
//! from the templates in `xtask/templates/`, then run `cargo xtask catalog`, which gives the module
//! the next number and compiles it into the library through `src/modules.rs`, as "Scaffolding" in
//! `docs/subsystems/modules.md` describes.
//!
//! The templates are compiled into `xtask`, with `{{name}}` standing for the module's name. The
//! library's tests compile each template's `mod.rs` too, so a template that stops building fails
//! there before anyone scaffolds from it.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::iter;
use std::path::Path;

use crate::catalog::{self, is_module_name, module_kinds};
use crate::repo::{self, list};

/// The exit code for a command line that `new` can't use.
const USAGE_ERROR: u8 = 2;

/// The command line that `new` takes.
const USAGE: &str = "usage: cargo xtask new <agent | mcp-server> <name>";

/// What the templates stand in for with the module's name.
const NAME: &str = "{{name}}";

/// The files of each kind of module, by the name `catalog/numbers.txt` gives the kind, each by
/// its path in the module's folder, with its template.
const TEMPLATES: [(&str, &[(&str, &str)]); 2] = [
    (
        "agent",
        &[
            (
                "CHANGELOG.md",
                include_str!("../templates/agent/CHANGELOG.md"),
            ),
            ("README.md", include_str!("../templates/agent/README.md")),
            ("agent.md", include_str!("../templates/agent/agent.md")),
            ("mod.rs", include_str!("../templates/agent/mod.rs")),
        ],
    ),
    (
        "mcp-server",
        &[
            (
                "CHANGELOG.md",
                include_str!("../templates/mcp-server/CHANGELOG.md"),
            ),
            (
                "README.md",
                include_str!("../templates/mcp-server/README.md"),
            ),
            ("mod.rs", include_str!("../templates/mcp-server/mod.rs")),
        ],
    ),
];

/// Writes the module that the command line `args` asks for, numbers it, and returns the exit
/// code: 0 when the module was written and numbered, 1 when either failed, and 2 for a command
/// line it can't use.
pub(crate) fn run(
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    run_in(repo::root(), args, stdout, stderr)
}

/// Runs `new` for the repository at `root`.
fn run_in(
    root: &Path,
    args: impl Iterator<Item = OsString>,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> u8 {
    // Ignoring a failed write is correct: with the stream gone, nothing is left to report it on.
    let Request {
        kind,
        files,
        folder,
        name,
    } = match parse_args(args) {
        Ok(parsed) => parsed,
        Err(problem) => {
            let _ = writeln!(stderr, "cargo xtask new: {problem}\n{USAGE}");
            return USAGE_ERROR;
        }
    };
    let module = format!("{folder}/{name}");
    let files = match write_module(root, files, &name, folder) {
        Ok(files) => files,
        Err(problem) => {
            let _ = writeln!(stderr, "cargo xtask new: {problem}");
            return 1;
        }
    };
    let _ = writeln!(stdout, "cargo xtask new: wrote {module}/: {files}");
    if catalog::run_in(root, iter::empty(), stdout, stderr) != 0 {
        let _ = writeln!(
            stderr,
            "cargo xtask new: {module}/ is written but has no number yet; fix the problem above, \
             then run `cargo xtask catalog`"
        );
        return 1;
    }
    let _ = writeln!(
        stdout,
        "cargo xtask new: next, give {name} its summary in {module}/mod.rs, say what it does in \
         its README.md{}, then run `cargo test --workspace`",
        if kind == "agent" {
            " and how it works in its agent.md"
        } else {
            ""
        }
    );
    0
}

/// What the command line asks for: a module of `kind` named `name`, in `folder`, written from
/// `files`.
struct Request {
    kind: &'static str,
    files: &'static [(&'static str, &'static str)],
    folder: &'static str,
    name: String,
}

/// Reads the command line: a kind of module, then a name.
fn parse_args(mut args: impl Iterator<Item = OsString>) -> Result<Request, String> {
    let (Some(kind), Some(name)) = (args.next(), args.next()) else {
        return Err("`new` needs a kind of module and a name".to_owned());
    };
    if let Some(extra) = args.next() {
        return Err(format!("unexpected argument `{}`", extra.display()));
    }
    let kind = kind.to_string_lossy();
    let template = TEMPLATES.iter().find(|(template, _)| *template == kind);
    let folder = module_kinds().find(|(known, _)| *known == kind);
    let (Some((kind, files)), Some((_, folder))) = (template, folder) else {
        return Err(format!(
            "unknown kind `{kind}`; a module is an `agent` or an `mcp-server`"
        ));
    };
    let name = name.to_string_lossy();
    if !is_module_name(&name) {
        return Err(format!(
            "`{name}` isn't a module name: 1 to 64 lowercase ASCII letters, digits, and hyphens, \
             with no hyphen at either end or next to another"
        ));
    }
    Ok(Request {
        kind,
        files,
        folder,
        name: name.into_owned(),
    })
}

/// Writes the module named `name` in `folder`, under `root`, from the templates `files`, and
/// returns the list of the files it wrote. It refuses a name that a module of either kind has,
/// and a folder of modules, or the `catalog` folder above it, that isn't a folder.
fn write_module(
    root: &Path,
    files: &[(&str, &str)],
    name: &str,
    folder: &str,
) -> Result<String, String> {
    let mut homes = vec!["catalog".to_owned()];
    homes.extend(module_kinds().map(|(_, home)| home.to_owned()));
    for home in &homes {
        match fs::symlink_metadata(root.join(home)) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => {
                return Err(format!(
                    "{home} isn't a folder; it may be a symbolic link, which `new` never follows"
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("couldn't look at {home}: {error}")),
        }
    }
    for (_, home) in module_kinds() {
        let path = format!("{home}/{name}");
        match fs::symlink_metadata(root.join(&path)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Ok(_) => {
                return Err(format!(
                    "{path} already exists; a module needs a name that no agent or MCP server has"
                ));
            }
            Err(error) => return Err(format!("couldn't look at {path}: {error}")),
        }
    }
    let module = format!("{folder}/{name}");
    let written = |path: &str, result: io::Result<()>| {
        result.map_err(|error| format!("couldn't write {path}: {error}"))
    };
    written(folder, fs::create_dir_all(root.join(folder)))?;
    // `create_dir`, not `create_dir_all`: it fails if the folder appeared since the check above.
    written(&module, fs::create_dir(root.join(&module)))?;
    for (file, template) in files {
        let path = format!("{module}/{file}");
        written(
            &path,
            fs::write(root.join(&path), template.replace(NAME, name)),
        )?;
    }
    let names: Vec<&str> = files.iter().map(|(file, _)| *file).collect();
    Ok(list(&names))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::TempDir;
    use crate::sync_doctrina::DOCTRINA;

    /// A repository root with a Doctrina copy of no rules or skills, which `cargo xtask catalog`
    /// can number, in a temporary folder of the test's own.
    fn fixture(test: &str) -> TempDir {
        let dir = TempDir::new(&format!("new-{test}"));
        dir.write(
            "catalog/doctrina/SOURCE",
            format!("{DOCTRINA} {}\n", "0".repeat(40)),
        );
        dir.write("catalog/doctrina/LICENSE", "MIT License\n");
        dir.write("catalog/doctrina/README.md", "# Doctrina\n");
        dir
    }

    fn run(root: &Path, args: &[&str]) -> (u8, String, String) {
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        let code = run_in(
            root,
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

    fn read(root: &Path, file: &str) -> String {
        fs::read_to_string(root.join(file)).unwrap()
    }

    #[test]
    fn new_writes_an_mcp_server_from_its_template_and_numbers_it() {
        let dir = fixture("mcp-server");
        let root = &dir.0;
        assert_eq!(
            run(root, &["mcp-server", "example"]),
            (
                0,
                "cargo xtask new: wrote catalog/mcp-servers/example/: CHANGELOG.md, README.md, \
                 and mod.rs\n\
                 cargo xtask catalog: new mcp-server example: number 1\n\
                 cargo xtask catalog: wrote catalog/numbers.txt, src/catalog/index.rs, and \
                 src/modules.rs; entries: 1, retired: 0, changes: 1\n\
                 cargo xtask new: next, give example its summary in \
                 catalog/mcp-servers/example/mod.rs, say what it does in its README.md, then run \
                 `cargo test --workspace`\n"
                    .to_owned(),
                String::new()
            )
        );
        for (file, template) in TEMPLATES[1].1 {
            let text = read(root, &format!("catalog/mcp-servers/example/{file}"));
            assert_eq!(text, template.replace("{{name}}", "example"), "{file}");
            assert!(!text.contains("{{"), "{file}");
        }
        assert!(read(root, "catalog/mcp-servers/example/mod.rs").contains("name: \"example\","));
        assert!(
            read(root, "catalog/numbers.txt").ends_with("\n1 mcp-server example\n"),
            "{}",
            read(root, "catalog/numbers.txt")
        );
        assert!(read(root, "src/modules.rs").contains(
            "\n#[path = \"../catalog/mcp-servers/example/mod.rs\"]\npub(crate) mod m1;\n\n\
             /// Every module, in the order of their numbers.\n\
             pub static MODULES: &[Module] = &[m1::MODULE];\n"
        ));
        // The index's only entry opens on the array's line, so its fields are indented once.
        assert!(
            read(root, "src/catalog/index.rs")
                .contains("\n    summary: crate::modules::m1::MODULE.summary,\n")
        );
    }

    #[test]
    fn new_writes_an_agent_with_instructions_whose_front_matter_names_it() {
        let dir = fixture("agent");
        let root = &dir.0;
        let (code, stdout, stderr) = run(root, &["agent", "reviewer"]);
        assert_eq!((code, stderr.as_str()), (0, ""));
        assert_eq!(
            stdout.lines().next(),
            Some(
                "cargo xtask new: wrote catalog/agents/reviewer/: CHANGELOG.md, README.md, \
                 agent.md, and mod.rs"
            )
        );
        assert!(stdout.ends_with(
            "cargo xtask new: next, give reviewer its summary in catalog/agents/reviewer/mod.rs, \
             say what it does in its README.md and how it works in its agent.md, then run \
             `cargo test --workspace`\n"
        ));
        assert!(
            read(root, "catalog/agents/reviewer/agent.md")
                .starts_with("---\nname: \"reviewer\"\ndescription: \"Say what the reviewer agent")
        );
        assert!(read(root, "catalog/numbers.txt").ends_with("\n1 agent reviewer\n"));
    }

    #[test]
    fn new_gives_each_module_the_next_number() {
        let dir = fixture("numbers");
        let root = &dir.0;
        assert_eq!(run(root, &["mcp-server", "zeta"]).0, 0);
        assert_eq!(run(root, &["agent", "alpha"]).0, 0);
        assert_eq!(
            read(root, "catalog/numbers.txt"),
            "# Written by `cargo xtask catalog`. Never edit by hand.\n\
             1 mcp-server zeta\n\
             2 agent alpha\n"
        );
        assert!(read(root, "src/modules.rs").contains(
            "pub(crate) mod m1;\n\n#[path = \"../catalog/agents/alpha/mod.rs\"]\n\
             pub(crate) mod m2;\n\n/// Every module, in the order of their numbers.\n\
             pub static MODULES: &[Module] = &[m1::MODULE, m2::MODULE];\n"
        ));
    }

    #[test]
    fn new_refuses_a_name_that_a_module_of_either_kind_has() {
        let dir = fixture("taken");
        let root = &dir.0;
        assert_eq!(run(root, &["mcp-server", "example"]).0, 0);
        let numbers = read(root, "catalog/numbers.txt");
        for kind in ["agent", "mcp-server"] {
            assert_eq!(
                run(root, &[kind, "example"]),
                (
                    1,
                    String::new(),
                    "cargo xtask new: catalog/mcp-servers/example already exists; a module needs \
                     a name that no agent or MCP server has\n"
                        .to_owned()
                ),
                "{kind}"
            );
        }
        assert!(!root.join("catalog/agents").exists());
        assert_eq!(read(root, "catalog/numbers.txt"), numbers);
    }

    #[test]
    fn new_rejects_a_command_line_it_cannot_use() {
        let too_long = "a".repeat(65);
        let cases: [(&[&str], String); 8] = [
            (&[], "`new` needs a kind of module and a name".to_owned()),
            (
                &["agent"],
                "`new` needs a kind of module and a name".to_owned(),
            ),
            (
                &["agent", "reviewer", "extra"],
                "unexpected argument `extra`".to_owned(),
            ),
            (
                &["agents", "reviewer"],
                "unknown kind `agents`; a module is an `agent` or an `mcp-server`".to_owned(),
            ),
            (
                &["rule", "reviewer"],
                "unknown kind `rule`; a module is an `agent` or an `mcp-server`".to_owned(),
            ),
            (&["agent", "Reviewer"], bad_name("Reviewer")),
            (&["mcp-server", "a--b"], bad_name("a--b")),
            (&["mcp-server", &too_long], bad_name(&too_long)),
        ];
        let dir = fixture("usage");
        for (args, problem) in cases {
            assert_eq!(
                run(&dir.0, args),
                (
                    2,
                    String::new(),
                    format!("cargo xtask new: {problem}\n{USAGE}\n")
                ),
                "{args:?}"
            );
        }
        assert!(!dir.0.join("catalog/agents").exists());
        assert!(!dir.0.join("catalog/mcp-servers").exists());
    }

    fn bad_name(name: &str) -> String {
        format!(
            "`{name}` isn't a module name: 1 to 64 lowercase ASCII letters, digits, and hyphens, \
             with no hyphen at either end or next to another"
        )
    }

    #[test]
    fn new_keeps_the_module_and_says_what_to_do_when_the_catalog_fails() {
        let dir = TempDir::new("new-no-copy");
        let (code, stdout, stderr) = run(&dir.0, &["mcp-server", "example"]);
        assert_eq!(
            (code, stdout.as_str(), stderr.as_str()),
            (
                1,
                "cargo xtask new: wrote catalog/mcp-servers/example/: CHANGELOG.md, README.md, \
                 and mod.rs\n",
                "cargo xtask catalog: the catalog has no catalog/doctrina/SOURCE; run `cargo \
                 xtask sync-doctrina` to copy Doctrina\n\
                 cargo xtask new: catalog/mcp-servers/example/ is written but has no number yet; \
                 fix the problem above, then run `cargo xtask catalog`\n"
            )
        );
        assert!(dir.0.join("catalog/mcp-servers/example/mod.rs").exists());
    }

    #[cfg(unix)]
    #[test]
    fn new_refuses_a_folder_of_modules_that_is_a_symbolic_link() {
        let dir = fixture("link");
        let outside = dir.0.join("outside");
        fs::create_dir(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, dir.0.join("catalog/mcp-servers")).unwrap();
        assert_eq!(
            run(&dir.0, &["mcp-server", "example"]),
            (
                1,
                String::new(),
                "cargo xtask new: catalog/mcp-servers isn't a folder; it may be a symbolic link, \
                 which `new` never follows\n"
                    .to_owned()
            )
        );
        assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn new_says_which_folder_it_cannot_look_at_or_write_in() {
        use std::os::unix::fs::PermissionsExt;
        let set_mode = |dir: &TempDir, path: &str, mode: u32| {
            fs::set_permissions(dir.0.join(path), fs::Permissions::from_mode(mode)).unwrap();
        };
        let denied = "Permission denied (os error 13)";
        for (test, folder, mode, problem) in [
            // A folder it can't search hides whether what is in it exists.
            (
                "unsearchable-catalog",
                "catalog",
                0o000,
                format!("couldn't look at catalog/agents: {denied}"),
            ),
            (
                "unsearchable-agents",
                "catalog/agents",
                0o000,
                format!("couldn't look at catalog/agents/example: {denied}"),
            ),
            (
                "read-only-servers",
                "catalog/mcp-servers",
                0o555,
                format!("couldn't write catalog/mcp-servers/example: {denied}"),
            ),
        ] {
            let dir = fixture(test);
            fs::create_dir_all(dir.0.join("catalog/agents")).unwrap();
            fs::create_dir_all(dir.0.join("catalog/mcp-servers")).unwrap();
            set_mode(&dir, folder, mode);
            let result = run(&dir.0, &["mcp-server", "example"]);
            set_mode(&dir, folder, 0o755);
            assert_eq!(
                result,
                (1, String::new(), format!("cargo xtask new: {problem}\n")),
                "{folder}"
            );
            assert!(
                !dir.0.join("catalog/mcp-servers/example").exists(),
                "{folder}"
            );
        }
    }

    #[test]
    fn new_has_a_template_for_each_kind_of_module() {
        let kinds: Vec<String> = module_kinds().map(|(kind, _)| kind).collect();
        let templates: Vec<&str> = TEMPLATES.iter().map(|(kind, _)| *kind).collect();
        assert_eq!(kinds, templates);
    }
}
