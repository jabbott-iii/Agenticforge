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

//! One connection with a client: which protocol version each request asks for, and the answer
//! to each method.
//!
//! A request whose `_meta` names a protocol version is answered as MCP 2026-07-28 describes,
//! with nothing kept from earlier requests. Any other request is answered as MCP 2025-11-25
//! describes, where `initialize` must come before the tools. MCP 2026-07-28 lets a server serve
//! both on one connection, choosing by how each request is written.

use crate::formats::json::Value;

use super::message::{self, Request, RpcError};
use super::registry::{Args, Context, Server, ServerError, Tool};
use super::{HANDSHAKE_VERSION, PROTOCOL_VERSIONS, STATELESS_VERSION};

/// The `_meta` key that names a request's protocol version, from MCP 2026-07-28.
const PROTOCOL_VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";

/// The `_meta` key that holds the client's capabilities, which MCP 2026-07-28 requires beside
/// the version.
const CLIENT_CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";

/// The `_meta` key of a 2026-07-28 result that names the server.
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";

/// How long, in milliseconds, a client may keep a `server/discover` or `tools/list` result of
/// 2026-07-28: one hour. A server's tools are compiled into the binary, so they can't change
/// while it runs, and a new binary is a new process.
pub(super) const CACHE_MILLISECONDS: u64 = 3_600_000;

/// Whether `initialize` has come yet, for the requests that don't name a protocol version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Handshake {
    /// It hasn't: only `initialize` and `ping` are answered.
    Waiting,
    /// It has, and the session speaks 2025-11-25.
    Done,
}

/// The state of one connection.
pub(super) struct Session<'a> {
    server: &'a Server,
    /// What each tool gets besides its arguments.
    context: &'a Context,
    /// Each tool as `tools/list` describes it, built once.
    tools: Vec<Value>,
    handshake: Handshake,
}

impl<'a> Session<'a> {
    /// A session for `server`, which must pass [`Server::check`], whose tools get `context`.
    pub(super) fn new(server: &'a Server, context: &'a Context) -> Result<Self, ServerError> {
        let schemas = server.input_schemas()?;
        let tools = server
            .tools
            .iter()
            .zip(schemas)
            .map(|(tool, schema)| describe(tool, schema))
            .collect();
        Ok(Self {
            server,
            context,
            tools,
            handshake: Handshake::Waiting,
        })
    }

    /// The response to the message in `line`, or `None` when it needs none.
    pub(super) fn answer(&mut self, line: &[u8]) -> Option<Value> {
        match message::read(line) {
            Err(response) => Some(response),
            Ok(None) => None,
            Ok(Some(Request { id, method, params })) => {
                Some(match self.dispatch(&method, params) {
                    Ok(result) => message::response(&id, result),
                    Err(error) => message::response_error(Some(&id), error),
                })
            }
        }
    }

    fn dispatch(&mut self, method: &str, params: Vec<(String, Value)>) -> Result<Value, RpcError> {
        if names_stateless_version(&params)? {
            self.stateless(method, params)
        } else {
            self.with_handshake(method, params)
        }
    }

    /// Answers a request in 2026-07-28.
    fn stateless(&self, method: &str, params: Vec<(String, Value)>) -> Result<Value, RpcError> {
        let members = match method {
            "server/discover" => vec![
                ("supportedVersions", supported_versions()),
                ("capabilities", capabilities()),
                ("ttlMs", Value::from(CACHE_MILLISECONDS)),
                ("cacheScope", Value::from("public")),
            ],
            "tools/list" => vec![
                ("tools", Value::Array(self.tools.clone())),
                ("ttlMs", Value::from(CACHE_MILLISECONDS)),
                ("cacheScope", Value::from("public")),
            ],
            "tools/call" => self.call(params)?,
            _ => return Err(RpcError::method_not_found(method)),
        };
        let mut result = vec![("resultType", Value::from("complete"))];
        result.extend(members);
        result.push(("_meta", object(vec![(SERVER_INFO_KEY, self.server_info())])));
        Ok(object(result))
    }

    /// Answers a request that names no protocol version, in 2025-11-25.
    fn with_handshake(
        &mut self,
        method: &str,
        params: Vec<(String, Value)>,
    ) -> Result<Value, RpcError> {
        match (method, self.handshake) {
            ("initialize", Handshake::Waiting) => {
                if !matches!(member(&params, "protocolVersion"), Some(Value::String(_))) {
                    return Err(RpcError::invalid_params(
                        "\"protocolVersion\" must be a string",
                    ));
                }
                self.handshake = Handshake::Done;
                // A client that asks for another version gets the one this server speaks, and
                // decides whether to go on, as 2025-11-25's version negotiation says.
                Ok(object(vec![
                    ("protocolVersion", Value::from(HANDSHAKE_VERSION)),
                    ("capabilities", capabilities()),
                    ("serverInfo", self.server_info()),
                ]))
            }
            ("initialize", Handshake::Done) => Err(RpcError::invalid_request(
                "the session is already initialized",
            )),
            ("ping", _) => Ok(Value::Object(Vec::new())),
            ("tools/list" | "tools/call", Handshake::Waiting) => {
                Err(RpcError::invalid_request(format_args!(
                    "send \"initialize\" before {method:?}, or name the protocol version in \
                     \"_meta\""
                )))
            }
            ("tools/list", Handshake::Done) => {
                Ok(object(vec![("tools", Value::Array(self.tools.clone()))]))
            }
            ("tools/call", Handshake::Done) => self.call(params).map(object),
            ("server/discover", _) => Err(RpcError::invalid_params(format_args!(
                "\"_meta\" must name the protocol version in {PROTOCOL_VERSION_KEY:?}"
            ))),
            _ => Err(RpcError::method_not_found(method)),
        }
    }

    /// Calls the tool `params` names, and returns the members of the result that both
    /// versions share.
    fn call(&self, params: Vec<(String, Value)>) -> Result<Vec<(&'static str, Value)>, RpcError> {
        let mut name = None;
        let mut arguments = None;
        for (key, value) in params {
            match key.as_str() {
                "name" => name = Some(value),
                "arguments" => arguments = Some(value),
                _ => {}
            }
        }
        let Some(Value::String(name)) = name else {
            return Err(RpcError::invalid_params("\"name\" must be a string"));
        };
        let Some(tool) = self.server.tools.iter().find(|tool| tool.name == name) else {
            return Err(RpcError::unknown_tool(&name));
        };
        let args = match arguments {
            None => Args::default(),
            Some(Value::Object(members)) => Args::from(members),
            Some(_) => return Err(RpcError::invalid_params("\"arguments\" must be an object")),
        };
        let (text, is_error) = match (tool.call)(self.context, &args) {
            Ok(text) => (text, false),
            Err(error) => (error.to_string(), true),
        };
        let content = object(vec![
            ("type", Value::from("text")),
            ("text", Value::from(text)),
        ]);
        Ok(vec![
            ("content", Value::Array(vec![content])),
            ("isError", Value::Bool(is_error)),
        ])
    }

    /// The server's name and version, as both versions give them.
    fn server_info(&self) -> Value {
        object(vec![
            ("name", Value::from(self.server.name)),
            ("version", Value::from(self.server.version)),
        ])
    }
}

/// Whether `params` asks for 2026-07-28, by naming a protocol version in `_meta`.
///
/// # Errors
///
/// - Invalid params when `_meta` isn't an object, the version isn't a string, or the client's
///   capabilities are missing or not an object.
/// - Unsupported protocol version, with the versions this server speaks, for any version but
///   2026-07-28.
fn names_stateless_version(params: &[(String, Value)]) -> Result<bool, RpcError> {
    let meta = match member(params, "_meta") {
        None => return Ok(false),
        Some(Value::Object(meta)) => meta,
        Some(_) => return Err(RpcError::invalid_params("\"_meta\" must be an object")),
    };
    let version = match member(meta, PROTOCOL_VERSION_KEY) {
        None => return Ok(false),
        Some(Value::String(version)) => version,
        Some(_) => {
            return Err(RpcError::invalid_params(format_args!(
                "{PROTOCOL_VERSION_KEY:?} must be a string"
            )));
        }
    };
    if version != STATELESS_VERSION {
        return Err(RpcError::unsupported_protocol_version(
            version,
            &PROTOCOL_VERSIONS,
        ));
    }
    match member(meta, CLIENT_CAPABILITIES_KEY) {
        Some(Value::Object(_)) => Ok(true),
        Some(_) => Err(RpcError::invalid_params(format_args!(
            "{CLIENT_CAPABILITIES_KEY:?} must be an object"
        ))),
        None => Err(RpcError::invalid_params(format_args!(
            "\"_meta\" must hold the client's capabilities in {CLIENT_CAPABILITIES_KEY:?}"
        ))),
    }
}

/// The value of the member `key` of an object. The JSON reader refuses a repeated key, so there
/// is at most one.
fn member<'v>(members: &'v [(String, Value)], key: &str) -> Option<&'v Value> {
    members
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

/// An object with these members, in this order.
fn object(members: Vec<(&'static str, Value)>) -> Value {
    Value::Object(
        members
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// The server's capabilities in both versions: tools, whose list never changes.
fn capabilities() -> Value {
    object(vec![("tools", Value::Object(Vec::new()))])
}

/// Every protocol version this server speaks, newest first.
fn supported_versions() -> Value {
    Value::Array(PROTOCOL_VERSIONS.map(Value::from).to_vec())
}

/// `tool` as `tools/list` describes it, with its parsed input schema.
fn describe(tool: &Tool, input_schema: Value) -> Value {
    object(vec![
        ("name", Value::from(tool.name)),
        ("description", Value::from(tool.description)),
        ("inputSchema", input_schema),
        (
            "annotations",
            object(vec![("readOnlyHint", Value::Bool(true))]),
        ),
    ])
}
