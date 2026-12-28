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
| DOCTRINA | Doctrina's layout, license, and conventions | commit `1f21b083548f1e26b11ade42908654e72549abd6` (2026-12-06); its `rules/<name>.mdc` files read again at `d1320e92b6bf63779973fa5b3fa13af11029bd3a` on 2026-12-09 | https://github.com/jabbott-iii/Doctrina | Verified 2026-12-06 and 2026-12-09 | M2.2, M3.4 |
| CC-MEM, CC-SKILL, CC-AGENT, CC-MCP | Claude Code: memory and rules, settings, skills, subagents, `.mcp.json` | CLI 2.1.326 and 2.1.327; memory, settings, and skills pages read again 2026-12-06, when the changelog's newest version was 2.1.337; the MCP page read again 2026-12-10, and the subagents and tools pages 2026-12-27, with no version of their own shown; CLI 2.1.358, run 2026-12-27 | https://code.claude.com/docs/en/ | CC-MEM Verified 2026-12-06; CC-SKILL Partial, 2026-12-06; CC-MCP Partial, 2026-12-10; CC-AGENT Verified 2026-12-27 | M2.6, M4.6, M4.7 |
| SKILLS | Agent Skills specification and its guide for clients | unversioned; spec file at `217be54873` (2026-08-04); the specification and the guide read again 2026-12-06 | https://agentskills.io/specification | Verified 2026-12-06 | M2.6 |
| AGENTSMD | `AGENTS.md` | unversioned; repository at `d001185d79` (2026-09-10), unchanged on 2026-12-06 | https://agents.md | Verified 2026-12-06 | M2.6 |
| CODEX-AGENTS, CODEX-CONFIG, CODEX-SKILLS, CODEX-SUBAGENTS | OpenAI Codex CLI | `rust-v0.169.0` (2026-11-13); the TOML crates of `rust-v0.174.0` (2026-12-04); the docs read again 2026-12-06, when the newest release was the pre-release `rust-v0.176.0-alpha.27`; the MCP docs and `codex-rs/config/src/mcp_types.rs` on `main` read 2026-12-10, when the latest release was `rust-v0.177.0`; the subagents page and `codex-rs/core/src/agent/role.rs` on `main` read 2026-12-27, and Codex 0.180.0 run the same day | https://github.com/openai/codex | CODEX-AGENTS Verified 2026-12-06; CODEX-CONFIG Partial, 2026-12-10; CODEX-SKILLS Partial, 2026-12-06; CODEX-SUBAGENTS Verified 2026-12-27 | M2.6, M4.6, M4.7 |
| CURSOR-RULES, CURSOR-MCP, CURSOR-SKILLS, CURSOR-AGENTS | Cursor, now documented as Grok Build | IDE 3.27 and CLI v2026.10.22; the rules and skills pages read again 2026-12-06, the MCP page 2026-12-10, and the subagents page 2026-12-27, with no version shown | https://docs.grok.com/build/ | CURSOR-RULES and CURSOR-SKILLS Partial, 2026-12-06; CURSOR-MCP Partial, 2026-12-10; CURSOR-AGENTS Partial, 2026-12-27 | M2.6, M4.6, M4.7 |
| ANTIGRAVITY-CONTEXT, ANTIGRAVITY-MCP, ANTIGRAVITY-SKILLS, ANTIGRAVITY-AGENTS | Google's Antigravity and its CLI, `agy` | the docs read 2026-12-27, with no version or date shown; Antigravity CLI 1.6.4, run the same day | https://antigravity.google/docs/ | ANTIGRAVITY-CONTEXT and ANTIGRAVITY-SKILLS Verified 2026-12-27; ANTIGRAVITY-MCP and ANTIGRAVITY-AGENTS Partial, 2026-12-27 | M4.9, M4.7 |
| COPILOT-INSTR, COPILOT-SKILLS, COPILOT-AGENTS, COPILOT-MCP | GitHub Copilot | CLI v1.0.112; VS Code 1.146.0; instructions, skills, and agents read again for CLI v1.0.121 (2026-12-04); the CLI's and VS Code's MCP pages read 2026-12-10, the VS Code pages dated 2026-12-09; the agents pages of both read 2026-12-27, the VS Code pages dated 2026-12-15, and CLI 1.0.129 run the same day | https://docs.github.com/en/copilot | COPILOT-INSTR and COPILOT-SKILLS Verified 2026-12-06; COPILOT-AGENTS Partial, 2026-12-27; COPILOT-MCP Partial, 2026-12-10 | M2.6, M4.6, M4.7 |
| MCP-SPEC | Model Context Protocol | 2026-07-28 and 2025-11-25; pages and `schema.ts` fetched 2026-12-05; both `server/tools` pages read again 2026-12-09 and 2026-12-10 | https://modelcontextprotocol.io/specification | Partial, 2026-12-05; tools Verified 2026-12-10 | M4.2, M4.4, M4.5 |
| MCP-CLIENTS | The MCP versions that Codex, Antigravity, GitHub Copilot, Claude Code, and Cursor send | Codex `rust-v0.174.0`; Antigravity CLI 1.6.4; VS Code `main` and Copilot CLI 1.0.121; Claude Code's docs; Cursor's docs | one for each client, in the entry below | Partial, 2026-12-05; Antigravity's row, 2026-12-27 | M4.2, M4.9 |
| JSONRPC | JSON-RPC 2.0 | the specification page, undated, fetched 2026-12-05 | https://www.jsonrpc.org/specification | Verified 2026-12-05 | M4.2 |
| JSON | RFC 8259, the JSON format | RFC 8259 (December 2017), STD 90 | https://www.rfc-editor.org/rfc/rfc8259 | Verified 2026-12-04 | M1.5, M4.1 |
| TOML | TOML | v1.1.0 (2025-12-18) | https://toml.io/en/v1.1.0 | Verified 2026-12-04 | M4.1, M4.6 |
| FNV | The FNV non-cryptographic hash: 64-bit FNV-1a, its constants, and its test values | RFC 9923 (February 2026), formerly `draft-eastlake-fnv-35` | https://www.rfc-editor.org/rfc/rfc9923 | Verified 2026-12-04 | M2.5, M2.7 |
| CRC32 | The CRC-32 that ZIP and gzip store: its polynomial, its starting value, and its final complement | RFC 1952 (May 1996) | https://www.rfc-editor.org/rfc/rfc1952 | Verified 2026-12-11 | M5.2 |
| ZIP | PKWARE's .ZIP File Format Specification, `APPNOTE.TXT` | 6.3.11, revised 2026-11-06 and marked PRELIMINARY; read 2026-12-11 | https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT | Partial, 2026-12-11 | M5.2 |
| CREDENTIALS | The forms of the credentials that `secret-scan` finds: private keys, and the keys and tokens of Anthropic, AWS, crates.io, GitHub, GitLab, npm, OpenAI, PyPI, Slack, and Stripe; and how to tell a text file from a binary one | each owner's docs or source, at the commits in the entry, read 2026-12-27 | one for each owner, in the entry below | Partial, 2026-12-27 | M4.8 |
| GFM | GitHub Flavored Markdown: code spans, fenced code blocks, links, link reference definitions, autolinks, and raw HTML | 0.29-gfm (2019-04-06); `test/spec.txt` at `828322d1ee4facdab56f0d3edccb13e9af90dcd2` (2023-03-25) | https://github.github.com/gfm/ | Verified 2026-12-04 | M1.6 |
| GH-ANCHORS | GitHub's heading anchors and relative links | docs fetched 2026-12-04; 2,626 anchors GitHub rendered | https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax | Partial, 2026-12-04 | M1.6 |
| CONVENTIONAL-COMMITS | Conventional Commits: the first line of a commit message, breaking changes, footers, and case | 1.0.0, read 2026-12-11; the page shows no date | https://www.conventionalcommits.org/en/v1.0.0/ | Verified 2026-12-11 | M5.6 |
| SEMVER | Semantic Versioning: normal versions, major version zero, what each raise resets, and pre-releases | 2.0.0, read 2026-12-11; the page shows no date | https://semver.org/spec/v2.0.0.html | Verified 2026-12-11 | M5.6 |
| GIT | `git log`'s `--no-merges`, `--reverse`, `-z`, ranges, and placeholders; `git tag`'s `--list` and `--merged` | the `git-log` page as last updated in Git 2.56.0, `pretty-formats` in 2.54.0, and `git-tag` in 2.55.0, each unchanged to 2.56.1, read 2026-12-11; Git 2.43.0 | https://git-scm.com/docs/git-log | Verified 2026-12-11 | M5.6 |
| CRATES-OWNERS | crates.io owners API | | https://crates.io/api/v1/crates/{name}/owners | Verified 2026-12-04 | M1.5, M1.9 |
| CARGO-METADATA | `cargo metadata` output | format version 1; Cargo 1.100.0; the page read again 2026-12-11 | https://doc.rust-lang.org/cargo/commands/cargo-metadata.html | Verified 2026-12-04 and 2026-12-11 | M1.5, M5.2 |
| CARGO-TEST | `cargo test`, Cargo's JSON messages, and the variables that pass flags to `rustc` and `rustdoc` | the Cargo Book pages, fetched 2026-12-05; Cargo 1.100.0 and 1.102.0-nightly | https://doc.rust-lang.org/cargo/reference/external-tools.html | Verified 2026-12-05 | M1.10 |
| CARGO-PROFILES | Cargo profiles: the `release` defaults, `lto`, `codegen-units`, `strip`, `panic`, and custom profiles with `inherits`; and `cargo build`'s `--target`, `--profile`, and `--message-format` | the Cargo Book pages, fetched 2026-12-11, which name no Cargo version; Cargo 1.100.0 | https://doc.rust-lang.org/cargo/reference/profiles.html | Verified 2026-12-11 | M5.2 |
| CARGO-UPDATE | `cargo update`'s `--workspace` and `--offline`, and who edits `Cargo.lock` | the Cargo Book pages, read 2026-12-11, which name no Cargo version; Cargo 1.100.0 | https://doc.rust-lang.org/cargo/commands/cargo-update.html | Verified 2026-12-11 | M5.6 |
| CARGO-PUBLISH | `cargo package` and `cargo publish`, the manifest's metadata for crates.io, and crates.io's size limits | the Cargo Book pages, read 2026-12-13, which name no Cargo version; Cargo 1.100.0; crates.io's source on `main`, read 2026-12-13 | https://doc.rust-lang.org/cargo/commands/cargo-package.html | Verified 2026-12-13; crates.io's limits in production Partial | M5.5 |
| LLVM-COV | Rust's instrumentation-based coverage, `-Z coverage-options`, the `llvm-tools` component, and `llvm-profdata` and `llvm-cov` | the rustc book and the unstable book, fetched 2026-12-05; LLVM's command guides, fetched 2026-12-05, and the `llvm-cov` guide read again 2026-12-10; `nightly-2026-12-04` (LLVM 23.1.7) | https://doc.rust-lang.org/rustc/instrument-coverage.html | Partial, 2026-12-05 | M1.10 |
| RUNNERS | GitHub-hosted runners and the software on their images | docs and image READMEs fetched 2026-12-04; read again 2026-12-11, with the READMEs of the six release runners' images | https://docs.github.com/en/actions/reference/runners/github-hosted-runners | Partial, 2026-12-11 | M1.7, M5.3 |
| TAR | `tar`: GNU tar's and bsdtar's `-c`, `-x`, `-z`, `-f`, and `-C`, and which `tar` the Linux and macOS runner images have | the GNU tar manual for 1.35.90 (2026-06-11); FreeBSD 15.1's `bsdtar(1)`; the `ubuntu-24.04` and `macos-15` image READMEs, read 2026-12-11 | https://www.gnu.org/software/tar/manual/html_node/index.html | Partial, 2026-12-11 | M5.2, M5.3 |
| PWSH-ARCHIVE | PowerShell's `Expand-Archive`: its parameters, and the archives it reads | the reference page for PowerShell 7.6, read 2026-12-11; PowerShell 7.6.10 on the `windows-2025` and `windows-11-arm` images | https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.archive/expand-archive?view=powershell-7.6 | Verified 2026-12-11 | M5.3 |
| GHA-SEC | GitHub Actions hardening, pinning, and workflow lockfiles | docs fetched 2026-12-04 | https://docs.github.com/en/actions/reference/security/secure-use | Verified 2026-12-04 | M1.5, M1.7 |
| GHA-USES | GitHub Actions workflow syntax: workflow files, `uses`, the keys `ci.yml`, `doctrina-sync.yml`, and `release.yml` use, the workflow commands, job summaries, the inputs of `actions/checkout`, the event names and refs a run gets, tag filters, the contexts of `if`, and the token's permissions | docs fetched 2026-12-04, 2026-12-09, 2026-12-10, and 2026-12-11, and their source in `github/docs` read 2026-12-13; `actions/checkout` v7.0.1, read 2026-12-06 | https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax | Verified 2026-12-04 and 2026-12-06; the keys for M3.4 Partial, 2026-12-09; the event names and refs for M5.1 Verified, 2026-12-10; the keys for M5.3 Verified, 2026-12-11; the keys for M5.4 Verified, 2026-12-13 | M1.5, M1.7, M3.4, M5.1, M5.3, M5.4 |
| GHA-TOKEN | GitHub Actions: `GITHUB_TOKEN`, the events it can start, scheduled and manual runs, and the setting that lets workflows open pull requests | docs fetched 2026-12-09 | https://docs.github.com/en/actions/concepts/security/github_token | Partial, 2026-12-09 | M3.4 |
| GHA-ARTIFACTS | `actions/upload-artifact` and `actions/download-artifact`: names, paths, retention, overwriting, patterns, and merging | upload-artifact v7.0.2 and download-artifact v8.0.2, their `action.yml` files and READMEs at the tagged commits, read 2026-12-13 | https://github.com/actions/upload-artifact | Verified 2026-12-13; the token permissions they need Partial | M5.4 |
| GH-CLI | The GitHub CLI's `pr`, `release`, `attestation verify`, `workflow run`, and `auth setup-git` commands and its variables; GitHub's latest release; `git push --force-with-lease`; the commit identity in `actions/checkout`'s README | the manual fetched 2026-12-09, and its `release` pages 2026-12-11; the source of `release create`, `edit`, and `download`, of the release lookup, and of `attestation verify`, at v2.107.0 and v2.106.0, read 2026-12-13; GitHub CLI 2.106.0 on the `ubuntu-24.04` image 20261129.29.1; Git 2.56.1 | https://cli.github.com/manual/ | Partial, 2026-12-09; the `release` commands Verified, 2026-12-11; the commands for M5.4 Verified, 2026-12-13, but for whether the run's token lists drafts | M3.4, M5.3, M5.4 |
| CODEQL | CodeQL code scanning: language identifiers, build modes, and what Rust analysis needs | docs fetched 2026-12-04 | https://docs.github.com/en/code-security/reference/code-scanning/codeql/build-options-for-compiled-languages | Verified 2026-12-04 | M1.7 |
| DEPENDABOT | Dependabot's `dependabot.yml`: ecosystems, `schedule`, `cooldown`, and `commit-message` | docs fetched 2026-12-04 | https://docs.github.com/en/code-security/dependabot/working-with-dependabot/dependabot-options-reference | Verified 2026-12-04; Cargo's files Partial | M1.7, M4.1 |
| GH-COMMUNITY | GitHub's issue forms and their `config.yml`, the pull request template, and `CODEOWNERS` | docs fetched 2026-12-05 | https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-issue-forms | Partial, 2026-12-05 | M1.8 |
| GH-ADVISORIES | Private vulnerability reporting, repository security advisories, CVE IDs, and the GitHub Advisory Database's ecosystems | docs fetched 2026-12-05 | https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/about-repository-security-advisories | Partial, 2026-12-05 | M1.8, M6.6 |
| RUSTUP | rustup: the toolchain file, `+<toolchain>`, `rustup toolchain install`, `rustup run`, toolchain names, and the `llvm-tools` component | rustup 1.29.3; `overrides.md` at `268f3cc257` (2026-08-21); the Toolchains and Components chapters, fetched 2026-12-05 | https://rust-lang.github.io/rustup/overrides.html | Verified 2026-12-05 | M1.7, M1.10 |
| ATTEST | Artifact attestations and immutable releases | `actions/attest` v4.2.2, commit `1e69f48acb82d1966a394da916b4c1698aa569d6`, its `action.yml` and README; GitHub's docs on artifact attestations and immutable releases, from their source in `github/docs`; all read 2026-12-13 | https://github.com/actions/attest | Verified 2026-12-13; this repository's immutability setting UNVERIFIED | M5.4, M6.1 |
| CRATES-TP | crates.io trusted publishing | the page's source at `b92b83f173d5` (2026-10-02), and `rust-lang/crates-io-auth-action` v1.0.6, commit `3268eb4`, read 2026-12-13 | https://crates.io/docs/trusted-publishing | Verified 2026-12-13; the first exchange on GitHub UNVERIFIED | M5.5 |
| OCI-GHCR | OCI images, multi-platform builds with buildx, and GHCR | | https://github.com/opencontainers/image-spec | UNVERIFIED; Docker's version on the runners is in RUNNERS | M6.1 |
| DOCKERFILE | The Dockerfile reference: `FROM`, comments, parser directives, and line continuation | docs fetched 2026-12-04 | https://docs.docker.com/reference/dockerfile/ | Partial, 2026-12-04 | M1.5, M6.1 |
| BREW | Homebrew taps and formulae | brew 7.0.14 | https://docs.brew.sh/How-to-Create-and-Maintain-a-Tap | Carried over, 2026-11-17 | M6.2 |
| SCOOP | Scoop manifests and buckets | Scoop 0.6.0 | https://github.com/ScoopInstaller/Scoop/wiki | Carried over, 2026-11-17 | M6.3 |
| WINGET | winget-pkgs manifests | schema 1.28 | https://github.com/microsoft/winget-pkgs | Carried over, Partial, 2026-11-17 | M6.4 |
| DEB | The Debian binary package format | | https://www.debian.org/doc/debian-policy/ | UNVERIFIED | M6.5 |
| APT-REPO | The apt repository format and its signed `Release` files | | https://wiki.debian.org/DebianRepository/Format | UNVERIFIED | M6.5 |

## DOCTRINA: Doctrina's layout, license, and conventions

Read from a local checkout whose `main` equaled `origin/main` after `git fetch` on 2026-12-06,
at commit `1f21b083548f1e26b11ade42908654e72549abd6`, the commit that `catalog/doctrina/SOURCE`
records (task M2.1). Status: Verified. The entry was first read on 2026-12-03 at `d115223`.
Since then, in the files the copy holds, Doctrina added a 13th skill, `add-roadmap-tasks`, gave
every skill `license` and `metadata` front matter, changed `build-roadmap-and-docs`, and extended
its README. The rules and `LICENSE` didn't change.

- **Layout:** 25 rules as `rules/<name>.md` and 13 skills as `skills/<name>/SKILL.md`; each skill
  folder held only `SKILL.md`. Every file in `rules/` and `skills/` had Git mode `100644`, so
  neither folder held a symbolic link or a submodule. Doctrina's `.agents/rules` is a symbolic
  link to `../.claude/rules`, outside the folders that the copy reads.
- **License:** MIT License, "Copyright (c) 2026 Joseph Abbott III", in `LICENSE`.
- **Rules:** every rule had a `## Project details` section of `- **Name:** value` bullets, which a
  repository fills in; a placeholder reads `[FILL IN: …]`. 20 of the 25 rules had front matter
  with `paths`, a list of glob patterns; the other five start with their `#` title.
- **Skills:** front matter keys `name`, `description`, `argument-hint`,
  `disable-model-invocation`, `license` (`MIT` in all 13), and `metadata`, a map holding `author`
  and `version`, in all 13. Each `name` matches its folder.
- **README:** a "Rules" list with one bullet per rule (25) and a "Skills" list with one bullet per
  skill (13), each starting with its linked path and a colon. Doctrina's `AGENTS.md` says to keep
  that shape, because its website's build reads it. The README also links to three files that
  the copy leaves out: the website's banner image in an HTML `img` tag, and two workflows under
  `.github/workflows/`. `cargo xtask sync-doctrina` points those links at GitHub
  (`docs/subsystems/catalog.md`, "The Doctrina copy").
- **Copies:** Doctrina's `AGENTS.md` says a copy of a rule matches its source everywhere except
  **Project details**, and a copy of a skill matches exactly.
- **Summaries (task M2.2, read again on 2026-12-06 in the copy of the same commit):** the "Rules"
  list, the section under `## Rules`, has a bullet for each of the 25 rules, so every rule's
  summary comes from its bullet and none from its first paragraph. Each of the 13 skills has a
  `description` that `xtask/src/front_matter.rs` reads as text.
- **Project details (task M3.1, read again on 2026-12-07 in the copy of the same commit, and in
  each rule's first version in the local checkout's history, as `tests/fixtures/rules/SOURCE`
  lists them):** in all 25 rules and in the 12 first versions that differ from them, the line
  `## Project details` appears once, outside every code fence, and the section ends at the next
  `## ` heading. No section holds a code fence. A paragraph on how to fill it in comes first, with
  no bullet, then the values, with no blank line between them: each starts with a line that
  starts `- **Name:** [FILL IN: `, continues on lines indented by two spaces, and ends with `]`.
  Since the first versions, Doctrina added one value, `Languages`, to `kotlin.md`, `lua.md`,
  `rust.md`, and `web-front-end.md`, and `Gate evidence` to `roadmap-and-docs.md`, and removed or
  renamed none. The local checkout's `origin/main`, at `d1320e9` from its last fetch on
  2026-12-06, changes no `rules/*.md` file since `1f21b08`, and adds `rules/<name>.mdc`, a copy of
  each rule. `cargo xtask sync-doctrina --check` on that checkout stops at `rules/android.mdc`,
  a file the catalog can't hold, and exits with 1 (2026-12-07).
- **Cursor copies (task M3.4, read on 2026-12-09 at `d1320e9`, which `git ls-remote` showed as
  `main` that day):** `rules/` holds 25 `rules/<name>.mdc` files, one beside each
  `rules/<name>.md`, each a regular file under 1 MiB. Doctrina's `AGENTS.md` says each is "a copy
  in Cursor's rule format" that `plugin/mdc.py` writes from the rule and its entry in `README.md`,
  never edited by hand, because the Grok Build Directory lists rules only in that format. Each
  starts with front matter holding a comment that names its rule, then `title`, `description`,
  `alwaysApply`, and, for a rule with `paths`, `globs`. The commit at `1f21b08` has none.
  `cargo xtask sync-doctrina` leaves them out (`docs/subsystems/catalog.md`, "The Doctrina
  copy"), and on this commit copies 25 rules and 13 skills, with `security-sweep`, `README.md`,
  and `SOURCE` changed from `1f21b08`.

## Claude Code

Read from the live docs for Claude Code CLI 2.1.326 on 2026-11-16, with `.mcp.json` checked again
for 2.1.327 on 2026-11-17. For task M2.6, the memory, settings, and skills pages were read again on
2026-12-06 (https://code.claude.com/docs/en/memory, `settings`, and `skills`), when the newest
version in the changelog was 2.1.337. For task M4.6, the MCP page was read again on 2026-12-10. For
task M4.7, the pages on subagents and tools were read again on 2026-12-27, and Claude Code 2.1.358
was run.

### CC-MEM: memory, rules, and settings

Verified 2026-12-06.

- `./CLAUDE.md` or `./.claude/CLAUDE.md` loads at launch; `@path` imports another file, at most
  four hops deep.
- Every `.md` file under `.claude/rules/` is found recursively. A rule without `paths` loads at
  launch, with the same priority as `.claude/CLAUDE.md`. With `paths`, a YAML list or a
  comma-separated string of glob patterns, it loads when Claude reads, writes, or edits a
  matching file. When the front matter doesn't parse as YAML, Claude Code ignores it and loads
  the rule as if it had no `paths`.
- `AGENTS.md` is read natively from v2.1.277, by default only when no `CLAUDE.md` exists in the
  working folder or above it; `CLAUDE.local.md` and `.claude/CLAUDE.md` count as one. Claude Code
  doesn't read `AGENTS.local.md`, `AGENTS.override.md`, or anything under `.agents/`. The newest
  part of the changelog, from 2.1.335 to 2.1.337, has no entry about `AGENTS.md`; the rest wasn't
  searched.
- `.claude/settings.json` holds a project's shared settings, committed to Git.
  `.claude/settings.local.json` holds one person's settings, and Claude Code keeps it out of Git
  when it creates the file. ADR-0018 (clients detected by markers) uses both as markers.

### CC-SKILL: skills

Partial, 2026-12-06.

- Project skills are in `.claude/skills/<name>/SKILL.md` (Verified 2026-12-06). A
  `.claude/skills/` folder in a subfolder loads the first time Claude reads or edits a file in
  that subfolder.
- Unknown front matter is ignored: carried over from 2026-11-16. On 2026-12-06 it came only from
  a summary of the page, not its text, so it wasn't verified again.

### CC-AGENT: subagents

Verified 2026-12-27, at https://code.claude.com/docs/en/sub-agents and
https://code.claude.com/docs/en/tools-reference.

- Project agents are Markdown files in `.claude/agents/`, with YAML front matter; the body is the
  system prompt. Only `name` and `description` are required. Claude Code skips a file that lacks
  either, whose front matter doesn't parse as YAML, or whose `name` starts with `-`, has a `:`, or
  is longer than 256 characters. It ignores a field it doesn't know.
- `tools` is "a comma-separated string such as `Read, Grep, Bash` or a YAML list". Without it, the
  agent inherits every tool, those of the project's MCP servers included. When no name in it is a
  tool that the agent can have, the agent usually fails to start.
- An MCP tool is named `mcp__<server>__<tool>`, and `mcp__<server>__*` stands for all of a server's
  tools.
- `Read` opens files, and `Grep` and `Glob` search them. `Edit`, `Write`, and `NotebookEdit`, which
  is for the cells of a Jupyter notebook, change them. `Bash` and `PowerShell` run commands, and
  `WebFetch` and `WebSearch` use the web. `PowerShell` is a tool on Windows, and elsewhere only when
  the user turns it on; a rule about `Bash` doesn't limit it.
- On macOS, Linux, and WSL, `Grep` and `Glob` aren't among the default tools. An agent has them when
  its `tools` lists them and leaves out `Bash`.
- **Observed on 2026-12-27,** with Claude Code 2.1.358 in `claude -p` on Linux (M4.7). A stand-in
  for the model, a server on the same machine, recorded each request, so the tools and the
  instructions that an agent got could be read there. An agent got the tools it listed, a
  placeholder of Claude Code's own, and nothing else, so none of the project's other MCP servers'
  tools. One that listed all of Claude Code's own tools named above got all but `Grep`, `Glob`, and
  `PowerShell`. A `readonly` field, which is for Cursor, changed nothing, and a description with
  quotes and backslashes arrived as it was written.

### CC-MCP: project MCP configuration

Partial, 2026-12-10, at https://code.claude.com/docs/en/mcp and
https://code.claude.com/docs/en/settings. The MCP page was read in full up to about 80,000
characters; the rest was read only as a summary, and its last part not at all.

- `.mcp.json` in the project root, with a top-level `mcpServers` object keyed by server name. A
  stdio entry has `command`, `args`, and `env`, and may have `timeout` in milliseconds. An entry
  with no `type` is read as a stdio server.
- `${VAR}` and `${VAR:-default}` expand in `command`, `args`, `env`, `url`, and `headers`. A
  `${VAR}` with no default and no value stays as its text.
- Claude Code sets `CLAUDE_PROJECT_DIR` in a stdio server's environment, not in its own, so a
  project's `.mcp.json` can use it in `command` or `args` only with a default, such as
  `${CLAUDE_PROJECT_DIR:-.}`.
- A stdio server's working directory isn't documented. **Observed on 2026-12-27,** with Claude
  Code 2.1.358 in `claude -p` (M4.6): it is the folder Claude Code was started in. Started in a
  subfolder, Claude Code read the project's `.mcp.json` from two folders up, started its servers
  in the subfolder, and set `CLAUDE_PROJECT_DIR` to the subfolder too. Agenticforge's entry passes
  no `--root`, so its server serves that folder.
- Interactive sessions ask before using a project's `.mcp.json` servers, and a cloned repository
  can't approve its own servers; `claude -p` loads them without asking.
- Server names added with `claude mcp` use only letters, digits, `-`, and `_`. Claude Code
  reserves the names of its built-in servers, such as `workspace`, `claude-in-chrome`, and
  `computer-use`. A maximum length isn't documented.

## Agent Skills and `AGENTS.md`

### SKILLS: Agent Skills specification

Verified 2026-12-06: the front matter for task M2.1, and the rest for task M2.6.

- A skill is a folder containing at least `SKILL.md`, with optional `scripts/`, `references/`,
  `assets/`, and other files.
- Front matter: `name` (required; 1 to 64 characters of lowercase `a-z`, `0-9`, and `-`; no
  leading, trailing, or double hyphen; must match the folder's name) and `description`
  (required, 1 to 1,024 characters); optional `license`, `compatibility` (at most 500
  characters), `metadata`, and `allowed-tools` (marked experimental). `metadata` is a "map from
  string keys to string values", and `license` holds a license name or the name of a bundled
  license file. The text around the table also speaks of "unicode lowercase alphanumeric
  characters", so the limits on `name` are looser in one place than in the table.
- The specification doesn't fix where skills live. Its guide for clients,
  https://agentskills.io/client-implementation/adding-skills-support, suggests
  `<project>/.<client>/skills/` as a client's own location and `<project>/.agents/skills/` for
  sharing between clients, "a widely-adopted convention for cross-client skill sharing". It adds
  that some clients also scan `.claude/skills/`.

### AGENTSMD: `AGENTS.md`

Verified 2026-12-06.

- Plain Markdown at the repository root, with no required fields. "The closest AGENTS.md to the
  edited file wins."
- The site lists 23 supporting tools, including Codex, Cursor, Gemini CLI (through
  `context.fileName` in `.gemini/settings.json`), the GitHub Copilot coding agent, VS Code, Aider,
  Zed, Windsurf, and Devin. Its "View all supported agents" link wasn't followed.

## OpenAI Codex

Read for `rust-v0.169.0` on 2026-11-16. For task M2.6, on 2026-12-06, the docs at
developers.openai.com answered with permanent redirects to the same pages at learn.chatgpt.com,
which were read. The newest release then was the pre-release `rust-v0.176.0-alpha.27`, of
December 6; the first page of releases showed only pre-releases, and none marked as the latest.
For task M4.6, on 2026-12-10, the MCP docs and the `main` branch's `codex-rs/config/` were read,
when the releases page marked `rust-v0.177.0` as the latest. For task M4.7, on 2026-12-27, the
subagents page and `codex-rs/core/src/agent/role.rs` on `main` were read, and Codex 0.180.0 was run.

### CODEX-AGENTS: `AGENTS.md` discovery

Verified 2026-12-06, at https://learn.chatgpt.com/docs/agent-configuration/agents-md.

- From the project root, usually the Git root, down to the current folder, at most one file per
  folder: `AGENTS.override.md`, then `AGENTS.md`, then the names in
  `project_doc_fallback_filenames`. The combined size is capped by `project_doc_max_bytes`,
  32 KiB by default. ADR-0018 uses `AGENTS.override.md` as a marker of Codex.
- Project files aren't loaded in untrusted projects: carried over from 2026-11-16.

### CODEX-CONFIG: `config.toml` and MCP

- Project configuration is `.codex/config.toml`, and Codex loads a project's `.codex/` folder
  only when the user trusts the project (Verified 2026-12-06, at
  https://learn.chatgpt.com/docs/config-file/config-basic). A trusted project's file can define
  `mcp_servers`, which isn't among the keys a project file can't set (2026-12-10, from a summary
  of https://learn.chatgpt.com/docs/config-file/config-reference and
  https://learn.chatgpt.com/docs/extend/mcp?surface=cli).
- A stdio server is a `[mcp_servers.<name>]` table. `RawMcpServerConfig` in
  https://github.com/openai/codex/blob/main/codex-rs/config/src/mcp_types.rs, read on
  2026-12-10, makes every key optional and picks stdio when `command` is there, so `command` is
  required for stdio. Its other stdio keys include `args`, `env`, `env_vars`, `cwd`,
  `startup_timeout_sec`, `tool_timeout_sec`, `enabled`, `enabled_tools`, and `disabled_tools`; a
  stdio table with `url`, `http_headers`, or another HTTP key is refused.
- The table's name is a map key, which `mcp_types.rs` doesn't check. Unknown keys: the struct
  denies them in its JSON schema only, not when it reads the file; `strict_config.rs` wasn't
  read (UNVERIFIED).
- A stdio server's working directory without `cwd`, and whether `${VAR}` expands in `command`,
  `args`, or `cwd`, aren't documented, and the code that starts the server wasn't read. Whether
  `${VAR}` expands is UNVERIFIED. **Observed on 2026-12-27,** with Codex 0.172.0 in `codex exec`
  (M4.6): the working directory is the folder Codex was started in, or the one its `-C` option
  names, even when that is a subfolder of the project. Agenticforge's entry passes no `--root` and
  no variable.
- **TOML version** (read on 2026-12-04 for `rust-v0.174.0`, released December 4, from
  `codex-rs/Cargo.toml`, `codex-rs/Cargo.lock`, the first part of
  `codex-rs/core/src/config/mod.rs`, and the changelogs of the `toml` crates in
  `toml-rs/toml`; Partial): the workspace asks for `toml = "0.9.5"` and `toml_edit = "0.24.0"`,
  which the lock file resolves to `toml` 0.9.11+spec-1.1.0 and `toml_edit` 0.24.0+spec-1.1.0.
  Both changelogs give TOML 1.1 parsing to those lines on 2025-12-18 (`toml` 0.9.10 and
  `toml_edit` 0.24.0). `config/mod.rs` reads the configuration as a `toml::Value` and edits it
  with `toml_edit::DocumentMut`. Not found: the call that turns the file's text into that value,
  which is likely in the `codex_config` crate, not read. So Codex reads TOML 1.1 as far as the
  crates it uses show. The lock also holds `toml_edit` 0.23.10+spec-1.0.0, which another crate
  brings in.

### CODEX-SKILLS: skills

Partial, 2026-12-06: read from a summary of https://learn.chatgpt.com/docs/build-skills, because
the page was cut off.

- `.agents/skills` in the current folder, in its parent inside a Git repository, and at the
  repository root. The page doesn't list `.codex/skills`. An optional `agents/openai.yaml` in a
  skill holds `policy.allow_implicit_invocation` (true by default) and other settings.

### CODEX-SUBAGENTS: custom agents

Verified 2026-12-27, at https://learn.chatgpt.com/docs/agent-configuration/subagents and in
https://github.com/openai/codex/blob/main/codex-rs/core/src/agent/role.rs.

- One TOML file per agent in `.codex/agents/`, with `name`, `description`, and
  `developer_instructions` required. The `name`, not the file's name, identifies the agent.
- An agent inherits its parent's permissions and MCP servers. `sandbox_mode`, `approval_policy`, and
  `mcp_servers` in its file "don't override the parent configuration".
- The only limits on its tools are five switches under `features`, each set to `false`:
  `shell_tool`, `apps`, `plugins`, `memories`, and `request_permissions_tool`. `role.rs` drops every
  other feature, and a switch set to `true`. The page says that instructions "can ask an agent to
  avoid edits, but they don't create a separate read-only sandbox".
- **Observed on 2026-12-27,** with Codex 0.180.0 in `codex exec`, checked as for CC-AGENT (M4.7):
  - `features.shell_tool = false` took away `exec_command` and `write_stdin`, which run commands,
    and left `apply_patch`, which edits files. So Codex can't hold an agent to reading. It had no
    other tool that reads a text file, so without its shell an agent there can't read one.
  - The agent had the tools of every MCP server in the project.
  - In a project that isn't trusted, Codex offered no agent from `.codex/agents/`.

## Cursor (Partial)

Read on 2026-11-16, for IDE 3.27 and CLI v2026.10.22. For task M2.6, on 2026-12-06, the pages
under cursor.com/docs/ answered with permanent redirects to docs.grok.com/build/, and Cursor's
changelog says "Cursor is now Grok Build". The changelog names no version; its newest entry is
dated November 6, 2026. For task M4.6, the MCP page was read on 2026-12-10, again through the
redirect, with no version shown. For task M4.7, the subagents page was read on 2026-12-27, with no
version shown either. Cursor itself wasn't run for any task.

### CURSOR-RULES: rules and instruction files

Partial, 2026-12-06, at https://docs.grok.com/build/agents-window/rules.

- `AGENTS.md` is read in the project root and in subfolders. Project rules in `.cursor/rules/`
  must have the `.mdc` extension: the Agents Window ignores a `.md` file there, which the Terminal
  UI reads.
- `CLAUDE.md`, always applied: carried over from 2026-11-16. The page read on 2026-12-06 doesn't
  mention it, so it is UNVERIFIED.

### CURSOR-MCP

Partial, 2026-12-10, at https://docs.grok.com/build/agents-window/mcp, which
cursor.com/docs/context/mcp redirects to.

- A project's servers are in `.cursor/mcp.json`, with a top-level `mcpServers` object, and the
  user's in `~/.cursor/mcp.json`. The Terminal UI reads `.cursor/mcp.json` too. A root
  `.mcp.json` isn't mentioned.
- A stdio entry has `type`, marked required, with the value `"stdio"`; `command`, required; and
  `args`, `env`, and `envFile`, optional. A `cwd` key isn't mentioned.
- Variables resolve in `command`, `args`, `env`, `url`, and `headers`: `${env:NAME}`,
  `${userHome}`, `${workspaceFolder}`, the project root ("the folder that contains
  `.cursor/mcp.json`"), `${workspaceFolderBasename}`, and `${pathSeparator}` or `${/}`.
  Agenticforge's entry passes `--root ${workspaceFolder}`, so its server serves the project
  whatever folder Cursor starts it in.
- A stdio server's working directory isn't documented (UNVERIFIED). Cursor asks before using MCP
  tools by default; an approval step for the project file isn't mentioned.

### CURSOR-SKILLS and CURSOR-AGENTS

- Skills (Verified 2026-12-06, at https://docs.grok.com/build/agents-window/skills):
  `.agents/skills/` and `.cursor/skills/`, and `.claude/skills/` and `.codex/skills/` for
  compatibility, including such folders in subfolders. The Terminal UI reads `.grok/skills/`
  instead.
- Agents (Partial, 2026-12-27, at https://docs.grok.com/build/agents-window/subagents):
  - `.cursor/agents/`; `.claude/agents/`, for compatibility; and `.grok/agents/`, only while a
    setting for third-party configuration is on. `.cursor/agents/` wins when two folders have an
    agent of the same name. The Terminal UI reads `.grok/agents/`. The page doesn't mention
    `.codex/agents/`, which this entry listed before.
  - The front matter may have `name`, `description`, `model`, `readonly`, and `is_background`, and
    needs none of them. `readonly: true` is the only limit, "no file edits, no state-changing shell
    commands"; there is no list of allowed tools.
  - An agent inherits every tool of its parent, those of MCP servers included.
  - What Cursor does with a field it doesn't know, such as Claude Code's `tools`, isn't documented
    (UNVERIFIED).

## Antigravity

Google's Antigravity is a coding agent with a desktop app, a CLI named `agy`, and other forms. For
task M4.9, on 2026-12-27, its documentation was read, which shows no version or date, and
Antigravity CLI 1.6.4 was run in scratch projects, in its non-interactive mode (`agy -p`). What
those runs showed is marked **Observed**. The desktop app wasn't run. Antigravity took the place of
Google's Gemini CLI ([ADR-0020](adr/0020-antigravity-replaces-gemini-cli.md), Antigravity replaces
Gemini CLI as a supported client), whose entries are in this file's Git history.

### ANTIGRAVITY-CONTEXT: instructions and rules

Verified 2026-12-27, at https://antigravity.google/docs/customization-discovery/ and
https://antigravity.google/docs/rules/.

- Antigravity looks for `AGENTS.md`, `GEMINI.md`, and `.agents/` in the folder it starts in and in
  each folder above it, up to the root of the repository, which holds `.git` or `.jj`. Outside a
  repository, it looks only in the folder it starts in.
- `AGENTS.md` and `GEMINI.md` are always read, and so are `.agents/AGENTS.md` and
  `.agents/GEMINI.md`. **Observed:** with no setting that names it, Antigravity CLI read the
  root's `AGENTS.md`, also when it was started in a subfolder.
- The files in `.agents/rules/` are its own kind of rule. Each has front matter whose `trigger` is
  `always_on`, `model_decision`, `glob`, or `manual`.
- A rule file over 24,000 bytes is cut short; the page doesn't say whether that covers
  `AGENTS.md`. When the rules that are always read hold more than 20,000 tokens together, the
  largest become one line each, with a path and a description, for the agent to read when it needs
  them.
- It still reads older names of `.agents/`: `.agent/`, `_agents/`, and `_agent/`.
- The only file the pages name in a repository's `.gemini/` is `.gemini/config.json`, which can
  point to a person's own folder in a shared repository.

### ANTIGRAVITY-MCP

Partial, 2026-12-27, at https://antigravity.google/docs/mcp/, and for approval,
https://antigravity.google/docs/permissions/, which was read only up to about 40,000 characters,
and https://antigravity.google/docs/cli/headless/.

- A project's servers are in `.agents/mcp_config.json`. The CLI loads them together with the
  user's own, in `~/.gemini/config/mcp_config.json`, and those of its plugins.
- The top level holds `mcpServers`, an object keyed by server name. A stdio entry needs `command`,
  and may have `args`, `env`, `cwd`, `disabled`, `enabledTools`, `disabledTools`, `tools`, and
  `timeoutSeconds`. There is no `type` key, and a remote server has `serverUrl`.
- Not documented: a variable for the project root, whether variables expand in `args`, a stdio
  server's working directory without `cwd`, comments in the file, the characters a server name can
  have, and which file wins when two name the same server.
- **Observed:** a server starts in the folder that Antigravity CLI was started in, and
  `"cwd": "."` gives the same folder. In a subfolder of a repository, the CLI still reads the
  root's `.agents/mcp_config.json`, but starts the servers in the subfolder. `${workspaceFolder}`
  and `${PWD}` in `args` reach the server as they are written. So Agenticforge's entry passes no
  `--root`.
- **Observed:** Antigravity CLI reads neither `.mcp.json` nor `.gemini/settings.json`, so it needs
  an entry in this file.
- **Observed:** `agy mcp list` lists only the user's own servers. In a project whose file works, it
  says that no server is configured.
- By default, Antigravity asks before it calls an MCP tool. Its settings can allow one, as
  `mcp(<server>/<tool>)`. `agy -p` can't ask, so it refuses the call. **Observed:** in a folder it
  hadn't been told to trust, `agy -p` started the servers without asking. What the interactive mode
  asks first wasn't checked.

### ANTIGRAVITY-SKILLS

Verified 2026-12-27, at https://antigravity.google/docs/skills?app=cli.

- A project's skills are in `.agents/skills/<folder>/SKILL.md`, or in the older `.agent/skills/`.
  The front matter needs `description`. It may have `name`, which is otherwise the folder's name,
  and `disable-slash-command`.
- Each skill is also a command, `/<name>`, unless it sets `disable-slash-command: true`.
- The page doesn't mention `disable-model-invocation`, which each of Doctrina's 13 skills sets, so
  that a skill starts only when someone types it. **Observed:** Antigravity CLI leaves a skill that
  sets it out of the list the model sees, and `/<name>` still runs the skill.

### ANTIGRAVITY-AGENTS

Partial, 2026-12-27, at https://antigravity.google/docs/subagents/, and read again that day for task
M4.7, with two texts that come with Antigravity CLI 1.6.4: its changelog, which `agy changelog`
prints, and its guide to moving agents from Claude Code, the built-in skill
`migrate-agent-settings`.

- A project's agents are in `.agents/agents/`, each as `<name>.md` or `<name>/agent.md`. The front
  matter needs `name` and `description`. By default, a user can choose the agent (`mainAgent`), and
  another agent can start it (`subagent`).
- `tools` is a list of names. The page names only `read_file`, `edit_file`, `write_file`,
  `run_command`, and `send_message`. The guide's list for an agent that may use every tool is
  `read_file`, `edit_file`, `write_file`, `run_command`, `manage_task`, and `search_web`, and it
  gives `run_command` and `manage_task` in place of Claude Code's `Bash`. Without `tools`, the agent
  gets "a small read-only default set". **Observed:** an agent with those six names started, and
  named those six as its tools.
- The page warns of a known issue: a name in `tools` that is misspelled or that Antigravity
  doesn't have can stop the agent from answering. **Observed:** `call_mcp_tool`, the tool that calls
  the tools of MCP servers, is such a name. So `tools` can't list an MCP tool.
- The changelog says that version 1.2.7 took `find_by_name`, `grep_search`, and `list_dir` out of
  the default tools "while keeping them available to custom agents that explicitly list them in
  `tools`". **Observed,** with two models: an agent that listed them wasn't given them, and
  `read_file` fails on a folder. So an agent that can't run commands opens files by their paths, and
  can't search or list them.
- `mcpServers` holds "Custom Model Context Protocol servers configured for this subagent", as a list
  of objects whose form the page doesn't give. The changelog names `inheritMcp`, from version 1.1.6,
  which the page doesn't mention. **Observed:** an agent can use the tools of every MCP server in
  the project. With `inheritMcp: false` it can use none of them, and with
  `mcpServers: [{"name": "<name>", "command": "agenticforge", "args": ["mcp", "<name>"]}]` as well,
  only that server's. `inheritCustomizations: false` didn't take them away.
- An agent that another one starts gets `send_message`, which answers that one, without listing it,
  unless `excludeDefaultComponents` is `true`.
- **Observed:** Antigravity CLI offered the agent in `.agents/agents/<name>.md`, and not the one
  in `.claude/agents/`. `agy agents` lists a project's agents only when the user trusts the folder.

## GitHub Copilot (Partial)

Read on 2026-11-16, for Copilot CLI v1.0.112 and VS Code 1.146.0. For task M2.6, on 2026-12-06,
the pages on instructions, skills, and agents were read again, when Copilot CLI v1.0.121, of
December 4, was the latest release. For task M4.6, on 2026-12-10, the MCP pages of the CLI and of
VS Code were read. For task M4.7, on 2026-12-27, the pages on agents of both were read, and Copilot
CLI 1.0.129 was run. VS Code wasn't run for any task.

### COPILOT-INSTR: instructions

Verified 2026-12-06, at
https://docs.github.com/en/copilot/how-tos/configure-custom-instructions/add-repository-instructions
and https://docs.github.com/en/copilot/reference/custom-instructions-support.

- A repository's instructions are `.github/copilot-instructions.md`, files named
  `NAME.instructions.md` in `.github/instructions/` with an `applyTo` front matter key, and
  `AGENTS.md` anywhere in the repository, where the nearest one wins.
- The cloud agent and the CLI read `AGENTS.md`, `CLAUDE.md`, and `GEMINI.md`; Copilot Chat in VS
  Code reads `AGENTS.md`.

### COPILOT-SKILLS and COPILOT-AGENTS

- Skills (Verified 2026-12-06): `.github/skills/`, `.claude/skills/`, and `.agents/skills/`.
- Agents (Partial, 2026-12-27, at
  https://docs.github.com/en/copilot/reference/custom-agents-configuration,
  https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-command-reference,
  https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/create-custom-agents-for-cli,
  and in what `copilot help agents` prints):
  - `.github/agents/`, each a Markdown file named `<name>.agent.md` or `<name>.md`, and
    `.claude/agents/`. For the CLI, two files of the same name are one agent, and the one in
    `.github/agents/` wins.
  - `description` is required, and `name` optional. The instructions can have at most 30,000
    characters. The CLI ignores a field it doesn't know, with a warning.
  - `tools` is a list or a comma-separated string. Without it, the agent has every tool, and a name
    that Copilot doesn't know is ignored. `read`, `search`, `edit`, `execute`, and `web` each stand
    for a group of tools, and Claude Code's names for the same tools work too. An MCP tool is
    `<server>/<tool>`, and `<server>/*` stands for all of a server's tools.
  - "The CLI can still add default tools to a restricted list." `strict-tools-list: true` prevents
    that for an agent that another one starts, but not for one that a user selects for the main
    session.
  - **Observed on 2026-12-27,** with Copilot CLI 1.0.129 in `copilot -p`, checked as for CC-AGENT
    (M4.7): an agent with `read`, `search`, and one MCP tool got the tools `view`, `rg`, and `glob`
    and that MCP tool, and none of the project's other servers'. `edit` added `apply_patch`, and
    `execute` added `bash` and three tools that go with it. `web` couldn't be checked, because the
    CLI has no web tools offline, which the check needed. From `.claude/agents/` alone, an agent got
    no MCP tool, because Claude Code's names for them aren't Copilot's.
  - VS Code (dated 2026-12-15, at
    https://code.visualstudio.com/docs/copilot/customization/custom-agents and
    https://code.visualstudio.com/docs/agents/reference/custom-agent-file-reference) reads
    `.github/agents/`, and `.claude/agents/` in Claude's format. There it gives `tools` as
    "Comma-separated allowed tool names", with no other form, and "maps supported Claude tool and
    model names to their VS Code equivalents". Which file wins when both have an agent isn't
    documented.

### COPILOT-MCP

Partial, 2026-12-10, at
https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers, with no
date or version shown, and https://code.visualstudio.com/docs/copilot/customization/mcp-servers
and https://code.visualstudio.com/docs/copilot/reference/mcp-configuration, dated 2026-12-09.

- The Copilot CLI reads `.mcp.json` in any folder from the working folder up to the repository
  root, and `.github/mcp.json`; `.mcp.json` wins when both are in one folder. A project file uses
  a top-level `mcpServers` object, or server names at the top level. The CLI doesn't read
  `.vscode/mcp.json`.
- The CLI's stdio entry has `command`, `args`, `env`, `tools`, and `timeout`; its example uses
  `"type": "local"`, and its `--transport` option defaults to `stdio`. Whether `type` is required
  isn't documented (UNVERIFIED); Agenticforge's entry in `.mcp.json` has none, as Claude Code
  reads an entry with no `type` as stdio.
- The CLI loads a project's servers only after the user confirms that the folder is trusted.
  Credentials are referenced as `${VAR}`; other forms, and the working directory, aren't
  documented.
- VS Code reads a top-level `mcpServers` object in a workspace-root `.mcp.json`, with `${NAME}`
  and `${NAME:-default}`, and its guided setup offers that file only while the experimental
  setting `chat.mcp.workspaceRootConfig.enabled` is on. `.vscode/mcp.json` uses `servers`
  instead. The cloud agent is configured in the repository's settings, not in a file (carried
  over from 2026-11-16).

## Model Context Protocol

### MCP-SPEC: protocol specification

Read on 2026-12-05 for task M4.2, which builds the runtime in `src/mcp/` against it:

- the 2026-07-28 pages under https://modelcontextprotocol.io/specification/2026-07-28: `basic`,
  `basic/versioning`, `basic/transports/stdio`, `basic/patterns/cancellation`,
  `server/discover`, `server/tools`, and the changelog;
- the 2025-11-25 pages under https://modelcontextprotocol.io/specification/2025-11-25: `basic`,
  `basic/lifecycle`, `basic/transports`, `basic/utilities/ping`, `server/tools`, and the
  changelog; and the 2025-06-18 changelog;
- both versions' `schema/<version>/schema.ts` in the `modelcontextprotocol/modelcontextprotocol`
  repository on GitHub, at `main`.

Status: Partial. The second part of each `schema.ts`, after about 39,900 characters, where
`Tool`, `ListToolsResult`, and `CallToolResult` are defined, was read only through a summary;
the tools pages confirm the fields below. The last two facts under "Both versions" are carried
over from 2026-11-16 and weren't read again.

**Versions.** https://modelcontextprotocol.io/llms.txt lists 2026-07-28, 2025-11-25,
2025-06-18, 2025-03-26, 2024-11-05, and a draft. The 2026-07-28 `schema.ts` sets
`LATEST_PROTOCOL_VERSION` to `"2026-07-28"`; no page calls a version final. The versioning page
calls 2025-11-25 and earlier "legacy", 2026-07-28 and later "modern", and a server that speaks
both "dual-era". A dual-era server "selects its behavior from how the client opens": a request
with the modern `_meta` is served statelessly, and `initialize` selects legacy semantics. It
"MAY serve both eras concurrently on the same endpoint or process". What it does when one stdio
process mixes the two isn't stated.

**2025-11-25:**

- `initialize` takes `protocolVersion`, `capabilities`, and `clientInfo`, all required. Its
  result has `protocolVersion`, `capabilities`, `serverInfo` (`name` and `version` required),
  and an optional `instructions`.
- A server that supports the requested version "MUST respond with the same version"; otherwise
  it answers with another version it supports, which should be its latest. A client that can't
  use that version should disconnect (SHOULD on the lifecycle page, MUST in `schema.ts`).
- The client then sends `notifications/initialized`. It "SHOULD NOT send requests other than
  pings" before the server answers `initialize`; what a server does with one isn't stated.
- `ping` gets an empty result, `{}`, at any time.
- A request id is a string or an integer, and "MUST NOT be null". An error response has no id
  when the id couldn't be read.
- 2025-06-18 removed JSON-RPC batches ("Remove support for JSON-RPC batching").
- A server with tools declares the `tools` capability, whose `listChanged` is optional.
  `tools/list` returns `tools` and an optional `nextCursor`.
- A tool has a `name` and an `inputSchema`, a JSON Schema object whose root `type` is
  `"object"`. It may also have `title`, `description`, `icons`, `outputSchema`, `annotations`,
  `execution`, and `_meta`. Annotations such as `readOnlyHint` are hints, which clients treat as
  untrusted. A name "SHOULD be between 1 and 128 characters" of `A-Z`, `a-z`, `0-9`, `_`, `-`,
  and `.`, and should be unique within the server.
- `tools/call` takes `name` and an optional `arguments`. It returns `content`, a list of blocks
  such as `{"type": "text", "text": "…"}`, an optional `structuredContent`, and `isError`, false
  when absent.
- An error inside the tool, including invalid arguments, is a result with `isError: true`, so the
  agent sees it. An unknown tool is a JSON-RPC error: -32602 in the spec's example, with the
  message `Unknown tool: invalid_tool_name`.

**2026-07-28**, as its changelog and pages change 2025-11-25:

- There is no handshake: `initialize`, `notifications/initialized`, and `ping` are removed.
- Every request's `_meta` must hold `io.modelcontextprotocol/protocolVersion`, a string, and
  `io.modelcontextprotocol/clientCapabilities`, an object. A request missing a required field is
  malformed, and the server "MUST reject it" with -32602. Notifications don't carry these fields.
- A version the server doesn't implement gets an `UnsupportedProtocolVersionError`: code -32022,
  with `data` `{"supported": […], "requested": "…"}`. The example's message is
  `Unsupported protocol version`, and its `supported` list is `["2026-07-28", "2025-11-25"]`.
- Every result has a `resultType`, `"complete"` for a finished result. Servers "SHOULD include"
  `io.modelcontextprotocol/serverInfo`, with `name` and `version`, in every result's `_meta`.
- Servers must implement `server/discover`. Its result has `supportedVersions`, `capabilities`,
  an optional `instructions`, and the caching fields: `ttlMs`, 0 or more, how many milliseconds a
  client may treat the result as fresh; and `cacheScope`, `"public"` when the result holds no
  user-specific data, or `"private"`. `tools/list` results carry the caching fields too. The
  examples use a `ttlMs` of 3600000 and 300000, with `"public"`.
- New error codes: -32020 (HTTP only), -32021 (the client lacks a capability the server needs),
  and -32022. Codes -32000 to -32019 must not be allocated, and -32002 and -32042 must not be
  sent.
- `structuredContent` may be any JSON value, and the order of `tools/list` "SHOULD be
  deterministic". Tools, their names and `inputSchema`, and tool errors are otherwise as in
  2025-11-25.
- Batches aren't mentioned. The stdio page says each message is "a single JSON-RPC request,
  notification, or response".
- A stdio client should probe with `server/discover` first. A `DiscoverResult`, or a recognized
  modern error, means a modern server. Any other error, or no reply in time, means a legacy one,
  and the client falls back to `initialize`.

**Both versions:**

- stdio: messages are UTF-8, delimited by newlines, and "MUST NOT contain embedded newlines".
  The server "MUST NOT write anything to its stdout that is not a valid MCP message", and may
  write logs to standard error.
- To shut a stdio server down, the client closes its standard input, then sends SIGTERM, then
  SIGKILL. 2026-07-28 adds that servers "SHOULD exit promptly" when standard input closes.
- Carried over from 2026-11-16: authorization is optional, and stdio servers "SHOULD NOT" follow
  it.
- Carried over from 2026-11-16: installers must show "the exact command that will be executed,
  without truncation".

**Tools, read again on 2026-12-09** for task M4.4, which writes the first tools: the
`server/tools` pages of 2025-11-25 and 2026-07-28, both fetched that day. Status: Verified for
these points.

- A tool's `inputSchema` "MUST be a valid JSON Schema object (not `null`)", in the 2020-12
  dialect unless its `$schema` names another, such as draft-07. Neither page restricts or
  recommends any keyword, such as `oneOf`, `enum`, or `required`; every example has `"type":
  "object"` at the root. For a tool with no arguments, both pages recommend
  `{"type": "object", "additionalProperties": false}`.
- 2026-07-28 adds an optional `x-mcp-header` annotation on a property, for HTTP transports only,
  and makes a tool's `description` optional.
- A tool name is unchanged: 1 to 128 characters of letters, digits, `_`, `-`, and `.` (SHOULD),
  case-sensitive, and unique within a server.
- An error in the tool, including "Input validation errors (e.g., date in wrong format, value out
  of range)", is a result with `isError: true`. An unknown tool or a malformed request is a
  JSON-RPC error.
- Neither version states a limit on the size of a text block.

**Tools, read again on 2026-12-10** for task M4.5, whose `roadmap` tools read files in the
user's project: the same two pages, both fetched in full that day. Status: Verified for these
points. Every point above still holds, and:

- Both pages give `{"type": "object", "additionalProperties": false}` as the recommended schema
  of a tool with no arguments, and list `{"type": "object"}` as valid too.
- Both pages' security sections say servers "**MUST**: Validate all tool inputs" and should
  implement access controls. Neither mentions roots, paths, or reading the user's files, so how
  far a tool may read is the server's to decide; `docs/subsystems/mcp.md` says what `roadmap`
  reads.
- An error in a tool other than an invalid input, such as a missing file, isn't named on either
  page. The runtime reports it as it reports an invalid input, a result with `isError: true`,
  since only an unknown tool and a malformed request are protocol errors.
- Neither page mentions `readOnlyHint`. Both say clients "**MUST** consider tool annotations to
  be untrusted unless they come from trusted servers".

`docs/subsystems/mcp.md` records how the runtime settles what the spec leaves open.

### MCP-CLIENTS: the versions clients send

Read on 2026-12-05 for task M4.2, to choose which versions the runtime speaks. Status: Partial.
Cursor and the Copilot CLI state no version, Claude Code doesn't name its v1 revision, and Codex's
row comes in part from the MCP library it pins rather than from its own code. Antigravity's row
replaced Gemini CLI's on 2026-12-27 (M4.9), and comes from a run, not from its documentation.

| Client | Source read | What it sends |
| --- | --- | --- |
| OpenAI Codex CLI | `rust-v0.174.0` (2026-12-04): `codex-rs/rmcp-client/src/protocol_mode.rs`, and the `rmcp` crate 3.6.0 at commit `b11a40d889e022087d7f2b8cd23aa28e19ceaf5b`, which `codex-rs/Cargo.toml` pins | By default, `initialize` with 2025-06-18; it doesn't check the version the server returns. An opt-in mode probes `server/discover` with 2026-07-28, and falls back to `initialize` with 2025-06-18 after a non-modern error or 10 s without a reply. Where Codex builds its `initialize` request wasn't read |
| Antigravity CLI | 1.6.4, run on 2026-12-27 with a script in front of Agenticforge's servers that logged each message | `server/discover`, then `tools/list`, each with 2026-07-28, to a server that answers `server/discover`; it sent no `initialize`. What it sends to a server that doesn't speak 2026-07-28 wasn't checked |
| GitHub Copilot in VS Code | `microsoft/vscode` at `main` on 2026-12-05, commit not recorded: `src/vs/workbench/contrib/mcp/common/mcpServerRequestHandler.ts` and `src/vs/platform/mcp/common/modelContextProtocol.ts` | `initialize` with 2025-11-25. It doesn't check the version returned, and no 2026-07-28 code was found |
| GitHub Copilot CLI | https://github.com/github/copilot-cli, its changelog back to 1.0.115 (newest 1.0.121, 2026-12-04), and https://docs.github.com/copilot/concepts/agents/about-copilot-cli | UNVERIFIED: no version stated |
| Claude Code | https://code.claude.com/docs/en/mcp, undated | Its v1 runtime is built on the MCP TypeScript SDK 1.x, whose revision the page doesn't name. Its v2 runtime, on the SDK 2.0, asks stdio servers whether they support 2026-07-28, uses it with those that do, and connects to the others as v1 does |
| Cursor | https://cursor.com/docs/context/mcp, which redirects to https://docs.grok.com/build/agents-window/mcp ("Cursor is now Grok Build"), and its changelog back to 2026-10-13 | UNVERIFIED: no version stated |

In the MCP TypeScript SDK, `packages/core/src/constants.ts` on `main` still sets
`LATEST_PROTOCOL_VERSION` to `"2025-11-25"`. Its v2 client speaks 2026-07-28 only when told to
negotiate (`versionNegotiation`); by default it sends `initialize`
(https://ts.sdk.modelcontextprotocol.io/v2/protocol-versions.html).

## JSON-RPC

### JSONRPC: JSON-RPC 2.0

Read on 2026-12-05 from https://www.jsonrpc.org/specification, which carries no date. MCP's
messages are JSON-RPC 2.0 messages, and `src/mcp/message.rs` (M4.2) reads and writes them.
Status: Verified.

- A request has `jsonrpc`, exactly `"2.0"`; `method`, a string; an optional `params`, an array
  or an object; and an `id`, a string, a number, or null. A notification is a request without an
  `id`, and the server "MUST NOT reply" to one.
- A response has `jsonrpc`, the request's `id`, and exactly one of `result` and `error`. When the
  server couldn't detect the id, as after a parse error or an invalid request, the `id` "MUST be
  Null".
- An error has an integer `code`, a `message`, and an optional `data`. The predefined codes are
  -32700 (parse error), -32600 (invalid request), -32601 (method not found), -32602 (invalid
  params), and -32603 (internal error). Codes -32768 to -32000 are reserved, and -32000 to -32099
  are for errors an implementation defines.
- A batch is an array of requests, answered with an array of responses. An empty array, or a
  batch that isn't valid JSON, gets a single error response. MCP removed batches in 2025-06-18
  (MCP-SPEC).
- Method names that start with `rpc.` are reserved.

## JSON

### JSON: RFC 8259

Read on 2026-12-04 from https://www.rfc-editor.org/rfc/rfc8259: RFC 8259, December 2017, an
Internet Standard (STD 90). `src/formats/json.rs` (M4.1) reads it, for the package and for
`xtask`, which had its own reader until M4.1 replaced it. Status: Verified.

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

The reader in `src/formats/json.rs` accepts the grammar and nothing more. It rejects what the RFC
leaves unpredictable, a repeated name and an unpaired surrogate, and a byte order mark, which the
RFC lets a parser ignore. Its limits are 1 MiB of text, 64 levels of nesting, and 1,024 bytes for
the text of one number.

## TOML

### TOML: TOML v1.1.0

Read on 2026-12-04 from https://toml.io/en/v1.1.0, "Published on 12/18/2025", and the
`CHANGELOG.md` of `toml-lang/toml`, whose newest release is "1.1.0 / 2025-12-18". toml.io lists
v1.1.0 as the current version. `src/formats/toml.rs` (M4.1) relies on it. Status: Verified.

- **Encoding:** "A TOML file must be a valid UTF-8 encoded Unicode document." The v1.1.0 page
  says nothing about a byte order mark. The changelog's unreleased section, which is in no
  release yet, adds that parsers must never write one and may read one, though that is
  discouraged.
- **Newlines:** "Newline means LF (U+000A) or CRLF (U+000D U+000A)."
- **Repeats:** "Defining a key multiple times is invalid", and a table can't be defined more than
  once either.
- **Integers:** at least the 64-bit signed range is recommended, a parser may support any size,
  and an integer it can't represent must be an error.
- **Files:** the extension `.toml` and the media type `application/toml`.
- **What v1.1.0 adds to v1.0.0:** line breaks and trailing commas in inline tables; the `\xHH`
  escape for code points up to 255 and the `\e` escape; optional seconds in times; and
  clarifications: comments never change the tables a parser produces, dotted keys define tables,
  line breaks in multi-line literal strings are normalized, and a parser may support any integer
  or float size.

`cargobay-codec` 0.2.0 parses TOML 1.1 and writes new text as TOML 1.0, which a TOML 1.1 parser
also reads (ADR-0016). The wrapper in `src/formats/toml.rs` keeps a byte order mark it reads, and
never writes text before it.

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

## Versions, commits, and Git

### CONVENTIONAL-COMMITS: Conventional Commits

Read on 2026-12-11 from the specification of Conventional Commits 1.0.0, which shows no date.
`cargo xtask release prepare` (M5.6) reads commit messages by it, in
`xtask/src/release_prepare/commit.rs`. Status: Verified.

- **The first line:** a type, which the specification calls a noun, then an optional scope, an
  optional `!`, and a required colon and space, then the description, which must follow them at
  once. A scope is a noun that names a section of the code base, in parentheses. The
  specification gives no other rule for the characters of a type or a scope, so
  `release prepare` takes a type of ASCII letters and a scope of any characters but whitespace
  and parentheses.
- **Breaking changes:** a `!` immediately before the `:`, or a footer of the uppercase text
  `BREAKING CHANGE`, a colon, a space, and a description. With the `!`, the footer may be left
  out. `BREAKING-CHANGE` is a synonym when used as a footer's token. A breaking change can be part
  of a commit of any type.
- **Footers:** each is a word token followed by `: ` or ` #`; a token uses `-` in place of
  whitespace, except `BREAKING CHANGE`. A footer's value may hold spaces and newlines, and
  parsing ends at the next valid token and separator.
- **Case:** implementations must not treat the parts of a message as case-sensitive, except
  `BREAKING CHANGE`, which must be uppercase. The specification says nothing on the case of
  `BREAKING-CHANGE`; `release prepare` reads it only in capitals, as it reads `BREAKING CHANGE`.
- **SemVer:** `fix` correlates with a patch release, `feat` with a minor release, and a breaking
  change with a major release. Other types have no implicit effect on the version unless they
  include a breaking change.

### SEMVER: Semantic Versioning

Read on 2026-12-11 from Semantic Versioning 2.0.0, which shows no date. "Versioning" in
`docs/05-release.md` follows it, `catalog::Version` (M4.3) reads its normal versions, and
`cargo xtask release prepare` (M5.6) raises them. Status: Verified.

- **Normal versions:** `X.Y.Z`, three non-negative integers with no leading zeros (rule 2).
- **Major version zero:** `0.y.z` is for initial development: anything may change at any time,
  and the public API shouldn't be considered stable (rule 4). Rule 6, on raising the patch
  version, is written for `x.y.Z | x > 0`; "Versioning" in `docs/05-release.md` decides how a
  `0.y.z` version rises for Agenticforge.
- **Resets:** raising the minor version resets the patch version to 0 (rule 7), and raising the
  major version resets both (rule 8).
- **Pre-releases:** a hyphen and dot-separated identifiers after the patch version, with no
  leading zeros in numeric identifiers (rule 9). `release prepare` doesn't count a tag with one
  as a release.

### GIT: `git log`, `git tag`, and revision ranges

Read on 2026-12-11 from the `git-log` page, last updated in Git 2.56.0 (2026-09-28), its
`pretty-formats` page, last updated in 2.54.0, and the `git-tag` page, last updated in 2.55.0,
all unchanged to 2.56.1; and checked against Git 2.43.0, which ran the tests of
`cargo xtask release prepare` (M5.6). Status: Verified.

- **Ranges:** `<commit1>..<commit2>` is short for `^<commit1> <commit2>`: the commits that
  `<commit2>` reaches and `<commit1>` doesn't.
- **Order:** `git log` shows commits in reverse chronological order by default, and `--reverse`
  outputs the commits it chose in the opposite order. The fixtures in `release prepare`'s tests
  give each commit its own date, so the order doesn't depend on commits made in the same second.
- **`--no-merges`:** leaves out commits with more than one parent, the same as
  `--max-parents=1`.
- **Placeholders:** `%H` is the commit hash, and `%B` the raw body, its subject and body
  unwrapped. A format string that isn't a named format and holds a `%` is read as if
  `tformat:` came before it, which appends the terminator after each commit, the last one
  included, rather than placing a separator between commits.
- **`-z`:** separates the commits with NULs instead of newlines. With
  `--format=%H%n%B -z`, Git 2.43.0 printed each commit's hash, a newline, and its message, with
  a NUL after each commit, the last one included. `release prepare` splits the output at the NULs
  and skips empty pieces, so it reads a separator or a terminator alike.
- **`git tag --list <pattern>`:** lists the tags that match the shell wildcard pattern, matched
  with `fnmatch(3)`. **`--merged [<commit>]`:** lists only the tags whose commits `<commit>`,
  `HEAD` by default, reaches. Without `--sort`, the order is `tag.sort` or lexicographic, so
  `release prepare` compares the versions itself.

## Hashing

### FNV: RFC 9923

Read on 2026-12-04 from https://www.rfc-editor.org/rfc/rfc9923.txt and its Datatracker page,
https://datatracker.ietf.org/doc/draft-eastlake-fnv/: RFC 9923, "The FNV Non-Cryptographic Hash
Algorithm", February 2026, Informational, from the Independent Submission stream; it was
`draft-eastlake-fnv` up to revision 35. `fnv1a` in `src/install/hash.rs` (M2.5) implements it, and
the record of installed entries (M2.7) stores its values. Status: Verified.

- **Algorithm (Section 2):** start from the offset basis; for each byte, XOR it into the hash,
  then multiply by the FNV prime, modulo 2^64. That order is FNV-1a; FNV-1 multiplies first.
- **64-bit FNV prime (Table 1):** 2^40 + 2^8 + `0xB3`, which is `0x00000100000001B3`.
- **64-bit offset basis (Table 2):** `0xCBF29CE484222325`.
- **Test values (Section 8.3, `FNV64svalues`):** each string without a terminating zero byte:
  `""` gives `0xcbf29ce484222325`, `"a"` gives `0xaf63dc4c8601ec8c`, and `"foobar"` gives
  `0x85944171f73967e8`. `FNV64bvalues` hashes the same strings with their zero byte:
  `0xaf63bd4c8601b7df`, `0x089be207b544f1e4`, and `0x34531ca7168b8f38`. The tests in `hash.rs`
  check all six.
- **Security (Section 6):** "No assertion of suitability for cryptographic applications is made
  for the FNV hash algorithms", so Agenticforge uses it only to notice edits.

## Coverage

### LLVM-COV: instrumentation-based coverage

Read on 2026-12-05 from the rustc book's "Instrumentation-based Code Coverage" and the unstable
book's `coverage-options` page, on the beta channel, neither of which names a Rust version; and
from LLVM's command guides for `llvm-cov` and `llvm-profdata`, which name no version for the page
(the site's release notes link reads 24.0.0git). Checked against `nightly-2026-12-04` (rustc
1.102.0-nightly `5989b83b1`, LLVM 23.1.7) and Rust 1.100.0 (LLVM 23.1.5). Status: Partial: the
facts marked "Observed" come from runs, not from a document. `cargo xtask coverage` (M1.10;
[ADR-0017](adr/0017-coverage-on-a-pinned-nightly.md)) relies on it. The `llvm-cov` guide was read
again on 2026-12-10, for `-path-equivalence` ([ADR-0019](adr/0019-coverage-counts-the-modules.md),
coverage counts the modules); its site's release notes link still reads 24.0.0git.

- **Instrumentation:** `-C instrument-coverage` is a stable flag, with the values `yes` (the
  default), `no`, and `all`, an alias of `yes` that the book doesn't recommend. It "also
  automatically enables `-C symbol-mangling-version=v0`".
- **Branches:** `-Z coverage-options=<options>` is unstable. Its levels are `block`, the default;
  `branch`, which "In addition to block coverage, also enables branch coverage instrumentation";
  and `condition`. Rust 1.100.0 refuses it: "the option `Z` is only accepted on the nightly
  compiler". Observed: a guard in `matches!(…, P if …)` and a `let … else` each count as a branch,
  and `assert_eq!` adds none.
- **Doctests:** the rustc book gives `rustdoc` `-C instrument-coverage -Z unstable-options
  --persist-doctests <dir>`, and says the last two flags are "required, to save the test binaries
  (with their coverage maps) for `llvm-cov`". Observed with edition 2024: `rustdoc` kept the
  merged doctests in `<dir>/merged_doctest_2024_0/`, whose program is `rust_out`, beside their
  generated source and an rlib.
- **Profiles:** each instrumented program writes a raw profile to the path in
  `LLVM_PROFILE_FILE`, by default `default_%m_%p.profraw`, where `%p` is the process ID and `%m`
  the binary's signature. A missing folder in the path is created.
- **`llvm-tools`:** the book says that processing the raw profiles "may require exactly the LLVM
  version used by the compiler", so the tools must come from the compiler's own toolchain. It
  calls the component `llvm-tools-preview`, which rustup now names `llvm-tools` (RUSTUP).
  Observed: the programs are in `<sysroot>/lib/rustlib/<host>/bin/`, among them `llvm-profdata`
  and `llvm-cov`.
- **`llvm-profdata merge`:** `--sparse` leaves out records with no counts, `-o` names the output,
  and with the default `--failure-mode=any` the merge fails if any profile is invalid.
- **`llvm-cov export`:** `llvm-cov export [options] -instr-profile PROFILE [BIN] [-object BIN]...
  [-sources] [SOURCE]...`, where the positional arguments after the first are source files.
  `-format=text` is JSON, and `-summary-only` exports "only summary information for each file".
  The page doesn't describe the JSON. Observed with LLVM 23.1.7: `type` is
  `llvm.coverage.json.export` and `version` is `3.1.0`; `data` holds one entry, with `files`, each
  with an absolute `filename` and a `summary`, and `totals`. Each summary has `lines`,
  `functions`, `instantiations`, `regions`, `branches`, and `mcdc`, each with `count`, `covered`,
  and `percent`. Observed: a folder given as a source limits the export to the files under it; the
  page doesn't say a source can be a folder.
- **`-path-equivalence=<from>,<to>`:** the guide lists it under `show` only. It maps "the paths
  in the coverage data to local source file paths", can be given more than once, and the first
  mapping that applies wins. The guide doesn't say how it treats `..`. Observed with LLVM 23.1.7
  on 2026-12-10: `export` accepts it too. The compiler records a file that a `#[path]` attribute
  reaches through `..` with the `..` kept, such as `<root>/src/../catalog/a/mod.rs`, and a folder
  given as a source, `<root>/catalog`, matches no such file. With
  `-path-equivalence=<root>,<root>`, it matches, and the export still names the file with the
  `..`. With a second comma in the value, those files matched nothing again, and the rest still
  matched. When no source matches any file, `export` gives every file instead, the ones outside
  the sources included.
- **`llvm-cov show`:** `-format=html` with `-output-dir`, which it creates,
  `-show-branches=count`, and `-show-line-counts-or-regions`. Observed: it writes `index.html` at
  the top of the folder.
- **Generic code:** observed: `llvm-cov` counts a generic function's regions and branches in each
  instantiation, so an instantiation that no test runs lowers the totals even when another one
  runs every line.

## Archives

### CRC32: RFC 1952

Read on 2026-12-11 from https://www.rfc-editor.org/rfc/rfc1952.txt: RFC 1952, "GZIP file format
specification version 4.3", May 1996, Informational. ZIP's specification names no polynomial for
its CRC-32 (ZIP, below), so `crc32` in `xtask/src/release_build/zip.rs` (M5.2) follows the sample
code of RFC 1952, whose CRC-32 is the one ZIP stores. Status: Verified.

- **Section 2.3.1:** the CRC-32 "used in the ISO 3309 standard and in section 8.1.1.6.2 of ITU-T
  recommendation V.42", over the uncompressed data.
- **Section 8, the sample code, which the RFC says isn't part of the specification:** the table
  uses the polynomial `0xedb88320` and shifts right, the reflected form. The register starts at
  `0xffffffff` and is complemented at the end.
- **Check value:** the RFC gives none. The tests in `zip.rs` check `0xCBF43926` for the nine
  bytes `123456789`, the value that Python's `zlib.crc32` gave on 2026-12-11. An archive that
  `zip.rs` wrote passed `unzip -t` and Python's `zipfile` check of every CRC the same day.

### ZIP: `APPNOTE.TXT`

Read on 2026-12-11 from https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT: version
6.3.11, "Revised: Nov 06, 2026", marked "PRELIMINARY - replaces version 6.3.10". The text was read
word for word through section 4.6.9; the rest, Appendix D on the encoding of file names included,
only in a summary. `xtask/src/release_build/zip.rs` (M5.2) writes the Windows archives from it,
using only what version 1.0 of the format defines. Status: Partial.

- **Layout (4.3.6):** for each file, a local file header and the file's data; then a central
  directory header for each file, and the end of central directory record. Encryption headers,
  data descriptors, and the ZIP64 records are optional, and `zip.rs` writes none. Every field is
  little-endian (4.4.1.1).
- **Local file header (4.3.7):** the signature `0x04034b50`; then the version needed to extract
  (2 bytes), the general purpose flags (2), the compression method (2), the last modification
  time (2) and date (2), the CRC-32 (4), the compressed size (4), the uncompressed size (4), the
  file name's length (2), and the extra field's length (2); then the name and the extra field.
- **Central directory header (4.3.12):** the signature `0x02014b50` and the version made by (2);
  then the local header's fields from the version needed to extract to the extra field's length;
  then the file comment's length (2), the disk number start (2), the internal attributes (2), the
  external attributes (4), and the offset of the local header (4); then the name, the extra
  field, and the comment.
- **End of central directory record (4.3.16):** the signature `0x06054b50`, this disk's number
  (2), the number of the disk where the central directory starts (2), the entries on this disk
  (2) and in all (2), the central directory's size (4) and offset (4), and the comment's length
  (2) and text.
- **Versions (4.4.2, 4.4.3):** the upper byte of the version made by says whose file attributes
  the entry holds: 0 for MS-DOS and OS/2, 3 for UNIX. The lower byte is the specification's
  version times 10. A stored file needs version 1.0, the "Default value". `zip.rs` writes 10 in
  both, for MS-DOS.
- **Flags (4.4.4):** bit 3 moves the CRC-32 and the sizes to a data descriptor after the data,
  and bit 11 says that the name is UTF-8. `zip.rs` sets neither.
- **Method (4.4.5):** 0, "The file is stored (no compression)".
- **Time and date (4.4.6):** "standard MS-DOS format", with years counted from 1980 and a
  precision of two seconds. The text gives no time zone. `zip.rs` writes 1980-01-01 00:00 for
  every entry, the earliest date the format holds, so the same files always give the same bytes.
- **CRC-32 (4.4.7):** starts at `0xffffffff` and is complemented at the end; its "magic number"
  is `0xdebb20e3`. The section names no polynomial; CRC32 above has it.
- **Sizes and counts (4.4.8, 4.4.9, 4.4.21, 4.4.22):** sizes and offsets take 4 bytes and entry
  counts 2, so without ZIP64 an archive holds at most 65,535 files and less than 4 GiB. `zip.rs`
  refuses more.
- **External attributes (4.4.15):** they depend on the version made by; for MS-DOS, the low byte
  is the MS-DOS attribute byte. `zip.rs` writes 0.
- **File names (4.4.17.1):** a name "MUST NOT contain a drive or device letter, or a leading
  slash", and "All slashes MUST be forward slashes". With bit 11 unset, a name "SHOULD conform to
  the original ZIP character encoding", the IBM PC character set; that comes from the summary of
  Appendix D and is UNVERIFIED word for word. `zip.rs` takes only printable ASCII, which the IBM
  PC character set shares, and refuses `\` and `:`.

### TAR: GNU tar and bsdtar

Read on 2026-12-11 from the GNU tar manual's index, "Option Summary", and "gzip" pages; FreeBSD's
`bsdtar(1)` page, headed "FreeBSD 15.1-RELEASE and Ports.quarterly"; and the READMEs of the
`ubuntu-24.04` and `macos-15` runner images. `cargo xtask release build` (M5.2) runs
`tar -czf <archive> -C <folder> <name>` for every target but Windows. Status: Partial.

- **GNU tar, from the manual for version 1.35.90 (11 June 2026):** `-z` reads or writes
  "archives through gzip", and tar "searches the compressor binary in the current path and
  invokes it", so it needs a `gzip` program. `-f <archive>` names the archive. `-C <dir>` changes
  the folder "before performing file archival", and "is position-sensitive", so it comes before
  the names it applies to. The default format is `gnu`, from the manual's `--show-defaults`
  example. `--numeric-owner` stores numeric user and group IDs instead of names.
- **bsdtar:** `-c` creates an archive, `-f` names it, and in `c` mode `-C` "changes the directory
  before adding the following files". The default format is restricted pax. That `-z` compresses
  inside bsdtar, with no `gzip` program, comes from a summary of the page's last part: UNVERIFIED.
  The page wasn't matched to the macOS runner's bsdtar 3.5.3.
- **Runner images:** the `ubuntu-24.04` README (image 20261129.29.1) lists the apt package `tar`
  1.35+dfsg-3ubuntu0.4, GNU tar going by its name, and no `gzip`, which is UNVERIFIED there. The
  README read as the `macos-15` one, `macos-15-Readme.md` (image 20260824.0482.1), gives `tar` as
  "bsdtar 3.5.3" and GNU tar as `gtar`. On 2026-12-11, M5.3 found that this README is the
  `macos-15-intel` image's, and that the `macos-15` image's, `macos-15-arm64-Readme.md` (image
  20261130.0572.1), gives the same two (RUNNERS). M5.3 runs the command on all three images.
- **Observed on 2026-12-11,** with GNU tar 1.35 and gzip 1.12 on Linux: the archive that
  `release build` wrote lists one folder and its five files, keeps the binary's mode, and records
  the owner and group by the local user's names.
- **Extraction, read on 2026-12-11** from the GNU tar manual's "Operation Summary" and "Option
  Summary" pages and from the same `bsdtar(1)` page. The release dry run (M5.3) runs
  `tar -xzf <archive> -C <folder>` on Linux and macOS, to measure the binary in the latest
  release's archive. GNU tar's `-x`, or `--extract`, "Extracts members from the archive into the
  file system"; `-C` changes the folder "before performing file archival or extraction"; and
  `-z` reads or writes "archives through gzip". bsdtar's `-x` extracts "to disk from the
  archive", and in `x` mode `-C` changes directories "after opening the archive but before
  extracting entries from the archive". bsdtar's `-z` is "(c mode only)": in extract mode "this
  option is ignored", because bsdtar "recognizes gzip compression automatically when reading
  archives". On Linux, with GNU tar 1.35, the dry run's script unpacked the archive that
  `release build` wrote into one folder with its five files (2026-12-11).
- **Observed on GitHub on 2026-12-11,** in the release dry run (M5.3, run 48893375873):
  `tar -czf` wrote each target's `.tar.gz` on the `ubuntu-24.04`, `ubuntu-24.04-arm`,
  `macos-15-intel`, and `macos-15` runners. So GNU tar found a `gzip` program on both Ubuntu
  images, and bsdtar's `-z` worked on both macOS images, though the READMEs and the `bsdtar(1)`
  page still don't say so. No release existed, so no job ran `tar -xzf`.

### PWSH-ARCHIVE: PowerShell's `Expand-Archive`

Read on 2026-12-11 from the `Expand-Archive` reference page for PowerShell 7.6, in the
`Microsoft.PowerShell.Archive` module. The `windows-2025` and `windows-11-arm` image READMEs list
PowerShell 7.6.10 (RUNNERS). The release dry run (M5.3) runs
`Expand-Archive -LiteralPath <archive> -DestinationPath <folder>` on Windows, to measure the binary
in the latest release's `.zip`. Status: Verified for the facts below.

- `Expand-Archive` "extracts files from a specified zipped archive file to a specified
  destination folder", and "only works with zip archives". It uses .NET's
  `System.IO.Compression.ZipArchive` API, which "limits the maximum file size to 2GB" and "works
  with files that conform to the official ZIP file format specification by PKWARE Inc."
- `-LiteralPath` takes the archive's path as written, where `-Path` would read wildcard
  characters in it. `-DestinationPath` names the folder, which "is created if it doesn't exist";
  without it, the cmdlet creates a folder named after the archive in the current location.
- Not checked: that it reads the stored `.zip` that `release build` writes (ZIP). The first dry
  run after a release that has Windows archives checks it.

## Credentials

### CREDENTIALS: the forms that `secret-scan` finds

Read on 2026-12-27 from each owner's own docs or source, as linked below. Status: Partial; the gaps
are marked. `catalog/agents/security-reviewer/credentials.rs` (M4.8) relies on it, and `scan.rs`
beside it relies on the last point.

An owner can change a form at any time, so a search by form can miss a credential. Where an owner
states how many characters follow a prefix, the tool asks for that many. Where none is stated, the
tool asks for 24 or more, which is its own choice, and a shorter credential of that kind is missed.

- **GitHub:** [the
  docs](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/about-authentication-to-github)
  (`github/docs` at `62dbf412a8af`, 2026-12-03) name six prefixes: `ghp_` for a personal access
  token (classic), `github_pat_` for a fine-grained one, `gho_` for an OAuth access token, `ghu_`
  and `ghs_` for a GitHub App's user and installation access tokens, and `ghr_` for its refresh
  token. [GitHub's
  blog](https://github.blog/engineering/platform-security/behind-githubs-new-authentication-token-formats/)
  (2021-04-05) gives 36 characters after the prefix: 30 random ones, and a checksum of six. For the
  installation token, a [changelog
  entry](https://github.blog/changelog/2026-05-15-github-app-installation-tokens-per-request-override-header)
  (2026-05-15) recommends `ghs_[A-Za-z0-9\.\-_]{36,}`, because a new one is a JSON Web Token of
  about 520 characters. The tool applies that pattern to all six. How many characters follow
  `github_pat_` is UNVERIFIED.
- **npm:** `npm_`, in the format of GitHub's tokens with the same checksum ([changelog
  entry](https://github.blog/changelog/2021-09-23-npm-has-a-new-access-token-format/), 2021-09-23).
  It states no length, so the tool asks for GitHub's 36.
- **GitLab:** [the token overview](https://docs.gitlab.com/security/tokens/) (`gitlab-org/gitlab` at
  `0e8de91664bb`, 2026-12-21) lists 15 of the 20 prefixes that the tool knows, such as `glpat-` for
  a personal, project, or group access token. [GitLab's own detection
  rules](https://gitlab.com/gitlab-org/security-products/secret-detection/secret-detection-rules/-/blob/main/rules/mit/gitlab/gitlab.toml)
  (at `9faf33737fa1`, 2026-12-21) add `glrct-`, `glsat-`, `gliamat-`, `gliamrt-`, and `gliamac-`,
  and give each kind at least 20 characters of `[0-9a-zA-Z_-]`. Only the prefix of a personal access
  token can be configured, and the tool doesn't find one with another prefix.
- **crates.io:** `cio`, then exactly 32 letters and digits
  ([`token.rs`](https://github.com/rust-lang/crates.io/blob/7ce5735772c1/crates/crates_io_database/src/utils/token.rs)
  in `rust-lang/crates.io`, 2026-12-27).
- **PyPI:** `pypi-`, then a token in base64url whose start names the site: `AgEIcHlwaS5vcmc` for
  pypi.org and `AgENdGVzdC5weXBpLm9yZw` for test.pypi.org. PyPI's own rule for scanners asks for 150
  to 157 characters after its `pypi-AgEIcHlwaS5vcmcCJ`
  ([`pypi_token.yar`](https://github.com/pypi/warehouse/blob/7dc151045aed/warehouse/utils/scanner_rules/pypi_token.yar)
  in `pypi/warehouse`, 2026-12-23).
- **AWS:** an access key ID starts with `AKIA`, or `ASIA` for a temporary one ([IAM
  identifiers](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_identifiers.html)). AWS's
  [Security
  Blog](https://aws.amazon.com/blogs/security/a-safer-way-to-distribute-aws-credentials-to-ec2/)
  finds one as 20 characters of `[A-Z0-9]`, and a secret access key as 40 of `[A-Za-z0-9/+=]`, but
  adds "we reserve the right to change the format". IAM's API reference allows an ID of 16 to 128
  characters, and states no length for a secret key. Because 40 characters alone could be anything,
  the tool also wants the secret key's name before them, as the AWS CLI's `aws_secret_access_key`
  spells it. AWS's example keys end in `EXAMPLE` or `EXAMPLEKEY`.
- **Anthropic:** `sk-ant-api03-` for an API key, `sk-ant-admin01-` for an Admin API key made in the
  Console, and `sk-ant-api01-` for a Compliance Access Key or an Enterprise Admin API key
  ([Compliance API access](https://platform.claude.com/docs/en/manage-claude/compliance-api-access)
  and [Admin API keys](https://platform.claude.com/docs/en/manage-claude/admin-api-keys)). They
  state no length. Which prefix an OAuth token of Claude Code has is UNVERIFIED; the tool also finds
  any other key that starts with `sk-ant-`.
- **OpenAI:** `sk-proj-`, `sk-svcacct-`, or `sk-admin-`, then 32 or more characters of
  `[A-Za-z0-9_-]`; or `sk-` alone, then 32 or more letters and digits
  ([`credential_redaction.go`](https://github.com/openai/openai-cli/blob/83ebbdd0d7af/internal/request/credential_redaction.go)
  in `openai/openai-cli`, 2026-12-22). Other services have keys of the last form too, and the tool
  can't tell them apart.
- **Stripe:** `sk_live_` and `rk_live_` for a secret key, which "Must be kept confidential", and
  `sk_org_live_` for an organization's ([API keys](https://docs.stripe.com/keys)). A publishable
  key, `pk_`, is "Safe to expose publicly", so the tool leaves it out, and it leaves out the keys
  for test data, `sk_test_`, `rk_test_`, and `sk_org_test_`. A webhook's signing secret is `whsec_`,
  then `[a-zA-Z0-9+/]`
  ([`scrub.go`](https://github.com/stripe/stripe-cli/blob/9d968107d507/pkg/reporting/scrub.go) in
  `stripe/stripe-cli`, 2026-12-23). Neither states a length.
- **Slack:** `xoxb-`, `xoxp-`, `xapp-`, and `xwfp-` tokens ([token
  types](https://docs.slack.dev/authentication/tokens)), and `xoxe.xoxb-`, `xoxe.xoxp-`,
  `xoxe.xapp-`, and `xoxe-` with token rotation ([token
  rotation](https://docs.slack.dev/authentication/using-token-rotation)). A `-` separates the
  sections of a token, and the last one is the secret: 32 characters in a user token, or six or 10
  in one made before August 2016. A webhook's address, `https://hooks.slack.com/services/` and three
  more parts, "contains a secret" ([incoming
  webhooks](https://docs.slack.dev/messaging/sending-messages-using-incoming-webhooks)).
- **Private keys in text form:** a first line `-----BEGIN <label>-----`, lines of base64, and a last
  line `-----END <label>-----`. [RFC 7468](https://www.rfc-editor.org/rfc/rfc7468) has the labels
  `PRIVATE KEY` and `ENCRYPTED PRIVATE KEY`, and lines of 64 characters except the last; [RFC
  5915](https://www.rfc-editor.org/rfc/rfc5915) has `EC PRIVATE KEY`; and [RFC
  9580](https://www.rfc-editor.org/rfc/rfc9580) has `PGP PRIVATE KEY BLOCK`, with headers before the
  base64 and lines of at most 76 characters. OpenSSL's
  [`pem.h`](https://github.com/openssl/openssl/blob/7c7d4fdd966d/include/openssl/pem.h) (2026-12-23)
  adds `RSA`, `DSA`, and `SM2 PRIVATE KEY`, and OpenSSH's
  [`sshkey.c`](https://github.com/openssh/openssh-portable/blob/8f9ef8f62ef2/sshkey.c) has
  `OPENSSH PRIVATE KEY`.
- **Text files:** Git takes a file for binary when its first 8,000 bytes have a zero byte
  (`FIRST_FEW_BYTES` in
  [`xdiff-interface.c`](https://github.com/git/git/blob/master/xdiff-interface.c)). Windows
  PowerShell 5.1's `Out-File`, `>`, and `>>` write UTF-16 in little-endian order with a byte order
  mark
  ([about_Character_Encoding](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_character_encoding?view=powershell-5.1)),
  which has zero bytes, so the tool reads the mark first.

## Registries, runners, and channels

Each entry says whether it was verified for Agenticforge or carried over.

### CRATES-OWNERS

Verified on 2026-12-03 by calling `GET https://crates.io/api/v1/crates/<name>/owners`, which
returned a `users` list with each owner's `login`, for `lunaferra-json`, `lunaferra-toml`,
`cargobay-codec`, `cargobay-markdown`, `cargobay-regex`, and `cargobay-rpc`: each listed only
`jabbott-iii`.

Checked again on 2026-12-04 for task M1.9, for `lunaferra-json`, `lunaferra-toml`, and
`cargobay-codec`. `GET https://crates.io/api/v1/crates/<name>/owners` listed one owner for each,
the user `jabbott-iii` (`"kind": "user"`), and
`GET https://crates.io/api/v1/crates/<name>/owner_team` returned an empty `teams` list.
`GET https://crates.io/api/v1/crates/<name>` gave, for each crate's one version, 0.1.0, its
`license`, its `rust_version` (`null` for `cargobay-codec`), and `published_by` `jabbott-iii`,
and `GET https://crates.io/api/v1/crates/<name>/0.1.0/dependencies` listed no normal or build
dependency for any of them.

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

Read again on 2026-12-11 for `cargo xtask release build` (M5.2), which reads from it the packages
that the binary compiles in, and checked against the output of Cargo 1.100.0:

- `--filter-platform <tuple>` "filters the resolve output to only include dependencies for the
  given target tuple". It doesn't filter `packages`, which still lists every package, so
  `release build` walks `resolve`.
- Each `resolve.nodes[]` entry has its package's `id` and `deps[]`, whose entries each have
  `pkg`, a package id, and `dep_kinds[]` ("Added in Cargo 1.40"). A `dep_kinds[]` entry's `kind`
  is `"dev"`, `"build"`, or `null` for a normal dependency, and its `target` is a platform, or
  `null`.
- A package's `license` is "The license value from the manifest, or null", and its
  `manifest_path` the "Absolute path to this package's manifest".
- Cargo 1.100.0, with `--filter-platform x86_64-unknown-linux-musl`, gave `agenticforge` one
  dependency, `cargobay-codec` 0.1.0, with the `dep_kinds` `[{"kind": null, "target": null}]`,
  the license `Apache-2.0`, and its manifest in the unpacked source under Cargo's
  `registry/src/` folder.

### CARGO-TEST: `cargo test`, its JSON messages, and the flag variables

Read on 2026-12-05 from the Cargo Book's "External tools", "Environment variables",
"Configuration" (`build.rustflags`), and `cargo test` pages, which name no Cargo version, and
checked against Cargo 1.100.0 and the Cargo of `nightly-2026-12-04`. Status: Verified.
`cargo xtask coverage` (M1.10) relies on it.

- **Messages:** with `--message-format=json`, Cargo prints one JSON object on each line of
  standard output. "For every compilation step, a "compiler-artifact" message is emitted", whose
  `executable` is "A string of the path to the executable that was created, or null if this step
  did not generate an executable". A `build-finished` message, with `success`, ends the build.
  `--message-format=json-render-diagnostics` has Cargo render rustc's diagnostics itself instead
  of putting them in the messages.
- **`cargo test`:** `--no-run` compiles the tests without running them, `--no-fail-fast` runs
  every test program even after one fails, and `--target-dir` is the folder "for all generated
  artifacts and intermediate files". Observed with Cargo 1.100.0 and 1.102.0-nightly: Cargo
  builds a test program at `<target-dir>/[<target>/]debug/build/<package>/<hash>/out/<name>-<hash>`,
  not in `deps/`, so a tool takes the path from the `executable` field.
- **Flags:** `CARGO_ENCODED_RUSTFLAGS` and `CARGO_ENCODED_RUSTDOCFLAGS` hold flags separated by
  `0x1f`, the ASCII unit separator, so a flag can hold a space. The first of these that is set
  wins: `CARGO_ENCODED_RUSTFLAGS`, `RUSTFLAGS`, the `target.<tuple>.rustflags` and
  `target.<cfg>.rustflags` settings, and `build.rustflags`; the same holds for the `rustdoc`
  flags. `RUSTFLAGS` is "split by whitespace".
- **Programs:** `RUSTC` and `RUSTDOC` name a compiler and a `rustdoc` that Cargo runs instead of
  `rustc` and `rustdoc`.
- **Host programs:** "Without `--target`, the flags will be passed to all compiler invocations
  (including build scripts and proc macros)"; with `--target`, "Things being built for the host,
  such as build scripts or proc macros, will not receive the args."

### CARGO-PROFILES: profiles and `cargo build`

Read on 2026-12-11 from the Cargo Book's "Profiles" page and its `cargo build` page, which name no
Cargo version, and checked against Cargo 1.100.0, which built the `dist` profile.
`[profile.dist]` in the root `Cargo.toml` and `cargo xtask release build` (M5.2) rely on it.
Status: Verified.

- **The `release` defaults:** `opt-level = 3`, `debug = false`, `strip = "none"`,
  `debug-assertions = false`, `overflow-checks = false`, `lto = false`, `panic = 'unwind'`,
  `incremental = false`, `codegen-units = 16`, and `rpath = false`.
- **`lto`:** `true` or `"fat"` optimizes "across all crates within the dependency graph";
  `"thin"` is similar and takes much less time; `false`, the default, is thin LTO within the
  local crate only, and "No LTO is performed if codegen units is 1 or opt-level is 0"; `"off"`
  turns it off.
- **`codegen-units`:** an integer greater than 0. More units build in parallel, "but may produce
  slower code".
- **`strip`:** `"none"`, the default, `"debuginfo"`, or `"symbols"`; `true` is `"symbols"`, and
  `false` is `"none"`.
- **`panic`:** `"unwind"`, the `release` default, unwinds the stack; `"abort"` ends the process.
  Tests, benchmarks, build scripts, and procedural macros ignore it.
- **Custom profiles:** a custom profile names the profile it `inherits` its other settings from.
  `cargo build --profile <name>` uses it, and its output goes in "a directory of the same name as
  the profile". Only the profiles in the workspace root's `Cargo.toml` count.
- **`cargo build`:** `--target <tuple>` builds for that target and puts the artifacts in "a
  separate directory", whose layout is on the "Build cache" page, which wasn't read. Cargo 1.100.0
  wrote `target/x86_64-unknown-linux-musl/dist/agenticforge` for `--target
  x86_64-unknown-linux-musl --profile dist`. `--message-format` takes `json-render-diagnostics`,
  among other values. The messages are in CARGO-TEST, and `release build` takes the binary's path
  from the `executable` of its `compiler-artifact` message.

### CARGO-UPDATE: `cargo update --workspace`, and `Cargo.lock`

Read on 2026-12-11 from the Cargo Book's `cargo update` page and its page "Cargo.toml vs
Cargo.lock", which name no Cargo version, and checked against Cargo 1.100.0.
`cargo xtask release prepare` (M5.6) relies on it. Status: Verified.

- **`--workspace`:** updates only the packages of the workspace; any other package is updated
  only when the lock file doesn't have it yet. The page says the option is useful for updating
  `Cargo.lock` after a version number in `Cargo.toml` changed.
- **`--offline`:** keeps Cargo off the network for any reason, and limits it to the crates
  already downloaded.
- **`Cargo.lock`:** Cargo maintains it, and the page says it shouldn't be edited by hand. So
  `release prepare` writes the version only in `Cargo.toml`, and has `cargo update` bring the
  lock file along.
- **What Cargo 1.100.0 did:** in a scratch clone of this repository, after the version in
  `Cargo.toml` went from 0.1.0 to 0.1.1, `cargo update --workspace --offline` changed only the `version` line of the
  `agenticforge` package in `Cargo.lock`, and `cargo metadata --locked` passed afterward
  (2026-12-11).

### CARGO-PUBLISH: `cargo package`, `cargo publish`, crates.io's metadata, and its limits

Read on 2026-12-13 from the Cargo Book's `cargo package` and `cargo publish` pages, "The Manifest
Format", and "Publishing on crates.io", which name no Cargo version, and checked against Cargo
1.100.0; and from crates.io's source on `main`: `src/config/publish_limits.rs` at commit
`eff589c465eb` (2026-09-14), `src/controllers/krate/publish.rs` at `931c6ba1722c` (2026-12-11),
and its list of categories, `src/boot/categories.toml`, at `40e2ea5f55ed` (2026-05-18). The
metadata in the root `Cargo.toml` and the `package` and `publish (crates.io)` jobs in `release.yml`
(M5.5) rely on it. Status: Verified, except crates.io's limits in production, which are Partial.

- **`cargo package`:** creates "a distributable, compressed .crate file with the source code of
  the package", stored "in the target/package directory". It rewrites and normalizes
  `Cargo.toml`, always includes `Cargo.lock`, adds `.cargo_vcs_info.json` with the commit "if
  available", includes files by the manifest's `include` and `exclude`, and then extracts and
  builds the file, unless `--no-verify` is given. `--list` prints the files "without making one".
- **`cargo publish`:** creates the `.crate` file as `cargo package` does and uploads it; "The
  server will perform additional checks on the crate". It needs a token from `cargo login` or
  the registry's token variables. `--dry-run` performs "all checks without uploading". With no
  package named, "a non-virtual workspace will include only the root crate itself".
- **What Cargo 1.100.0 did** (2026-12-13): the list also names `Cargo.toml.orig`; `cargo package`
  wrote `target/package/agenticforge-<version>.crate`, while `cargo publish --dry-run` left its
  file in `target/package/tmp-crate/`, which no page mentions; both refused uncommitted changes to
  a packaged file unless given `--allow-dirty`; and each test target whose file `include` leaves
  out got a warning, `ignoring test … not included in the published package`, and no error.
- **The metadata:** crates.io requires `description`, which is plain text, not Markdown, and its
  source refuses one over 1,000 characters. `keywords` holds at most five, each ASCII, at most 20
  characters, starting with a letter or digit, and holding only letters, digits, `_`, `-`, and
  `+`. `categories` holds at most five, each matching a slug from
  https://crates.io/category_slugs exactly; the list includes `command-line-utilities` and
  `development-tools`. `readme` is a file in the package root, which crates.io renders as
  Markdown, and `repository` is the source repository's URL.
- **The limits:** the Cargo Book says "crates.io currently has a 10MB size limit on the .crate
  file". crates.io's defaults in `publish_limits.rs` are 10 MiB (`10 * 1024 * 1024`, 10,485,760
  bytes) for the uploaded file, 512 MiB once decompressed, 30,000 entries, 1 MiB each for
  `Cargo.toml` and `.cargo_vcs_info.json`, 500 dependencies, and 300 features. An existing crate
  can have a larger upload limit of its own (`max_upload_size` in `publish.rs`). UNVERIFIED:
  that crates.io's servers run with these defaults, which are code, not documentation; only the
  number of entries is read from the environment there.

### CRATES-TP: crates.io trusted publishing

Read on 2026-12-13 from the source of crates.io's page, because the page renders only in a
browser: `svelte/src/routes/docs/trusted-publishing/+page.svelte` in `rust-lang/crates.io`, at
commit `b92b83f173d5` (2026-10-02); and from `rust-lang/crates-io-auth-action` v1.0.6, its latest
release (2026-10-21), at commit `3268eb413133e2960fa4ae0e963ca76380c54cd9`: its `action.yml` and
README. The `publish (crates.io)` job in `release.yml` (M5.5) relies on it. Status: Verified, but
for the first exchange on GitHub, below.

- **The first publish:** a prerequisite is that "Your crate must already be published to
  crates.io (initial publish requires an API token)", by an owner of the crate. So a crate's
  first version can't come through trusted publishing.
- **The trusted publisher:** added under the crate's **Settings**, **Trusted Publishing**, with
  **Add** and GitHub, from the repository owner, the repository name, the workflow's file name,
  such as `release.yml`, and an optional environment.
- **The workflow:** the page's example job has `permissions` with only `id-token: write`,
  "Required for OIDC token exchange", checks out the repository, runs
  `rust-lang/crates-io-auth-action@v1` with `id: auth`, and then runs `cargo publish` with
  `CARGO_REGISTRY_TOKEN` set to `${{ steps.auth.outputs.token }}`. Its `environment: release` is
  marked "Optional: for enhanced security".
- **The token:** "Tokens automatically expire after 30 minutes". The action's one output,
  `token`, is "The temporary access token", and its README says the action's `post` step
  "automatically revokes the token when the job completes". The action runs on `node24`, and its
  one input, `url`, defaults to `https://crates.io`.
- **API tokens:** "Both methods can be used simultaneously during transition". The page names no
  setting that turns API tokens off.
- **UNVERIFIED** until the first release after the first publish: that the exchange works for a
  job with `contents: read` beside `id-token: write`, and no environment.

### RUNNERS: GitHub-hosted runners

Read on 2026-12-04 from the runners reference, which shows no version or date, and from the
README of each image in `actions/runner-images` that the reference links to. Read again on
2026-12-11 for the release dry run (M5.3), from the same reference, the README of
`actions/runner-images` at commit `c0ba054` (2026-12-11), and the README of each of the six
release runners' images. Status: Partial: the fact about Docker's default driver is carried over
from 2026-11-17 and wasn't checked again. `ci.yml` (M1.7) and `release.yml` (M5.3) rely on it.

- **Labels for public repositories,** from the reference on 2026-12-11: Linux x64
  `ubuntu-24.04`, listed with `ubuntu-latest`, `ubuntu-22.04`, and `ubuntu-26.04`; Linux arm64
  `ubuntu-24.04-arm`, `ubuntu-22.04-arm`, and `ubuntu-26.04-arm`; Windows x64 `windows-2025`
  (also `windows-latest` and `windows-2025-vs2026`) and `windows-2022`; Windows arm64
  `windows-11-arm` (also `windows-11-vs2026-arm`); macOS Intel `macos-15-intel` and
  `macos-26-intel`; macOS arm64 (M1) `macos-15`, `macos-26`, `xcode-27`, and `macos-latest`. The
  standard runners are "free and unlimited on public repositories". The `actions/runner-images`
  README maps `ubuntu-latest` to Ubuntu 26.04 and `macos-latest` to macOS 26 arm64; the
  workflows name versions, so neither alias matters here.
- **The six release runners' images,** from their READMEs on 2026-12-11. Each lists Rustup, Git,
  the GitHub CLI, and Bash:

  | Label | README | Image | Rustup, Rust | Git, GitHub CLI | Other tools the dry run uses |
  | --- | --- | --- | --- | --- | --- |
  | `ubuntu-24.04` | `Ubuntu2404-Readme.md` | 20261129.29.1 | 1.29.3, 1.100.1 | 2.56.1, 2.106.0 | apt `tar` 1.35+dfsg-3ubuntu0.4; no `gzip` listed |
  | `ubuntu-24.04-arm` | `Ubuntu2404-Arm64-Readme.md` | 20261129.199.1 | 1.29.3, 1.100.1 | 2.56.1, 2.106.0 | the same `tar`; no `gzip` listed |
  | `macos-15-intel` | `macos-15-Readme.md` | 20260824.0482.1 | 1.29.0, 1.98.0 | 2.55.0, 2.98.0 | bsdtar 3.5.3 as `tar` |
  | `macos-15` | `macos-15-arm64-Readme.md` | 20261130.0572.1 | 1.29.3, 1.100.1 | 2.56.1, 2.106.0 | bsdtar 3.5.3 as `tar`, GNU tar 1.35 as `gtar` |
  | `windows-2025` | `Windows2025-VS2026-Readme.md` | 20261129.326.1 | 1.29.3, 1.100.1 | 2.56.1.windows.1, 2.106.0 | Bash 5.3.15; PowerShell 7.6.10; Visual Studio Enterprise 2026 18.12 with the `VC.Tools.x86.x64` and `VC.Tools.ARM64` components |
  | `windows-11-arm` | `Windows11-VS2026-Arm64-Readme.md` | 20261127.230.1 | 1.29.3, 1.100.1 | 2.56.1.windows.1, 2.106.0 | Bash 5.3.15; PowerShell 7.6.10; Visual Studio Enterprise 2026 18.12 with the same components |

  The `macos-15-intel` image's README is from August 2026, older than the others; the release
  dry run on 2026-12-11 (M5.3) got a newer image, 20261207.0896.2, and the roadmap's notes on
  M5.3 list the image each label ran. Every job
  installs the Rust that `rust-toolchain.toml` pins with the image's Rustup, so the image's own
  Rust doesn't matter.
- **Default shell of a `run` step:** `bash -e {0}` on Linux and macOS when no `shell` is given,
  and `pwsh` on Windows (GHA-USES).
- **Other tools:** the `ubuntu-24.04` image lists Docker Client and Server 28.0.4 and
  Docker-Buildx 0.39.1. Neither the `windows-2025` nor the `windows-11-arm` image README lists
  winget. Carried over from 2026-11-17: Buildx's default `docker` driver can't build
  multi-platform images or attestations (UNVERIFIED on 2026-12-04).

### RUSTUP: the toolchain file and `rustup toolchain install`

Read on 2026-12-04 from the Overrides chapter of the rustup book, at the commit in the register,
from the help of rustup 1.29.3, the version on the runner images, and from rustup's
`CHANGELOG.md`. Status: Verified. `ci.yml` and `codeql.yml` (M1.7) rely on it.

- rustup picks the toolchain from, in order: a `+<toolchain>` shorthand as the first argument of
  `cargo` or `rustc` (as in `cargo +beta test`), the `RUSTUP_TOOLCHAIN` variable, a directory
  override, the `rust-toolchain.toml` file, and the default toolchain.
- `rust-toolchain.toml` has a mandatory `[toolchain]` table, with `channel` or `path`, and
  `components`, `targets`, and `profile`. `channel` takes `<major.minor>` or `<major.minor.patch>`, among other
  forms. The listed components are "additive with the current profile", and `profile` is
  `minimal`, `default`, or `complete`.
- `rustup toolchain install [TOOLCHAIN]...` installs "the given toolchains, or by default the
  active toolchain", with `--profile <minimal|default|complete>`.
- Since rustup 1.28.1, "Automatic install is enabled by default", so running `cargo` also installs
  a missing pinned toolchain; `RUSTUP_AUTO_INSTALL=0` turns that off.

Added on 2026-12-05 for `cargo xtask coverage` (M1.10), from the Toolchains and Components
chapters, which show no version, and the help of rustup 1.29.3:

- A toolchain is named `<channel>[-<date>][-<host>]`, with the date as `YYYY-MM-DD`, as in
  `nightly-2014-12-18`.
- `rustup run [--install] <TOOLCHAIN> <COMMAND>...` runs "a command with an environment configured
  for a given toolchain"; `--install` installs the toolchain if needed. The help says
  `cargo +nightly build` and `rustup run --install nightly cargo build` are equivalent. Observed
  with rustup 1.29.3: the command's environment has `RUSTUP_TOOLCHAIN` set to the toolchain, which
  wins over `rust-toolchain.toml` in the order above, so the `rustc` that a `cargo` run this way
  calls comes from the same toolchain.
- The component is named `llvm-tools`. The Components chapter says it "has not been stabilized
  and may change in the future and is provided as-is". The rustc book still calls it
  `llvm-tools-preview` (LLVM-COV); rustup 1.29.3 lists only `llvm-tools`.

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

### GHA-USES: workflow syntax

Read on 2026-12-04 from the workflow syntax reference, which shows no version or date, as the
Markdown that docs.github.com serves for the page, so every fact below was read verbatim. Status:
Verified. `cargo xtask deps` (M1.5) and `ci.yml` (M1.7) rely on it.

- Workflow files are in `.github/workflows` and "must have either a `.yml` or `.yaml` file
  extension".
- `on.push.branches` and `on.pull_request.branches` limit a workflow to pushes to, and pull
  requests that target, the branches named.
- `permissions` goes at the top level, for every job, or in a job. Each permission is `read`,
  `write`, or `none`; once any is given, "all of those that are not specified are set to
  `none`", and `permissions: {}` disables them all.
- `concurrency` takes a `group` built from the `github`, `inputs`, and `vars` contexts, and
  `cancel-in-progress: true` also cancels the run already going in that group. The page's own
  example falls back to `github.run_id`, "guaranteed to be both unique and defined for the run",
  for events that have no pull request.
- `jobs.<job_id>.timeout-minutes` defaults to 360. `jobs.<job_id>.strategy.fail-fast` defaults
  to `true`, which cancels the rest of a matrix when one of its jobs fails.
- A `run` step's default shell is `bash -e {0}` on Linux and macOS and `pwsh` on Windows. An
  explicit `shell: bash` runs `bash --noprofile --norc -eo pipefail {0}` instead.
- A step's `uses` takes `{owner}/{repo}@{ref}`, `{owner}/{repo}/{path}@{ref}`, `./path/to/dir`
  (an action in the same repository, resolved against the workspace), `$/path/to/action` (the
  same repository at the running commit; it "must not include an `@{ref}` suffix" and isn't
  available on GitHub Enterprise Server), and `docker://{image}:{tag}` or
  `docker://{host}/{image}:{tag}` for a container image. `{ref}` may be a branch, a tag, or a
  commit, and a commit is "the safest for stability and security".
- A job's `uses` calls a reusable workflow: `{owner}/{repo}/.github/workflows/{filename}@{ref}`,
  `./.github/workflows/{filename}`, or `$/.github/workflows/{filename}`, the recommended form for
  the same repository. A `./` or `$/` reference names a workflow "from the same commit as the
  caller workflow". The page lists the `./` form without `@{ref}` but forbids a suffix in words
  only for `$/`, so `deps` refuses a `./` reference with one.
- `actions/checkout` v7.0.1, the release that `ci.yml` pins, read again on 2026-12-06 from its
  `action.yml` for the "Doctrina copy" job (task M2.1): `repository` is the "Repository name with
  owner", defaulting to the workflow's own; `ref` is "The branch, tag or SHA to checkout";
  `path` is a "Relative path under $GITHUB_WORKSPACE to place the repository"; and
  `persist-credentials` says "Whether to configure the token or SSH key with the local git
  config", which `ci.yml` turns off in every job.
- `fetch-depth` in the same release, read on 2026-12-06 from its `action.yml` and
  `src/ref-helper.ts` for the `catalog` job (task M2.2): "Number of commits to fetch. 0 indicates
  all history for all branches and tags", with a default of 1. With 0, the action fetches the
  refspec `+refs/heads/*:refs/remotes/origin/*`, so `origin/main` exists for
  `cargo xtask catalog --check`.
- Read on 2026-12-09 for `doctrina-sync.yml` (task M3.4) from the workflow syntax reference,
  the workflow commands reference
  (https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands), and
  the variables reference
  (https://docs.github.com/en/actions/reference/workflows-and-actions/variables). Status:
  Partial.
  - `jobs.<job_id>.defaults.run` provides a default `shell` and `working-directory` "to all `run`
    steps in the job". `jobs.<job_id>.env` is "A `map` of variables that are available to all
    steps in the job".
  - With `concurrency`, a run queued while another of its group is in progress is `pending`, and
    "any existing `pending` job or workflow run in the same group is canceled and replaced".
    Only `cancel-in-progress: true` also cancels the run in progress.
  - A step sets an output with `echo "{name}={value}" >> "$GITHUB_OUTPUT"`, and "the step will
    need an `id`" for a later step to read it. `::warning::{message}` creates an annotation.
  - `GITHUB_REPOSITORY` is "The owner and repository name".
  - UNVERIFIED, because the fetch didn't reach the text: that a job whose `if` is false is
    skipped and that the `github` context is available in a job's `if`; that a later step's
    `if` and `env` can read `steps.<step_id>.outputs.<name>`; and that `RUNNER_TEMP` is a
    temporary folder emptied at the start and end of each job. The first run on GitHub checks
    them (M3.4). All but `RUNNER_TEMP` were read on 2026-12-13, below.
- Read on 2026-12-10 for `cargo xtask release plan` (task M5.1) from the variables reference,
  the events reference
  (https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows),
  and the contexts reference
  (https://docs.github.com/en/actions/reference/workflows-and-actions/contexts), none of which
  shows a version or date. Status: Verified for the facts below, each read verbatim; the fetch
  didn't reach the `push` section of the events reference, so nothing here comes from it.
  - `GITHUB_EVENT_NAME` is "The name of the event that triggered the workflow", and
    `github.event_name` is the same name in the `github` context. The events are named `push`
    and `pull_request`, as the events reference's headings and `on:` examples write them.
  - `GITHUB_REF` is the fully formed ref. "For workflows triggered by `push`, this is the branch or
    tag ref that was pushed"; "for branches the format is `refs/heads/<branch_name>`", and "For
    tags it is `refs/tags/<tag_name>`". For a `pull_request` that wasn't merged, it is
    `refs/pull/<pr_number>/merge`, which the events reference calls the "PR merge branch". A
    `pull_request` closed by a merge gets the branch it merged into, and `pull_request_target`
    the base branch.
  - `GITHUB_REF_TYPE` is "The type of ref that triggered the workflow run. Valid values are
    `branch` or `tag`." `release plan` doesn't read it: the ref's prefix says the same.
- Read on 2026-12-11 for `release.yml` (task M5.3) from the workflow syntax reference, the
  workflow commands reference, and the contexts reference, as the Markdown that docs.github.com
  serves, none of which shows a version or date. Status: Verified for the facts below, each read
  verbatim.
  - `shell: bash` runs `bash --noprofile --norc -eo pipefail {0}` on every platform, and "When
    specifying a bash shell on Windows, the bash shell included with Git for Windows is used."
  - `jobs.<job_id>.needs` names the jobs "that must complete successfully before this job will
    run". "If a job fails or is skipped, all jobs that need it are skipped" unless the job's
    `if` uses a status function such as `always()`.
  - `jobs.<job_id>.outputs` is "a `map` of outputs for a job", available to every job that
    needs it through the `needs` context. "If an output evaluates to an empty string, the output
    is not set." For a matrix, "job outputs will be combined from all jobs inside the matrix";
    the output names must be unique, "otherwise the last matrix job that runs and sets the
    output will override the output value", and "An output with an empty value is not set, so
    it does not override a value set by another matrix job."
  - In `strategy.matrix.include`, an object that "cannot be added to any of the matrix
    combinations" becomes "a new matrix combination", so a matrix of `include` alone gives one
    job for each object.
  - Property dereference, such as `needs.build.outputs.x86_64-apple-darwin`, needs a name that
    starts "with a letter or `_`" and contains "only alphanumeric characters, `-`, or `_`".
  - A step adds a job summary by appending GitHub Flavored Markdown to the file that
    `GITHUB_STEP_SUMMARY` names, which "is unique for each step in a job". A job's step summaries
    are grouped into one, shown on the run's summary page, and "If multiple jobs generate
    summaries, the job summaries are ordered by job completion time." The environment files need
    UTF-8.
- Read on 2026-12-13 for the publish job in `release.yml` (task M5.4) from the source of the
  workflow syntax reference and the contexts reference in `github/docs`, with the reusable parts
  in `data/reusables/actions/` that they include, on its `main` branch, which shows no version. Status: Verified for the facts below,
  each read verbatim.
  - `on.push` takes `branches` and `tags`: "The patterns defined in `branches` and `tags` are
    evaluated against the Git ref's name", and "If you define only `tags`/`tags-ignore` or only
    `branches`/`branches-ignore`, the workflow won't run for events affecting the undefined Git
    ref." The page's example lists `v1.*` under `tags` for "A tag whose name starts with `v1.`".
  - `jobs.<job_id>.if` can read the contexts `github, needs, vars, inputs`, and a job whose
    condition fails "will be marked as _skipped_". A step's `if` can read `github, needs,
    strategy, matrix, job, runner, env, vars, steps, inputs`, and a step's `env` the same with
    `secrets`. An expression that starts with `!` needs `${{ }}`.
  - The token's permissions: "`write` includes `read`", and once any is given, the others are
    `none`. `contents: write` "allows the action to create a release"; `id-token` lets a job
    "Fetch an OpenID Connect (OIDC) token. This requires `id-token: write`"; `attestations: write`
    "permits an action to generate an artifact attestation for a build"; and
    `artifact-metadata: write` "permits an action to create storage records on behalf of a build
    artifact".

### GHA-TOKEN: `GITHUB_TOKEN`, scheduled and manual runs, and pull requests from a workflow

Read on 2026-12-09 from the `GITHUB_TOKEN` concepts page (the register's URL), the events
reference (https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows),
the workflow syntax reference, the repository's Actions settings
(https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository),
and the rulesets' rules
(https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets),
none of which shows a version or date. Status: Partial. `doctrina-sync.yml` (M3.4) relies on it.

- **Events the token starts:** "events triggered by the `GITHUB_TOKEN` will not create a new
  workflow run", except that "`workflow_dispatch` and `repository_dispatch` events always create
  workflow runs", and that for `pull_request` events with the `opened`, `synchronize`, or
  `reopened` types, when a workflow using the token creates or updates a pull request, "the
  resulting `pull_request` event creates workflow runs in an **approval-required** state". "a
  user with write access to the repository can start the runs by selecting **Approve workflows to
  run**". A GitHub App installation token or a personal access token avoids the approval.
- **Permissions:** each of `actions`, `contents`, `pull-requests`, and the other keys takes
  `read`, `write`, or `none`. `contents: write` "allows the action to create a release", and
  `pull-requests: write` "permits an action to add a label to a pull request". The pages don't say
  in so many words that pushing a branch needs `contents: write` or that opening a pull request
  needs `pull-requests: write` (UNVERIFIED).
- **The setting:** "Allow GitHub Actions to create and approve pull requests", under **Settings**,
  **Actions**, **General**, **Workflow permissions**. In a repository in a personal account,
  "workflows are not allowed to create or approve pull requests" by default.
- **`schedule`:** POSIX cron syntax in five fields, in UTC unless a `timezone` is given;
  "Scheduled workflows will only run on the default branch"; at most once every 5 minutes; runs
  "can be delayed during periods of high loads"; and "In a public repository, scheduled workflows
  are automatically disabled when no repository activity has occurred in 60 days."
- **`workflow_dispatch`:** "This event will only trigger a workflow run if the workflow file
  exists on the default branch."
- **Required status checks:** the rulesets page doesn't say how a required check is matched to a
  run, or whether checks from a `workflow_dispatch` run count (UNVERIFIED). This is why the sync
  pull request uses the held `pull_request` runs (task M3.4).

### GHA-ARTIFACTS: `actions/upload-artifact` and `actions/download-artifact`

Read on 2026-12-13 from each action's `action.yml` and README at its latest release's tag:
`upload-artifact` v7.0.2, commit `cf430e030ddbb5b0abf93d22962f4752f3646cd9` (2026-10-07), and
`download-artifact` v8.0.2, commit `9000827ccba6bdab643e8b6fd33ac0654aef8333` (2026-10-07), each
tag read from the action's own repository with `gh api`. Status: Verified for the facts below.
`release.yml` (M5.4) relies on it.

- **Upload:** `name` (default `artifact`), `path`, "A file, directory or wildcard pattern";
  `if-no-files-found`, `warn` by default, with `error` to "Fail the action"; `retention-days`,
  "Minimum 1 day. Maximum 90 days unless changed from the repository settings page";
  `compression-level` from 0 to 9, 6 by default, where 0 is "recommended for significantly faster
  uploads" of files that don't compress; and `overwrite`: "If false, the action will fail if an
  artifact for the given name already exists", and if true, the artifact of that name "will be
  deleted before a new one is uploaded".
- **Names:** "Artifact names must be unique", and "multiple jobs cannot modify the same
  artifact", so a matrix names each job's artifact after its matrix values. "Artifacts created by
  upload-artifact@v4 are immutable."
- **Permissions of files:** a zipped artifact loses them, so the README suggests a `tar` file for
  files that must stay executable. The release archives keep their binary's mode inside the
  archive.
- **Download:** without `name`, every artifact of the run; `pattern`, "A glob pattern matching
  the artifacts that should be downloaded"; `path`, the destination, `$GITHUB_WORKSPACE` by
  default; and `merge-multiple`, "If true, the downloaded artifacts will be in the same directory
  specified by path". "When downloading a single artifact (by name or ID), it will always be
  extracted directly to the specified path." `digest-mismatch` is `error` by default, which "will
  fail the action" when the downloaded artifact's digest differs from the one the server holds.
- **Token:** "By default, the permissions are scoped so they can only download Artifacts within
  the current workflow run", and `github-token` is needed only for another run or repository.
  Neither README says which `GITHUB_TOKEN` permissions, if any, an upload or a download in the
  same run needs (UNVERIFIED). `release.yml` uploads from jobs with `contents: read` and with no
  permissions, and downloads in a job with no permissions, so each pull request's dry run shows
  whether that is enough.

### GH-CLI: the GitHub CLI, `git push --force-with-lease`, and the workflow's commit identity

Read on 2026-12-09 from the GitHub CLI manual's pages for `gh pr create`, `gh pr list`,
`gh pr edit`, `gh workflow run`, `gh auth setup-git`, and its environment variables, from
`git help push` for Git 2.43.0 on the maintainer's machine, and from the README of
`actions/checkout` (https://github.com/actions/checkout). The Ubuntu 24.04 image's README in
`actions/runner-images`, image 20261129.29.1, lists GitHub CLI 2.106.0 and Git 2.56.1. Status:
Partial. `doctrina-sync.yml` (M3.4) and `release.yml` (M5.3) rely on it.

- `gh pr create` takes `--base`, `--head` ("Use `--head` to explicitly skip any forking or
  pushing behavior"), `--title`, and `--body-file`. The page doesn't say what happens when a pull
  request from the head branch is already open (UNVERIFIED), so the workflow looks first.
- `gh pr list` takes `--head`, `--base`, `--state` (`open` by default), `--json` with fields such
  as `number`, and `--jq`. `gh pr edit [<number> | <url> | <branch>]` takes `--title` and
  `--body-file`.
- `gh auth setup-git` "configures `git` to use GitHub CLI as a credential helper" for every
  authenticated host, and "If there is no authenticated hosts the command fails with an error".
  The page doesn't say whether `GH_TOKEN` alone counts. With GitHub CLI 2.45.0 on the maintainer's
  machine and a home folder of its own, it wrote the helper for `https://github.com` and exited
  with 0 when only `GH_TOKEN` was set, and exited with 1 without it (2026-12-09); 2.106.0 isn't
  checked.
- `GH_TOKEN`, then `GITHUB_TOKEN`, is "an authentication token" that "takes precedence over
  previously stored credentials"; `GH_REPO` names the repository as `[HOST/]OWNER/REPO`.
- `git push --force-with-lease=<refname>:<expect>` updates the ref only when its current value is
  `<expect>`, and "If <expect> is the empty string, then the named ref must not already exist".
- `actions/checkout`'s README, under "Push a commit using the built-in token", sets
  `user.name` to `github-actions[bot]` and `user.email` to
  `41898282+github-actions[bot]@users.noreply.github.com`.
- Read on 2026-12-11 for `release.yml` (task M5.3) from the manual's pages for
  `gh release list`, `gh release view`, and `gh release download`, which show no version, and
  from GitHub's REST reference for releases
  (https://docs.github.com/en/rest/releases/releases). Status: Verified for the facts below.
  - `gh release list` takes `--exclude-drafts`, `--exclude-pre-releases`, `--limit` (default 30),
    `--order` (`desc` by default), `--json`, and `--jq`. Its JSON fields include `tagName` and
    `isLatest`.
  - `gh release view [<tag>]` shows a release, "the latest release in the project" without a tag,
    and its JSON fields include `assets`. `gh release download [<tag>]` takes `--pattern`, "a
    glob pattern" for the assets to download, and `--dir`, the folder to write them in.
  - The REST reference: "The latest release is the most recent non-prerelease, non-draft
    release", and "Drafts and prereleases cannot be set as latest". A release's `make_latest`
    can set it, and "Defaults to `true` for newly published releases".
  - Run with GitHub CLI 2.45.0 on the maintainer's machine on 2026-12-11, the dry run's query,
    `gh release list --exclude-drafts --exclude-pre-releases --json tagName,isLatest --jq '.[] | select(.isLatest) | .tagName'`,
    printed nothing and exited with 0 for `jabbott-iii/Agenticforge`, which has no release, and
    printed the tag marked Latest for `cli/cli`; `gh release view <tag> --json assets --jq '.assets[].name'`
    printed one asset name to a line.
- Read on 2026-12-13 for the publish job in `release.yml` (task M5.4) from the source in
  `cli/cli` at the tag v2.107.0, the latest release (2026-12-10): the help text and flags of
  `pkg/cmd/release/create/create.go`, `edit/edit.go`, and `download/download.go`, the release
  lookup in `pkg/cmd/release/shared/fetch.go`, and the help text of
  `pkg/cmd/attestation/verify/verify.go`. The same files at v2.106.0, the version on the
  `ubuntu-24.04` image 20261129.29.1, declare the same flags and have the same draft lookup.
  Status: Verified for the facts below, except the last one.
  - `gh release create <tag> [<files>...]`: `--draft` "Save the release as a draft instead of
    publishing it"; `--prerelease` "Mark the release as a prerelease"; `--title`; `--notes-file`;
    and `--verify-tag` "Abort in case the git tag doesn't already exist in the remote
    repository". Without it, a missing tag "will automatically get created from the latest state
    of the default branch". "When you attach assets, `gh release create` creates a draft release,
    uploads each asset, and then publishes the release", in separate requests, and "If you specify
    `--draft`, the command leaves the release unpublished." With immutable releases, the
    protections "take effect only when the release is published".
  - Without `--repo`, `create` reads the local tag's annotation with Git and discards any error,
    so it runs without a checkout; `GH_REPO` doesn't count as `--repo` there.
  - `gh release download` and `gh release edit` find a release with `FetchRelease`, which "finds a
    published repository release by its tagName, or a draft release by its pending tag name"; the
    draft lookup "returns the first draft release that has tagName as its pending tag".
    `gh release create` doesn't use it.
  - `gh release download <tag>` without `--pattern` or `--archive` downloads every asset of the
    release, into `--dir`, `.` by default; it fails with "no assets to download" when there are
    none.
  - `gh release edit` sends only the fields its flags give: `--draft=false` sends `draft`, and
    `make_latest` goes only with `--latest`.
  - `gh attestation verify <file>` needs `--owner` or `--repo`, and "By default, this command will
    attempt to fetch relevant attestations via the GitHub API" for that owner or repository.
  - `gh release list` has `--exclude-drafts`, so it lists drafts unless told not to. That the
    run's `GITHUB_TOKEN` with `contents: write` sees drafts is UNVERIFIED; the first release
    shows it, and the publish job's check for an earlier draft relies on it.

### CODEQL: CodeQL code scanning

Read on 2026-12-04 from three pages that show no version or date: the build options for compiled
languages (the register's URL), the workflow configuration options
(https://docs.github.com/en/code-security/reference/code-scanning/workflow-configuration-options),
and CodeQL's supported languages
(https://codeql.github.com/docs/codeql-overview/supported-languages-and-frameworks/). Status:
Verified. `codeql.yml` (M1.7) relies on it.

- The language identifiers include `actions` for GitHub Actions workflows and `rust` for Rust.
- "CodeQL supports build mode `none` for Rust code", and the page lists no other mode for Rust.
  It uses `rust-analyzer` to compile and run build scripts and macro code, "but does not invoke a
  full build", and needs a `Cargo.toml` or `rust-project.json` file.
- "Rust analysis requires `rustup` and `cargo` to be installed." CodeQL supports Rust editions
  2021 and 2024, and "Features from nightly toolchains are not supported."

### DEPENDABOT: `dependabot.yml`

Read on 2026-12-04 from the options reference, which shows no version or date, and from
`rust_toolchain/lib/dependabot/rust_toolchain/file_fetcher.rb` in `dependabot/dependabot-core` at
`71668c6fec` (2025-07-03), for the files the Rust toolchain ecosystem reads. Status: Verified.
`.github/dependabot.yml` (M1.7) relies on it. M4.1, which adds the workspace's first crate
dependency, checked the Cargo facts again on 2026-12-04, in the options reference and the
supported-ecosystems page; Cargo's part is Partial.

- `package-ecosystem` takes, among others, `github-actions`, `cargo` (Cargo v1), and
  `rust-toolchain`. The `rust-toolchain` ecosystem reads `rust-toolchain.toml` or
  `rust-toolchain`, and "updates the pinned channel or date-stamped nightly ... to the latest
  available".
- `directory` is relative to the repository root; for GitHub Actions it is `/`, and Dependabot
  reads `/.github/workflows`.
- `schedule.interval` is required; `weekly` runs on Monday unless `day` says otherwise, and `time`
  is `hh:mm`.
- `cooldown` applies only to version updates, never to security updates. Without it, Dependabot
  waits 3 days. `default-days` works for every ecosystem that supports `cooldown`, which includes
  Cargo, GitHub Actions, and Rust toolchain; each of the three also takes the SemVer-level
  settings.
- `commit-message.prefix` begins every commit message and pull request title, and Dependabot adds
  a colon after a prefix that ends in a letter, a digit, `)`, or `]`. `include: "scope"`, its only
  value, adds `deps` or `deps-dev` after the prefix.
- **Cargo** (checked again 2026-12-04): the supported-ecosystems table lists Cargo as `cargo`,
  version v1. `versioning-strategy` supports `cargo`; its default is `increase` for apps and
  `widen` for libraries. The `cooldown` table marks Cargo as supported for `default-days` and the
  SemVer-level settings. The `indirect` dependency type lists `cargo`, and private registries take
  the `cargo-registry` type. Not found on the two pages: which manifest and lock files Dependabot
  reads for Cargo, how it treats a workspace under `directory: "/"`, and whether crates.io is the
  default registry.

### GH-COMMUNITY: issue forms, the pull request template, and `CODEOWNERS`

Read on 2026-12-05 from five pages that show no version or date: the issue form syntax (the
register's URL), GitHub's form schema
(https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-githubs-form-schema),
configuring issue templates
(https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/configuring-issue-templates-for-your-repository),
the pull request template
(https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/creating-a-pull-request-template-for-your-repository),
and code owners
(https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners).
Status: Partial. Issue forms are in public preview and may change, and the form schema page was
read only in part, so the `dropdown` attributes below come from a summary of the rest. The forms
in `.github/ISSUE_TEMPLATE/`, `.github/pull_request_template.md`, and `.github/CODEOWNERS` (M1.8)
rely on it.

- An issue form is a YAML file in `.github/ISSUE_TEMPLATE/` that begins with `name`,
  `description`, and `body`; `labels`, `title`, `assignees`, `projects`, and `type` are
  optional. `name` must differ from every other template's and be more than three characters
  long.
- A label that doesn't exist in the repository isn't added to the issue; the form never creates
  one.
- The body's element types include `markdown`, `input`, `textarea`, `dropdown`, and
  `checkboxes`. Each `id` uses only letters, digits, `-`, and `_`, and is unique in its form.
  `input` and `textarea` take a `placeholder`, and `textarea`'s `render` puts the submitted text
  in a code block, for a language GitHub knows. `dropdown` takes a nonempty `options` list of
  distinct choices, and `multiple` (Partial: from the summary).
- `validations.required`, and the `required` of a `checkboxes` option, apply only in public
  repositories.
- With `blank_issues_enabled: false` in `config.yml`, people with read or triage access see only
  the templates; people with write, maintain, or admin access still see a blank issue, marked for
  maintainers only. The example gives each of `contact_links` a `name`, `url`, and `about`; the
  page doesn't say whether each is required.
- The pull request template can be `.github/pull_request_template.md`, and a template is offered
  only once it is on the default branch.
- GitHub looks for `CODEOWNERS` in `.github/`, the root, and `docs/`, in that order, and uses the
  first it finds. The last pattern that matches a file decides its owners. Each owner needs
  explicit write access. `!` negation, `[ ]` ranges, and escaping `#` with `\` don't work, and
  GitHub skips a line with invalid syntax. The file must be under 3 MB, and review requests use
  the copy on the pull request's base branch. Code owners aren't requested automatically on a
  draft pull request.

### GH-ADVISORIES: private reporting, repository advisories, and the Advisory Database

Read on 2026-12-05 from pages that show no version or date: about repository security advisories
(the register's URL); privately reporting a vulnerability
(https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability);
managing, creating, and publishing an advisory
(https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/fix-reported-vulnerabilities/manage-vulnerability-reports,
https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/fix-reported-vulnerabilities/create-repository-advisory,
and
https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/fix-reported-vulnerabilities/publish-repository-advisory);
collaborating in a temporary private fork
(https://docs.github.com/en/code-security/tutorials/fix-reported-vulnerabilities/collaborate-in-a-fork);
and about the GitHub Advisory Database
(https://docs.github.com/en/code-security/security-advisories/working-with-global-security-advisories-from-the-github-advisory-database/about-the-github-advisory-database).
Status: Partial. Its one gap: no page read says that the report form needs a signed-in GitHub
account, which `SECURITY.md` still says. `SECURITY.md` (M1.8) relies on it, and M6.6 checks it
again when it writes the supported versions.

- Private reporting works in a public repository that turns it on. A private report arrives as a
  proposed advisory with the status Triage, and GitHub adds the reporter to it as a collaborator
  and a credited user. Accepting the report makes it a draft advisory, which is still private.
- Integrations, CI included, can't reach an advisory's temporary private fork, and status checks
  don't run on pull requests there. Publishing the advisory deletes the fork.
- GitHub is a CVE Numbering Authority. It usually reviews a request for a CVE ID within 72 hours,
  and publishes the CVE after the advisory is public.
- Each credited person is invited to accept, and their username shows in the published advisory
  only if they accept.
- GitHub reviews each published advisory, adds it to the GitHub Advisory Database, and may send
  Dependabot alerts to affected repositories; this can take up to 72 hours.
- The database's ecosystems are Composer, Erlang, Go, GitHub Actions, Maven, npm, NuGet, pip, Pub,
  RubyGems, Rust, and Swift. None covers container images, Homebrew, Scoop, winget, Debian
  packages, or files attached to a GitHub Release.

### ATTEST: artifact attestations and immutable releases

Read on 2026-12-13 from `actions/attest`'s `action.yml` and README at v4.2.2, commit
`1e69f48acb82d1966a394da916b4c1698aa569d6` (2026-08-04), its latest release, read from the
action's own repository with `gh api`; and from the source in `github/docs` of "Using artifact
attestations to establish provenance for builds", "Immutable releases", and "Preventing changes to
your releases", which show no version. Status: Verified for the facts below.
`release.yml` (M5.4) relies on it.

- **The action:** with no `sbom-path` or predicate inputs it makes "SLSA build provenance".
  `subject-path` "May contain a glob pattern or list of paths (total subject count cannot exceed
  1024)", as "a comma or newline delimited list", and "If multiple subjects are being attested at
  the same time, a single attestation will be created with references to each of the supplied
  subjects."
- **Signing:** "If the repository initiating the GitHub Actions workflow is public, the public-good
  instance of Sigstore will be used to generate the attestation signature", and the attestation
  is then "uploaded to the GH attestations API". Attestations "are available in public
  repositories for all current GitHub plans".
- **Permissions:** the README lists `id-token: write`, `attestations: write`, and
  `artifact-metadata: write`, the last one "to create the artifact storage record". A storage
  record needs `push-to-registry`, and "can only be created for artifacts built from
  organization-owned repositories". GitHub's guide gives a binary `id-token: write`,
  `contents: read`, and `attestations: write`, and an image also `packages: write`.
- **Verifying:** `gh attestation verify PATH/TO/YOUR/BUILD/ARTIFACT-BINARY -R
  ORGANIZATION_NAME/REPOSITORY_NAME`, and for an image `oci://` before its name.
- **Immutable releases:** once one is published, its tag "cannot be changed, and cannot be
  deleted while the release exists", the tag name can't be reused, and "Release assets cannot be
  modified or deleted"; the title, the notes, and the pre-release and Latest marks still can.
  Publishing one "automatically generates a release attestation". GitHub recommends creating the
  release as a draft, attaching every asset, then publishing it. A repository turns them on under
  **Settings**, "Releases", **Enable release immutability**, which applies "only to future
  releases". Whether this repository has it on is UNVERIFIED: the API that reports it refused the
  maintainer's token on 2026-12-13.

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
