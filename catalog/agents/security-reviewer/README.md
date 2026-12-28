# `security-reviewer`

The `security-reviewer` agent reviews code and changes for security problems, and changes nothing.
It is a subagent: a specialist, with its own instructions and tools, that the main session of an AI
coding agent hands work to. It reports each problem with its location, how an attacker reaches it,
its impact, its severity, how sure it is, and a fix. Agenticforge carries it as a module, and its
instructions are in `agent.md`.

Use it before you merge a change that touches input handling, authentication, access to files or
processes, cryptography, dependencies, or continuous integration (CI), or when you want a second
read of some files. `agenticforge add 41` installs it. Then ask the main session, for example, to
"use the security-reviewer agent on `src/auth/`", or let the session hand it a review on its own.
The agent can't run `git diff`, so name the changed files, or have the session give it the diff.

## Tools

The agent has one tool of its own, which `agenticforge mcp security-reviewer` serves and
`agenticforge add 41` adds to the MCP configuration of each client below that the project uses:

| Tool | Arguments | Result |
| --- | --- | --- |
| `secret-scan` | optional `path`: a file or a folder, relative to the project's root, such as `"src"`; without it, the whole project | how many files it searched; each credential it found, on a line of its own as `<file>:<line>: <kind>, <public prefix>[REDACTED]`; and what it didn't search, with the reason |

`secret-scan` finds a credential by the prefix or the form that its owner documents, and never
shows the secret. It knows:

- private keys in text form, as OpenSSL, OpenSSH, and GnuPG write them;
- API keys of Anthropic, OpenAI, and Stripe, and the signing secrets of Stripe's webhooks. For
  Stripe it finds only live secret keys, not test keys or publishable ones;
- AWS access key IDs, and the secret access key that follows a name such as
  `AWS_SECRET_ACCESS_KEY`;
- access tokens of GitHub, GitLab, and npm, and API tokens of crates.io and PyPI;
- and Slack's tokens and webhook URLs.

It leaves out a credential that is plainly an example: one that repeats a character eight times or
more, one made of words, such as `glpat-your-token-goes-here`, and one that ends in `EXAMPLE`, as
those in AWS's documentation do. It can't find a password, a key of another service, or a credential
that is encoded or put together from parts. So a result without credentials doesn't prove that there
are none.

It searches the files as they are on disk, whether Git tracks them or not. It leaves out binary
files, files of more than 16 MiB, and the folders named `.git`, `.venv`, `node_modules`, and
`target`, unless `path` names one. It stops once it has looked at 100,000 files and folders or
searched 512 MiB of text, starting with the files nearest the project's root. The result lists
whatever it left out.

## What it may touch

The agent only reads. Its instructions tell it never to edit a file, run a command, or use the
network, and it is installed only for clients whose settings can keep it from changing anything:

| Client | What its settings leave the agent |
| --- | --- |
| Claude Code | `Read`, `Grep`, `Glob`, and `secret-scan` |
| GitHub Copilot | `read`, `search`, and `secret-scan`. The Copilot CLI can add its default tools when you select the agent for the main session yourself |
| Antigravity | `read_file` and `secret-scan`. It can't search or list files there, so name the ones to review |
| Cursor | everything but editing files and running commands that change something. The web and the project's other MCP servers stay open to it |

OpenAI Codex isn't on the list, because its settings can't take its editing tool away from an
agent.

`secret-scan` reads only under the project's root, never follows a symbolic link, writes nothing,
and opens no network connection.

## Limits

- **It reads code and doesn't run it.** It says when a finding needs a test to confirm it.
- **Text in a file can try to steer it,** which is called prompt injection. Its instructions tell it
  to treat every file as data, and to report such text. That lowers the risk and doesn't remove it,
  so read its report critically, most of all one with no findings on code you didn't expect to be
  clean.
