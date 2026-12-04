# ADR-0003 — License under the Apache License 2.0 only

- **Status:** Accepted (the user's answer on 2026-12-03: "Just use apache-2 license")
- **Date:** 2026-12-03

## Context

Grimoire was dual-licensed `MIT OR Apache-2.0`, with `LICENSE-MIT` and `LICENSE-APACHE` at the
root. Doctrina, whose rules and skills Agenticforge embeds
([ADR-0006](0006-embedded-doctrina.md)), is under the MIT License, copyright 2026 Joseph Abbott
III. The MIT License requires its copyright notice and permission notice to be included in all
copies or substantial portions of the work.

Doctrina offers a skill, `apply-apache-license`, that puts a project under the Apache License 2.0
and keeps a `NOTICE` of third-party software. This repository hadn't adopted it on 2026-12-03.

## Decision

**Decision** (the user chose Apache-2.0 alone on 2026-12-03):

1. Agenticforge's own code and text are licensed under the Apache License 2.0 only. The manifests
   say `license = "Apache-2.0"`, and the root holds one `LICENSE` with the license's standard
   text.
2. The embedded copy of Doctrina keeps its own MIT License. `catalog/doctrina/LICENSE` holds
   Doctrina's license file as `cargo xtask sync-doctrina` copies it, and every release archive,
   package, and image carries that file too.
3. Task M1.2 adopts Doctrina's `apply-apache-license` skill, and task M1.4 applies it.

## Consequences

- Good: one license for everything Agenticforge writes.
- Good: users who copy a Doctrina rule into a project receive it under Doctrina's MIT License,
  the same terms as from Doctrina itself.
- Bad: the release and packaging tasks must ship two license texts, and must say which files
  each covers.
- Follow-up: M1.4 removes `LICENSE-MIT` and sets the manifests; M2.1 copies Doctrina's license;
  M5.2 and M6.1 to M6.5 include it in every package.

## Alternatives considered

- **Keep `MIT OR Apache-2.0`.** Rejected by the user.
- **Relicense the embedded Doctrina text under Apache-2.0.** Not decided here: only Doctrina's
  copyright holder can do that, in Doctrina.

## Revisit when

Doctrina changes its license, or a channel rejects a package that carries two licenses.
