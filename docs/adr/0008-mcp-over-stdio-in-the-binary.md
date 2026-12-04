# ADR-0008 — MCP servers run from the agenticforge binary, over stdio only

- **Status:** Accepted (the user approved the proposed default on 2026-12-03)
- **Date:** 2026-12-03

## Context

MCP defines two transports. Over **stdio**, the client starts the server as a child process and
exchanges JSON-RPC messages with it on standard input and output, one message per line. Over
**Streamable HTTP**, the server listens on an HTTP endpoint. MCP's authorization for HTTP servers
uses OAuth 2.1, which requires verifying signed access tokens; the specification says stdio
servers "SHOULD NOT" use it and take credentials from the environment instead.

As Grimoire's register recorded on 2026-11-16, the current final version of MCP is 2026-07-28,
which made the protocol stateless: `initialize` is gone, every request carries its protocol
version, and servers must implement `server/discover`. The version before it, 2025-11-25, starts
with `initialize`.

Grimoire's servers used `rmcp`, `tokio`, and `hyper`, plus `jsonwebtoken`, `rsa`, and `p256` for
OAuth. All are third party, and [ADR-0002](0002-no-third-party-code.md) allows none of them.

## Decision

**Decision** (the user approved the default on 2026-12-03):

1. Every MCP server is a module built into the `agenticforge` binary
   ([ADR-0007](0007-agent-and-mcp-server-modules.md)), and `agenticforge mcp <name>` runs it.
   Client configuration starts the server with that command.
2. stdio is the only transport. There is no HTTP transport and no OAuth.
3. The runtime is first party, synchronous, and single-threaded: it reads one message, answers
   it, and reads the next, with a limit on the size of each message (task M4.2).
4. The runtime speaks the protocol versions that the clients in
   [ADR-0004](0004-standard-conventions-for-any-llm.md) use when task M4.2 checks them, starting
   with 2025-11-25 and 2026-07-28.
5. The first two servers are `doctrina`, which looks up the embedded rules and skills (task M4.4),
   and `roadmap`, which reads a project's roadmap and decision records in the shape of Doctrina's
   `roadmap-and-docs.md` rule (task M4.5).

## Consequences

- Good: no network listener, so no remote attack surface and no cryptography.
- Good: installing a server writes configuration only; the binary is already there.
- Bad: no remote or shared servers. A client that supports only HTTP servers can't use these.
- Bad: two protocol versions to support while clients move from one to the other.
- Follow-up: tasks M4.2, M4.4, M4.5, and M4.6.

## Alternatives considered

- **Streamable HTTP on localhost without OAuth.** Rejected: the specification asks HTTP servers to
  conform to its authorization, and stdio covers every client in ADR-0004.
- **An exception for the official Rust SDK, `rmcp`.** Rejected: its tree is large and third
  party.

## Revisit when

A user needs a server that runs remotely or is shared by several clients, or a client drops stdio
support.
