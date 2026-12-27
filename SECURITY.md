# Security policy

## Reporting a vulnerability

Report it privately, with GitHub's form:
<https://github.com/jabbott-iii/Agenticforge/security/advisories/new>.

- Don't describe it in a public issue, pull request, or discussion.
- The form needs a signed-in GitHub account. It opens a private security advisory: a page about
  the problem that only you, the maintainer, and the people the maintainer adds to it can see.
- Say which version of Agenticforge you used (`agenticforge --version`, or the commit if you built
  it from a checkout), how you installed it, and your operating system. Name the client and the
  entry involved, if any. A client is an AI coding assistant that reads the files Agenticforge
  writes, such as Claude Code. An entry is a rule, skill, agent, or Model Context Protocol (MCP)
  server that Agenticforge installs.
- Give the steps to reproduce the problem, or a proof of concept (a small demonstration of it),
  and its impact. The form also asks for a summary.
- Test only on your own machines, projects, and data. Never try a problem out on someone else's
  project or machine.
- Keep the details private until the advisory is published.

**Without a GitHub account.** The form needs an account, and so does opening an issue. If you
can't use one, ask someone who has an account to open an issue for you with the "Ask for a
private contact" form, at <https://github.com/jabbott-iii/Agenticforge/issues/new/choose>.

That issue is public. It asks the maintainer for a private channel, so it must say nothing about
the problem itself: no description, no affected version, and no proof of concept.

## What to expect

Agenticforge has one maintainer, who handles every report.

- **Acknowledgment within 7 days**, in the advisory.
- **Updates in the advisory**, as comments you can reply to.
- **No fixed deadline for the fix.** It depends on the problem, and one person does the work.
- **Publication when the fix is released:** the advisory is published once a release with the fix
  is out.

## What happens to a report

These are the steps as GitHub documents them, except step 4, which is Agenticforge's own:

1. **Triage.** The report arrives as a proposed advisory. GitHub adds you to it as a collaborator
   and credits you.
2. **Accept or close.** The maintainer accepts it as a draft advisory, which is still private, or
   closes it with a comment that says why.
3. **Fix.** The fix is made in a temporary private fork that GitHub creates for the advisory, where
   you can review and test it. GitHub runs no continuous integration (CI), the automatic builds
   and tests, in that fork.
4. **Release.**
   - The commit that brings the fix to `main` names the advisory's GHSA ID (its GitHub Security
     Advisory ID, `GHSA-xxxx-xxxx-xxxx`) in its first line.
   - From task M5.6, `cargo xtask release prepare` will write each release's section of
     `CHANGELOG.md` from the commit messages, and the release notes will come from that section,
     so they name the advisory.
   - Before the release, the maintainer checks that its `CHANGELOG.md` section names the GHSA ID.
5. **CVE.** A CVE ID is the standard public identifier of a vulnerability (CVE stands for Common
   Vulnerabilities and Exposures). The maintainer can request one through GitHub, which is a CVE
   Numbering Authority, an organization allowed to assign CVE IDs. GitHub usually reviews a
   request within 72 hours, and publishes the CVE after the advisory.
6. **Credit.** Everyone credited is invited to accept. Your username appears in the published
   advisory only if you accept, so you can decline.
7. **Publication.** Once the release with the fix is out, the maintainer publishes the advisory,
   and GitHub deletes the temporary fork. Anyone can then read the advisory and the accepted
   credits; only its collaborators can see the discussion. GitHub reviews a published advisory
   for the GitHub Advisory Database, which can take up to 72 hours. GitHub may then send
   Dependabot alerts, GitHub's alerts to repositories that depend on an affected package.

## Which packages an advisory names

An advisory lists each affected package, with its affected and patched versions, in the
ecosystems (package registries) that the GitHub Advisory Database supports. For Agenticforge,
that is one package: `agenticforge` on crates.io, Rust's package registry, from its first
publish (task M5.5). The agents, MCP servers, and copies of Doctrina's rules and skills that
Agenticforge installs are built into that one binary, so an advisory about any of them names
`agenticforge` too.

The database has no ecosystem for GitHub's release archives, Homebrew, Scoop, winget, apt, or
container images. Whichever way you installed Agenticforge, don't count on a Dependabot alert to
tell you about a fix. The release notes of the release with the fix name the advisory (step 4
above). To hear about fixes, watch the repository's releases (**Watch**, then **Custom**, then
**Releases**), or check <https://github.com/jabbott-iii/Agenticforge/security/advisories>.

## Supported versions

Only the latest release gets security fixes. A fix ships in a new release; a published release is
never changed.

- **The `agenticforge` binary:** upgrade to the release with the fix. The MCP servers run inside
  the binary, as `agenticforge mcp <name>`, so upgrading it fixes them too.
- **Files Agenticforge installed in a project:** upgrading the binary doesn't change them. From
  task M3.2, `agenticforge update` will bring them to the versions in the binary. Until you run
  it, the project keeps the old files.

<!-- before-first-release: delete everything from this line to the closing /before-first-release line before the first release, when task M6.6 writes the supported versions here (docs/roadmap.md). -->
**No release exists yet.** Until the first one, report problems in the `main` branch.
<!-- /before-first-release -->

## Scope

In scope:

- the `agenticforge` binary and its library, including the MCP runtime and servers it runs, and
  the code that reads and writes files in a user's project;
- `xtask`, the repository's own checks and release commands, and the workflows under `.github/`
  that check, build, and will publish Agenticforge;
- the agents and MCP servers that Agenticforge carries as modules, under `catalog/agents/` and
  `catalog/mcp-servers/` (the format from task M4.3; the first modules from M4.4), and the way it
  installs Doctrina's rules and skills;
- the release files, from the first release: the archives, `SHA256SUMS`, and attestations (signed
  statements about how a file was built); the crates.io package; the container image
  `ghcr.io/jabbott-iii/agenticforge`; the Homebrew formula; the Scoop and winget manifests; and
  the `.deb` packages and the signed apt repository.

Report these elsewhere:

- **The text of Doctrina's rules and skills**, such as an instruction that would lead an agent to
  do harm: to [Doctrina](https://github.com/jabbott-iii/Doctrina/security/policy), through its
  own security policy. If Agenticforge installs one in a way that gives it more reach than it
  should have, report that here.
- **`cargobay-codec`**, the crate that reads and writes JSON and TOML for Agenticforge: to
  [Cargobay](https://github.com/jabbott-iii/Cargobay/security/policy), through its own security
  policy. If Agenticforge ships an affected version, or uses the crate in a way that exposes its
  users, report that here as well.
- **The Rust toolchain and standard library:** to the Rust project, through its own security
  policy.
- **Client tools**, such as Claude Code, OpenAI Codex, Cursor, Antigravity, and GitHub Copilot: to
  their vendors.
- **What a client does with a file Agenticforge wrote** is the client's behavior, so it goes to
  the client's vendor, unless Agenticforge wrote the wrong thing. If Agenticforge writes outside
  the project root, follows a symbolic link, or replaces a file it didn't write without asking,
  report it here.

## Threat model

"Threats across parts" in the architecture,
<https://github.com/jabbott-iii/Agenticforge/blob/main/docs/01-architecture.md#threats-across-parts>,
lists what Agenticforge defends against and where. Each part's spec, in
<https://github.com/jabbott-iii/Agenticforge/tree/main/docs/subsystems>, has its own details, and
the decision record on root-confined writes,
<https://github.com/jabbott-iii/Agenticforge/blob/main/docs/adr/0010-writes-confined-to-the-project-root.md>,
describes the gap it knows about. A report that a documented gap is worse than described is in
scope.
