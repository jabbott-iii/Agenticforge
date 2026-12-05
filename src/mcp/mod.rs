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

//! The Model Context Protocol (MCP) runtime: the loop that serves a server's tools to an AI
//! coding agent over standard input and output.
//!
//! A client, such as Claude Code or Codex, starts `agenticforge mcp <name>` as a child process
//! and writes JSON-RPC 2.0 messages to it, one per line. JSON-RPC is a small protocol in which
//! each request names a method and gets one response with the same `id`; a notification has no
//! `id` and gets no response. [`serve`] reads each line, answers a request with exactly one line,
//! answers nothing to a notification, and returns when the input ends. It writes nothing else,
//! as MCP's stdio transport requires. It is single-threaded and synchronous: it reads one
//! message, answers it, then reads the next (ADR-0008, MCP over stdio in the binary).
//! `docs/subsystems/mcp.md` is the design.
//!
//! # Protocol versions
//!
//! A [`Server`] speaks both [`PROTOCOL_VERSIONS`] on the same connection:
//!
//! - **2025-11-25** starts with `initialize`, which must come before `tools/list` and
//!   `tools/call`; `ping` is answered at any time.
//! - **2026-07-28** has no handshake. Every request names the version and the client's
//!   capabilities in its `_meta`, and the server answers `server/discover`, `tools/list`, and
//!   `tools/call`.
//!
//! A request whose `_meta` names a protocol version is answered in 2026-07-28, and any other in
//! 2025-11-25.
//!
//! # Hostile input
//!
//! Whatever arrives gets an answer, and the loop goes on: a line longer than
//! [`MAX_MESSAGE_BYTES`], text that isn't JSON, a batch, a request without a valid `id`, an
//! unknown method, or wrong `params` each get a JSON-RPC error. Memory stays bounded by the
//! limit, whatever the client sends. A tool's own failure is a result marked `isError`, which the
//! agent sees.
//!
//! # Example
//!
//! ```
//! use agenticforge::mcp::{self, Args, Server, Tool, ToolError};
//!
//! fn greet(args: &Args) -> Result<String, ToolError> {
//!     match args.get("name").and_then(|name| name.as_str()) {
//!         Some(name) => Ok(format!("Hello, {name}!")),
//!         None => Err(ToolError::new("\"name\" must be a string")),
//!     }
//! }
//!
//! const GREETER: Server = Server {
//!     name: "greeter",
//!     version: "1.0.0",
//!     tools: &[Tool {
//!         name: "greet",
//!         description: "Greets someone by name",
//!         input_schema: r#"{"type": "object", "properties": {"name": {"type": "string"}}}"#,
//!         call: greet,
//!     }],
//! };
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let input = concat!(
//!     r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"greet","#,
//!     r#""arguments":{"name":"Ada"},"_meta":{"io.modelcontextprotocol/protocolVersion":"#,
//!     r#""2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}"#,
//!     "\n",
//! );
//! let mut output = Vec::new();
//! mcp::serve(&GREETER, input.as_bytes(), &mut output)?;
//! assert_eq!(
//!     String::from_utf8(output)?,
//!     concat!(
//!         r#"{"jsonrpc":"2.0","id":1,"result":{"resultType":"complete","#,
//!         r#""content":[{"type":"text","text":"Hello, Ada!"}],"isError":false,"#,
//!         r#""_meta":{"io.modelcontextprotocol/serverInfo":{"name":"greeter","version":"1.0.0"}}}}"#,
//!         "\n",
//!     )
//! );
//! # Ok(())
//! # }
//! ```

mod line;
mod message;
mod registry;
mod session;

use std::fmt;
use std::io::{self, BufRead, Write};

use line::Line;
use message::RpcError;
use session::Session;

use crate::formats::json;

pub use registry::{Args, Server, ServerError, Tool, ToolError};

/// The longest message [`serve`] reads, in bytes, without its line feed: 1 MiB, the most the
/// JSON reader accepts ([`crate::formats::MAX_INPUT_BYTES`]).
///
/// A request to these servers is a few hundred bytes. A longer line gets an Invalid Request
/// error, and the rest of it is read and dropped without being kept.
pub const MAX_MESSAGE_BYTES: usize = crate::formats::MAX_INPUT_BYTES;

/// The version of MCP without a handshake, where each request names its version.
const STATELESS_VERSION: &str = "2026-07-28";

/// The version of MCP that starts with `initialize`.
const HANDSHAKE_VERSION: &str = "2025-11-25";

/// The protocol versions [`serve`] speaks, newest first.
pub const PROTOCOL_VERSIONS: [&str; 2] = [STATELESS_VERSION, HANDSHAKE_VERSION];

/// The servers built into the binary, which `agenticforge mcp <name>` runs by name.
///
/// None is built yet. Task M4.3 gathers each MCP server module's server here, and task M4.4
/// adds the first, `doctrina`.
pub const SERVERS: &[Server] = &[];

/// Serves `server`'s tools: reads messages from `input`, one per line, and writes each response
/// to `output` on a line of its own, flushed at once, until `input` ends.
///
/// A line that holds only spaces, tabs, and carriage returns is skipped. The last line counts
/// even without a line feed.
///
/// # Errors
///
/// - [`Error::Server`] when `server` fails [`Server::check`], before anything is read.
/// - [`Error::Read`] when `input` fails.
/// - [`Error::Write`] when `output` fails, for example because the client closed the pipe.
pub fn serve<R: BufRead, W: Write>(
    server: &Server,
    mut input: R,
    mut output: W,
) -> Result<(), Error> {
    let mut session = Session::new(server).map_err(Error::Server)?;
    let mut line = Vec::with_capacity(4096);
    loop {
        let response =
            match line::read(&mut input, &mut line, MAX_MESSAGE_BYTES).map_err(Error::Read)? {
                Line::End => return Ok(()),
                Line::TooLong => Some(message::response_error(
                    None,
                    RpcError::invalid_request(format_args!(
                        "the message is longer than {MAX_MESSAGE_BYTES} bytes"
                    )),
                )),
                Line::Fits if is_blank(&line) => None,
                Line::Fits => session.answer(&line),
            };
        if let Some(response) = response {
            let mut text = json::to_string_compact(&response);
            text.push('\n');
            output
                .write_all(text.as_bytes())
                .and_then(|()| output.flush())
                .map_err(Error::Write)?;
        }
    }
}

/// Whether `line` holds nothing but JSON's whitespace other than the line feed that ended it.
fn is_blank(line: &[u8]) -> bool {
    line.iter().all(|byte| matches!(byte, b' ' | b'\t' | b'\r'))
}

/// Why [`serve`] stopped before its input ended.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The server's definition is wrong, which is a bug in Agenticforge; nothing was read.
    Server(ServerError),
    /// The input couldn't be read.
    Read(io::Error),
    /// A response couldn't be written.
    Write(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Server(_) => "the MCP server's definition is wrong",
            Self::Read(_) => "couldn't read the next MCP message",
            Self::Write(_) => "couldn't write an MCP response",
        })
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Server(error) => Some(error),
            Self::Read(error) | Self::Write(error) => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use super::*;

    #[test]
    fn every_built_in_server_passes_its_check_and_has_its_own_name() {
        for (index, server) in SERVERS.iter().enumerate() {
            assert_eq!(server.check(), Ok(()), "{}", server.name);
            assert!(
                SERVERS
                    .iter()
                    .take(index)
                    .all(|other| other.name != server.name),
                "two servers are named {:?}",
                server.name
            );
        }
    }

    #[test]
    fn the_message_limit_is_the_json_reader_s() {
        assert_eq!(MAX_MESSAGE_BYTES, 1_048_576);
    }

    #[test]
    fn skips_only_lines_of_spaces_tabs_and_carriage_returns() {
        assert!(is_blank(b""));
        assert!(is_blank(b" \t\r"));
        assert!(!is_blank(b" {} "));
        assert!(!is_blank(b"\x0c"));
    }

    #[test]
    fn describes_each_error_with_its_source() {
        let cases = [
            (
                Error::Server(ServerError::RepeatedTool("a")),
                "the MCP server's definition is wrong",
                "two tools are named \"a\"",
            ),
            (
                Error::Read(io::Error::other("gone")),
                "couldn't read the next MCP message",
                "gone",
            ),
            (
                Error::Write(io::Error::other("full")),
                "couldn't write an MCP response",
                "full",
            ),
        ];
        for (error, message, source) in cases {
            assert_eq!(error.to_string(), message);
            assert_eq!(
                error.source().map(ToString::to_string),
                Some(source.to_owned())
            );
        }
    }
}
