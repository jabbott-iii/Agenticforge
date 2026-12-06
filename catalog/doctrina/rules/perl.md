---
paths:
  - "**/*.pl"
  - "**/*.pm"
  - "**/*.t"
  - "**/*.pod"
  - "**/*.psgi"
  - "**/*.xs"
  - "**/*.ep"
  - "**/*.tt"
  - "**/cpanfile"
  - "**/cpanfile.snapshot"
  - "**/Makefile.PL"
  - "**/Build.PL"
  - "**/dist.ini"
  - "**/MANIFEST.SKIP"
  - ".perlcriticrc"
  - ".perltidyrc"
  - ".proverc"
  - ".perl-version"
  - "bin/*"
  - "script/*"
---

# Perl standards

These rules cover the Perl in this repository: applications, modules and the distributions that
ship them, scripts and command-line tools, templates, tests, and the build and dependency files
around them. They describe how a senior engineer writes Perl. Documentation in Plain Old
Documentation (POD), error messages, and other text follow `writing.md` in this folder. The HTML
that templates send to browsers also follows `web-front-end.md` where it is adopted.

Perl offers several ways to write almost everything, and it decides much of a line's meaning from
context: the same expression gives a list, a count, or the last element, depending on where it
appears. Strings and numbers turn into each other without a word, and a misspelled variable is a
new global unless `strict` stops it. A senior engineer narrows those choices: `strict` and
warnings in every file, one way to write each thing, context made explicit, input checked where it
enters, and failures raised as exceptions rather than returned and forgotten.

Apply these rules to code you write or edit. Don't rewrite existing code only to make it conform;
fix a passage when you are already changing it, and mention anything else you notice.

## Project details

A repository fills in this section when it adopts the rule, and the rest of the rule refers to
each value by its bold name. If a value still reads `[FILL IN: …]`, the rule isn't set up here
yet. Work out that value from the repository itself, and tell the user which values are missing
so they can fill them in.

- **Code layout:** [FILL IN: the applications, distributions, and scripts in the repository, their
  namespaces, and where code lives, for example one distribution with its modules under
  `lib/My/Dist/` and its scripts in `script/`, or a Mojolicious app with controllers in
  `lib/MyApp/Controller/` and templates in `templates/`]
- **Perl versions:** [FILL IN: every perl the code must run on and where the floor is stated, for
  example perl 5.40 and 5.42, with `use v5.40;` at the top of every file and
  `MIN_PERL_VERSION => '5.040'` in `Makefile.PL`, and the perl production runs, such as a perl
  built with perlbrew in the container image, or the system perl 5.36 of Debian 12]
- **Framework:** [FILL IN: the web or application framework and its version, for example
  Mojolicious 9, Dancer2, Catalyst, or a Perl Web Server Gateway Interface (PSGI) app on Plack, or
  "none"]
- **Object system:** [FILL IN: how classes are written, for example Moo with type constraints from
  Types::Standard, Moose, Object::Pad, the core `class` feature, or plain `bless`]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  `prove -lr t`, `perlcritic lib script t`, and `tidyall --all --check-only`, or one `make test`
  that runs them]
- **Lint configuration:** [FILL IN: the formatter and linter and where they are set, for example
  Perl::Tidy options in `.perltidyrc` and Perl::Critic at severity 3 with extra policies in
  `.perlcriticrc`]
- **Dependency policy:** [FILL IN: "none" if no third-party modules are allowed, or how a module
  from the Comprehensive Perl Archive Network (CPAN) gets approved and where approved modules are
  listed, for example `docs/dependency-policy.md`]
- **Dependency tool:** [FILL IN: how modules are declared, installed, and locked, for example a
  `cpanfile` installed with Carton into `local/` and locked in `cpanfile.snapshot`, or the
  prerequisites in `Makefile.PL` of a distribution]
- **Errors:** [FILL IN: the exception design, for example exception classes under `MyApp::X::`
  built with Throwable, mapped to HTTP responses in one place, and `croak` with a message for
  caller mistakes in library code]
- **Logging:** [FILL IN: how code reports diagnostics, for example Log::Any in modules with the
  application choosing the adapter, or Mojo::Log, and which code may write to standard output]
- **Database:** [FILL IN: the databases, how code reaches them, and where schema changes live, for
  example PostgreSQL 17 through DBI and DBD::Pg with Sqitch migrations in `db/`, or DBIx::Class,
  or "none"]
- **Concurrency:** [FILL IN: how work runs at the same time, for example preforking Starman
  workers, Minion jobs in `lib/MyApp/Task/`, or an IO::Async event loop with Future::AsyncAwait,
  or "none"]
- **Languages:** [FILL IN: the languages users see the program's text in, which are right to left,
  where that text lives, for example gettext catalogs in `share/locale/<lang>/LC_MESSAGES/` read
  through Locale::TextDomain, and who reviews translations, or "English only"]
- **Untrusted input:** [FILL IN: the code that reads data from outside the program (requests,
  uploads, files, command-line arguments, environment variables, job payloads, and other services'
  responses), and where its limits are defined, or "none"]
- **Native code:** [FILL IN: XS modules (C code that perl loads), Inline::C, FFI::Platypus, and
  dependencies that need a C compiler, and what approval new native code needs, or "none"]
- **Public API:** [FILL IN: the modules, functions, and methods that other code uses, how private
  ones are marked, and how breaking changes are caught, for example everything documented in POD,
  with private subs named with a leading underscore and left out of it, or "none"]
- **Published distributions:** [FILL IN: the distributions uploaded to CPAN through the Perl
  Authors Upload Server (PAUSE), or to a private mirror, each of which needs its own POD, README,
  and metadata, or "none"]
- **API docs:** [FILL IN: where POD goes and how it is checked, for example POD after `__END__` in
  each module, checked with `podchecker` and Test::Pod in `xt/`, and read on MetaCPAN, or "POD
  only"]
- **Design docs:** [FILL IN: where each component's design is written up, for example
  `docs/components/<component>.md`, or "none"]
- **Test layout:** [FILL IN: the test framework, folders, and naming, for example Test2::V0 with
  tests in `t/` named after the module they cover, such as `t/invoice-parser.t`, and author tests
  in `xt/`, run with `prove -lr t`]

## Decisions that are the user's

Stop and ask the user before you:

- add a module to the `cpanfile`, `Makefile.PL`, `Build.PL`, or `dist.ini`, including a test or
  development module;
- change a public API, a stored or exchanged data format, a job's payload, or a database schema;
- change the **Perl versions**, the `use v5.xx` line of a file, the **Framework** or its major
  version, or the **Object system**;
- turn on an experimental feature, such as `class`, `defer`, `finally`, `any` and `all`, or named
  parameters in signatures, or turn off its warning;
- redefine a sub in a package you don't own (a monkey patch), change another package's `@ISA`, add
  to `UNIVERSAL`, or use a source filter;
- add XS, Inline::C, or foreign function interface (FFI) code, or a module that needs a C compiler
  to install;
- run code that input names, through string `eval`, `do FILE`, `require` with a computed name,
  symbolic references, or Storable;
- or weaken `strict`, warnings, a Perl::Critic policy or severity, a test, or a check.

## Making a change

- **Read first.** Read the code around a change and the tests that cover it, and check the
  **Code layout** to find where new code belongs. Before you write a helper, check the language,
  `builtin`, and the modules that ship with perl (core modules): List::Util (`first`, `any`,
  `all`, `sum0`, `max`, `uniq`, `pairs`, `reduce`), Scalar::Util, POSIX, File::Spec, File::Temp,
  Getopt::Long, JSON::PP, HTTP::Tiny, and Time::Piece hold much of what projects once wrote
  themselves. `corelist Module::Name` prints the first perl that shipped a module.
- **Check each step.** After each step, run the test file for the module you changed, such as
  `prove -lv t/invoice-parser.t`, and Perl::Critic on that file. Both are much faster than the
  full check.
- **Fix the cause, not the symptom.** For a bug, first write a test that fails, then fix the bug
  and show the test passing. Don't add `// ''`, `no warnings 'uninitialized'`, or an `eval` to
  step past a value that should never be `undef`; find out why it is `undef`.
- **Don't silence the checkers.** Never add `no strict`, `no warnings`, a `## no critic`
  annotation, a `$SIG{__WARN__}` handler that discards warnings, or an `eval` that swallows an
  error only to make a warning or a failure go away. Work out what it is saying, then fix the
  code or the design.

## Know which Perl you are writing

- This rule covers Perl 5, whose releases are numbered 5.x. Raku, once called Perl 6, is a
  separate language that this rule doesn't cover.
- Start every file with a `use v5.xx;` line for the oldest version in the **Perl versions**, such
  as `use v5.40;`. The line makes an older perl stop with a clear message. It turns on `strict`
  (from `use v5.12`) and warnings (from `use v5.36`), and it replaces the file's features with
  that version's feature bundle (a named set of language features). Bundles turn features off as
  well as on, so raising the line can change what a file does; test after you raise it. On a
  floor below 5.36, write `use strict;` and `use warnings;` as well.
- Write code that runs on every version in the **Perl versions**: use only what the oldest of them
  has. Before you use a feature, check the `perldelta` page of the version that added it, such as
  `perl5400delta`. The main additions of recent versions are:
  - 5.10: `say`, `state` variables, and the defined-or operator `//`.
  - 5.12: `package NAME VERSION`, and `strict` turned on by `use v5.12` and later.
  - 5.14: `package NAME BLOCK`, the `/r` flag that returns a changed copy from `s///` and `tr///`,
    and the `/a` flag that limits `\d`, `\s`, and `\w` to ASCII.
  - 5.16: `fc` for case folding, and `__SUB__` for the current sub.
  - 5.20: subroutine signatures and postfix dereferencing (`$ref->@*`), both experimental, and
    key/value hash slices (`%h{'a', 'b'}`).
  - 5.22: the safe double diamond `<<>>`, which opens each name in `@ARGV` as a file and never as
    a command.
  - 5.24: postfix dereferencing becomes stable.
  - 5.26: indented here-documents (`<<~EOT`), lexical subs (`my sub`) become stable, and the
    current folder (`.`) leaves the default `@INC`, the list of folders perl loads modules from.
  - 5.32: the `isa` operator (experimental) and chained comparisons (`$min <= $x < $max`).
  - 5.34: `try`/`catch` (experimental), and the `0o` prefix for octal numbers.
  - 5.36: signatures and `isa` become stable. `use v5.36` turns on warnings and turns off indirect
    object syntax (`new Foo`), hash keys built from lists (`$h{$x, $y}`), and `given`/`when`.
    `defer` blocks, `finally` blocks, and the `builtin` functions arrive as experiments.
  - 5.38: the `class` syntax (`class`, `field`, `method`, and `ADJUST`), as an experiment. The
    5.38 bundle turns on `module_true`, so a module no longer needs a final `1;`, and turns off
    bareword filehandles.
  - 5.40: `try`/`catch` becomes stable, though `finally` stays experimental. `builtin` becomes
    stable, and `use v5.40` imports its stable functions: `true`, `false`, `weaken`, `unweaken`,
    `is_weak`, `blessed`, `refaddr`, `reftype`, `ceil`, `floor`, `is_tainted`, `trim`, and
    `indexed`. It also adds the `^^` logical exclusive-or operator, `__CLASS__` and `:reader` for
    the `class` syntax, and Test2::Suite to the core modules.
  - 5.42: the experimental `any` and `all` keywords, `:writer` fields, and lexical methods
    (`my method`, called with `->&`). `use v5.42` turns on `use source::encoding 'ascii'`, which
    makes any non-ASCII character in the file's source a fatal error unless the file says
    `use utf8`. The 5.42 bundle also turns off the smartmatch operator (`~~`) and the old `'`
    package separator (`Foo'bar` for `Foo::bar`).
  - 5.44: named parameters in signatures, as an experiment
    (`sub fetch ($url, :$timeout = 10) { … }`, called as `fetch($url, timeout => 5)`), and a
    `goto` that jumps into a loop or block from outside now dies.
- An experimental feature prints a warning in the `experimental::` category and may change or
  disappear in a later perl. As of 5.44, `class`, `defer`, `finally`, `any` and `all`, and named
  signature parameters are all experimental. Use one only with the user's approval, and then name
  that one warning: `use experimental 'defer';`.
- Don't use `given`/`when` or the smartmatch operator `~~`. Their behavior changed in 5.10.1,
  5.38 deprecated them, the 5.36 bundle turns off `given`/`when`, and the 5.42 bundle turns off
  `~~`. Use `if`/`elsif`, a hash of code
  references, or `any` from List::Util.
- Perl releases a new stable version each year, around June or July: 5.40.0 in June 2024, 5.42.0
  in July 2025, and 5.44.0 in July 2026. Versions with an odd second number, such as 5.43.x, are
  development releases; never deploy one. Under `perlpolicy`, perl's maintainers fix critical
  issues in the two most recent stable series, and critical security issues in each series whose
  5.x.0 release came out in the last three years. Check its support table before you choose a
  version.
- Many operating systems ship a perl of their own that their tools rely on. Never install modules
  into it with `sudo cpan`; build the app on its own perl (perlbrew, plenv, or a container image),
  or install modules into a project folder with local::lib or the **Dependency tool**.

## Packages, modules, and objects

- Put one package in each file, named for its path: `lib/My/Invoice/Parser.pm` defines
  `My::Invoice::Parser`. Below the 5.38 bundle, end each module with `1;`, because `require`
  fails when a module's last statement is false.
- Export nothing by default. List what a module offers in `@EXPORT_OK`, not `@EXPORT`, so each
  caller names what it imports: `use My::Dates qw(parse_date);`. An exported name in `@EXPORT`
  lands in every caller's namespace, where it can collide with theirs.
- Write classes the way the **Object system** says, and don't mix systems within one class
  hierarchy. With plain `bless`, inherit with `use parent`, not `use base` or by assigning to
  `@ISA`.
- Reach an object's data only through methods. `$invoice->{totla}` with a typo reads `undef` with
  no error, and `$invoice->{totla} = 5` adds a new key; a misspelled method dies. Moo and Moose
  ignore unknown constructor arguments unless the class loads MooX::StrictConstructor or
  MooseX::StrictConstructor; the core `class` syntax rejects them.
- Make value objects read-only (Moo's `is => 'ro'`), and copy any array or hash reference the
  constructor receives, so the caller can't change the object afterward through its own
  reference.
- Give a sub with more than two or three arguments named arguments:
  `export(path => $path, format => 'csv')`, received with a signature such as
  `sub export (%args)`, says what `export($path, 'csv', 0)` hides. Check for missing and unknown
  keys, because a misspelled key is silently ignored.
- Parse at the boundary. Turn request parameters, a decoded JSON body, or a job's payload into
  validated values or objects once, where they enter the program, so code inside never checks
  them again.
- A leading underscore marks a sub as private by convention only; anyone can still call it. Use a
  lexical sub (`my sub _total { … }`, 5.26) for a helper that must stay inside one file.
- Don't redefine subs in packages you don't own. A monkey patch changes the package for every
  module in the process, and the owner's next release can break it silently. Wrap the module
  instead, and only with the user's approval.
- Avoid `AUTOLOAD`, which hides what an object can do from readers and tools. Where you must use
  it, define `can` to match, and define an empty `DESTROY`, because perl calls `AUTOLOAD` for a
  missing `DESTROY` when every object is freed.
- Perl frees memory by counting references, so two objects that refer to each other are never
  freed. Break the cycle with `weaken` (from `builtin` in 5.40, or Scalar::Util) on the reference
  that points back, such as a child's link to its parent.
- A `DESTROY` method must not die: perl turns the error into an `(in cleanup)` warning and goes
  on. During global destruction, when the program ends, objects are freed in no fixed order, so
  check `${^GLOBAL_PHASE} eq 'DESTRUCT'` before you use another object there.
- Don't give subs prototypes to check their arguments. A prototype changes how perl parses calls
  to the sub, method calls ignore it, and with signatures it needs the `:prototype(…)` attribute.
- Organize code by what it does (`Billing`, `Import`), not by kind (`Utils`, `Helpers`). Keep subs
  short enough that none needs comments to separate its parts.

## Context, values, and common traps

- Every expression runs in list or scalar context, and many give different results in each.
  `my $count = @items;` is the number of items, `my ($first) = @items;` is the first item, and
  `my $last = (4, 5, 6);` is 6. A sub that ends with `return @list` gives its count in scalar
  context. Don't write subs whose result depends on `wantarray`: return a list or a reference,
  and document which.
- Calls inside a list run in list context, which a hash or an argument list can't see. In
  `my %user = (role => 'user', name => $q->param('name'));`, a request with
  `name=x&name=role&name=admin` makes CGI.pm's `param` return three values, and the last `role`
  key wins. Write `scalar $q->param('name')`, or use the framework's call that returns one value.
- Report "nothing" with a bare `return;`, which gives an empty list in list context and `undef` in
  scalar context. `return undef;` gives a one-element list in list context, which is true:
  `if (my @rows = find_rows())` then succeeds when nothing was found.
- Arrays and hashes passed to a sub flatten into one list: in `my (@a, @b) = @_;`, `@a` takes every
  value and `@b` stays empty. Pass references, such as `merge(\@a, \@b)`.
- `@_`, `for`, `map`, and `grep` alias their values instead of copying them: assigning to `$_[0]`
  changes the caller's variable, and `s/ +$// for @lines` changes `@lines`. Signatures copy their
  arguments. To change a copy in `map`, use `s///r`.
- Only `undef`, `0`, `""`, and `"0"` are false. `"0.0"`, `"00"`, `"0E0"`, and `" "` are true. Test
  what you mean: `defined`, `length`, or `!= 0`.
- `$port = $arg || 8080` replaces a port of 0 as well as a missing one; `$port = $arg // 8080`
  replaces only `undef`.
- Compare strings with `eq`, `ne`, `lt`, and `cmp`, and numbers with `==`, `!=`, `<`, and `<=>`.
  `"abc" == "xyz"` is true, because both strings are the number 0. The default `sort` compares
  strings, so `sort 10, 9, 100` gives `10, 100, 9`; write `sort { $a <=> $b } @numbers`, and never
  declare your own `$a` or `$b`.
- A string becomes a number from its leading digits: `"12abc" + 0` is 12, with only a warning. To
  check that input is a number, match an anchored pattern, such as `/\A[0-9]+\z/`.
  Scalar::Util's `looks_like_number` accepts `Inf`, `NaN`, `1e5`, leading spaces, and a trailing
  newline.
- `index` returns -1, which is true, when the text isn't found, and 0, which is false, when it is
  found at the start. Write `if (index($s, $part) >= 0)`.
- `split` drops empty fields at the end: `split /,/, 'a,b,,'` gives two fields. Pass a limit of -1
  to keep them. Its first argument is always a pattern, so `split '.', '1.2.3.4'` returns an empty
  list; write `split /\./`. Parse CSV with Text::CSV, not `split`.
- `$1` and the other capture variables keep their values from the last match that succeeded. Use
  them only inside the `if` of a match that succeeded, or take captures as a list:
  `my ($year) = $date =~ /\A([0-9]{4})-/ or die "Bad date: $date\n";`.
- Hash order differs between runs of the same program, so sort keys for output, for tests, and for
  anything you compare. `each` keeps one hidden position for each hash, which `keys` resets and
  every loop shares; loop with `for my $key (sort keys %h)` instead.
- Reading a nested key creates the levels above it (autovivification):
  `if ($h{user}{name})` adds an empty `$h{user}`. Check each level first:
  `if ($h{user} && $h{user}{name})`.
- Never write `my $x = … if $condition;`. `perlsyn` says that a `my` with a statement modifier
  behaves in an undefined way, and in practice the variable can keep its value between calls.
- `while (<$fh>)` assigns to the global `$_`, which a caller may be using. Read into a lexical:
  `while (my $line = <$fh>)`.
- `next` and `last` don't work inside `do { … } while`, which isn't a loop. Use a `while` loop.
- A hash key that looks like a word is a string: `$h{shift}` is the key `"shift"`, and with
  `use constant MAX => 10;`, `$h{MAX}` is the key `"MAX"`. Write `$h{+shift}` or `$h{MAX()}`.
- Use `my` for variables and `our` only for package variables that other code must reach, such as
  `$VERSION`. Change a global such as `$/` or `$,` only with `local`, in the smallest block.

## Errors and exceptions

- Follow the **Errors** design. Report a failure by throwing an exception, not by returning a
  value the caller may forget to check. Give a distribution one base exception class and a
  subclass for each kind of failure, so a caller can catch everything it throws, or one failure.
- In a module, report a caller's mistake with `croak` from Carp, so the message names the caller's
  line rather than the module's, and use `confess` where you want a stack trace.
- A `die` message that ends with `\n` gets no `at FILE line N.` suffix. End messages for users with
  `\n` in scripts, and leave it off messages that a developer must trace.
- Catch exceptions with `try`/`catch` on perl 5.40 and later:
  `try { … } catch ($e) { … }`. A `return` inside `try` returns from the enclosing sub. In
  Try::Tiny, the blocks are anonymous subs, so a `return` there leaves only the block.
- On older perls, test the result of the `eval`, not `$@`:
  `eval { …; 1 } or do { my $error = $@ || 'Unknown error'; … };`. Before 5.14, a destructor
  could empty `$@` before you read it, and an exception object can be false, while the `eval`'s
  result is reliable on every version.
- Check an exception's class with the `isa` operator (stable in 5.36): `$e isa My::X::NotFound`.
  It returns false for a string or an unblessed reference, while the method call
  `$e->isa('My::X::NotFound')` dies when `$e` is `undef` or an unblessed reference.
- Catch only what you can handle, and throw the rest again with `die $e`. Never write an `eval`
  or `try` that ignores its error.
- `$SIG{__DIE__}` runs for every `die`, even one inside an `eval` or `try` that will catch it.
  Don't set it in library code; where an application needs one, `local`ize it.
- `$!` holds the operating system's error only right after a call fails. Read it at once, and name
  the path in the message: `open(…) or die "Can't open '$path': $!";`. Use the low-precedence
  `or`, not `||`, after a call without parentheses: in `open my $fh, '<', $path || die …`, the
  `||` applies to `$path`, so a failed `open` goes unnoticed.
- `use autodie;` (core since 5.10.1) makes `open`, `close`, `rename`, `unlink`, and the other
  built-in functions throw when they fail, within its lexical scope. Its `:all` set also covers
  `system`, but needs IPC::System::Simple, which isn't a core module.
- Check `close` on every file you wrote: a full disk or a network file system often reports a
  write error only when the file closes. On a pipe, `close` returns false and sets `$?` when the
  command fails.
- Call `exit` only from a script's entry point, never from a module.

## Files, processes, and the network

- Open files with three arguments and a lexical filehandle:
  `open my $fh, '<:encoding(UTF-8)', $path or die "Can't open '$path': $!";`. Use `'<:raw'` for
  binary data. Never use the two-argument form, `open($fh, $path)`: a name that starts with `>`
  truncates a file, and one that ends with `|` runs a command.
- Read the files named on the command line with `<<>>`, not `<>` or `<ARGV>`, which open each name
  with two-argument `open`, so a file named `rm -rf ~ |` runs a command.
- Make temporary files and folders with File::Temp. To replace a file that must never be left half
  written, write a temporary file in the same folder, close it and check the result, then move it
  into place with `rename`, which happens in one step on POSIX systems.
- Don't check whether a file exists and then create it: another process can create it in between.
  Create it with `sysopen` and the `O_CREAT | O_EXCL` flags from Fcntl, which fails if it exists.
- Run other programs with a list, which starts the program without a shell:
  `system('git', 'log', '--', $path) == 0 or die "git failed: $?";`. Put `--` before arguments
  from input when the program accepts it. A one-string `system` or `exec`, backticks, `qx//`, and
  `open` with `|` hand the string to `/bin/sh` when it holds shell syntax.
- `system(@cmd)` with a one-element `@cmd` is the one-string form, which can still reach the shell.
  Write `system { $cmd[0] } @cmd`, which never uses one.
- Capture a program's output without a shell with the list form of a pipe open,
  `open my $out, '-|', 'git', 'log', '--', $path or die …;`, or with IPC::Open3, which also
  separates standard error.
- After `system`, `$?` is -1 if the program didn't start, `$? & 127` is the signal that ended it,
  and `$? >> 8` is its exit status.
- Set the timeout of every network call to what the call can afford. HTTP::Tiny waits 60 seconds
  and LWP::UserAgent waits 180 seconds by default.

## Logging and output

- Follow the **Logging** setup. Library code doesn't print: it throws exceptions, and logs through
  the **Logging** facility, such as Log::Any, which logs nothing until the application chooses
  where logs go.
- Warn from a module with `carp`, which names the caller's line, rather than `warn`.
- Don't build an expensive message that the log level discards: check the level first, such as
  with Log::Any's `if ($log->is_debug)`, or use a formatting call such as `$log->debugf(…)`.
- Never log passwords, tokens, session IDs, or personal data, including through a dump of an
  object or a request that holds one.
- Don't leave `print STDERR`, Data::Dumper calls, or `$DB::single = 1` breakpoints behind.

## Time, numbers, and money

- Store and compare instants in Coordinated Universal Time (UTC), as epoch seconds or ISO 8601
  strings with an offset, and convert to a user's time zone only to show a time. Use Time::Piece,
  a core module, or DateTime where the **Dependency policy** allows it.
- `localtime` and `gmtime` in list context count months from 0 and years from 1900, and in scalar
  context return a string. Format them with Time::Piece or `POSIX::strftime`, not by hand.
- Get the current time from a clock the code receives, so tests can set it.
- `time` counts whole seconds. Measure durations with Time::HiRes and
  `clock_gettime(CLOCK_MONOTONIC)`, not with `time`, which jumps when the system clock is set.
- Floats are binary: `0.1 + 0.2 == 0.3` is false, and `sprintf('%.2f', 1.005)` gives `1.00`,
  because 1.005 is stored as slightly less. Keep money as an integer count of the smallest unit,
  or in Math::BigInt or Math::BigFloat, both core modules.
- `int` cuts toward zero: `int(-3.7)` is -3. Round down with `floor` from `builtin` (5.40) or
  POSIX.
- `%` takes the sign of its right operand: `-7 % 3` is 2, and `7 % -3` is -2.
- An integer result too large for perl's native 64-bit integers silently becomes a float, which is
  exact only up to 2**53: `18446744073709551615 + 1` prints `1.84467440737096e+19`. Keep large
  numbers, such as IDs from other systems, as strings or Math::BigInt.

## Text for users and languages

This section covers the text a program shows people: its pages, emails, and console output, and
its errors as the user sees them. With "English only" as the **Languages** value, the first two
points still apply, so the program can be translated later.

- Perl's strings hold characters, and files, sockets, `@ARGV`, and `%ENV` deliver bytes. Decode
  bytes into characters where they enter and encode where they leave:
  - Give each filehandle an `:encoding(UTF-8)` layer, and set standard input, output, and error
    with `use open qw(:std :encoding(UTF-8));`.
  - Decode other bytes with `Encode::decode('UTF-8', $bytes, Encode::FB_CROAK)`, which dies on
    invalid input.
  - Never read input through the `:utf8` layer, which doesn't check the bytes; `perlunifaq` warns
    that it can lead to security breaches.
  - `use utf8;` only says the source file is UTF-8. It doesn't change any input or output.
  - A "Wide character" warning means characters reached a handle with no encoding layer.
- Keep user-facing text in the **Languages** catalogs, and look it up with the project's library,
  such as Locale::TextDomain: `__x('Hello, {name}', name => $name)`. Logs and exception messages
  are for developers: keep them in English and out of the catalogs.
- Translate the whole template, then fill it in. Never build a sentence from pieces, and never
  choose a word form with `$count == 1`. Use the plural call, such as Locale::TextDomain's
  `__nx`, so each language's catalog supplies its own plural rules: English has two forms, and
  Arabic has six.
- Format dates, numbers, and currencies for the user's locale through the **Framework** or a
  locale library. Don't call `POSIX::setlocale` or `use locale` in a server: the locale belongs to
  the whole process, so one request's setting leaks into others.
- `length` counts characters (code points), not what a reader sees: "é" written as "e" plus a
  combining accent has a length of 2. Count and cut what readers see with `\X`, which matches one
  visible character (a grapheme cluster). Normalize with Unicode::Normalize's `NFC` before you
  compare, compare without case with `fc($a) eq fc($b)`, which folds "ß" to "ss" where `lc`
  doesn't, and sort text for people with Unicode::Collate.
- In character strings, `\d` matches the digits of every script, such as the Arabic-Indic "٣",
  which perl treats as the number 0 with a warning. Validate with `[0-9]` or the `/a` flag.
- When you insert a name or a number into a sentence in a right-to-left language, wrap it in the
  invisible isolation marks FSI and PDI (U+2068 and U+2069), so it doesn't reorder the text around
  it.
- Treat translations you write as drafts, and list their keys in your report for a native speaker
  to review.

## Untrusted input

Treat every byte from outside the program as possibly malformed or hostile, especially in the
**Untrusted input** code.

- **Commands.** Run programs only with a list, never a string, as "Files, processes, and the
  network" says, and never pass input to backticks, `qx//`, or two-argument `open`.
- **SQL.** Pass values as DBI placeholders:
  `$dbh->selectrow_hashref('SELECT * FROM users WHERE email = ?', undef, $email)`, or `prepare`
  followed by `execute(@values)`. Never interpolate input into SQL. Choose column names and sort
  directions from an allowlist, and escape `%`, `_`, and the escape character in a `LIKE`
  pattern. In DBIx::Class and SQL::Abstract, never put input in literal SQL (`\"…"`). Connect with
  `RaiseError => 1` and `PrintError => 0`, so a failed statement throws.
- **HTML.** Escape every value for where it goes. Template engines differ: Mojolicious escapes
  `<%= %>` and not `<%== %>`, and Text::Xslate escapes by default, but Template Toolkit and
  HTML::Template escape nothing unless told to, with TT's `| html` filter or HTML::Template's
  `default_escape` option. To accept HTML from users, clean it with an allowlist sanitizer.
- **Code and objects.** Never pass input to string `eval`, `do FILE`, `require`, `s///ee`, or a
  pattern under `use re 'eval'`, each of which runs code that input chose. Never call a sub or
  method that input names through a symbolic reference (`&{"handle_$action"}`) or `can`; look it
  up in a hash of allowed code references. Never load outside data with Storable, whose
  documentation says it can't be configured to process untrusted data safely, or by `eval`ing
  Data::Dumper output. Accept JSON, decoded with JSON::PP or Cpanel::JSON::XS, which build only
  plain hashes, arrays, and scalars.
- **Paths.** `File::Spec->catfile($root, $name)` keeps `..` in `$name`, and `canonpath` doesn't
  remove it either. Resolve the joined path with `Cwd::realpath`, which also follows symbolic
  links, and check that the result starts with the root's resolved path plus `/` before you open
  it.
- **Regular expressions.** `$` matches before a final newline, so `/^[0-9]+$/` accepts `"123\n"`,
  and with `/m`, `^` and `$` match at every line. Anchor validation patterns with `\A` and `\z`.
  Never interpolate input into a pattern; match literal text with `\Q$text\E` or `quotemeta`.
  Perl has no time limit for a match, and a pattern can take exponential time on crafted input:
  `/^((ab)+\2?)+$/` more than doubles its time with each extra `ab` in a string that doesn't
  match. Limit the length of input before you match it, and keep backreferences and nested
  quantifiers out of patterns that run on input.
- **Taint mode.** Where the code runs under `-T`, untaint a value only by capturing it from an
  anchored pattern that allows exactly the valid forms, never with `/(.*)/`.
- **Mass assignment.** Copy only the fields you expect into a record. Never pass a whole parameter
  hash to `create`, `update`, or a constructor.
- **Sizes.** Limit the size of every body, upload, and collection you accept, in the web server and
  in the code, before you parse it. `readline` reads until a newline, so a file with no newlines
  arrives whole; read untrusted streams with `read` and a size. Set the JSON decoder's
  `max_depth` and `max_size`.
- **Format strings.** Never pass input as the format of `sprintf` or `printf`; pass it as an
  argument to `'%s'`.
- **Secrets and passwords.** `rand` isn't random enough for secrets. Make tokens from the operating
  system's generator, through a module such as Crypt::URandom or by reading `/dev/urandom`.
  Compare secrets in constant time, so the time taken doesn't reveal where two values differ, and
  hash passwords with Argon2 or bcrypt, through Crypt::Argon2 or Crypt::Bcrypt, never with
  `crypt` or a plain digest.
- **Certificates.** Keep Transport Layer Security (TLS) checks on. Never set IO::Socket::SSL's
  `SSL_verify_mode` to `SSL_VERIFY_NONE`, LWP's `verify_hostname` to 0, or HTTP::Tiny's
  `verify_SSL` to false. HTTP::Tiny verifies certificates by default only since version 0.083;
  pass `verify_SSL => 1` where an older one may run.
- **XML.** Parse with XML::LibXML and pass `load_ext_dtd => 0`, `expand_entities => 0`, and
  `no_network => 1`, so a document can't read local files or reach the network. XML::Simple's
  documentation asks that new code not use it.
- **Redirects and outgoing requests.** Redirect only to a path or an allowlisted host, never to a
  URL taken from a parameter as it is (an open redirect). Fetch a URL that input chose only after
  you check its host against an allowlist, so a request can't reach internal addresses
  (server-side request forgery, or SSRF).
- Protect every form that changes data against cross-site request forgery (CSRF), with the
  **Framework**'s check, such as Mojolicious' `csrf_protect` validation.

## Processes, workers, and jobs

- Follow the **Concurrency** model.
- Perl's `threads` module gives each thread its own copy of the interpreter, and its documentation
  says their use is officially discouraged. Run work in parallel in separate processes, and wait
  on I/O with an event loop.
- A preforking server, such as Starman or hypnotoad, serves many requests in each worker process.
  Package variables, `state` variables, and `my` variables at file scope keep their values from
  one request to the next in a worker, and aren't shared with other workers. Keep data for one
  request out of them.
- After a fork, the child shares the parent's sockets and database connections. Connect with DBI's
  `AutoInactiveDestroy` attribute, so a child that exits doesn't close the parent's connection,
  and open new connections in the child.
- Reap every child process with `waitpid`, or it stays a zombie until its parent exits.
- In an event loop, never block: no `sleep`, blocking database calls, or blocking HTTP clients in a
  callback. Handle the failure of every Future or promise you create.
- Keep signal handlers short: set a flag or `die`, and do the work in the main code. Perl delivers
  signals between operations, which keeps handlers safe but can delay them.
- Make background jobs idempotent (safe to run twice), because most queues deliver a job at least
  once. Pass IDs in a job's payload, not whole records, and load the record when the job runs.

## Databases

- Follow the **Database** value.
- Change the schema only with a new migration, and never edit a migration that has run anywhere
  else. Write each one so that the code already running keeps working while it runs: add a column
  as nullable or with a default, deploy the code that writes it, fill in the old rows, and only
  then make it required.
- Turn on the driver's option that returns text columns as character strings, so text from the
  database needs no decoding.
- Keep a change to several rows or tables in one transaction: `begin_work`, then `commit`, with
  `rollback` in the `catch`, or DBIx::Class's `txn_do`. Keep transactions short, with no HTTP calls
  inside one.
- Load related rows in one query, not one query for each row (the N+1 query problem), with a join
  or DBIx::Class's `prefetch`.
- Enforce uniqueness and references in the database, with unique indexes and foreign keys, not only
  in Perl: two requests can both check that an email is free at the same time.

## Native code

- Follow the **Native code** value. Prefer pure Perl. An XS module needs a C compiler on every
  machine that installs it, brings C's memory bugs into the process, and must be rebuilt for each
  new 5.x series, because each series changes perl's binary interface.
- Installing a distribution runs its `Makefile.PL` or `Build.PL`, so installing a module runs its
  code. Weigh that as part of the **Dependency policy**.
- Load a C library through FFI::Platypus behind one module of its own, with exact types for every
  function.

## Performance

- Measure before you optimize: Devel::NYTProf for whole programs
  (`perl -d:NYTProf script.pl`, then `nytprofhtml`), and the core Benchmark module's `cmpthese`
  for small comparisons. Most slow pages wait on the database.
- Look items up in a hash instead of searching a list with `grep` inside a loop.
- Compile a pattern once with `qr//` outside a loop, and pass large arrays, hashes, and strings by
  reference instead of copying them.
- Sort by an expensive key by computing each key once, with a Schwartzian transform (`map` to
  pairs of key and value, `sort` on the key, `map` back to the values).
- On perls before 5.20, any use of `$&`, `` $` ``, or `$'` slows every match in the program; use
  captures instead.

## Public APIs

- In the **Public API**, each of these breaks callers: removing or renaming a module, sub, method,
  or exported name; changing a sub's required arguments; changing what it returns, in either
  context, or what it throws; changing a default that callers rely on; and adding names to
  `@EXPORT`. Ask before you make one, and mark it as `commits.md` requires.
- Add new options as named arguments with defaults, so existing calls keep working.
- Deprecate before you remove. Warn with `warnings::warnif('deprecated', 'Use load_all instead')`,
  which respects the caller's warning settings, and say so in the POD, for at least one minor
  release before the name goes.
- Pick one form of `$VERSION` and keep it. Decimal versions compare as decimal numbers, so 1.10 is
  lower than 1.9: give every release the same number of digits after the point (1.09, then 1.10).
  Quote decimal versions, `our $VERSION = '1.10';`, because the number `1.10` is 1.1. Dotted
  versions, `package My::Module v1.2.3;`, compare part by part.
- Make breaking changes only in a new major version, and list them in the `Changes` file.

## Documentation

Three kinds of docs describe a distribution, and each has its own reader:

- POD, which `perldoc` shows and MetaCPAN renders as each module's page.
- The README, which is the distribution's page in the repository and the first thing a new user
  reads.
- The `Changes` file, which lists what each release changed.

Keep all three true. A change to behavior, an argument, an exception, or an option updates every
one of them that describes it, in the same change.

### POD

- Give every public module POD with these sections, in this order:
  - `NAME`: `My::Module - one-line summary`, which MetaCPAN and the CPAN index show as the
    module's abstract.
  - `SYNOPSIS`: a short example that runs.
  - `DESCRIPTION`: what the module does and when to use it.
  - A section for each public sub or method, or `METHODS` and `FUNCTIONS` sections, each giving the
    arguments, the result in each context, and the exceptions a caller should handle.
  - `DIAGNOSTICS`, `SEE ALSO`, `AUTHOR`, and `COPYRIGHT AND LICENSE`.
- State only what the code does. A claim about cost, ordering, safety across processes, or a limit
  must match the code, so check it there or in a test before you write it. Describe planned
  behavior as planned, never in the present tense.
- Check POD with `podchecker`, and in the **API docs** tests, such as Test::Pod.
- Write code comments that explain why, not what, and keep them true when the code changes.
  Delete commented-out code instead of leaving it.

### Distribution READMEs

Give each of the **Published distributions** a `README.md` in this shape, or generate it from the
main module's POD so the two can't disagree:

1. `# <Distribution-Name>`, then one short paragraph on what the distribution is and does.
2. `## Installation`: `cpanm My::Module`, and the **Perl versions** it supports.
3. `## Usage`: a short example that runs, then what a user must know to avoid errors.
4. `## Status`: the version and how stable the API is. Then, kept apart, what is built today, what
   is left out by design, and what is planned.
5. `## Documentation`: links to the module on MetaCPAN, the distribution's write-up in the
   **Design docs**, and the project.
6. `## License`: the license, with a link to the license file.

- Run the README's and the SYNOPSIS's examples in a test, so an example that stops working fails
  the build.

### Distribution metadata

For each of the **Published distributions**, give the build file everything the CPAN metadata
(`META.json`) needs. In `Makefile.PL`, that is `NAME`, `VERSION_FROM`, `ABSTRACT_FROM`, `AUTHOR`,
`LICENSE` (a CPAN::Meta license name such as `perl_5` or `mit`), `MIN_PERL_VERSION` from the
**Perl versions**, and the prerequisites for each phase (`CONFIGURE_REQUIRES`, `TEST_REQUIRES`,
and `PREREQ_PM`). Add `META_MERGE` with `'meta-spec' => { version => 2 }` and `resources` that link
the repository and the bug tracker. List every shipped file in `MANIFEST`, and keep a `Changes`
file with an entry for every release.

## Tests

- Follow the **Test layout**. Where `testing.md` is adopted, it sets how strict and complete the
  tests must be.
- Give every behavior change a test. Start every bug fix with a test that fails before the fix.
- Write tests with Test2::V0 (core since 5.40) or Test::More, and end each file with
  `done_testing;`.
- Name each test for the behavior it checks, such as
  `is($total, 1050, 'adds tax to the subtotal');`, not `'works'`.
- Run the test files in random order with `prove --shuffle`, and keep them independent: no shared
  files, ports, or database rows that another file needs.
- Check exceptions by class: `isa_ok(dies { parse('') }, ['My::X::Parse'], 'rejects empty input');`
  in Test2::V0. Check the message only where the message itself is the contract.
- Check that code warns where it should and nowhere else, with Test2::V0's `warnings { … }`. A
  test run that prints warnings hides the next new one.
- Block real network calls in tests, and test web code through the **Framework**'s test client,
  such as Test::Mojo or Plack::Test, so a test can't depend on a service being up.
- Stub only what the test can't control, such as the network or the clock, with Test2::Mock or the
  module the **Dependency policy** allows.
- Test the edges: empty, one, the maximum, one past the maximum, `undef`, and malformed input, and,
  because of Perl's conversions, `"0"`, `"0.0"`, `"12abc"`, a value with a trailing newline, and
  digits from other scripts.
- Measure coverage with Devel::Cover (`cover -test`) where the **Dependency policy** allows it.
- Keep author tests, such as POD and Perl::Critic checks, in `xt/`, where installs don't run them.
- Run the tests on every version in the **Perl versions**.

## Style, lints, and the toolchain

- Format with Perl::Tidy and lint with Perl::Critic, as the **Lint configuration** sets them, and
  don't hand-format against them. Follow Perl's names: `snake_case` for subs and variables,
  `CamelCase` parts for packages (`My::Invoice::Parser`), and `UPPER_CASE` for constants.
- Write each construct one way across the code: either postfix (`$ref->@*`) or circumfix
  (`@{$ref}`) dereferencing, and either signatures or `@_` unpacking. Use `unless` only for a
  single condition with no `else`.
- Print to a filehandle in braces, `print {$fh} $line;`, which makes the handle impossible to
  mistake for a value.
- When a Perl::Critic policy is wrong in one place, turn it off for that line or block alone, by
  name, with the reason in a comment above it:
  `## no critic (BuiltinFunctions::ProhibitStringyEval)`. Never write a bare `## no critic`, which
  turns off every policy. Turn on `Miscellanea::ProhibitUnrestrictedNoCritic`, which reports an
  annotation that names no policy, and `Miscellanea::ProhibitUselessNoCritic`, which reports one
  that hides nothing. Their severities, 3 and 2, are below `perlcritic`'s default of 5, so the
  **Lint configuration** must lower the severity or include them by name.
- Turn off a warning only by category, in the smallest block, with a reason:
  `no warnings 'recursion';`. Never write a bare `no warnings;`.
- Don't write `use warnings FATAL => 'all'` in code that other projects use: a later perl that
  adds a warning then stops a program that worked.
- Keep the **Perl versions**. Don't change a `use v5.xx` line, `MIN_PERL_VERSION`, or
  `.perl-version` as a side effect of another task; a version change is a change of its own.

## Dependencies

- Follow the **Dependency policy**. Never add a module without asking. When you propose one, say
  what it does that perl, the core modules, the **Framework**, or existing code can't, and give
  its license, how well it is maintained, how many modules it brings in, whether it needs a C
  compiler, and its results on CPAN Testers.
- Declare every module the code loads with the **Dependency tool**, including core modules whose
  newer versions you rely on, with the lowest version that has what you use:
  `requires 'List::Util', '1.45';` for `uniq`.
- In a distribution, declare lower bounds only, so users can upgrade. In an application, commit
  the lock file, such as Carton's `cpanfile.snapshot`, update it in the same change as the
  `cpanfile`, and install from it in continuous integration (CI) and deployment, such as with
  `carton install --deployment`, so the versions that were tested are the versions that run.
- Run every command against the project's modules, such as through `carton exec`, so it uses the
  locked versions.
- Run CPAN::Audit (`cpan-audit deps .`) in CI, which reports dependencies with known
  vulnerabilities.
- Get modules from CPAN, or a mirror the **Dependency policy** names. Take a module from a Git
  repository only with the user's approval, and pin it to a tag or a commit, never a branch.

## Before finishing

1. Run every **Check commands** command and read its output. Fix every warning, including warnings
   that perl prints while the tests run, not only the errors.
2. Run the tests on each version in the **Perl versions** that you can, and say which you
   couldn't.
3. If you changed dependencies, check that the lock file is in the same change, that installing
   from it succeeds, and that CPAN::Audit reports nothing new.
4. If you changed public subs, POD, or a README, run `podchecker` on the changed modules, run the
   examples, and reread the changed prose against the code.
5. If you changed what a published distribution ships, build it, for example with
   `perl Makefile.PL && make dist`, and list what the archive holds with `tar -tzf`. Check that
   the README, the license, `Changes`, `META.json`, and every module under `lib/` are there, and
   that tests' scratch files, secrets, and `local/` aren't. Run `make disttest`, which runs the
   tests from the built archive.
6. Review your diff as a reviewer would. Look for `print STDERR`, Data::Dumper, and `$DB::single`
   left behind, `no strict` or a bare `no warnings`, a bare `## no critic`, two-argument `open`,
   `<>` instead of `<<>>`, a one-string `system` or backticks with input, string `eval`,
   interpolation into SQL or a pattern, `$` instead of `\z` in a validation pattern, `rand` for a
   secret, an `eval` whose error is ignored, `return undef`, `my … if`, unsorted hash keys in
   output, and missing docs or tests. Then report what you ran, what you didn't, and what remains.
