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

//! End-to-end tests: the built `agenticforge` binary, run with real arguments, as a user runs it.
//!
//! The unit tests in `src/cli/` check each outcome in the library. These check what only the
//! binary does: that `main` passes the arguments through, writes to the real standard output and
//! standard error, and exits with the code the library returns. The tests of `add` run it in a
//! temporary copy of a fixture project, and check every file it leaves there.
//!
//! The tests of agents, named `agents_`, install two agents that the binary doesn't carry, so they
//! run the library's `cli::run` in this process, with a catalog of their own. Those named
//! `security_reviewer_` install the agent that the binary does carry, and call its tool.

mod common;

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, Output, Stdio};

use agenticforge::catalog::{
    self, Ability, Agent, Catalog, Client, Description, Entry, File, Kind, Module, ModuleKind,
};
use agenticforge::cli::{self, Context, Exit, Interaction};
use agenticforge::formats;
use agenticforge::install::{self, Project};
use agenticforge::mcp::Tool;
use common::{TempProject, assert_snapshot};

/// The fixture project's `AGENTS.md`, the project's own text, which `add` keeps.
const FIXTURE_AGENTS: &str = include_str!("fixtures/projects/claude-code/AGENTS.md");

/// The fixture project's `CLAUDE.md`, the marker of Claude Code, which `add` leaves alone.
const FIXTURE_CLAUDE: &str = include_str!("fixtures/projects/claude-code/CLAUDE.md");

/// What `add 19` prints for the fixture project before it asks or writes.
const PLAN_19: &str = "Clients: claude-code\n\
                       Plan:\n  \
                       create        .claude/rules/rust.md\n  \
                       update block  AGENTS.md\n  \
                       create        .agenticforge/installed\n";

/// Runs the built binary with `args` and standard input closed.
fn agenticforge(args: &[OsString]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// What `add 19` prints for the fixture project when the project has its own
/// `.claude/rules/rust.md`.
const PLAN_19_REPLACE: &str = "Clients: claude-code\n\
                               Plan:\n  \
                               replace       .claude/rules/rust.md  (Agenticforge didn't write it)\n  \
                               update block  AGENTS.md\n  \
                               create        .agenticforge/installed\n";

/// Runs the built binary with `args` in the folder of `project`, with standard input closed, as a
/// script runs it.
fn agenticforge_in(project: &TempProject, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .args(args)
        .current_dir(project.root())
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// Runs the library's `cli::run` in this process, as the binary would with `args`.
fn in_process(args: &[OsString]) -> (Exit, Vec<u8>, Vec<u8>) {
    let mut output = cli::Output::new(Vec::new(), Vec::new());
    let context = Context {
        input: std::io::empty(),
        interaction: Interaction::Script,
        project: Project::new("no-project"),
        catalog: catalog::CATALOG,
    };
    let exit = cli::run(args.iter().cloned(), context, &mut output);
    let (stdout, stderr) = output.into_parts();
    (exit, stdout, stderr)
}

fn os(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

/// Checks that the binary ends with `exit` and writes exactly `stdout` and `stderr`.
fn assert_output(output: &Output, exit: Exit, stdout: &str, stderr: &str) {
    assert_eq!(output.status.code(), Some(i32::from(exit.code())));
    assert_eq!(String::from_utf8_lossy(&output.stdout), stdout);
    assert_eq!(String::from_utf8_lossy(&output.stderr), stderr);
}

#[test]
fn help_prints_what_the_library_prints_and_exits_with_0() {
    let args = os(&["--help"]);
    let (exit, stdout, stderr) = in_process(&args);
    let output = agenticforge(&args);
    assert_eq!(exit, Exit::Success);
    assert!(stdout.starts_with(b"Usage: agenticforge"));
    assert_eq!(
        (output.status.code(), output.stdout, output.stderr),
        (Some(0), stdout, stderr)
    );
}

#[test]
fn no_arguments_print_the_list_and_exit_with_0_when_no_one_can_be_asked() {
    let (exit, list, _) = in_process(&os(&["list"]));
    assert_eq!(exit, Exit::Success);
    let output = agenticforge(&[]);
    assert_eq!(
        (output.status.code(), output.stdout, output.stderr),
        (Some(0), list, Vec::new())
    );
}

#[test]
fn version_prints_the_package_version_and_the_doctrina_commit_and_exits_with_0() {
    assert_output(
        &agenticforge(&os(&["--version"])),
        Exit::Success,
        &format!(
            "agenticforge {}\nDoctrina commit {}\n",
            env!("CARGO_PKG_VERSION"),
            catalog::DOCTRINA_COMMIT
        ),
        "",
    );
}

#[test]
fn list_prints_every_entry_with_its_number_and_exits_with_0() {
    let args = os(&["list"]);
    let (exit, stdout, stderr) = in_process(&args);
    let output = agenticforge(&args);
    assert_eq!(
        (output.status.code(), &output.stdout, &output.stderr),
        (Some(i32::from(exit.code())), &stdout, &stderr)
    );
    assert_eq!(exit, Exit::Success);
    let text = String::from_utf8(output.stdout).unwrap();
    let width = catalog::ENTRIES
        .iter()
        .map(|entry| entry.number.to_string().len())
        .max()
        .unwrap();
    for entry in catalog::ENTRIES {
        let start = format!("  {:>width$}  {} ", entry.number, entry.name);
        assert!(
            text.lines().any(|line| line.starts_with(&start)),
            "{start:?} in {text}"
        );
    }
}

#[test]
fn list_with_a_kind_prints_only_that_kind_and_exits_with_0() {
    let output = agenticforge(&os(&["list", "--kind", "skill"]));
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("Skills:\n"), "{text}");
    let skills = catalog::ENTRIES
        .iter()
        .filter(|entry| entry.kind == Kind::Skill)
        .count();
    assert_eq!(text.lines().count(), 1 + skills, "{text}");
}

#[test]
fn list_with_an_unknown_kind_exits_with_2_and_names_it() {
    assert_output(
        &agenticforge(&os(&["list", "--kind", "agents"])),
        Exit::Usage,
        "",
        "error: unknown kind \"agents\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn show_prints_the_text_of_the_entry_and_exits_with_0() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/catalog/doctrina/rules/android.md"
    ))
    .unwrap();
    assert_output(&agenticforge(&os(&["show", "1"])), Exit::Success, &text, "");
}

#[test]
fn show_with_an_unknown_number_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["show", "9999"])),
        Exit::Usage,
        "",
        "error: no entry has the number 9999\n\
         Run `agenticforge list` to see the number of each entry.\n",
    );
}

#[test]
fn show_with_an_invalid_number_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["show", "one"])),
        Exit::Usage,
        "",
        "error: invalid entry number \"one\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn an_unknown_flag_exits_with_2_and_names_the_flag() {
    assert_output(
        &agenticforge(&os(&["--no-such-flag"])),
        Exit::Usage,
        "",
        "error: unknown flag \"--no-such-flag\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn an_argument_after_help_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["--help", "extra"])),
        Exit::Usage,
        "",
        "error: unexpected argument \"extra\" after \"--help\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn mcp_without_a_server_name_exits_with_2() {
    assert_output(
        &agenticforge(&os(&["mcp"])),
        Exit::Usage,
        "",
        "error: \"agenticforge mcp\" needs a server name\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[test]
fn mcp_with_an_unknown_server_exits_with_2_before_reading_input() {
    assert_output(
        &agenticforge(&os(&["mcp", "no-such-server"])),
        Exit::Usage,
        "",
        "error: unknown MCP server \"no-such-server\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

/// The record with what changes from one Doctrina commit to the next replaced: the commit, as
/// `<doctrina-commit>`, and each hash of a file or an entry, as `<hash>`. The key of an entry in a
/// configuration file stays.
fn normalized_record(record: &str) -> String {
    let is_hash = |word: &str| word.len() == 16 && word.bytes().all(|b| b.is_ascii_hexdigit());
    record
        .replace(catalog::DOCTRINA_COMMIT, "<doctrina-commit>")
        .lines()
        .map(|line| match line.strip_prefix("  ") {
            Some(file) => {
                let words: Vec<&str> = file
                    .split(' ')
                    .map(|word| if is_hash(word) { "<hash>" } else { word })
                    .collect();
                format!("  {}\n", words.join(" "))
            }
            None => format!("{line}\n"),
        })
        .collect()
}

/// Checks that each hash in the record is the hash of the file it names, as the project holds it,
/// and that a rule's file, under `.claude/rules/`, also has the hash of its general text; and
/// that each hash of an entry in a configuration file is that entry's hash.
fn assert_record_hashes(project: &TempProject) {
    let record = project.read(".agenticforge/installed");
    let files = record.lines().filter_map(|line| line.strip_prefix("  "));
    let mut count = 0;
    for file in files {
        let words: Vec<&str> = file.split(' ').collect();
        let text = project.read(words[0]);
        if let [path, key, hash] = words[..]
            && let Some(format) = install::ConfigFormat::of_name(path)
            && key.contains('.')
        {
            let config = install::Config::parse(format, Some(&text)).unwrap();
            let found = config.hash_at(&install::ConfigKey::parse(key).unwrap());
            assert_eq!(
                found.map(|found| format!("{found:016x}")).as_deref(),
                Some(hash),
                "{file}"
            );
            count += 1;
            continue;
        }
        let mut expected = vec![
            words[0].to_owned(),
            format!("{:016x}", install::fnv1a(text.as_bytes())),
        ];
        if words[0].starts_with(".claude/rules/") {
            expected.push(format!("{:016x}", install::general_hash(&text).unwrap()));
        }
        assert_eq!(words, expected, "{file}");
        count += 1;
    }
    assert!(count > 0, "{record}");
}

#[test]
fn add_with_yes_writes_the_files_the_block_and_the_record_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    let output = agenticforge_in(&project, &["add", "19", "33", "--yes"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_snapshot(
        "add-claude-code-stdout.txt",
        &String::from_utf8(output.stdout).unwrap(),
    );
    assert_eq!(
        project.files(),
        [
            ".agenticforge/installed",
            ".agents/skills/next-task/SKILL.md",
            ".claude/rules/rust.md",
            ".claude/skills/next-task/SKILL.md",
            "AGENTS.md",
            "CLAUDE.md",
        ]
    );
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    let skill = catalog::find(33).unwrap().main_file().unwrap().text;
    assert_eq!(project.read(".claude/rules/rust.md"), rule);
    assert_eq!(project.read(".agents/skills/next-task/SKILL.md"), skill);
    assert_eq!(project.read(".claude/skills/next-task/SKILL.md"), skill);
    assert_eq!(project.read("CLAUDE.md"), FIXTURE_CLAUDE);
    let agents = project.read("AGENTS.md");
    assert!(agents.starts_with(FIXTURE_AGENTS), "{agents}");
    assert_snapshot("add-claude-code-agents.txt", &agents);
    assert_record_hashes(&project);
    assert_snapshot(
        "add-claude-code-record.txt",
        &normalized_record(&project.read(".agenticforge/installed")),
    );
}

#[test]
fn add_again_changes_nothing_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    let first = agenticforge_in(&project, &["add", "19", "33", "--yes"]);
    assert_eq!(first.status.code(), Some(0));
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19", "33", "--yes"]),
        Exit::Success,
        "Nothing to add: every entry named is already installed.\n",
        "",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn add_keeps_the_installed_entries_in_the_block_and_the_record() {
    let project = TempProject::from_fixture("claude-code");
    let first = agenticforge_in(&project, &["add", "33", "--yes"]);
    assert_eq!(first.status.code(), Some(0));
    assert_output(
        &agenticforge_in(&project, &["add", "19", "33", "--yes"]),
        Exit::Success,
        "Clients: claude-code\n\
         Already installed, left as they are: next-task\n\
         Plan:\n  \
         create        .claude/rules/rust.md\n  \
         update block  AGENTS.md\n  \
         replace       .agenticforge/installed\n\
         Done.\n",
        "",
    );
    // Adding 19 and 33 at once and adding them one at a time leave the same project.
    let together = TempProject::from_fixture("claude-code");
    let output = agenticforge_in(&together, &["add", "19", "33", "--yes"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(project.contents(), together.contents());
}

#[test]
fn add_without_yes_exits_with_4_and_writes_nothing_when_no_one_can_be_asked() {
    let project = TempProject::from_fixture("claude-code");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19"]),
        Exit::Declined,
        PLAN_19,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn add_exits_with_3_and_writes_nothing_when_a_file_it_did_not_write_is_in_the_way() {
    let project = TempProject::from_fixture("claude-code");
    project.write(".claude/rules/rust.md", "# The project's own Rust rule\n");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19", "--yes"]),
        Exit::Refused,
        PLAN_19_REPLACE,
        "error: \".claude/rules/rust.md\" already exists\n\
         Agenticforge didn't write that file. Pass `--force` to replace it, or move it away, \
         then run the command again.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn add_with_force_replaces_a_file_it_did_not_write_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    project.write(".claude/rules/rust.md", "# The project's own Rust rule\n");
    assert_output(
        &agenticforge_in(&project, &["add", "19", "--yes", "--force"]),
        Exit::Success,
        &format!("{PLAN_19_REPLACE}Done.\n"),
        "",
    );
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    assert_eq!(project.read(".claude/rules/rust.md"), rule);
    assert_record_hashes(&project);
}

#[test]
fn add_with_an_unknown_number_exits_with_2_and_writes_nothing() {
    let project = TempProject::from_fixture("claude-code");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "19", "9999", "--yes"]),
        Exit::Usage,
        "",
        "error: no entry has the number 9999\n\
         Run `agenticforge list` to see the number of each entry.\n",
    );
    assert_eq!(project.contents(), before);
}

/// The `.mcp.json` of a project that holds two servers of the user's own, `issues` and `docs`.
const FIXTURE_MCP_JSON: &str = include_str!("fixtures/formats/mcp.json");

/// The `.codex/config.toml` of a project that holds two servers of the user's own and other
/// settings, with comments.
const FIXTURE_CODEX_CONFIG: &str = include_str!("fixtures/formats/codex-config.toml");

/// What `add 39,40` prints for [`project_with_every_client`], before it asks or writes.
const MCP_ADD_PLAN: &str = "Clients: claude-code, codex, cursor, antigravity\n\
                            Plan:\n  \
                            create        .agents/mcp_config.json\n                  \
                            add mcpServers.doctrina, which runs agenticforge mcp doctrina\n                  \
                            add mcpServers.roadmap, which runs agenticforge mcp roadmap\n  \
                            edit          .codex/config.toml\n                  \
                            add mcp_servers.doctrina, which runs agenticforge mcp doctrina\n                  \
                            add mcp_servers.roadmap, which runs agenticforge mcp roadmap\n  \
                            create        .cursor/mcp.json\n                  \
                            add mcpServers.doctrina, which runs agenticforge mcp doctrina \
                            --root ${workspaceFolder}\n                  \
                            add mcpServers.roadmap, which runs agenticforge mcp roadmap \
                            --root ${workspaceFolder}\n  \
                            edit          .mcp.json\n                  \
                            add mcpServers.doctrina, which runs agenticforge mcp doctrina\n                  \
                            add mcpServers.roadmap, which runs agenticforge mcp roadmap\n  \
                            update block  AGENTS.md\n  \
                            create        .agenticforge/installed\n\
                            Written again from what they hold, with two-space indentation, which \
                            may change how a number is spelled: .mcp.json\n";

/// What `add 39` prints, before it asks or writes, for the fixture project with the `.mcp.json`
/// and `.codex/config.toml` of [`project_with_every_client`], as `docs/cli.md` shows it.
const MCP_ADD_ONE_PLAN: &str = "Clients: claude-code, codex\n\
                                Plan:\n  \
                                edit          .codex/config.toml\n                  \
                                add mcp_servers.doctrina, which runs agenticforge mcp doctrina\n  \
                                edit          .mcp.json\n                  \
                                add mcpServers.doctrina, which runs agenticforge mcp doctrina\n  \
                                update block  AGENTS.md\n  \
                                create        .agenticforge/installed\n\
                                Written again from what they hold, with two-space indentation, \
                                which may change how a number is spelled: .mcp.json\n";

/// What `add 39 --yes` prints to standard error when `.mcp.json` holds a server named `doctrina`
/// that Agenticforge didn't write, as `docs/cli.md` shows it.
const MCP_ENTRY_ERROR: &str = "error: the entry mcpServers.doctrina in \".mcp.json\" is there \
                               already, and Agenticforge didn't write it\n\
                               Agenticforge didn't write that entry. Pass `--force` to replace \
                               it, or rename or remove it, then run the command again.\n";

/// A copy of the fixture project that uses Claude Code, Codex, Cursor, and Antigravity, whose
/// `.mcp.json` and `.codex/config.toml` hold servers and settings of the user's own, and which has
/// no configuration file for Cursor or Antigravity, only another of their markers.
fn project_with_every_client() -> TempProject {
    let project = TempProject::from_fixture("claude-code");
    project.write(".mcp.json", FIXTURE_MCP_JSON);
    project.write(".codex/config.toml", FIXTURE_CODEX_CONFIG);
    std::fs::create_dir(project.path(".cursor")).unwrap();
    project.write("GEMINI.md", "");
    project
}

/// The JSON entry of the MCP server `name`, at the indentation of a member of `mcpServers`, with
/// `first` before the command, and `after` after the server's name among the arguments.
fn json_server(name: &str, first: &str, after: &[&str]) -> String {
    let args = ["mcp", name]
        .iter()
        .chain(after)
        .map(|arg| format!("        \"{arg}\""))
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "    \"{name}\": {{\n{first}      \"command\": \"agenticforge\",\n      \"args\": [\n\
         {args}\n      ]\n    }}"
    )
}

/// A JSON file that holds only `mcpServers`, with `servers`, each line indented and ending with a
/// line break.
fn json_file(servers: &[String]) -> String {
    let servers = if servers.is_empty() {
        "{}".to_owned()
    } else {
        format!("{{\n{}\n  }}", servers.join(",\n"))
    };
    format!("{{\n  \"mcpServers\": {servers}\n}}\n")
}

/// The TOML table of the MCP server `name`, with a blank line before it.
fn toml_server(name: &str) -> String {
    format!("\n[mcp_servers.{name}]\ncommand = \"agenticforge\"\nargs = [\"mcp\", \"{name}\"]\n")
}

/// The command and arguments of the server `name` in the JSON file `text`.
fn json_command(text: &str, name: &str) -> Vec<String> {
    let root = formats::json::parse(text.as_bytes()).unwrap();
    let server = root.get("mcpServers").unwrap().get(name).unwrap();
    let string = |value: &formats::json::Value| match value {
        formats::json::Value::String(text) => text.clone(),
        other => panic!("{other:?} isn't a string"),
    };
    let formats::json::Value::Array(args) = server.get("args").unwrap() else {
        panic!("the arguments of {name} aren't an array");
    };
    let mut command = vec![string(server.get("command").unwrap())];
    command.extend(args.iter().map(string));
    command
}

/// The command and arguments of the server `name` in the TOML file `text`.
fn toml_command(text: &str, name: &str) -> Vec<String> {
    let document = formats::toml::Document::parse(text.as_bytes()).unwrap();
    let string = |value: &formats::toml::Value| match &value.kind {
        formats::toml::ValueKind::String(text) => text.clone(),
        other => panic!("{other:?} isn't a string"),
    };
    let command = document.get(&["mcp_servers", name, "command"]).unwrap();
    let args = document.get(&["mcp_servers", name, "args"]).unwrap();
    let formats::toml::ValueKind::Array(args) = &args.kind else {
        panic!("the arguments of {name} aren't an array");
    };
    let mut words = vec![string(command)];
    words.extend(args.items().iter().map(string));
    words
}

#[test]
fn mcp_entries_are_added_beside_the_servers_and_settings_each_file_holds() {
    let project = project_with_every_client();
    assert_output(
        &agenticforge_in(&project, &["add", "39,40", "--yes"]),
        Exit::Success,
        &format!("{MCP_ADD_PLAN}Done.\n"),
        "",
    );
    // `.mcp.json` keeps the user's servers, and the two servers follow them.
    let user_servers = FIXTURE_MCP_JSON
        .strip_prefix("{\n  \"mcpServers\": {\n")
        .and_then(|text| text.strip_suffix("\n  }\n}\n"))
        .unwrap();
    let servers = [
        user_servers.to_owned(),
        json_server("doctrina", "", &[]),
        json_server("roadmap", "", &[]),
    ];
    assert_eq!(project.read(".mcp.json"), json_file(&servers));
    // The Codex configuration changes only where the two tables go, after its other servers.
    let tables = format!("{}{}", toml_server("doctrina"), toml_server("roadmap"));
    assert_eq!(
        project.read(".codex/config.toml"),
        FIXTURE_CODEX_CONFIG.replace(
            "\"\"\"\n\n[profiles.fast]",
            &format!("\"\"\"\n{tables}\n[profiles.fast]")
        )
    );
    let cursor = ["doctrina", "roadmap"].map(|name| {
        json_server(
            name,
            "      \"type\": \"stdio\",\n",
            &["--root", "${workspaceFolder}"],
        )
    });
    assert_eq!(project.read(".cursor/mcp.json"), json_file(&cursor));
    let antigravity = ["doctrina", "roadmap"].map(|name| json_server(name, "", &[]));
    assert_eq!(
        project.read(".agents/mcp_config.json"),
        json_file(&antigravity)
    );
    // Each client's entry runs `agenticforge mcp <name>`.
    for name in ["doctrina", "roadmap"] {
        let start = ["agenticforge", "mcp", name];
        for path in [".mcp.json", ".cursor/mcp.json", ".agents/mcp_config.json"] {
            let command = json_command(&project.read(path), name);
            assert_eq!(command[..3], start, "{path}");
        }
        let command = toml_command(&project.read(".codex/config.toml"), name);
        assert_eq!(command, start, ".codex/config.toml");
    }
    assert!(project.read("AGENTS.md").contains(
        "MCP servers are started with `agenticforge mcp <name>`: `doctrina`, `roadmap`.\n"
    ),);
    assert_record_hashes(&project);
    let record = project.read(".agenticforge/installed");
    assert!(
        record.contains(
            "39 mcp-server doctrina 0.1.1\n  \
             .agents/mcp_config.json mcpServers.doctrina "
        ),
        "{record}"
    );
}

#[test]
fn mcp_entries_for_antigravity_go_beside_its_own_servers_and_never_in_gemini_cli_s_settings() {
    // The user's own server in Antigravity's file, which is the only marker the project has.
    let theirs =
        "    \"issues\": {\n      \"command\": \"issues\",\n      \"disabled\": true\n    }";
    let project = TempProject::new();
    project.write(".agents/mcp_config.json", &json_file(&[theirs.to_owned()]));
    project.write(".gemini/settings.json", "{}\n");
    assert_output(
        &agenticforge_in(&project, &["add", "39", "--yes"]),
        Exit::Success,
        "Clients: antigravity\n\
         Plan:\n  \
         edit          .agents/mcp_config.json\n                  \
         add mcpServers.doctrina, which runs agenticforge mcp doctrina\n  \
         create        .mcp.json\n                  \
         add mcpServers.doctrina, which runs agenticforge mcp doctrina\n  \
         update block  AGENTS.md\n  \
         create        .agenticforge/installed\n\
         Written again from what they hold, with two-space indentation, which may change how a \
         number is spelled: .agents/mcp_config.json\n\
         Done.\n",
        "",
    );
    let doctrina = json_server("doctrina", "", &[]);
    assert_eq!(
        project.read(".agents/mcp_config.json"),
        json_file(&[theirs.to_owned(), doctrina])
    );
    assert_eq!(project.read(".gemini/settings.json"), "{}\n");
    assert_record_hashes(&project);
}

#[test]
fn mcp_entries_are_left_as_they_are_when_add_runs_again() {
    let project = project_with_every_client();
    let first = agenticforge_in(&project, &["add", "39", "--yes"]);
    assert_eq!(first.status.code(), Some(0));
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "39", "--yes"]),
        Exit::Success,
        "Nothing to add: every entry named is already installed.\n",
        "",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn mcp_entries_are_removed_and_the_other_servers_and_settings_stay() {
    let project = project_with_every_client();
    let added = agenticforge_in(&project, &["add", "39,40", "--yes"]);
    assert_eq!(added.status.code(), Some(0));
    let output = agenticforge_in(&project, &["remove", "39,40", "--yes"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(project.read(".mcp.json"), FIXTURE_MCP_JSON);
    assert_eq!(project.read(".codex/config.toml"), FIXTURE_CODEX_CONFIG);
    // The files Agenticforge created stay, with no server left in them.
    assert_eq!(project.read(".cursor/mcp.json"), json_file(&[]));
    assert_eq!(project.read(".agents/mcp_config.json"), json_file(&[]));
    assert!(
        !project
            .read(".agenticforge/installed")
            .contains("mcp-server")
    );
}

#[test]
fn mcp_entries_examples_in_the_reference_are_what_the_binary_prints() {
    let project = TempProject::from_fixture("claude-code");
    project.write(".mcp.json", FIXTURE_MCP_JSON);
    project.write(".codex/config.toml", FIXTURE_CODEX_CONFIG);
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "39"]),
        Exit::Declined,
        MCP_ADD_ONE_PLAN,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
    let reference = include_str!("../docs/cli.md");
    assert!(
        reference.contains(&format!("```text\n{MCP_ADD_ONE_PLAN}```\n")),
        "docs/cli.md lacks the plan of `add` for an MCP server"
    );
    assert!(
        reference.contains(&format!("```text\n{MCP_ENTRY_ERROR}```\n")),
        "docs/cli.md lacks the error of `add` for an entry in the way"
    );
}

#[test]
fn mcp_entries_exit_with_3_and_write_nothing_when_an_entry_it_did_not_write_is_in_the_way() {
    let project = project_with_every_client();
    let theirs = json_server("doctrina", "", &["--theirs"]);
    let user_servers = FIXTURE_MCP_JSON
        .strip_prefix("{\n  \"mcpServers\": {\n")
        .and_then(|text| text.strip_suffix("\n  }\n}\n"))
        .unwrap();
    project.write(
        ".mcp.json",
        &json_file(&[user_servers.to_owned(), theirs.clone()]),
    );
    let before = project.contents();
    let output = agenticforge_in(&project, &["add", "39", "--yes"]);
    assert_eq!(output.status.code(), Some(3));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(
            "  edit          .mcp.json\n                  \
             replace mcpServers.doctrina, which runs agenticforge mcp doctrina  (Agenticforge \
             didn't write it)\n"
        ),
        "{stdout}"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), MCP_ENTRY_ERROR);
    assert_eq!(project.contents(), before);

    let output = agenticforge_in(&project, &["add", "39", "--yes", "--force"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        json_command(&project.read(".mcp.json"), "doctrina"),
        ["agenticforge", "mcp", "doctrina"]
    );
    assert_record_hashes(&project);
}

#[test]
fn mcp_entries_the_user_changed_exit_with_3_on_remove_and_go_with_force() {
    let project = project_with_every_client();
    let added = agenticforge_in(&project, &["add", "39", "--yes"]);
    assert_eq!(added.status.code(), Some(0));
    let changed = project.read(".codex/config.toml").replace(
        "args = [\"mcp\", \"doctrina\"]",
        "args = [\"mcp\", \"doctrina\", \"-v\"]",
    );
    project.write(".codex/config.toml", &changed);
    let before = project.contents();
    let output = agenticforge_in(&project, &["remove", "39", "--yes"]);
    assert_eq!(output.status.code(), Some(3));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(
            "  edit          .codex/config.toml\n                  \
             remove mcp_servers.doctrina  (changed since Agenticforge wrote it)\n"
        ),
        "{stdout}"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "error: the entry mcp_servers.doctrina in \".codex/config.toml\" changed since \
         Agenticforge wrote it\n\
         Nothing was written. Copy what you need from the entry, then pass `--force` to remove \
         it, or leave its entry's number out, then run the command again.\n"
    );
    assert_eq!(project.contents(), before);

    let output = agenticforge_in(&project, &["remove", "39", "--yes", "--force"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(project.read(".codex/config.toml"), FIXTURE_CODEX_CONFIG);
}

#[test]
fn mcp_entries_of_an_older_module_version_are_brought_to_this_one_by_update() {
    let project = project_with_every_client();
    let added = agenticforge_in(&project, &["add", "39", "--yes"]);
    assert_eq!(added.status.code(), Some(0));
    // An older version wrote other arguments in Cursor's file, and no entry in Antigravity's.
    let record = project.read(".agenticforge/installed").replace(
        "39 mcp-server doctrina 0.1.1",
        "39 mcp-server doctrina 0.1.0",
    );
    let old_cursor = json_file(&[json_server("doctrina", "      \"type\": \"stdio\",\n", &[])]);
    let old_hash = install::Config::parse(install::ConfigFormat::Json, Some(&old_cursor))
        .unwrap()
        .hash_at(&install::ConfigKey::parse("mcpServers.doctrina").unwrap())
        .unwrap();
    let cursor_line = record
        .lines()
        .find(|line| line.starts_with("  .cursor/mcp.json "))
        .unwrap();
    let record = record.replace(
        cursor_line,
        &format!("  .cursor/mcp.json mcpServers.doctrina {old_hash:016x}"),
    );
    project.write(".agenticforge/installed", &record);
    project.write(".cursor/mcp.json", &old_cursor);
    project.write(".agents/mcp_config.json", &json_file(&[]));
    assert_output(
        &agenticforge_in(&project, &["update", "--yes"]),
        Exit::Success,
        "Clients: claude-code, codex, cursor, antigravity\n\
         Plan:\n  \
         edit          .agents/mcp_config.json\n                  \
         add mcpServers.doctrina, which runs agenticforge mcp doctrina\n  \
         edit          .cursor/mcp.json\n                  \
         replace mcpServers.doctrina, which runs agenticforge mcp doctrina --root \
         ${workspaceFolder}\n  \
         update block  AGENTS.md\n  \
         replace       .agenticforge/installed\n\
         Written again from what they hold, with two-space indentation, which may change how a \
         number is spelled: .agents/mcp_config.json, .cursor/mcp.json\n\
         Done.\n",
        "",
    );
    assert_eq!(
        json_command(&project.read(".cursor/mcp.json"), "doctrina"),
        [
            "agenticforge",
            "mcp",
            "doctrina",
            "--root",
            "${workspaceFolder}"
        ]
    );
    assert!(
        project
            .read(".agenticforge/installed")
            .contains("39 mcp-server doctrina 0.1.1\n")
    );
    assert_record_hashes(&project);
}

#[test]
fn mcp_entries_in_a_json_file_with_comments_exit_with_3_and_write_nothing() {
    let project = project_with_every_client();
    project.write(
        ".mcp.json",
        "{\n  // The project's servers\n  \"mcpServers\": {}\n}\n",
    );
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "39", "--yes"]),
        Exit::Refused,
        "",
        "error: couldn't read \".mcp.json\": it isn't JSON that Agenticforge can edit: the JSON \
         has a comment at line 2, column 3; remove the comments, which rewriting the file would \
         lose\n\
         Nothing was written. Fix or move what it names, then run the command again.\n",
    );
    assert_eq!(project.contents(), before);
}

/// The agent `reviewer`, which only reads and searches, with a tool of its own, for every client
/// but Codex.
const REVIEWER: Module = Module {
    name: "reviewer",
    version: "0.2.0",
    summary: "Reviews code",
    kind: ModuleKind::Agent(Agent {
        clients: &[
            Client::ClaudeCode,
            Client::Cursor,
            Client::Antigravity,
            Client::Copilot,
        ],
        abilities: &[],
    }),
    tools: &[Tool {
        name: "scan",
        description: "Scans the project",
        input_schema: r#"{"type": "object"}"#,
        call: |_, _| Ok("nothing found".to_owned()),
    }],
};

/// The agent `writer`, which may do everything, with no tools of its own, for every client.
const WRITER: Module = Module {
    name: "writer",
    version: "1.0.0",
    summary: "Writes code",
    kind: ModuleKind::Agent(Agent {
        clients: &Client::ALL,
        abilities: &Ability::ALL,
    }),
    tools: &[],
};

/// The entry of [`REVIEWER`].
const REVIEWER_ENTRY: Entry = Entry {
    number: 41,
    kind: Kind::Agent,
    name: REVIEWER.name,
    summary: REVIEWER.summary,
    paths: &[],
    files: &[File {
        path: "agent.md",
        text: "---\nname: \"reviewer\"\ndescription: \"Reviews \\\"code\\\".\"\n---\n\n\
               You review code.\n\nSay \"none\" when you find nothing.\n",
    }],
};

/// A catalog of [`REVIEWER`], number 41, and [`WRITER`], number 42.
const AGENTS: Catalog = Catalog {
    entries: &[
        REVIEWER_ENTRY,
        Entry {
            number: 42,
            name: WRITER.name,
            summary: WRITER.summary,
            files: &[File {
                path: "agent.md",
                text: "---\nname: \"writer\"\ndescription: \"Writes code.\"\n---\n\n\
                       You write code.\n",
            }],
            ..REVIEWER_ENTRY
        },
    ],
    retired: &[],
    modules: &[REVIEWER, WRITER],
    descriptions: &[
        Description {
            number: 41,
            text: "Reviews \"code\".",
        },
        Description {
            number: 42,
            text: "Writes code.",
        },
    ],
};

/// [`AGENTS`] as an older `agenticforge` had it, whose `reviewer` might do everything, had no
/// tool of its own, and had other instructions.
const OLD_AGENTS: Catalog = Catalog {
    entries: &[Entry {
        files: &[File {
            path: "agent.md",
            text: "---\nname: \"reviewer\"\ndescription: \"Reviews.\"\n---\n\nReview.\n",
        }],
        ..REVIEWER_ENTRY
    }],
    modules: &[Module {
        version: "0.1.0",
        kind: ModuleKind::Agent(Agent {
            clients: &[Client::ClaudeCode, Client::Copilot],
            abilities: &Ability::ALL,
        }),
        tools: &[],
        ..REVIEWER
    }],
    descriptions: &[Description {
        number: 41,
        text: "Reviews.",
    }],
    ..AGENTS
};

/// Runs the library's `cli::run` in this process with `args` in `project`, on `catalog` in place
/// of the binary's own, with `input` on standard input, and returns how it ended and what it
/// wrote to each stream.
fn with_catalog(
    catalog: Catalog,
    project: &TempProject,
    args: &[&str],
    input: &str,
) -> (Exit, String, String) {
    let mut output = cli::Output::new(Vec::new(), Vec::new());
    let context = Context {
        input: input.as_bytes(),
        interaction: Interaction::Script,
        project: Project::new(project.root()),
        catalog,
    };
    let exit = cli::run(os(args), context, &mut output);
    let (stdout, stderr) = output.into_parts();
    (
        exit,
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}

/// Runs `args` in `project` on [`AGENTS`], and checks that it exits with 0 after it prints
/// exactly `stdout`.
#[track_caller]
fn assert_agents(project: &TempProject, args: &[&str], stdout: &str) {
    assert_eq!(
        with_catalog(AGENTS, project, args, ""),
        (Exit::Success, stdout.to_owned(), String::new())
    );
}

/// [`project_with_every_client`], which also uses GitHub Copilot.
fn project_with_every_client_and_copilot() -> TempProject {
    let project = project_with_every_client();
    project.write(".github/copilot-instructions.md", "");
    project
}

/// A copy of the fixture project, which uses Claude Code, that also uses GitHub Copilot.
fn project_with_copilot() -> TempProject {
    let project = TempProject::from_fixture("claude-code");
    project.write(".github/copilot-instructions.md", "");
    project
}

/// The files of `project` that hold an agent.
fn agent_files(project: &TempProject) -> Vec<String> {
    let mut files = project.files();
    files.retain(|file| file.contains("/agents/"));
    files
}

#[test]
fn agents_are_written_only_for_the_clients_their_module_lists_each_with_its_tool_limits() {
    let project = project_with_every_client_and_copilot();
    assert_agents(
        &project,
        &["add", "41,42", "--yes"],
        "Clients: claude-code, codex, cursor, antigravity, copilot\n\
         Plan:\n  \
         create        .claude/agents/reviewer.md\n  \
         create        .agents/agents/reviewer.md\n  \
         create        .github/agents/reviewer.agent.md\n  \
         create        .claude/agents/writer.md\n  \
         create        .codex/agents/writer.toml\n  \
         create        .agents/agents/writer.md\n  \
         create        .github/agents/writer.agent.md\n  \
         create        .agents/mcp_config.json\n                  \
         add mcpServers.reviewer, which runs agenticforge mcp reviewer\n  \
         create        .cursor/mcp.json\n                  \
         add mcpServers.reviewer, which runs agenticforge mcp reviewer --root ${workspaceFolder}\n  \
         edit          .mcp.json\n                  \
         add mcpServers.reviewer, which runs agenticforge mcp reviewer\n  \
         update block  AGENTS.md\n  \
         create        .agenticforge/installed\n\
         Written again from what they hold, with two-space indentation, which may change how a \
         number is spelled: .mcp.json\n\
         Done.\n",
    );
    let files = agent_files(&project);
    assert_eq!(
        files,
        [
            ".agents/agents/reviewer.md",
            ".agents/agents/writer.md",
            ".claude/agents/reviewer.md",
            ".claude/agents/writer.md",
            ".codex/agents/writer.toml",
            ".github/agents/reviewer.agent.md",
            ".github/agents/writer.agent.md",
        ]
    );
    let texts: Vec<String> = files
        .iter()
        .map(|file| format!("=== {file}\n{}", project.read(file)))
        .collect();
    assert_snapshot("add-agents-files.txt", &texts.concat());
    assert!(
        project
            .read("AGENTS.md")
            .contains("\nAgents are in `.claude/agents/<name>.md`: `reviewer`, `writer`.\n")
    );
    assert_record_hashes(&project);
    assert_snapshot(
        "add-agents-record.txt",
        &normalized_record(&project.read(".agenticforge/installed")),
    );
}

#[test]
fn agents_with_tools_have_their_server_registered_with_the_clients_their_module_lists() {
    let project = project_with_every_client_and_copilot();
    let added = with_catalog(AGENTS, &project, &["add", "41,42", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    // `writer` has no tools, so no file names it, and `reviewer` isn't for Codex.
    let user_servers = FIXTURE_MCP_JSON
        .strip_prefix("{\n  \"mcpServers\": {\n")
        .and_then(|text| text.strip_suffix("\n  }\n}\n"))
        .unwrap();
    let reviewer = json_server("reviewer", "", &[]);
    assert_eq!(
        project.read(".mcp.json"),
        json_file(&[user_servers.to_owned(), reviewer.clone()])
    );
    assert_eq!(
        project.read(".cursor/mcp.json"),
        json_file(&[json_server(
            "reviewer",
            "      \"type\": \"stdio\",\n",
            &["--root", "${workspaceFolder}"],
        )])
    );
    assert_eq!(
        project.read(".agents/mcp_config.json"),
        json_file(&[reviewer])
    );
    assert_eq!(project.read(".codex/config.toml"), FIXTURE_CODEX_CONFIG);
}

#[test]
fn agents_with_tools_are_served_by_the_command_their_entry_runs() {
    let project = TempProject::new();
    let added = with_catalog(AGENTS, &project, &["add", "41", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    let command = json_command(&project.read(".mcp.json"), "reviewer");
    let (program, args) = command.split_first().unwrap();
    assert_eq!(program, "agenticforge");
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let call = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"_meta":"#,
        r#"{"io.modelcontextprotocol/protocolVersion":"2026-07-28","#,
        r#""io.modelcontextprotocol/clientCapabilities":{}},"name":"scan","arguments":{}}}"#,
        "\n",
    );
    assert_eq!(
        with_catalog(AGENTS, &project, &args, call),
        (
            Exit::Success,
            concat!(
                r#"{"jsonrpc":"2.0","id":1,"result":{"resultType":"complete","#,
                r#""content":[{"type":"text","text":"nothing found"}],"isError":false,"#,
                r#""_meta":{"io.modelcontextprotocol/serverInfo":"#,
                r#"{"name":"reviewer","version":"0.2.0"}}}}"#,
                "\n",
            )
            .to_owned(),
            String::new(),
        )
    );
}

#[test]
fn agents_go_only_in_the_standard_layout_of_a_project_that_uses_no_client() {
    let project = TempProject::new();
    assert_agents(
        &project,
        &["add", "41,42", "--yes"],
        "Clients: none\n\
         Plan:\n  \
         create        .claude/agents/reviewer.md\n  \
         create        .claude/agents/writer.md\n  \
         create        .mcp.json\n                  \
         add mcpServers.reviewer, which runs agenticforge mcp reviewer\n  \
         update block  AGENTS.md\n  \
         create        .agenticforge/installed\n\
         Done.\n",
    );
    assert_eq!(
        project.files(),
        [
            ".agenticforge/installed",
            ".claude/agents/reviewer.md",
            ".claude/agents/writer.md",
            ".mcp.json",
            "AGENTS.md",
        ]
    );
    assert_record_hashes(&project);
}

#[test]
fn agents_are_left_as_they_are_when_add_runs_again() {
    let project = project_with_every_client_and_copilot();
    let added = with_catalog(AGENTS, &project, &["add", "41,42", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    let before = project.contents();
    assert_agents(
        &project,
        &["add", "41,42", "--yes"],
        "Nothing to add: every entry named is already installed.\n",
    );
    assert_agents(
        &project,
        &["update", "--yes"],
        "Nothing to update: the installed entries are up to date.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn agents_exit_with_3_and_write_nothing_when_a_file_it_did_not_write_is_in_the_way() {
    let project = project_with_copilot();
    project.write(".github/agents/writer.agent.md", "The project's own.\n");
    let before = project.contents();
    let plan = "Clients: claude-code, copilot\n\
                Plan:\n  \
                create        .claude/agents/writer.md\n  \
                replace       .github/agents/writer.agent.md  (Agenticforge didn't write it)\n  \
                update block  AGENTS.md\n  \
                create        .agenticforge/installed\n";
    assert_eq!(
        with_catalog(AGENTS, &project, &["add", "42", "--yes"], ""),
        (
            Exit::Refused,
            plan.to_owned(),
            "error: \".github/agents/writer.agent.md\" already exists\n\
             Agenticforge didn't write that file. Pass `--force` to replace it, or move it away, \
             then run the command again.\n"
                .to_owned(),
        )
    );
    assert_eq!(project.contents(), before);

    assert_agents(
        &project,
        &["add", "42", "--yes", "--force"],
        &format!("{plan}Done.\n"),
    );
    let without_it = project_with_copilot();
    let added = with_catalog(AGENTS, &without_it, &["add", "42", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    assert_eq!(project.contents(), without_it.contents());
}

/// [`project_with_copilot`] in which an older `agenticforge` installed `reviewer`.
fn project_with_an_older_agent() -> TempProject {
    let project = project_with_copilot();
    let added = with_catalog(OLD_AGENTS, &project, &["add", "41", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    // The older version might edit files, and had no server.
    assert!(
        project
            .read(".claude/agents/reviewer.md")
            .contains("Write, ")
    );
    assert!(!project.files().contains(&".mcp.json".to_owned()));
    project
}

/// Checks that `project` holds what `add 41` writes in [`project_with_copilot`].
#[track_caller]
fn assert_agent_updated(project: &TempProject) {
    let new = project_with_copilot();
    let added = with_catalog(AGENTS, &new, &["add", "41", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    assert_eq!(project.contents(), new.contents());
    assert_record_hashes(project);
}

#[test]
fn agents_of_an_older_module_version_get_the_limits_and_the_server_of_this_one_on_update() {
    let project = project_with_an_older_agent();
    assert_agents(
        &project,
        &["update", "--yes"],
        "Clients: claude-code, copilot\n\
         Plan:\n  \
         replace       .claude/agents/reviewer.md\n  \
         replace       .github/agents/reviewer.agent.md\n  \
         create        .mcp.json\n                  \
         add mcpServers.reviewer, which runs agenticforge mcp reviewer\n  \
         update block  AGENTS.md\n  \
         replace       .agenticforge/installed\n\
         Done.\n",
    );
    assert_agent_updated(&project);
}

/// A catalog that lacks a part of an agent is a bug in the binary, so the user is asked to report
/// it, and the project stays as it was.
#[test]
fn agents_the_catalog_lacks_a_part_of_exit_with_1_and_write_nothing() {
    let without_module = Catalog {
        modules: &[],
        ..AGENTS
    };
    let without_description = Catalog {
        descriptions: &[],
        ..AGENTS
    };
    for (catalog, problem) in [
        (
            without_module,
            "the catalog lists entry 41 as a module that this agenticforge doesn't have",
        ),
        (
            without_description,
            "the catalog lacks the module, the description, or the instructions of the agent \
             reviewer",
        ),
    ] {
        for (project, args) in [
            (
                project_with_every_client_and_copilot(),
                ["add", "41", "--yes"],
            ),
            (project_with_an_older_agent(), ["update", "41", "--yes"]),
        ] {
            let before = project.contents();
            assert_eq!(
                with_catalog(catalog, &project, &args, ""),
                (
                    Exit::Failure,
                    String::new(),
                    format!(
                        "error: {problem}\n\
                         This is a bug in Agenticforge. Please report it at \
                         https://github.com/jabbott-iii/Agenticforge/issues.\n"
                    )
                ),
                "{args:?}"
            );
            assert_eq!(project.contents(), before);
        }
    }
}

/// What `update` prints for [`project_with_an_older_agent`] when the project changed the file for
/// GitHub Copilot, before it asks or writes.
const AGENT_CHANGED_PLAN: &str = "Clients: claude-code, copilot\n\
                                  Plan:\n  \
                                  replace       .claude/agents/reviewer.md\n  \
                                  replace       .github/agents/reviewer.agent.md  (changed since \
                                  Agenticforge wrote it)\n  \
                                  create        .mcp.json\n                  \
                                  add mcpServers.reviewer, which runs agenticforge mcp reviewer\n  \
                                  update block  AGENTS.md\n  \
                                  replace       .agenticforge/installed\n";

/// What `update --yes` prints to standard error for the same project.
const AGENT_CHANGED_ERROR: &str = "error: \".github/agents/reviewer.agent.md\" changed since \
                                   Agenticforge wrote it\n\
                                   Nothing was written. Pass `--force` to replace your changes \
                                   with the new version, or leave its entry's number out, then \
                                   run the command again.\n";

#[test]
fn agents_the_project_changed_exit_with_3_on_update_and_are_replaced_with_force() {
    let project = project_with_an_older_agent();
    let path = ".github/agents/reviewer.agent.md";
    project.write(path, &format!("{}Be kind.\n", project.read(path)));
    let before = project.contents();
    assert_eq!(
        with_catalog(AGENTS, &project, &["update", "--yes"], ""),
        (
            Exit::Refused,
            AGENT_CHANGED_PLAN.to_owned(),
            AGENT_CHANGED_ERROR.to_owned(),
        )
    );
    assert_eq!(project.contents(), before);

    assert_agents(
        &project,
        &["update", "--yes", "--force"],
        &format!("{AGENT_CHANGED_PLAN}Done.\n"),
    );
    assert_agent_updated(&project);
}

#[test]
fn agents_whose_file_is_not_text_exit_with_3_on_update_and_are_replaced_with_force() {
    const NOT_TEXT: [u8; 3] = [0xff, 0xfe, b'\n'];
    let project = project_with_an_older_agent();
    let path = project.path(".github/agents/reviewer.agent.md");
    std::fs::write(&path, NOT_TEXT).unwrap();
    assert_eq!(
        with_catalog(AGENTS, &project, &["update", "--yes"], ""),
        (
            Exit::Refused,
            AGENT_CHANGED_PLAN.to_owned(),
            AGENT_CHANGED_ERROR.to_owned(),
        )
    );
    assert_eq!(std::fs::read(&path).unwrap(), NOT_TEXT);

    assert_agents(
        &project,
        &["update", "--yes", "--force"],
        &format!("{AGENT_CHANGED_PLAN}Done.\n"),
    );
    assert_agent_updated(&project);
}

#[test]
fn agents_get_a_file_for_a_client_the_project_came_to_use_on_update() {
    let project = TempProject::from_fixture("claude-code");
    let added = with_catalog(AGENTS, &project, &["add", "41", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    project.write(".github/copilot-instructions.md", "");
    assert_agents(
        &project,
        &["update", "--yes"],
        "Clients: claude-code, copilot\n\
         Plan:\n  \
         create        .github/agents/reviewer.agent.md\n  \
         update block  AGENTS.md\n  \
         replace       .agenticforge/installed\n\
         Done.\n",
    );
    assert_agent_updated(&project);
}

#[test]
fn agents_are_removed_with_their_server_and_the_other_servers_and_settings_stay() {
    let project = project_with_every_client_and_copilot();
    let added = with_catalog(AGENTS, &project, &["add", "41,42", "--yes"], "");
    assert_eq!(added.0, Exit::Success, "{added:?}");
    assert_agents(
        &project,
        &["remove", "41,42", "--yes"],
        "Clients: claude-code, codex, cursor, antigravity, copilot\n\
         Plan:\n  \
         remove        .agents/agents/reviewer.md\n  \
         remove        .claude/agents/reviewer.md\n  \
         remove        .github/agents/reviewer.agent.md\n  \
         remove        .agents/agents/writer.md\n  \
         remove        .claude/agents/writer.md\n  \
         remove        .codex/agents/writer.toml\n  \
         remove        .github/agents/writer.agent.md\n  \
         edit          .agents/mcp_config.json\n                  \
         remove mcpServers.reviewer\n  \
         edit          .cursor/mcp.json\n                  \
         remove mcpServers.reviewer\n  \
         edit          .mcp.json\n                  \
         remove mcpServers.reviewer\n  \
         update block  AGENTS.md\n  \
         replace       .agenticforge/installed\n\
         Written again from what they hold, with two-space indentation, which may change how a \
         number is spelled: .agents/mcp_config.json, .cursor/mcp.json, .mcp.json\n\
         Done.\n",
    );
    assert_eq!(agent_files(&project), [] as [String; 0]);
    assert_eq!(project.read(".mcp.json"), FIXTURE_MCP_JSON);
    assert_eq!(project.read(".codex/config.toml"), FIXTURE_CODEX_CONFIG);
    assert_eq!(project.read(".cursor/mcp.json"), json_file(&[]));
    assert_eq!(project.read(".agents/mcp_config.json"), json_file(&[]));
    assert!(!project.read(".agenticforge/installed").contains("agent "));
}

#[test]
fn security_reviewer_is_installed_with_its_server_for_the_clients_its_module_lists() {
    let project = project_with_every_client_and_copilot();
    assert_output(
        &agenticforge_in(&project, &["add", "41", "--yes"]),
        Exit::Success,
        "Clients: claude-code, codex, cursor, antigravity, copilot\n\
         Plan:\n  \
         create        .claude/agents/security-reviewer.md\n  \
         create        .agents/agents/security-reviewer.md\n  \
         create        .github/agents/security-reviewer.agent.md\n  \
         create        .agents/mcp_config.json\n                  \
         add mcpServers.security-reviewer, which runs agenticforge mcp security-reviewer\n  \
         create        .cursor/mcp.json\n                  \
         add mcpServers.security-reviewer, which runs agenticforge mcp security-reviewer --root \
         ${workspaceFolder}\n  \
         edit          .mcp.json\n                  \
         add mcpServers.security-reviewer, which runs agenticforge mcp security-reviewer\n  \
         update block  AGENTS.md\n  \
         create        .agenticforge/installed\n\
         Written again from what they hold, with two-space indentation, which may change how a \
         number is spelled: .mcp.json\n\
         Done.\n",
        "",
    );
    // Each file has the module's description and instructions, and lets the agent only read,
    // search, and call its own tool.
    let agent = include_str!("../catalog/agents/security-reviewer/agent.md");
    let (head, instructions) = agent.split_once("\n---\n\n").unwrap();
    let files = [
        (
            ".agents/agents/security-reviewer.md",
            "tools: [\"read_file\"]\n\
             inheritMcp: false\n\
             mcpServers: [{\"name\": \"security-reviewer\", \"command\": \"agenticforge\", \
             \"args\": [\"mcp\", \"security-reviewer\"]}]\n",
        ),
        (
            ".claude/agents/security-reviewer.md",
            "tools: Read, Grep, Glob, mcp__security-reviewer__secret-scan\n\
             readonly: true\n",
        ),
        (
            ".github/agents/security-reviewer.agent.md",
            "tools: [\"read\", \"search\", \"security-reviewer/secret-scan\"]\n\
             strict-tools-list: true\n",
        ),
    ];
    assert_eq!(agent_files(&project), files.map(|(path, _)| path));
    for (path, limits) in files {
        assert_eq!(
            project.read(path),
            format!("{head}\n{limits}---\n\n{instructions}"),
            "{path}"
        );
    }
    // Codex can't hold the agent to reading, so it gets neither the agent nor its server.
    assert_eq!(project.read(".codex/config.toml"), FIXTURE_CODEX_CONFIG);
    assert_record_hashes(&project);
}

/// What `add 41` prints for the fixture project before it asks or writes, as `docs/cli.md` shows
/// it.
const SECURITY_REVIEWER_PLAN: &str = "Clients: claude-code\n\
     Plan:\n  \
     create        .claude/agents/security-reviewer.md\n  \
     create        .mcp.json\n                  \
     add mcpServers.security-reviewer, which runs agenticforge mcp security-reviewer\n  \
     update block  AGENTS.md\n  \
     create        .agenticforge/installed\n";

#[test]
fn security_reviewer_example_in_the_reference_is_what_the_binary_prints() {
    let project = TempProject::from_fixture("claude-code");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["add", "41"]),
        Exit::Declined,
        SECURITY_REVIEWER_PLAN,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
    let reference = include_str!("../docs/cli.md");
    assert!(
        reference.contains(&format!("```text\n{SECURITY_REVIEWER_PLAN}```\n")),
        "docs/cli.md lacks the plan of `add` for an agent"
    );
}

/// Calls `secret-scan` with `arguments`, a JSON object, by the command that the entry in the
/// `.mcp.json` of `project` runs, and returns the text it answers with.
fn secret_scan(project: &TempProject, arguments: &str) -> String {
    let command = json_command(&project.read(".mcp.json"), "security-reviewer");
    let (program, args) = command.split_first().unwrap();
    assert_eq!(program, "agenticforge");
    let mut child = Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .args(args)
        .current_dir(project.root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Dropping standard input after the write closes it, which ends the server.
    writeln!(
        child.stdin.take().unwrap(),
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"_meta":{{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{{}}}},"name":"secret-scan","arguments":{arguments}}}}}"#
    )
    .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let response = formats::json::parse(&output.stdout).unwrap();
    let result = response.get("result").unwrap();
    assert_eq!(
        result.get("isError"),
        Some(&formats::json::Value::Bool(false))
    );
    let Some(formats::json::Value::Array(content)) = result.get("content") else {
        panic!("no content: {result:?}");
    };
    let text = content[0].get("text").and_then(|text| text.as_str());
    text.unwrap().to_owned()
}

/// A made-up credential of each kind that `secret-scan` knows, with how the tool shows it. Each
/// one is put together here, so that no text in the repository looks like a credential.
fn made_up_credentials() -> [(String, &'static str); 16] {
    let secret = |length| {
        "a1B2c3D4e5F6g7H8"
            .chars()
            .cycle()
            .take(length)
            .collect::<String>()
    };
    let upper = |length| secret(length).to_uppercase();
    [
        (
            format!("sk-ant-api03-{}", secret(95)),
            "Anthropic API key, sk-ant-api03-[REDACTED]",
        ),
        (
            format!("AKIA{}", upper(16)),
            "AWS access key ID, AKIA[REDACTED]",
        ),
        (
            format!("aws_secret_access_key = {}", secret(40)),
            "AWS secret access key, [REDACTED]",
        ),
        (
            format!("cio{}", secret(32)),
            "crates.io API token, cio[REDACTED]",
        ),
        (
            format!("ghp_{}", secret(36)),
            "GitHub token, ghp_[REDACTED]",
        ),
        (
            format!("github_pat_{}_{}", secret(22), secret(59)),
            "GitHub token, github_pat_[REDACTED]",
        ),
        (
            format!("glpat-{}", secret(20)),
            "GitLab token, glpat-[REDACTED]",
        ),
        (
            format!("npm_{}", secret(36)),
            "npm access token, npm_[REDACTED]",
        ),
        (
            format!("sk-proj-{}", secret(120)),
            "OpenAI API key, sk-proj-[REDACTED]",
        ),
        (
            format!("sk-{}", secret(48)),
            "OpenAI API key, sk-[REDACTED]",
        ),
        (
            format!(
                "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----",
                secret(64)
            ),
            "private key, -----BEGIN PRIVATE KEY-----[REDACTED]",
        ),
        (
            format!("pypi-AgEIcHlwaS5vcmc{}", secret(150)),
            "PyPI API token, pypi-AgEIcHlwaS5vcmc[REDACTED]",
        ),
        (
            format!(
                "xoxb-{}-{}-{}",
                123_456_789_012_u64,
                1_234_567_890_123_u64,
                secret(24)
            ),
            "Slack token, xoxb-[REDACTED]",
        ),
        (
            format!(
                "https://hooks.slack.com/services/T{}/B{}/{}",
                upper(8),
                upper(10),
                secret(24)
            ),
            "Slack webhook URL, hooks.slack.com/services/[REDACTED]",
        ),
        (
            format!("sk_live_{}", secret(99)),
            "Stripe live secret key, sk_live_[REDACTED]",
        ),
        (
            format!("whsec_{}", secret(32)),
            "webhook signing secret, whsec_[REDACTED]",
        ),
    ]
}

#[test]
fn security_reviewer_finds_each_credential_by_the_command_its_entry_runs_and_masks_it() {
    let project = TempProject::from_fixture("claude-code");
    let every_entry = format!("1-{}", catalog::ENTRIES.last().unwrap().number);
    let added = agenticforge_in(&project, &["add", &every_entry, "--yes"]);
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    // The project, with every rule, skill, and agent in it, holds no credential.
    assert_eq!(
        secret_scan(&project, "{}"),
        format!(
            "Searched {} files. Found no credential of a known form.\n",
            project.files().len()
        )
    );
    let shown: Vec<String> = made_up_credentials()
        .into_iter()
        .enumerate()
        .map(|(index, (credential, shown))| {
            let path = format!("found/{index:02}.txt");
            project.write(&path, &format!("Line 1\nLine 2: \"{credential}\"\n"));
            format!("{path}:2: {shown}\n")
        })
        .collect();
    assert_eq!(
        secret_scan(&project, r#"{"path":"found"}"#),
        format!(
            "Searched 16 files. Found 16 possible credentials in 16 files:\n\n{}",
            shown.concat()
        )
    );
}

/// The Doctrina commit that `tests/fixtures/rules/rust.md` comes from, which
/// `tests/fixtures/rules/SOURCE` records.
const OLD_COMMIT: &str = "859b86d535a2a5c540e7884c4a5455ab8b2e3401";

/// The rule `rust` as Doctrina first added it.
const OLD_RUST: &str = include_str!("fixtures/rules/rust.md");

/// What an older `agenticforge` wrote for `next-task`, for these tests.
const OLD_SKILL: &str = "# next-task, as an older Doctrina had it\n";

/// `rule` with each value of its **Project details** filled in, and its general text as it is:
/// every value of `rust` starts on its line with its placeholder.
fn filled(rule: &str) -> String {
    rule.replace(":** [FILL IN", ":** [FILLED")
}

/// A copy of the fixture project in which an older `agenticforge`, before the project used Claude
/// Code, installed `rust` and `next-task`, and the project filled in the rule's values. The skill's
/// file holds `skill`.
fn project_with_older_entries(skill: &str) -> TempProject {
    let project = TempProject::from_fixture("claude-code");
    project.write(".claude/rules/rust.md", &filled(OLD_RUST));
    project.write(".agents/skills/next-task/SKILL.md", skill);
    project.write(
        ".agenticforge/installed",
        &format!(
            "clients\n\
             19 rule rust {OLD_COMMIT}\n  \
             .claude/rules/rust.md {:016x} {:016x}\n\
             33 skill next-task {OLD_COMMIT}\n  \
             .agents/skills/next-task/SKILL.md {:016x}\n",
            install::fnv1a(OLD_RUST.as_bytes()),
            install::general_hash(OLD_RUST).unwrap(),
            install::fnv1a(OLD_SKILL.as_bytes()),
        ),
    );
    project
}

/// What `update` prints for [`project_with_older_entries`] before it asks or writes, as
/// `docs/cli.md` shows it.
const UPDATE_PLAN: &str = "Clients: claude-code\n\
                           Plan:\n  \
                           merge         .claude/rules/rust.md\n  \
                           replace       .agents/skills/next-task/SKILL.md\n  \
                           create        .claude/skills/next-task/SKILL.md\n  \
                           update block  AGENTS.md\n  \
                           replace       .agenticforge/installed\n";

/// What `update` prints for [`project_with_older_entries`] when the project changed the skill.
const UPDATE_PLAN_CHANGED: &str = "Clients: claude-code\n\
                                   Plan:\n  \
                                   merge         .claude/rules/rust.md\n  \
                                   replace       .agents/skills/next-task/SKILL.md  (changed \
                                   since Agenticforge wrote it)\n  \
                                   create        .claude/skills/next-task/SKILL.md\n  \
                                   update block  AGENTS.md\n  \
                                   replace       .agenticforge/installed\n";

/// What `update --yes` prints to standard error when the project changed the skill, as
/// `docs/cli.md` shows it.
const UPDATE_CHANGED_ERROR: &str = "error: \".agents/skills/next-task/SKILL.md\" changed since \
                                    Agenticforge wrote it\n\
                                    Nothing was written. Pass `--force` to replace your changes \
                                    with the new version, or leave its entry's number out, then \
                                    run the command again.\n";

/// Checks that the project holds `next-task` and `rust` at this binary's commit, with the values
/// the project filled in kept in `rust`, and that the record says so.
fn assert_updated(project: &TempProject) {
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    let skill = catalog::find(33).unwrap().main_file().unwrap().text;
    let updated = project.read(".claude/rules/rust.md");
    assert_eq!(
        updated,
        install::merge_rule(&filled(OLD_RUST), rule).unwrap().text
    );
    // Each of the 14 values the first text had keeps what the project filled in, the value
    // Doctrina added since keeps its placeholder, and the general text is the new one.
    assert_eq!(filled(OLD_RUST).matches(":** [FILLED").count(), 14);
    assert_eq!(updated.matches(":** [FILLED").count(), 14);
    assert!(updated.contains("\n- **Languages:** [FILL IN"), "{updated}");
    assert_eq!(install::general_hash(&updated), install::general_hash(rule));
    assert_eq!(project.read(".agents/skills/next-task/SKILL.md"), skill);
    assert_eq!(project.read(".claude/skills/next-task/SKILL.md"), skill);
    assert!(project.read("AGENTS.md").starts_with(FIXTURE_AGENTS));
    assert_eq!(project.read("CLAUDE.md"), FIXTURE_CLAUDE);
    assert_record_hashes(project);
    let record = project.read(".agenticforge/installed");
    assert!(!record.contains(OLD_COMMIT), "{record}");
    assert!(record.contains("\nclients claude-code\n"), "{record}");
}

#[test]
fn update_keeps_the_values_of_an_older_rule_and_exits_with_0() {
    let project = project_with_older_entries(OLD_SKILL);
    assert_output(
        &agenticforge_in(&project, &["update", "--yes"]),
        Exit::Success,
        &format!("{UPDATE_PLAN}Done.\n"),
        "",
    );
    assert_updated(&project);
    assert_output(
        &agenticforge_in(&project, &["update", "--yes"]),
        Exit::Success,
        "Nothing to update: the installed entries are up to date.\n",
        "",
    );
}

#[test]
fn update_exits_with_3_and_writes_nothing_when_a_skill_was_changed() {
    let project = project_with_older_entries("# The project's own next-task\n");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["update", "--yes"]),
        Exit::Refused,
        UPDATE_PLAN_CHANGED,
        UPDATE_CHANGED_ERROR,
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn update_with_force_replaces_a_changed_skill_and_exits_with_0() {
    let project = project_with_older_entries("# The project's own next-task\n");
    assert_output(
        &agenticforge_in(&project, &["update", "--yes", "--force"]),
        Exit::Success,
        &format!("{UPDATE_PLAN_CHANGED}Done.\n"),
        "",
    );
    assert_updated(&project);
}

#[test]
fn update_without_yes_exits_with_4_and_writes_nothing_when_no_one_can_be_asked() {
    let project = project_with_older_entries(OLD_SKILL);
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["update"]),
        Exit::Declined,
        UPDATE_PLAN,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn update_after_add_has_nothing_to_update_and_exits_with_0() {
    let project = TempProject::from_fixture("claude-code");
    let first = agenticforge_in(&project, &["add", "19", "33", "--yes"]);
    assert_eq!(first.status.code(), Some(0));
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["update"]),
        Exit::Success,
        "Nothing to update: the installed entries are up to date.\n",
        "",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn update_examples_in_the_reference_are_what_the_binary_prints() {
    let reference = include_str!("../docs/cli.md");
    assert!(
        reference.contains(&format!("```text\n{UPDATE_PLAN}```\n")),
        "docs/cli.md lacks the plan of `update`"
    );
    assert!(
        reference.contains(&format!("```text\n{UPDATE_CHANGED_ERROR}```\n")),
        "docs/cli.md lacks the error of `update`"
    );
}

/// What `remove 33` prints for the fixture project after `add 19 33`, before it asks or writes,
/// as `docs/cli.md` shows it.
const REMOVE_PLAN: &str = "Clients: claude-code\n\
                           Plan:\n  \
                           remove        .agents/skills/next-task/SKILL.md\n  \
                           remove        .claude/skills/next-task/SKILL.md\n  \
                           update block  AGENTS.md\n  \
                           replace       .agenticforge/installed\n";

/// What `remove 19` prints for the fixture project after `add 19`, once the project filled in the
/// rule's values.
const REMOVE_PLAN_CHANGED: &str = "Clients: claude-code\n\
                                   Plan:\n  \
                                   remove        .claude/rules/rust.md  (changed since \
                                   Agenticforge wrote it)\n  \
                                   update block  AGENTS.md\n  \
                                   replace       .agenticforge/installed\n";

/// What `remove 19 --yes` prints to standard error when the project filled in the rule's values,
/// as `docs/cli.md` shows it.
const REMOVE_CHANGED_ERROR: &str = "error: \".claude/rules/rust.md\" changed since Agenticforge \
                                    wrote it\n\
                                    Nothing was written. Copy what you need from the file, then \
                                    pass `--force` to remove it, or leave its entry's number out, \
                                    then run the command again.\n";

/// A copy of the fixture project in which `add` installed `numbers`.
fn project_with(numbers: &str) -> TempProject {
    let project = TempProject::from_fixture("claude-code");
    let output = agenticforge_in(&project, &["add", numbers, "--yes"]);
    assert_eq!(output.status.code(), Some(0));
    project
}

/// A copy of the fixture project with `rust` installed and its values filled in.
fn project_with_a_filled_in_rule() -> TempProject {
    let project = project_with("19");
    let rule = catalog::find(19).unwrap().main_file().unwrap().text;
    project.write(".claude/rules/rust.md", &filled(rule));
    project
}

#[test]
fn remove_deletes_the_files_the_record_lists_and_updates_the_block_and_the_record() {
    let project = project_with("19,33");
    assert_output(
        &agenticforge_in(&project, &["remove", "33", "--yes"]),
        Exit::Success,
        &format!("{REMOVE_PLAN}Done.\n"),
        "",
    );
    // The files left, the block, and the record are what adding `rust` alone writes.
    assert_eq!(project.contents(), project_with("19").contents());
    assert!(project.read("AGENTS.md").starts_with(FIXTURE_AGENTS));
    assert_record_hashes(&project);
    // The skill's folders stay, empty.
    assert!(project.path(".agents/skills/next-task").is_dir());
    assert!(project.path(".claude/skills/next-task").is_dir());
}

#[test]
fn remove_exits_with_3_and_writes_nothing_when_a_file_was_changed() {
    let project = project_with_a_filled_in_rule();
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["remove", "19", "--yes"]),
        Exit::Refused,
        REMOVE_PLAN_CHANGED,
        REMOVE_CHANGED_ERROR,
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn remove_with_force_deletes_a_changed_file_and_exits_with_0() {
    let project = project_with_a_filled_in_rule();
    assert_output(
        &agenticforge_in(&project, &["remove", "19", "--yes", "--force"]),
        Exit::Success,
        &format!("{REMOVE_PLAN_CHANGED}Done.\n"),
        "",
    );
    assert_eq!(
        project.files(),
        [".agenticforge/installed", "AGENTS.md", "CLAUDE.md"]
    );
    let agents = project.read("AGENTS.md");
    assert!(agents.starts_with(FIXTURE_AGENTS), "{agents}");
    assert!(agents.contains("\nNothing is installed.\n"), "{agents}");
    assert_eq!(project.read("CLAUDE.md"), FIXTURE_CLAUDE);
    let record = project.read(".agenticforge/installed");
    assert_eq!(
        record
            .lines()
            .filter(|line| !line.starts_with('#'))
            .collect::<Vec<_>>(),
        ["clients claude-code"]
    );
}

#[test]
fn remove_without_yes_exits_with_4_and_writes_nothing_when_no_one_can_be_asked() {
    let project = project_with("19,33");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["remove", "33"]),
        Exit::Declined,
        REMOVE_PLAN,
        "error: nothing was written, because no one can be asked: standard input or standard \
         output isn't a terminal\n\
         Pass `--yes` to apply the plan without asking.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn remove_with_an_unknown_number_exits_with_2_and_writes_nothing() {
    let project = project_with("19");
    let before = project.contents();
    assert_output(
        &agenticforge_in(&project, &["remove", "19", "9999", "--yes"]),
        Exit::Usage,
        "",
        "error: no entry has the number 9999\n\
         Run `agenticforge list` to see the number of each entry.\n",
    );
    assert_eq!(project.contents(), before);
}

#[test]
fn remove_examples_in_the_reference_are_what_the_binary_prints() {
    let reference = include_str!("../docs/cli.md");
    assert!(
        reference.contains(&format!("```text\n{REMOVE_PLAN}```\n")),
        "docs/cli.md lacks the plan of `remove`"
    );
    assert!(
        reference.contains(&format!("```text\n{REMOVE_CHANGED_ERROR}```\n")),
        "docs/cli.md lacks the error of `remove`"
    );
}

/// Each server built into the binary, one for each module that has one, answers
/// `server/discover` on standard output, with nothing else there, and exits with 0 when standard
/// input closes. `tests/mcp.rs` holds whole conversations with each of them.
#[test]
fn every_built_in_server_answers_on_standard_output_and_exits_when_input_closes() {
    let discover = concat!(
        r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":"#,
        r#"{"io.modelcontextprotocol/protocolVersion":"2026-07-28","#,
        r#""io.modelcontextprotocol/clientCapabilities":{}}}}"#,
        "\n",
    );
    // So the loop below runs at least once.
    assert!(catalog::servers().any(|server| server.name == "doctrina"));
    for server in catalog::servers() {
        let mut child = Command::new(env!("CARGO_BIN_EXE_agenticforge"))
            .args(["mcp", server.name])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // Dropping standard input after the write closes it, which ends the server.
        child
            .stdin
            .take()
            .unwrap()
            .write_all(discover.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", server.name);
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "{}",
            server.name
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        let expected_info = format!(
            r#""io.modelcontextprotocol/serverInfo":{{"name":"{}","version":"{}"}}"#,
            server.name, server.version
        );
        assert_eq!(stdout.lines().count(), 1, "{stdout}");
        assert!(
            stdout.starts_with(r#"{"jsonrpc":"2.0","id":1,"result":{"#),
            "{stdout}"
        );
        assert!(stdout.contains(&expected_info), "{stdout}");
    }
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf8_exits_with_2_without_panicking() {
    use std::os::unix::ffi::OsStringExt;

    assert_output(
        &agenticforge(&[OsString::from_vec(vec![b'x', 0xFF])]),
        Exit::Usage,
        "",
        "error: unknown command \"x\u{FFFD}\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

#[cfg(windows)]
#[test]
fn an_argument_that_is_not_utf16_exits_with_2_without_panicking() {
    use std::os::windows::ffi::OsStringExt;

    assert_output(
        &agenticforge(&[OsString::from_wide(&[u16::from(b'x'), 0xD800])]),
        Exit::Usage,
        "",
        "error: unknown command \"x\u{FFFD}\"\n\
         Run `agenticforge --help` to see how to use it.\n",
    );
}

/// `/dev/full` accepts the open and fails every write with "No space left on device", which only
/// Linux provides.
#[cfg(target_os = "linux")]
#[test]
fn a_standard_output_that_fails_exits_with_1() {
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_agenticforge"))
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(full)
        .output()
        .unwrap();
    assert_output(
        &output,
        Exit::Failure,
        "",
        "error: couldn't write to standard output: No space left on device (os error 28)\n\
         Check where standard output goes: the pipe may have closed, or the disk may be full.\n",
    );
}
