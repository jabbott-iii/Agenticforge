<p align="center"><a href="https://jabbott.dev/Doctrina/"><img src="https://github.com/jabbott-iii/Doctrina/raw/1f21b083548f1e26b11ade42908654e72549abd6/site/assets/img/banner.png"
  width="1280" alt="Doctrina's website: rules, skills, and courses for LLM coding agents"></a></p>

# Doctrina

Doctrina holds rules and skills for large language model (LLM) coding agents, shared across
repositories. None names a particular project. The details that differ between repositories go
in a **Project details** section at the top of each rule, which each repository fills in when it
adopts the rule. A skill has no details of its own: it uses the values of the rules it relies on.

[Doctrina's website](https://jabbott.dev/Doctrina/) describes every rule and skill and hosts
Doctrina's courses. "Website," at the end of this README, explains how it is built.

## Rules

- [`rules/writing.md`](rules/writing.md): spelling, grammar, numbers and units, technical writing
  for an audience from students to senior engineers, and a check to run before finishing. It
  covers all prose in a repository, including code comments and commit messages.
- [`rules/web-front-end.md`](rules/web-front-end.md): how to build a website or web app as a senior
  front-end developer, covering semantic HTML, CSS that meets the Web Content Accessibility
  Guidelines (WCAG) 2.2 at level AA, progressively enhanced JavaScript, languages and right-to-left
  layout, security and privacy, performance budgets, hosting limits, and the checks to run in the
  browser. It relies on `writing.md` for page text and YAML checks, so adopt both.
- [`rules/commits.md`](rules/commits.md): copy-ready commit messages, how much Git the LLM may run,
  one change per commit, the Conventional Commits format, and pull request descriptions, with no
  attribution lines. It relies on `writing.md` for the text of each message, so adopt both.
- [`rules/dependencies.md`](rules/dependencies.md): how to build with no third-party code.
  Packages come only from the accounts a repository names as its own, checked by their owners on
  the registry and where their source lives. A third-party package is allowed only when it can't
  be avoided, because the platform, a closed format, a law or contract, or security requires it,
  and only after the user approves it. It covers what counts as a dependency, from the packages
  other packages bring in to continuous integration (CI) actions and copied code, the order to
  look for a solution in, what to tell the user when asking, updates, and the dependencies a
  repository already has. Set each language rule's **Dependency policy** to point to it. It
  relies on `writing.md`, so adopt both.
- [`rules/testing.md`](rules/testing.md): how to test as strictly as the code allows. It covers
  never weakening a test to make it pass, covering every line and branch, mutation testing to
  check that the tests catch changes, exact and deterministic tests, performance budgets that
  fail the build, security tests with hostile input and fuzzing, required checks in CI, and a
  diff check for new skips and removed assertions. It relies on `writing.md` and on the language
  rules' test commands, and on `dependencies.md` for test tools where that rule is adopted.
- [`rules/pair-programming.md`](rules/pair-programming.md): how to work with the user as a pair, in
  which you write the code or draft the material, and they review it and make the calls that are
  theirs. It covers reading before you write, saying the plan first, asking before the decisions
  that are the user's, pushing back with reasons, small steps checked one at a time, fixing causes
  instead of silencing tools, focused changes, explanations at the depth the user wants, a review of
  your own diff, and an honest report. The other rules add what their own work needs: the changes
  listed in each one's "Decisions that are the user's" section, and the checks and warnings in each
  language rule's "Making a change" section. It relies on `writing.md`, so adopt both.
- [`rules/rust.md`](rules/rust.md): how to write Rust as a senior engineer, covering type design,
  ownership, errors, text for users and its translations, hostile input, concurrency, `unsafe`,
  public APIs, tests, lints, and dependencies. Its documentation section covers doc comments and
  crate docs for docs.rs, a tested README for each crate on crates.io, and the docs.rs and crates.io
  metadata. It relies on `writing.md` for doc comments and error messages, so adopt both.
- [`rules/c.md`](rules/c.md): how to write C as a senior engineer, covering what each standard from
  C99 to C23 adds and which compilers support it, type design, memory ownership and cleanup,
  strings and buffers, undefined behavior and integer traps, errors and `errno`, files, processes,
  and signals, threads, text for users and its translations through gettext, hostile input and
  fuzzing, portability and freestanding code, headers and application binary interface (ABI)
  compatibility, header comments and library READMEs, tests under the sanitizers, warnings and
  hardening flags, and builds. It relies on `writing.md` for comments and error messages, so adopt
  both.
- [`rules/cpp.md`](rules/cpp.md): how to write C++ as a senior engineer, covering what each
  standard from C++11 to C++26 adds and how to check that every compiler and standard library has
  it, type design and the rule of zero, ownership through destructors and smart pointers, the
  lifetimes of references, views, and iterators, undefined behavior and integer traps, exceptions
  and `std::expected`, files and processes, threads and coroutines, text for users and its
  translations, locales, hostile input and fuzzing, portability and freestanding code, headers,
  modules, and ABI compatibility, header comments and library READMEs, tests under the sanitizers
  and the standard library's checked modes, warnings and hardening flags, performance, and builds.
  It relies on `writing.md` for comments and error messages, so adopt both. C code in the same
  repository follows `c.md`.
- [`rules/kotlin.md`](rules/kotlin.md): how to write Kotlin as a senior engineer, covering type
  design, null safety, errors, coroutines and Flow, text for users and its translations, hostile
  input, Java and platform interop, binary compatibility, KDoc and Dokka docs, module READMEs,
  tests, lints, and Gradle builds. It relies on `writing.md` for KDoc and error messages, so adopt
  both.
- [`rules/java.md`](rules/java.md): how to write Java as a senior engineer, covering the features
  each release adds and compiling with `--release`, records and sealed types, nulls, traps such as
  boxed `==` and `BigDecimal.equals`, exceptions and interrupts, logging, `java.time` and money,
  files and processes, virtual threads and other concurrency, text for users and its translations,
  untrusted input, including XML external entities and deserialization, the FFM API and JNI, public
  APIs and binary compatibility, Javadoc with snippets, READMEs and Maven Central metadata, JUnit
  tests, lints, and Gradle and Maven builds. It relies on `writing.md` for Javadoc and error
  messages, so adopt both.
- [`rules/android.md`](rules/android.md): how to build Android apps with Jetpack Compose as a senior
  mobile developer, covering app architecture, Compose state and performance, adaptive layouts,
  accessibility, translations, lifecycle and process death, background work, Room migrations,
  security and privacy, tests, and release builds. It relies on `kotlin.md` for the language and on
  `writing.md` for strings, so adopt all three.
- [`rules/kotlin-multiplatform.md`](rules/kotlin-multiplatform.md): how to share Kotlin code between
  Android and iOS as a senior mobile developer, covering what to share, source sets and targets,
  common-code limits, platform APIs, the API that Swift sees, coroutines across platforms, the Xcode
  toolchain, and tests on every target. Its Compose Multiplatform section covers shared UI: setup
  and entry points, shared resources, iOS behavior and look, native views, accessibility, iOS
  performance, previews, and UI tests. It relies on `kotlin.md`, `android.md`, `swift.md`, and
  `writing.md`, so adopt all five.
- [`rules/swift.md`](rules/swift.md): how to write Swift and SwiftUI as a senior mobile developer,
  covering type design, optionals and errors, memory, strict concurrency, SwiftUI state and
  identity, layout, accessibility, localization, persistence, security and privacy, Kotlin
  Multiplatform interop, tests, and release. It relies on `writing.md` for doc comments and strings,
  so adopt both.
- [`rules/flutter.md`](rules/flutter.md): how to build cross-platform mobile apps with Dart and
  Flutter as a senior mobile developer, covering Dart types, errors, and isolates, widgets and
  `build`, layout and performance, state management, navigation, platform adaptation, accessibility,
  localization, platform channels, data and security, tests, and release. It relies on `writing.md`,
  and on `android.md`, `kotlin.md`, and `swift.md` for native code, so adopt those that apply.
- [`rules/lua.md`](rules/lua.md): how to write Lua as a senior engineer, covering the differences
  between Lua 5.1, 5.4, 5.5, and LuaJIT, locals and modules, tables and strings, numbers, errors and
  cleanup, metatables, coroutines inside a host's event loop, performance, text for users and its
  translations, untrusted input, sandboxing code the program didn't ship, the C API and LuaJIT's
  FFI, LuaCATS or LDoc docs, rockspecs, tests on every supported version, and lints. It relies on
  `writing.md` for doc comments and error messages, so adopt both.
- [`rules/python.md`](rules/python.md): how to write Python as a senior engineer, covering the
  features each version adds, type hints and data design, traps such as mutable default arguments
  and late-binding closures, exceptions, files and encodings, logging, time and money, text for
  users and its translations through gettext, untrusted input, threads, processes, and `asyncio`,
  native code, public APIs, docstrings, READMEs and metadata for the Python Package Index (PyPI),
  tests with pytest, lints and type checking, and packaging with `pyproject.toml` and lock files. It
  relies on `writing.md` for docstrings and error messages, so adopt both.
- [`rules/typescript.md`](rules/typescript.md): how to write TypeScript and JavaScript as a senior
  engineer, on Node.js, in browsers, or both, covering runtimes and ES modules, Node.js running
  `.ts` files directly, strict compiler options, type design, traps such as the default sort order
  and the limits of `number`, errors and unhandled promises, logging, async code and cancellation,
  text for users and its translations through `Intl`, untrusted input and prototype pollution,
  native addons, public APIs and the `exports` field, doc comments, READMEs and metadata for npm,
  tests, linting with type information, and dependencies and install scripts. It relies on
  `writing.md` for doc comments and error messages, so adopt both. Code that runs in web pages also
  follows `web-front-end.md`.
- [`rules/php.md`](rules/php.md): how to write PHP as a senior engineer, covering what each version
  from 8.0 to 8.6 adds, strict types and type design, traps such as loose comparison and array
  keys that change type, exceptions and the built-in functions that return `false`, files,
  processes, and timeouts, logging through PSR-3 (the PHP Standards Recommendation for loggers),
  time and money, text for users and its translations, and untrusted input, from escaping in
  templates and SQL parameters to `unserialize`, uploads, and sessions. It also covers state that
  outlives a request in worker runtimes, database migrations, extensions and the foreign function
  interface (FFI), public APIs and named arguments, docblocks, READMEs and Composer metadata for
  Packagist, PHPUnit tests, static analysis and its baseline, and Composer dependencies. It relies
  on `writing.md` for docblocks and error messages, so adopt both. The HTML that templates write
  also follows `web-front-end.md`.
- [`rules/go.md`](rules/go.md): how to write Go as a senior engineer, covering what each release
  from 1.18 to 1.27 adds and how the `go` line in `go.mod` changes the language, package and type
  design, traps such as typed nil errors, shared slice arrays, and silent integer wraparound,
  errors and wrapping, contexts and timeouts, goroutines with owners, channels, and the race
  detector, files, processes, and HTTP, `log/slog`, time and money, text for users and its
  translations, and untrusted input. It also covers cgo and `unsafe`, profiling, public APIs and
  module versions, doc comments, examples, and READMEs for pkg.go.dev, table-driven and fuzz
  tests, lints and their suppressions, modules and `govulncheck`, and release builds. It relies on
  `writing.md` for doc comments and error messages, so adopt both.
- [`rules/csharp.md`](rules/csharp.md): how to write C# on .NET as a senior engineer, covering what
  each C# version from 8 to 15 adds and which .NET releases are supported, nullable reference
  types and type design, traps such as LINQ's deferred execution and record equality with
  collections, exceptions, `async` code and cancellation, locks and dependency injection
  lifetimes, disposal and `HttpClient`, logging with message templates, time and money, culture
  and text for users, and untrusted input. It also covers P/Invoke, `unsafe` code, and Native AOT,
  performance, public APIs and binary compatibility, XML doc comments, READMEs and metadata for
  NuGet packages, tests, analyzers and their suppressions, and central package management, lock
  files, and NuGet's audit. It relies on `writing.md` for doc comments and error messages, so
  adopt both. The HTML that Razor and Blazor write also follows `web-front-end.md`.
- [`rules/ruby.md`](rules/ruby.md): how to write Ruby as a senior engineer, covering what each
  version from 2.7 to 4.0 adds and which are maintained, bundled gems, object design and `Data`,
  traps such as shared default objects, truthiness, and frozen strings, exceptions and `rescue`,
  files and commands without a shell, logging, time and money, text for users and its translations
  through the i18n gem, and untrusted input, from Active Record placeholders and ERB escaping to
  `Marshal`, YAML, and regular expressions anchored with `\A` and `\z`. It also covers threads,
  forked processes, and background jobs, migrations, native extensions, YJIT, public APIs and
  deprecations, YARD docs, gem READMEs and gemspec metadata, tests, RuboCop and its suppressions,
  and Bundler's lock file, checksums, and audit. It relies on `writing.md` for doc comments and
  error messages, so adopt both. The HTML that templates write also follows `web-front-end.md`.
- [`rules/perl.md`](rules/perl.md): how to write Perl 5 as a senior engineer, covering what each
  version from 5.10 to 5.44 adds, `use v5.xx` and its feature bundles, experimental features,
  packages and object systems, traps such as context, string and number comparisons, `split`, and
  autovivification, exceptions with `try`/`catch` and `croak`, three-argument `open` and commands
  without a shell, logging, time and money, character encodings, text for users and its
  translations through gettext, and untrusted input, from DBI placeholders and template escaping
  to string `eval`, Storable, and patterns anchored with `\A` and `\z`. It also covers preforking
  workers and forked processes, migrations, XS modules (C code that perl loads) and the foreign
  function interface (FFI), public APIs and `$VERSION`, Plain Old Documentation (POD),
  distribution READMEs and metadata, tests with Test2, Perl::Critic and its suppressions, and
  dependencies locked with Carton and checked with CPAN::Audit. It relies on `writing.md` for POD
  and error messages, so adopt both. The HTML that templates write also follows
  `web-front-end.md`.
- [`rules/roadmap-and-docs.md`](rules/roadmap-and-docs.md): how to plan and document a project
  in the style of Nadir's `docs/` folder, covering the numbered core documents, a roadmap of
  milestones and checkable tasks with a backlog of triggers, append-only decision records,
  specs for each part of the system, a feature list tied to the roadmap, and where status is
  reported. It includes a template for each document, and relies on `writing.md` for the text,
  so adopt both.
- [`rules/teaching-materials.md`](rules/teaching-materials.md): how to write courses, workbooks, and
  formal articles that educate readers, as a university professor. It covers when to use Markdown,
  Jupyter notebooks, or LaTeX; objectives-first course design; exercises, answer keys, and rubrics;
  each format's practices; accessible PDFs; citations; and integrity and student privacy. It relies
  on `writing.md`, so adopt both.

## Skills

- [`skills/build-roadmap-and-docs/`](skills/build-roadmap-and-docs/SKILL.md):
  `/build-roadmap-and-docs [description or piece]` builds the documents that
  `roadmap-and-docs.md` describes, from a description of the project, its code, or both: the
  numbered core documents, decision records, a spec for each part, a roadmap of milestones and
  checkable tasks with a backlog, the feature list, and the agent guide, update map, and status
  lines that point to them. It surveys the code and runs its checks first, so nothing is called
  built that isn't. It proposes the goals, milestones, and decisions for you to approve, drafts
  every decision as `Proposed` until you accept it, and records existing code as a first
  milestone whose tasks are ticked only when their tests pass. It ends with a check that every
  cited task and decision record exists and that dependencies run in order. Given one piece,
  such as `roadmap`, it builds only that piece and what it needs. It relies on
  `roadmap-and-docs.md`, `commits.md`, and `writing.md`, and uses `dependencies.md` and
  `testing.md` where they are adopted.
- [`skills/add-roadmap-tasks/`](skills/add-roadmap-tasks/SKILL.md): `/add-roadmap-tasks [work]`
  extends `/build-roadmap-and-docs` to work that comes up once the roadmap exists: a feature, a
  bug, an issue, or a backlog item whose trigger has happened. It first checks whether a task, the
  backlog, or the code already covers the work, and whether a non-goal or a decision rules it
  out. It places each new task in the first open milestone whose goal the work serves, with the
  next ID that milestone has never used, and writes it in the roadmap's shape, with its
  dependencies, acceptance criteria, and exact checks. In the same change, it updates the
  documents the work touches: planned spec sections, decision records drafted as `Proposed`, the
  feature list, the milestone's gate, the agent guide, and the status counts. It proposes every
  change before it writes, and never ticks a task or rewrites a finished one. With `backlog:`, it
  adds a backlog item with its trigger instead, and given nothing, it finds work the documents
  promise that no task covers. It relies on `roadmap-and-docs.md`, `commits.md`, and
  `writing.md`, and runs the roadmap check from `build-roadmap-and-docs`, so adopt that skill too.
- [`skills/next-task/`](skills/next-task/SKILL.md): `/next-task [task-id]` works through the
  roadmap one task at a time. It picks the next unblocked task (or the one named), asks the
  questions and checks the decisions the task depends on, makes the smallest complete change,
  runs the task's checks, ticks the box only when they pass, updates the documents, and reports
  what ran and what didn't. It relies on `roadmap-and-docs.md`, `commits.md`, and `writing.md`,
  so adopt those first.
- [`skills/fix-doc-drift/`](skills/fix-doc-drift/SKILL.md): `/fix-doc-drift [scope]` finds
  statements in the documentation that no longer match the code, the tools, or the project's
  records, and corrects them. The scope is a path, an area, a Git range, or, when empty, every
  document. It decides which side is wrong before it edits, asks wherever a spec or decision may
  be right and the code wrong, leaves the records of the past alone, and suggests checks that
  would catch the same drift next time. It relies on `writing.md` and `commits.md`, and uses
  `roadmap-and-docs.md` where it is adopted.
- [`skills/draw-diagrams/`](skills/draw-diagrams/SKILL.md): `/draw-diagrams [file or view]`
  draws formal architecture diagrams of the project as Mermaid in Markdown, in `diagram/` or the
  folder `roadmap-and-docs.md` names: C4 views, UML class, component, and sequence diagrams,
  data-flow, state, data-model, and deployment diagrams. Built parts are solid and planned ones
  dashed with their task, and every file records the commit it was drawn from, so later runs
  rebuild only the diagrams whose sources changed. It relies on `roadmap-and-docs.md`,
  `commits.md`, and `writing.md`.
- [`skills/phase-gates/`](skills/phase-gates/SKILL.md): `/phase-gates [plan | phase ID]`
  clusters the roadmap's tasks into phases by dependency, risk, and deliverable, and gives each
  phase a gate of checkable criteria: integration, budgets, the full check, open work,
  decisions, documents, and risks. Given a phase, it evaluates that gate with evidence gathered
  in this session and records the result, and you confirm a pass. Empty, it shows every gate's
  state. It relies on `roadmap-and-docs.md`, `commits.md`, and `writing.md`.
- [`skills/sweep-code/`](skills/sweep-code/SKILL.md): `/sweep-code [scope]` scans the code for bugs
  and dead code: the bugs tools miss, from dropped errors to races, and unreachable code, unused
  declarations, files, and dependencies, and suppressions that hide nothing. It proves each finding
  with a failing test, a traced path, or a check of every way the code could be reached, and shows
  them all before it changes anything. It fixes only what you approve, one change at a time, with a
  regression test for each bug. It relies on `commits.md`, `writing.md`, and the language rules, and
  uses `roadmap-and-docs.md` and `pair-programming.md` where they are adopted.
- [`skills/security-sweep/`](skills/security-sweep/SKILL.md): `/security-sweep [scope]` finds and
  patches security vulnerabilities. It starts from a threat model of what an attacker would want and
  where data comes in, then checks the Git history for secrets, the dependencies for known
  vulnerabilities and supply-chain risks, the code against a checklist of weaknesses numbered as in
  the Common Weakness Enumeration (CWE), and the continuous integration (CI) workflows for script
  injection and unpinned actions. It proves each finding with a local test, never against a deployed
  system, never uses a secret it finds, and keeps findings private until you decide how to disclose
  them. It patches only what you approve, each with a regression test. It relies on `commits.md`,
  `writing.md`, and the language rules, and uses `roadmap-and-docs.md` and `pair-programming.md`
  where they are adopted.
- [`skills/simplify-code/`](skills/simplify-code/SKILL.md): `/simplify-code [scope]` finds code that
  is longer or more convoluted than its job requires, such as deep nesting, long functions, copied
  code, and layers that only forward calls. It simplifies the parts you approve without giving up
  any functionality: every input, output, error, side effect, edge case, option, supported platform,
  and performance budget stays as it was. It first checks why code is long, because much length is
  functionality, pins the current behavior with tests, and then makes one simplification at a time.
  It relies on `commits.md`, `writing.md`, and the language rules, and uses `roadmap-and-docs.md`
  and `pair-programming.md` where they are adopted.
- [`skills/build-course/`](skills/build-course/SKILL.md): `/build-course <description>` builds
  a whole course from a description such as "numerical methods for second-year engineers, 12
  weeks". It proposes a plan for you to approve, with the learning objectives, modules,
  assessments and their weights, policies, and a table that ties each objective to where it is
  taught and tested. Then it builds the syllabus, a Markdown reading and practice for each
  module, interactive Jupyter labs, LaTeX problem sets and exams whose answer keys come from the
  same source, graded notebooks through nbgrader, and a Jupyter Book website that leaves the keys
  out. It runs every notebook, compiles every document, and checks the website for leaked
  answers. Given an existing course's code, it continues from the plan's checklist. It relies on
  `teaching-materials.md`, `commits.md`, and `writing.md`.
- [`skills/build-language-packs/`](skills/build-language-packs/SKILL.md):
  `/build-language-packs [languages] [scope]` translates an app's user-facing text into Mandarin
  Chinese, Hindi, Spanish, Standard Arabic, French, Bengali, Portuguese, Indonesian, and Urdu, as
  one language pack each, in the app's own localization format. It first fixes source strings
  that can't be translated well, such as sentences built from pieces, and asks you to choose each
  language's variant and form of address. It writes every plural form each language needs, keeps
  placeholders and markup intact, lays out Arabic and Urdu right to left, and checks the keys,
  placeholders, plural forms, scripts, lengths, and fonts. Every translation stays a draft: each
  language gets a sheet with its glossary and a review list for a fluent reviewer. A later run
  translates only the strings that changed. It relies on `writing.md`, `commits.md`, and the
  platform rules, and uses `roadmap-and-docs.md` where it is adopted.
- [`skills/set-up-github/`](skills/set-up-github/SKILL.md): `/set-up-github [pieces]` writes
  the files GitHub reads, fitted to the project: a CodeQL code-scanning workflow with every action
  pinned to a commit, a Dependabot configuration for each package manager it finds, `SECURITY.md`,
  `CONTRIBUTING.md`, issue forms, a pull request template, and `CODEOWNERS`. It also writes a
  `.gitignore` from the adopted language rules, which keeps build output and secrets out and lock
  files and the Gradle wrapper in. It takes code owners, security contacts, and promises only from
  you, merges into existing files instead of replacing them, and lists the repository settings
  that only an administrator can change rather than changing them. It relies on `commits.md`,
  `writing.md`, and the language rules, and uses `roadmap-and-docs.md` and
  `teaching-materials.md` where they are adopted.
- [`skills/apply-apache-license/`](skills/apply-apache-license/SKILL.md):
  `/apply-apache-license [pieces] [check]` puts a project under the Apache License 2.0 and keeps
  it there. It copies the license's text, fetched from apache.org and checked against its hash,
  into the root and into every crate, module, and package that is built or published on its own,
  and sets each manifest's license field. It adds the license's header, with the copyright holder
  you name, to every source file the project wrote, in each language's comment syntax and below
  the lines that must come first, and leaves third-party and generated code alone. It keeps a
  `NOTICE` of the third-party software each release contains, and, if you choose, the software
  it only downloads, builds, or tests with, giving each one's version, license, and copyright, and
  it copies their license files. It flags licenses for you to decide on, such as copyleft ones,
  rather than give legal advice, and can follow the REUSE specification so a tool checks every
  file. With `check`, it only reports what is missing or out of date. It relies on `commits.md`
  and `writing.md`, and uses `dependencies.md`, the language rules, `teaching-materials.md`, and
  `roadmap-and-docs.md` where they are adopted.

## Adopt a rule in a repository

These steps use `writing.md`; replace it with the rule you are adopting.

1. Create the repository's rules folder if it doesn't exist yet:

   ```bash
   mkdir -p path/to/repository/.claude/rules
   ```

2. Copy the rule into it:

   ```bash
   cp rules/writing.md path/to/repository/.claude/rules/writing.md
   ```

3. Open the copy and replace every `[FILL IN: …]` value under **Project details**.
4. Check that none are left. This command searches only the value lines, because the section's
   introduction mentions the placeholder too:

   ```bash
   grep -n '^- \*\*.*\[FILL IN' path/to/repository/.claude/rules/writing.md
   ```

   The command prints nothing when every value is filled in.

An LLM coding agent that reads `.claude/rules/` on its own loads the rules there from its next
session on. For an agent that doesn't, name the rules in the repository's instructions, such as
`AGENTS.md`, as Doctrina's own `AGENTS.md` does. Either way:

- A rule without `paths` front matter, such as `writing.md`, applies to every session in that
  repository.
- A rule with `paths` front matter, such as `web-front-end.md` or `rust.md`, applies only when
  the LLM works on files that match one of its patterns. Edit the list to fit the repository:
  add template files such as `**/*.liquid` or `**/*.njk`, and remove file types the repository
  doesn't use.

If a copy still has unfilled values, the rule tells the LLM to infer them from the repository and
to tell you which ones are missing.

## Adopt a skill in a repository

These steps use `next-task`; replace it with the skill you are adopting. Adopt the rules the
skill relies on first.

1. Create the repository's skills folder if it doesn't exist yet:

   ```bash
   mkdir -p path/to/repository/.claude/skills
   ```

2. Copy the skill's folder into it:

   ```bash
   cp -r skills/next-task path/to/repository/.claude/skills/
   ```

An agent that reads skills from another folder, such as Codex with `.agents/skills/`, takes the
copy there instead.

You can also install a skill with the `skills` command-line tool from
[skills.sh](https://skills.sh/), which needs Node.js. Run it in the repository:

```bash
npx skills add jabbott-iii/Doctrina --skill next-task -a claude-code --copy
```

The command copies the skill's folder into `.claude/skills/next-task/`. Replace `claude-code` with
`codex` to install it into `.agents/skills/` instead, or add `--list` to see every Doctrina skill
without installing any. The tool doesn't install the rules a skill relies on, so adopt those
first, as above. It reports each install to skills.sh, which is how a skill gets listed there;
set `DISABLE_TELEMETRY=1` or `DO_NOT_TRACK=1` to turn that off.

To install every skill at once in Claude Code, install the Doctrina plugin, which "Plugin," below,
describes. Type these two commands in Claude Code:

```text
/plugin marketplace add jabbott-iii/Doctrina@plugin
```

```text
/plugin install doctrina@doctrina
```

Claude Code installs a plugin for you alone by default, in every repository you open, rather than
in one repository's `.claude/skills/`. A plugin can't install rules either, so adopt those first.

Start the skill by typing `/next-task`, with a task ID if you want a particular task. From the
plugin, the command starts with the plugin's name: `/doctrina:next-task`. The skill's front
matter sets `disable-model-invocation: true`, so the LLM never starts it on its own.

## Plugin

`plugin/bundle.py` bundles every skill in `skills/` into one Claude Code plugin named `doctrina`,
in `plugin/_build/doctrina/`. A plugin is a folder that Claude Code installs as one unit. Besides
the skills, the folder holds the license, the icon from `site/assets/img/icon.png`, a README made
from the "Skills" list above, and two manifests in `.claude-plugin/`:

- `plugin.json` gives the plugin's name and version, and the details that Claude's plugin
  directory shows on its listing.
- `marketplace.json` makes the folder a marketplace, a catalog that Claude Code installs plugins
  from, so `/plugin marketplace add` works on the branch that holds it.

The [Plugin workflow](https://github.com/jabbott-iii/Doctrina/blob/1f21b083548f1e26b11ade42908654e72549abd6/.github/workflows/plugin.yml) bundles the plugin on every pull request and
push to `main` that changes a skill. It checks the result with `claude plugin validate --strict`,
which also runs part of the plugin directory's own checks. To bundle the plugin yourself, run:

```bash
.venv/bin/python plugin/bundle.py
```

The command prints a line that starts with `Built` when it finishes.

### Release a version

A version tag on `main`, such as `v1.1.0`, releases the plugin at that version once a reviewer
approves the release. The repository's tag ruleset keeps a pushed tag from being moved or deleted,
so `make release` checks the version and the commit before it tags anything.

1. Choose the version. The last GitHub release lists the version of each skill it holds. Raise
   the major number if a skill was removed or renamed, or its own major number went up. Raise the
   minor number if a skill was added or its minor number went up. Otherwise, raise the patch
   number.
2. Check out `main` at the commit you want to release, and check the release without making it:

   ```bash
   make release VERSION=v1.1.0 DRY_RUN=1
   ```

   The command stops with an error if the version doesn't look like `v1.1.0` or isn't newer than
   the last release, if the commit isn't on `main` on GitHub, or if GitHub already has the tag.
   Otherwise it prints the two Git commands it would run:

   ```text
   would run: git tag -a 'v1.1.0' -m 'Doctrina v1.1.0'
   would run: git push 'origin' 'refs/tags/v1.1.0'
   ```

3. Make the release:

   ```bash
   make release VERSION=v1.1.0
   ```

   The command tags the commit and pushes the tag. The Plugin workflow bundles and validates
   version 1.1.0, and then its **Release the plugin** job waits in the `release` environment,
   which requires a reviewer's approval. GitHub notifies the reviewers.
4. Open the workflow run from the repository's **Actions** tab, and select **Review deployments**.
5. Select **release**, and select **Approve and deploy**. The job commits the plugin to the
   `plugin` branch, as one commit whose parent is the previous release, and creates a GitHub
   release with the plugin attached as `doctrina-v1.1.0.zip`. A release that no one approves
   within 30 days fails.

Without `make`, `git tag -a v1.1.0 -m "Doctrina v1.1.0"` and `git push origin v1.1.0` make the
same release without the checks. The workflow still refuses a tag that isn't on `main` or doesn't
look like `v1.1.0`. It also refuses a version that isn't newer than the one on the `plugin` branch,
which can happen when two waiting releases are approved out of order.

The `plugin` branch holds only the plugin, and each release replaces its files, so never edit it.

### List the plugin in Claude's plugin directory

Claude's plugin directory is the catalog where Claude users find and install plugins. Submit the
plugin once, after the first release; later releases reach the directory on their own. Anthropic's
[guide to submitting a plugin](https://claude.com/docs/plugins/submit) covers each step.

1. Release `v1.0.0`, as above, so the `plugin` branch exists.
2. Sign in to claude.ai with a paid plan, connect your GitHub account, and open the submission
   portal at [claude.ai/directory/manage](https://claude.ai/directory/manage).
3. Choose **Plugin bundle**. Enter `jabbott-iii/Doctrina` as the repository and `plugin` as the
   branch, and leave the plugin path empty, because the plugin is the whole branch.
4. Select **Validate**, then fill in the listing, data handling, and compliance steps, and submit.

The directory follows the `plugin` branch, so it checks each new release when the workflow pushes
it. Depending on the publish setting you choose when you submit, an Anthropic reviewer publishes
each new version, or versions that pass the checks go live on their own.

## Website

[Doctrina's website](https://jabbott.dev/Doctrina/) has a home page, a page that describes each
skill, a page that describes each rule, and each course's Jupyter Book, in the style of
[jabbott.dev](https://jabbott.dev/). `site/build.py` builds it into `site/_build/`, and the
[Website workflow](https://github.com/jabbott-iii/Doctrina/blob/1f21b083548f1e26b11ade42908654e72549abd6/.github/workflows/website.yml) deploys it to GitHub Pages on every push to
`main`.

The skills and rules pages come from the "Rules" and "Skills" lists in this README and from each
file's front matter, so a rule or skill appears on the website once it is listed here. Keep each
entry in its current form, a bullet that starts with the linked path and a colon, because the
build reads it. The build stops if a rule or skill is missing from the lists, or if a link on the
three pages leads nowhere.

Each course's `myst.yml` extends `site/books.yml`, which gives every book Doctrina's logo and
icon, a link back to the website, and a GitHub link, in place of MyST's own branding.

The build also prepares the website for search engines and for answer engines (AI assistants that
search the web and cite what they find):

- Every page, books included, gets a canonical URL, link-preview tags for social sites and chat
  apps, and structured data in JSON for Linked Data (JSON-LD), using schema.org's vocabulary, that
  describes the page and its course, rules, or skills.
- Each book page's search snippet is its own `description`: front matter in a Markdown page, and
  notebook metadata in a notebook, which its Jupytext pair keeps in its header. Give every new
  page one sentence or two, 160 characters or fewer. A graded notebook takes it in its source in
  `solutions/`, and the student version gets it when it is regenerated.
- `sitemap.xml` lists every page, dated by the last Git commit to its source; the workflow fetches
  the whole history so those dates are right. It replaces the books' own sitemaps, which name a
  placeholder host.
- `llms.txt` summarizes the website in Markdown for language models, as
  [llmstxt.org](https://llmstxt.org/) proposes, and links to every rule's and skill's Markdown,
  which the build copies next to its page, such as `rules/writing.md`.

`site/share.py` draws the link-preview images, the banner at the top of this README, the books'
`favicon.ico`, and the plugin's `icon.png` into `site/assets/img/` with headless Chrome. The banner
names each course, like Doctrina's own preview image. Run the script after adding a course,
changing a course's title, or changing the icon, and commit the images:

```bash
.venv/bin/python site/share.py
```

To preview the website, build it for a local address with the notebook environment's Python, then
serve the folder:

```bash
.venv/bin/python site/build.py --site-url http://localhost:8000/
```

```bash
python3 -m http.server 8000 --directory site/_build
```

Then open `http://localhost:8000/`. Add `--skip-courses` to the build command to build only the
home, skills, and rules pages, without the courses' books.
