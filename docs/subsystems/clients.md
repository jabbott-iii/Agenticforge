# Subsystem: `clients`

Where each kind of entry goes, so that any LLM coding agent can use it: a standard layout that
every agent can follow through `AGENTS.md`, Agent Skills, and MCP, plus bridges for the five
clients whose own locations differ ([ADR-0004](../adr/0004-standard-conventions-for-any-llm.md),
standard conventions for any LLM). This module turns entries into a plan of changes for
[`install.md`](install.md) to check and apply. Task M2.6 built it in `src/clients/` for rules,
skills, and the `AGENTS.md` block, task M4.6 added MCP servers, task M4.9 put Google's Antigravity
in Gemini CLI's place ([ADR-0020](../adr/0020-antigravity-replaces-gemini-cli.md), Antigravity
replaces Gemini CLI as a supported client), and task M4.7 added agents.

## Why a standard layout plus bridges

No single file is read by every client, but `AGENTS.md` comes close: in November 2026 its site
listed 23 supporting tools. `.agents/skills/` is Agent Skills' cross-client convention, and MCP
is shared by every client named here. Writing those first serves agents Agenticforge has never
heard of. Bridges then cover the clients that read elsewhere, so each of them loads entries
natively. Rules keep the one location Doctrina's own skills expect, `.claude/rules/`, and keep
one copy, so a user fills in **Project details** once. What this trades away: a rule's `paths`
scope works natively only in Claude Code, and other agents rely on the `AGENTS.md` block to tell
them the scope.

## Which clients a project uses

When `add` runs, a client counts as used if the project has one of its markers, or if `--client`
names it ([ADR-0018](../adr/0018-clients-detected-by-markers.md), clients detected by markers).
Markers are files a user or the client creates, never ones Agenticforge writes for a project that
doesn't use the client, so an `add` doesn't switch on a bridge by itself:

| Client | `--client` | Markers |
| --- | --- | --- |
| Claude Code | `claude-code` | `CLAUDE.md`, `CLAUDE.local.md`, `.claude/CLAUDE.md`, `.claude/settings.json`, `.claude/settings.local.json` |
| Codex | `codex` | `.codex/`, `AGENTS.override.md` |
| Cursor | `cursor` | `.cursor/` |
| Antigravity | `antigravity` | `GEMINI.md`, `.agents/mcp_config.json`, `.agents/rules/`, `.agents/agents/`, `.agent/` |
| GitHub Copilot | `copilot` | `.github/copilot-instructions.md`, `.github/instructions/`, `.github/agents/`, `.github/skills/` |

Built in M2.6 as `Client`, `Client::markers`, and `detect` in `src/clients/mod.rs`, which looks
for each marker with `Project::contains` in `src/install/`. M4.7 moved `Client` to
`src/catalog/agent.rs`, because an agent's module lists its clients and a module can't use
`clients`; `clients::Client` is still its name here:

- A marker counts only under its exact name, in the same case, so a project is read the same way
  on Linux, macOS, and Windows. `claude.md` isn't a marker.
- A marker can be a file, a folder, or a symbolic link; the link counts, and isn't followed. A
  marker inside a folder that is a symbolic link or a file doesn't count, because Agenticforge
  never looks through a link.
- `.agents/` alone isn't a marker of Antigravity, because Agenticforge puts every project's skills
  in `.agents/skills/`. Neither is `.gemini/`, which holds Gemini CLI's settings. A project that has
  only those needs `--client antigravity`.
- Each marker was checked against its client's documentation: on 2026-12-06 (CC-MEM, CODEX-AGENTS,
  CODEX-CONFIG, CURSOR-SKILLS, COPILOT-INSTR, and COPILOT-SKILLS in
  [`docs/specs.md`](../specs.md)), and Antigravity's on 2026-12-27 (ANTIGRAVITY-CONTEXT,
  ANTIGRAVITY-MCP, and ANTIGRAVITY-AGENTS).

The record of installed entries keeps the set of clients, and later commands add to it, never
remove from it (removing a client is in the backlog). Built in M2.7: `add` uses the clients the
record lists, those `detect` finds, and those `--client` names, and writes all of them back to the
record ("The record of installed entries" in [`install.md`](install.md)). A client found or named
after an entry was installed gets that entry's bridges at the next `add`, when the entry came
from the binary's own Doctrina commit.

## The layout

Each row names the register entries in [`docs/specs.md`](../specs.md) it relies on, which the task
checks again before writing the code. The rows for rules, skills, and the block are built, in M2.6,
as `plan` in `src/clients/mod.rs`. `plan` takes the entries and the clients, and returns a
`CreateFile` for each file and an `UpdateBlock` for `AGENTS.md`, last, so the block is written after
the files it lists. It plans each entry once, in the order of the numbers, and each skill's files in
the order of their paths, in `.agents/skills/` first, then in `.claude/skills/`. M2.7 split `plan`
into the two parts it is built from, for `add` to use with the record: `files(entry, clients)`
returns each file of one entry with its path and text, and `block_update(entries)` returns the
`UpdateBlock` for `AGENTS.md`. `add` skips the files the record lists, and passes every installed
entry to `block_update`, not only the new ones, so the block keeps listing the earlier ones;
choosing `ReplaceFile` for a file an earlier `add` wrote comes with `update` in M3.2. On 2026-12-06
the register entries for rules and skills still held: Claude Code reads neither `.agents/skills/`
nor anything else under `.agents/`, so its skill bridge stays.

From M4.7, `plan`, `files`, and `server_entries` also take the `Catalog` that the entries are from
([`catalog.md`](catalog.md)). An entry holds a rule's or a skill's whole text, but an agent's files
are written from its module and its description too, which the catalog keeps beside the entries.

| Kind | Standard location | Bridges | Register | Task |
| --- | --- | --- | --- | --- |
| Rule | `.claude/rules/<name>.md`, copied as is | none | CC-MEM, AGENTSMD | M2.6 |
| Skill | `.agents/skills/<name>/`, copied as is | Claude Code: `.claude/skills/<name>/` | SKILLS, CC-SKILL, CODEX-SKILLS, CURSOR-SKILLS, ANTIGRAVITY-SKILLS, COPILOT-SKILLS | M2.6 |
| Agent | `.claude/agents/<name>.md` | each only if the module lists the client: Copilot: `.github/agents/<name>.agent.md`; Antigravity: `.agents/agents/<name>.md`; Codex: `.codex/agents/<name>.toml` | CC-AGENT, CURSOR-AGENTS, COPILOT-AGENTS, ANTIGRAVITY-AGENTS, CODEX-SUBAGENTS | M4.7 |
| MCP server, or an agent with tools of its own | an entry in `.mcp.json` | Codex: an entry in `.codex/config.toml`; Cursor: in `.cursor/mcp.json`; Antigravity: in `.agents/mcp_config.json` | CC-MCP, COPILOT-MCP, CODEX-CONFIG, CURSOR-MCP, ANTIGRAVITY-MCP | M4.6; Antigravity, M4.9; agents, M4.7 |
| All | the managed block in `AGENTS.md` | none | AGENTSMD, ANTIGRAVITY-CONTEXT | M2.6 |

## The `AGENTS.md` block

The block tells any agent what is installed and how to use it. Built in M2.6 as `block` in
`src/clients/block.rs`, for rules and skills; this is the block for the rules `rust` and
`writing` and the skills `fix-doc-drift` and `next-task`:

```markdown
<!-- agenticforge:begin -->
## Installed by Agenticforge

Read every rule below before you plan, edit, or run project checks. Follow a rule that applies to
every file throughout the task. Follow a rule with patterns only when your work touches a file
that one of them matches, including files added to the task later.

| Rule | File | Applies to |
| --- | --- | --- |
| `rust` | `.claude/rules/rust.md` | `**/*.rs`, `**/Cargo.toml` |
| `writing` | `.claude/rules/writing.md` | every file |

Skills are in `.agents/skills/`: `fix-doc-drift`, `next-task`.
<!-- agenticforge:end -->
```

- The "Applies to" patterns are each rule's `paths` front matter, in the rule's order. The catalog
  index carries them as `Entry::paths` ([`catalog.md`](catalog.md), "The generated index"), so
  nothing reads front matter at run time. `cargo xtask catalog` refuses a pattern that the table
  can't show as it is: one that is empty, starts or ends with a space, or holds a character other
  than printable ASCII, or a backtick or `|`.
- Rules come first, then skills, then agents, then MCP servers, each in the order of their numbers,
  and each entry once. A kind with nothing installed is left out, and with nothing installed at all
  the block says "Nothing is installed."
- Built in M4.6: the MCP servers' line, after the skills and a blank line, names the command that
  starts each one, such as "MCP servers are started with `agenticforge mcp <name>`: `doctrina`,
  `roadmap`."
- Built in M4.7: the agents' line, after the skills, names the file that every project has for each
  one, such as "Agents are in `.claude/agents/<name>.md`: `security-reviewer`." A client that knows
  agents finds its own file without the block; the line is for any other. An agent's MCP server
  isn't listed, because its tools are only for the agent, whose own file names them.
- The text is in English, for agents to read. It ends with `\n`, and holds no marker line.

[`install.md`](install.md), "Managed blocks", says how the block is put into `AGENTS.md`.

## Rendering an agent

Built in M4.7 as `file` in `src/clients/agent.rs`, from the register entries CC-AGENT,
COPILOT-AGENTS, ANTIGRAVITY-AGENTS, CURSOR-AGENTS, and CODEX-SUBAGENTS, checked on 2026-12-27.

Every client takes an agent as a name, a description that says when to use it, and instructions.
They differ in how a file says what the agent may do: each has its own names for the tools, and its
own fields. So a module says it once, as the clients it is for and the agent's abilities
([`modules.md`](modules.md), "`mod.rs`"), and `file` writes one client's file from the agent's
`Profile`: its name, description, instructions, abilities, and tools.

| Client | File | What it holds |
| --- | --- | --- |
| Claude Code; Cursor and VS Code read it too | `.claude/agents/<name>.md` | front matter with `name`, `description`, and `tools`, and `readonly: true` for Cursor when the agent may neither edit nor run commands; then the instructions |
| GitHub Copilot | `.github/agents/<name>.agent.md` | front matter with `name`, `description`, `tools`, and `strict-tools-list: true`; then the instructions |
| Antigravity | `.agents/agents/<name>.md` | front matter with `name`, `description`, `tools`, and `inheritMcp: false`, and `mcpServers` for an agent with tools of its own; then the instructions |
| Codex | `.codex/agents/<name>.toml` | `name`, `description`, and `developer_instructions`; and `[features]` with `shell_tool = false` when the agent may not run commands |
| Cursor | none of its own | |

This is what each ability becomes. A cell names the tools that a client's file lists for an agent
with the ability, and leaves out for one without it, or says what the client does when its settings
have no such list. Every agent may read and search the project's files:

| The agent may | Claude Code | Copilot | Antigravity | Cursor | Codex |
| --- | --- | --- | --- | --- | --- |
| read and search files | `Read`, `Grep`, `Glob` | `read`, `search` | `read_file` | always | only with commands |
| edit files, `Ability::Edit` | `Edit`, `Write`, `NotebookEdit` | `edit` | `edit_file`, `write_file` | taken away by `readonly` | always |
| run commands, `Ability::Run` | `Bash`, `PowerShell` | `execute` | `run_command`, `manage_task` | taken away by `readonly`, when they change something | taken away by `shell_tool = false` |
| use the web, `Ability::Web` | `WebFetch`, `WebSearch` | `web` | `search_web` | always | always |
| use the tools of its own MCP server | `mcp__<name>__<tool>` for each one | `<name>/<tool>` for each one | the server, in `mcpServers` | always | always |
| use the tools of the project's other MCP servers | never | never | never | always | always |

What the code settled:

- **Which clients a module lists.** A module lists a client only when the client's settings can keep
  the agent from editing files, unless it has `Ability::Edit`, and from running commands, unless it
  has `Ability::Run`. So an agent that only reads can't change anything. Claude Code, Copilot, and
  Antigravity can hold every agent. Codex can't take its editing tool away, so it is only for an
  agent that may edit. Cursor's one limit covers both abilities, so it is for an agent that has both
  or neither. Claude Code is always listed, because its file is the standard one. A test checks
  every agent in the catalog, and that no agent for Copilot has more than the 30,000 characters of
  instructions that Copilot takes.
- **What Cursor and Codex can't limit.** The web and the project's other MCP servers stay open to an
  agent there, whatever its module says. A module whose agent must not reach them leaves those two
  clients out.
- **Cursor reads the standard file even when the module doesn't list Cursor.** Agenticforge can't
  prevent that, because the file is there for Claude Code. So an agent may show up in Cursor with
  abilities its module doesn't give it.
- **Each of the agent's own tools is named,** not all of them at once with `mcp__<name>__*` or
  `<name>/*`. So the file in the project says which tools the agent has, and a tool that a later
  version of the module adds reaches it only when `update` writes that version's file.
- **Copilot has its own file,** although it reads `.claude/agents/` too, because Claude Code's names
  for MCP tools aren't Copilot's. `strict-tools-list` keeps its CLI from adding default tools to an
  agent that another one starts. Its documentation says that the CLI can still add them when a user
  selects the agent for the main session, and it names no setting that prevents that.
- **In Antigravity, `tools` can't name an MCP tool.** An agent there can use the tools of every MCP
  server in the project, so `inheritMcp: false` takes them away, and `mcpServers` gives the agent
  its own server, with all of its tools.
- **In Antigravity, an agent that can't run commands can't search or list files either.** It opens
  each file by its path, which the request or another file has to name.
- **How the text is written.** The strings in front matter and TOML are in double quotes, with
  escapes that YAML and TOML read alike. Only Claude Code's `tools` has no quotes, because names
  separated by commas are the one form that VS Code documents for that file. A client reads the
  instructions of `agent.md` as they are, except that they end with exactly one line break.

A change here to what a file holds needs a new version of each agent it changes, because `update`
writes an agent's files again only when its module's version is another one ("Versions" in
[`modules.md`](modules.md)).

On 2026-12-27, Claude Code, Copilot CLI, Codex, and Antigravity CLI were run on the files that
`agenticforge add` wrote for two scratch agents: one that only reads, with a tool of its own, for
every client but Codex, and one with every ability, for every client. Each client gave the agents
the tools that the names in its column stand for, and Codex knew only the second agent. There were
two exceptions. Claude Code leaves out `Grep`, `Glob`, and `PowerShell` on Linux for an agent with
`Bash`, as its documentation says, and Copilot's `web` tools couldn't be checked. Cursor and VS Code
weren't run, so what this section says of them rests on their documentation.

Three of the four were run again that day on the files of the catalog's own agent,
`security-reviewer` (M4.8). Claude Code and Copilot CLI gave it their tools that read and search,
and `secret-scan`, and no others. In Claude Code and Antigravity CLI, it called `secret-scan` and
reviewed a scratch project.

## MCP server entries

Built in M4.6 as `server_entries` in `src/clients/mod.rs`, from the register entries CC-MCP,
COPILOT-MCP, CODEX-CONFIG, and CURSOR-MCP, checked again on 2026-12-10, and in M4.9 from
ANTIGRAVITY-MCP, checked on 2026-12-27. It returns one `ServerEntry` for each file: the path, the
key, and the fields, in the order they are written. Every entry starts the same command,
`agenticforge mcp <name>`, found on the user's `PATH`, and its key is the module's name. `.mcp.json`
gets an entry in every project, since Claude Code and Copilot read it and any other client may; each
other file only for its client.

Built in M4.7: an agent with tools of its own has an MCP server too, under the agent's name, so it
gets the same entries, but only for the clients its module lists. An agent without tools has none.
Antigravity reads the server from the agent's own file, and its entry in `.agents/mcp_config.json`
gives the main session the same server.

| File | Entry | For |
| --- | --- | --- |
| `.mcp.json` | `"mcpServers": { "<name>": { "command": "agenticforge", "args": ["mcp", "<name>"] } }` | every project |
| `.codex/config.toml` | `[mcp_servers.<name>]` with `command = "agenticforge"` and `args = ["mcp", "<name>"]` | Codex |
| `.cursor/mcp.json` | `"mcpServers": { "<name>": { "type": "stdio", "command": "agenticforge", "args": ["mcp", "<name>", "--root", "${workspaceFolder}"] } }` | Cursor |
| `.agents/mcp_config.json` | `"mcpServers": { "<name>": { "command": "agenticforge", "args": ["mcp", "<name>"] } }` | Antigravity |

Cursor's entry has `type`, which its documentation marks required. The `.mcp.json` entry has
none: Claude Code reads an entry with no `type` as stdio, and whether Copilot needs one isn't
documented (COPILOT-MCP).

**The project root** (the maintainer's choice on 2026-12-10): only Cursor's entry passes
`--root`, as `${workspaceFolder}`, which Cursor documents as the folder that holds
`.cursor/mcp.json`. The others pass none, so a server such as `roadmap` serves the folder the
client starts it in. No other client documents a variable for the project root that it expands
in `args`: Claude Code's `CLAUDE_PROJECT_DIR` is set in the server's environment and needs a
default, `${CLAUDE_PROJECT_DIR:-.}`, which gives the same folder; and none documents the working
directory of a stdio server. The checks in the clients on 2026-12-27 (M4.6 and M4.9) showed it for
Claude Code, Codex, and Antigravity CLI: each starts a server in the folder that the client itself
was started in. So `roadmap` finds the project when the client is started in the project's root.
Started in a subfolder, each still reads the project's entries but starts the servers there, where
`roadmap` finds no `docs/roadmap.md`. Cursor, whose entry passes `--root`, and Copilot weren't
checked.

Each of the five clients reads one of these files, so `add` prints no command for the user to
configure by hand. Copilot in VS Code is the uncertain case: it reads `mcpServers` in a
workspace-root `.mcp.json`, but its guided setup offers that file only while an experimental
setting is on (COPILOT-MCP).

## Invariants

1. Every installed entry appears in the `AGENTS.md` block, and the block lists nothing that isn't
   installed.
2. A bridge is written only for a client the project uses.
3. An agent is written, and its MCP server registered, only for the clients its module lists.
4. Configuration entries that Agenticforge didn't write are never changed.
5. Every path and key in the layout matches the register entry it cites, as last checked.
6. Every MCP server entry runs `agenticforge mcp <name>`, with its own name, in each client's
   file.
7. An agent's file lists the client's tools for the abilities its module gives it, and no others.
8. An agent's module lists only clients whose settings can keep the agent from editing files and
   from running commands, when the module doesn't let it.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | `installs_every_catalog_entry_for_every_client` and `plans_each_file_s_text_and_the_block_of_every_entry` in `src/clients/tests.rs`, and the tests in `src/clients/block.rs` (M2.6); end-to-end tests that compare the block with the record after `add`, `update`, and `remove` (M2.7, M3.3). Built for `remove` in M3.3: `remove_deletes_the_files_the_record_lists_and_updates_the_block_and_the_record` in `tests/cli.rs` checks that removing an entry leaves the block and the record that adding the others alone writes, and the unit tests in `src/cli/remove.rs` compare the block with the entries left. Built for `add` in M2.7: `add_with_yes_writes_the_files_the_block_and_the_record_and_exits_with_0` in `tests/cli.rs` compares the block and the record with their snapshots, `add_keeps_the_installed_entries_in_the_block_and_the_record` checks that adding two entries one at a time leaves the same project as adding both at once, and the unit tests in `src/cli/add.rs` compare the block with the entries installed after each `add` |
| 2, 3 | `plans_exactly_the_layout_for_a_project_with_each_client_s_markers_and_with_none`, `detects_each_client_by_each_of_its_markers`, `detects_no_client_from_the_files_agenticforge_writes`, and `no_marker_is_a_path_that_agenticforge_writes` in `src/clients/tests.rs`, on temporary projects (M2.6), and `detects_no_client_from_gemini_cli_s_settings` there (M4.9); for agents (M4.7), `an_agent_has_a_file_for_each_client_that_the_project_uses_and_its_module_lists`, `an_agent_has_no_file_for_a_client_its_module_does_not_list`, and the two tests of the same shape for its server entries there, and in `tests/cli.rs`, `agents_are_written_only_for_the_clients_their_module_lists_each_with_its_tool_limits`, `agents_with_tools_have_their_server_registered_with_the_clients_their_module_lists`, and `agents_go_only_in_the_standard_layout_of_a_project_that_uses_no_client`, on fixture projects; and for the catalog's own agent (M4.8), `security_reviewer_is_installed_with_its_server_for_the_clients_its_module_lists` there |
| 4 | built in M4.6: `mcp_entries_are_added_beside_the_servers_and_settings_each_file_holds` and `mcp_entries_are_removed_and_the_other_servers_and_settings_stay` in `tests/cli.rs`, on `tests/fixtures/formats/mcp.json` and `codex-config.toml`, which compare each file with its text before, byte for byte; `mcp_entries_exit_with_3_and_write_nothing_when_an_entry_it_did_not_write_is_in_the_way`; and the tests in `src/install/config.rs`. Built in M4.9: `mcp_entries_for_antigravity_go_beside_its_own_servers_and_never_in_gemini_cli_s_settings` in `tests/cli.rs` |
| 6 | built in M4.6: `an_mcp_server_has_an_entry_in_mcp_json_and_in_the_file_of_each_client_that_has_one` and `an_mcp_server_has_only_its_entry_in_mcp_json_for_claude_code_copilot_or_no_client` in `src/clients/tests.rs`, and `mcp_entries_are_added_beside_the_servers_and_settings_each_file_holds` in `tests/cli.rs`, which reads each entry's command back from the four files |
| 5 | a review step: each task that changes the layout updates `docs/specs.md` in the same change |
| 7 | built in M4.7: in `src/clients/agent.rs`, the test of each client's whole file, `each_ability_adds_its_own_tools_and_no_others`, `only_an_agent_that_may_neither_edit_nor_run_commands_is_read_only_in_cursor`, `only_an_agent_that_may_not_run_commands_has_no_shell_in_codex`, and `a_description_and_instructions_are_read_back_as_they_were`, a seeded property test; and in `tests/cli.rs`, the snapshot of every file that two agents have in a project with every client, and the whole text of each file of `security-reviewer` (M4.8) |
| 8 | built in M4.7: `every_agent_is_only_for_clients_that_can_hold_it_to_what_it_may_do` in `src/clients/tests.rs`, over every agent in the catalog, and `the_check_of_an_agent_s_clients_names_each_one_that_can_not_hold_it` there, which checks that check |
