# 03 — Platforms

Agenticforge runs on Linux, macOS, and Windows, on both x86-64 and ARM64
([ADR-0011](adr/0011-targets-and-channels.md), targets and channels). Nothing is built yet;
`docs/roadmap.md` holds the status.

## Supported targets

| Target | OS and CPU | Runner that builds and tests it | Notes |
| --- | --- | --- | --- |
| `x86_64-unknown-linux-musl` | Linux, x86-64 | `ubuntu-24.04` | Statically linked with the musl that Rust's toolchain bundles, so it runs on any Linux distribution and in an image built `FROM scratch` |
| `aarch64-unknown-linux-musl` | Linux, ARM64 | `ubuntu-24.04-arm` | As above |
| `x86_64-apple-darwin` | macOS, Intel | `macos-15-intel` | |
| `aarch64-apple-darwin` | macOS, Apple silicon | `macos-15` | |
| `x86_64-pc-windows-msvc` | Windows, x86-64 | `windows-2025` | Built with the Microsoft C++ build tools on the runner |
| `aarch64-pc-windows-msvc` | Windows, ARM64 | `windows-11-arm` | |

Each runner label was checked against GitHub's list of hosted runners on 2026-12-04, and again
on 2026-12-11 for the release dry run in `.github/workflows/release.yml` (task M5.3), with
each image's README (`docs/specs.md`, RUNNERS).

## Order of development

Work moves through the environments in this order:

1. **Linux**, where local work and agent sessions run.
2. **macOS and Windows**, in CI after a push, once task M1.7 adds them. A change that touches
   paths, line endings, or file permissions isn't done until both pass.
3. **GitHub itself**, for the workflows, the releases, and the channels (milestones M5 and M6).

## What each platform needs

- **Linux:** nothing beyond the binary. The musl targets are statically linked.
- **macOS:** nothing beyond the binary. The binaries aren't notarized by Apple, so a downloaded
  archive may be quarantined by Gatekeeper; Homebrew installs avoid this. Signing is in the
  backlog, with its trigger.
- **Windows:** nothing beyond the binary. Paths are written with `/` in configuration files and
  joined with the platform's separator on disk. The binaries aren't signed, so SmartScreen may warn
  about a direct download; Scoop and winget installs avoid this.

## Invariants tested on every platform

Each of these is checked by the tests in CI on all three operating systems, from the task named:

| Invariant | Task |
| --- | --- |
| Every write stays inside the project root, and a symbolic link in any part of a path stops the operation before anything is written | M2.5 |
| Files are written with `\n` line endings and keep the text of the catalog byte for byte | M2.7 |
| A path that differs only in case from an existing one is reported, because macOS and Windows file systems usually ignore case | M2.5 |
| Paths in configuration files use `/` on every platform | M4.6: an MCP server's entry holds no path, only `agenticforge mcp <name>` and, for Cursor, `${workspaceFolder}`, which Cursor expands; the record's paths use `/` (M2.7) |
| `agenticforge mcp <name>` writes only `\n`-terminated messages, with no `\r` added on Windows, and reads messages ended by `\n` or `\r\n` | M4.2; through the built binary, M4.4 |
| The binary needs no files outside itself | M5.2: `cargo xtask release build` runs its smoke test on the staged binary in an empty folder; on all three operating systems in the release dry run, M5.3, once it runs on GitHub |
