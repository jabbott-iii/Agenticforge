<p align="center"><a href="https://jabbott.dev/Doctrina/"><img src="https://github.com/jabbott-iii/Doctrina/raw/8b8b2839548cfcaf8d6000314a02cb2bffeed8f1/site/assets/img/banner.png"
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
- [`rules/godot.md`](rules/godot.md): how to build games with Godot 4 as a professional game
  developer, covering what changed from Godot 4.4 to 4.8, typed GDScript and the warnings that
  enforce it, errors without exceptions, signals, coroutines, and lambdas, numbers and randomness,
  scenes that run on their own, resources and autoloads, scenes edited as text, the game loop and
  physics interpolation, input that players can rebind, menus that work with a gamepad, audio, save
  files that never load code, accessibility, translation, performance targets measured in exported
  builds, C# and GDExtension, headless tests, version control with `.uid` and `.import` files, and
  exports with Godot's license notice. It relies on `writing.md`, and on `csharp.md` and `cpp.md`
  for C# and native code, so adopt those that apply.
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
  such as `roadmap`, it builds only that piece and what it needs. To prevent mistakes, it works
  with a swarm of agents, separate runs of the LLM with contexts of their own: surveyors read the
  code, skeptics look for gaps in the plan before you see it, reviewers check each document
  against the code and what you approved, and a newcomer tries to follow the finished documents.
  It relies on `roadmap-and-docs.md`, `commits.md`, and `writing.md`, and uses `dependencies.md`
  and `testing.md` where they are adopted.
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
  promise that no task covers. To prevent mistakes, it works with a small swarm of agents, separate
  runs of the LLM with contexts of their own: searchers look for the work under other names,
  skeptics look for what is wrong with the plan before you see it, newcomers try to follow the new
  tasks, and reviewers compare the old documents with the new ones. It relies on
  `roadmap-and-docs.md`, `commits.md`, and `writing.md`, and runs the roadmap check from
  `build-roadmap-and-docs`, so adopt that skill too.
- [`skills/next-task/`](skills/next-task/SKILL.md): `/next-task [task-id]` works through the
  roadmap one task at a time. It picks the next unblocked task (or the one named), asks the
  questions and checks the decisions the task depends on, makes the smallest complete change,
  runs the task's checks, ticks the box only when they pass, updates the documents, and reports
  what ran and what didn't. It relies on `roadmap-and-docs.md`, `commits.md`, and `writing.md`,
  so adopt those first.
- [`skills/fix-doc-drift/`](skills/fix-doc-drift/SKILL.md): `/fix-doc-drift [scope]` finds
  statements in the documentation that no longer match the code, the tools, or the project's
  records, and statements that were never accurate, and corrects them. It opens the sources each
  document rests on, such as a specification or a paper, and checks that the document says what they
  say. It also checks the documents against the project's plans, and reports what a plan requires
  and the documents leave out. The scope is a path, an area, a Git range, or, when empty, every
  document. It decides which side is wrong before it edits, and asks first where the document may be
  right and the code, the source, or the plan may be wrong. It leaves the records of the past alone,
  and suggests checks that would catch the same error next time. To prevent mistakes, it works with
  a swarm of agents, separate runs of the LLM with contexts of their own: finders split up the
  documents and the plans, skeptics try to prove each finding wrong, and reviewers check each
  corrected document against its sources. It relies on `writing.md` and `commits.md`, and uses
  `roadmap-and-docs.md` and `teaching-materials.md` where they are adopted.
- [`skills/draw-diagrams/`](skills/draw-diagrams/SKILL.md): `/draw-diagrams [file or view]`
  draws formal architecture diagrams of the project as Mermaid in Markdown, in `diagram/` or the
  folder `roadmap-and-docs.md` names: C4 views, UML class, component, and sequence diagrams,
  data-flow, state, data-model, and deployment diagrams. Built parts are solid and planned ones
  dashed with their task, and every file records the commit it was drawn from, so later runs
  rebuild only the diagrams whose sources changed. To prevent mistakes, it works with a swarm of
  agents, separate runs of the LLM with contexts of their own: mappers list every part and
  connection in the code, skeptics try to prove each box and arrow false, surveyors look for what a
  diagram leaves out, and a reader who sees only the diagrams says what they show. It relies on
  `roadmap-and-docs.md`, `commits.md`, and `writing.md`.
- [`skills/phase-gates/`](skills/phase-gates/SKILL.md): `/phase-gates [plan | phase ID]`
  clusters the roadmap's tasks into phases by dependency, risk, and deliverable, and gives each
  phase a gate of checkable criteria: integration, budgets, the full check, open work,
  decisions, documents, and risks. Given a phase, it evaluates that gate with evidence gathered
  in this session and records the result, and you confirm a pass. Empty, it shows every gate's
  state. It relies on `roadmap-and-docs.md`, `commits.md`, and `writing.md`.
- [`skills/sweep-code/`](skills/sweep-code/SKILL.md): `/sweep-code [scope]` scans the code for
  bugs, dead code, and slow code: the bugs tools miss, from dropped errors to races; unreachable
  code, unused declarations, files, and dependencies, and suppressions that hide nothing; and code
  that a profiler shows takes more time or memory than its job needs. It proves each finding with a
  failing test, a traced path, a check of every way the code could be reached, or a measurement, and
  shows them all before it changes anything. It fixes only what you approve, one change at a time,
  with a regression test for each bug, and undoes any optimization that measurements show saved
  nothing. Add `bugs`, `dead code`, or `performance` to look for one kind only. To prevent mistakes,
  it works with a swarm of agents, separate runs of the LLM with contexts of their own: finders
  split up the search, skeptics try to prove each finding wrong, and reviewers look for what each
  fix breaks. It relies on `commits.md`, `writing.md`, and the language rules, and uses
  `testing.md`, `roadmap-and-docs.md`, and `pair-programming.md` where they are adopted.
- [`skills/security-sweep/`](skills/security-sweep/SKILL.md): `/security-sweep [scope]` finds and
  patches security vulnerabilities. It starts from a threat model of what an attacker would want and
  where data comes in, then checks the Git history for secrets, the dependencies for known
  vulnerabilities and supply-chain risks, the code against a checklist of weaknesses numbered as in
  the Common Weakness Enumeration (CWE), and the continuous integration (CI) workflows for script
  injection and unpinned actions. It proves each finding with a local test, never against a deployed
  system, never uses a secret it finds, and keeps findings private until you decide how to disclose
  them. It patches only what you approve, each with a regression test. To prevent mistakes, it
  works with a swarm of agents, separate runs of the LLM with contexts of their own: finders split
  up the search, skeptics try to prove each finding wrong, and reviewers try to get around each
  patch. It relies on `commits.md`, `writing.md`, and the language rules, and uses
  `roadmap-and-docs.md` and `pair-programming.md` where they are adopted.
- [`skills/simplify-code/`](skills/simplify-code/SKILL.md): `/simplify-code [scope]` finds code that
  is longer or more convoluted than its job requires, such as deep nesting, long functions, copied
  code, and layers that only forward calls. It simplifies the parts you approve without giving up
  any functionality: every input, output, error, side effect, edge case, option, supported platform,
  and performance budget stays as it was. It first checks why code is long, because much length is
  functionality, pins the current behavior with tests, and then makes one simplification at a time.
  To prevent mistakes, it works with a swarm of agents, separate runs of the LLM with contexts of
  their own: finders split up the search, skeptics look for a behavior each proposal would lose, and
  reviewers compare the old code with the new. It relies on `commits.md`, `writing.md`, and the
  language rules, and uses `roadmap-and-docs.md` and `pair-programming.md` where they are adopted.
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
- [`skills/build-godot-game/`](skills/build-godot-game/SKILL.md):
  `/build-godot-game [idea, feature, or milestone]` designs, builds, tests, and ships a video game
  in Godot 4 the way a professional studio does. From an idea, it proposes a short game design
  document for you to approve, with the core loop, design pillars, scope, budgets, and milestones
  from prototype to release candidate, and fills in `godot.md`'s Project details from it. It
  proves the core loop with a playable prototype before it builds any content, then builds one
  vertical slice at a time, each one specified, grayboxed, tested, tuned for feel, and playtested,
  with the code and scenes following `godot.md`. It sets up a test runner that needs no addon,
  measures performance on the weakest target hardware, exports from the command line with each
  platform's requirements, and keeps the credits and Godot's license notices complete. Creative
  and business decisions, engine upgrades, and every addon stay yours. It relies on `godot.md`,
  `commits.md`, and `writing.md`, and uses `testing.md`, `roadmap-and-docs.md`, and
  `pair-programming.md` where they are adopted.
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

Grok Build, formerly Cursor, loads rules in its own format in its editor, the Agents Window. For
it, copy the rule's `.mdc` file instead, such as `rules/writing.mdc`, into the repository's
`.cursor/rules/` folder, and follow steps 3 and 4 on that copy. The copy holds the same text, and
its front matter holds the rule's `paths` patterns as `globs`, or `alwaysApply: true` for a rule
without `paths`. The text still names other rules by their `.md` file names. Grok Build's
Terminal UI reads the `.md` files in `.claude/rules/` instead, and loads each one in every
session, whatever its `paths`.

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

Codex installs the same plugin from the same branch:

```bash
codex plugin marketplace add jabbott-iii/Doctrina@plugin
```

```bash
codex plugin add doctrina@doctrina
```

Gemini CLI installs it from the zip file on the latest GitHub release. Release v1.0.0 came before
Gemini CLI support, so the command needs a later release:

```bash
gemini extensions install https://github.com/jabbott-iii/Doctrina
```

Start the skill by typing `/next-task`, with a task ID if you want a particular task. From the
plugin, the command starts with the plugin's name: `/doctrina:next-task`. The skill's front
matter sets `disable-model-invocation: true`, so the LLM never starts it on its own.

## Plugin

`plugin/bundle.py` bundles every skill in `skills/` into one Claude Code plugin named `doctrina`,
in `plugin/_build/doctrina/`. A plugin is a folder that Claude Code installs as one unit. Besides
the skills, the folder holds the license, the icon from `site/assets/img/icon.png`, a README made
from the "Skills" list above, and four manifests:

- `.claude-plugin/plugin.json` gives the plugin's name and version, and the details that Claude's
  plugin directory shows on its listing.
- `.claude-plugin/marketplace.json` makes the folder a marketplace, a catalog that Claude Code
  installs plugins from, so `/plugin marketplace add` works on the branch that holds it. Codex
  reads it too.
- `plugin.json`, in the folder's root, describes the same plugin in the
  [Agent Plugins 1.0](https://agent-plugins.org/specification) format, which Codex, Cursor,
  GitHub Copilot, VS Code, and Kiro load. Those clients find the skills in `skills/` on their own,
  and each installs plugins its own way. The format has fewer fields than Claude Code's manifest
  (no icon, for example), so the bundler copies only the fields the two share.
- `gemini-extension.json`, also in the folder's root, makes the folder a Gemini CLI extension. A
  copy sits in the root of `main` too, because the Gemini CLI extension gallery finds extensions
  with GitHub code search, which reads only a repository's default branch. The bundler stops if
  the two differ, and for a release, if the copy on `main` doesn't carry the release's version.

The last two manifests describe the skills without calling them slash commands, because those
clients start a skill other ways. Each skill also gets `agents/openai.yaml`, which asks Codex to
start it only when the user names it, as `disable-model-invocation: true` asks Claude Code.
Gemini CLI has no such setting, so it may start a skill on its own when a request matches the
skill's description.

The [Plugin workflow](https://github.com/jabbott-iii/Doctrina/blob/8b8b2839548cfcaf8d6000314a02cb2bffeed8f1/.github/workflows/plugin.yml) bundles the plugin on every pull request and
push to `main` that changes a skill. It checks the result with `claude plugin validate --strict`,
which also runs part of the plugin directory's own checks. It checks the plugin as Claude Code
reads it; the Agent Plugins specification documents no command that checks its manifest. To
bundle the plugin yourself, run:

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
   number. Skip v1.1.2, which only the Tessl registry has (see "Tessl registry" below). Set
   `version` in `gemini-extension.json`, in the repository's root, to the same version without
   the `v`, such as `1.1.0`, and commit that on `main`.
2. Check out `main` at the commit you want to release, and check the release without making it:

   ```bash
   make release VERSION=v1.1.0 DRY_RUN=1
   ```

   The command stops with an error if the version doesn't look like `v1.1.0` or isn't newer than
   the last release, if `gemini-extension.json` at the commit carries another version, if the
   commit isn't on `main` on GitHub, or if GitHub already has the tag. Otherwise it prints the two
   Git commands it would run:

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
The workflow pushes to the branch itself, so keep `plugin` out of any ruleset that requires pull
requests, status checks, or code scanning. Such a ruleset lets the first release create the branch,
and then rejects every later release. Doctrina's BestBranch ruleset, which covers every other
branch, excludes `plugin`. Its own ruleset, PluginBranch, only blocks deleting the branch and
force-pushing to it; each release adds a commit on top of the last one, so neither gets in the way.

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

### List the plugin in other catalogs

Four more catalogs list skills and plugins. Each needs a step that only the repository's owner
can take, such as signing in or submitting a form. Release v1.0.0 came before the root
`plugin.json` and `gemini-extension.json`, which the Gemini CLI gallery and awesome-copilot
read, so make a later release first.

#### Gemini CLI extension gallery

The [Gemini CLI extension gallery](https://geminicli.com/extensions/) lists public repositories
that have the `gemini-cli-extension` topic and a `gemini-extension.json` that GitHub code search
finds. Its crawler runs daily, and a new release reaches users with no other step, because Gemini
CLI installs the latest release's zip file.

1. Add the topic. On the repository's page, select the gear next to **About**, add
   `gemini-cli-extension` under **Topics**, and select **Save changes**. GitHub allows at most 20
   topics, so remove one first if the repository has 20. Or run:

   ```bash
   gh repo edit jabbott-iii/Doctrina --add-topic gemini-cli-extension
   ```

2. Check that code search finds the manifest. The command prints a number greater than zero, once
   GitHub has indexed the push that added the file:

   ```bash
   gh api 'search/code?q=repo:jabbott-iii/Doctrina+filename:gemini-extension.json' --jq .total_count
   ```

#### Grok Build Directory

Cursor is now Grok Build, and cursor.directory redirects to the
[Grok Build Directory](https://grok-build.directory/). It takes a GitHub repository's URL, reads
its default branch, and scans it for security problems before it lists the plugin. It lists the
skills in `skills/*/SKILL.md` and the rules in `rules/*.mdc`, Cursor's rule format, which it names
by the `title` in their front matter. `plugin/mdc.py` writes an `.mdc` copy of each rule, and the
Copies workflow checks that every copy matches its rule.

1. Sign in at grok-build.directory with GitHub, Google, or X, and select **Submit a plugin**.
2. Paste `https://github.com/jabbott-iii/Doctrina`, and submit. The skills in `skills/` on `main`
   are the ones the plugin bundles, and the rules are the `.mdc` copies in `rules/`.

#### Tessl registry

The [Tessl registry](https://tessl.io/registry) publishes versioned plugins with Tessl's own
command-line tool. A Tessl plugin's rules always load, for every file, so publish only the
skills: a rule whose **Project details** aren't filled in would reach every agent that installs
it. Publishing runs Tessl's quality review, which costs credits on the free plan. Doctrina's
plugin has been public there since version 1.1.2, and a public plugin can't be made private again.

1. Install the `tessl` command, as
   [Tessl's installation guide](https://docs.tessl.io/introduction-to-tessl/installation)
   describes, and sign in with `tessl login`.
2. Create a workspace, which owns what you publish, such as `tessl workspace create doctrina`.
3. Bundle the released version, and write a Tessl manifest, `.tessl-plugin/plugin.json`, from
   `.claude-plugin/plugin.json`, as [Tessl's guide to importing a Claude Code plugin][tessl-import]
   describes. Tessl names the plugin `doctrina/doctrina`, the workspace's name and then the
   plugin's. `--no-project` skips linking the folder to a Tessl project, and `--public` keeps the
   plugin public. Without `--public`, the manifest says `"private": true`, and Tessl rejects that
   for a public plugin:

   ```bash
   .venv/bin/python plugin/bundle.py --version 1.1.0
   ```

   ```bash
   tessl plugin import plugin/_build/doctrina --workspace doctrina --no-project --public
   ```

   Publish this bundle without running `bundle.py` again. Without `--version`, it rebuilds the
   bundle at version 0.0.0 and deletes the Tessl manifest.

4. Check the plugin with `--dry-run`, then publish it by running the command again without
   `--dry-run`. `--eval-scenarios` sends the eval scenarios in `plugin/evals/` with it, and Tessl
   then runs them and prints a link to the results:

   ```bash
   tessl plugin publish plugin/_build/doctrina --workspace doctrina \
     --eval-scenarios plugin/evals --dry-run
   ```

Repeat steps 3 and 4 for each release.

Tessl has one version that GitHub doesn't: 1.1.2, which made the plugin public and holds the same
skills as v1.1.1. Release v1.1.3 or later next, because Tessl refuses a version it already has.

The eval scenarios measure what the plugin changes. Each folder in `plugin/evals/` holds a task
for an agent (`task.md`), the files it starts from (`inputs/`), and the points a scorer checks
(`criteria.json`). Tessl gives each task to an agent twice, once without the plugin and once with
it, and scores both results. A scenario that starts from a repository keeps it in `inputs/` as a
Git bundle: one file that holds a repository's whole history. Git can't track a repository inside
another one, so the scenario's task tells the agent to clone the bundle first. To change that
repository, clone the bundle, commit the change, and write the bundle again with
`git bundle create <file> --all`.

Each eval run costs credits, on top of the quality review's. To run the scenarios against a
published version without publishing, link the repository to a Tessl project once, which writes
`tessl.json` in the repository's root, and then start a run:

```bash
tessl project create doctrina --workspace doctrina
```

```bash
tessl eval run plugin/evals --context doctrina/doctrina@1.1.1
```

A run sends only the files Git doesn't ignore, so it can't read scenarios inside `plugin/_build/`.
On December 6, 2026, with Tessl's default agent, the three scenarios scored 60% without the plugin
and 91% with v1.1.1, and the run used 89 credits.

[tessl-import]: https://docs.tessl.io/creating-skills-and-plugins/import-a-claude-code-plugin

#### awesome-copilot

[awesome-copilot](https://github.com/github/awesome-copilot) is GitHub's community list of Copilot
customizations. It lists a plugin from another repository through an issue form, not a pull
request, and needs a source that can't change: a tag or a full commit hash. Releases tag `main`,
not the `plugin` branch, so give the hash of the release's commit on the `plugin` branch.

1. After a release, print the `plugin` branch's commit hash:

   ```bash
   git ls-remote origin refs/heads/plugin
   ```

2. [Open a new issue](https://github.com/github/awesome-copilot/issues/new/choose), and choose the
   form for an external plugin. The repository's
   [contributing guide](https://github.com/github/awesome-copilot/blob/main/CONTRIBUTING.md) lists
   its fields: the name `doctrina`; the description, version, author, license, and keywords from
   the root `plugin.json` on the `plugin` branch; the repository
   `https://github.com/jabbott-iii/Doctrina`; and a GitHub source with the repository
   `jabbott-iii/Doctrina` and the commit hash as its `sha`.

The entry names one commit, so a later release reaches awesome-copilot only when its entry is
updated to that release's hash.

## Website

[Doctrina's website](https://jabbott.dev/Doctrina/) has a home page, a page that describes each
skill, a page that describes each rule, and each course's Jupyter Book, in the style of
[jabbott.dev](https://jabbott.dev/). `site/build.py` builds it into `site/_build/`, and the
[Website workflow](https://github.com/jabbott-iii/Doctrina/blob/8b8b2839548cfcaf8d6000314a02cb2bffeed8f1/.github/workflows/website.yml) deploys it to GitHub Pages on every push to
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
