---
paths:
  - "**/*.rb"
  - "**/*.rake"
  - "**/*.gemspec"
  - "**/*.erb"
  - "**/*.rbs"
  - "**/*.rbi"
  - "**/Gemfile"
  - "**/Gemfile.lock"
  - "**/Rakefile"
  - "**/config.ru"
  - ".ruby-version"
  - ".rubocop.yml"
  - ".rubocop_todo.yml"
  - ".standard.yml"
  - ".rspec"
  - ".yardopts"
  - "bin/*"
---

# Ruby standards

These rules cover the Ruby in this repository: applications, gems, Rails code, scripts, Rake tasks,
tests, and the Bundler and tool files around them. They describe how a senior engineer writes
Ruby. Doc comments, error messages, and other text follow `writing.md` in this folder. The HTML
that templates send to browsers also follows `web-front-end.md` where it is adopted; a Jekyll site
built only from content and templates follows that rule rather than this one.

Ruby trusts the programmer: any class can be reopened, any method can be called by name, and
almost every check happens at run time. That makes code short and expressive, and it moves the
burden of correctness to the tests and to the habits in this rule: small objects, explicit
boundaries, narrow `rescue` clauses, and input that never chooses which code runs.

Apply these rules to code you write or edit. Don't rewrite existing code only to make it conform;
fix a passage when you are already changing it, and mention anything else you notice.

## Project details

A repository fills in this section when it adopts the rule, and the rest of the rule refers to
each value by its bold name. If a value still reads `[FILL IN: …]`, the rule isn't set up here
yet. Work out that value from the repository itself, and tell the user which values are missing
so they can fill them in.

- **Code layout:** [FILL IN: the applications and gems in the repository, their namespaces, and
  where code lives, for example a Rails app with domain code in `app/models/` and service objects
  in `app/services/`, or a gem with its code under `lib/<gem>/` and its executables in `exe/`]
- **Ruby versions:** [FILL IN: every Ruby version the code must run on and where they are stated,
  for example Ruby 3.4 and 4.0, with 4.0 in `.ruby-version` and `required_ruby_version = ">= 3.4"`
  in the gemspec, tested on both in continuous integration (CI)]
- **Framework:** [FILL IN: the web or application framework and its version, for example Rails 8.1,
  Sinatra 4, or "none"]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  `bundle exec rubocop`, `bundle exec rspec`, and `bundle exec brakeman --no-pager`, or one
  `bin/rake ci` task that runs them]
- **Lint configuration:** [FILL IN: the linter and formatter and where they are set, for example
  RuboCop with rubocop-performance and rubocop-rails loaded through `plugins:` in `.rubocop.yml`,
  with known offenses listed in `.rubocop_todo.yml`, or Standard in `.standard.yml`]
- **Type checking:** [FILL IN: the type checker and the code it covers, for example Sorbet with
  `# typed: strict` in `app/` and RBI files from Tapioca, RBS signatures in `sig/` checked by
  Steep, or "none"]
- **Dependency policy:** [FILL IN: "none" if no third-party gems are allowed, or how a gem gets
  approved and where approved gems are listed, for example `docs/dependency-policy.md`]
- **Errors:** [FILL IN: the exception design, for example one `MyGem::Error < StandardError` with
  a subclass for each kind of failure in `lib/my_gem/errors.rb`, mapped to HTTP responses in
  `ApplicationController`]
- **Logging:** [FILL IN: how code reports diagnostics, for example `Rails.logger` with JSON lines
  in production, or a `Logger` that the gem's caller passes in, and which code may write to
  standard output]
- **Database:** [FILL IN: the databases, how code reaches them, and where schema changes live, for
  example PostgreSQL 17 through Active Record with migrations in `db/migrate/`, or "none"]
- **Concurrency:** [FILL IN: how work runs at the same time, for example Puma with 3 threads and 2
  workers for each container, and Solid Queue jobs in `app/jobs/` for background work, or "none"]
- **Languages:** [FILL IN: the languages users see the program's text in, which are right to left,
  where that text lives, for example the i18n gem's YAML files in `config/locales/<locale>.yml`,
  and who reviews translations, or "English only"]
- **Untrusted input:** [FILL IN: the code that reads data from outside the program (requests,
  uploads, webhooks, job arguments, files, and other services' responses), and where its limits
  are defined, or "none"]
- **Native code:** [FILL IN: C extensions, gems with native extensions, and libraries loaded through
  the `ffi` gem or Fiddle, and what approval new native code needs, or "none"]
- **Public API:** [FILL IN: the classes and methods that other code uses, how private ones are
  marked, and how breaking changes are caught, for example everything outside classes tagged
  `@api private` in YARD, or "none"]
- **Published gems:** [FILL IN: the gems published to rubygems.org or another source, each of which
  needs its own README and gemspec metadata, or "none"]
- **API docs:** [FILL IN: the doc comment style and how the reference is built, for example YARD
  tags built with `bundle exec yard`, or "doc comments only"]
- **Design docs:** [FILL IN: where each component's design is written up, for example
  `docs/components/<component>.md`, or "none"]
- **Test layout:** [FILL IN: the test framework, folders, and naming, for example RSpec with specs
  in `spec/` mirroring `app/` and `lib/`, named `*_spec.rb`, or Minitest with tests in `test/`
  named `*_test.rb`]

## Decisions that are the user's

Stop and ask the user before you:

- add a gem to the `Gemfile` or the gemspec, including a development or test gem;
- change a public API, a route, a stored or exchanged data format, a job's arguments, or a
  database schema;
- change the **Ruby versions**, the **Framework** or its major version, or Bundler's major version;
- reopen a class that another library defines (a monkey patch), or add a refinement;
- add a C extension or a gem with one, or load a library through `ffi` or Fiddle;
- run code that input names, with `eval`, `send`, `constantize`, or `Marshal.load`;
- or weaken a RuboCop cop, a type-checking level, a test, or a check, or add to
  `.rubocop_todo.yml`.

## Making a change

- **Read first.** Read the code around a change and the tests that cover it, and check the
  **Code layout** to find where new code belongs. Before you write a helper, check the core
  classes, the standard library, and the **Framework**: `Enumerable`, `Comparable`, `Set`, `Data`,
  `Forwardable`, and Active Support already hold much of what projects once wrote themselves.
- **Check each step.** After each step, run the tests for the file you changed, such as
  `bundle exec rspec spec/models/invoice_spec.rb` or `bin/rails test test/models/invoice_test.rb`,
  and RuboCop on that file. Both are much faster than the full check.
- **Fix the cause, not the symptom.** For a bug, first write a test that fails, then fix the bug
  and show the test passing. Don't add `&.`, `|| default`, `try`, or a `rescue nil` to step past a
  value that should never be `nil`; find out why it is `nil`.
- **Don't silence the checkers.** Never add a `# rubocop:disable` comment, an entry in
  `.rubocop_todo.yml`, a `T.unsafe` or `T.untyped`, or a `rescue` that swallows an error only to
  make a warning or a failure go away. Work out what it is saying, then fix the code or the
  design.

## Know which Ruby you are writing

- Write code that runs on every version in the **Ruby versions**: use only what the oldest of them
  has. Before you use a feature, check the release announcement or the `NEWS` file of the version
  that added it. The main additions of recent versions are:
  - 2.7: pattern matching with `case`/`in` (experimental until 3.0) and numbered block parameters
    (`_1`).
  - 3.0: keyword arguments separated from positional ones, stable `case`/`in` pattern matching,
    the Fiber scheduler, RBS type signatures, and, as experiments, Ractors and endless method
    definitions (`def square(x) = x * x`).
  - 3.1: YJIT, a just-in-time compiler (experimental until 3.2); hash shorthand (`{x:, y:}`);
    anonymous block forwarding (`def each(&) = @items.each(&)`); and the `debug` gem.
  - 3.2: the `Data` class for immutable value objects, `Regexp.timeout`, a cache that makes most
    regular expressions run in linear time, and `Set` without `require "set"`.
  - 3.3: the Prism parser as a default gem, and an M:N thread scheduler, which runs many Ruby
    threads on a few operating system threads and is off by default in the main Ractor.
  - 3.4: `it` as the implicit block parameter, Prism as the default parser, and, when deprecation
    warnings are on, a warning when code changes a string literal from a file without a
    `frozen_string_literal` comment.
  - 4.0: `Set` and `Pathname` as core classes, the experimental `Ruby::Box` for isolating code and
    the experimental ZJIT compiler, a new Ractor API built on `Ractor::Port`, and the end of
    commands run through `Kernel#open` with a name that starts with `|`.
- Ruby releases a new version each December 25. Each gets normal maintenance until about April
  of its third year, then about a year of legacy maintenance (security fixes and some bug fixes)
  before its end of life. Check the dates on ruby-lang.org's branch page, and don't add a version
  that has reached its end of life.
- Keyword arguments and positional arguments are separate since 3.0: a hash passed as the last
  positional argument isn't turned into keywords. Pass keywords explicitly, and forward arguments
  with `...` or `(*, **, &)`.
- Some standard libraries have become bundled gems, which Bundler loads only when the `Gemfile`
  lists them: since 3.4, for example, `base64`, `bigdecimal`, `csv`, and `drb`, and since 4.0,
  `logger`, `benchmark`, `ostruct`, and `irb`. List each one the code requires.
- Where versions really differ, compare versions as versions, not strings:
  `Gem::Version.new(RUBY_VERSION) >= Gem::Version.new("3.4")`, and test both sides.

## Design with objects

- Keep classes small, each with one reason to change, and prefer composition to inheritance. Use a
  module for behavior that several classes share, not for state.
- Make value objects with `Data.define` (3.2), whose instances are frozen and compare by value.
  Freezing is shallow: a `Data` value that holds an array still lets that array change, so freeze
  or copy the collections it holds.
- Pass options as keyword arguments, with defaults, rather than an options hash or a long list of
  positional arguments: `export(path, format: :csv, overwrite: false)` says what
  `export(path, :csv, false)` hides. Ruby reports a misspelled keyword; it can't report a
  misspelled key in a hash.
- Parse at the boundary. Turn request parameters, a decoded JSON body, or a job's arguments into
  validated objects once, where they enter the program, so code inside never checks them again.
- Keep the interface small: mark helpers `private`, constants `private_constant`, and classes
  that only one class uses nested inside it. Name each namespace and file so the autoloader
  (Zeitwerk, in Rails and many gems) finds it: `lib/my_gem/invoice_parser.rb` defines
  `MyGem::InvoiceParser`.
- Don't reopen classes that you don't own. A monkey patch changes the class for every library in
  the process, and the next version of the owner can break it silently. Use a refinement or a
  wrapper object instead, and only with the user's approval.
- Avoid `method_missing` and `define_method` driven by data, which hide what an object can do from
  readers, tools, and type checkers. Where you must use `method_missing`, define
  `respond_to_missing?` to match.
- Organize code by what it does (`billing`, `import`), not by kind (`helpers`, `utils`). Keep
  methods short enough that none needs comments to separate its parts.

## Values and common traps

- Only `nil` and `false` are false. `0`, `""`, and `[]` are true, so `if count` is true when the
  count is 0. Test what you mean: `count.zero?`, `name.empty?`, `list.any?`.
- `x ||= value` assigns when `x` is `nil` or `false`, so it can't remember a `false` result. Cache
  a value that can be `false` or `nil` with `defined?` or a `Hash#key?` check.
- `Hash.new([])` and `Array.new(3, [])` share one object among every slot: after
  `h = Hash.new([]); h[:a] << 1`, `h[:b]` is `[1]` too. Use a block, `Hash.new { |h, k| h[k] = [] }`
  and `Array.new(3) { [] }`.
- `freeze` is shallow: a frozen array's elements can still change. `dup` returns an unfrozen copy,
  while `clone` keeps the frozen state. Neither copies nested objects.
- Strings are mutable unless frozen. Put `# frozen_string_literal: true` at the top of every file,
  so a literal can't be changed by accident and isn't allocated again on each call; build strings
  with `+""` or `String.new` where you need a mutable one. Never change a string that a caller
  passed in, such as with `<<`, `gsub!`, or `strip!`, unless the method's name ends in `!` and says
  so.
- `==` compares values, `eql?` compares values and types (`1 == 1.0` is `true`, `1.eql?(1.0)` is
  `false`), and `equal?` compares identity. A class that defines `==` for use as a hash key must
  define `eql?` and `hash` to match.
- Hashes built from JSON or YAML have string keys, while hashes written in code usually have symbol
  keys: `params["name"]` and `params[:name]` are different keys. Convert once at the boundary.
- `and`, `or`, and `not` bind more loosely than `=`: `ok = true and false` sets `ok` to `true`. Use
  `&&`, `||`, and `!` in expressions.
- `return` inside a proc returns from the method that made it, while `return` inside a lambda
  returns from the lambda. A proc ignores a missing or extra argument; a lambda raises
  `ArgumentError`.
- A misspelled instance variable (`@totla`) reads as `nil` with no error. Give a value an
  `attr_reader` and use the reader, so a typo raises `NameError`.
- `send` calls private methods; `public_send` doesn't. Call methods by name only with
  `public_send`, and never with a name that input chose.
- `Integer("08")` raises, because a leading zero means octal, while `"08".to_i` is 8 and
  `"12abc".to_i` is 12 with no error. Parse input with `Integer(value, 10)` and `Float(value)`,
  which raise on anything that isn't a number.

## Errors and exceptions

- Follow the **Errors** design. Give a gem one base error class, `MyGem::Error < StandardError`, and
  a subclass for each kind of failure, so a caller can rescue everything the gem raises with one
  clause or pick out one failure.
- A `rescue` without a class rescues `StandardError` and its subclasses, which is almost always
  what you want. Never write `rescue Exception`, which also catches `Interrupt` (Ctrl+C),
  `SystemExit`, and `NoMemoryError`.
- Rescue the narrowest class you can handle, around the fewest lines. Never write `rescue nil` or
  an empty `rescue`, and never use the modifier form (`value = parse(x) rescue nil`), which hides
  every error in the expression.
- Raising inside a `rescue` block sets the new exception's `cause` to the one being handled, so
  the original stays visible; add what failed and with which value to the new message.
- Never `return` from an `ensure` block: it discards an exception that is on its way out.
- `retry` restarts the `begin` block; give it a counter and a limit, or it can loop forever.
- Don't use `Timeout.timeout` around code you don't control. It raises in the middle of whatever
  that code is doing, which can leave connections, locks, and files in a broken state. Use the
  timeouts that each client library offers.
- Call `exit` and `abort` only from a command-line entry point, never from library code.

## Files, processes, and the network

- Open files with a block, `File.open(path) { |f| … }`, which closes the file even when an
  exception is raised. State the encoding when it matters: `File.read(path, encoding: "UTF-8")`.
- Make temporary files and folders with `Tempfile` and `Dir.mktmpdir`. To replace a file that must
  never be left half written, write a temporary file in the same folder, then move it into place
  with `File.rename`, which happens in one step on POSIX systems.
- Run other programs with several arguments, which start the program without a shell:
  `system("git", "log", "--", path)` or `Open3.capture3("git", "log", "--", path)`. Put `--` before
  arguments from input when the program accepts it. Never pass input to backticks, `%x()`, or the
  one-string forms of `system`, `exec`, `spawn`, and `Open3`, which hand the string to a shell
  when it holds shell syntax. If a shell can't be avoided, quote each argument with
  `Shellwords.escape`.
- Open files with `File.open` and `File.read`, which never run commands. Before Ruby 4.0,
  `Kernel#open`, `IO.read`, `IO.readlines`, and the other `IO` class methods run a command when
  the name starts with `|`; Ruby 3.3 deprecated that, and 4.0 removed it.
- Set the timeouts of every network call to what the call can afford: `Net::HTTP` waits 60 seconds
  each to connect, read, and write by default. Set `open_timeout`, `read_timeout`, and
  `write_timeout`, or the client library's equivalents.

## Logging and output

- Follow the **Logging** setup. Library code doesn't print: it raises exceptions, and logs through
  a `Logger` that its caller provides.
- Pass expensive messages as a block, `logger.debug { "loaded #{rows.size} rows" }`, so the string
  is built only when the level is on.
- Never log passwords, tokens, session IDs, or personal data. In Rails, list sensitive parameter
  names in `config.filter_parameters`. From Ruby 4.0, define `instance_variables_to_inspect` on a
  class that holds a secret, so `inspect`, and the logs and error pages that call it, leave the
  secret out.
- Don't leave `puts`, `p`, `pp`, `binding.irb`, `binding.break`, or `debugger` calls behind.

## Time, numbers, and money

- Store and compare instants in UTC, and convert to a user's time zone only to show a time. In
  Rails, use `Time.current` and `Time.zone`, not `Time.now`, which uses the server's zone. Use
  `Time`, not `DateTime`, which the date library's documentation discourages.
- Get the current time from a clock the code receives, or freeze it in tests with the
  **Framework**'s helpers, such as Rails' `travel_to`.
- Measure durations with `Process.clock_gettime(Process::CLOCK_MONOTONIC)`, not `Time.now`, which
  jumps when the system clock is set.
- Floats are binary: `0.1 + 0.2 == 0.3` is `false`. Use `BigDecimal`, built from a string
  (`BigDecimal("0.10")`), or an integer count of the smallest unit for money. `BigDecimal` is a
  bundled gem since 3.4, so list it in the `Gemfile`.
- `round` rounds halves away from zero by default: `2.5.round` is 3. Pass `half: :even` or
  `half: :down` when the domain needs another rule.
- Integer division rounds toward negative infinity: `-7 / 2` is -4, and `-7 % 3` is 2. Integers
  never overflow, so a size from input can grow until it exhausts memory; check it against a limit
  first.

## Text for users and languages

This section covers the text a program shows people: its pages, emails, and console output, and
its errors as the user sees them. With "English only" as the **Languages** value, the first two
points still apply, so the program can be translated later.

- Keep user-facing text in the **Languages** catalogs, and look it up with the i18n gem:
  `I18n.t("cart.title")`, or `t(".title")` in a Rails view. Logs and exception messages are for
  developers: keep them in English and out of the catalogs.
- Translate the template, then fill it in: `I18n.t("greeting", name: user.name)`, with
  `"Hello, %{name}"` in the catalog. Never build a sentence from pieces, and never choose a word
  form with `count == 1`. Pass `count:`, and give each language the plural keys that the Unicode
  Common Locale Data Repository (CLDR) defines for it, such as `one` and `other` in English and six
  keys in Arabic. The i18n gem picks among them only with a pluralization backend that knows each
  language's rules, such as the one in rails-i18n.
- Format dates, numbers, and currencies for the user's locale with `I18n.l` and the
  **Framework**'s helpers, such as Rails' `number_to_currency`, not with `strftime` or string
  interpolation.
- Check that text from outside is valid in its encoding with `valid_encoding?` before you store or
  show it, and replace invalid bytes with `scrub` where you must keep the rest.
- A string's `length` counts characters (code points), not what a reader sees: "é" written as "e"
  plus a combining accent has a length of 2. Count and cut what readers see with
  `grapheme_clusters`, normalize with `unicode_normalize` before you compare, and compare without
  case using `casecmp?` or `downcase(:fold)`, which fold "ß" to "ss".
- When you insert a name or a number into a sentence in a right-to-left language, wrap it in the
  invisible isolation marks FSI and PDI (U+2068 and U+2069), so it doesn't reorder the text around
  it.
- Treat translations you write as drafts, and list their keys in your report for a native speaker
  to review.

## Untrusted input

Treat every byte from outside the program as possibly malformed or hostile, especially in the
**Untrusted input** code.

- **SQL.** Pass values as bound parameters: Active Record's hash conditions
  (`where(email: email)`) and placeholders (`where("created_at > ?", time)`), or Sequel's
  placeholders. Never interpolate input into SQL, including in `where`, `order`, `pluck`,
  `select`, `group`, and `find_by_sql`. Active Record's `order` and `pluck` refuse anything but a
  column name unless it's wrapped in `Arel.sql`, so never wrap input in `Arel.sql`. Choose column
  names and sort directions from an allowlist, and escape `%` and `_` in a `LIKE` pattern with
  `sanitize_sql_like`.
- **HTML.** Rails' ERB escapes every `<%= %>` value. Never call `html_safe` or `raw` on input, or
  output it with `<%== %>`, which turn the escaping off. Outside Rails, escape with
  `ERB::Util.html_escape`. To accept HTML from users, clean it with an allowlist sanitizer, such
  as Rails' `sanitize` helper.
- **Code and objects.** Never pass input to `eval`, `instance_eval` with a string, `send`,
  `public_send`, `constantize`, `const_get`, or `Object.const_get`, each of which runs or loads
  code that input chose. Never load outside data with `Marshal.load` or `YAML.unsafe_load`, which
  can build any object and run code while they do. `YAML.load` refuses arbitrary classes since
  Psych 4 (Ruby 3.1), but Ruby's security guide still advises against reading untrusted data as
  YAML; accept JSON instead. Parse it with `JSON.parse`, not `JSON.load`, which in the json gem's
  2.x versions can create objects that a `json_class` key names (json 3.0 removed that).
- **Paths.** `Pathname#join` with an absolute path discards the base:
  `Pathname.new("/srv/data").join("/etc/passwd")` is `/etc/passwd`, and `..` can climb out of any
  base. Resolve the joined path with `File.absolute_path`, not `File.expand_path`, which also
  turns `~` and `~user` into home folders, and check that it starts with the root's absolute path
  plus `File::SEPARATOR` before you open it. Neither resolves symbolic links; `File.realpath`
  does, for a path that exists.
- **Regular expressions.** In Ruby, `^` and `$` match at the start and end of each line, not of
  the string, so `/^\d+$/` accepts `"1\n<script>"`. Anchor validation patterns with `\A` and `\z`.
  Set `Regexp.timeout` (3.2) for the process: the cache that keeps most patterns linear doesn't
  cover backreferences, nested lookaround or atomic groups, or nested counted quantifiers, which
  can still take exponential time on crafted input. Never compile a pattern from input; match
  literal text with `Regexp.escape` or `Regexp.union`.
- **Mass assignment.** Copy only the fields you expect into a model: Rails' strong parameters
  (`params.expect(user: [:name, :email])` in Rails 8, or `require` and `permit`). Never pass
  `params` or `to_unsafe_h` to `new`, `update`, or `assign_attributes`.
- **Sizes.** Limit the size of every body, upload, and collection you accept, in the web server and
  in the code, before you parse it. `JSON.parse` stops at a nesting depth of 100 by default; keep
  that limit.
- **Secrets and passwords.** Make tokens with `SecureRandom`, such as `SecureRandom.hex(32)` or
  `SecureRandom.urlsafe_base64`, never with `rand` or `Random`. Compare secrets with
  `ActiveSupport::SecurityUtils.secure_compare` or `OpenSSL.secure_compare`, whose timing doesn't
  reveal where two values differ. Hash passwords with bcrypt, as Rails' `has_secure_password`
  does, never with a plain digest.
- **Certificates.** Keep Transport Layer Security (TLS) checks on. Never set `verify_mode` to
  `OpenSSL::SSL::VERIFY_NONE` to get past an error.
- **Redirects and hosts.** Redirect only to a path or an allowlisted host, never to a URL taken
  from a parameter as it is (an open redirect). In Rails, list the app's hosts in `config.hosts`,
  and build absolute URLs, such as a password reset link, from configuration, not from the request's
  `Host` header, which an attacker can set.
- **Outgoing requests.** Fetch a URL that input chose only after you check its host against an
  allowlist, so a request can't reach internal addresses (server-side request forgery, or SSRF).
- Keep cross-site request forgery (CSRF) protection on: Rails' `protect_from_forgery`, which its
  controllers turn on by default.

## Threads, processes, and jobs

- Follow the **Concurrency** model.
- In CRuby, the standard interpreter, a global lock lets only one thread run Ruby code at a time,
  so threads speed up waiting on I/O, not computing. Run CPU-bound work in separate processes.
  Ractors run Ruby code in parallel but remain experimental in 4.0, and warn on first use.
- A threaded server, such as Puma, runs requests in several threads of one process, so code is
  thread-safe only if it shares no mutable state. Class-level instance variables, class variables
  (`@@x`), and global variables are shared by every request. Memoizing with `@x ||= compute` at
  the class level races between threads. Guard shared state with a `Mutex` and `synchronize`, or
  keep the state per request.
- An exception ends only its own thread; Ruby prints a report (`Thread.report_on_exception` is
  `true`), but the rest of the program carries on. Join every thread you start, or have an owner
  that handles its error.
- After a process forks, as a preforking server's workers do, reopen connections and restart any
  threads: the child shares the parent's sockets, and threads don't survive the fork.
- Make background jobs idempotent (safe to run twice), because most queues deliver a job at least
  once. Pass IDs as job arguments, not whole objects, and load the record when the job runs;
  Active Job does this for Active Record objects, which it passes as IDs through GlobalID.

## Databases

- Follow the **Database** value.
- Change the schema only with a new migration, and never edit a migration that has run anywhere
  else. Write each one so that the code already running keeps working while it runs: add a column
  as nullable or with a default, deploy the code that writes it, fill in the old rows, and only
  then make it required.
- Load related records in one query, not one query for each record (the N+1 query problem), with
  `includes` or `preload`, and iterate over large tables in batches with `find_each`.
- Enforce uniqueness and references in the database, with unique indexes and foreign keys, not only
  with model validations: two requests can pass `validates :email, uniqueness: true` at the same
  time.
- Keep a change to several rows or tables in one transaction, and keep transactions short: no HTTP
  calls or job enqueues that can't be undone inside one.

## Native code

- Follow the **Native code** value. Prefer pure Ruby: a C extension needs a compiler on every
  machine that installs it, or a precompiled gem for each platform, and brings C's memory bugs
  into the process.
- A gem's native extension runs its `extconf.rb` when the gem installs, so installing a gem runs
  its code. Weigh that as part of the **Dependency policy**.
- Load a library through `ffi` or Fiddle behind one class of its own, with exact type signatures.

## Performance

- Measure before you optimize, with `Benchmark` (a bundled gem since 4.0) or benchmark-ips for
  small comparisons, and a sampling profiler such as stackprof for whole programs. Most slow pages
  wait on the database.
- Turn on YJIT in production (`--yjit`, or `RUBY_YJIT_ENABLE=1`); Rails 7.2 and later turn it on
  by default on Ruby 3.3 and later.
- Avoid allocations in hot loops: frozen string literals, `each` instead of building arrays you
  discard, and `<<` on a mutable buffer instead of `+=`, which copies the string each time.

## Public APIs

- In the **Public API**, each of these breaks callers: removing or renaming a public method,
  constant, or class; changing a method's required arguments, or turning a positional argument into
  a keyword argument or the reverse; changing what a method returns or raises; and changing a
  default value that callers rely on. Ask before you make one, and mark it as `commits.md`
  requires.
- Add new options as keyword arguments with defaults, so existing calls keep working.
- Deprecate before you remove. Warn with `warn("Use #load_all instead.", category: :deprecated,
  uplevel: 1)` (3.0), which points at the caller's line and shows only where deprecation warnings
  are turned on, and add a `@deprecated` YARD tag, for at least one minor release before the name
  goes.
- Follow semantic versioning: the `~>` constraints in other projects' `Gemfile`s assume that only a
  major release breaks them.

## Documentation

Three kinds of docs describe a gem, and each has its own reader:

- Doc comments, which editors and `ri` show.
- The API reference, which the **API docs** build from the doc comments.
- The README, which is the gem's page in the repository and the first thing a new user reads.

Keep all three true. A change to behavior, a signature, an exception, or an option updates every
one of them that describes it, in the same change.

### Doc comments

- Give every public class, module, and method a comment that starts with a one-line summary.
  Describe arguments, the result, and each exception a caller should handle with the tags the
  **API docs** use, such as YARD's `@param`, `@return`, and `@raise`, and give examples with
  `@example`.
- State only what the code does. A claim about cost, ordering, thread safety, or a limit must match
  the code, so check it there or in a test before you write it. Describe planned behavior as
  planned, never in the present tense.
- Write code comments that explain why, not what, and keep them true when the code changes. Delete
  commented-out code instead of leaving it.

### Gem READMEs

Give each of the **Published gems** a `README.md` in this shape:

1. `# <gem-name>`, then one short paragraph on what the gem is and does.
2. `## Installation`: `bundle add <gem-name>`, and the **Ruby versions** it supports.
3. `## Usage`: a short example that runs, then what a user must know to avoid errors.
4. `## Status`: the version and how stable the API is. Then, kept apart, what is built today, what
   is left out by design, and what is planned.
5. `## Documentation`: links to the API reference, the gem's write-up in the **Design docs**, and
   the project.
6. `## License`: the license, with a link to the license file.

- Run the README's examples in a test, so an example that stops working fails the build.

### Gem metadata

For each of the **Published gems**, fill in the gemspec: `name`, `version`, `summary` (one plain
sentence), `description`, `authors`, `license` (one Software Package Data Exchange (SPDX)
identifier, such as `"MIT"`, or `licenses` for more than one), `homepage`,
`required_ruby_version` from the **Ruby versions**, and `files`, listing only what users need. Add
`metadata` with `source_code_uri`, `changelog_uri`, `bug_tracker_uri`, and
`"rubygems_mfa_required" => "true"`, so every push of this version and later ones needs
multi-factor authentication. Publish from CI with RubyGems.org's trusted publishing, as the
`rubygems/release-gem` action does, which lets the workflow push without a long-lived API key.

## Tests

- Follow the **Test layout**. Where `testing.md` is adopted, it sets how strict and complete the
  tests must be.
- Give every behavior change a test. Start every bug fix with a test that fails before the fix.
- Name each test for the behavior it checks, such as
  `it "rejects an amount with three decimals"`, not `it "works"`.
- Run tests in random order, which RSpec does with `--order random` and Minitest does by default,
  and reproduce an order-dependent failure with the seed the run printed.
- Keep tests independent: no state shared through class variables or globals, the database rolled
  back after each test, and the clock frozen with the **Framework**'s helpers.
- Block real network calls in tests, with WebMock or the **Framework**'s test adapters, where the
  **Dependency policy** allows them, so a test can't depend on a service being up.
- Stub only what the test can't control, such as the network or the clock. Don't stub the object
  under test, and avoid `allow_any_instance_of`, which hides how the code is wired.
- Test the edges: empty, one, the maximum, one past the maximum, `nil`, and malformed input, and,
  because of Ruby's conversions, strings such as `"08"` and `"12abc"` where numbers come from
  input.
- Check the exception's class with `raise_error(MyGem::ParseError)` or `assert_raises`, and its
  message only where the message itself is the contract.
- Run the tests on every version in the **Ruby versions**.

## Style, lints, and the toolchain

- Format and lint with the tools in the **Lint configuration**, and don't hand-format against
  them. Follow Ruby's names: `snake_case` for methods, variables, and files; `CamelCase` for
  classes and modules; `SCREAMING_SNAKE_CASE` for constants; a `?` at the end of a method that
  returns a Boolean; and a `!` at the end of a method that changes its receiver or is a more
  dangerous version of one without it.
- Set cop options only in the **Lint configuration**, not in comments at the top of a file.
- When a cop is wrong in one place, disable it for those lines alone, by name, with a reason:
  `# rubocop:disable Style/GuardClause -- the early return hides the audit log`, then
  `# rubocop:enable Style/GuardClause`. Never disable every cop at once.
- Keep RuboCop's `Lint/RedundantCopDisableDirective` on, which reports a disable comment that
  hides nothing, so an exception can't outlive its reason.
- Treat `.rubocop_todo.yml` as debt to pay off. Never add to it; when you fix the offenses one of
  its entries lists, remove the entry. RuboCop's `--report-unused-todo-entries` lists the entries
  that nothing needs any more.
- Keep the **Type checking** passing where the project has it, and never weaken a file's level,
  such as a Sorbet `# typed:` sigil, to make an error go away.
- Keep the **Ruby versions**. Don't change `.ruby-version` or `required_ruby_version` as a side
  effect of another task; a version change is a change of its own.

## Dependencies and Bundler

- Follow the **Dependency policy**. Never add a gem without asking. When you propose one, say what
  it does that Ruby, the standard library, the **Framework**, or existing code can't, and give its
  license, how well it is maintained, how many gems it brings in, and whether it has a native
  extension.
- In a gem's gemspec, declare each dependency with a tested lower bound, such as `">= 2.3"`, as
  the RubyGems guide now recommends, and add an upper bound only for a release you know breaks the
  code: a bound that is too tight stops users from upgrading. In an application's `Gemfile`, the
  pessimistic operator is reasonable: `"~> 2.3"` allows any 2.x from 2.3 on, and `"~> 2.3.1"`
  allows any 2.3.x from 2.3.1 on.
- In an application, commit `Gemfile.lock`, update it in the same change as the `Gemfile`, and
  install with Bundler's frozen setting (`bundle config set frozen true`, or `BUNDLE_FROZEN=true`)
  in CI and deployment, so the versions that were tested are the versions that run; Bundler 4
  rejects the old `--frozen` and `--deployment` flags. Update one gem with
  `bundle update <gem> --conservative`.
- Keep the `CHECKSUMS` section that Bundler 4 writes in new lock files (Bundler 2.6 adds it with
  `bundle lock --add-checksums`), so a gem whose contents changed after it was locked fails to
  install.
- Add each platform the app deploys to with `bundle lock --add-platform`, so Bundler resolves
  precompiled native gems for it, and run `bundle lock --normalize-platforms` before you commit.
- Where the **Dependency policy** wants it, set a cooldown, such as
  `source "https://rubygems.org", cooldown: 7` (Bundler 4.1), so Bundler skips versions published
  in the last week, and others have time to find a malicious release before it reaches you.
- Run every command through `bundle exec`, or a binstub in `bin/`, so it uses the locked versions.
- Run `bundle audit check --update` in CI, which reports locked gems with known vulnerabilities.
- Get gems from rubygems.org, or a source the **Dependency policy** names. Pin a gem to a Git
  repository only with the user's approval, and to a tag or a commit, never a branch.

## Before finishing

1. Run every **Check commands** command and read its output. Fix every warning, not only the
   errors.
2. Run the tests on each version in the **Ruby versions** that you can, and say which you
   couldn't.
3. If you changed the `Gemfile` or the gemspec, check that `Gemfile.lock` is in the same change,
   that a frozen `bundle install` succeeds, and that `bundle audit` reports nothing new.
4. If you changed public methods, doc comments, or a README, build the API reference as the
   **API docs** say, run the README's examples, and reread the changed prose against the code.
5. If you changed what a published gem ships, build it with `gem build`, and list what it holds
   with `gem specification <file>.gem files`. Check that the README, the license, and every file
   under `lib/` are there, and that tests, secrets, and local settings aren't.
6. Review your diff as a reviewer would. Look for `puts`, `p`, and `binding.irb` calls, a bare
   `rescue nil`, `rescue Exception`, `send` or `constantize` with input, string interpolation in
   SQL, `html_safe` or `raw` on input, `Marshal.load` or `YAML.unsafe_load`, `^` and `$` in a
   validation pattern, mutable state at the class level, a `# rubocop:disable` without a reason,
   and missing docs or tests. Then report what you ran, what you didn't, and what remains.
