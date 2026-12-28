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
//! The `security-reviewer` agent, whose instructions are in `agent.md` beside this file, and its
//! `secret-scan` tool, which `agenticforge mcp security-reviewer` serves
//! (`docs/subsystems/mcp.md`, "The `security-reviewer` server").
//!
//! The agent only reads: it has no ability, and [`MODULE`] lists only the clients that can hold
//! it to that ("Rendering an agent" in `docs/subsystems/clients.md`).
//!
//! `secret-scan` looks for credentials in the files of the project it serves, by the forms in
//! [`credentials`], and [`scan`] decides which files those are. Its answer gives where each
//! credential is and what kind it is, but never the credential, so the secret doesn't spread to
//! the agent's context, its transcript, or its report. Every name in the answer goes through
//! [`shown`], because the names in a project are as untrusted as its files.

mod credentials;
mod scan;

use std::fmt::Write as _;
use std::path::{Component, Path};

use scan::{Limits, Names, ROOT, Reason, Report};

use crate::catalog::{Agent, Client, Module, ModuleKind};
use crate::formats::json::Value;
use crate::install::{Item, Project};
use crate::mcp::{Args, Tool, ToolError};

/// The module's description, which `src/modules.rs` lists.
pub(crate) const MODULE: Module = Module {
    name: "security-reviewer",
    version: "0.1.0",
    summary: "Reviews code for security vulnerabilities and finds credentials in files",
    kind: ModuleKind::Agent(Agent {
        clients: &[
            Client::ClaudeCode,
            Client::Cursor,
            Client::Antigravity,
            Client::Copilot,
        ],
        abilities: &[],
    }),
    tools: TOOLS,
};

/// The tools the agent's server serves, in the order `tools/list` gives them.
const TOOLS: &[Tool] = &[Tool {
    name: "secret-scan",
    description: "Finds credentials in the project's files by their known prefixes and forms: \
                  private keys, and the keys and tokens of Anthropic, AWS, crates.io, GitHub, \
                  GitLab, npm, OpenAI, PyPI, Slack, and Stripe. Gives the file, the line, and \
                  the kind of each one, with [REDACTED] in place of the secret, then what it \
                  didn't search. It can't find a password or any other secret without a known \
                  form, and it doesn't search the Git history.",
    input_schema: r#"{"type": "object", "properties": {"path": {"type": "string", "description": "Search only this file or folder, relative to the project's root, such as \"src\" or \".env\". Without it, the search covers the whole project except the folders named .git, .venv, node_modules, and target"}}}"#,
    call: |context, args| secret_scan(&Project::new(context.root()), args, &LIMITS),
}];

/// The most that one call of `secret-scan` looks at.
const LIMITS: Limits = Limits {
    entries: 100_000,
    file: 16 * 1024 * 1024,
    total: 512 * 1024 * 1024,
};

/// How many characters of a path or another name the tool shows. A longer one is cut, so that
/// names made to fill the agent's context can't.
const MAX_NAME_CHARS: usize = 300;

/// `secret-scan`: the credentials in the files of `project`, or in the file or folder at the
/// `path` asked for.
fn secret_scan(project: &Project, args: &Args, limits: &Limits) -> Result<String, ToolError> {
    if let Some(name) = args.names().find(|name| *name != "path") {
        return Err(ToolError::new(format!(
            r#"secret-scan has no argument {}; it takes only "path""#,
            quoted(name)
        )));
    }
    let path = match args.get("path").map(Value::as_str) {
        None => ROOT,
        Some(Some(path)) => path,
        Some(None) => return Err(ToolError::new(r#""path" must be a string"#)),
    };
    let (path, item) = find(project, path)?;
    Ok(answer(&scan::scan(&path, item, limits), limits))
}

/// What is at `path` in `project`, and its path from the root as [`scan`](scan::scan) writes it.
///
/// Each name of the path is looked for in the listing of the folder before it, so no path leads
/// out of the project or through a symbolic link.
fn find(project: &Project, path: &str) -> Result<(String, Item), ToolError> {
    let mut at = ROOT.to_owned();
    let mut item = Item::Folder(project.folder());
    for part in Path::new(path).components() {
        let name = match part {
            Component::Normal(name) => name,
            Component::CurDir => continue,
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ToolError::new(format!(
                    "\"path\" has to lead from the project's root to a file or a folder in it, \
                     such as \"src/config.rs\", which {} doesn't",
                    quoted(path)
                )));
            }
        };
        let folder = match item {
            Item::Folder(folder) => folder,
            Item::SymbolicLink => {
                return Err(ToolError::new(format!(
                    "{} is a symbolic link, which secret-scan doesn't follow",
                    quoted(&at)
                )));
            }
            Item::File(_) | Item::Other => {
                return Err(ToolError::new(format!("{} isn't a folder", quoted(&at))));
            }
        };
        at = scan::join(&at, name);
        item = match folder.child(name) {
            Ok(Some(item)) => item,
            Ok(None) => {
                return Err(ToolError::new(format!(
                    "found no {} under the project root {}",
                    quoted(&at),
                    quoted(&project.root().display().to_string())
                )));
            }
            Err(error) => {
                return Err(ToolError::new(format!(
                    "couldn't look for {}: {error}",
                    quoted(&at)
                )));
            }
        };
    }
    Ok((at, item))
}

/// What the tool gives for `report`: how much was searched, each credential on a line of its own,
/// and what wasn't searched.
fn answer(report: &Report, limits: &Limits) -> String {
    let searched = counted(report.searched, "file", "files");
    let mut text = if report.searched == 0 {
        // Not "found no credential", which an agent could take for a clean result.
        "Searched no file.\n".to_owned()
    } else if report.credentials == 0 {
        format!("Searched {searched}. Found no credential of a known form.\n")
    } else {
        format!(
            "Searched {searched}. Found {} in {}:\n\n",
            counted(
                report.credentials,
                "possible credential",
                "possible credentials"
            ),
            counted(report.files, "file", "files"),
        )
    };
    for file in &report.found {
        let path = shown(&file.path);
        for (line, credential) in &file.credentials {
            // Writing to a `String` can't fail.
            let _ = writeln!(text, "{path}:{line}: {credential}");
        }
        if file.more > 0 {
            let _ = writeln!(text, "{path}: … and {} more", file.more);
        }
    }
    if report.files > report.found.len() {
        let more = report.files - report.found.len();
        let _ = writeln!(text, "… and {}", counted(more, "more file", "more files"));
    }
    if !report.left_out.is_empty() {
        text.push_str("\nNot searched:\n\n");
    }
    for (reason, names) in &report.left_out {
        let count = names.first.len() + names.more;
        let _ = writeln!(
            text,
            "- {}: {}",
            described(*reason, count, limits),
            listed(names)
        );
    }
    if !report.unfinished.first.is_empty() {
        let _ = writeln!(
            text,
            "\nThe search stopped early, as each one does once it has looked at {} files and \
             folders or searched {} bytes. To search the rest, give each of these folders as \
             \"path\", and if that search stops early too, the files in it: {}",
            limits.entries,
            limits.total,
            listed(&report.unfinished)
        );
    }
    text
}

/// What `count` files or folders that weren't searched for `reason` are.
fn described(reason: Reason, count: usize, limits: &Limits) -> String {
    match reason {
        Reason::ToolFolder => counted(
            count,
            "folder that another tool fills",
            "folders that other tools fill",
        ),
        Reason::SymbolicLink => counted(count, "symbolic link", "symbolic links"),
        Reason::Binary => counted(count, "binary file", "binary files"),
        Reason::TooLong => format!(
            "{} of more than {} bytes",
            counted(count, "file", "files"),
            limits.file
        ),
        Reason::TooManyEntries => format!(
            "{} with more than {} entries",
            counted(count, "folder", "folders"),
            limits.entries
        ),
        Reason::Other => counted(
            count,
            "entry that is neither a file nor a folder",
            "entries that are neither files nor folders",
        ),
        Reason::Unreadable(kind) => format!(
            "{} that couldn't be read ({kind})",
            counted(count, "file or folder", "files or folders")
        ),
    }
}

/// `count` and what it counts: `one` of it, or `many`.
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The names in `names`, on one line.
fn listed(names: &Names) -> String {
    let mut text = names
        .first
        .iter()
        .map(|path| shown(path))
        .collect::<Vec<_>>()
        .join(", ");
    if names.more > 0 {
        // Writing to a `String` can't fail.
        let _ = write!(text, ", and {} more", names.more);
    }
    text
}

/// `name` as [`shown`] gives it, in quotes.
fn quoted(name: &str) -> String {
    format!("\"{}\"", shown(name))
}

/// `name`, a path or anything else that the tool didn't write itself, as the tool shows it:
/// without the secret of a credential in it, on one line, and cut after [`MAX_NAME_CHARS`]
/// characters.
fn shown(name: &str) -> String {
    let masked = credentials::mask(name);
    let mut text = String::new();
    for (index, character) in masked.chars().enumerate() {
        if index == MAX_NAME_CHARS {
            text.push('…');
            break;
        }
        if misleads(character) {
            text.extend(character.escape_unicode());
        } else {
            text.push(character);
        }
    }
    text
}

/// Whether `character` could make a name in a line look like something else: a control character,
/// such as a line break, another separator of lines, or one that changes the direction of the
/// text after it.
fn misleads(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
        )
}

#[cfg(test)]
mod tests {
    use super::credentials::samples::{BASE62, github, private_key, random};
    use super::*;
    use crate::formats::json;
    use crate::mcp::Context;
    use crate::temp_project::TempProject;
    use crate::test_rng::TestRng;

    /// The arguments in `json`, an object.
    fn args(json: &str) -> Args {
        match json::parse(json.as_bytes()).unwrap() {
            Value::Object(members) => Args::from(members),
            other => panic!("not an object: {other:?}"),
        }
    }

    /// Calls `secret-scan` on the project at `root`, as `agenticforge mcp security-reviewer
    /// --root <root>` does.
    fn call_at(root: &Path, json: &str) -> Result<String, ToolError> {
        (MODULE.tools[0].call)(&Context::new(root), &args(json))
    }

    /// Calls `secret-scan` on `project`.
    fn call(project: &TempProject, json: &str) -> Result<String, ToolError> {
        call_at(project.root(), json)
    }

    /// Calls `secret-scan` on all of `project` within `limits`.
    fn call_within(project: &TempProject, limits: &Limits) -> String {
        secret_scan(&Project::new(project.root()), &Args::default(), limits).unwrap()
    }

    /// Calls `secret-scan` on the file or folder at `path` in `project`.
    fn call_on(project: &TempProject, path: &str) -> Result<String, ToolError> {
        let members = vec![("path".to_owned(), Value::String(path.to_owned()))];
        secret_scan(&Project::new(project.root()), &Args::from(members), &LIMITS)
    }

    fn error(message: &str) -> Result<String, ToolError> {
        Err(ToolError::new(message))
    }

    #[test]
    fn serves_secret_scan() {
        let server = MODULE.server().unwrap();
        assert_eq!(
            (server.name, server.version),
            ("security-reviewer", "0.1.0")
        );
        let names: Vec<&str> = server.tools.iter().map(|tool| tool.name).collect();
        assert_eq!(names, ["secret-scan"]);
        assert_eq!(server.check(), Ok(()));
        // What the agent reads about the folders left out is what the scan does.
        for folder in scan::TOOL_FOLDERS {
            assert!(server.tools[0].input_schema.contains(folder), "{folder}");
        }
    }

    #[test]
    fn may_only_read_in_each_of_its_clients() {
        let ModuleKind::Agent(agent) = MODULE.kind else {
            panic!("not an agent");
        };
        assert_eq!(agent.abilities, []);
        assert_eq!(
            agent.clients,
            [
                Client::ClaudeCode,
                Client::Cursor,
                Client::Antigravity,
                Client::Copilot
            ]
        );
    }

    #[test]
    fn secret_scan_gives_each_credential_masked() {
        let project = TempProject::new();
        let id = random(1, "ABCDEFGHJKLMNPQRSTUVWXYZ234567", 16);
        let secret = random(2, BASE62, 40);
        project.write(
            ".env",
            &format!("AWS_ACCESS_KEY_ID=AKIA{id}\nAWS_SECRET_ACCESS_KEY={secret}\n"),
        );
        project.write(
            "deploy/key.pem",
            &private_key(3, "OPENSSH PRIVATE KEY", "\n"),
        );
        project.write("src/main.rs", "fn main() {}\n");
        assert_eq!(
            call(&project, "{}"),
            Ok(
                "Searched 3 files. Found 3 possible credentials in 2 files:\n\n\
                .env:1: AWS access key ID, AKIA[REDACTED]\n\
                .env:2: AWS secret access key, [REDACTED]\n\
                deploy/key.pem:1: private key, -----BEGIN OPENSSH PRIVATE KEY-----[REDACTED]\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn secret_scan_reports_a_clean_project() {
        let project = TempProject::new();
        assert_eq!(call(&project, "{}"), Ok("Searched no file.\n".to_owned()));
        project.write(
            "README.md",
            "Set `GITHUB_TOKEN` to a token that starts with `ghp_`.\n",
        );
        assert_eq!(
            call(&project, "{}"),
            Ok("Searched 1 file. Found no credential of a known form.\n".to_owned())
        );
    }

    #[test]
    fn secret_scan_finds_nothing_in_this_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for folder in ["catalog", "docs", "src", "tests", "xtask"] {
            let project = Project::new(root);
            let (path, item) = find(&project, folder).unwrap();
            let report = scan::scan(&path, item, &LIMITS);
            assert!(report.searched > 0, "{folder}");
            assert_eq!(report.found, [], "{folder}");
        }
    }

    #[test]
    fn secret_scan_says_what_it_did_not_search() {
        let project = TempProject::new();
        project.write(".git/config", "");
        project.write("node_modules/a.js", "");
        project.write("a.png", "\0");
        project.write("b.txt", &" ".repeat(101));
        project.write("c.txt", "\n");
        project.link_file("link.txt", &project.path("c.txt"));
        let limits = Limits {
            file: 100,
            ..LIMITS
        };
        assert_eq!(
            call_within(&project, &limits),
            "Searched 1 file. Found no credential of a known form.\n\n\
             Not searched:\n\n\
             - 2 folders that other tools fill: .git, node_modules\n\
             - 1 symbolic link: link.txt\n\
             - 1 binary file: a.png\n\
             - 1 file of more than 100 bytes: b.txt\n"
        );
    }

    #[test]
    fn secret_scan_says_when_it_stopped_early() {
        let project = TempProject::new();
        project.write("a/one.txt", &github(1));
        project.write("b/two.txt", &github(2));
        let limits = Limits {
            total: 10,
            ..LIMITS
        };
        assert_eq!(
            call_within(&project, &limits),
            "Searched 1 file. Found 1 possible credential in 1 file:\n\n\
             a/one.txt:1: GitHub token, ghp_[REDACTED]\n\n\
             The search stopped early, as each one does once it has looked at 100000 files and \
             folders or searched 10 bytes. To search the rest, give each of these folders as \
             \"path\", and if that search stops early too, the files in it: b\n"
        );
    }

    #[test]
    fn secret_scan_searches_a_file_of_a_folder_that_has_too_much_for_one_search() {
        let project = TempProject::new();
        project.write("one.txt", &github(1));
        project.write("two.txt", &github(2));
        let limits = Limits {
            total: 10,
            ..LIMITS
        };
        // Asking for the folder again would stop at the same file.
        assert_eq!(
            call_within(&project, &limits),
            "Searched 1 file. Found 1 possible credential in 1 file:\n\n\
             one.txt:1: GitHub token, ghp_[REDACTED]\n\n\
             The search stopped early, as each one does once it has looked at 100000 files and \
             folders or searched 10 bytes. To search the rest, give each of these folders as \
             \"path\", and if that search stops early too, the files in it: .\n"
        );
        let args = Args::from(vec![(
            "path".to_owned(),
            Value::String("two.txt".to_owned()),
        )]);
        assert_eq!(
            secret_scan(&Project::new(project.root()), &args, &limits),
            Ok(
                "Searched 1 file. Found 1 possible credential in 1 file:\n\n\
                 two.txt:1: GitHub token, ghp_[REDACTED]\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn secret_scan_counts_what_it_does_not_list() {
        let project = TempProject::new();
        let many: Vec<_> = (0..12).map(github).collect();
        project.write("00.txt", &many.join("\n"));
        for index in 1..22 {
            project.write(&format!("{index:02}.txt"), &github(index));
        }
        for index in 0..11 {
            project.write(&format!("{index:02}.bin"), "\0");
        }
        let text = call(&project, "{}").unwrap();
        let line =
            |file: u64, line| format!("{file:02}.txt:{line}: GitHub token, ghp_[REDACTED]\n");
        let mut expected =
            "Searched 22 files. Found 33 possible credentials in 22 files:\n\n".to_owned();
        expected.extend((1..=10).map(|number| line(0, number)));
        expected.push_str("00.txt: … and 2 more\n");
        expected.extend((1..20).map(|file| line(file, 1)));
        expected.push_str(
            "… and 2 more files\n\nNot searched:\n\n\
             - 11 binary files: 00.bin, 01.bin, 02.bin, 03.bin, 04.bin, 05.bin, 06.bin, 07.bin, \
             08.bin, 09.bin, and 1 more\n",
        );
        assert_eq!(text, expected);
    }

    #[test]
    fn described_names_each_reason_for_one_and_for_more() {
        let limits = Limits {
            entries: 7,
            file: 8,
            total: 9,
        };
        let reasons = [
            (
                Reason::ToolFolder,
                "1 folder that another tool fills",
                "2 folders that other tools fill",
            ),
            (Reason::SymbolicLink, "1 symbolic link", "2 symbolic links"),
            (Reason::Binary, "1 binary file", "2 binary files"),
            (
                Reason::TooLong,
                "1 file of more than 8 bytes",
                "2 files of more than 8 bytes",
            ),
            (
                Reason::TooManyEntries,
                "1 folder with more than 7 entries",
                "2 folders with more than 7 entries",
            ),
            (
                Reason::Other,
                "1 entry that is neither a file nor a folder",
                "2 entries that are neither files nor folders",
            ),
            (
                Reason::Unreadable(std::io::ErrorKind::PermissionDenied),
                "1 file or folder that couldn't be read (permission denied)",
                "2 files or folders that couldn't be read (permission denied)",
            ),
        ];
        for (reason, one, more) in reasons {
            assert_eq!(described(reason, 1, &limits), one);
            assert_eq!(described(reason, 2, &limits), more);
        }
    }

    #[test]
    fn secret_scan_searches_only_the_path_asked_for() {
        let project = TempProject::new();
        project.write("one.txt", &github(1));
        project.write("src/two words.txt", &github(2));
        project.write("src/web/three.txt", &github(3));
        let all = Ok(
            "Searched 3 files. Found 3 possible credentials in 3 files:\n\n\
             one.txt:1: GitHub token, ghp_[REDACTED]\n\
             src/two words.txt:1: GitHub token, ghp_[REDACTED]\n\
             src/web/three.txt:1: GitHub token, ghp_[REDACTED]\n"
                .to_owned(),
        );
        for path in ["", ".", "./", "./."] {
            assert_eq!(call_on(&project, path), all, "{path:?}");
        }
        let folder = Ok(
            "Searched 2 files. Found 2 possible credentials in 2 files:\n\n\
             src/two words.txt:1: GitHub token, ghp_[REDACTED]\n\
             src/web/three.txt:1: GitHub token, ghp_[REDACTED]\n"
                .to_owned(),
        );
        for path in ["src", "src/", "./src", "src//.//"] {
            assert_eq!(call_on(&project, path), folder, "{path:?}");
        }
        let file = Ok(
            "Searched 1 file. Found 1 possible credential in 1 file:\n\n\
             src/two words.txt:1: GitHub token, ghp_[REDACTED]\n"
                .to_owned(),
        );
        assert_eq!(call_on(&project, "src/two words.txt"), file);
        assert_eq!(call(&project, r#"{"path": "src/two words.txt"}"#), file);
    }

    #[test]
    fn secret_scan_refuses_a_path_that_leads_out_of_the_project() {
        let project = TempProject::new();
        project.write("src/main.rs", "");
        let absolute = project.path("src").display().to_string();
        for path in ["..", "src/../src", "./..", "/", "/etc/passwd", &absolute] {
            assert_eq!(
                call_on(&project, path),
                error(&format!(
                    "\"path\" has to lead from the project's root to a file or a folder in it, \
                     such as \"src/config.rs\", which \"{path}\" doesn't"
                )),
                "{path}"
            );
        }
    }

    #[test]
    fn secret_scan_refuses_a_path_with_nothing_there() {
        let project = TempProject::new();
        project.write("src/main.rs", "");
        let root = project.root().display();
        for (path, missing) in [
            ("missing", "missing"),
            ("SRC", "SRC"),
            ("src/lib.rs", "src/lib.rs"),
            ("src/web/a.js", "src/web"),
            ("a\nb", "a\\u{a}b"),
        ] {
            assert_eq!(
                call_on(&project, path),
                error(&format!(
                    "found no \"{missing}\" under the project root \"{root}\""
                )),
                "{path}"
            );
        }
        let token = github(1);
        assert_eq!(
            call_on(&project, &token),
            error(&format!(
                "found no \"ghp_[REDACTED]\" under the project root \"{root}\""
            ))
        );
    }

    #[test]
    fn secret_scan_refuses_a_path_through_a_file_or_a_symbolic_link() {
        let outside = TempProject::new();
        outside.write("secret.txt", &github(1));
        let project = TempProject::new();
        project.write("src/main.rs", "");
        project.link_folder("link", outside.root());
        assert_eq!(
            call_on(&project, "src/main.rs/a"),
            error("\"src/main.rs\" isn't a folder")
        );
        assert_eq!(
            call_on(&project, "link/secret.txt"),
            error("\"link\" is a symbolic link, which secret-scan doesn't follow")
        );
        assert_eq!(
            call_on(&project, "link"),
            Ok("Searched no file.\n\nNot searched:\n\n- 1 symbolic link: link\n".to_owned())
        );
    }

    #[cfg(unix)]
    #[test]
    fn secret_scan_reports_a_path_it_cannot_look_for() {
        let project = TempProject::new();
        project.write("locked/a.txt", "");
        project.set_mode("locked", 0o000);
        let answer = call_on(&project, "locked/a.txt");
        project.set_mode("locked", 0o755);
        assert_eq!(
            answer,
            error("couldn't look for \"locked/a.txt\": Permission denied (os error 13)")
        );
    }

    #[test]
    fn secret_scan_checks_its_arguments() {
        let project = TempProject::new();
        for (json, message) in [
            (
                r#"{"path": ".", "paths": []}"#,
                r#"secret-scan has no argument "paths"; it takes only "path""#,
            ),
            (r#"{"path": 1}"#, r#""path" must be a string"#),
            (r#"{"path": null}"#, r#""path" must be a string"#),
        ] {
            assert_eq!(call(&project, json), error(message), "{json}");
        }
        let token = github(1);
        assert_eq!(
            call(&project, &format!(r#"{{"{token}": 1}}"#)),
            error(r#"secret-scan has no argument "ghp_[REDACTED]"; it takes only "path""#)
        );
    }

    #[test]
    fn secret_scan_reports_a_root_it_cannot_read() {
        let project = TempProject::new();
        assert_eq!(
            call_at(&project.path("missing"), "{}"),
            Ok("Searched no file.\n\nNot searched:\n\n\
                - 1 file or folder that couldn't be read (entity not found): .\n"
                .to_owned())
        );
    }

    #[test]
    fn shown_keeps_an_ordinary_name_as_it_is() {
        for path in [
            "src/main.rs",
            "it's \"quoted\".txt",
            "back\\slash",
            "[id].tsx",
            "résumé.md",
            "re\u{301}sume\u{301}.md",
            "日本語.txt",
        ] {
            assert_eq!(shown(path), path);
        }
    }

    #[test]
    fn shown_leaves_no_secret_and_no_misleading_character_in_a_name() {
        assert_eq!(shown(&format!("keys/{}", github(1))), "keys/ghp_[REDACTED]");
        assert_eq!(
            shown("a\nb\r\t\u{1b}[31m\u{7f}\u{85}\u{200f}\u{2028}\u{202e}txt.exe\u{2066}"),
            "a\\u{a}b\\u{d}\\u{9}\\u{1b}[31m\\u{7f}\\u{85}\\u{200f}\\u{2028}\\u{202e}txt.exe\
             \\u{2066}"
        );
    }

    #[test]
    fn shown_cuts_a_long_path_after_masking_it() {
        let longest = "é".repeat(MAX_NAME_CHARS);
        assert_eq!(shown(&longest), longest);
        assert_eq!(shown(&format!("{longest}é")), format!("{longest}…"));
        // Cut first, the start of a token would be too short to be told from a name.
        let path = format!("{}/{}", "a".repeat(MAX_NAME_CHARS - 20), github(1));
        assert_eq!(
            shown(&path),
            format!("{}/ghp_[REDACTED]", "a".repeat(MAX_NAME_CHARS - 20))
        );
    }

    #[cfg(unix)]
    #[test]
    fn secret_scan_gives_a_name_with_a_line_break_on_one_line() {
        let project = TempProject::new();
        project.write("a\nSearched 9 files.", &github(1));
        project.write("b\n", "\0");
        assert_eq!(
            call(&project, "{}"),
            Ok(
                "Searched 1 file. Found 1 possible credential in 1 file:\n\n\
                a\\u{a}Searched 9 files.:1: GitHub token, ghp_[REDACTED]\n\n\
                Not searched:\n\n- 1 binary file: b\\u{a}\n"
                    .to_owned()
            )
        );
    }

    #[test]
    fn secret_scan_never_gives_any_part_of_a_secret() {
        for seed in 0..64 {
            let mut rng = TestRng::new(seed);
            let project = TempProject::new();
            let (mut secrets, mut credentials, mut files) = (Vec::new(), 0, 0);
            for index in 0..rng.below(6) {
                // A name with a credential of its own, in some of the files.
                let name = rng.next_u64();
                let path = match rng.below(3) {
                    0 => format!("{index}.txt"),
                    1 => format!("folder {index}/{index}.txt"),
                    _ => format!("{index}-{}", github(name)),
                };
                secrets.push(github(name));
                let mut text = String::new();
                let count = rng.below(4);
                for _ in 0..count {
                    let next = rng.next_u64();
                    let secret = match rng.below(3) {
                        0 => github(next),
                        1 => private_key(next, "RSA PRIVATE KEY", "\n"),
                        _ => {
                            let secret = random(next, BASE62, 40);
                            text.push_str("secret_access_key=");
                            secret
                        }
                    };
                    text.push_str(&secret);
                    text.push_str(rng.pick(&["\n", " ", "\"", "\r\n\n"]));
                    secrets.push(secret);
                }
                project.write(&path, &text);
                credentials += count;
                files += usize::from(count > 0);
            }
            let answer = call(&project, "{}").unwrap();
            if credentials > 0 {
                let found = format!(
                    "Found {} in {}:",
                    counted(credentials, "possible credential", "possible credentials"),
                    counted(files, "file", "files")
                );
                assert!(answer.contains(&found), "seed {seed}: {answer}");
            }
            for secret in secrets {
                // Every eight characters in a row of each line, but not the lines around a key.
                for line in secret.lines().filter(|line| !line.starts_with('-')) {
                    let line = line.strip_prefix("ghp_").unwrap_or(line);
                    for start in 0..line.len() - 7 {
                        let part = &line[start..start + 8];
                        assert!(!answer.contains(part), "seed {seed}: {part} in {answer}");
                    }
                }
            }
            assert_eq!(credentials::mask(&answer), answer, "seed {seed}");
        }
    }
}
