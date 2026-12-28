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

//! MCP conversation tests: scripted messages for each protocol version, with exactly the responses
//! expected back.
//!
//! Most send them to a fixture server through `mcp::serve`, with the input and output a client
//! would see, so the runtime's every answer is checked on tools made for the test. The last ones
//! start the built binary as a client does, as `agenticforge mcp doctrina`,
//! `agenticforge mcp roadmap`, and `agenticforge mcp security-reviewer`, and talk to each server in
//! each protocol version. `roadmap` reads the fixture projects `tests/fixtures/projects/roadmap/`
//! and `roadmap-decisions/`, one for each layout of decision records, and this repository.
//! `security-reviewer` searches the same two fixture projects, which hold no credential;
//! `tests/cli.rs` has it search a project that does.

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use agenticforge::catalog::{self, Kind};
use agenticforge::formats::json::{self, Value};
use agenticforge::mcp::{self, Args, Context, Server, Tool, ToolError};

/// Returns its `text` argument, or an error when there is none.
fn echo(_: &Context, args: &Args) -> Result<String, ToolError> {
    match args.get("text") {
        Some(Value::String(text)) => Ok(text.clone()),
        _ => Err(ToolError::new("\"text\" must be a string")),
    }
}

/// The names of its arguments, joined with commas. It can't fail.
fn names(args: &Args) -> String {
    args.names().collect::<Vec<_>>().join(",")
}

const FIXTURE: Server = Server {
    name: "fixture",
    version: "1.2.3",
    tools: &[
        Tool {
            name: "echo",
            description: "Returns its text",
            input_schema: r#"{"type": "object", "properties": {"text": {"type": "string"}}, "required": ["text"]}"#,
            call: echo,
        },
        Tool {
            name: "names",
            description: "Lists the names of its arguments",
            input_schema: r#"{"type": "object"}"#,
            call: |_, args| Ok(names(args)),
        },
        Tool {
            name: "root",
            description: "Gives the project root it was served with",
            input_schema: r#"{"type": "object"}"#,
            call: |context, _| Ok(context.root().display().to_string()),
        },
    ],
};

/// The project root that `converse` serves `FIXTURE` with.
const ROOT: &str = "fixture-root";

/// How `FIXTURE`'s tools are listed.
const TOOLS: &str = concat!(
    r#"[{"name":"echo","description":"Returns its text","#,
    r#""inputSchema":{"type":"object","properties":{"text":{"type":"string"}},"required":["text"]},"#,
    r#""annotations":{"readOnlyHint":true}},"#,
    r#"{"name":"names","description":"Lists the names of its arguments","#,
    r#""inputSchema":{"type":"object"},"annotations":{"readOnlyHint":true}},"#,
    r#"{"name":"root","description":"Gives the project root it was served with","#,
    r#""inputSchema":{"type":"object"},"annotations":{"readOnlyHint":true}}]"#,
);

/// The `_meta` of a 2026-07-28 request.
const META: &str = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;

/// The `_meta` of a 2026-07-28 result from `FIXTURE`.
const SERVER_META: &str =
    r#""_meta":{"io.modelcontextprotocol/serverInfo":{"name":"fixture","version":"1.2.3"}}"#;

/// The 2025-11-25 handshake.
const INITIALIZE: &str = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#;

/// The answer to `INITIALIZE`.
const INITIALIZED: &str = r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1.2.3"}}}"#;

/// Sends `input` to `FIXTURE`, served with the root `ROOT`, and returns each line it wrote.
/// Checks that `serve` returned when the input ended, and that every line is a whole JSON-RPC
/// message.
fn converse(input: &str) -> Vec<String> {
    let mut output = Vec::new();
    mcp::serve(&FIXTURE, &Context::new(ROOT), input.as_bytes(), &mut output).unwrap();
    lines_of(output)
}

/// Each line of `output`, checking that every line is a whole JSON-RPC message.
fn lines_of(output: Vec<u8>) -> Vec<String> {
    let text = String::from_utf8(output).unwrap();
    assert!(text.is_empty() || text.ends_with('\n'), "{text:?}");
    let lines: Vec<String> = text.split_terminator('\n').map(str::to_owned).collect();
    for line in &lines {
        let message = json::parse(line.as_bytes()).unwrap();
        assert_eq!(
            message.get("jsonrpc").and_then(Value::as_str),
            Some("2.0"),
            "{line}"
        );
    }
    lines
}

/// The messages, each on a line of its own.
fn messages(lines: &[&str]) -> String {
    lines.iter().flat_map(|line| [*line, "\n"]).collect()
}

/// A request with `id`, `method`, and the members of its `params`, written as JSON text.
fn request(id: u32, method: &str, params: &str) -> String {
    format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{{{params}}}}}"#)
}

/// The response to request `id` with `result`.
fn result(id: u32, result: &str) -> String {
    format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{result}}}"#)
}

/// The error response to request `id`, or to a message with no readable `id` when `id` is
/// `"null"`.
fn error(id: &str, code: i64, message: &str) -> String {
    let message = json::to_string_compact(&Value::from(message));
    format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":{code},"message":{message}}}}}"#)
}

/// The 2025-11-25 result of a call whose text is `text`.
fn called(text: &str, is_error: bool) -> String {
    let text = json::to_string_compact(&Value::from(text));
    format!(r#"{{"content":[{{"type":"text","text":{text}}}],"isError":{is_error}}}"#)
}

/// The 2026-07-28 result of a call to `FIXTURE` whose text is `text`.
fn called_stateless(text: &str, is_error: bool) -> String {
    called_stateless_by(SERVER_META, text, is_error)
}

/// The 2026-07-28 result of a call whose text is `text`, from the server whose `_meta` is
/// `server_meta`.
fn called_stateless_by(server_meta: &str, text: &str, is_error: bool) -> String {
    let text = json::to_string_compact(&Value::from(text));
    format!(
        r#"{{"resultType":"complete","content":[{{"type":"text","text":{text}}}],"isError":{is_error},{server_meta}}}"#
    )
}

#[test]
fn a_2025_11_25_conversation_gets_exactly_the_expected_responses() {
    let input = messages(&[
        INITIALIZE,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        &request(1, "tools/list", ""),
        &request(
            2,
            "tools/call",
            r#""name":"echo","arguments":{"text":"hi\nthere"}"#,
        ),
        &request(3, "tools/call", r#""name":"echo","arguments":{}"#),
        &request(4, "tools/call", r#""name":"names""#),
        &request(5, "ping", ""),
        r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":5}}"#,
    ]);
    assert_eq!(
        converse(&input),
        [
            INITIALIZED.to_owned(),
            result(1, &format!(r#"{{"tools":{TOOLS}}}"#)),
            result(2, &called("hi\nthere", false)),
            result(3, &called("\"text\" must be a string", true)),
            result(4, &called("", false)),
            result(5, "{}"),
        ]
    );
}

#[test]
fn each_tool_gets_the_context_the_server_was_served_with_in_both_versions() {
    let input = messages(&[
        INITIALIZE,
        &request(1, "tools/call", r#""name":"root""#),
        &request(2, "tools/call", &format!(r#""name":"root",{META}"#)),
    ]);
    assert_eq!(
        converse(&input),
        [
            INITIALIZED.to_owned(),
            result(1, &called(ROOT, false)),
            result(2, &called_stateless(ROOT, false)),
        ]
    );
}

#[test]
fn a_2026_07_28_conversation_gets_exactly_the_expected_responses() {
    let input = messages(&[
        &request(1, "server/discover", META),
        &request(2, "tools/list", META),
        &request(
            3,
            "tools/call",
            &format!(r#""name":"echo","arguments":{{"text":"hi"}},{META}"#),
        ),
        &request(4, "tools/call", &format!(r#""name":"echo",{META}"#)),
        &request(
            5,
            "tools/call",
            &format!(r#""name":"names","arguments":{{"b":1,"a":2}},{META}"#),
        ),
        r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":5}}"#,
    ]);
    assert_eq!(
        converse(&input),
        [
            result(
                1,
                &format!(
                    r#"{{"resultType":"complete","supportedVersions":["2026-07-28","2025-11-25"],"capabilities":{{"tools":{{}}}},"ttlMs":3600000,"cacheScope":"public",{SERVER_META}}}"#
                )
            ),
            result(
                2,
                &format!(
                    r#"{{"resultType":"complete","tools":{TOOLS},"ttlMs":3600000,"cacheScope":"public",{SERVER_META}}}"#
                )
            ),
            result(3, &called_stateless("hi", false)),
            result(4, &called_stateless("\"text\" must be a string", true)),
            result(5, &called_stateless("b,a", false)),
        ]
    );
}

#[test]
fn initialize_answers_2025_11_25_whatever_version_the_client_asks_for() {
    // Codex asks for 2025-06-18 unless told otherwise, and accepts the version that comes back.
    for asked in ["2025-11-25", "2025-06-18", "2026-07-28", "1900-01-01"] {
        let input = messages(&[&request(
            7,
            "initialize",
            &format!(r#""protocolVersion":"{asked}","capabilities":{{}}"#),
        )]);
        assert_eq!(
            converse(&input),
            [result(
                7,
                r#"{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"fixture","version":"1.2.3"}}"#
            )],
            "{asked}"
        );
    }
}

#[test]
fn the_tools_wait_for_initialize_without_a_protocol_version_in_meta() {
    let input = messages(&[
        &request(1, "tools/list", ""),
        &request(2, "tools/call", r#""name":"echo""#),
        &request(3, "ping", ""),
        INITIALIZE,
        &request(4, "tools/call", r#""name":"names""#),
    ]);
    let wait = |method: &str| {
        format!(
            "Invalid Request: send \"initialize\" before \"{method}\", or name the protocol \
             version in \"_meta\""
        )
    };
    assert_eq!(
        converse(&input),
        [
            error("1", -32600, &wait("tools/list")),
            error("2", -32600, &wait("tools/call")),
            result(3, "{}"),
            INITIALIZED.to_owned(),
            result(4, &called("", false)),
        ]
    );
}

#[test]
fn initialize_without_a_protocol_version_is_refused_and_changes_nothing() {
    let input = messages(&[
        &request(1, "initialize", r#""capabilities":{}"#),
        &request(2, "initialize", r#""protocolVersion":20251125"#),
        &request(3, "tools/list", ""),
    ]);
    assert_eq!(
        converse(&input),
        [
            error(
                "1",
                -32602,
                "Invalid params: \"protocolVersion\" must be a string"
            ),
            error(
                "2",
                -32602,
                "Invalid params: \"protocolVersion\" must be a string"
            ),
            error(
                "3",
                -32600,
                "Invalid Request: send \"initialize\" before \"tools/list\", or name the \
                 protocol version in \"_meta\""
            ),
        ]
    );
}

#[test]
fn a_second_initialize_is_refused() {
    let input = messages(&[INITIALIZE, INITIALIZE]);
    assert_eq!(
        converse(&input),
        [
            INITIALIZED.to_owned(),
            error(
                "0",
                -32600,
                "Invalid Request: the session is already initialized"
            ),
        ]
    );
}

#[test]
fn both_versions_are_served_on_one_connection() {
    let input = messages(&[
        &request(
            1,
            "tools/call",
            &format!(r#""name":"echo","arguments":{{"text":"new"}},{META}"#),
        ),
        &request(2, "tools/list", ""),
        INITIALIZE,
        &request(
            3,
            "tools/call",
            r#""name":"echo","arguments":{"text":"old"}"#,
        ),
        &request(
            4,
            "tools/call",
            &format!(r#""name":"echo","arguments":{{"text":"new"}},{META}"#),
        ),
    ]);
    assert_eq!(
        converse(&input),
        [
            result(1, &called_stateless("new", false)),
            error(
                "2",
                -32600,
                "Invalid Request: send \"initialize\" before \"tools/list\", or name the \
                 protocol version in \"_meta\""
            ),
            INITIALIZED.to_owned(),
            result(3, &called("old", false)),
            result(4, &called_stateless("new", false)),
        ]
    );
}

#[test]
fn methods_of_the_other_version_are_not_found_or_need_meta() {
    let input = messages(&[
        &request(1, "ping", META),
        &request(
            2,
            "initialize",
            &format!(r#""protocolVersion":"2025-11-25",{META}"#),
        ),
        &request(3, "server/discover", ""),
    ]);
    assert_eq!(
        converse(&input),
        [
            error("1", -32601, "Method not found: ping"),
            error("2", -32601, "Method not found: initialize"),
            error(
                "3",
                -32602,
                "Invalid params: \"_meta\" must name the protocol version in \
                 \"io.modelcontextprotocol/protocolVersion\""
            ),
        ]
    );
}

#[test]
fn an_unknown_method_is_not_found_in_both_versions() {
    let input = messages(&[
        INITIALIZE,
        &request(1, "resources/list", ""),
        &request(2, "resources/list", META),
        &request(3, "", ""),
    ]);
    assert_eq!(
        converse(&input),
        [
            INITIALIZED.to_owned(),
            error("1", -32601, "Method not found: resources/list"),
            error("2", -32601, "Method not found: resources/list"),
            error("3", -32601, "Method not found: "),
        ]
    );
}

#[test]
fn an_unsupported_protocol_version_gets_the_supported_ones() {
    for requested in ["1900-01-01", "2025-11-25", ""] {
        let input = messages(&[&request(
            1,
            "tools/list",
            &format!(
                r#""_meta":{{"io.modelcontextprotocol/protocolVersion":"{requested}","io.modelcontextprotocol/clientCapabilities":{{}}}}"#
            ),
        )]);
        assert_eq!(
            converse(&input),
            [format!(
                r#"{{"jsonrpc":"2.0","id":1,"error":{{"code":-32022,"message":"Unsupported protocol version","data":{{"supported":["2026-07-28","2025-11-25"],"requested":"{requested}"}}}}}}"#
            )],
            "{requested:?}"
        );
    }
}

#[test]
fn wrong_meta_fields_are_invalid_params() {
    let cases = [
        (
            r#""_meta":[]"#,
            "Invalid params: \"_meta\" must be an object",
        ),
        (
            r#""_meta":{"io.modelcontextprotocol/protocolVersion":20260728,"io.modelcontextprotocol/clientCapabilities":{}}"#,
            "Invalid params: \"io.modelcontextprotocol/protocolVersion\" must be a string",
        ),
        (
            r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}"#,
            "Invalid params: \"_meta\" must hold the client's capabilities in \
             \"io.modelcontextprotocol/clientCapabilities\"",
        ),
        (
            r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":null}"#,
            "Invalid params: \"io.modelcontextprotocol/clientCapabilities\" must be an object",
        ),
    ];
    for (params, message) in cases {
        let input = messages(&[&request(1, "server/discover", params)]);
        assert_eq!(converse(&input), [error("1", -32602, message)], "{params}");
    }
}

#[test]
fn meta_without_a_protocol_version_is_answered_in_2025_11_25() {
    let input = messages(&[
        &request(1, "tools/list", r#""_meta":{"progressToken":1}"#),
        INITIALIZE,
        &request(
            2,
            "tools/call",
            r#""name":"names","_meta":{"progressToken":1}"#,
        ),
    ]);
    assert_eq!(
        converse(&input),
        [
            error(
                "1",
                -32600,
                "Invalid Request: send \"initialize\" before \"tools/list\", or name the \
                 protocol version in \"_meta\""
            ),
            INITIALIZED.to_owned(),
            result(2, &called("", false)),
        ]
    );
}

#[test]
fn a_call_without_a_known_tool_or_with_wrong_arguments_is_invalid_params() {
    let input = messages(&[
        INITIALIZE,
        &request(1, "tools/call", ""),
        &request(2, "tools/call", r#""name":7"#),
        &request(3, "tools/call", r#""name":"nope""#),
        &request(4, "tools/call", r#""name":"ECHO""#),
        &request(5, "tools/call", r#""name":"echo","arguments":["hi"]"#),
        &request(6, "tools/call", &format!(r#""name":"nope",{META}"#)),
    ]);
    assert_eq!(
        converse(&input),
        [
            INITIALIZED.to_owned(),
            error("1", -32602, "Invalid params: \"name\" must be a string"),
            error("2", -32602, "Invalid params: \"name\" must be a string"),
            error("3", -32602, "Unknown tool: nope"),
            error("4", -32602, "Unknown tool: ECHO"),
            error(
                "5",
                -32602,
                "Invalid params: \"arguments\" must be an object"
            ),
            error("6", -32602, "Unknown tool: nope"),
        ]
    );
}

#[test]
fn a_response_carries_the_request_s_id_exactly() {
    let input = messages(&[
        r#"{"jsonrpc":"2.0","id":"a-1","method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":-9223372036854775808,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":18446744073709551615,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":"","method":"ping"}"#,
    ]);
    assert_eq!(
        converse(&input),
        [
            r#"{"jsonrpc":"2.0","id":"a-1","result":{}}"#,
            r#"{"jsonrpc":"2.0","id":-9223372036854775808,"result":{}}"#,
            r#"{"jsonrpc":"2.0","id":18446744073709551615,"result":{}}"#,
            r#"{"jsonrpc":"2.0","id":"","result":{}}"#,
        ]
    );
}

#[test]
fn a_line_over_the_limit_gets_an_error_and_the_server_keeps_running() {
    let input = format!(
        "{}\n{}",
        "x".repeat(2 * 1024 * 1024),
        messages(&[&request(1, "ping", "")])
    );
    assert_eq!(
        converse(&input),
        [
            error(
                "null",
                -32600,
                "Invalid Request: the message is longer than 1048576 bytes"
            ),
            result(1, "{}"),
        ]
    );
}

#[test]
fn a_message_of_exactly_the_limit_is_answered_and_one_byte_more_is_not() {
    let ping = request(1, "ping", "");
    let padded = |length: usize| format!("{ping}{}\n", " ".repeat(length - ping.len()));
    assert_eq!(converse(&padded(mcp::MAX_MESSAGE_BYTES)), [result(1, "{}")]);
    assert_eq!(
        converse(&padded(mcp::MAX_MESSAGE_BYTES + 1)),
        [error(
            "null",
            -32600,
            "Invalid Request: the message is longer than 1048576 bytes"
        )]
    );
}

#[test]
fn malformed_messages_get_errors_and_the_server_keeps_running() {
    let input = messages(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"ping""#,
        "not json",
        r#"[{"jsonrpc":"2.0","id":2,"method":"ping"}]"#,
        r#"{"jsonrpc":"2.0","id":3,"id":4,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#,
        r#"{"jsonrpc":"1.0","id":5,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":6,"method":"ping","params":[]}"#,
        &request(7, "ping", ""),
    ]);
    assert_eq!(
        converse(&input),
        [
            error(
                "null",
                -32700,
                "Parse error: the message isn't JSON at line 1, column 40: the text ends where \
                 `,` or `}` was expected"
            ),
            error(
                "null",
                -32700,
                "Parse error: the message isn't JSON at line 1, column 1: unknown word; the only bare \
                 words are `null`, `true` and `false`"
            ),
            error("null", -32600, "Invalid Request: batches aren't supported"),
            error(
                "null",
                -32700,
                "Parse error: an object has the key \"id\" twice"
            ),
            error(
                "null",
                -32600,
                "Invalid Request: the id must be a string or an integer"
            ),
            error("5", -32600, "Invalid Request: \"jsonrpc\" must be \"2.0\""),
            error("6", -32602, "Invalid params: params must be an object"),
            result(7, "{}"),
        ]
    );
}

#[test]
fn text_that_is_not_utf_8_gets_a_parse_error() {
    let mut input = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"pi\xffng\"}\n".to_vec();
    input.extend_from_slice(messages(&[&request(2, "ping", "")]).as_bytes());
    let mut output = Vec::new();
    mcp::serve(&FIXTURE, &Context::new(ROOT), &input[..], &mut output).unwrap();
    assert_eq!(
        String::from_utf8(output).unwrap(),
        messages(&[
            &error(
                "null",
                -32700,
                "Parse error: the message isn't UTF-8 at line 1, column 37"
            ),
            &result(2, "{}"),
        ])
    );
}

#[test]
fn notifications_and_responses_get_no_answer() {
    let input = messages(&[
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","method":"no/such/method","params":{"x":1}}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":{}}"#,
        r#"{"jsonrpc":"2.0","id":2,"error":{"code":-32601,"message":"Method not found"}}"#,
    ]);
    assert_eq!(converse(&input), Vec::<String>::new());
}

#[test]
fn blank_lines_are_skipped_and_line_endings_may_be_crlf() {
    let input = format!(
        "\n  \t\r\n{}\r\n\r\n{}",
        request(1, "ping", ""),
        request(2, "ping", "")
    );
    assert_eq!(converse(&input), [result(1, "{}"), result(2, "{}")]);
}

#[test]
fn the_server_returns_when_input_ends_mid_message() {
    assert_eq!(
        converse(r#"{"jsonrpc":"2.0","id":1,"#),
        [error(
            "null",
            -32700,
            "Parse error: the message isn't JSON at line 1, column 25: the text ends where a \
             string key was expected"
        )]
    );
    assert_eq!(converse(""), Vec::<String>::new());
}

#[test]
fn a_server_with_no_tools_lists_none() {
    const EMPTY: Server = Server {
        name: "empty",
        version: "0.0.1",
        tools: &[],
    };
    let input = messages(&[INITIALIZE, &request(1, "tools/list", "")]);
    let mut output = Vec::new();
    mcp::serve(&EMPTY, &Context::new(ROOT), input.as_bytes(), &mut output).unwrap();
    assert_eq!(
        String::from_utf8(output).unwrap(),
        messages(&[
            r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"empty","version":"0.0.1"}}}"#,
            &result(1, r#"{"tools":[]}"#),
        ])
    );
}

#[test]
fn a_server_whose_definition_is_wrong_reads_nothing() {
    const BROKEN: Server = Server {
        name: "broken",
        version: "0.0.1",
        tools: &[Tool {
            name: "echo",
            description: "",
            input_schema: r#"{"type": "string"}"#,
            call: echo,
        }],
    };
    let input = messages(&[&request(1, "ping", "")]);
    let mut reader = input.as_bytes();
    let mut output = Vec::new();
    let error = mcp::serve(&BROKEN, &Context::new(ROOT), &mut reader, &mut output).unwrap_err();
    assert!(
        matches!(
            error,
            mcp::Error::Server(mcp::ServerError::SchemaNotObject("echo"))
        ),
        "{error:?}"
    );
    assert_eq!(reader.len(), input.len());
    assert_eq!(output, Vec::<u8>::new());
}

/// How `doctrina` lists its tools: their names, descriptions, and input schemas are its public
/// API (`docs/05-release.md`, "The public API").
const DOCTRINA_TOOLS: &str = concat!(
    r#"[{"name":"list_entries","description":"Lists the rules and skills of Doctrina that this "#,
    r#"Agenticforge carries, one to a line: each one's number, kind, name, and summary. Give "#,
    r#"\"kind\" to list only the rules or only the skills.","#,
    r#""inputSchema":{"type":"object","properties":{"kind":{"type":"string","#,
    r#""enum":["rule","skill"],"description":"List only the entries of this kind"}}},"#,
    r#""annotations":{"readOnlyHint":true}},"#,
    r#"{"name":"get_entry","description":"Gives the whole text of one of Doctrina's rules or "#,
    r#"skills: a rule's Markdown file, or a skill's SKILL.md, front matter included. A skill "#,
    r#"with more files gives each one after a line \"==> <path> <==\". Name the entry by its "#,
    r#"\"number\" or its \"name\", as list_entries gives them, not both.","#,
    r#""inputSchema":{"type":"object","properties":{"number":{"type":"integer","#,
    r#""description":"The entry's number, such as 19"},"name":{"type":"string","#,
    r#""description":"The entry's name, such as \"rust\""}}},"#,
    r#""annotations":{"readOnlyHint":true}},"#,
    r#"{"name":"search","description":"Finds the rules and skills of Doctrina whose name or "#,
    r#"text contains \"query\", ignoring case. Gives each one as list_entries does, then up to "#,
    r#"5 of its matching lines, each with its file and line number.","#,
    r#""inputSchema":{"type":"object","properties":{"query":{"type":"string","#,
    r#""description":"The text to find within one line, 1 to 1000 characters"}},"#,
    r#""required":["query"]},"annotations":{"readOnlyHint":true}}]"#,
);

/// The `_meta` of a 2026-07-28 result from `doctrina`.
const DOCTRINA_META: &str =
    r#""_meta":{"io.modelcontextprotocol/serverInfo":{"name":"doctrina","version":"0.1.1"}}"#;

/// Starts the built binary as `agenticforge mcp <server>`, as a client does, sends it `input`,
/// closes its standard input, and returns each line it wrote. Checks that it exits with 0 and
/// writes nothing to standard error, and that every line is a whole JSON-RPC message.
fn converse_with_binary(server: &str, input: &str) -> Vec<String> {
    converse_with(
        Command::new(env!("CARGO_BIN_EXE_agenticforge")).args(["mcp", server]),
        input,
    )
}

/// Starts `command`, a run of the built binary, sends it `input`, closes its standard input, and
/// returns each line it wrote, with the checks of [`converse_with_binary`].
fn converse_with(command: &mut Command, input: &str) -> Vec<String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The input is far smaller than a pipe's buffer, so writing all of it before reading any
    // output can't block. Dropping standard input after the write closes it, which ends the
    // server.
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    lines_of(output.stdout)
}

#[test]
fn doctrina_answers_a_2025_11_25_conversation_through_the_binary() {
    let rust = catalog::find(19).unwrap().main_file().unwrap().text;
    // The last request ends in `\r\n`, as on Windows; the answers end in `\n` alone.
    let mut input = messages(&[
        INITIALIZE,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        &request(1, "tools/list", ""),
        &request(
            2,
            "tools/call",
            r#""name":"get_entry","arguments":{"number":19}"#,
        ),
        &request(
            3,
            "tools/call",
            r#""name":"get_entry","arguments":{"name":"no-such-rule"}"#,
        ),
        &request(
            4,
            "tools/call",
            r#""name":"search","arguments":{"query":""}"#,
        ),
        &request(5, "tools/call", r#""name":"search""#),
    ]);
    input.push_str(&request(6, "ping", ""));
    input.push_str("\r\n");
    assert_eq!(
        converse_with_binary("doctrina", &input),
        [
            r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"doctrina","version":"0.1.1"}}}"#.to_owned(),
            result(1, &format!(r#"{{"tools":{DOCTRINA_TOOLS}}}"#)),
            result(2, &called(rust, false)),
            result(
                3,
                &called(
                    "no rule or skill is named \"no-such-rule\"; call list_entries to see each \
                     name",
                    true
                )
            ),
            result(4, &called("\"query\" is empty; give the text to find", true)),
            result(5, &called("give the text to find as \"query\"", true)),
            result(6, "{}"),
        ]
    );
}

#[test]
fn doctrina_answers_a_2026_07_28_conversation_through_the_binary() {
    let mut skills = String::new();
    for entry in catalog::ENTRIES
        .iter()
        .filter(|entry| entry.kind == Kind::Skill)
    {
        writeln!(
            skills,
            "{} skill {}: {}",
            entry.number, entry.name, entry.summary
        )
        .unwrap();
    }
    let input = messages(&[
        &request(1, "server/discover", META),
        &request(2, "tools/list", META),
        &request(
            3,
            "tools/call",
            &format!(r#""name":"list_entries","arguments":{{"kind":"skill"}},{META}"#),
        ),
        &request(
            4,
            "tools/call",
            &format!(r#""name":"get_entry","arguments":{{"number":39}},{META}"#),
        ),
        &request(
            5,
            "tools/call",
            &format!(r#""name":"list_entries","arguments":{{"kind":"agent"}},{META}"#),
        ),
    ]);
    assert_eq!(
        converse_with_binary("doctrina", &input),
        [
            result(
                1,
                &format!(
                    r#"{{"resultType":"complete","supportedVersions":["2026-07-28","2025-11-25"],"capabilities":{{"tools":{{}}}},"ttlMs":3600000,"cacheScope":"public",{DOCTRINA_META}}}"#
                )
            ),
            result(
                2,
                &format!(
                    r#"{{"resultType":"complete","tools":{DOCTRINA_TOOLS},"ttlMs":3600000,"cacheScope":"public",{DOCTRINA_META}}}"#
                )
            ),
            result(3, &called_stateless_by(DOCTRINA_META, &skills, false)),
            result(
                4,
                &called_stateless_by(
                    DOCTRINA_META,
                    "number 39 is the mcp-server doctrina, not a rule or a skill; call \
                     list_entries to see each number",
                    true
                )
            ),
            result(
                5,
                &called_stateless_by(
                    DOCTRINA_META,
                    "\"kind\" must be \"rule\" or \"skill\"",
                    true
                )
            ),
        ]
    );
}

/// How `roadmap` lists its tools: their names, descriptions, and input schemas are its public API
/// (`docs/05-release.md`, "The public API").
const ROADMAP_TOOLS: &str = concat!(
    r#"[{"name":"next_task","description":"Gives the first task of the project's "#,
    r#"docs/roadmap.md that isn't ticked and whose Depends tasks are all ticked: its ID, its "#,
    r#"line, and its whole text. When no task is unblocked, says which tasks the first "#,
    r#"unticked one waits on.","#,
    r#""inputSchema":{"type":"object","additionalProperties":false},"#,
    r#""annotations":{"readOnlyHint":true}},"#,
    r#"{"name":"get_task","description":"Gives one task of the project's docs/roadmap.md by "#,
    r#"its \"id\": whether it is ticked, unblocked, or blocked and by which tasks, its line, "#,
    r#"and its whole text.","#,
    r#""inputSchema":{"type":"object","properties":{"id":{"type":"string","#,
    r#""description":"The task's ID, such as \"M1.2\""}},"required":["id"]},"#,
    r#""annotations":{"readOnlyHint":true}},"#,
    r#"{"name":"list_tasks","description":"Lists the tasks of the project's docs/roadmap.md, "#,
    r#"one to a line: each one's ID and title, then whether it is ticked, unblocked, or "#,
    r#"blocked and by which tasks. Give \"milestone\" or \"state\" to list only some.","#,
    r#""inputSchema":{"type":"object","properties":{"milestone":{"type":"string","#,
    r#""description":"List only the tasks under this milestone's heading, such as \"M2\""},"#,
    r#""state":{"type":"string","enum":["ticked","unblocked","blocked"],"#,
    r#""description":"List only the tasks in this state"}}},"#,
    r#""annotations":{"readOnlyHint":true}},"#,
    r#"{"name":"get_decision","description":"Gives the whole text of one decision record of "#,
    r#"the project by its \"id\": the file docs/adr/<number>-<title>.md, or, when docs/adr/ "#,
    r#"is missing, the section of docs/decisions.md whose heading starts with the ID.","#,
    r#""inputSchema":{"type":"object","properties":{"id":{"type":"string","#,
    r#""description":"The record's ID, such as \"ADR-0008\""}},"required":["id"]},"#,
    r#""annotations":{"readOnlyHint":true}}]"#,
);

/// The `_meta` of a 2026-07-28 result from `roadmap`.
const ROADMAP_META: &str =
    r#""_meta":{"io.modelcontextprotocol/serverInfo":{"name":"roadmap","version":"0.1.1"}}"#;

/// The folder of the fixture project `name`, in `tests/fixtures/projects/`.
fn fixture_project(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/projects")
        .join(name)
}

/// The built binary, run as `agenticforge mcp roadmap --root <root>`.
fn roadmap_at(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_agenticforge"));
    command.args(["mcp", "roadmap", "--root"]).arg(root);
    command
}

/// A 2026-07-28 request to call `name` with `arguments`, a JSON object.
fn call_stateless(id: u32, name: &str, arguments: &str) -> String {
    request(
        id,
        "tools/call",
        &format!(r#""name":"{name}","arguments":{arguments},{META}"#),
    )
}

#[test]
fn roadmap_answers_a_2025_11_25_conversation_on_the_project_that_root_names() {
    let call = |id, name: &str, arguments: &str| {
        request(
            id,
            "tools/call",
            &format!(r#""name":"{name}","arguments":{arguments}"#),
        )
    };
    let input = messages(&[
        INITIALIZE,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        &request(1, "tools/list", ""),
        &call(2, "next_task", "{}"),
        &call(3, "get_task", r#"{"id":"M2.1"}"#),
        &call(4, "list_tasks", "{}"),
        &call(5, "list_tasks", r#"{"milestone":"M3"}"#),
        &call(6, "get_decision", r#"{"id":"ADR-0002"}"#),
        &call(7, "get_task", r#"{"id":"M8.1"}"#),
        &call(8, "next_task", r#"{"all":true}"#),
    ]);
    assert_eq!(
        converse_with(&mut roadmap_at(&fixture_project("roadmap")), &input),
        [
            r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"roadmap","version":"0.1.1"}}}"#.to_owned(),
            result(1, &format!(r#"{{"tools":{ROADMAP_TOOLS}}}"#)),
            result(
                2,
                &called(
                    "M1.2 is unblocked; it starts on line 11 of docs/roadmap.md.\n\n\
                     - [ ] **M1.2 — cli: the prompt**\n  \
                     - Depends: M1.1\n  \
                     - Do: ask for the numbers.\n\n    \
                     ```text\n    \
                     - [ ] **M8.1 — inside a fence, not a task**\n    \
                     ```\n\n  \
                     - Accept: the prompt reads `1, 2`.\n",
                    false
                )
            ),
            result(
                3,
                &called(
                    "M2.1 is blocked by M1.3, M9.9 (no such task); it starts on line 26 of \
                     docs/roadmap.md.\n\n\
                     - [ ] **M2.1 — docs: the guide**\n  \
                     - Depends: M1.3,\n    \
                     M9.9\n",
                    false
                )
            ),
            result(
                4,
                &called(
                    "M1.1 — repo: the workspace — ticked\n\
                     M1.2 — cli: the prompt — unblocked\n\
                     M1.3 — cli: the list — blocked by M1.2\n\
                     M2.1 — docs: the guide — blocked by M1.3, M9.9 (no such task)\n",
                    false
                )
            ),
            result(
                5,
                &called(
                    "docs/roadmap.md has no milestone \"M3\" with tasks; its milestones are M1, \
                     M2",
                    true
                )
            ),
            result(
                6,
                &called(
                    "ADR-0002 is docs/adr/0002-number-the-records.md.\n\n\
                     # ADR-0002: Number the records\n\n\
                     - Status: Proposed\n\
                     - Date: 2026-12-10\n\n\
                     Each record keeps its number for life.\n",
                    false
                )
            ),
            result(
                7,
                &called(
                    "docs/roadmap.md has no task \"M8.1\"; list_tasks gives each task's ID",
                    true
                )
            ),
            result(
                8,
                &called(
                    "next_task has no argument \"all\"; it takes no arguments",
                    true
                )
            ),
        ]
    );
}

#[test]
fn roadmap_answers_a_2026_07_28_conversation_on_the_project_in_the_current_folder() {
    let input = messages(&[
        &request(1, "server/discover", META),
        &request(2, "tools/list", META),
        &call_stateless(3, "next_task", "{}"),
        &call_stateless(4, "list_tasks", r#"{"state":"unblocked"}"#),
        &call_stateless(5, "get_decision", r#"{"id":"ADR-0002"}"#),
        &call_stateless(6, "get_decision", r#"{"id":"ADR-0004"}"#),
        &call_stateless(7, "get_decision", r#"{"id":"ADR-8"}"#),
    ]);
    let mut command = Command::new(env!("CARGO_BIN_EXE_agenticforge"));
    command
        .args(["mcp", "roadmap"])
        .current_dir(fixture_project("roadmap-decisions"));
    let answered =
        |id, text: &str, is_error| result(id, &called_stateless_by(ROADMAP_META, text, is_error));
    assert_eq!(
        converse_with(&mut command, &input),
        [
            result(
                1,
                &format!(
                    r#"{{"resultType":"complete","supportedVersions":["2026-07-28","2025-11-25"],"capabilities":{{"tools":{{}}}},"ttlMs":3600000,"cacheScope":"public",{ROADMAP_META}}}"#
                )
            ),
            result(
                2,
                &format!(
                    r#"{{"resultType":"complete","tools":{ROADMAP_TOOLS},"ttlMs":3600000,"cacheScope":"public",{ROADMAP_META}}}"#
                )
            ),
            answered(3, "Every task of docs/roadmap.md is ticked.\n", false),
            answered(4, "No task is unblocked.\n", false),
            answered(
                5,
                "ADR-0002 starts on line 13 of docs/decisions.md.\n\n\
                 ## ADR-0002 — Number the records\n\n\
                 - Status: Proposed\n\n\
                 ### Why\n\n\
                 A record keeps its number for life.\n",
                false
            ),
            answered(
                6,
                "docs/decisions.md has no record ADR-0004: no heading starts with it",
                true
            ),
            answered(
                7,
                "\"ADR-8\" isn't a decision record's ID: \"ADR-\" and its number, 4 to 9 digits, \
                 such as \"ADR-0008\"",
                true
            ),
        ]
    );
}

/// The first task of `roadmap` that isn't ticked and whose `Depends` tasks are all ticked, found
/// without the server's reader: the number of its line, counted from 1, and its text. It reads a
/// roadmap whose `Depends` lines each fit on one line and that has no task lines in code fences,
/// as this repository's.
fn first_unblocked(roadmap: &str) -> (usize, String) {
    let lines: Vec<&str> = roadmap.lines().collect();
    // Each task: its ID, whether it is ticked, the index of its line, and its text.
    let mut tasks = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let (ticked, rest) = if let Some(rest) = line.strip_prefix("- [x] **") {
            (true, rest)
        } else if let Some(rest) = line.strip_prefix("- [ ] **") {
            (false, rest)
        } else {
            continue;
        };
        let id = rest.split(" — ").next().unwrap();
        let mut end = index + 1;
        while lines
            .get(end)
            .is_some_and(|line| line.is_empty() || line.starts_with(' '))
        {
            end += 1;
        }
        while lines[end - 1].is_empty() {
            end -= 1;
        }
        tasks.push((id, ticked, index, lines[index..end].join("\n")));
    }
    let ticked = |id: &str| tasks.iter().any(|task| task.0 == id && task.1);
    let (_, _, index, text) = tasks
        .iter()
        .find(|(_, is_ticked, _, text)| {
            let depends = text
                .lines()
                .find_map(|line| line.trim_start().strip_prefix("- Depends:"))
                .unwrap();
            !is_ticked
                && depends
                    .split(',')
                    .map(|item| item.split_whitespace().next().unwrap())
                    .all(|id| id == "none" || ticked(id))
        })
        .unwrap();
    (index + 1, text.clone())
}

#[test]
fn roadmap_gives_the_first_unblocked_task_of_this_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let (line, text) = first_unblocked(&fs::read_to_string(root.join("docs/roadmap.md")).unwrap());
    let id = text
        .split(" — ")
        .next()
        .unwrap()
        .trim_start_matches("- [ ] **");
    assert_eq!(
        converse_with(
            &mut roadmap_at(root),
            &messages(&[&call_stateless(1, "next_task", "{}")])
        ),
        [result(
            1,
            &called_stateless_by(
                ROADMAP_META,
                &format!(
                    "{id} is unblocked; it starts on line {line} of docs/roadmap.md.\n\n{text}\n"
                ),
                false
            )
        )]
    );
}

#[test]
fn roadmap_gives_a_decision_record_of_this_repository() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let record =
        fs::read_to_string(root.join("docs/adr/0008-mcp-over-stdio-in-the-binary.md")).unwrap();
    assert_eq!(
        converse_with(
            &mut roadmap_at(root),
            &messages(&[&call_stateless(1, "get_decision", r#"{"id":"ADR-0008"}"#)])
        ),
        [result(
            1,
            &called_stateless_by(
                ROADMAP_META,
                &format!(
                    "ADR-0008 is docs/adr/0008-mcp-over-stdio-in-the-binary.md.\n\n{}\n",
                    record.trim_end()
                ),
                false
            )
        )]
    );
}

/// What `tools/list` gives for `security-reviewer`.
const SECURITY_REVIEWER_TOOLS: &str = concat!(
    r#"[{"name":"secret-scan","description":"Finds credentials in the project's files by their "#,
    r#"known prefixes and forms: private keys, and the keys and tokens of Anthropic, AWS, "#,
    r#"crates.io, GitHub, GitLab, npm, OpenAI, PyPI, Slack, and Stripe. Gives the file, the "#,
    r#"line, and the kind of each one, with [REDACTED] in place of the secret, then what it "#,
    r#"didn't search. It can't find a password or any other secret without a known form, and it "#,
    r#"doesn't search the Git history.","#,
    r#""inputSchema":{"type":"object","properties":{"path":{"type":"string","#,
    r#""description":"Search only this file or folder, relative to the project's root, such as "#,
    r#"\"src\" or \".env\". Without it, the search covers the whole project except the folders "#,
    r#"named .git, .venv, node_modules, and target"}}},"#,
    r#""annotations":{"readOnlyHint":true}}]"#,
);

/// The `_meta` of a 2026-07-28 result from `security-reviewer`.
const SECURITY_REVIEWER_META: &str = concat!(
    r#""_meta":{"io.modelcontextprotocol/serverInfo":"#,
    r#"{"name":"security-reviewer","version":"0.1.0"}}"#,
);

#[test]
fn security_reviewer_answers_a_2025_11_25_conversation_on_the_project_that_root_names() {
    let call = |id, arguments: &str| {
        request(
            id,
            "tools/call",
            &format!(r#""name":"secret-scan","arguments":{arguments}"#),
        )
    };
    let input = messages(&[
        INITIALIZE,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        &request(1, "tools/list", ""),
        &call(2, "{}"),
        &call(3, r#"{"path":"docs/adr"}"#),
        &call(4, r#"{"path":"./docs/adr/0002-number-the-records.md"}"#),
        &call(5, r#"{"path":"../roadmap-decisions"}"#),
        &call(6, r#"{"folder":"docs"}"#),
    ]);
    let mut command = Command::new(env!("CARGO_BIN_EXE_agenticforge"));
    command
        .args(["mcp", "security-reviewer", "--root"])
        .arg(fixture_project("roadmap"));
    assert_eq!(
        converse_with(&mut command, &input),
        [
            r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"security-reviewer","version":"0.1.0"}}}"#.to_owned(),
            result(1, &format!(r#"{{"tools":{SECURITY_REVIEWER_TOOLS}}}"#)),
            result(
                2,
                &called(
                    "Searched 3 files. Found no credential of a known form.\n",
                    false
                )
            ),
            result(
                3,
                &called(
                    "Searched 2 files. Found no credential of a known form.\n",
                    false
                )
            ),
            result(
                4,
                &called(
                    "Searched 1 file. Found no credential of a known form.\n",
                    false
                )
            ),
            result(
                5,
                &called(
                    "\"path\" has to lead from the project's root to a file or a folder in it, \
                     such as \"src/config.rs\", which \"../roadmap-decisions\" doesn't",
                    true
                )
            ),
            result(
                6,
                &called(
                    "secret-scan has no argument \"folder\"; it takes only \"path\"",
                    true
                )
            ),
        ]
    );
}

#[test]
fn security_reviewer_answers_a_2026_07_28_conversation_on_the_project_in_the_current_folder() {
    let input = messages(&[
        &request(1, "server/discover", META),
        &request(2, "tools/list", META),
        &call_stateless(3, "secret-scan", "{}"),
        &call_stateless(4, "secret-scan", r#"{"path":"docs/adr"}"#),
    ]);
    let mut command = Command::new(env!("CARGO_BIN_EXE_agenticforge"));
    command
        .args(["mcp", "security-reviewer"])
        .current_dir(fixture_project("roadmap-decisions"));
    let answered = |id, text: &str, is_error| {
        result(
            id,
            &called_stateless_by(SECURITY_REVIEWER_META, text, is_error),
        )
    };
    assert_eq!(
        converse_with(&mut command, &input),
        [
            result(
                1,
                &format!(
                    r#"{{"resultType":"complete","supportedVersions":["2026-07-28","2025-11-25"],"capabilities":{{"tools":{{}}}},"ttlMs":3600000,"cacheScope":"public",{SECURITY_REVIEWER_META}}}"#
                )
            ),
            result(
                2,
                &format!(
                    r#"{{"resultType":"complete","tools":{SECURITY_REVIEWER_TOOLS},"ttlMs":3600000,"cacheScope":"public",{SECURITY_REVIEWER_META}}}"#
                )
            ),
            answered(
                3,
                "Searched 2 files. Found no credential of a known form.\n",
                false
            ),
            answered(
                4,
                "found no \"docs/adr\" under the project root \".\"",
                true
            ),
        ]
    );
}
