# Subsystem: `xtask`

`xtask` is the repository's own development tool, run as `cargo xtask <command>` through the
alias in `.cargo/config.toml`. It is a workspace member that is never published. It holds the
checks that replace Grimoire's third-party tools, the catalog commands, and the release pipeline
([ADR-0012](../adr/0012-first-party-release-and-check-tooling.md), first-party release and check
tooling). The table below lists each command with the task that builds it. An unknown command,
or none, is a usage error: `xtask` says so on standard error and exits with code 2.

## Why one first-party tool

Every check must run the same locally and in CI, with nothing to install beyond Rust
([ADR-0002](../adr/0002-no-third-party-code.md)). Writing them in Rust, in the repository, also
lets them use the `agenticforge` library, for example to parse the catalog the same way the
binary does. What this gives up is everything the third-party tools checked that these don't,
listed in ADR-0012.

## Commands

| Command | What it does | Task |
| --- | --- | --- |
| `deps` | Checks the package tree, the workflows' actions, and the base images against `dependencies.md` | M1.5 |
| `links` | Checks every relative link and anchor in the repository's Markdown files, and that the root `README.md` uses only absolute links to this repository that resolve | M1.6 |
| `coverage` | Measures line and branch coverage with the toolchain's `llvm-tools` and prints a report | M1.10 |
| `sync-doctrina --from <checkout>`, `--check` | Copies Doctrina into `catalog/doctrina/`, or checks the copy ([`catalog.md`](catalog.md)) | M2.1 |
| `catalog`, `--check` | Assigns numbers and writes the generated index ([`catalog.md`](catalog.md)) | M2.2 |
| `bench` | Times `agenticforge list` and fails above the budget in `docs/00-overview.md` | M2.8 |
| `new agent <name>`, `new mcp-server <name>` | Scaffolds a module ([`modules.md`](modules.md)) | M4.3 |
| `release plan`, `build`, `prepare`, and the channel commands | The release pipeline ([`release.md`](release.md)) | M5.1, M5.2, M5.6, M6.1 to M6.5 |

## `deps`

Built in M1.5 as described here, in `xtask/src/deps/`. It runs four checks, reports every problem
it finds, each with its file and line, and exits with code 1 if there is any. It also exits with
code 1, naming the cause, when a check can't run. It exits with code 0 when nothing is wrong, and
with code 2 when the command line has anything after `deps`.

1. Runs `cargo metadata --format-version 1 --locked`, which lists every package for every target,
   and fails on any package that isn't a workspace member or a crate on the first-party list. The
   list lives in `xtask`, as `FIRST_PARTY_CRATES` in `xtask/src/deps/packages.rs`, and each crate
   on it has a row in the register in `docs/02-dependency-policy.md`, with the date its owners
   were checked on crates.io. A listed name counts only when the package comes from crates.io,
   whose `source` is `registry+https://github.com/rust-lang/crates.io-index`, so a Git, path, or
   other registry package with the same name still fails. The list holds `cargobay-codec`, which
   M1.9 adopted ([ADR-0016](../adr/0016-cargobay-codec-for-json-and-toml.md)).
2. Reads every `uses:` line in the workflows, the `.yml` and `.yaml` files directly in
   `.github/workflows/`, and fails unless it names a local workflow or an action of the `actions`
   or `github` organizations, or `rust-lang/crates-io-auth-action`, pinned to a full
   40-character commit hash. A local workflow is `./.github/workflows/<file>` or
   `$/.github/workflows/<file>`, with no `@`. A local action (any other `./` or `$/` path) fails,
   because `deps` doesn't read its own `uses:` lines, and so does a container action
   (`docker://…`).
3. Reads every `FROM` line in every Dockerfile, a file named `Dockerfile`, `Dockerfile.<name>`, or
   `<name>.Dockerfile`, or the same with `Containerfile`, in any case, and fails unless it is
   `FROM scratch`, with an optional `--platform` flag and `AS <name>`.
4. Fails if `.gitmodules` exists.

### Where the action pins are recorded

In the `uses:` lines themselves: each one names a commit hash, followed by a comment with the
version, such as `# v7.0.1`, and Dependabot updates both. There is no separate record (the
maintainer's choice on 2026-12-04). GitHub's workflow lockfile, `.github/workflows/actions.lock`,
was the alternative: the runner enforces it, and it rejects a commit that exists only in a fork
of the action's repository, which a hash in a `uses:` line can't show. It was left out because
the `gh actions-lock` extension that writes it isn't on the **Platform** list in
`.claude/rules/dependencies.md`, and GitHub's documentation doesn't say whether Dependabot updates
it. The backlog in `docs/roadmap.md` has the trigger for adopting it.

### Which files it reads

The files Git tracks, and the files it doesn't track that `.gitignore` doesn't exclude, as
`git ls-files --cached --others --exclude-standard` lists them. A new workflow or Dockerfile
fails the check before it is committed, and `target/` and `.claude/worktrees/` are never read. A
tracked file deleted from the working tree is skipped. A workflow or Dockerfile that is a symbolic
link fails, and `deps` doesn't follow it.

### What it reads, and what it can't tell

`deps` reads lines, not YAML documents or Dockerfile instructions, so it fails on what it can't
read instead of passing it:

- **Workflows:** it reads a `uses` key at the start of a line, plain or quoted, after an optional
  `- `, with its value on the same line, plain or quoted without escapes, and an optional
  comment. Any other `uses` followed by a colon is unreadable: in a flow mapping
  (`{uses: …}`), with its value on the next line, with escapes, or with an anchor, alias, or tag.
- **Dockerfiles:** a `FROM` line that continues onto the next line, with `\` or the `` ` `` of an
  `escape` directive, is unreadable, and so is any other form than the ones in step 3.
- **JSON:** `cargo metadata` prints JSON, which the package's reader in `src/formats/json.rs`
  reads, as RFC 8259 defines it, with at most 64 levels of nesting and 1 MiB of text. `xtask`
  depends on the `agenticforge` library for it, so the repository has one JSON reader (M4.1).

It can't tell:

- whether a pinned commit belongs to the action's repository or only to a fork of it, which
  GitHub serves under the same name; a reviewer checks the hash in pull requests that Dependabot
  didn't open;
- a `uses` key spelled with YAML escapes, such as `"\u0075ses"`, which only a YAML parser could
  decode, and which the backlog item for a workflow audit covers;
- content that a Dockerfile fetches other than its base image: a `# syntax=` directive, which
  makes BuildKit pull a frontend image, `COPY --from=<image>`, `RUN --mount=from=<image>`, and
  `ADD <url>` (see the note on M6.1 in `docs/roadmap.md`).

## `links`

Built in M1.6 as described here, in `xtask/src/links/`. It works offline: it never fetches a URL.
It reads the same files as `deps` (see "Which files it reads" above), and checks every Markdown
file among them, a file whose name ends in `.md` in any case. It reports every problem it finds,
each with its file and line, and exits with code 1 if there is any, or if a file can't be read or
a Markdown file isn't UTF-8. It exits with code 0 when nothing is wrong, and with code 2 when the
command line has anything after `links`.

- **Relative links:** each one must name a file or a folder in the repository: one of the files
  it reads that is present, or a folder that holds one. A path starts in the folder of the file
  that holds the link, or at the repository root when it starts with `/`, as GitHub resolves
  them. A path that ends with `/` must name a folder. A `..` that leads above the root fails:
  GitHub would resolve it to another branch or repository, which `links` can't check offline. The
  path is percent-decoded first, and a query (`?…`) is ignored.
- **Absolute links to this repository:** each link to
  `https://github.com/jabbott-iii/Agenticforge/blob/main/<path>` or `…/tree/main/<path>`, with
  the scheme, host, owner, and name in any case, must name a file or folder in the same way, with
  `<path>` starting at the root. Other links to GitHub, such as issues or another branch, and
  links to other sites, aren't checked.
- **Anchors:** in a link to a Markdown file, a `#anchor` must be the anchor of one of its headings,
  as GitHub makes them (GH-ANCHORS in `docs/specs.md`), compared exactly after percent-decoding.
  A fragment on a link to a folder or to another kind of file, such as `#L10` on a source file,
  isn't checked.
- **The root `README.md`:** crates.io and the release archives show it without the rest of the
  repository, so it may hold no relative links at all, not even `#anchor`. Each link to a file
  here is absolute, and is checked as above.
- **The placeholder:** a link whose whole destination is `…` is a placeholder in an example, such
  as `[v1.2.0 release notes](…)` in `.claude/rules/writing.md`, and isn't checked (the
  maintainer's choice on 2026-12-04). That rule's text comes from Doctrina, so it can't change
  here, and `catalog/doctrina/` will carry the same line (M2.1).
- **Symbolic links:** a Markdown file that is a symbolic link fails, and `links` doesn't follow it.
  A link to one counts as a link to a file, with its anchor unchecked.

### What it reads in Markdown

`xtask/src/links/markdown.rs` reads the parts of GitHub Flavored Markdown (GFM in
`docs/specs.md`) that decide what is a link: code spans and fenced code blocks, which hold no
links; backslash escapes; inline links and images, `[text](destination "title")`; link reference
definitions, `[label]: destination`; autolinks, `<https://…>`; the extended autolinks that start
with `http://` or `https://`; and the `href` and `src` attributes of HTML tags. It skips YAML front
matter at the start of a file, and HTML comments.

It reads lines, not a document tree, so it approximates the rest of GFM. Each approximation reads
more text as links, never less, so a mistake shows up as a reported problem instead of a link
that goes unchecked:

- A code fence opens and closes at any indentation, so fences inside list items work. A fence
  that never closes fails, because one that GitHub would end with its list item would otherwise
  hide the rest of the file.
- Text indented four spaces is read as prose, not as an indented code block. Write code in
  fenced blocks, as `.claude/rules/writing.md` asks.
- Link syntax inside a raw HTML block, a block quote, or an HTML comment that spans blank lines is
  read as a link.
- A link reference definition whose destination is on the next line fails, because `links` reads
  one line at a time.
- Only ATX headings (`## Title`) get anchors. Setext headings (a line underlined with `=` or `-`)
  don't, so a link to one fails; neither this repository nor Doctrina uses them.
- Custom anchors, made with an HTML tag such as `<a name="intro">`, aren't read, so a link to one
  fails; neither repository uses them.
- Entity references, such as `&amp;`, aren't decoded, in a destination or in a heading.

On 2026-12-04, the anchors it made for the 210 Markdown files with headings in this repository and
in Doctrina matched the 2,626 anchors that GitHub rendered for them, file by file.

## Invariants

1. A third-party package, action, or base image fails `deps`.
2. A broken relative link or anchor fails `links`.
3. No `xtask` command changes a file unless its job is to write one, and every such command has a
   `--check` mode that writes nothing.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | unit tests beside the code in `xtask/src/deps/`, on fixture `cargo metadata` output, workflows, Dockerfiles, and folders with each kind of violation (M1.5); the JSON reader's tests are in `src/formats/json.rs` (M4.1) |
| 2 | unit tests beside the code in `xtask/src/links/`, on fixture Markdown with each kind of link, broken links and anchors, and relative links in the root README, and the test `every_link_in_this_repository_resolves`, which runs the check on the repository itself, so `cargo test` fails on a broken link too (M1.6) |
| 3 | each command's tests run its `--check` mode on a clean and a changed fixture (M2.1, M2.2) |
