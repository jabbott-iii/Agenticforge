// Copyright 2026 Joseph Anthony Abbott III
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! The catalog's index: every entry with its number, summary, and files, and every retired
//! number with the entry it belonged to.
//!
//! `cargo xtask catalog` writes this file from `catalog/numbers.txt` and the files in
//! `catalog/`. Never edit it by hand: `cargo xtask catalog --check` fails when it differs from
//! what the command would write.

use super::{Entry, File, Kind, Retired};

/// The Doctrina commit that the catalog's rules and skills come from, as
/// `catalog/doctrina/SOURCE` records it.
pub const DOCTRINA_COMMIT: &str = "1f21b083548f1e26b11ade42908654e72549abd6";

/// Doctrina's license, which covers every rule and skill in the catalog.
pub const DOCTRINA_LICENSE: &str = include_str!("../../catalog/doctrina/LICENSE");

/// Every entry in the catalog, in the order of their numbers.
pub static ENTRIES: &[Entry] = &[
    Entry {
        number: 1,
        kind: Kind::Rule,
        name: "android",
        summary: "how to build Android apps with Jetpack Compose as a senior mobile developer, covering app architecture, Compose state and performance, adaptive layouts, accessibility, translations, lifecycle and process death, background work, Room migrations, security and privacy, tests, and release builds",
        files: &[File {
            path: "android.md",
            text: include_str!("../../catalog/doctrina/rules/android.md"),
        }],
    },
    Entry {
        number: 2,
        kind: Kind::Rule,
        name: "c",
        summary: "how to write C as a senior engineer, covering what each standard from C99 to C23 adds and which compilers support it, type design, memory ownership and cleanup, strings and buffers, undefined behavior and integer traps, errors and `errno`, files, processes, and signals, threads, text for users and its translations through gettext, hostile input and fuzzing, portability and freestanding code, headers and application binary interface (ABI) compatibility, header comments and library READMEs, tests under the sanitizers, warnings and hardening flags, and builds",
        files: &[File {
            path: "c.md",
            text: include_str!("../../catalog/doctrina/rules/c.md"),
        }],
    },
    Entry {
        number: 3,
        kind: Kind::Rule,
        name: "commits",
        summary: "copy-ready commit messages, how much Git the LLM may run, one change per commit, the Conventional Commits format, and pull request descriptions, with no attribution lines",
        files: &[File {
            path: "commits.md",
            text: include_str!("../../catalog/doctrina/rules/commits.md"),
        }],
    },
    Entry {
        number: 4,
        kind: Kind::Rule,
        name: "cpp",
        summary: "how to write C++ as a senior engineer, covering what each standard from C++11 to C++26 adds and how to check that every compiler and standard library has it, type design and the rule of zero, ownership through destructors and smart pointers, the lifetimes of references, views, and iterators, undefined behavior and integer traps, exceptions and `std::expected`, files and processes, threads and coroutines, text for users and its translations, locales, hostile input and fuzzing, portability and freestanding code, headers, modules, and ABI compatibility, header comments and library READMEs, tests under the sanitizers and the standard library's checked modes, warnings and hardening flags, performance, and builds",
        files: &[File {
            path: "cpp.md",
            text: include_str!("../../catalog/doctrina/rules/cpp.md"),
        }],
    },
    Entry {
        number: 5,
        kind: Kind::Rule,
        name: "csharp",
        summary: "how to write C# on .NET as a senior engineer, covering what each C# version from 8 to 15 adds and which .NET releases are supported, nullable reference types and type design, traps such as LINQ's deferred execution and record equality with collections, exceptions, `async` code and cancellation, locks and dependency injection lifetimes, disposal and `HttpClient`, logging with message templates, time and money, culture and text for users, and untrusted input",
        files: &[File {
            path: "csharp.md",
            text: include_str!("../../catalog/doctrina/rules/csharp.md"),
        }],
    },
    Entry {
        number: 6,
        kind: Kind::Rule,
        name: "dependencies",
        summary: "how to build with no third-party code",
        files: &[File {
            path: "dependencies.md",
            text: include_str!("../../catalog/doctrina/rules/dependencies.md"),
        }],
    },
    Entry {
        number: 7,
        kind: Kind::Rule,
        name: "flutter",
        summary: "how to build cross-platform mobile apps with Dart and Flutter as a senior mobile developer, covering Dart types, errors, and isolates, widgets and `build`, layout and performance, state management, navigation, platform adaptation, accessibility, localization, platform channels, data and security, tests, and release",
        files: &[File {
            path: "flutter.md",
            text: include_str!("../../catalog/doctrina/rules/flutter.md"),
        }],
    },
    Entry {
        number: 8,
        kind: Kind::Rule,
        name: "go",
        summary: "how to write Go as a senior engineer, covering what each release from 1.18 to 1.27 adds and how the `go` line in `go.mod` changes the language, package and type design, traps such as typed nil errors, shared slice arrays, and silent integer wraparound, errors and wrapping, contexts and timeouts, goroutines with owners, channels, and the race detector, files, processes, and HTTP, `log/slog`, time and money, text for users and its translations, and untrusted input",
        files: &[File {
            path: "go.md",
            text: include_str!("../../catalog/doctrina/rules/go.md"),
        }],
    },
    Entry {
        number: 9,
        kind: Kind::Rule,
        name: "java",
        summary: "how to write Java as a senior engineer, covering the features each release adds and compiling with `--release`, records and sealed types, nulls, traps such as boxed `==` and `BigDecimal.equals`, exceptions and interrupts, logging, `java.time` and money, files and processes, virtual threads and other concurrency, text for users and its translations, untrusted input, including XML external entities and deserialization, the FFM API and JNI, public APIs and binary compatibility, Javadoc with snippets, READMEs and Maven Central metadata, JUnit tests, lints, and Gradle and Maven builds",
        files: &[File {
            path: "java.md",
            text: include_str!("../../catalog/doctrina/rules/java.md"),
        }],
    },
    Entry {
        number: 10,
        kind: Kind::Rule,
        name: "kotlin",
        summary: "how to write Kotlin as a senior engineer, covering type design, null safety, errors, coroutines and Flow, text for users and its translations, hostile input, Java and platform interop, binary compatibility, KDoc and Dokka docs, module READMEs, tests, lints, and Gradle builds",
        files: &[File {
            path: "kotlin.md",
            text: include_str!("../../catalog/doctrina/rules/kotlin.md"),
        }],
    },
    Entry {
        number: 11,
        kind: Kind::Rule,
        name: "kotlin-multiplatform",
        summary: "how to share Kotlin code between Android and iOS as a senior mobile developer, covering what to share, source sets and targets, common-code limits, platform APIs, the API that Swift sees, coroutines across platforms, the Xcode toolchain, and tests on every target",
        files: &[File {
            path: "kotlin-multiplatform.md",
            text: include_str!("../../catalog/doctrina/rules/kotlin-multiplatform.md"),
        }],
    },
    Entry {
        number: 12,
        kind: Kind::Rule,
        name: "lua",
        summary: "how to write Lua as a senior engineer, covering the differences between Lua 5.1, 5.4, 5.5, and LuaJIT, locals and modules, tables and strings, numbers, errors and cleanup, metatables, coroutines inside a host's event loop, performance, text for users and its translations, untrusted input, sandboxing code the program didn't ship, the C API and LuaJIT's FFI, LuaCATS or LDoc docs, rockspecs, tests on every supported version, and lints",
        files: &[File {
            path: "lua.md",
            text: include_str!("../../catalog/doctrina/rules/lua.md"),
        }],
    },
    Entry {
        number: 13,
        kind: Kind::Rule,
        name: "pair-programming",
        summary: "how to work with the user as a pair, in which you write the code or draft the material, and they review it and make the calls that are theirs",
        files: &[File {
            path: "pair-programming.md",
            text: include_str!("../../catalog/doctrina/rules/pair-programming.md"),
        }],
    },
    Entry {
        number: 14,
        kind: Kind::Rule,
        name: "perl",
        summary: "how to write Perl 5 as a senior engineer, covering what each version from 5.10 to 5.44 adds, `use v5.xx` and its feature bundles, experimental features, packages and object systems, traps such as context, string and number comparisons, `split`, and autovivification, exceptions with `try`/`catch` and `croak`, three-argument `open` and commands without a shell, logging, time and money, character encodings, text for users and its translations through gettext, and untrusted input, from DBI placeholders and template escaping to string `eval`, Storable, and patterns anchored with `\\A` and `\\z`",
        files: &[File {
            path: "perl.md",
            text: include_str!("../../catalog/doctrina/rules/perl.md"),
        }],
    },
    Entry {
        number: 15,
        kind: Kind::Rule,
        name: "php",
        summary: "how to write PHP as a senior engineer, covering what each version from 8.0 to 8.6 adds, strict types and type design, traps such as loose comparison and array keys that change type, exceptions and the built-in functions that return `false`, files, processes, and timeouts, logging through PSR-3 (the PHP Standards Recommendation for loggers), time and money, text for users and its translations, and untrusted input, from escaping in templates and SQL parameters to `unserialize`, uploads, and sessions",
        files: &[File {
            path: "php.md",
            text: include_str!("../../catalog/doctrina/rules/php.md"),
        }],
    },
    Entry {
        number: 16,
        kind: Kind::Rule,
        name: "python",
        summary: "how to write Python as a senior engineer, covering the features each version adds, type hints and data design, traps such as mutable default arguments and late-binding closures, exceptions, files and encodings, logging, time and money, text for users and its translations through gettext, untrusted input, threads, processes, and `asyncio`, native code, public APIs, docstrings, READMEs and metadata for the Python Package Index (PyPI), tests with pytest, lints and type checking, and packaging with `pyproject.toml` and lock files",
        files: &[File {
            path: "python.md",
            text: include_str!("../../catalog/doctrina/rules/python.md"),
        }],
    },
    Entry {
        number: 17,
        kind: Kind::Rule,
        name: "roadmap-and-docs",
        summary: "how to plan and document a project in the style of Nadir's `docs/` folder, covering the numbered core documents, a roadmap of milestones and checkable tasks with a backlog of triggers, append-only decision records, specs for each part of the system, a feature list tied to the roadmap, and where status is reported",
        files: &[File {
            path: "roadmap-and-docs.md",
            text: include_str!("../../catalog/doctrina/rules/roadmap-and-docs.md"),
        }],
    },
    Entry {
        number: 18,
        kind: Kind::Rule,
        name: "ruby",
        summary: "how to write Ruby as a senior engineer, covering what each version from 2.7 to 4.0 adds and which are maintained, bundled gems, object design and `Data`, traps such as shared default objects, truthiness, and frozen strings, exceptions and `rescue`, files and commands without a shell, logging, time and money, text for users and its translations through the i18n gem, and untrusted input, from Active Record placeholders and ERB escaping to `Marshal`, YAML, and regular expressions anchored with `\\A` and `\\z`",
        files: &[File {
            path: "ruby.md",
            text: include_str!("../../catalog/doctrina/rules/ruby.md"),
        }],
    },
    Entry {
        number: 19,
        kind: Kind::Rule,
        name: "rust",
        summary: "how to write Rust as a senior engineer, covering type design, ownership, errors, text for users and its translations, hostile input, concurrency, `unsafe`, public APIs, tests, lints, and dependencies",
        files: &[File {
            path: "rust.md",
            text: include_str!("../../catalog/doctrina/rules/rust.md"),
        }],
    },
    Entry {
        number: 20,
        kind: Kind::Rule,
        name: "swift",
        summary: "how to write Swift and SwiftUI as a senior mobile developer, covering type design, optionals and errors, memory, strict concurrency, SwiftUI state and identity, layout, accessibility, localization, persistence, security and privacy, Kotlin Multiplatform interop, tests, and release",
        files: &[File {
            path: "swift.md",
            text: include_str!("../../catalog/doctrina/rules/swift.md"),
        }],
    },
    Entry {
        number: 21,
        kind: Kind::Rule,
        name: "teaching-materials",
        summary: "how to write courses, workbooks, and formal articles that educate readers, as a university professor",
        files: &[File {
            path: "teaching-materials.md",
            text: include_str!("../../catalog/doctrina/rules/teaching-materials.md"),
        }],
    },
    Entry {
        number: 22,
        kind: Kind::Rule,
        name: "testing",
        summary: "how to test as strictly as the code allows",
        files: &[File {
            path: "testing.md",
            text: include_str!("../../catalog/doctrina/rules/testing.md"),
        }],
    },
    Entry {
        number: 23,
        kind: Kind::Rule,
        name: "typescript",
        summary: "how to write TypeScript and JavaScript as a senior engineer, on Node.js, in browsers, or both, covering runtimes and ES modules, Node.js running `.ts` files directly, strict compiler options, type design, traps such as the default sort order and the limits of `number`, errors and unhandled promises, logging, async code and cancellation, text for users and its translations through `Intl`, untrusted input and prototype pollution, native addons, public APIs and the `exports` field, doc comments, READMEs and metadata for npm, tests, linting with type information, and dependencies and install scripts",
        files: &[File {
            path: "typescript.md",
            text: include_str!("../../catalog/doctrina/rules/typescript.md"),
        }],
    },
    Entry {
        number: 24,
        kind: Kind::Rule,
        name: "web-front-end",
        summary: "how to build a website or web app as a senior front-end developer, covering semantic HTML, CSS that meets the Web Content Accessibility Guidelines (WCAG) 2.2 at level AA, progressively enhanced JavaScript, languages and right-to-left layout, security and privacy, performance budgets, hosting limits, and the checks to run in the browser",
        files: &[File {
            path: "web-front-end.md",
            text: include_str!("../../catalog/doctrina/rules/web-front-end.md"),
        }],
    },
    Entry {
        number: 25,
        kind: Kind::Rule,
        name: "writing",
        summary: "spelling, grammar, numbers and units, technical writing for an audience from students to senior engineers, and a check to run before finishing",
        files: &[File {
            path: "writing.md",
            text: include_str!("../../catalog/doctrina/rules/writing.md"),
        }],
    },
    Entry {
        number: 26,
        kind: Kind::Skill,
        name: "add-roadmap-tasks",
        summary: "Add new work to an existing roadmap as checkable tasks or backlog items, and update the specs, decision records, and feature list the work affects",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/add-roadmap-tasks/SKILL.md"),
        }],
    },
    Entry {
        number: 27,
        kind: Kind::Skill,
        name: "apply-apache-license",
        summary: "Apply the Apache License 2.0: a header in each source file, a LICENSE in every crate, module, and package, and a NOTICE of third-party software and licenses",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/apply-apache-license/SKILL.md"),
        }],
    },
    Entry {
        number: 28,
        kind: Kind::Skill,
        name: "build-course",
        summary: "Build a complete course from a short description: syllabus, objectives, Markdown readings, interactive Jupyter labs, LaTeX problem sets, exams, and answer keys",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/build-course/SKILL.md"),
        }],
    },
    Entry {
        number: 29,
        kind: Kind::Skill,
        name: "build-language-packs",
        summary: "Translate an app's user-facing text into Mandarin Chinese, Hindi, Spanish, Arabic, French, Bengali, Portuguese, Indonesian, and Urdu, as checked language packs",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/build-language-packs/SKILL.md"),
        }],
    },
    Entry {
        number: 30,
        kind: Kind::Skill,
        name: "build-roadmap-and-docs",
        summary: "Build a project's planning and design documents from a description or its code: overview, core documents, roadmap, decision records, specs, and feature list",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/build-roadmap-and-docs/SKILL.md"),
        }],
    },
    Entry {
        number: 31,
        kind: Kind::Skill,
        name: "draw-diagrams",
        summary: "Draw formal architecture diagrams of the current project (C4 views, UML class, component, and sequence diagrams, data-flow, state, data-model, and deployment diagrams) as Mermaid in Markdown, or rebuild the ones whose sources changed since they were drawn",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/draw-diagrams/SKILL.md"),
        }],
    },
    Entry {
        number: 32,
        kind: Kind::Skill,
        name: "fix-doc-drift",
        summary: "Find statements in the project's documentation that no longer match the code, the tools, or the project's own records, and correct them, asking first wherever the documentation may be right and the code wrong",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/fix-doc-drift/SKILL.md"),
        }],
    },
    Entry {
        number: 33,
        kind: Kind::Skill,
        name: "next-task",
        summary: "Pick the next unblocked task from the roadmap (or the task ID given) and carry it through the project's definition of done, leaving the work ready for the user to review",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/next-task/SKILL.md"),
        }],
    },
    Entry {
        number: 34,
        kind: Kind::Skill,
        name: "phase-gates",
        summary: "Cluster roadmap tasks into phases that each end in a gate of checkable criteria, or evaluate a phase's gate with evidence gathered in this session and record the result",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/phase-gates/SKILL.md"),
        }],
    },
    Entry {
        number: 35,
        kind: Kind::Skill,
        name: "security-sweep",
        summary: "Find security vulnerabilities in the code, dependencies, CI workflows, and Git history, prove each one locally, and patch the ones the user approves",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/security-sweep/SKILL.md"),
        }],
    },
    Entry {
        number: 36,
        kind: Kind::Skill,
        name: "set-up-github",
        summary: "Set up a repository's GitHub files: CodeQL, Dependabot, SECURITY.md, CONTRIBUTING.md, issue and pull request templates, CODEOWNERS, and a .gitignore",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/set-up-github/SKILL.md"),
        }],
    },
    Entry {
        number: 37,
        kind: Kind::Skill,
        name: "simplify-code",
        summary: "Comb the code for functions and modules that are longer or more convoluted than needed, and simplify the approved ones without losing any functionality",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/simplify-code/SKILL.md"),
        }],
    },
    Entry {
        number: 38,
        kind: Kind::Skill,
        name: "sweep-code",
        summary: "Scan the code for bugs and dead code, prove each finding, then fix the approved bugs with regression tests and remove the approved dead code",
        files: &[File {
            path: "SKILL.md",
            text: include_str!("../../catalog/doctrina/skills/sweep-code/SKILL.md"),
        }],
    },
];

/// Every retired number, in order, with the entry it belonged to. A retired number is
/// never given to another entry.
pub static RETIRED: &[Retired] = &[];
