# Subsystem: `mcp`

The runtime that lets Agenticforge's modules serve tools over the Model Context Protocol (MCP):
JSON-RPC 2.0 messages on standard input and output, one per line, answered one at a time
([ADR-0008](../adr/0008-mcp-over-stdio-in-the-binary.md), MCP over stdio in the binary). JSON-RPC
is a small protocol in which each request names a method and gets one response with the same
`id`. A client starts a server with `agenticforge mcp <name>`. Task M4.2 built the runtime, in
`src/mcp/`. Task M4.4 built the first server, `doctrina`, task M4.5 built `roadmap`, and task M4.8
built the one that serves the `security-reviewer` agent's tool.

## Why a small synchronous runtime over stdio

stdio needs no network listener, no TLS, and no OAuth, so it needs no cryptography, which
Agenticforge may not write or import. Every client in [`clients.md`](clients.md) can start a stdio
server. A client talks to one server process at a time over one pipe, so reading a message,
answering it, and reading the next is enough; threads or an async runtime would add risk and
third-party code. What this gives up: remote and shared servers, and answering two slow requests
at once.

## The loop

Built in M4.2 as `mcp::serve`, in `src/mcp/mod.rs` and `src/mcp/line.rs`:

1. Read bytes from standard input up to `\n`, keeping at most 1 MiB (1,048,576 bytes,
   `MAX_MESSAGE_BYTES`, the JSON reader's own limit). The rest of a longer line is read and
   dropped without being kept, so memory stays bounded whatever arrives, and the line gets an
   Invalid Request error (-32600) with a null `id`. The last line counts without a `\n`. A line
   of only spaces, tabs, and carriage returns is skipped. A carriage return before the `\n` is
   JSON whitespace, so `\r\n` line endings work too.
2. Parse it as one JSON-RPC message with the JSON reader ([`formats.md`](formats.md)).
3. Answer a request with exactly one response line on standard output, written as compact JSON
   and flushed at once. Answer nothing to a notification, or to a response, since the server
   sends no requests.
4. Return when standard input ends; `agenticforge mcp` then exits with code 0.

Nothing else is ever written to standard output; diagnostics go to standard error, as MCP's
stdio transport requires. A failure to read standard input or to write standard output stops the
loop, and `agenticforge mcp` reports it on standard error and exits with code 1
([`cli.md`](cli.md)).

## Reading a message

Built in M4.2, in `src/mcp/message.rs`, from JSON-RPC 2.0 (JSONRPC in
[`docs/specs.md`](../specs.md)). Each problem gets one error response, and the loop goes on:

| The message | The answer |
| --- | --- |
| Not JSON as RFC 8259 defines it (a byte order mark, a comment, or a repeated key included), not UTF-8, or nested more than 64 levels deep | -32700 Parse error, naming the line and column where it has one, with a null `id` |
| An array, a JSON-RPC batch | -32600, `batches aren't supported`, with a null `id`: MCP removed batches in 2025-06-18 |
| Not an object, or an `id` that isn't a string or an integer | -32600, with a null `id`; MCP forbids a null `id` |
| No `method`, a `method` that isn't a string, or a `jsonrpc` that isn't `"2.0"` | -32600, with the request's `id` |
| `params` that is a number, string, Boolean, or null | -32600: JSON-RPC allows only an array or an object |
| `params` that is an array | -32602: no MCP method takes one |
| No `method`, but a `result` or an `error` | Nothing: it is a response |
| A notification, valid or not | Nothing |

Members the runtime doesn't know are ignored. An integer `id` is echoed exactly, from the most
negative 64-bit integer to the largest unsigned one.

## Protocol versions

Checked against the specification on 2026-12-05 (MCP-SPEC in [`docs/specs.md`](../specs.md)),
and built in M4.2, in `src/mcp/session.rs`:

| Version | How a session starts | Methods the runtime answers |
| --- | --- | --- |
| 2025-11-25 | `initialize`, then `notifications/initialized` | `initialize`, `ping`, `tools/list`, `tools/call` |
| 2026-07-28 | no handshake: every request carries its protocol version in `_meta` | `server/discover`, `tools/list`, `tools/call` |

The runtime is what MCP 2026-07-28 calls dual-era: it chooses the version for each request.

- **A request whose `params._meta` names `io.modelcontextprotocol/protocolVersion`** is answered
  in 2026-07-28, with nothing kept from earlier requests.
  - The version must be `"2026-07-28"`; any other gets -32022, `Unsupported protocol version`,
    with `data` `{"supported": ["2026-07-28", "2025-11-25"], "requested": …}`.
  - `_meta` must be an object, and must hold `io.modelcontextprotocol/clientCapabilities` as an
    object; otherwise -32602.
  - Every result starts with `"resultType": "complete"` and ends with
    `_meta["io.modelcontextprotocol/serverInfo"]`, the server's name and version.
  - `server/discover` lists both versions in `supportedVersions`. It and `tools/list` send a
    `ttlMs` of 3600000 (one hour) and a `cacheScope` of `"public"`: a server's tools are compiled
    into the binary and hold no user data, and a new binary is a new process.
  - `ping` and `initialize` get -32601, because 2026-07-28 removed them.
- **Any other request** is answered in 2025-11-25:
  - `initialize` needs a string `protocolVersion` (else -32602) and always answers 2025-11-25,
    whatever was asked. 2025-11-25 lets a server answer with another version it supports, and the
    client decides whether to go on; Codex asks for 2025-06-18 and accepts any answer
    (MCP-CLIENTS).
  - A second `initialize` gets -32600.
  - `tools/list` and `tools/call` before `initialize` get -32600, naming both ways to go on. The
    specification doesn't say what a server does with them.
  - The tools work as soon as `initialize` is answered; `notifications/initialized` isn't
    waited for.
  - `ping` gets `{}`, before `initialize` and after.
  - `server/discover` without the version in `_meta` gets -32602, as a 2026-07-28 request missing
    a required field.
- Both kinds of request may come on one connection, in any order. A 2026-07-28 request neither
  needs nor changes the 2025-11-25 handshake. An unknown method gets -32601 in either version.

The clients checked on 2026-12-05, and Antigravity CLI on 2026-12-27 (MCP-CLIENTS in
[`docs/specs.md`](../specs.md)), need both versions. GitHub Copilot in VS Code sends 2025-11-25,
and Codex sends 2025-06-18 by default but accepts 2025-11-25 back. Antigravity CLI, Claude Code's
v2 runtime, and Codex in an opt-in mode ask for 2026-07-28 first. Cursor and the Copilot CLI don't
say.

## Tools

Built in M4.2, in `src/mcp/registry.rs`. Each module's server is a `Server`, and each of its
tools a `Tool`:

```rust
pub struct Server {
    pub name: &'static str,    // what `agenticforge mcp <name>` takes
    pub version: &'static str, // sent as the server's version
    pub tools: &'static [Tool],
}

pub struct Tool {
    pub name: &'static str,         // 1 to 128 of [A-Za-z0-9_.-], unique within the server
    pub description: &'static str,
    pub input_schema: &'static str, // a JSON Schema object, as JSON text
    pub call: fn(&Context, &Args) -> Result<String, ToolError>,
}

pub struct Context {
    root: PathBuf, // the folder `--root <dir>` names, or the current folder; `root()` gives it
}
```

- `Server::check` refuses a tool name outside the rule, two tools with one name, and an input
  schema that isn't JSON or whose `"type"` isn't `"object"`. `serve` runs it before it reads
  anything, and a unit test runs it on every built-in server.
- `catalog::servers()` gives the servers built into the binary, which `agenticforge mcp <name>`
  looks up by name: the server of each module in `catalog::MODULES` that has tools, and of each
  MCP server module, even one without tools ([`modules.md`](modules.md)). Task M4.3 replaced
  M4.2's empty `mcp::SERVERS` with it, so the list comes from the modules and can't be edited by
  hand. Today it gives three servers: `doctrina` (M4.4), `roadmap` (M4.5), and
  `security-reviewer` (M4.8).
- A tool gets the `Context` that `serve` was given, and its arguments as `Args`, the members of
  the `arguments` object, and returns its text, which goes out as one `{"type": "text"}` block with `isError: false`.
- A `ToolError` goes out as a result with `isError: true` and its message as the text, so the
  agent sees it. A protocol error is a JSON-RPC error: a `name` that isn't a string or
  `arguments` that isn't an object get -32602, and an unknown tool gets -32602,
  `Unknown tool: <name>`, as the specification's example does.
- Every tool is listed with the annotation `readOnlyHint: true`, because no tool writes
  (invariant 5).

M4.2 changed the plan's sketch in three places:

- It has no `read_only` field: every tool is read-only, so a field could only be wrong. A tool
  that writes needs a new decision first.
- It had no `Context`. M4.5 added it, because the `roadmap` server needs the root it reads
  under. `agenticforge mcp <name> --root <dir>` gives `serve` a `Context` with that folder, or
  with the current folder when `--root` is missing. The context holds only the root, because no
  tool needs more, and the runtime never reads the folder itself.
- A result is text, without `structuredContent`, which no planned tool needs.

## The `doctrina` server

Built in M4.4, in `catalog/mcp-servers/doctrina/mod.rs`, entry number 39. Tools over the catalog
embedded in the binary, so an agent can look up a rule or skill without it being installed:

| Tool | Arguments | Result |
| --- | --- | --- |
| `list_entries` | optional `kind`, `"rule"` or `"skill"` | every entry's number, kind, name, and summary, one to a line, as `<number> <kind> <name>: <summary>` |
| `get_entry` | `number` or `name`, not both | the entry's full text |
| `search` | `query`, 1 to 1,000 characters | entries whose name or text contains the query, ignoring case, with the matching lines |

The code settled what the design left open:

- **Doctrina's rules and skills only.** The tools leave out the modules, `doctrina` included,
  because the server serves Doctrina; `get_entry` refuses a module's number, naming the module.
- **A name a rule and a skill share is refused**, with both numbers, because each kind names its
  own entries. No name is shared today.
- **A skill with several files** gives each one after a line `==> <path> <==`, as `head` prints
  several files, its `SKILL.md` first and the others in the order of their paths. Every entry
  has one file today, so `get_entry` gives that file as it is.
- **`search` matches within one line**, ignoring case as `str::to_lowercase` lowers both the
  query and each line, so `RÉSUMÉ` matches `résumé`; it isn't full Unicode case folding, so `SS`
  doesn't match `ß`. It gives each matching entry as `list_entries` does, then up to 5 of its
  lines (`MAX_LINES_PER_ENTRY`), each as `  <file>:<line number>: <line>`, cut after 200
  characters with `…` (`MAX_LINE_CHARS`), then `  … and <count> more` for the rest. The limits
  keep the answer to a query that matches most lines short: on 2026-12-09, `the` matched 7,071
  lines, 644,671 bytes, in Doctrina's 38 rules and skills, and its response was 34,136 bytes,
  near the 26,861 of `get_entry` for the rule `rust`; `get_entry` gives the whole text. With no match, it says so in
  a result, not an error.
- **Each tool checks its own arguments.** The input schemas use only `type`, `properties`,
  `description`, `enum`, and `required`, so a client that drops other keywords gets the same
  answers, and each tool refuses an argument it doesn't know, a value of the wrong type, and a
  `number` outside 0 to 4,294,967,295. Every refusal is a result with `isError: true`, as MCP
  asks for invalid arguments (MCP-SPEC, read again on 2026-12-09), with a message that says what
  to send instead.

## The `roadmap` server

Built in M4.5, in `catalog/mcp-servers/roadmap/`, entry number 40. Read-only tools over a project
that keeps its roadmap and decision records as Doctrina's `roadmap-and-docs.md` rule describes,
so an agent can find the next task, or read one task or record, without reading the whole
roadmap:

| Tool | Arguments | Result |
| --- | --- | --- |
| `next_task` | none | the first unticked task whose `Depends` tasks are all ticked: its state, its line, and its text; or, when there is none, the first unticked task and what it waits on |
| `get_task` | `id` | the task's state, which is ticked, unblocked, or blocked and by which tasks, its line, and its text |
| `list_tasks` | optional `milestone`, optional `state` | each task's ID, title, and state, one to a line, as `<ID> — <title> — <state>` |
| `get_decision` | `id`, such as `ADR-0008` | the decision record's text, after a line that names its file or the line its section starts on |

It reads two fixed layouts and no other, the maintainer's choice on 2026-12-10, recorded on M4.5:

- **The roadmap** is `docs/roadmap.md`. A task is a line that starts, at its first column, with
  `- [ ] **` or `- [x] **`, then its ID, ` — `, its title, and `**`. Its text is that line and
  every blank or indented line after it, without the blank lines at its end. Its `Depends` line
  is the first line of its text that starts, after its indentation, with `- Depends:`, with the
  deeper-indented lines after it, and names tasks by the first word of each item between commas;
  `none` names none. Its milestone is the ID at the start of the `##` heading above it, such as
  `M1` for `## M1 — A clean workspace`. Nothing inside a code fence counts, read as
  `formats::markdown` reads fences.
- **The decision records** are the files of `docs/adr/`, one record each, whose name is the
  record's number, `-`, a title, and `.md` in any case. When `docs/adr/` is missing, they are the
  sections of `docs/decisions.md` whose heading, of any level, starts with the record's ID, such
  as `## ADR-0008 — MCP over stdio`, the example that Doctrina's rule gives; a section runs to the
  next heading of its level or higher. An ID is `ADR-` and 4 to 9 digits.

Reading the project's own copy of `roadmap-and-docs.md` to find other layouts was left out: the
copy says where the documents are in prose, which a tool can't read reliably. The two layouts
cover the examples that the rule's **Project details** give, `docs/` and `docs/decisions.md`,
and the folder of one file per record that this repository uses.

The code settled what the design left open:

- **The server reads the project through `install::Project`**, the only reader confined to the
  project root ([`install.md`](install.md)), the maintainer's choice on 2026-12-10. So it refuses
  a symbolic link, which it never follows, and a path whose case differs from the name on disk,
  and reads at most 1 MiB of a file, `install`'s limit, instead of the 4 MiB the plan named. This
  repository's `docs/roadmap.md` was 117,348 bytes on 2026-12-10. `Project::list`, added for it,
  lists the names in `docs/adr/` without following a link.
- **Each call reads the files again**, so an agent that ticks a task sees the change at its next
  call, and the server keeps nothing between requests.
- **The state of a task** is `ticked`, `unblocked`, or `blocked by` each `Depends` task that isn't
  ticked, in its order, with `(no such task)` after an ID the roadmap doesn't have, so a typo in a
  `Depends` line shows instead of blocking the task in silence.
- **A roadmap the server can't read whole is refused**, not read in part: a code fence that never
  closes, which would hide every task after it, two tasks with one ID, a roadmap with no tasks,
  and, in `docs/decisions.md`, two sections for one record or a fence that never closes. Each
  error names the lines.
- **Each tool checks its own arguments**, as `doctrina`'s do: it refuses an argument it doesn't
  know, a value of the wrong type, and an `id` or `milestone` that is empty or longer than 100
  characters (`MAX_ID_CHARS`), so an error that quotes one stays short.

## The `security-reviewer` server

Built in M4.8, in `catalog/agents/security-reviewer/`, entry number 41. It serves the one tool of
the `security-reviewer` agent, so `agenticforge add 41` registers it only with the clients that the
agent's module lists ([`clients.md`](clients.md)):

| Tool | Arguments | Result |
| --- | --- | --- |
| `secret-scan` | optional `path`, a file or a folder relative to the project root; without it, the whole project | how many files it searched; each credential it found, one to a line, as `<path>:<line>: <kind>, <public prefix>[REDACTED]`; and what it didn't search, with the reason |

```text
Searched 3 files. Found 3 possible credentials in 2 files:

.env:1: AWS access key ID, AKIA[REDACTED]
.env:2: AWS secret access key, [REDACTED]
deploy/key.pem:1: private key, -----BEGIN OPENSSH PRIVATE KEY-----[REDACTED]

Not searched:

- 1 folder that another tool fills: .git
```

It finds a credential by its form, which its owner documents (CREDENTIALS in
[`docs/specs.md`](../specs.md)):

- **Most have a prefix** that all of their kind share, such as `ghp_`, with enough of the right
  characters after it. The prefix has to start a word, so the `sk-` in `task-` doesn't count. The
  end of an escape counts as the start of a word, such as `\n` in a JSON string, or `%3D` in a URL.
- **A private key** is one of eight first lines, such as `-----BEGIN PRIVATE KEY-----`, with a line
  of base64 within the next 512 bytes: 40 characters or more, with a digit and letters of both
  cases. Text that only names the first line, as this line does, has no such line after it.
- **AWS's secret access key** has no prefix. The tool finds the 40 characters after its name, as in
  `aws_secret_access_key = …`, and none without that name.
- **An example is left out,** except of a private key: one that ends in `EXAMPLE` or `EXAMPLEKEY`,
  as AWS's own do, or whose first characters, as many as its form needs, repeat one of them eight
  times in a row or are words, as in `glpat-your-token-goes-here`.

It can't find a password, a connection string, a key of another service, or a credential that is
encoded or split into parts, and it doesn't search the Git history. The tool's description says so
to the agent, and "no credential of a known form" in a result says it again.

What it searches, and what it leaves out and names in the result:

| Left out | Why |
| --- | --- |
| the folders named `.git`, `.venv`, `node_modules`, and `target`, unless `path` leads to or into one | they hold other people's files, build output, or Git's compressed data, often more than the rest of the project together |
| a symbolic link, and anything that is neither a file nor a folder | the tool never follows a link ([`install.md`](install.md)), and reading a named pipe could wait forever |
| a binary file: a zero byte in its first 8,000, as Git tells one. UTF-16 text with a byte order mark, which Windows PowerShell writes, is text | most are images, archives, or programs built from text that it does search, and a match in one has no line to name |
| a file of more than 16 MiB, and a folder with more than 100,000 entries | so that one of them can't use up what a call may search |
| what it has no permission to read | the result gives the system's reason |

The code settled what the design left open:

- **No part of a secret is shown,** where the task asked only that a whole one never is. The type
  that holds a credential keeps its place, its kind, and its public prefix, and nothing after that,
  so no later change to the output can show more by mistake. The agent's context, its transcript,
  and its report would otherwise each be a new copy of the secret.
- **The names of files are as untrusted as their text.** A credential in a name is masked too. A
  line break, any other control character, and a character that changes the direction of text are
  written as escapes, such as `\u{a}`, so a name can't pass for a line of the result. A path is cut
  after 300 characters.
- **The result stays short.** It gives the first 10 credentials of a file, the first 20 files with
  any, and the first 10 names for each reason, and counts the rest.
- **One call ends in seconds.** It stops once it has looked at 100,000 entries or searched 512 MiB,
  and names the folders that are left, for calls of their own. It goes level by level, with the
  files of a folder first, so what it did search is what is nearest the root, such as `.env`.
  On an Intel Core i7-11800H under Linux, on 2026-12-27, a release build searched 401 MiB of text in
  0.5 to 0.7 s, and 99,000 small files in 1,000 folders, as many entries as one call looks at, in
  0.5 to 0.6 s. The files were already in memory, and other programs were running.
- **Text made to be slow to search only costs time in proportion to its length.** The search reads
  a run of characters once, or only as far as it needs to. The slowest of 281 such texts, a file of
  nothing but `-`, took 0.4 to 0.6 s there for 16 MiB, so a call that searches 512 MiB of it takes
  about 20 s at most.
- **It reads only through `install`,** the one reader confined to the project root. `Project::list`
  gives only names that Agenticforge would write, so M4.8 added `Project::folder`, which gives every
  name ([`install.md`](install.md)). Each part of `path` is looked for in the listing of the folder
  before it, so `..` and an absolute path are refused, and a path through a link is too.
- **It searches files whether Git tracks them or not,** because a credential in an ignored file is
  one step from a commit. The agent's instructions say to weigh that before reporting one.
- **It refuses an argument it doesn't know,** as the other servers do.

## Invariants

1. Standard output carries only complete JSON-RPC messages, one per line.
2. Every request gets exactly one response with its `id`, and no notification gets one.
3. A message over the size limit, or malformed, gets an error, and the server keeps running.
4. The server exits when standard input closes.
5. No tool writes a file or opens a network connection.
6. `secret-scan` shows no part of a credential but the prefix that all of its kind share, in a
   result or in an error.

## Tests

| Invariant | Test |
| --- | --- |
| 1 to 4 | conversation tests in `tests/mcp.rs` (M4.2), which script each protocol version, and both on one connection, through `mcp::serve` with a fixture server, and compare each response byte for byte; `converse` checks that every line is one JSON-RPC message |
| 1 to 4 | `every_built_in_server_answers_on_standard_output_and_exits_when_input_closes` in `tests/cli.rs` (M4.2), which starts the built binary for each server that `catalog::servers()` gives; `doctrina_answers_a_2025_11_25_conversation_through_the_binary` and `doctrina_answers_a_2026_07_28_conversation_through_the_binary` in `tests/mcp.rs` (M4.4), which run `agenticforge mcp doctrina` and compare each response byte for byte, one request ending in `\r\n`; and the `roadmap_` tests there (M4.5), which run `agenticforge mcp roadmap` in each version, on the fixture projects `tests/fixtures/projects/roadmap/`, through `--root`, and `roadmap-decisions/`, as the current folder, and on this repository; and the `security_reviewer_` tests there (M4.8), which run `agenticforge mcp security-reviewer` in each version on the same two fixture projects |
| 3 | hostile-input tests in `tests/mcp.rs` (M4.2): a 2 MiB line, a line of exactly 1 MiB and one a byte longer, truncated JSON, text that isn't JSON or UTF-8, a batch, a repeated key, ids that are null or fractional, a wrong `jsonrpc`, `params`, `_meta`, `name`, or `arguments`, and unknown methods and tools, each followed by a request that is answered; and unit tests of the line reader in `src/mcp/line.rs` for every size of the reader's chunks |
| 4 | `the_server_returns_when_input_ends_mid_message` in `tests/mcp.rs`, and `mcp_serves_the_named_server_until_standard_input_ends` in `src/cli/mod.rs` (M4.2) |
| 5 | review, and tests that each tool's results come only from the catalog or the files it is documented to read: `doctrina`'s unit tests give it a fixture catalog and check every result against it (M4.4); `roadmap`'s give it temporary projects and check every result against their files, including a symbolic link it refuses, a file over 1 MiB, and a folder it can't list (M4.5); and `secret-scan`'s give it temporary projects, including links to files and folders outside them, which it never follows, a socket, and a file and a folder it can't read (M4.8) |
| 6 | `secret_scan_never_gives_any_part_of_a_secret` in `catalog/agents/security-reviewer/mod.rs`, which searches generated projects with credentials in their files and in the names of their files, and, for the errors, `secret_scan_refuses_a_path_with_nothing_there` and `secret_scan_checks_its_arguments` there; and `finds_generated_credentials_among_generated_text_and_masks_them_all` in `credentials.rs` beside it (M4.8) |
| each tool | unit tests for every argument and every error, in `catalog/mcp-servers/doctrina/mod.rs` on a fixture catalog and on the real one (M4.4), in `catalog/mcp-servers/roadmap/` on fixture roadmaps and decision records (M4.5), and in `catalog/agents/security-reviewer/` on temporary projects whose credentials each test makes up (M4.8). There, `searches_a_long_run_of_starts_in_time_that_grows_only_with_its_length` in `credentials.rs` fails when the search of a text made to be slow takes more than 10 s: it takes milliseconds, and would take minutes if its time grew with the square of the text's length. `security_reviewer_finds_each_credential_by_the_command_its_entry_runs_and_masks_it` in `tests/cli.rs` has the built binary find one credential of each kind, by the command in the project's `.mcp.json`, and none in a project with every entry installed; `roadmap_gives_the_first_unblocked_task_of_this_repository` in `tests/mcp.rs` checks `next_task` on this repository against a separate scan of `docs/roadmap.md` |

M4.2 drove the runtime through the library because the binary had no server to run until M4.4.
A server only for tests would ship in the binary, or need code that behaves differently under
test, which `.claude/rules/testing.md` forbids. The fixture server still checks every answer of
the runtime, and the conversations with `doctrina` check the binary.
