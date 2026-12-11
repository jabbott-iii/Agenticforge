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

//! The smoke test of a built binary, as "Build" in `docs/subsystems/release.md` describes: a few
//! runs that show the binary starts on its target and answers, before it goes into an archive.
//!
//! Each run starts in an empty folder, so a binary that read a file by a relative path, instead
//! of carrying it, would fail there (`docs/03-platforms.md`, "The binary needs no files outside
//! itself").

use std::path::Path;
use std::process::Command;

use agenticforge::formats::json::{self, Value};

use super::{Error, Programs, Target};
use crate::repo::CommandError;

/// What messages call the run that prints the version.
pub(super) const VERSION: &str = "agenticforge --version";

/// What messages call the run that lists the catalog.
pub(super) const LIST: &str = "agenticforge list";

/// What messages call the MCP conversation.
pub(super) const MCP: &str = "agenticforge mcp doctrina";

/// What the MCP conversation sends, one message to a line: `initialize`, the `initialized`
/// notification, and `tools/list` (MCP-SPEC in `docs/specs.md`). The end of standard input then
/// ends the server.
pub(super) const CONVERSATION: &str = concat!(
    r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","#,
    r#""capabilities":{},"clientInfo":{"name":"cargo-xtask-release-build","version":"0"}}}"#,
    "\n",
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    "\n",
    r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
    "\n",
);

/// What the MCP conversation must answer.
const ANSWERS: &str = "an `initialize` result from `doctrina`, then a `tools/list` result with \
                       at least one tool, one message to a line";

/// The most characters of a run's output that a message quotes.
const QUOTE: usize = 120;

/// Runs the smoke test of `binary`, built for `target`, in `folder`, which is empty: `--version`
/// must start with `agenticforge <version>`, `list` with `Rules:`, and, for a Linux target, a
/// conversation with the `doctrina` MCP server must answer it. Every run must exit with code 0.
///
/// # Errors
///
/// - [`Error::Command`] for a run that can't start, fails, or prints text that isn't UTF-8.
/// - [`Error::Smoke`] for a run that printed something else.
pub(super) fn test(
    programs: &mut dyn Programs,
    binary: &Path,
    folder: &Path,
    version: &str,
    target: Target,
) -> Result<(), Error> {
    let printed = run(programs, VERSION, binary, folder, &["--version"], "")?;
    first_line(VERSION, &printed, &format!("agenticforge {version}"))?;
    let printed = run(programs, LIST, binary, folder, &["list"], "")?;
    first_line(LIST, &printed, "Rules:")?;
    if target.is_linux() {
        let printed = run(
            programs,
            MCP,
            binary,
            folder,
            &["mcp", "doctrina"],
            CONVERSATION,
        )?;
        conversation(&printed)?;
    }
    Ok(())
}

/// Runs `binary` with `args` in `folder`, with `input` on standard input, and returns what it
/// printed on standard output.
fn run(
    programs: &mut dyn Programs,
    name: &'static str,
    binary: &Path,
    folder: &Path,
    args: &[&str],
    input: &str,
) -> Result<String, Error> {
    let mut command = Command::new(binary);
    command.args(args).current_dir(folder);
    let printed = programs.output(name, &mut command, input.as_bytes())?;
    String::from_utf8(printed).map_err(|_| Error::Command(CommandError::NotUtf8 { command: name }))
}

/// Checks that the first line of `printed`, what the run `name` printed, is `expected`.
fn first_line(name: &'static str, printed: &str, expected: &str) -> Result<(), Error> {
    let first = printed.lines().next().unwrap_or_default();
    if first == expected {
        Ok(())
    } else {
        Err(Error::Smoke {
            run: name,
            expected: format!("`{expected}` on its first line"),
            found: format!("`{}`", quote(first)),
        })
    }
}

/// Checks the answers of the MCP conversation in `printed`: the `initialize` result, with
/// `doctrina` as the server's name, then a `tools/list` result with at least one tool.
fn conversation(printed: &str) -> Result<(), Error> {
    let fail = |found: String| Error::Smoke {
        run: MCP,
        expected: ANSWERS.to_owned(),
        found,
    };
    let lines: Vec<&str> = printed.lines().collect();
    let [initialize, tools] = lines.as_slice() else {
        return Err(fail(format!("{} lines", lines.len())));
    };
    let result = |line: &str, id: u64| {
        json::parse(line.as_bytes())
            .ok()
            .filter(|message| message.get("id").and_then(Value::as_u64) == Some(id))
            .and_then(|message| message.get("result").cloned())
    };
    let server = result(initialize, 0).and_then(|result| {
        result
            .get("serverInfo")
            .and_then(|info| info.get("name"))
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if server.as_deref() != Some("doctrina") {
        return Err(fail(format!("`{}` first", quote(initialize))));
    }
    let listed = result(tools, 1).and_then(|result| {
        result
            .get("tools")
            .and_then(Value::as_array)
            .map(<[_]>::len)
    });
    if listed.is_none_or(|count| count == 0) {
        return Err(fail(format!("`{}` second", quote(tools))));
    }
    Ok(())
}

/// `text`, cut to its first [`QUOTE`] characters with `…` after them.
fn quote(text: &str) -> String {
    let mut chars = text.chars();
    let quoted: String = chars.by_ref().take(QUOTE).collect();
    if chars.next().is_some() {
        format!("{quoted}…")
    } else {
        quoted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INITIALIZED: &str = r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"doctrina","version":"0.1.1"}}}"#;

    const TOOLS: &str = r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"list_entries"}]}}"#;

    fn smoke(found: &str) -> Error {
        Error::Smoke {
            run: MCP,
            expected: ANSWERS.to_owned(),
            found: found.to_owned(),
        }
    }

    #[test]
    fn accepts_the_answers_of_doctrina() {
        assert_eq!(conversation(&format!("{INITIALIZED}\n{TOOLS}\n")), Ok(()));
    }

    #[test]
    fn refuses_a_conversation_with_another_number_of_answers() {
        assert_eq!(conversation(""), Err(smoke("0 lines")));
        assert_eq!(
            conversation(&format!("{INITIALIZED}\n{TOOLS}\n{TOOLS}\n")),
            Err(smoke("3 lines"))
        );
    }

    #[test]
    fn refuses_a_first_answer_that_is_not_doctrinas_initialize_result() {
        let other = INITIALIZED.replace("doctrina", "roadmap");
        let wrong_id = INITIALIZED.replace(r#""id":0"#, r#""id":7"#);
        let error = r#"{"jsonrpc":"2.0","id":0,"error":{"code":-32600,"message":"no"}}"#;
        for first in ["not json", other.as_str(), wrong_id.as_str(), error] {
            assert_eq!(
                conversation(&format!("{first}\n{TOOLS}\n")),
                Err(smoke(&format!("`{}` first", quote(first))))
            );
        }
    }

    #[test]
    fn refuses_a_second_answer_without_a_tool() {
        let empty = r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[]}}"#;
        let not_a_list = r#"{"jsonrpc":"2.0","id":1,"result":{"tools":{}}}"#;
        let wrong_id = TOOLS.replace(r#""id":1"#, r#""id":0"#);
        for second in [empty, not_a_list, wrong_id.as_str()] {
            assert_eq!(
                conversation(&format!("{INITIALIZED}\n{second}\n")),
                Err(smoke(&format!("`{second}` second")))
            );
        }
    }

    #[test]
    fn checks_the_whole_first_line() {
        assert_eq!(first_line(LIST, "Rules:\n  1  android\n", "Rules:"), Ok(()));
        assert_eq!(
            first_line(LIST, "Rules: none\n", "Rules:"),
            Err(Error::Smoke {
                run: LIST,
                expected: "`Rules:` on its first line".to_owned(),
                found: "`Rules: none`".to_owned(),
            })
        );
        assert_eq!(
            first_line(VERSION, "", "agenticforge 0.1.0"),
            Err(Error::Smoke {
                run: VERSION,
                expected: "`agenticforge 0.1.0` on its first line".to_owned(),
                found: "``".to_owned(),
            })
        );
    }

    #[test]
    fn quotes_at_most_120_characters() {
        let exact = "é".repeat(QUOTE);
        assert_eq!(quote(&exact), exact);
        assert_eq!(quote(&format!("{exact}x")), format!("{exact}…"));
    }
}
