# 05 — Release

**Status:** nothing is released, and of Agenticforge's features only `list`, `show`, `add`,
`update`, `remove`, the `doctrina` and `roadmap` MCP servers, and the `security-reviewer` agent
with its own server are built.
Milestone M1 is under way: task M1.1 removed Grimoire's code, task M1.2 brought the adopted rules
and skills in line with Doctrina, task M1.3 created the `agenticforge` package and `xtask`, task
M1.4 licensed them under the Apache License 2.0 only, task M1.5 added `cargo xtask deps`, the check
that keeps third-party code out, task M1.6 added `cargo xtask links`, the link check, task M1.7 made
the checks run in CI on Linux, macOS, and Windows and required them to pass before a merge, task
M1.8 rewrote the community files for Agenticforge, task M1.9 chose the maintainer's `cargobay-codec`
crate to read and write JSON and TOML, and task M1.10 added `cargo xtask coverage`, which measures
test coverage on a pinned nightly toolchain and fails below its floors. Every task of M1 is ticked,
and its exit criteria wait for the maintainer. In milestone M2, task M2.1 copied Doctrina's rules
and skills into `catalog/doctrina/` with `cargo xtask sync-doctrina`, which CI runs to check the
copy, task M2.2 numbered them for good in `catalog/numbers.txt` with `cargo xtask catalog`, which
also generates the index that compiles them into the library, task M2.3 gave `agenticforge` its
argument parser, `--help`, `--version`, and the exit codes that `docs/cli.md` lists, task M2.4 added
`agenticforge list`, which prints every rule and skill with its number, and
`agenticforge show <number>`, which prints one, and named the Doctrina commit in `--version`, and
task M2.5 built the root-confined writes that later commands use to change files in a project,
task M2.6 built the plan of where each client reads rules and skills, with clients found by
their marker files, and the edit of the block in `AGENTS.md`, task M2.7 added
`agenticforge add`, the number prompt, and the record of installed entries, and task M2.8 added
`cargo xtask bench`, which checks that `agenticforge list` takes 20 ms or less on the
maintainer's machine. Every task of M2 is ticked, and its exit criteria wait for the maintainer. In milestone
M3, task M3.1 built the merge that carries the values a project filled in under a rule's
**Project details** into the rule's new text, and task M3.2 added `agenticforge update`, which
uses it to bring installed rules and skills to the binary's Doctrina commit and asks before it
replaces a file the user changed, and task M3.3 added `agenticforge remove`, which deletes the
files the record lists for the entries named and asks before it deletes a file the user changed.
In milestone
M4, task M4.1 built the JSON and TOML readers and writers around `cargobay-codec`, task M4.2
built the MCP runtime that `agenticforge mcp <name>` runs, task M4.3 built the format of agent
and MCP server modules, each with its own version, which `cargo xtask catalog --check` requires
to rise with each change, and `cargo xtask new`, which writes a module from its template, and
task M4.4 added the first module, the MCP server `doctrina`, number 39, whose tools list, read,
and search Doctrina's rules and skills when `agenticforge mcp doctrina` runs it, and task M4.5
added the second, the MCP server `roadmap`, number 40, whose tools read a project's roadmap tasks
and decision records, task M4.6 made `agenticforge add` register MCP servers in each client's
configuration file, from which Claude Code and Codex start them, task M4.9 put Antigravity in
Gemini CLI's place among those clients, whose CLI starts them too, and task M4.7 made
`agenticforge add` install agents, each as a file for every client its module lists, with that
client's tool limits. Task M4.8 added the first agent, `security-reviewer`, number 41, whose
`secret-scan` tool finds credentials in a project's files. Every task of M4 is ticked, and its exit
criteria wait for the maintainer. In milestone M5, task M5.1 added `cargo xtask release plan`, which
decides whether a run of the release workflow is a dry run or a release, and refuses a tag that
doesn't match the version, a version with no section in `CHANGELOG.md`, and a stale catalog index,
and task M5.2 added `cargo xtask release build`, which builds the binary for one target with the
`dist` profile, smoke-tests it, and writes its archive, with the licenses and a `NOTICE` that it
writes from what Cargo builds, task M5.3 added the release workflow's dry run, which builds,
smoke-tests, and archives all six targets on GitHub for every pull request and push to `main` and
lists each binary's size, and task M5.6 added `cargo xtask release prepare`, which chooses the next
version from the Conventional Commits since the last release and writes it with its section of
`CHANGELOG.md`.

This document says how Agenticforge will be versioned, built, packaged, and released
([ADR-0011](adr/0011-targets-and-channels.md), targets and channels;
[ADR-0012](adr/0012-first-party-release-and-check-tooling.md), first-party release tooling).
`docs/subsystems/release.md` has the design of each step.

## Build profiles

| Profile | Used for | Settings |
| --- | --- | --- |
| `dev` | local work and tests | Cargo's defaults |
| `release` | local `--release` builds | Cargo's defaults, so they stay fast |
| `dist` | every published binary | inherits `release`, with `lto = "fat"`, link-time optimization across every crate in the build; `codegen-units = 1`; and `strip = "debuginfo"`, which keeps the symbol names, so a backtrace still names each function. `panic` stays `"unwind"`, so a panic exits with code 101, as "Crash reporting" says (task M5.2) |

## Versioning

- The `agenticforge` package follows SemVer. While it is 0.x, a breaking change raises the minor
  version (0.1.0 to 0.2.0) and a feature, a fix, or a performance change raises the patch
  version. From 1.0.0, a breaking change raises the major version, a feature the minor version,
  and a fix or a performance change the patch version. The first release keeps the version that
  `Cargo.toml` has.
- `cargo xtask release prepare` (task M5.6) chooses the next version from the Conventional Commits
  since the last release tag, and writes it to `Cargo.toml` and `Cargo.lock` with its section of
  `CHANGELOG.md`. Only features (`feat`), fixes (`fix`), performance changes (`perf`), and
  breaking changes count and are listed, so a range with none of them has nothing to release.
  Commits scoped `xtask` or `claude` never change the published package and are left out (the
  maintainer's choices on 2026-12-11). A breaking change is marked with `!` or a
  `BREAKING CHANGE:` footer, as `.claude/rules/commits.md` says.
- An MSRV bump is breaking while Agenticforge is 0.x.
- Each agent and MCP server module has its own version and `CHANGELOG.md`
  ([ADR-0007](adr/0007-agent-and-mcp-server-modules.md)). A change to what a module installs
  needs a bump there and a changelog entry. `cargo xtask catalog --check` enforces it: a module
  in which any file other than `README.md` and `CHANGELOG.md` was added, removed, or changed since
  `origin/main` must have a higher version than it has there (task M4.3).
- A Doctrina sync is a change to the catalog: it is `feat(catalog)` when it adds an entry and
  `fix(catalog)` otherwise, and is breaking when it retires an entry or renames one without
  keeping its number.

### The public API

These are the things users and scripts rely on. Breaking any of them is a breaking change:

- the `agenticforge` commands, their flags, and the exit codes, as `docs/cli.md` lists them (task
  M2.3);
- the entry numbers ([ADR-0005](adr/0005-stable-entry-numbers.md));
- the files and locations Agenticforge writes in a project, the markers of its managed blocks,
  and the format of its record of installed entries
  ([ADR-0004](adr/0004-standard-conventions-for-any-llm.md));
- each MCP server's tool names, arguments, and results;
- the container image's entry point.

The Rust library API isn't public: it serves the binary and `xtask` only
([ADR-0009](adr/0009-one-published-package.md)).

## Packaging

Every channel ships the six binaries that one release workflow run builds
([ADR-0011](adr/0011-targets-and-channels.md)):

| Channel | Package | Built by |
| --- | --- | --- |
| GitHub Releases | `agenticforge-<version>-<target>.tar.gz`, or `.zip` for Windows, each holding one folder with the binary, `LICENSE`, Doctrina's license as `LICENSE-DOCTRINA`, a `NOTICE` that names each package the binary compiles in, and `README.md`; `SHA256SUMS`; an attestation for each file | M5.2, M5.4 |
| crates.io | the `agenticforge` package, with `catalog/` inside it | M5.5 |
| Docker | `ghcr.io/jabbott-iii/agenticforge:<version>` and `:latest`, for `linux/amd64` and `linux/arm64`, built `FROM scratch` | M6.1 |
| Homebrew | `Formula/agenticforge.rb` in `jabbott-iii/homebrew-tap` | M6.2 |
| Scoop | `bucket/agenticforge.json` in `jabbott-iii/scoop-bucket` | M6.3 |
| winget | the manifests for `jabbott-iii.Agenticforge`, in a pull request to `microsoft/winget-pkgs` | M6.4 |
| apt | `agenticforge_<version>_amd64.deb` and `_arm64.deb` in a signed apt repository on GitHub Pages | M6.5 |

## Release pipeline

Planned, except the plan of each run, which task M5.1 built, the build, smoke test, and archive
of each target, which task M5.2 built as `cargo xtask release build`, the dry run, which task
M5.3 built in `release.yml`, the preparation of a release,
which task M5.6 built as `cargo xtask release prepare`, the GitHub Release, which task M5.4
built in `release.yml` and which hasn't run on GitHub yet, and the crate's package in the dry run
and its publish to crates.io, which task M5.5 built in `release.yml` and which haven't run on
GitHub yet; tasks M6.1 to M6.5 build the rest, and `docs/subsystems/release.md` describes it.

1. On every pull request and every push to `main`, `release.yml` runs a dry run: it plans the
   release, builds all six targets, runs each binary's smoke test, writes the archives and their
   `SHA256SUMS`, and reports each binary's size and its change from the latest release
   ([ADR-0014](adr/0014-binary-size-tracked.md)). It also packages the crate, builds it from the
   package, and checks the package's files and size. It publishes nothing.
2. The maintainer runs `cargo xtask release prepare`, reviews the version and the changelog, and
   merges them.
3. The maintainer pushes the tag `v<version>`. The release workflow builds the six targets again,
   writes `SHA256SUMS`, attests every file, creates the GitHub Release as a draft, checks the
   draft's files against `SHA256SUMS` and their attestation, and publishes it.
4. Once the GitHub Release is published, the same run publishes the crate to crates.io through
   trusted publishing, pushes and attests the image, and updates the tap, the bucket, the apt
   repository, and the winget manifests.

A pushed tag publishes to every channel, and none of it can be undone: crates.io and GitHub's
immutable releases never reuse a version.

## Crash reporting

None. Agenticforge sends nothing over the network ([ADR-0006](adr/0006-embedded-doctrina.md)). A
panic prints Rust's message to standard error and exits with code 101, and users report problems
in GitHub issues.

## Release checklist

1. Every milestone task the release includes is ticked in `docs/roadmap.md`, and the release dry
   run passed on the last commit of `main`.
2. `cargo xtask sync-doctrina --check` passes, and the recorded Doctrina commit is the one
   intended for this release.
3. `cargo xtask bench` passes on the maintainer's machine (task M2.8).
4. `cargo xtask release prepare` wrote the version and the changelog section, and both were
   reviewed.
5. The **Status locations** in `.claude/rules/roadmap-and-docs.md` agree with the release.
6. The tag is pushed, and every job in the release run passed, except `publish (crates.io)` in
   the first release run, which fails until the crate's first version is published by hand (see
   "Maintainer steps").
7. Each channel installs the new version, and `agenticforge --version` prints it.

## Maintainer steps

These need the maintainer's accounts, and no workflow can do them:

- Update the GitHub repository's description, which still describes Grimoire.
- Delete the repository variable `GRIMOIRE_RELEASES`, and the `npm` and `pypi` deployment
  environments if the repository has them. Only Grimoire's release workflow used them, and task
  M1.1 removed it.
- Turn on secret scanning and push protection.
- When a task adds a job to a workflow that runs on pull requests, add the job's name to the
  required status checks in the branch ruleset, `BestBranch`, with GitHub Actions as its source.
  GitHub requires only the checks the ruleset names. Task M1.10 added `coverage`, task M2.1
  `Doctrina copy`, and task M2.2 `catalog` to `ci.yml`. Task M5.3 added `plan`, the six
  `build (<target>)` jobs, such as `build (x86_64-unknown-linux-musl)`, and `size report` to
  `release.yml`, task M5.4 added `checksums`, and task M5.5 added `package`. Its `publish` and
  `publish (crates.io)` jobs run only for a tag, never for a pull request.
- Turn on **Enable release immutability** under **Settings**, "Releases", before the first
  release (task M5.4). It applies only to releases published after it is on. Then a published
  release's files and tag can't change, and its tag name can't be used again, even after the
  release is deleted, so a pre-release that tests the pipeline uses up its tag.
- Turn on "Allow GitHub Actions to create and approve pull requests" under **Settings**,
  **Actions**, **General**, **Workflow permissions**, which the weekly Doctrina sync needs to open
  its pull request (task M3.4). On each sync pull request, approve the held `ci.yml` and
  `codeql.yml` runs with **Approve workflows to run**.
- Publish the crate's first version to crates.io by hand: crates.io lets a crate use trusted
  publishing only after a first publish with an API token (`docs/specs.md`, CRATES-TP). The
  first release run's `publish (crates.io)` job fails because the crate doesn't exist yet; the
  other jobs pass, and the GitHub Release is published. Then, the maintainer's choice on
  2026-12-13:
  1. Create a crates.io API token, and check out the release's tag.
  2. Run `cargo publish --locked` with the token in the environment variable
     `CARGO_REGISTRY_TOKEN`, as the job passes its own.
  3. On crates.io, under the crate's **Settings**, **Trusted Publishing**, add a GitHub trusted
     publisher: owner `jabbott-iii`, repository `Agenticforge`, workflow `release.yml`, and no
     environment.
  4. Revoke the token. Don't rerun the failed job: crates.io never takes a version twice. The
     next release publishes through the job.
- Create `jabbott-iii/homebrew-tap` and `jabbott-iii/scoop-bucket`, and give the release
  workflow a way to push to them (task M6.2 and M6.3 decide which).
- Create the GnuPG key that signs the apt repository, store it as a repository secret whose name
  task M6.5 sets, and publish the public key.
- Decide how winget pull requests are submitted, because the tools need a classic personal access
  token (task M6.4).
- Make the GHCR package public after its first push.
