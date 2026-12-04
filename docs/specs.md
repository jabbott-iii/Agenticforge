# Register of external specifications

This file lists every external format, protocol, registry, and service that Agenticforge relies
on. Each entry gives the primary source, the version or revision read, and the date it was
checked. Each entry names the tasks that rely on it, which check it again first.

**Rules for this file**

- Check an entry against its primary source again before you implement or change the code that
  depends on it, and update the entry in the same change, as `AGENTS.md` requires.
- Write only what the source says. Mark anything not confirmed **UNVERIFIED**, and never
  implement it from memory.
- **Carried over** means the fact was read from the primary source for Grimoire, on the date
  shown, and recorded in Grimoire's register (Git history before commit `700d685`). It hasn't been
  checked for Agenticforge yet; the task named checks it.
- Statuses: **Verified** means every fact below was read from the source on the date shown;
  **Carried over** as above; **Partial** lists its gaps; **UNVERIFIED** means not read yet.

## Register

| ID | Spec or source | Version checked | Primary URL | Status | Checked again in |
| --- | --- | --- | --- | --- | --- |
| DOCTRINA | Doctrina's layout, license, and conventions | commit `d1152234d1c6b5de739aabbe0bea9cf1bef99204` (2026-12-03) | https://github.com/jabbott-iii/Doctrina | Verified 2026-12-03 | M2.1 |
| CC-MEM, CC-SKILL, CC-AGENT, CC-MCP | Claude Code: memory and rules, skills, subagents, `.mcp.json` | CLI 2.1.326 and 2.1.327 | https://code.claude.com/docs/en/ | Carried over, 2026-11-16 and 2026-11-17 | M2.6, M4.6, M4.7 |
| SKILLS | Agent Skills specification | unversioned; spec file at `217be54873` (2026-08-04) | https://agentskills.io/specification | Carried over, 2026-11-16 | M2.6 |
| AGENTSMD | `AGENTS.md` | unversioned; repository at `d001185d79` (2026-09-10) | https://agents.md | Carried over, 2026-11-16 | M2.6 |
| CODEX-AGENTS, CODEX-CONFIG, CODEX-SKILLS, CODEX-SUBAGENTS | OpenAI Codex CLI | `rust-v0.169.0` (2026-11-13) | https://github.com/openai/codex | Carried over, 2026-11-16 | M2.6, M4.6, M4.7 |
| CURSOR-RULES, CURSOR-MCP, CURSOR-SKILLS, CURSOR-AGENTS | Cursor | IDE 3.27 and CLI v2026.10.22 | https://cursor.com/docs/ | Carried over, Partial, 2026-11-16 | M2.6, M4.6, M4.7 |
| GEMINI-CONTEXT, GEMINI-SETTINGS, GEMINI-SKILLS, GEMINI-AGENTS | Gemini CLI | v0.68.0 (2026-11-10) | https://github.com/google-gemini/gemini-cli | Carried over, 2026-11-16 and 2026-11-17 | M2.6, M4.6, M4.7 |
| COPILOT-INSTR, COPILOT-SKILLS, COPILOT-AGENTS, COPILOT-MCP | GitHub Copilot | CLI v1.0.112; VS Code 1.146.0 | https://docs.github.com/en/copilot | Carried over, Partial, 2026-11-16 | M2.6, M4.6, M4.7 |
| MCP-SPEC | Model Context Protocol | 2026-07-28 (final) and 2025-11-25 | https://modelcontextprotocol.io/specification | Carried over, 2026-11-16 | M4.2 |
| JSONRPC | JSON-RPC 2.0 | | https://www.jsonrpc.org/specification | UNVERIFIED | M4.2 |
| JSON | RFC 8259, the JSON format | RFC 8259 (December 2017), STD 90 | https://www.rfc-editor.org/rfc/rfc8259 | Verified 2026-12-04 | M1.5, M4.1 |
| TOML | TOML | | https://toml.io/en/ | UNVERIFIED | M4.1 |
| GFM | GitHub Flavored Markdown: code spans, fenced code blocks, links, link reference definitions, autolinks, and raw HTML | 0.29-gfm (2019-04-06); `test/spec.txt` at `828322d1ee4facdab56f0d3edccb13e9af90dcd2` (2023-03-25) | https://github.github.com/gfm/ | Verified 2026-12-04 | M1.6 |
| GH-ANCHORS | GitHub's heading anchors and relative links | docs fetched 2026-12-04; 2,626 anchors GitHub rendered | https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax | Partial, 2026-12-04 | M1.6 |
| CRATES-OWNERS | crates.io owners API | | https://crates.io/api/v1/crates/{name}/owners | Verified 2026-12-03 | M1.5, M1.9 |
| CARGO-METADATA | `cargo metadata` output | format version 1; Cargo 1.100.0 | https://doc.rust-lang.org/cargo/commands/cargo-metadata.html | Verified 2026-12-04 | M1.5 |
| LLVM-COV | Rust's instrumentation-based coverage and the `llvm-tools` component | | https://doc.rust-lang.org/rustc/instrument-coverage.html | UNVERIFIED | M1.10 |
| RUNNERS | GitHub-hosted runners | docs fetched 2026-11-16 | https://docs.github.com/en/actions/reference/runners/github-hosted-runners | Carried over, Partial, 2026-11-17 | M1.7, M5.3 |
| GHA-SEC | GitHub Actions hardening, pinning, and workflow lockfiles | docs fetched 2026-12-04 | https://docs.github.com/en/actions/reference/security/secure-use | Verified 2026-12-04 | M1.5, M1.7 |
| GHA-USES | GitHub Actions workflow syntax: workflow files and `uses` | docs fetched 2026-12-04 | https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax | Partial, 2026-12-04 | M1.5, M1.7 |
| ATTEST | Artifact attestations and immutable releases | `actions/attest` v4.2.2 | https://github.com/actions/attest | Carried over, 2026-11-17 | M5.4, M6.1 |
| CRATES-TP | crates.io trusted publishing | `rust-lang/crates-io-auth-action` v1.0.6 | https://crates.io/docs/trusted-publishing | Carried over, 2026-11-17 | M5.5 |
| OCI-GHCR | OCI images, multi-platform builds with buildx, and GHCR | | https://github.com/opencontainers/image-spec | UNVERIFIED; Docker on the runners carried over in RUNNERS | M6.1 |
| DOCKERFILE | The Dockerfile reference: `FROM`, comments, parser directives, and line continuation | docs fetched 2026-12-04 | https://docs.docker.com/reference/dockerfile/ | Partial, 2026-12-04 | M1.5, M6.1 |
| BREW | Homebrew taps and formulae | brew 7.0.14 | https://docs.brew.sh/How-to-Create-and-Maintain-a-Tap | Carried over, 2026-11-17 | M6.2 |
| SCOOP | Scoop manifests and buckets | Scoop 0.6.0 | https://github.com/ScoopInstaller/Scoop/wiki | Carried over, 2026-11-17 | M6.3 |
| WINGET | winget-pkgs manifests | schema 1.28 | https://github.com/microsoft/winget-pkgs | Carried over, Partial, 2026-11-17 | M6.4 |
| DEB | The Debian binary package format | | https://www.debian.org/doc/debian-policy/ | UNVERIFIED | M6.5 |
| APT-REPO | The apt repository format and its signed `Release` files | | https://wiki.debian.org/DebianRepository/Format | UNVERIFIED | M6.5 |

## DOCTRINA: Doctrina's layout, license, and conventions

Read from a local checkout whose `main` equaled `origin/main` after `git fetch` on 2026-12-03,
at commit `d1152234d1c6b5de739aabbe0bea9cf1bef99204`. Status: Verified.

- **Layout:** 25 rules as `rules/<name>.md` and 12 skills as `skills/<name>/SKILL.md`; each skill
  folder held only `SKILL.md`. Neither folder held a symbolic link.
- **License:** MIT License, "Copyright (c) 2026 Joseph Abbott III", in `LICENSE`.
- **Rules:** every rule had a `## Project details` section of `- **Name:** value` bullets, which a
  repository fills in; a placeholder reads `[FILL IN: …]`. 20 of the 25 rules had `paths` front
  matter, a list of glob patterns.
- **Skills:** front matter keys `name`, `description`, `disable-model-invocation`, and
  `argument-hint`, in all 12.
- **README:** a "Rules" list with one bullet per rule (25) and a "Skills" list with one bullet per
  skill (12), each starting with its linked path and a colon. Doctrina's `AGENTS.md` says to keep
  that shape, because its website's build reads it.
- **Copies:** Doctrina's `AGENTS.md` says a copy of a rule matches its source everywhere except
  **Project details**, and a copy of a skill matches exactly.

## Claude Code (carried over)

Read from the live docs for Claude Code CLI 2.1.326 on 2026-11-16, with `.mcp.json` checked again
for 2.1.327 on 2026-11-17.

### CC-MEM: memory and rules

- `./CLAUDE.md` or `./.claude/CLAUDE.md` loads at launch; `@path` imports another file, at most
  four hops deep.
- Every `.md` file under `.claude/rules/` is found recursively. A rule without `paths` loads at
  launch; with `paths` (a YAML list or a comma-separated string of globs), it loads when a tool
  touches a matching file. Invalid YAML makes the rule load unscoped.
- `AGENTS.md` is read natively from v2.1.277, but in the default mode only when no `CLAUDE.md`,
  `.claude/CLAUDE.md`, or `CLAUDE.local.md` exists. `.agents/` isn't read.

### CC-SKILL: skills

- Project skills are in `.claude/skills/<name>/SKILL.md`. Unknown front matter is ignored.

### CC-AGENT: subagents

- Project agents are Markdown files in `.claude/agents/`, with YAML front matter; the body is the
  system prompt. `name` and `description` are required, and a file missing either is skipped.
- `tools` is a comma-separated string or a YAML list; when it is missing, the agent inherits every
  tool. Unknown fields are ignored. Built-in tools include `Read`, `Grep`, `Glob`, `Bash`,
  `Edit`, and `Write`; MCP tools are named `mcp__<server>__<tool>`.

### CC-MCP: project MCP configuration

- `.mcp.json` at the repository root: `{"mcpServers": {"<name>": {…}}}`. A stdio entry has
  `command`, `args`, and `env`, and `type` defaults to `stdio`.
- `${VAR}` and `${VAR:-default}` expand in `command`, `args`, `env`, `url`, and `headers`.
- Claude Code sets `CLAUDE_PROJECT_DIR` in a stdio server's environment, not in its own, so an
  argument that uses it needs a default, such as `${CLAUDE_PROJECT_DIR:-.}`. A stdio server's
  working directory isn't documented (UNVERIFIED).
- Interactive sessions ask before using a project's `.mcp.json` servers.

## Agent Skills and `AGENTS.md` (carried over)

### SKILLS: Agent Skills specification

- A skill is a folder containing at least `SKILL.md`, with optional `scripts/`, `references/`,
  `assets/`, and other files.
- Front matter: `name` (required; 1 to 64 characters of lowercase `a-z`, `0-9`, and `-`; no
  leading, trailing, or double hyphen; must match the folder's name) and `description`
  (required, 1 to 1,024 characters); optional `license`, `compatibility`, `metadata`, and
  `allowed-tools`.
- The specification doesn't fix where skills live; its guidance for clients suggests
  `<project>/.<client>/skills/` and `<project>/.agents/skills/`, "a widely-adopted convention for
  cross-client skill sharing".

### AGENTSMD: `AGENTS.md`

- Plain Markdown at the repository root, with no required fields. "The closest AGENTS.md to the
  edited file wins."
- The site listed 23 supporting tools, including Codex, Cursor, Gemini CLI (through
  `context.fileName`), the GitHub Copilot coding agent, VS Code, Aider, Zed, Windsurf, and Devin.

## OpenAI Codex (carried over)

Read for `rust-v0.169.0` on 2026-11-16.

### CODEX-AGENTS: `AGENTS.md` discovery

- From the Git root down to the current folder, at most one file per folder:
  `AGENTS.override.md`, then `AGENTS.md`. The combined size is capped by `project_doc_max_bytes`,
  32 KiB by default. Project files aren't loaded in untrusted projects.

### CODEX-CONFIG: `config.toml` and MCP

- Project configuration is `.codex/config.toml`, for trusted projects only.
- A stdio server is a `[mcp_servers.<id>]` table with `command` (required), `args`, `env`,
  `env_vars`, and `cwd`.

### CODEX-SKILLS: skills

- `.agents/skills` in every folder from the current one up to the repository root. An optional
  `agents/openai.yaml` in a skill holds `policy.allow_implicit_invocation` and other settings.

### CODEX-SUBAGENTS: custom agents

- One TOML file per agent in `.codex/agents/`, with `name`, `description`, and
  `developer_instructions` required. Tool limits are feature switches only
  (`features.shell_tool` and others), and an agent file can't override the session's sandbox,
  approval policy, or MCP servers.

## Cursor (carried over, Partial)

Read on 2026-11-16, for IDE 3.27 and CLI v2026.10.22.

### CURSOR-RULES: rules and instruction files

- Cursor reads `AGENTS.md`, at the root and nested, and also `CLAUDE.md`, always applied. Its own
  rules are `.mdc` files in `.cursor/rules/`.

### CURSOR-MCP

- `.cursor/mcp.json`, with `mcpServers`; a stdio entry has `type: "stdio"`, `command`, `args`,
  `env`, and `envFile`. Variables use `${env:NAME}`, and also `${workspaceFolder}`.

### CURSOR-SKILLS and CURSOR-AGENTS

- Skills: `.agents/skills/` and `.cursor/skills/`, and `.claude/skills/` and `.codex/skills/` for
  compatibility.
- Agents: `.cursor/agents/`, `.claude/agents/`, and `.codex/agents/`. The fields are `name`,
  `description`, `model`, `readonly`, and `is_background`; `readonly` is the only limit, with no
  list of allowed tools.

## Gemini CLI (carried over)

Read from the v0.68.0 source and docs on 2026-11-16, and checked again on 2026-11-17.

### GEMINI-CONTEXT

- The context file name is `GEMINI.md` unless `context.fileName` sets a string or a list, such as
  `["AGENTS.md", "GEMINI.md"]`.

### GEMINI-SETTINGS

- Project settings are `.gemini/settings.json`. `mcpServers.<name>` takes `command`, `args`,
  `env`, `cwd`, and other fields. Avoid `_` in server names, because tools are named
  `mcp_<alias>_<tool>`. Without `cwd`, a stdio server inherits the CLI's working folder.

### GEMINI-SKILLS and GEMINI-AGENTS

- Skills: `.gemini/skills/` or `.agents/skills/`, with `.agents` winning.
- Agents: `.gemini/agents/*.md`, with `name` and `description` required and `tools` optional;
  marked "a preview feature".

## GitHub Copilot (carried over, Partial)

Read on 2026-11-16, for Copilot CLI v1.0.112 and VS Code 1.146.0.

### COPILOT-INSTR: instructions

- The cloud agent and the CLI read `AGENTS.md`; in VS Code, the Copilot harness reads
  `.github/copilot-instructions.md` or `AGENTS.md`.

### COPILOT-SKILLS and COPILOT-AGENTS

- Skills: `.github/skills/`, `.claude/skills/`, and `.agents/skills/`.
- Agents: `.github/agents/NAME.agent.md`, with `description` required and `tools` optional
  (omitted means every tool); VS Code also reads `.claude/agents/`.

### COPILOT-MCP

- VS Code's Copilot harness and the Copilot CLI read `.mcp.json`, with `mcpServers`, `${NAME}`,
  and `${NAME:-default}`. The CLI loads it only after the folder is trusted. The cloud agent is
  configured in the repository's settings, not in a file.

## Model Context Protocol (carried over)

### MCP-SPEC: protocol specification

Read on 2026-11-16 from https://modelcontextprotocol.io/specification and its repository.

- 2026-07-28 was the current final version; the versions before it were 2025-11-25, 2025-06-18,
  2025-03-26, and 2024-11-05.
- 2026-07-28 is stateless: `initialize` is removed, every request carries the protocol version and
  client capabilities in `_meta`, servers must implement `server/discover`, and `ping` is removed.
- stdio: messages are newline-delimited with no embedded newlines; the server "MUST NOT write
  anything to its `stdout` that is not a valid MCP message", may write to `stderr`, and should
  exit when standard input closes.
- Authorization is optional, and stdio servers "SHOULD NOT" follow it.
- Tools: `inputSchema` (an object schema) is required; tool names should be 1 to 128 characters
  from `[A-Za-z0-9_.-]`. Annotations such as `readOnlyHint` are hints only.
- Installers must show "the exact command that will be executed, without truncation".

## JSON

### JSON: RFC 8259

Read on 2026-12-04 from https://www.rfc-editor.org/rfc/rfc8259: RFC 8259, December 2017, an
Internet Standard (STD 90). `xtask/src/json.rs` (M1.5) reads it; M4.1 relies on it too. Status:
Verified.

- **Grammar:** `JSON-text = ws value ws`, and any value may stand at the top level. `ws` is only
  space, tab, line feed, and carriage return (`%x20`, `%x09`, `%x0A`, `%x0D`).
- **Literals:** `false`, `null`, and `true`, which "MUST be lowercase".
- **Objects:** names "SHOULD be unique"; when they aren't, the behavior of the receiving software
  "is unpredictable", and implementations differ: many keep the last pair, others fail.
- **Numbers:** `[ minus ] int [ frac ] [ exp ]`, where `int` is `0` or a digit 1–9 followed by
  digits; "Leading zeros are not allowed", there is no leading `+`, and Infinity and NaN aren't
  permitted.
- **Strings:** the quotation mark, the reverse solidus, and U+0000 to U+001F must be escaped. The
  escapes are `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, and `\u` with four hexadecimal
  digits in either case; a character outside the Basic Multilingual Plane is written as a UTF-16
  surrogate pair. The grammar allows an unpaired surrogate, whose behavior is "unpredictable".
- **Encoding:** JSON exchanged between systems "MUST be encoded using UTF-8"; a byte order mark
  must not be added, and a parser "MAY ignore" one.
- **Parsers:** must accept every text the grammar allows, may accept extensions, and may limit
  the size of a text, the depth of nesting, the range of numbers, and the length of strings.

`xtask`'s reader accepts the grammar and nothing more. It rejects what the RFC leaves
unpredictable, a repeated name and an unpaired surrogate, and a byte order mark, which the RFC
lets a parser ignore. Its depth limit is 128.

## Markdown

### GFM: GitHub Flavored Markdown

Read on 2026-12-04 from the source of the specification, `test/spec.txt` in
https://github.com/github/cmark-gfm at commit `828322d1ee4facdab56f0d3edccb13e9af90dcd2`
(2023-03-25), whose front matter says version 0.29-gfm, dated 2019-04-06; the rendered copy is
https://github.github.com/gfm/. `cargo xtask links` (M1.6) reads Markdown by these rules,
approximating the rest as "What it reads in Markdown" in `docs/subsystems/xtask.md` says. Status:
Verified for the facts below.

- **Code spans:** a backtick string is "one or more backtick characters" not next to another
  backtick, and a code span "ends with a backtick string of equal length". Line endings in it
  become spaces, and when its content both begins and ends with a space, but isn't only spaces,
  one space is removed from each end. Code spans, autolinks, and raw HTML tags "bind more
  tightly than the brackets in link text".
- **Fenced code blocks:** a fence is at least three backticks or three tildes; the closing fence
  uses the same character and is at least as long. An unclosed fence runs to the end of the
  document or of the container that holds it.
- **Backslash escapes:** a backslash before any ASCII punctuation character makes it literal.
- **Link destinations:** either `<…>`, with no line break and no unescaped `<` or `>`, or "a
  nonempty sequence of characters that does not start with `<`", with no ASCII space or control
  character, and parentheses "only if (a) they are backslash-escaped or (b) they are part of a
  balanced pair". A title follows after whitespace, in `"…"`, `'…'`, or `(…)`; it may span lines
  but not a blank line.
- **Inline links:** link text in brackets, then `(`, optional whitespace, an optional destination,
  an optional title, optional whitespace, and `)`. "Links may not contain other links, at any
  level of nesting." An image is `!` followed by a link; its text may hold a link.
- **Link reference definitions:** `[label]:`, up to three spaces of indentation, then a
  destination and an optional title. One can't interrupt a paragraph, and its destination may be
  on the next line.
- **Autolinks:** `<`, an absolute URI, and `>`. A scheme is 2–32 characters: an ASCII letter,
  then ASCII letters, digits, `+`, `.`, or `-`. After the scheme's colon, the URI has no
  whitespace, control characters, `<`, or `>`.
- **Extended autolinks:** an `http://`, `https://`, `ftp://`, or `www.` link without brackets,
  recognized "at the beginning of a line, after whitespace, or any of the delimiting characters
  `*`, `_`, `~`, and `(`". Trailing `?`, `!`, `.`, `,`, `:`, `*`, `_`, and `~` aren't part of it; a
  trailing `)` is left out while the link has more closing parentheses than opening ones; and a
  trailing `;` that ends an entity reference, such as `&hl;`, is left out with the entity.
- **Raw HTML:** an open tag has attributes, each a name and an optional value, unquoted, in
  single quotes, or in double quotes. An HTML comment "consists of `<!-->`, `<!--->`, or `<!--`,
  a string of characters not including the string `-->`, and `-->`".
- **ATX headings:** one to six `#` characters after up to three spaces of indentation, then a
  space or the end of the line; the Tabs section treats a tab as spaces there, and its example
  `#→Foo` is a heading. A closing run of `#` characters after a space is removed. An ATX
  heading can interrupt a paragraph.

### GH-ANCHORS: GitHub's heading anchors and relative links

Read on 2026-12-04 from "Basic writing and formatting syntax" in GitHub's documentation, which
shows no version or date, and checked against the anchors GitHub rendered that day for 210
Markdown files with headings: 2,626 anchors, from this repository and Doctrina, fetched as HTML
through the REST API's contents endpoint. `cargo xtask links` (M1.6) relies on it. Status:
Partial, because of the points marked UNVERIFIED.

- **Anchors:** the page gives "basic rules": "Letters are converted to lower-case"; "Spaces are
  replaced by hyphens"; "Any other whitespace or punctuation characters are removed"; leading and
  trailing whitespace is removed; markup is removed, "leaving only the contents"; and an anchor
  identical to an earlier one in the same document gets "a hyphen and an auto-incrementing
  integer".
- **What the rendered anchors showed:** every one of the 2,626 matched a slug that keeps only
  letters, digits, `_`, and `-`, with each space turned into `-`: GitHub kept `_`, which is
  punctuation, and removed symbols such as `★`, which aren't. A heading's code span keeps its
  code, and a link keeps its text.
- **UNVERIFIED:** whether letters outside ASCII become lowercase (the page's own example keeps a
  capital Θ in its anchor), whether marks such as combining accents are kept, and which number a
  heading gets when the numbered anchor is already taken.
- **Custom anchors:** an HTML `<a name="…">` tag makes an anchor too. `links` doesn't read them,
  and neither this repository nor Doctrina uses one.
- **Relative links:** "The path of the link will be relative to the current file. Links starting
  with `/` will be relative to the repository root", and `./` and `../` work. GitHub resolves
  them on the branch being viewed. Its table of image paths uses a `..` above the root to reach
  another branch or repository, such as `/../main/assets/images/electrocat.png`, which `links`
  can't check offline and fails. The page also says link text "should be on a single line".

## Registries, runners, and channels

Each entry says whether it was verified for Agenticforge or carried over.

### CRATES-OWNERS

Verified on 2026-12-03 by calling `GET https://crates.io/api/v1/crates/<name>/owners`, which
returned a `users` list with each owner's `login`, for `lunaferra-json`, `lunaferra-toml`,
`cargobay-codec`, `cargobay-markdown`, `cargobay-regex`, and `cargobay-rpc`: each listed only
`jabbott-iii`.

### CARGO-METADATA: `cargo metadata` output

Read on 2026-12-04 from the Cargo Book page, which names no Cargo version, and checked against
the output of Cargo 1.100.0, the pinned toolchain. `cargo xtask deps` (M1.5) relies on it.
Status: Verified.

- `--format-version 1` is "the only possible value". The format "is subject to change", but within
  a format version compatibility is kept, and "New fields will be added when needed".
- Top-level keys: `packages`, `workspace_members`, `workspace_default_members`, `resolve`,
  `target_directory`, `build_directory` (unstable), `version` (1), `workspace_root`, and
  `metadata`. `workspace_members` lists package ids.
- Each package has `name`, `version`, `id`, `source`, `dependencies`, `targets`, `features`,
  `manifest_path`, and other fields from its manifest. `source` is `null` "for path dependencies
  and workspace members"; otherwise it starts with `registry+`, `sparse+`, or `git+`, and the
  page says the text after the `+` "is not explicitly defined, and may change between versions of
  Cargo". The `id` follows the Package ID Specification; the page doesn't call it opaque.
- Cargo 1.100.0 gave a crates.io package the `source`
  `registry+https://github.com/rust-lang/crates.io-index` and the `id`
  `registry+https://github.com/rust-lang/crates.io-index#<name>@<version>`, while it read
  crates.io through its sparse index (checked offline with a crate in the local cache), and gave
  this workspace's members `null` and ids such as `path+file:///…#agenticforge@0.1.0`.
- `packages` includes "all feature-enabled dependencies unless --no-deps is used", and without
  `--filter-platform` "the resolve includes all targets". `--locked` fails if `Cargo.lock` is
  missing or would change.

### CRATES-TP: crates.io trusted publishing

Carried over, checked 2026-11-17. The first publish of a crate needs an API token; trusted
publishing applies only after it. The workflow needs `id-token: write`, and tokens expire after 30
minutes.

### RUNNERS: GitHub-hosted runners

Carried over, checked 2026-11-17, Partial. Labels: `ubuntu-24.04` and `ubuntu-24.04-arm` for Linux;
`macos-15-intel` and `macos-26-intel` for x86-64 macOS; `windows-2025` and `windows-11-arm` for
Windows. `winget` isn't on `windows-11-arm`, and on `windows-2025` it is undocumented. The Linux
images shipped Docker 28.0.4 and Buildx 0.39.0, whose default `docker` driver can't build
multi-platform images or attestations.

### DOCKERFILE: the Dockerfile reference

Read on 2026-12-04 from https://docs.docker.com/reference/dockerfile/, which shows no version or
date. Status: Partial: the fetch returned about a third of the page verbatim and summarized the
rest, so the facts from the summary are marked. `cargo xtask deps` (M1.5) relies on it, and M6.1
checks it again.

- "The instruction is not case-sensitive", though instructions are written in uppercase by
  convention.
- `FROM [--platform=<platform>] <image>[:<tag>|@<digest>] [AS <name>]`; without a tag or digest
  the builder assumes `latest`. `ARG` is the only instruction allowed before `FROM`, and an `ARG`
  before the first `FROM` can set its image, as in `FROM base:${CODE_VERSION}`.
- Lines that begin with `#` are comments, unless they are valid parser directives; comment lines
  are removed even inside a continued instruction, and comments don't continue onto the next
  line. A `#` elsewhere in a line is an argument.
- The escape character, `\` by default or `` ` `` with the `# escape=` directive, at the end of a
  line continues the instruction onto the next one. Parser directives (`syntax`, `escape`, and
  `check`) must come first in the file.
- `scratch` appears in the page's examples (`FROM scratch`); the part read doesn't define it
  (UNVERIFIED).


### GHA-SEC: GitHub Actions hardening

Read on 2026-12-04 from the secure-use reference, which shows no version or date, and from
https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles. Status:
Verified for the facts below. Carried over from 2026-11-17 and not confirmed on 2026-12-04: that
`pull_request_target` is blocked by default in public repositories from 2026-12-02 (UNVERIFIED).

- **Pinning:** the page recommends a workflow lockfile, which "supersedes SHA pinning for
  repositories that adopt it", and otherwise to "Pin references to actions to a commit SHA". When
  choosing a hash, "verify it is from the action's repository and not a repository fork". A tag
  "can be moved or deleted", so pin to one "only if you trust the creator".
- **Token:** set the default `GITHUB_TOKEN` permission to read access for repository contents,
  and raise it per job as needed.
- **`pull_request_target` and `workflow_run`:** combined with a checkout of untrusted code, they
  "expose the repository to security compromises"; avoid `pull_request_target` unless needed, and
  never check out a pull request's code in such a workflow.
- **Workflow lockfiles:** `.github/workflows/actions.lock`, YAML with `version`, `workflows` (each
  onboarded workflow and its dependencies), and `dependencies` (each reference with `ref`,
  `commit`, `owner_id`, and `repo_id`). It is "generated by `gh actions-lock`, a GitHub CLI
  extension", and should never be edited by hand. For an onboarded workflow, the runner requires
  every action dependency to be in the lockfile, and rejects a commit that exists only in a fork
  or is no longer reachable from the recorded branch or tag. It doesn't pin reusable workflows.
  The page doesn't say whether the feature is generally available or whether Dependabot updates
  the file (UNVERIFIED). Agenticforge doesn't use it (`docs/subsystems/xtask.md`, "Where the
  action pins are recorded").

### GHA-USES: workflow files and `uses`

Read on 2026-12-04 from the workflow syntax reference, which shows no version or date. Status:
Partial: the `jobs.<job_id>.uses` section was read only as a summary, so its facts below are
marked.

- Workflow files are in `.github/workflows` and "must have either a `.yml` or `.yaml` file
  extension".
- A step's `uses` takes `{owner}/{repo}@{ref}`, `{owner}/{repo}/{path}@{ref}`, `./path/to/dir`
  (an action in the same repository, resolved against the workspace), `$/path/to/action` (the
  same repository at the running commit; it "must not include an `@{ref}` suffix" and isn't
  available on GitHub Enterprise Server), and `docker://{image}:{tag}` or
  `docker://{host}/{image}:{tag}` for a container image. `{ref}` may be a branch, a tag, or a
  commit, and a commit is "the safest for stability and security".
- A job's `uses` calls a reusable workflow: `{owner}/{repo}/.github/workflows/{filename}@{ref}`,
  `./.github/workflows/{filename}`, or `$/.github/workflows/{filename}` (from the summary;
  UNVERIFIED). Whether a `./` reference may carry `@{ref}` is UNVERIFIED, so `deps` refuses one.

### ATTEST: artifact attestations

Carried over, checked 2026-11-17. `actions/attest` v4.2.2 (commit `1e69f48acb82d1966a394da916b4c1698aa569d6`)
needs `id-token: write` and `attestations: write`, and `packages: write` to attest an image in a
registry. It can't run on fork or Dependabot pull requests. Verify with
`gh attestation verify <file> --repo OWNER/REPO`.

### BREW, SCOOP, and WINGET

Carried over, checked 2026-11-17.

- **Homebrew:** `brew tap <user>/<repo>` clones `github.com/<user>/homebrew-<repo>`; formulae
  go in `Formula/`. Since Homebrew 6.0.0, a third-party tap needs explicit trust, given by
  installing with the fully qualified name or by `brew trust`.
- **Scoop:** a manifest's `architecture` has `64bit` and `arm64`, each with `url`, `hash`, and
  `bin`; the schema requires `version`, `homepage`, and `license`.
- **winget:** the community repository recommends manifest schema 1.28.0. A zip with a portable
  executable uses `InstallerType: zip`, `NestedInstallerType: portable`, and
  `NestedInstallerFiles`. Submission is a pull request to `microsoft/winget-pkgs`, and the
  submission tools need a classic personal access token.
