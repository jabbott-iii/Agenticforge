# Subsystem: `mcp`

The runtime that lets Agenticforge's modules serve tools over the Model Context Protocol (MCP):
JSON-RPC 2.0 messages on standard input and output, one per line, answered one at a time
([ADR-0008](../adr/0008-mcp-over-stdio-in-the-binary.md), MCP over stdio in the binary). JSON-RPC
is a small protocol in which each request names a method and gets one response with the same
`id`. A client starts a server with `agenticforge mcp <name>`. Nothing here is built yet: tasks
M4.2, M4.4, and M4.5 build it.

## Why a small synchronous runtime over stdio

stdio needs no network listener, no TLS, and no OAuth, so it needs no cryptography, which
Agenticforge may not write or import. Every client in [`clients.md`](clients.md) can start a stdio
server. A client talks to one server process at a time over one pipe, so reading a message,
answering it, and reading the next is enough; threads or an async runtime would add risk and
third-party code. What this gives up: remote and shared servers, and answering two slow requests
at once.

## The loop

Planned in M4.2:

1. Read bytes from standard input up to `\n`. A line longer than 1 MiB is refused with a JSON-RPC
   error and skipped.
2. Parse it as one JSON-RPC message ([`formats.md`](formats.md)).
3. Answer a request with exactly one response line on standard output; answer nothing to a
   notification.
4. Exit with code 0 when standard input closes.

Nothing else is ever written to standard output; diagnostics go to standard error, as MCP's
stdio transport requires.

## Protocol versions

The runtime answers in the version the client asks for, from those it supports. As Grimoire's
register recorded on 2026-11-16 (MCP-SPEC in [`docs/specs.md`](../specs.md)):

| Version | How a session starts | Methods the runtime must answer |
| --- | --- | --- |
| 2025-11-25 | `initialize`, then `notifications/initialized` | `initialize`, `ping`, `tools/list`, `tools/call` |
| 2026-07-28 | no handshake: every request carries its protocol version in `_meta` | `server/discover`, `tools/list`, `tools/call` |

M4.2 checks both versions against the specification, and which versions the five clients send,
before writing the code, and records the result here.

## Tools

Each module registers its tools:

```rust
pub struct ToolDef {
    pub name: &'static str,         // [A-Za-z0-9_.-], unique within the server
    pub description: &'static str,
    pub input_schema: &'static str, // a JSON Schema object, as JSON text
    pub read_only: bool,            // sent as the readOnlyHint annotation
    pub call: fn(&Args, &Context) -> Result<ToolResult, ToolError>,
}
```

A tool error is returned as a tool result with `isError: true`, so the agent sees it; a protocol
error, such as an unknown method, is a JSON-RPC error with its standard code. Every tool in the
first modules is read-only.

## The `doctrina` server

Planned in M4.4. Tools over the catalog embedded in the binary, so an agent can look up a rule
or skill without it being installed:

| Tool | Arguments | Result |
| --- | --- | --- |
| `list_entries` | optional `kind` | every entry's number, kind, name, and summary |
| `get_entry` | `number` or `name` | the entry's full text |
| `search` | `query` | entries whose name or text contains the query, ignoring case, with the matching lines |

## The `roadmap` server

Planned in M4.5. Read-only tools over a project that follows Doctrina's `roadmap-and-docs.md`
rule: a roadmap of tasks such as `- [ ] **M1.2 — area: title**` with `Depends:` lines, and
decision records cited as `ADR-NNNN`:

| Tool | Arguments | Result |
| --- | --- | --- |
| `next_task` | none | the first unticked task whose `Depends` are all ticked, with its text |
| `get_task` | `id` | the task's text and whether it is ticked |
| `list_tasks` | optional `milestone`, optional `state` | each task's ID, title, and state |
| `get_decision` | `id` | the decision record's text |

The server reads `docs/roadmap.md` and the records in `docs/adr/`, under the root that `--root`
names, or the current folder. It reads only files under that root, refuses symbolic links, and
reads at most 4 MiB from any file. Other layouts, read from the project's own copy of
`roadmap-and-docs.md`, are to decide in M4.5.

## Invariants

1. Standard output carries only complete JSON-RPC messages, one per line.
2. Every request gets exactly one response with its `id`, and no notification gets one.
3. A message over the size limit, or malformed, gets an error, and the server keeps running.
4. The server exits when standard input closes.
5. No tool writes a file or opens a network connection.

## Tests

| Invariant | Test |
| --- | --- |
| 1 to 4 | conversation tests in `tests/mcp.rs` that start the built binary and script each protocol version (M4.2) |
| 3 | hostile-input tests: a 2 MiB line, truncated JSON, a batch, a request without `id`, and unknown methods (M4.2) |
| 5 | review, and tests that each tool's results come only from the catalog or the files it is documented to read (M4.4, M4.5) |
| each tool | unit tests for every argument and every error, on fixture roadmaps for `roadmap` (M4.4, M4.5) |
