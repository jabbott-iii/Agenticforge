# Subsystem: `release`

The pipeline that builds Agenticforge for six targets and publishes it to seven channels: GitHub
Releases, crates.io, Docker images on the GitHub Container Registry (GHCR), Homebrew, Scoop,
winget, and apt ([ADR-0011](../adr/0011-targets-and-channels.md), targets and channels). It is
made of `cargo xtask release` commands and `.github/workflows/release.yml`, with no third-party
tools ([ADR-0012](../adr/0012-first-party-release-and-check-tooling.md)). `docs/05-release.md`
holds the policy: versions, the public API, and the checklist. The preparation (M5.6), the plan
(M5.1), the build (M5.2), and the workflow's dry run (M5.3) are built, and so are the job that
publishes the GitHub Release (M5.4) and the jobs that package the crate and publish it to
crates.io (M5.5), which haven't run on GitHub yet; the rest is planned, in milestone M6.

## Why one build, many channels

Every channel ships the same six binaries from one workflow run, so a user can check any copy
against `SHA256SUMS` and its attestation, whichever channel it came from. Channels that need a
manifest (Homebrew, Scoop, winget) point at the GitHub Release's archives instead of building
again. The cost is that every channel waits for the slowest build, and a failed channel job
needs a rerun of that job alone.

## Prepare

Built in M5.6 as described here, in `xtask/src/release_prepare/`. Before tagging a release, the
maintainer runs `cargo xtask release prepare [--dry-run]`, then reviews and merges what it wrote
("Release pipeline" in `docs/05-release.md`). It chooses the next version from the commits since the
last release, and writes it with that version's section of the root `CHANGELOG.md`. Choosing the
version from the commits, rather than by hand, means a release can't forget a breaking change
whose commit was marked, and the notes list what each commit said when it was made. The cost is
that a commit with no mark, or a summary written carelessly, goes into the notes as it is: the
maintainer reads the section before committing it.

1. **The last release** is the highest version among the tags `v<major>.<minor>.<patch>` that
   `HEAD` reaches, from `git tag --list v* --merged HEAD` (GIT in `docs/specs.md`). A tag with a
   pre-release part, such as `v0.2.0-rc.1`, or any other name doesn't count, and neither does a
   release tag on another branch.
2. **The first release.** With no release tag, the version is the one in the root `Cargo.toml`,
   unchanged, and its section holds one line, `- The first version.`, as each module's first
   section does. The commits before it aren't listed, because the ones before `700d685` are
   Grimoire's (the maintainer's choice on 2026-12-11).
3. **The commits since it**, from
   `git log --no-merges --reverse -z --format=%H%n%B refs/tags/<tag>..HEAD --`, oldest first.
   Each message is read as a Conventional Commit (CONVENTIONAL-COMMITS in `docs/specs.md`):
   - `feat` goes under `### Features`, `fix` under `### Fixes`, and `perf` under
     `### Performance`; a commit marked breaking, by a `!` before the colon or a
     `BREAKING CHANGE:` or `BREAKING-CHANGE:` footer, goes under `### Breaking changes`, whatever
     its type. Types and scopes are read in any case, and the footers only in capitals.
   - Other types, such as `docs`, `test`, and `chore`, are left out unless they are marked
     breaking. Every commit scoped `xtask` or `claude` is left out, even a breaking one, because
     those scopes never change the published package (the maintainer's choice on 2026-12-11).
   - Each entry is the commit's summary as written, after its scope in bold, such as
     ``- **cli:** add `list` and `show` (M2.4)``, or the summary alone when there is no scope. A
     breaking change uses the text of its `BREAKING CHANGE:` footer instead, joined onto one line,
     when it has one.
   - A commit that isn't a Conventional Commit is left out, and named on standard error by its
     hash and first line, so the maintainer can add it to the section by hand.
4. **The version**, as "Versioning" in `docs/05-release.md` says (SEMVER in `docs/specs.md`):
   in 0.x, any breaking change raises the minor number, and a feature, a fix, or a performance
   change the patch number; from 1.0.0, a breaking change raises the major number, a feature the minor number, and a fix or a
   performance change the patch number. The numbers after the one raised go back to 0.
5. **The writing.** It replaces the version's string in `Cargo.toml`, leaving the rest of the
   file as it was, and runs `cargo update --workspace --offline`, so `Cargo.lock` follows by
   Cargo's own hand (CARGO-UPDATE in `docs/specs.md`). When that fails, it writes `Cargo.toml`
   back as it was. Then it adds the section before the first heading of level two in
   `CHANGELOG.md`, so the newest version comes first, or creates the file with a title and a
   line on where its sections come from. A first release leaves `Cargo.toml` and `Cargo.lock`
   alone. With `--dry-run`, it writes nothing.

It refuses, and writes nothing, when the version in `Cargo.toml` isn't the last release's, which
happens once it has run and its result isn't committed and tagged yet; when no commit since the
last release goes in the notes; or when `CHANGELOG.md` has the version's section already, by the
same reading of a heading that `release plan` uses. It reports every reason to refuse at once.

Its standard output holds only the section, in both modes, so the maintainer can read it or
paste it elsewhere. On standard error it names each commit it couldn't read, then the version
with the tag it follows and how many commits went into each section, and what it wrote. It exits
with code 0 when it chose a version, and wrote it unless `--dry-run` was given; 1 when it is
refused, or a file or Git can't be read, or a file can't be written; and 2 for a command line it
can't use: `--dry-run` given twice, or any other argument. Like the plan, it never reads a
symbolic link.

## Plan

Built in M5.1 as described here, in `xtask/src/release_plan.rs`.
`cargo xtask release plan --event <event> --ref <ref>` decides the run's mode and writes it for
the workflow. `<event>` is the name of the GitHub Actions event that started the run, and `<ref>`
its fully formed Git ref, as GitHub gives them in `GITHUB_EVENT_NAME` and `GITHUB_REF` (GHA-USES
in `docs/specs.md`):

| Mode | When | Publishes |
| --- | --- | --- |
| dry run | every pull request (`pull_request`, with any ref) and every push to `main` (`push` of `refs/heads/main`) | nothing |
| release | a pushed tag `v<version>` (`push` of `refs/tags/v<version>`) that matches the version in `Cargo.toml` and has a section in `CHANGELOG.md` | everything |
| refuse | a tag that doesn't match, a version with no section, a stale catalog index, or any other event or ref | nothing; the run fails |

It refuses what it doesn't know because a workflow that starts on an event the plan doesn't name,
such as `workflow_dispatch`, or on a push to another branch, is misconfigured. A failed run shows
that at once, where a guessed dry run would hide it, and only the exact tag form can ever publish.

- **The version** is `package.version` in the root `Cargo.toml`. Cargo already requires SemVer
  there, so the plan only checks that each character is one SemVer allows (ASCII letters,
  digits, `.`, `-`, and `+`), which keeps the `version` output on one line. A pre-release, such
  as `0.2.0-rc.1` with the tag `v0.2.0-rc.1`, is a release like any other.
- **The changelog's section** starts with the line `## <version>`, such as `## 0.1.0`, with
  nothing after the version but spaces, as each module's `CHANGELOG.md` writes its sections (the
  maintainer's choice on 2026-12-10). It needs at least one line of text before the next heading
  of level one or two, or the end of the file, because the GitHub Release will take its notes from it
  (M5.4); a heading of level three, such as `### Fixes`, is part of it. A missing
  `CHANGELOG.md`, no such section, an empty one, and two with the same heading are refused.
  `cargo xtask release prepare` writes the sections, under "Prepare" above. Only a release reads
  the changelog.
- **The catalog index is stale** when any of the files that `cargo xtask catalog` generates, the
  register, the index, and `src/modules.rs`, differs from what it would write. This is checked in
  every mode. Unlike `catalog --check`, it reads only the working tree, so a tag's checkout needs
  no Git history.

It reports every reason to refuse at once. Its standard output holds only the plan, as two
`name=value` lines, `mode` (`dry-run` or `release`) and `version`, so the workflow can append it
to `$GITHUB_OUTPUT` whole; what it says to people goes to standard error. It exits with code 0
when the run has a plan, 1 when the run is refused or a file can't be read, and 2 for a command
line it can't use: a missing or repeated `--event` or `--ref`, one with no value or a value that
isn't UTF-8, or any other argument. Like the catalog, it never reads a symbolic link.

## Build

Built in M5.2 as described here, in `xtask/src/release_build/`.
`cargo xtask release build --target <target> --out <dir>` builds the binary for one of the six
targets in ADR-0011's table, smoke-tests it, and writes its archive. The release workflow (M5.3)
runs it once for each target, on that target's runner
([`docs/03-platforms.md`](../03-platforms.md)):

1. It reads the version from the root `Cargo.toml`, as the plan does, and asks
   `cargo metadata --filter-platform <target>` for the packages that the binary compiles in:
   every normal dependency of `agenticforge`, however deep, and no dev or build dependency
   (CARGO-METADATA in `docs/specs.md`). Those packages go in the `NOTICE` file, below.
2. `cargo build --locked --profile dist --target <target>`, for the `agenticforge` binary alone,
   with Cargo's JSON messages, which give the binary's path. "Build profiles" in
   `docs/05-release.md` sets the `dist` profile (CARGO-PROFILES in `docs/specs.md`).
3. It stages the archive's files in `target/release-build/agenticforge-<version>-<target>/`,
   emptied first: the binary, `LICENSE`, Doctrina's license as `LICENSE-DOCTRINA`, `NOTICE`, and
   `README.md`. It copies only regular files, never through a symbolic link, and the copy keeps
   the binary's permissions, so the binary stays executable.
4. A smoke test of the staged binary, run in an empty folder,
   `target/release-build/smoke-<target>/`, so that it can't lean on the repository:
   - the first line of `agenticforge --version` is `agenticforge <version>`;
   - the first line of `agenticforge list` is `Rules:`;
   - on Linux, `agenticforge mcp doctrina` answers an `initialize` request, naming itself
     `doctrina`, and then a `tools/list` request with at least one tool, one message to a line.
5. The archive, in the `--out` folder, which it creates if needed:
   `agenticforge-<version>-<target>.tar.gz`, or `.zip` for Windows. Either one holds a single
   folder, `agenticforge-<version>-<target>/`, with the five files, so unpacking it puts nothing
   else in the current folder. The runner's `tar -czf` writes the `.tar.gz` (TAR in
   `docs/specs.md`). `xtask` writes the `.zip` itself, stored, without compression, because
   `cargobay-codec` 0.1.0 has no DEFLATE or ZIP, as `docs/02-dependency-policy.md` records. Each
   of its entries has the date 1980-01-01 00:00, the earliest that a ZIP holds, so the same files
   always give the same bytes (ZIP and CRC32 in `docs/specs.md`).
6. The report. Standard output holds three `name=value` lines, `archive`, the archive's file
   name, and `binary_size` and `archive_size`, in bytes, so that the workflow can append them to
   `$GITHUB_OUTPUT` whole; what it says to people goes to standard error. The workflow's size
   report, under "Dry run", adds the change from the latest release
   ([ADR-0014](../adr/0014-binary-size-tracked.md), the binary's size tracked).

It exits with code 0 when the archive is written, 1 when any step fails, and 2 for a command line
it can't use: a missing or repeated `--target` or `--out`, one with no value, a target that isn't
one of the six, an empty `--out`, or any other argument. A rerun replaces the staged files, the
smoke folder, and an archive of the same name.

### The `NOTICE` file

Section 4(d) of the Apache License 2.0 asks that a redistribution of a work with a `NOTICE` file
carry the attribution notices in it. The binary compiles in `cargobay-codec`, which has one
([ADR-0016](../adr/0016-cargobay-codec-for-json-and-toml.md), `cargobay-codec` for JSON and
TOML). So each archive carries a `NOTICE` that `release build` writes from what Cargo builds
(the maintainer's choice on 2026-12-11), rather than a copy kept by hand that a dependency
update could leave stale:

- Agenticforge's name and copyright, and which license covers which files: the Apache License
  2.0 in `LICENSE`, and the MIT License of Doctrina's rules and skills in `LICENSE-DOCTRINA`.
- Each package that the binary compiles in, sorted by name, with its version, its license, and
  its own `NOTICE` text unchanged, indented under it, or `none`. A package's `NOTICE` is the file
  in its source folder, the folder of its `manifest_path`, whose name starts with `NOTICE` in any
  case, such as `NOTICE` or `NOTICE.txt`.

It refuses to build when a package's license isn't exactly `Apache-2.0`, because the archive carries
the text of that license alone: a package under any other license, a Software Package Data Exchange
(SPDX) expression such as `MIT OR Apache-2.0` included, needs a decision first on how the archive
carries its license. It also refuses a source folder with more than one `NOTICE` file, and a
`NOTICE` file that is a symbolic link or isn't UTF-8. The repository keeps no `NOTICE` file of its
own, as chosen on 2026-12-06 (M2.1).

## Dry run

Built in M5.3 as described here, in `.github/workflows/release.yml`, and first run on GitHub on
2026-12-11, for a push to `main`; task M5.4 added the run's artifacts and the `checksums` job.
The workflow runs on every pull request to `main` and every push to `main`, and publishes
nothing. A pushed tag `v<version>` runs the same jobs, and in release mode the `publish` and
`publish (crates.io)` jobs under "Publish". The dry run has five kinds of job:

1. **`plan`**, on `ubuntu-24.04`, runs `cargo xtask release plan` with the run's event and ref
   and appends its output to `$GITHUB_OUTPUT`, so later jobs get the `mode` and the `version`. A
   refused plan fails the run before anything is built.
2. **`build (<target>)`**, one job for each of the six targets, on the runner that
   [`docs/03-platforms.md`](../03-platforms.md) names for it. Each runner has the target's OS and
   CPU, so the smoke test runs the binary natively. Each job installs the pinned toolchain and
   its target with rustup, runs `cargo xtask release build --target <target> --out dist`, and
   appends the three lines it prints to `$GITHUB_OUTPUT`. It keeps the archive as the run's
   artifact `archive-<target>`, with `actions/upload-artifact`, for seven days (GHA-ARTIFACTS in
   `docs/specs.md`). A failed target doesn't stop the others. Every step runs in Bash, which on
   Windows is the Bash of Git for Windows (GHA-USES in `docs/specs.md`), so one script serves all
   six targets.
3. **`size report`**, on `ubuntu-24.04`, writes one table to the run's summary: each target's
   binary and archive sizes in bytes, and the change in the binary's size from the latest
   release. Each build job sets an output named after its target, holding its row of the table,
   because a matrix's jobs overwrite an output that they share. The job fails when a row is
   missing, so the report never leaves a target out without saying so. It keeps the report as
   the artifact `size-report`, which a release's notes end with.
4. **`checksums`**, on `ubuntu-24.04`, with no token permissions, collects the six archives from
   the run's artifacts with `actions/download-artifact`, checks that they are six and that
   nothing else came with them, and writes `SHA256SUMS` with `sha256sum`, one line for each
   archive, in the byte order of the file names. It keeps the file as the artifact `SHA256SUMS`.
   The dry run writes it too, so the collection that a release relies on runs on every pull
   request first (the maintainer's choice on 2026-12-13).
5. **`package`**, on `ubuntu-24.04`, added in M5.5, packages the crate as crates.io would get it
   (CARGO-PUBLISH in `docs/specs.md`), so a release isn't the first to find a crate that
   crates.io would refuse:
   - `cargo publish --dry-run --locked` packages the crate, builds it from the package's own
     files, and uploads nothing.
   - `cargo package --list --locked` must list only files in `src/` and `catalog/`, the files that
     Cargo adds (`Cargo.toml`, `Cargo.toml.orig`, `Cargo.lock`, and `.cargo_vcs_info.json`), and
     the two root files that `include` in `Cargo.toml` names, `LICENSE` and `README.md`
     ([ADR-0009](../adr/0009-one-published-package.md), one published package). It must also hold
     `Cargo.toml`, `Cargo.lock`, `LICENSE`, `README.md`, `src/lib.rs`, and Doctrina's license,
     `catalog/doctrina/LICENSE`.
   - `cargo package --locked --no-verify` writes `target/package/agenticforge-<version>.crate`,
     whose size must be at most 10 MiB, crates.io's default limit. The job writes the size to the
     run's summary.

   The package leaves out `tests/` and `xtask/`, and the library's unit tests read fixtures from
   `tests/fixtures/formats/` and the module templates from `xtask/templates/`, so the tests run
   from the repository only: `cargo test` doesn't compile from the published crate (the
   maintainer's choice on 2026-12-13). The integration tests in `tests/` aren't in the package
   either, and Cargo warns about each of them, without failing.

### The change from the latest release

The latest release is the one GitHub marks **Latest**: the most recent published release that
isn't a pre-release, unless the maintainer marks another one (GH-CLI in `docs/specs.md`). So a
pre-release, such as the one task M5.4 tests with, is never the base of the comparison. Each
build job:

1. asks for that release's tag with `gh release list`, using the run's `GITHUB_TOKEN`, which can
   read the repository's contents;
2. looks among the release's assets for its own target's archive,
   `agenticforge-<version>-<target>.tar.gz` or `.zip`, whatever the version, and downloads it into
   `target/latest-release/`;
3. unpacks it with the tool that reads its format on that runner: `tar -xzf` for a `.tar.gz` on
   Linux and macOS (TAR), and PowerShell's `Expand-Archive` for a `.zip` on Windows
   (PWSH-ARCHIVE);
4. measures the binary in the archive's one folder, and gives the change in bytes and in
   percent, to a tenth rounded toward zero, such as `+100872 (+4.2%) from v0.1.0`.

When no release is marked **Latest**, the row says `no release yet`, and when that release has
no archive for the target, `no archive in <tag>`. Measuring the binary inside the archive gives
the size that ADR-0014 tracks, without adding a file of sizes to each release; it costs one
download of the target's archive, about 1 MB, in each build job. A size never fails a job, as
ADR-0014 decides. A request to GitHub that fails does fail the job, so the report never shows a
change it couldn't measure; a rerun of the job repeats the request.

## Publish

Built in M5.4 as described here, in `release.yml`, with step 7 added in M5.5; not yet run on
GitHub. Only a release runs these steps: a push of a tag `v<version>` that `release plan`
accepts.

1. The `plan` job runs `cargo xtask release notes` (`docs/subsystems/xtask.md`), which prints the
   version's section of `CHANGELOG.md` without its heading, and keeps the text as the artifact
   `release-notes`. It reads the section by the rule that the plan has just checked.
2. The `publish` job runs on `ubuntu-24.04` once `checksums` and `size report` passed, with the
   token permissions `contents: write`, which creates the release, `id-token: write`, which
   Sigstore's signature needs, and `attestations: write`, which stores the attestation and reads
   it back (ATTEST in `docs/specs.md`). It has no checkout, so it runs no code from the
   repository. It collects the six archives, `SHA256SUMS`, the notes, and the size report, checks
   that the archives and `SHA256SUMS` are seven files, and runs `sha256sum -c SHA256SUMS`.
3. `actions/attest` makes one SLSA build provenance attestation (a signed statement of which
   workflow run built which files) that names all seven files. The repository is public, so
   Sigstore's public instance signs it.
4. The notes are the changelog's section, then the size report
   ([ADR-0014](../adr/0014-binary-size-tracked.md)).
5. The GitHub CLI creates the release as a draft, with
   `gh release create v<version> --verify-tag --draft`, the title `Agenticforge v<version>`, the
   notes, and the seven files (GH-CLI in `docs/specs.md`). A version with a pre-release part,
   such as `0.2.0-rc.1`, gets `--prerelease`, so GitHub never marks it **Latest**, and the next
   dry run's size report doesn't compare with it.
6. It downloads the draft's files into a new folder, and checks them: the same seven names,
   a `SHA256SUMS` identical byte for byte to the one the `checksums` job wrote,
   `sha256sum -c SHA256SUMS`, and `gh attestation verify <file> --repo jabbott-iii/Agenticforge`
   for each file. These are the checks a user runs. Only then does
   `gh release edit v<version> --draft=false` publish the release.
7. Once the release is published, and the dry run's `package` job passed, the
   `publish (crates.io)` job publishes the crate through trusted publishing (CRATES-TP in
   `docs/specs.md`). It has the token permissions `contents: read`, for its checkout, and
   `id-token: write`, which the token exchange needs, and nothing that writes to the repository.
   It checks out the tag, installs the pinned toolchain, gets a token from
   `rust-lang/crates-io-auth-action`, and runs `cargo publish --locked` with the token in
   `CARGO_REGISTRY_TOKEN`. The token lasts 30 minutes, and the action revokes it when the job
   ends. The trusted publisher that the maintainer adds on crates.io names
   `jabbott-iii/Agenticforge` and `release.yml`, with no environment.

crates.io lets a crate use trusted publishing only after its first version was published with an
API token. So no special case in the job handles the first version, and the first release run's
`publish (crates.io)` job fails. The maintainer then publishes that version by hand, from the
tag, with an API token, adds the trusted publisher, and revokes the token; every later release
publishes through the job (the maintainer's choice on 2026-12-13; "Maintainer steps" in
`docs/05-release.md`). crates.io never takes a version twice, so the failed job isn't rerun. The
crate is published after the GitHub Release, so a release whose files fail their checks leaves no
crate behind; a crate that fails to publish leaves the GitHub Release in place, and a rerun of the
job publishes it.

The release starts as a draft because GitHub's immutable releases lock a release's files and tag
once it is published, and GitHub recommends a draft that gets every file before it is published
(ATTEST). A draft's files can still change, so step 6 checks them as GitHub serves them, and a
draft that fails stays a draft. `gh release download` and `gh release edit` find a draft by its
tag and take the first one they find, so step 5 refuses to make a draft while a release or a
draft for the tag exists. After a failed run, the maintainer deletes the draft it left, then
reruns the `publish` job. The run's artifacts last seven days, so a rerun within that time needs
no new build.

## Channels

Planned in M6, each after the GitHub Release exists:

| Channel | What the job does | Task |
| --- | --- | --- |
| Docker | Builds `ghcr.io/jabbott-iii/agenticforge` for `linux/amd64` and `linux/arm64` from a `Dockerfile` that is `FROM scratch` and only copies the two Linux binaries and the licenses, pushes it, and attests its digest | M6.1 |
| Homebrew | Writes `Formula/agenticforge.rb` with the macOS and Linux archives' URLs and SHA-256 hashes, and pushes it to `jabbott-iii/homebrew-tap` | M6.2 |
| Scoop | Writes `bucket/agenticforge.json` with the Windows archives' URLs and hashes for `64bit` and `arm64`, and pushes it to `jabbott-iii/scoop-bucket` | M6.3 |
| winget | Writes the version, locale, and installer manifests for `jabbott-iii.Agenticforge` (a zip with a portable executable), for a pull request to `microsoft/winget-pkgs` | M6.4 |
| apt | Builds `agenticforge_<version>_amd64.deb` and `_arm64.deb`, regenerates the repository's `Packages` and `Release` files, signs `Release` with GnuPG, and publishes the repository on GitHub Pages | M6.5 |

Each channel task checks its format in `docs/specs.md` first, and decides how the job gets write
access to the other repository, with the maintainer, as `docs/05-release.md` lists.

## Invariants

1. Nothing is published outside release mode.
2. Every channel ships bytes identical to the binary in the GitHub Release's archive for that
   target.
3. The version is the same in `Cargo.toml`, the tag, `--version`, the archives, and every
   channel's manifest.
4. Every archive and package carries `LICENSE` and Doctrina's license.
5. The image contains only the binary and the licenses.
6. After the first release, each release's version follows from the Conventional Commits since
   the last one, as "Versioning" in `docs/05-release.md` says, and `CHANGELOG.md` has exactly one
   section for every release's version.
7. The published crate holds only `src/`, `catalog/`, `LICENSE`, `README.md`, and the files that
   Cargo adds, with both licenses among them, and is at most 10 MiB.

## Tests

| Invariant | Test |
| --- | --- |
| 1 | unit tests of `release plan` for every event and ref, in `xtask/src/release_plan.rs`, the dry run on every pull request, and the `publish` job's condition, the plan's `mode` of `release` (M5.1, M5.3, M5.4) |
| 2 | step 6 of "Publish", which checks every file of the draft against `SHA256SUMS` and its attestation before the release is published (M5.4), and a `release verify` step that compares the binary in every package with the archive's, byte for byte (M6.1 to M6.5) |
| 3 | unit tests of each manifest writer (M6.2 to M6.5), and of the plan's version check: a tag that isn't `v<version>`, a changelog with no usable section, and a version that SemVer doesn't allow (M5.1) |
| 4 | unit tests of `release build` in `xtask/src/release_build/tests.rs` that list every file and its contents in the staged folder and in a `.zip`, and run the system's `tar` on a staged folder and list the archive (M5.2); and unit tests of the package writer (M6.5) |
| 5 | an image check that lists every file in the image's layers (M6.1) |
| 6 | unit tests of `release prepare` in `xtask/src/release_prepare/tests.rs`, on real Git repositories: the version for each kind of commit in 0.x and from 1.0.0, the first release, which tags count, the exact files written, a second run refused, and `cargo update` failing; and the unit tests of the commit reader in `xtask/src/release_prepare/commit.rs` (M5.6). `release plan` refuses a release whose section is missing, empty, or repeated (M5.1) |
| 7 | the dry run's `package` job, on every pull request and push to `main`, which also builds the crate from its package (M5.5) |
