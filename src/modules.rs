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

//! The agent and MCP server modules compiled into the binary: each one's `mod.rs`, from
//! `catalog/agents/<name>/` or `catalog/mcp-servers/<name>/`, as a module named after its number,
//! and `MODULES`, the description that each one exports.
//!
//! `cargo xtask catalog` writes this file from `catalog/numbers.txt` and the module folders. Never
//! edit it by hand: `cargo xtask catalog --check` fails when it differs from what the command would
//! write.

use crate::catalog::Module;

#[path = "../catalog/mcp-servers/doctrina/mod.rs"]
pub(crate) mod m39;

#[path = "../catalog/mcp-servers/roadmap/mod.rs"]
pub(crate) mod m40;

#[path = "../catalog/agents/security-reviewer/mod.rs"]
pub(crate) mod m41;

/// Every module, in the order of their numbers.
pub static MODULES: &[Module] = &[m39::MODULE, m40::MODULE, m41::MODULE];
