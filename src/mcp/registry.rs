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

//! The tool registry: a server, the tools it serves, the context and the arguments a tool gets,
//! and the check that runs on a server's definition before it answers anything.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::formats::json::{self, Value};

/// An MCP server built into the binary: its name, its version, and its tools. Each one is a
/// module's, which `catalog::Module::server` gives.
#[derive(Debug)]
pub struct Server {
    /// The name `agenticforge mcp <name>` runs it by, which it also gives clients.
    pub name: &'static str,
    /// Its version, which it gives clients beside its name.
    pub version: &'static str,
    /// The tools it serves, in the order `tools/list` gives them.
    pub tools: &'static [Tool],
}

/// A tool that a server serves to an agent.
///
/// A tool only reads: it never writes a file or opens a network connection. So the runtime
/// announces every tool with MCP's `readOnlyHint` annotation, and there is no field to say
/// otherwise.
#[derive(Debug)]
pub struct Tool {
    /// The name a client calls it by: 1 to 128 characters, each an ASCII letter or digit, `_`,
    /// `-`, or `.`, as MCP asks, and unlike the name of any other tool of its server.
    pub name: &'static str,
    /// What the tool does, for the agent that decides whether to call it.
    pub description: &'static str,
    /// A JSON Schema for its arguments, as JSON text: an object whose `type` is `"object"`.
    pub input_schema: &'static str,
    /// Runs the tool with the server's [`Context`] and the call's arguments. The text it returns
    /// is the result. Its error is a result too, marked as an error, so the agent sees what went
    /// wrong and can call again.
    pub call: fn(&Context, &Args) -> Result<String, ToolError>,
}

/// What a tool gets besides its arguments: the root of the project the server serves, which
/// `agenticforge mcp <name> --root <dir>` names, or the current folder.
///
/// The runtime never reads under the root itself. A tool that reads the project reads only under
/// it, through `install::Project`, which refuses symbolic links; a tool that doesn't read the
/// project ignores it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    root: PathBuf,
}

impl Context {
    /// The context of a server that serves the project whose root is `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The project's root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }
}

impl Server {
    /// Checks the server's definition: each tool's name, that no two tools share one, and each
    /// input schema.
    ///
    /// [`serve`](super::serve) runs this check before it reads any message.
    ///
    /// # Errors
    ///
    /// The first problem, in the order of [`Server::tools`]:
    ///
    /// - [`ServerError::ToolName`] for a name that isn't 1 to 128 of the allowed characters.
    /// - [`ServerError::RepeatedTool`] for the second tool with a name.
    /// - [`ServerError::SchemaNotJson`] for an input schema that isn't JSON.
    /// - [`ServerError::SchemaNotObject`] for one that isn't an object whose `type` is
    ///   `"object"`.
    pub fn check(&self) -> Result<(), ServerError> {
        self.input_schemas().map(drop)
    }

    /// Each tool's input schema, parsed, once the server passes [`Server::check`].
    pub(super) fn input_schemas(&self) -> Result<Vec<Value>, ServerError> {
        let mut schemas = Vec::with_capacity(self.tools.len());
        for (index, tool) in self.tools.iter().enumerate() {
            if !is_tool_name(tool.name) {
                return Err(ServerError::ToolName(tool.name));
            }
            if self
                .tools
                .iter()
                .take(index)
                .any(|other| other.name == tool.name)
            {
                return Err(ServerError::RepeatedTool(tool.name));
            }
            let schema = json::parse(tool.input_schema.as_bytes()).map_err(|error| {
                ServerError::SchemaNotJson {
                    tool: tool.name,
                    error,
                }
            })?;
            if schema.get("type").and_then(Value::as_str) != Some("object") {
                return Err(ServerError::SchemaNotObject(tool.name));
            }
            schemas.push(schema);
        }
        Ok(schemas)
    }
}

/// Whether `name` is 1 to 128 characters, each an ASCII letter or digit, `_`, `-`, or `.`.
fn is_tool_name(name: &str) -> bool {
    (1..=128).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

/// The arguments of one call to a tool: the members of the `arguments` object the client sent,
/// in the order it sent them.
///
/// The runtime checks only that `arguments` is an object; each tool checks its own arguments
/// and returns a [`ToolError`] for one it can't use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    members: Vec<(String, Value)>,
}

impl Args {
    /// The value of the argument called `name`, if the client sent it.
    ///
    /// The JSON reader refuses a message that repeats a name, so a name sent by a client has
    /// one value. If `Args` was built with a name twice, this returns the last.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.members
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value)
    }

    /// The names of the arguments the client sent, in its order, so a tool can refuse one it
    /// doesn't know.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.members.iter().map(|(name, _)| name.as_str())
    }
}

impl From<Vec<(String, Value)>> for Args {
    /// The arguments with these members, in this order.
    fn from(members: Vec<(String, Value)>) -> Self {
        Self { members }
    }
}

/// Why a tool couldn't do what it was asked: a message for the agent that called it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolError(String);

impl ToolError {
    /// The error with this message.
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ToolError {}

/// What is wrong with a server's definition, as [`Server::check`] finds it.
///
/// Definitions are code in this crate, so each of these is a bug in Agenticforge, not in what a
/// client sent.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ServerError {
    /// This tool name isn't 1 to 128 characters, each an ASCII letter or digit, `_`, `-`, or
    /// `.`.
    ToolName(&'static str),
    /// Two tools have this name.
    RepeatedTool(&'static str),
    /// A tool's input schema isn't JSON.
    SchemaNotJson {
        /// The tool's name.
        tool: &'static str,
        /// What the JSON reader found.
        error: json::Error,
    },
    /// This tool's input schema isn't an object whose `type` is `"object"`.
    SchemaNotObject(&'static str),
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ToolName(tool) => write!(
                f,
                "the tool name {tool:?} isn't 1 to 128 characters, each an ASCII letter or \
                 digit, '_', '-', or '.'"
            ),
            Self::RepeatedTool(tool) => write!(f, "two tools are named {tool:?}"),
            Self::SchemaNotJson { tool, .. } => {
                write!(f, "the input schema of the tool {tool:?} isn't JSON")
            }
            Self::SchemaNotObject(tool) => write!(
                f,
                "the input schema of the tool {tool:?} isn't an object whose \"type\" is \
                 \"object\""
            ),
        }
    }
}

impl std::error::Error for ServerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::SchemaNotJson { error, .. } => Some(error),
            Self::ToolName(_) | Self::RepeatedTool(_) | Self::SchemaNotObject(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;

    use super::*;

    /// The checks read a tool's name and schema, never call it.
    fn never_called(_: &Context, _: &Args) -> Result<String, ToolError> {
        Err(ToolError::new("the checks don't call tools"))
    }

    const fn tool(name: &'static str, input_schema: &'static str) -> Tool {
        Tool {
            name,
            description: "A tool",
            input_schema,
            call: never_called,
        }
    }

    const OBJECT: &str = r#"{"type": "object"}"#;

    fn check(tools: &'static [Tool]) -> Result<(), ServerError> {
        Server {
            name: "test",
            version: "1.0.0",
            tools,
        }
        .check()
    }

    #[test]
    fn accepts_a_server_with_no_tools() {
        assert_eq!(check(&[]), Ok(()));
    }

    #[test]
    fn accepts_every_allowed_character_and_both_name_lengths() {
        const LONGEST: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-.\
                               abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_";
        const TOOLS: &[Tool] = &[tool("a", OBJECT), tool(LONGEST, OBJECT)];
        assert_eq!(LONGEST.len(), 128);
        assert_eq!(check(TOOLS), Ok(()));
    }

    #[test]
    fn rejects_an_empty_tool_name() {
        const TOOLS: &[Tool] = &[tool("", OBJECT)];
        assert_eq!(check(TOOLS), Err(ServerError::ToolName("")));
    }

    #[test]
    fn rejects_a_tool_name_of_129_characters() {
        const NAME: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\
                            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        assert_eq!(NAME.len(), 129);
        assert_eq!(
            check(&const { [tool(NAME, OBJECT)] }),
            Err(ServerError::ToolName(NAME))
        );
    }

    #[test]
    fn rejects_a_tool_name_with_another_character() {
        for name in ["a b", "a/b", "a:b", "é", "a\n"] {
            let tools: &'static [Tool] = Box::leak(Box::new([tool(name, OBJECT)]));
            assert_eq!(check(tools), Err(ServerError::ToolName(name)), "{name:?}");
        }
    }

    #[test]
    fn rejects_the_second_tool_with_a_name() {
        const TOOLS: &[Tool] = &[tool("a", OBJECT), tool("b", OBJECT), tool("a", OBJECT)];
        assert_eq!(check(TOOLS), Err(ServerError::RepeatedTool("a")));
    }

    #[test]
    fn rejects_an_input_schema_that_is_not_json() {
        let Err(ServerError::SchemaNotJson { tool: name, error }) =
            check(&const { [tool("a", "{type: object}")] })
        else {
            panic!("the schema isn't JSON");
        };
        assert_eq!(name, "a");
        assert!(matches!(error, json::Error::Malformed { .. }), "{error:?}");
    }

    #[test]
    fn rejects_an_input_schema_that_is_not_an_object_of_type_object() {
        for schema in [
            "[]",
            r#""object""#,
            "{}",
            r#"{"type": "string"}"#,
            r#"{"type": ["object"]}"#,
        ] {
            let tools: &'static [Tool] = Box::leak(Box::new([tool("a", schema)]));
            assert_eq!(
                check(tools),
                Err(ServerError::SchemaNotObject("a")),
                "{schema}"
            );
        }
    }

    #[test]
    fn reports_the_first_problem_in_the_order_of_the_tools() {
        const TOOLS: &[Tool] = &[tool("a", "[]"), tool("b c", OBJECT)];
        assert_eq!(check(TOOLS), Err(ServerError::SchemaNotObject("a")));
    }

    #[test]
    fn parses_each_input_schema_in_order() {
        const TOOLS: &[Tool] = &[
            tool("a", OBJECT),
            tool("b", r#"{"type": "object", "required": ["x"]}"#),
        ];
        let server = Server {
            name: "test",
            version: "1.0.0",
            tools: TOOLS,
        };
        let schemas = server.input_schemas().unwrap();
        assert_eq!(
            schemas,
            [
                json::parse(OBJECT.as_bytes()).unwrap(),
                json::parse(br#"{"type": "object", "required": ["x"]}"#).unwrap(),
            ]
        );
    }

    #[test]
    fn describes_each_server_error() {
        let not_json = json::parse(b"{").unwrap_err();
        let cases = [
            (
                ServerError::ToolName("a b"),
                "the tool name \"a b\" isn't 1 to 128 characters, each an ASCII letter or \
                 digit, '_', '-', or '.'",
            ),
            (ServerError::RepeatedTool("a"), "two tools are named \"a\""),
            (
                ServerError::SchemaNotJson {
                    tool: "a",
                    error: not_json.clone(),
                },
                "the input schema of the tool \"a\" isn't JSON",
            ),
            (
                ServerError::SchemaNotObject("a"),
                "the input schema of the tool \"a\" isn't an object whose \"type\" is \"object\"",
            ),
        ];
        for (error, message) in cases {
            assert_eq!(error.to_string(), message);
        }
        let with_source = ServerError::SchemaNotJson {
            tool: "a",
            error: not_json.clone(),
        };
        assert_eq!(
            with_source.source().map(ToString::to_string),
            Some(not_json.to_string())
        );
        assert!(ServerError::ToolName("a b").source().is_none());
    }

    #[test]
    fn args_gives_each_value_by_name_and_the_names_in_order() {
        let args = Args::from(vec![
            ("b".to_owned(), Value::from(1_i64)),
            ("a".to_owned(), Value::from("x")),
        ]);
        assert_eq!(args.get("a"), Some(&Value::from("x")));
        assert_eq!(args.get("b"), Some(&Value::from(1_i64)));
        assert_eq!(args.get("c"), None);
        assert_eq!(args.names().collect::<Vec<_>>(), ["b", "a"]);
    }

    #[test]
    fn args_gives_the_last_value_of_a_repeated_name() {
        let args = Args::from(vec![
            ("a".to_owned(), Value::from(1_i64)),
            ("a".to_owned(), Value::from(2_i64)),
        ]);
        assert_eq!(args.get("a"), Some(&Value::from(2_i64)));
    }

    #[test]
    fn default_args_are_empty() {
        let args = Args::default();
        assert_eq!(args.get("a"), None);
        assert_eq!(args.names().count(), 0);
    }

    #[test]
    fn a_context_gives_the_root_it_was_made_with() {
        let context = Context::new("projects/example");
        assert_eq!(context.root(), Path::new("projects/example"));
        assert_eq!(context.clone(), context);
    }

    #[test]
    fn a_tool_error_shows_its_message() {
        assert_eq!(
            ToolError::new("no entry is numbered 7").to_string(),
            "no entry is numbered 7"
        );
    }
}
