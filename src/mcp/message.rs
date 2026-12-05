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

//! JSON-RPC 2.0 messages: reading one, and writing a response.
//!
//! [`read`] turns one line into a request to answer, nothing to answer, or the error response
//! to send instead, following JSON-RPC 2.0 and the stricter rules of MCP: a request's `id` is a
//! string or an integer, never `null`, its `params` are an object, and there are no batches.

use std::fmt;

use crate::formats::json::{self, Value};

/// The `jsonrpc` member every message carries.
const JSONRPC: &str = "2.0";

/// A request's `id`: a string or an integer, as MCP requires. The response carries it back
/// exactly as it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Id(Value);

impl Id {
    /// The `id` in `value`, if it is a string or an integer.
    fn new(value: Value) -> Option<Self> {
        match &value {
            Value::String(_) => Some(Self(value)),
            Value::Number(number) if number.is_integer() => Some(Self(value)),
            Value::Null
            | Value::Bool(_)
            | Value::Number(_)
            | Value::Array(_)
            | Value::Object(_) => None,
        }
    }
}

/// A request to answer.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Request {
    /// The `id` to answer with.
    pub(super) id: Id,
    /// The method it calls, such as `tools/list`.
    pub(super) method: String,
    /// The members of its `params` object, which are none when it has no `params`.
    pub(super) params: Vec<(String, Value)>,
}

/// Reads one message from `line`.
///
/// Returns the request to answer; `None` for a notification or a response, which get no
/// answer; or, as the error, the response that says what is wrong with the message.
pub(super) fn read(line: &[u8]) -> Result<Option<Request>, Value> {
    let value = json::parse(line).map_err(|error| response_error(None, RpcError::parse(&error)))?;
    let members = match value {
        Value::Object(members) => members,
        Value::Array(_) => {
            return Err(response_error(
                None,
                RpcError::invalid_request("batches aren't supported"),
            ));
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
            return Err(response_error(
                None,
                RpcError::invalid_request("a message must be an object"),
            ));
        }
    };
    let mut fields = Fields::default();
    for (key, value) in members {
        match key.as_str() {
            "jsonrpc" => fields.jsonrpc = Some(value),
            "id" => fields.id = Some(value),
            "method" => fields.method = Some(value),
            "params" => fields.params = Some(value),
            "result" | "error" => fields.answers = true,
            _ => {}
        }
    }
    fields.into_request()
}

/// The members of a message that decide what it is. The JSON reader refuses a repeated key, so
/// each is there at most once.
#[derive(Default)]
struct Fields {
    jsonrpc: Option<Value>,
    id: Option<Value>,
    method: Option<Value>,
    params: Option<Value>,
    /// Whether it has `result` or `error`, as a response does.
    answers: bool,
}

impl Fields {
    fn into_request(self) -> Result<Option<Request>, Value> {
        let id = match self.id.map(Id::new) {
            None => None,
            Some(Some(id)) => Some(id),
            Some(None) => {
                // A message that answers needs no answer, whatever its `id`.
                if self.method.is_none() && self.answers {
                    return Ok(None);
                }
                return Err(response_error(
                    None,
                    RpcError::invalid_request("the id must be a string or an integer"),
                ));
            }
        };
        let fail = |error: RpcError| Err(response_error(id.as_ref(), error));
        let method = match self.method {
            Some(Value::String(method)) => method,
            None if self.answers => return Ok(None),
            None => return fail(RpcError::invalid_request("the message has no method")),
            Some(_) => return fail(RpcError::invalid_request("the method must be a string")),
        };
        if self.jsonrpc.as_ref().and_then(Value::as_str) != Some(JSONRPC) {
            return fail(RpcError::invalid_request("\"jsonrpc\" must be \"2.0\""));
        }
        let params = match self.params {
            Some(Value::Object(members)) => members,
            // JSON-RPC allows an array, which no MCP method takes.
            Some(Value::Array(_)) if id.is_some() => {
                return fail(RpcError::invalid_params("params must be an object"));
            }
            // A notification gets no answer, so its array is dropped with it.
            None | Some(Value::Array(_)) => Vec::new(),
            Some(Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_)) => {
                return fail(RpcError::invalid_request("params must be an object"));
            }
        };
        Ok(id.map(|id| Request { id, method, params }))
    }
}

/// The JSON-RPC and MCP error codes the runtime sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Code {
    /// -32700: the message isn't JSON.
    Parse,
    /// -32600: the message isn't a request the server can answer.
    InvalidRequest,
    /// -32601: the server has no such method.
    MethodNotFound,
    /// -32602: the request's `params` are wrong.
    InvalidParams,
    /// -32022, from MCP 2026-07-28: the request names a protocol version the server doesn't
    /// speak.
    UnsupportedProtocolVersion,
}

impl Code {
    /// The number JSON-RPC sends.
    const fn number(self) -> i64 {
        match self {
            Self::Parse => -32_700,
            Self::InvalidRequest => -32_600,
            Self::MethodNotFound => -32_601,
            Self::InvalidParams => -32_602,
            Self::UnsupportedProtocolVersion => -32_022,
        }
    }
}

/// A JSON-RPC error object: the code, a message for people, and data for programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct RpcError {
    code: Code,
    message: String,
    data: Option<Value>,
}

impl RpcError {
    fn new(code: Code, message: String) -> Self {
        Self {
            code,
            message,
            data: None,
        }
    }

    /// A message that isn't JSON, as `error` describes it.
    fn parse(error: &json::Error) -> Self {
        let detail = match error {
            json::Error::ByteOrderMark => "the message starts with a byte order mark".to_owned(),
            json::Error::TooLarge { length } => format!("the message is {length} bytes"),
            json::Error::NotUtf8(at) => format!("the message isn't UTF-8 at {at}"),
            json::Error::Comment(at) => format!("the message has a comment at {at}"),
            json::Error::TooDeep(at) => format!(
                "the message nests more than {} levels deep at {at}",
                crate::formats::MAX_DEPTH
            ),
            json::Error::Malformed { at, problem } => {
                format!("the message isn't JSON at {at}: {problem}")
            }
            json::Error::RepeatedKey(key) => format!("an object has the key {key:?} twice"),
        };
        Self::new(Code::Parse, format!("Parse error: {detail}"))
    }

    /// A message that isn't a request the server can answer, now.
    pub(super) fn invalid_request(detail: impl fmt::Display) -> Self {
        Self::new(Code::InvalidRequest, format!("Invalid Request: {detail}"))
    }

    /// A method the server doesn't have.
    pub(super) fn method_not_found(method: &str) -> Self {
        Self::new(Code::MethodNotFound, format!("Method not found: {method}"))
    }

    /// Wrong `params`.
    pub(super) fn invalid_params(detail: impl fmt::Display) -> Self {
        Self::new(Code::InvalidParams, format!("Invalid params: {detail}"))
    }

    /// A tool the server doesn't have, which MCP reports as wrong `params`.
    pub(super) fn unknown_tool(name: &str) -> Self {
        Self::new(Code::InvalidParams, format!("Unknown tool: {name}"))
    }

    /// A protocol version the server doesn't speak, with the versions it does.
    pub(super) fn unsupported_protocol_version(requested: &str, supported: &[&str]) -> Self {
        let supported = supported.iter().map(|&version| Value::from(version));
        Self {
            code: Code::UnsupportedProtocolVersion,
            message: "Unsupported protocol version".to_owned(),
            data: Some(Value::Object(vec![
                ("supported".to_owned(), Value::Array(supported.collect())),
                ("requested".to_owned(), Value::from(requested)),
            ])),
        }
    }

    /// The error object as JSON-RPC writes it.
    fn into_value(self) -> Value {
        let mut members = vec![
            ("code".to_owned(), Value::from(self.code.number())),
            ("message".to_owned(), Value::from(self.message)),
        ];
        if let Some(data) = self.data {
            members.push(("data".to_owned(), data));
        }
        Value::Object(members)
    }
}

/// The response that answers the request `id` with `result`.
pub(super) fn response(id: &Id, result: Value) -> Value {
    Value::Object(vec![
        ("jsonrpc".to_owned(), Value::from(JSONRPC)),
        ("id".to_owned(), id.0.clone()),
        ("result".to_owned(), result),
    ])
}

/// The response that answers the request `id` with `error`; with `None`, the `id` is `null`,
/// for a message whose `id` couldn't be read.
pub(super) fn response_error(id: Option<&Id>, error: RpcError) -> Value {
    Value::Object(vec![
        ("jsonrpc".to_owned(), Value::from(JSONRPC)),
        ("id".to_owned(), id.map_or(Value::Null, |id| id.0.clone())),
        ("error".to_owned(), error.into_value()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `read` made of a line, with each value written as compact JSON.
    #[derive(Debug, PartialEq, Eq)]
    enum Read {
        /// A request: its id, method, and params.
        Request(String, String, String),
        /// A message that needs no answer.
        Nothing,
        /// The error response.
        Error(String),
    }

    fn read_str(line: &str) -> Read {
        match read(line.as_bytes()) {
            Ok(Some(request)) => Read::Request(
                json::to_string_compact(&request.id.0),
                request.method,
                json::to_string_compact(&Value::Object(request.params)),
            ),
            Ok(None) => Read::Nothing,
            Err(response) => Read::Error(json::to_string_compact(&response)),
        }
    }

    fn request(id: &str, method: &str, params: &str) -> Read {
        Read::Request(id.to_owned(), method.to_owned(), params.to_owned())
    }

    fn error(id: &str, code: i64, message: &str) -> Read {
        Read::Error(format!(
            r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":{code},"message":{}}}}}"#,
            json::to_string_compact(&Value::from(message))
        ))
    }

    #[test]
    fn reads_a_request_with_a_string_or_integer_id() {
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":"a","method":"ping"}"#),
            request(r#""a""#, "ping", "{}")
        );
        assert_eq!(
            read_str(r#"{"method":"tools/list","params":{"x":[1]},"id":-7,"jsonrpc":"2.0"}"#),
            request("-7", "tools/list", r#"{"x":[1]}"#)
        );
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":18446744073709551615,"method":"m"}"#),
            request("18446744073709551615", "m", "{}")
        );
    }

    #[test]
    fn ignores_members_it_does_not_know() {
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":1,"method":"m","extra":true}"#),
            request("1", "m", "{}")
        );
    }

    #[test]
    fn reads_a_notification_as_nothing_to_answer() {
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#),
            Read::Nothing
        );
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","method":"no/such","params":{}}"#),
            Read::Nothing
        );
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","method":"m","params":[1]}"#),
            Read::Nothing
        );
    }

    #[test]
    fn reads_a_response_as_nothing_to_answer() {
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#),
            Read::Nothing
        );
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":null,"error":{"code":1,"message":"x"}}"#),
            Read::Nothing
        );
    }

    #[test]
    fn answers_text_that_is_not_json_with_a_parse_error() {
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":1,"method":"m""#),
            error(
                "null",
                -32700,
                "Parse error: the message isn't JSON at line 1, column 37: the text ends \
                 where `,` or `}` was expected"
            )
        );
    }

    #[test]
    fn describes_each_parse_error() {
        let cases: [(&[u8], &str); 6] = [
            (
                b"\xef\xbb\xbf{}",
                "the message starts with a byte order mark",
            ),
            (
                b"{\"a\":\xff}",
                "the message isn't UTF-8 at line 1, column 6",
            ),
            (
                b"{} // note",
                "the message has a comment at line 1, column 4",
            ),
            (
                &[b'['; 65],
                "the message nests more than 64 levels deep at line 1, column 65",
            ),
            (b"{\"a\":1,\"a\":2}", "an object has the key \"a\" twice"),
            (
                b"",
                "the message isn't JSON at line 1, column 1: the text ends where a value was expected",
            ),
        ];
        for (line, detail) in cases {
            assert_eq!(
                read(line).map(|_| ()),
                Err(response_error(
                    None,
                    RpcError::new(Code::Parse, format!("Parse error: {detail}"))
                )),
                "{detail}"
            );
        }
        assert_eq!(
            RpcError::parse(&json::Error::TooLarge { length: 9 }).message,
            "Parse error: the message is 9 bytes"
        );
    }

    #[test]
    fn answers_a_batch_with_one_invalid_request_error() {
        assert_eq!(
            read_str(r#"[{"jsonrpc":"2.0","id":1,"method":"ping"}]"#),
            error("null", -32600, "Invalid Request: batches aren't supported")
        );
        assert_eq!(
            read_str("[]"),
            error("null", -32600, "Invalid Request: batches aren't supported")
        );
    }

    #[test]
    fn answers_a_message_that_is_not_an_object_with_an_invalid_request_error() {
        for line in ["null", "true", "1", r#""ping""#] {
            assert_eq!(
                read_str(line),
                error(
                    "null",
                    -32600,
                    "Invalid Request: a message must be an object"
                ),
                "{line}"
            );
        }
    }

    #[test]
    fn answers_an_id_that_is_not_a_string_or_an_integer_with_a_null_id() {
        for id in ["null", "1.5", "1e3", "-0", "true", "[1]", "{}"] {
            assert_eq!(
                read_str(&format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"ping"}}"#)),
                error(
                    "null",
                    -32600,
                    "Invalid Request: the id must be a string or an integer"
                ),
                "{id}"
            );
        }
    }

    #[test]
    fn answers_a_wrong_id_on_a_message_with_a_method_even_if_it_also_has_a_result() {
        // Only a message with no method is a response, whatever else it holds.
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":null,"method":"ping","result":{}}"#),
            error(
                "null",
                -32600,
                "Invalid Request: the id must be a string or an integer"
            )
        );
    }

    #[test]
    fn answers_a_wrong_jsonrpc_member_with_the_request_s_id() {
        for jsonrpc in ["", r#","jsonrpc":"1.0""#, r#","jsonrpc":2.0"#] {
            assert_eq!(
                read_str(&format!(r#"{{"id":4,"method":"ping"{jsonrpc}}}"#)),
                error("4", -32600, r#"Invalid Request: "jsonrpc" must be "2.0""#),
                "{jsonrpc}"
            );
        }
    }

    #[test]
    fn answers_a_missing_or_wrong_method() {
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":4}"#),
            error("4", -32600, "Invalid Request: the message has no method")
        );
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":"x","method":1}"#),
            error(
                r#""x""#,
                -32600,
                "Invalid Request: the method must be a string"
            )
        );
    }

    #[test]
    fn answers_a_notification_that_is_not_valid_with_a_null_id() {
        // JSON-RPC answers an object without an `id` when it isn't a valid notification.
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","method":1,"params":"bar"}"#),
            error(
                "null",
                -32600,
                "Invalid Request: the method must be a string"
            )
        );
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0"}"#),
            error("null", -32600, "Invalid Request: the message has no method")
        );
    }

    #[test]
    fn answers_params_that_are_not_an_object() {
        assert_eq!(
            read_str(r#"{"jsonrpc":"2.0","id":1,"method":"m","params":[1]}"#),
            error("1", -32602, "Invalid params: params must be an object")
        );
        for params in ["null", "1", r#""x""#, "false"] {
            assert_eq!(
                read_str(&format!(
                    r#"{{"jsonrpc":"2.0","id":1,"method":"m","params":{params}}}"#
                )),
                error("1", -32600, "Invalid Request: params must be an object"),
                "{params}"
            );
        }
    }

    #[test]
    fn writes_a_response_with_its_id_and_result() {
        let id = Id::new(Value::from("a")).unwrap();
        assert_eq!(
            json::to_string_compact(&response(&id, Value::Object(vec![]))),
            r#"{"jsonrpc":"2.0","id":"a","result":{}}"#
        );
    }

    #[test]
    fn writes_an_error_response_with_each_code() {
        let id = Id::new(Value::from(3_i64)).unwrap();
        let cases = [
            (RpcError::invalid_request("x"), -32600, "Invalid Request: x"),
            (
                RpcError::method_not_found("a/b"),
                -32601,
                "Method not found: a/b",
            ),
            (RpcError::invalid_params("x"), -32602, "Invalid params: x"),
            (RpcError::unknown_tool("t"), -32602, "Unknown tool: t"),
        ];
        for (rpc_error, code, message) in cases {
            assert_eq!(
                json::to_string_compact(&response_error(Some(&id), rpc_error)),
                format!(
                    r#"{{"jsonrpc":"2.0","id":3,"error":{{"code":{code},"message":"{message}"}}}}"#
                )
            );
        }
    }

    #[test]
    fn writes_the_supported_versions_in_an_unsupported_version_error() {
        let error =
            RpcError::unsupported_protocol_version("1900-01-01", &["2026-07-28", "2025-11-25"]);
        assert_eq!(
            json::to_string_compact(&response_error(None, error)),
            r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32022,"message":"Unsupported protocol version","data":{"supported":["2026-07-28","2025-11-25"],"requested":"1900-01-01"}}}"#
        );
    }
}
