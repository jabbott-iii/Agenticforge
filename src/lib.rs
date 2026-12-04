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

//! The library behind the `agenticforge` command.
//!
//! Agenticforge will list the rules and skills of [Doctrina] under numbers that never change, and
//! copy the ones a user types into the project in the current folder. It will also install agents
//! and Model Context Protocol (MCP) servers, programs that give AI coding agents tools to call.
//! The [roadmap] says which parts are built.
//!
//! # Where it fits
//!
//! The `agenticforge` package builds this library and the `agenticforge` binary ([ADR-0009], one
//! published package). The library serves two callers only: the binary, and `xtask`, the
//! repository's development tool, which is never published. It isn't a stable API, and any
//! release may change it. What users can rely on is the command: its subcommands, flags, exit
//! codes, entry numbers, and the files it writes in a project, as "[The public API]" lists them.
//!
//! # The parts
//!
//! The library has no modules yet. The table lists the planned ones, each with the roadmap task
//! that adds it. A module may use only the modules in its "May use" column, as "[Layers]" in the
//! architecture explains.
//!
//! | Module | What it will do | May use | Task |
//! | --- | --- | --- | --- |
//! | `formats` | Read and write JSON and TOML through the `cargobay-codec` crate ([ADR-0016]), the YAML front matter subset, and the sections of a Markdown rule | no other module | M1.9, M4.1 |
//! | `catalog` | Hold the entry types, the entry numbers, and the generated index of the embedded catalog | `formats` | M2.2, M4.3 |
//! | `mcp` | Run an MCP server over standard input and output: JSON-RPC messages, the protocol versions, and the tool registry | `formats` | M4.2 |
//! | `install` | Read and write files inside the project root only, apply plans, and keep the managed blocks and the record of installed entries | `formats` | M2.5, M3.1 |
//! | `clients` | Plan where each kind of entry goes for each client | `catalog`, `install`, `formats` | M2.6, M4.6, M4.7 |
//! | `cli` | Parse the arguments and the prompt, run the commands, and give each outcome its exit code | every module above | M2.3 |
//!
//! The agent and MCP server modules in `catalog/agents/` and `catalog/mcp-servers/` will be
//! compiled in through `modules.rs`, which `cargo xtask catalog` generates (M4.3). They may use
//! `catalog`, `mcp`, and `formats`.
//!
//! # What always holds
//!
//! - No code in the crate is `unsafe`: `unsafe_code = "forbid"` covers every crate in the
//!   workspace ([ADR-0013], no unsafe code).
//! - The library never prints. Clippy's `print_stdout` and `print_stderr` lints cover the whole
//!   workspace, and only the binary writes output.
//!
//! [Doctrina]: https://github.com/jabbott-iii/Doctrina
//! [roadmap]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md
//! [ADR-0009]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0009-one-published-package.md
//! [The public API]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/05-release.md#the-public-api
//! [Layers]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/01-architecture.md#layers
//! [ADR-0013]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0013-no-unsafe-code.md
//! [ADR-0016]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0016-cargobay-codec-for-json-and-toml.md
