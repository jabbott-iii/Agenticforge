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
//! Agenticforge lists the rules and skills of [Doctrina], and the agents and Model Context Protocol
//! (MCP) servers it carries as modules, under numbers that never change, and installs the ones a
//! user types in the project in the current folder. An agent is a set of instructions that an AI
//! coding agent runs as a separate assistant, and an MCP server is a program that gives AI coding
//! agents tools to call. The [roadmap] says which parts are built.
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
//! The table lists the library's modules, each with the roadmap tasks that build it. All six
//! exist, and the tasks after the first in each row add to them. A module may use only the
//! modules in its "May use" column, as "[Layers]" in the architecture explains.
//!
//! | Module | What it does, or will do | May use | Task |
//! | --- | --- | --- | --- |
//! | [`formats`] | Reads and writes JSON and TOML through the `cargobay-codec` crate ([ADR-0016]), within its own size and depth limits, and splits a Markdown rule at the values of its **Project details** | no other module | M1.9, M4.1, M3.1 |
//! | [`catalog`] | Holds the entry types and the index that `cargo xtask catalog` generates: each of Doctrina's rules and skills, and each agent and MCP server module, under its number, with its summary, a rule's `paths` patterns, an agent's description, and its files compiled in, and each retired number; [`catalog::find`] turns a number into its entry. It also holds [`catalog::Module`], the description each module exports, with the clients an agent is for and what it may do ([`catalog::Agent`]); [`catalog::MODULES`], every module compiled in; and [`catalog::Catalog`], a whole catalog as one value, of which [`catalog::CATALOG`] is the binary's | `formats`, `mcp` | M2.2, M4.3, M4.7 |
//! | [`mcp`] | Runs an MCP server over standard input and output: JSON-RPC messages, two protocol versions, and the tool registry, which gives each tool an [`mcp::Context`] with the project root; the servers are the modules' ([`catalog::servers`]), and the ones built in today are `doctrina`, `roadmap`, and `security-reviewer` | `formats` | M4.2, M4.4, M4.5, M4.8 |
//! | [`install`] | Checks paths and plans against the project, writes and removes files inside the project root only, edits the managed block in a shared file such as `AGENTS.md`, reads and writes the record of installed entries, and merges the **Project details** a project filled in into a rule's new text, with the hash of a rule's text without its values that the record keeps; reads and lists the project's files for the modules, by name or all of them in turn; and edits entries in a client's JSON or TOML configuration file without changing the rest | `formats` | M2.5, M2.6, M2.7, M3.1, M3.2, M3.3, M4.5, M4.6, M4.8 |
//! | [`clients`] | Finds the clients a project uses by their marker files ([ADR-0018]), and plans where rules and skills go, each agent's file for each client its module lists, with that client's tool limits, each MCP server's entry in each client's configuration file, and the text of the `AGENTS.md` block | `catalog`, `install`, `formats` | M2.6, M4.6, M4.7 |
//! | [`cli`] | Parses the arguments, writes the output, gives each outcome its exit code, reads the numbers typed at the prompt, and runs `agenticforge list`, `show`, `add`, `update`, `remove`, and `mcp` | every module above | M2.3, M2.4, M2.7, M3.2, M3.3, M4.2, M4.5, M4.6, M4.7 |
//!
//! The agent and MCP server modules in `catalog/agents/` and `catalog/mcp-servers/` are compiled
//! in through `src/modules.rs`, which `cargo xtask catalog` generates (M4.3), and which
//! [`catalog::MODULES`] lists. They may use `catalog`, `mcp`, and `formats`, and [`install`]
//! only to read the project a server serves. The first is the MCP server `doctrina` (M4.4), whose
//! tools list, read, and search Doctrina's rules and skills. The second is the MCP server
//! `roadmap` (M4.5), whose tools read the project's roadmap tasks and decision records. The third
//! is the agent `security-reviewer` (M4.8), which reviews code without changing it, and whose tool
//! finds credentials in the project's files.
//!
//! # Example
//!
//! The binary is this `main`: it hands [`cli::run`] the arguments, a [`cli::Context`] with
//! standard input, whether a person is at the terminal, the project in the current folder, and
//! the catalog, then standard output and standard error, and exits with the code it returns.
//!
//! ```no_run
//! use std::io::IsTerminal;
//! use std::process::ExitCode;
//!
//! use agenticforge::catalog::CATALOG;
//! use agenticforge::cli::{self, Context, Interaction, Output};
//! use agenticforge::install::Project;
//!
//! fn main() -> ExitCode {
//!     let (stdin, stdout) = (std::io::stdin(), std::io::stdout());
//!     let interaction = if stdin.is_terminal() && stdout.is_terminal() {
//!         Interaction::Terminal
//!     } else {
//!         Interaction::Script
//!     };
//!     let context = Context {
//!         input: stdin.lock(),
//!         interaction,
//!         project: Project::new("."),
//!         catalog: CATALOG,
//!     };
//!     let mut output = Output::new(stdout.lock(), std::io::stderr().lock());
//!     cli::run(std::env::args_os().skip(1), context, &mut output).into()
//! }
//! ```
//!
//! # What always holds
//!
//! - No code in the crate is `unsafe`: `unsafe_code = "forbid"` covers every crate in the
//!   workspace ([ADR-0013], no unsafe code).
//! - The library never prints on its own. Clippy's `print_stdout` and `print_stderr` lints cover
//!   the whole workspace, and [`cli::Output`] writes only to the standard output and standard
//!   error that the binary hands it. While an MCP server runs, standard output carries only its
//!   messages.
//!
//! [Doctrina]: https://github.com/jabbott-iii/Doctrina
//! [roadmap]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/roadmap.md
//! [ADR-0009]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0009-one-published-package.md
//! [The public API]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/05-release.md#the-public-api
//! [Layers]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/01-architecture.md#layers
//! [ADR-0013]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0013-no-unsafe-code.md
//! [ADR-0016]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0016-cargobay-codec-for-json-and-toml.md
//! [ADR-0018]: https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0018-clients-detected-by-markers.md

pub mod catalog;
pub mod cli;
pub mod clients;
pub mod formats;
pub mod install;
pub mod mcp;
mod modules;
#[cfg(test)]
mod temp_project;
#[cfg(test)]
mod test_rng;

// The README is the crate's page on crates.io, and any Rust example in it is compiled and run as a
// doc test too.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
