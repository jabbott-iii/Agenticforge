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

//! A catalog of two agents, compiled only for the library's tests, so a test of what an agent
//! needs doesn't depend on the agents that the binary carries.

use super::{Ability, Agent, Catalog, Client, Description, Entry, File, Kind, Module, ModuleKind};
use crate::mcp::{Args, Context, Tool, ToolError};

/// The catalog: [`REVIEWER`] and [`WRITER`].
pub(crate) const AGENTS: Catalog = Catalog {
    entries: &[REVIEWER, WRITER],
    retired: &[],
    modules: &[
        Module {
            name: "reviewer",
            version: "0.2.0",
            summary: REVIEWER.summary,
            kind: ModuleKind::Agent(Agent {
                clients: &[
                    Client::ClaudeCode,
                    Client::Cursor,
                    Client::Antigravity,
                    Client::Copilot,
                ],
                abilities: &[],
            }),
            tools: &[
                SCAN,
                Tool {
                    name: "explain",
                    ..SCAN
                },
            ],
        },
        Module {
            name: "writer",
            version: "1.0.0",
            summary: WRITER.summary,
            kind: ModuleKind::Agent(Agent {
                clients: &Client::ALL,
                abilities: &Ability::ALL,
            }),
            tools: &[],
        },
    ],
    descriptions: &[
        Description {
            number: REVIEWER.number,
            text: "Reviews \"code\". Use it before merging.",
        },
        Description {
            number: WRITER.number,
            text: "Writes code.",
        },
    ],
};

/// An agent that only reads and searches, with two tools of its own, for every client but Codex.
pub(crate) const REVIEWER: Entry = Entry {
    number: 41,
    kind: Kind::Agent,
    name: "reviewer",
    summary: "Reviews code",
    paths: &[],
    files: &[
        File {
            path: "README.md",
            text: "# `reviewer`\n",
        },
        File {
            path: "agent.md",
            text: "---\nname: \"reviewer\"\ndescription: \"Reviews \\\"code\\\". Use it before \
                   merging.\"\n---\n\nYou review code.\n\nSay \"none\" when you find nothing.\n",
        },
    ],
};

/// An agent that may do everything, with no tools of its own, for every client.
pub(crate) const WRITER: Entry = Entry {
    number: 42,
    kind: Kind::Agent,
    name: "writer",
    summary: "Writes code",
    paths: &[],
    files: &[
        File {
            path: "README.md",
            text: "# `writer`\n",
        },
        File {
            path: "agent.md",
            text: "---\nname: \"writer\"\ndescription: \"Writes code.\"\n---\n\nYou write code.\n",
        },
    ],
};

/// A tool of [`REVIEWER`]'s own.
const SCAN: Tool = Tool {
    name: "scan",
    description: "A fixture",
    input_schema: r#"{"type": "object"}"#,
    call: answer,
};

/// What each tool does: it fails with its own message, so a test can tell that a server calls it.
fn answer(_: &Context, _: &Args) -> Result<String, ToolError> {
    Err(ToolError::new("the reviewer's tool"))
}
