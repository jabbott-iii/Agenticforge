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

//! The `{{name}}` agent, whose instructions are in `agent.md` beside this file
//! (`docs/subsystems/modules.md`).
//!
//! [`MODULE`] describes it to the binary. An agent that needs tools of its own lists them in
//! [`TOOLS`], each with the function that runs it, as "Tools" in `docs/subsystems/mcp.md`
//! describes, and `agenticforge mcp {{name}}` serves them. With none, it has no server.

use crate::catalog::{Module, ModuleKind};
use crate::mcp::Tool;

/// The module's description, which `src/modules.rs` lists.
pub(crate) const MODULE: Module = Module {
    name: "{{name}}",
    version: "0.1.0",
    summary: "Say in one sentence what the {{name}} agent does",
    kind: ModuleKind::Agent,
    tools: TOOLS,
};

/// The tools the agent's server serves, in the order `tools/list` gives them.
const TOOLS: &[Tool] = &[];
