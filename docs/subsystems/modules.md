# Subsystem: `modules`

A module is an agent or an MCP server that Agenticforge ships: one folder of Markdown and
first-party Rust under `catalog/agents/` or `catalog/mcp-servers/`, compiled into the binary
([ADR-0007](../adr/0007-agent-and-mcp-server-modules.md)). Modules are how Agenticforge grows:
adding a capability is adding a folder. Task M4.3 built the format, its scaffold, and the version
check. Task M4.4 added the first module, the MCP server `doctrina`, task M4.5 the second, the MCP
server `roadmap`, and task M4.8 the third, the agent `security-reviewer`. Task M4.6 installs MCP
servers in a project, as entries in each client's configuration file ([`clients.md`](clients.md),
"MCP server entries"), and task M4.7 installs agents, as a file for each client that the agent's
module lists ([`clients.md`](clients.md), "Rendering an agent").

## Why modules in one binary

The user asked that agents include both Markdown and any code they need, and that more agents and
MCP servers be added over time. Compiling each module into the one binary means installing a
module never downloads anything, an agent's tools are always the same version as the agent, and
every module goes through the same checks. The cost is a larger binary, which is reported and not
limited ([ADR-0014](../adr/0014-binary-size-tracked.md)), and Rust as the only language for module
code.

## The folder

```text
catalog/agents/<name>/
  agent.md        # the agent's instructions, with front matter (agents only)
  README.md       # for people: what it does, what it may touch, its tools, and the clients an
                  # agent is for; `show` prints it
  CHANGELOG.md    # one section per version, newest first
  mod.rs          # describes the module, and holds its code or declares its submodules
  <file>.rs       # more of the module's code, in this folder or in folders of its own, if any
catalog/mcp-servers/<name>/
  README.md, CHANGELOG.md, mod.rs, and any more Rust files
```

`<name>` is 1 to 64 characters of `[a-z0-9-]`, with no leading, trailing, or double hyphen, the
Agent Skills rule for names, so it is valid in every client's file and tool names. An agent and an
MCP server never share a name, because `agenticforge mcp <name>` finds a module's server by its
name.

`cargo xtask catalog` reads each module's folder without following symbolic links, and refuses:

- a module folder that is a symbolic link or a file, or whose name breaks the rule above;
- a folder without `README.md`, `CHANGELOG.md`, and `mod.rs`, or an agent without `agent.md`;
- any other file, unless it is Rust: a `.rs` file whose name and folders are lowercase Rust names
  (`[a-z][a-z0-9_]*`), as `tools.rs` or `tools/secret_scan.rs`;
- a symbolic link, or anything else that isn't a file or a folder;
- a Markdown file that isn't UTF-8 or is over 1 MiB, the limit for every embedded file
  ([`catalog.md`](catalog.md));
- a `CHANGELOG.md` with no version at its head ("`CHANGELOG.md`" below);
- and an `agent.md` whose front matter has no `name` that is its folder's name, or no
  `description`.

## `mod.rs`

Built in M4.3 as described here, in `src/catalog/module.rs`. Each module exports one description,
`MODULE`, which the generated `src/modules.rs` gathers:

```rust
pub(crate) const MODULE: Module = Module {
    name: "doctrina",            // the folder's name
    version: "0.1.0",            // the newest version in CHANGELOG.md
    summary: "Lists and reads the rules and skills of Doctrina", // one line, for `list`
    kind: ModuleKind::McpServer, // or, for an agent, ModuleKind::Agent(Agent { … })
    tools: TOOLS,                // the MCP tools it serves, each with the function that runs it
};
```

An agent's `kind` also says which clients it is for and what it may do (M4.7):

```rust
    kind: ModuleKind::Agent(Agent {
        // The clients it is installed for: only those that can hold it to its abilities.
        clients: &[Client::ClaudeCode, Client::Cursor, Client::Antigravity, Client::Copilot],
        // What it may do besides reading and searching files: here, nothing.
        abilities: &[],
    }),
```

The types it uses:

```rust
pub struct Module {
    pub name: &'static str,
    pub version: &'static str,
    pub summary: &'static str,
    pub kind: ModuleKind,
    pub tools: &'static [mcp::Tool], // mcp.md, "Tools"
}

pub enum ModuleKind { Agent(Agent), McpServer }

// What only an agent's module says, in src/catalog/agent.rs (M4.7).
pub struct Agent {
    pub clients: &'static [Client],
    pub abilities: &'static [Ability],
}

pub enum Client { ClaudeCode, Codex, Cursor, Antigravity, Copilot }

pub enum Ability { Edit, Run, Web } // edit files, run commands, use the web

impl Module {
    // The module's MCP server: its name, version, and tools. An MCP server always has one, even
    // with no tools yet; an agent has one only when it has tools.
    pub const fn server(&self) -> Option<mcp::Server>;
}

// Every module, in the order of their numbers, from src/modules.rs.
pub static MODULES: &[Module];

// The server of each module that has one, which `agenticforge mcp <name>` searches by name.
pub fn servers() -> impl Iterator<Item = mcp::Server>;
```

The code settled what the design left open:

- **The summary is written once, in `mod.rs`.** The index doesn't copy it: a module's entry reads
  `summary: crate::modules::m<number>::MODULE.summary`, so the two can't differ.
- **A module's server is its `tools`.** The design sketched a `server` field beside the tools;
  `Module::server` builds the server from the module's name, version, and tools instead, so they
  can't disagree.
- **An agent's limits are abilities, not tool names** (M4.7). The design listed, for an agent, the
  tools a client lets it use and the clients whose settings can hold it to them
  ([ADR-0007](../adr/0007-agent-and-mcp-server-modules.md), decision 2). Each client has its own
  names for its tools, so the module says what the agent may do, and
  [`clients.md`](clients.md), "Rendering an agent", turns each ability into each client's names.
  Every agent may read and search files, so that isn't an ability.
- **The two lists are part of the module's kind** (M4.7), and not fields of `Module`, so an MCP
  server can't have them, and an agent can't be without them.
- **`Client` is in the catalog,** not in `clients`, because a module can't use `clients`
  ([`01-architecture.md`](../01-architecture.md), "Layers"). Where each client reads is known only
  in `clients`.

A module's code uses the library through `crate::`, as `crate::mcp::Tool`, and never prints
([`mcp.md`](mcp.md)).

## `src/modules.rs`

Built in M4.3. `cargo xtask catalog` writes `src/modules.rs` from the register and the module
folders, and `--check` fails when it differs, as it does for the index. For each numbered module,
it compiles the module's `mod.rs` into the library as a module named `m` and its number, then
lists each one's `MODULE`:

```rust
use crate::catalog::Module;

#[path = "../catalog/mcp-servers/doctrina/mod.rs"]
pub(crate) mod m39;

/// Every module, in the order of their numbers.
pub static MODULES: &[Module] = &[m39::MODULE];
```

The command writes it in rustfmt's layout, as it writes the index. A blank line comes before each
module, because rustfmt sorts a run of `mod` items by name, which would put `m100` before `m39`.
`MODULES` is on one line when it has one item, or when its items joined by `, ` fit in 60 columns,
and otherwise has one item to a line: rustfmt never packs paths of two parts several to a line.
These layouts were checked against rustfmt 1.11.0's own output on 2026-12-09.

**Removing or renaming a module** breaks the build until `src/modules.rs` is rewritten, and
`cargo xtask` can't rebuild `xtask` while the library it's built on doesn't compile. So build
`xtask` first, with `cargo build -p xtask`, then remove or rename the folder, then run
`target/debug/xtask catalog`, adding `--rename <old> <new>` for a rename. It retires or renames
the module's number and rewrites both generated files.

## `agent.md`

The agent's instructions, in Markdown, with front matter that `xtask` reads and the client
bridges render ([`clients.md`](clients.md)):

```markdown
---
name: "security-reviewer"
description: "Reviews code and changes for vulnerabilities and leaked credentials, without editing anything. Use it before merging, or when asked for a security review."
---

You are a security reviewer. …
```

Only `name` and `description` are written in `agent.md`; the tools come from `mod.rs`, so one list
drives every client's rendering. `cargo xtask catalog` writes each description in the index
([`catalog.md`](catalog.md), "The generated index"), and the instructions are what follows the front
matter, so nothing reads YAML at run time (M4.7).

The instructions are the same for every client, so they can't count on a tool that one of them
lacks. In Antigravity, an agent that can't run commands can't search or list files
([`clients.md`](clients.md), "Rendering an agent"), so say what it should do there, for example ask
for the paths it needs. An agent for Copilot has at most 30,000 characters of instructions.

## `CHANGELOG.md`

A module's `CHANGELOG.md` lists its versions, newest first, each under a heading of its own:

```markdown
# Changelog of `doctrina`

## 0.2.0

- Adds the `read_skill` tool.

## 0.1.0

- The first version.
```

The first line that starts with `## ` names the newest version, as `MAJOR.MINOR.PATCH`: three
numbers with no leading zeros, and no `v`, date, pre-release, or build part. That version must be
the `version` in `mod.rs`, which a unit test checks. `catalog::Version` reads it and compares
versions as SemVer does.

## Versions

A module's installed content follows SemVer: a change to what it installs needs a new version
([ADR-0007](../adr/0007-agent-and-mcp-server-modules.md), decision 6). `cargo xtask catalog
--check` enforces it against `origin/main`. A module needs a newest version above the one in its
`CHANGELOG.md` there when any file in its folder other than `README.md` and `CHANGELOG.md` was
added, changed, or removed since `origin/main`, in a commit or not, including a new file that Git
doesn't track yet and `.gitignore` doesn't exclude. Those two files are never installed (the
maintainer's choice on 2026-12-09). A module that `origin/main` doesn't have yet needs no bump,
and neither does one that is gone here.

**A change to how agents are written needs a new version of each agent it changes** (M4.7).
`agenticforge update` writes an agent's files again only when the version in the record isn't this
one's, so without a new version, projects keep the old files. The code that writes them is in
`src/clients/agent.rs`, outside the module's folder, so `--check` can't notice; the review of such a
change has to.

The check compares with `origin/main` itself, as the register check does
([`catalog.md`](catalog.md)). CI checks a pull request merged with `main`, so there it sees only
the pull request's change. A branch that is behind `main` can fail locally for a module that
`main` changed since; merge `main` into it first.

To bump a version, change `version` in `mod.rs`, and add a section for it at the head of
`CHANGELOG.md` that says what changed.

## Code and MCP tools

A module's code serves MCP tools through the runtime in [`mcp.md`](mcp.md). `agenticforge mcp
<name>` runs the module's server. When an agent with tools is installed, its server is registered
as well with each client that its module lists, and the agent's tool list names those tools (M4.7).

## Scaffolding

Built in M4.3, in `xtask/src/new.rs`. `cargo xtask new agent <name>` and
`cargo xtask new mcp-server <name>` write the folder from the templates in `xtask/templates/`,
with `{{name}}` standing for the name, then run `cargo xtask catalog`, so the module gets the next
number and joins `src/modules.rs` and the index. The new module builds and passes the tests as it
is; its summary, `README.md`, and, for an agent, `agent.md` say what to write in them. The
library's tests compile each template's `mod.rs`, so a template that stops building fails there
first ([`xtask.md`](xtask.md)).

A new agent has no abilities, and is for Claude Code, Cursor, Antigravity, and Copilot, the four
clients that can keep it from changing files (M4.7).

## The first modules

| Module | Kind | Code | Task |
| --- | --- | --- | --- |
| `doctrina` | MCP server | tools to list, read, and search the embedded rules and skills ([`mcp.md`](mcp.md)) | M4.4, built |
| `roadmap` | MCP server | tools to read a project's roadmap tasks and decision records, through `install::Project` ([`mcp.md`](mcp.md)) | M4.5, built |
| `security-reviewer` | agent | a `secret-scan` MCP tool that finds credentials in files, by their known prefixes and forms ([`mcp.md`](mcp.md)) | M4.8, built |

`security-reviewer`'s instructions start from Grimoire's
`catalog/agents/security-reviewer/agent.md` as it stands at commit `700d685`, before task M1.1
deleted it. It keeps the clients that `cargo xtask new agent` gives a new one, and no abilities,
because a review needs none. M4.8 fitted the instructions to what the agent can do in those
clients:

- It can't run commands, so it can't run `git diff`. When a request names a change without showing
  it, the agent asks for the diff or for the paths of the changed files.
- In Antigravity it can't search or list files. There it reads the files that the request names and
  the ones they refer to, and asks for the paths of any others.
- It may not edit files, run commands, or use the network even where a client would let it. Cursor,
  for example, leaves the web open to a read-only agent ([`clients.md`](clients.md), "Rendering an
  agent").
- It calls `secret-scan` early in a review, weighs each match by its path and its kind instead of
  opening the file to read the secret, and lists what the tool didn't search among the limits of
  its report.
- It takes the names of files, as well as their text, for untrusted data.

## Invariants

1. Every module folder has `README.md`, `CHANGELOG.md`, and `mod.rs`, and an agent also has
   `agent.md`; anything else in it is Rust.
2. The name in `mod.rs`, the folder name, and `agent.md`'s `name` are the same, and an agent and an
   MCP server never share a name.
3. A module's version in `mod.rs` matches the newest section of its `CHANGELOG.md`.
4. A change to a module's files other than `README.md` and `CHANGELOG.md` since `origin/main`
   comes with a version above the one there.
5. An agent is installed only for the clients its `mod.rs` lists.
6. Every agent in the catalog has what its files are written from: its module, its description, and
   the instructions in its `agent.md`.

## Tests

| Invariant | Test |
| --- | --- |
| 1, 2 | in `xtask/src/catalog/`, the tests on fixture modules: `reads_a_module_and_numbers_it_after_the_skills`, `refuses_a_module_folder_without_its_files_or_with_others`, `refuses_a_module_s_markdown_that_the_index_cannot_embed`, `refuses_an_agent_md_without_the_agent_s_name_and_a_description`, `refuses_an_agent_and_an_mcp_server_of_one_name`, and `refuses_a_symbolic_link_where_a_module_or_its_files_belong`; and the tests of names and Rust paths in `module.rs` (M4.3) |
| 2, 3 | in `src/catalog/module.rs`, `every_module_is_the_entry_of_its_folder_and_its_version_heads_its_changelog`, over every module in the generated index (M4.3) |
| 4 | `cargo xtask catalog --check` in the `catalog` job of CI; in `xtask/src/catalog/`, `check_needs_a_new_version_for_a_change_to_what_a_module_installs` on a fixture repository (M4.3) |
| 5 | the tests of agents in [`clients.md`](clients.md), "Tests". They use two agents of a fixture catalog, because the binary's one agent has no abilities: the unit tests take it from `src/catalog/fixture.rs`, and `tests/cli.rs` has its own, which it passes to `cli::run` in the test's process (M4.7). `security_reviewer_is_installed_with_its_server_for_the_clients_its_module_lists` in `tests/cli.rs` installs the binary's own agent with the built binary (M4.8) |
| 6 | `every_agent_is_only_for_clients_that_can_hold_it_to_what_it_may_do` in `src/clients/tests.rs`, which reads each agent's profile; and in `src/catalog/mod.rs`, `gives_an_agent_s_profile_from_its_module_its_description_and_its_agent_md` and `gives_no_profile_for_an_agent_that_the_catalog_lacks_a_part_of` (M4.7) |
| the scaffold | in `xtask/src/new.rs`, the tests on fixture repositories, such as `new_writes_an_mcp_server_from_its_template_and_numbers_it`; in `src/catalog/module.rs`, `the_scaffolds_describe_a_first_version_of_their_kind`, which compiles each template (M4.3) and checks the new agent's clients and abilities (M4.7) |
| `src/modules.rs` | in `xtask/src/catalog/module.rs`, the tests of its layout (M4.3) |
| each tool | unit tests for every argument and every error, and an MCP conversation test: for `doctrina`, in its `mod.rs` and in `tests/mcp.rs` (M4.4); for `roadmap`, in its `mod.rs`, `tasks.rs`, and `decisions.rs` and in `tests/mcp.rs` (M4.5); for `security-reviewer`, in its `mod.rs`, `scan.rs`, and `credentials.rs`, in `tests/mcp.rs`, and in `tests/cli.rs` (M4.8) |

`cargo xtask coverage` counts each module's `mod.rs`, its tests included, toward the totals and
the floors, like the rest of the workspace ([ADR-0019](../adr/0019-coverage-counts-the-modules.md),
coverage counts the modules).
