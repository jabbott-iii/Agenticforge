---
paths:
  - "**/*.php"
  - "**/*.phtml"
  - "**/*.twig"
  - "**/composer.json"
  - "**/composer.lock"
  - "phpunit.xml"
  - "phpunit.xml.dist"
  - "phpstan.neon"
  - "phpstan.neon.dist"
  - "phpstan-baseline.neon"
  - "psalm.xml"
  - "psalm.xml.dist"
  - ".php-cs-fixer.php"
  - ".php-cs-fixer.dist.php"
  - "phpcs.xml"
  - "phpcs.xml.dist"
  - ".phpcs.xml"
  - ".phpcs.xml.dist"
  - "rector.php"
  - "infection.json5"
  - "**/php.ini"
  - ".php-version"
---

# PHP standards

These rules cover the PHP in this repository: web applications, libraries, command-line tools,
queue workers, templates, tests, and the Composer and tool settings around them. They describe how
a senior engineer writes PHP. Docblocks, error messages, and other text follow `writing.md` in this
folder. The HTML, CSS, and JavaScript that templates send to browsers also follow
`web-front-end.md` where it is adopted.

Modern PHP has native types, enums, and readonly properties, and static analyzers check the
generic types that docblocks add, so tools can catch most of the language's old traps before the
code runs. The traps remain wherever code doesn't use them: `==` comparisons that convert their
operands, built-in functions that return `false` instead of throwing, array keys that change type,
and output that nothing escapes. Much of this rule is about writing code in which the types, the
static analyzer, and the framework do that work.

Apply these rules to code you write or edit. Don't rewrite existing code only to make it conform;
fix a passage when you are already changing it, and mention anything else you notice.

## Project details

A repository fills in this section when it adopts the rule, and the rest of the rule refers to
each value by its bold name. If a value still reads `[FILL IN: …]`, the rule isn't set up here
yet. Work out that value from the repository itself, and tell the user which values are missing
so they can fill them in.

- **Packages:** [FILL IN: the Composer packages, their namespaces, and what each is for, for
  example one application whose `App\` namespace maps to `src/` through the PHP Standards
  Recommendation (PSR) 4 autoloading in `composer.json`, or `packages/<name>/` with a
  `composer.json` each]
- **PHP versions:** [FILL IN: every PHP version the code must run on, the `php` constraint in
  `require` in `composer.json` that states them, and the version production runs, for example
  `"php": "^8.4"`, tested on 8.4, 8.5, and 8.6, with production on 8.5]
- **Framework:** [FILL IN: the framework and template engine, with their versions, for example
  Symfony 7.4 with Twig, Laravel 13 with Blade, a WordPress plugin, or "none"]
- **Runtime:** [FILL IN: how PHP runs in production and where its `php.ini` settings live, for
  example PHP-FPM (the FastCGI Process Manager) behind nginx, with settings in
  `docker/php/conf.d/`, FrankenPHP in worker mode, queue workers that Supervisor starts, or a
  command-line tool only]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  `composer validate --strict`, `vendor/bin/php-cs-fixer check`, `vendor/bin/phpstan analyse`, and
  `vendor/bin/phpunit`, or one `composer check` script that runs them]
- **Lint configuration:** [FILL IN: the formatter and linter, the style they enforce, and where
  they are set, for example PHP-CS-Fixer with its `@PER-CS` rule set in `.php-cs-fixer.dist.php`,
  or PHP_CodeSniffer with its `PSR12` standard in `phpcs.xml.dist`]
- **Static analysis:** [FILL IN: the static analyzer, its level, its baseline, and the code it
  covers, for example PHPStan at level 10 with phpstan-strict-rules in `phpstan.neon.dist`, with
  known errors listed in `phpstan-baseline.neon`, covering `src/` and `tests/`]
- **Dependency policy:** [FILL IN: "none" if no third-party packages are allowed, or how a package
  gets approved and where approved packages are listed, for example `docs/dependency-policy.md`]
- **Errors:** [FILL IN: the exception design, for example exceptions in `App\Exception\` that
  implement one `App\Exception\ExceptionInterface`, mapped to HTTP responses by the framework's
  exception handler and to exit codes in console commands]
- **Logging:** [FILL IN: how code reports diagnostics, for example a PSR-3 logger from Monolog,
  injected into each service and configured in `config/packages/monolog.yaml`, and which code may
  write to stdout or stderr]
- **Database:** [FILL IN: the databases, how code reaches them, and where schema changes live, for
  example PostgreSQL 17 through Doctrine ORM with migrations in `migrations/`, PDO with the SQL in
  `src/Repository/`, or "none"]
- **Languages:** [FILL IN: the languages users see the program's text in, which are right to left,
  where that text lives, for example XML Localization Interchange File Format (XLIFF) files in
  `translations/messages+intl-icu.<locale>.xlf`, Laravel's `lang/<locale>/` files, or gettext
  catalogs, and who reviews translations, or "English only"]
- **Untrusted input:** [FILL IN: the code that reads data from outside the program (requests,
  uploads, webhooks, queue messages, files, and other services' responses), and where their limits
  are defined, or "none"]
- **Native code:** [FILL IN: the PHP extensions the code needs, declared as `ext-…` packages in
  `composer.json`, and any code that leaves PHP, such as a custom extension written in C or a C
  library loaded through PHP's foreign function interface (FFI), and what approval new native code
  needs]
- **Public API:** [FILL IN: the classes, interfaces, and functions that other code uses, how
  internal ones are marked, and how breaking changes are caught, for example every class not
  marked `@internal`, checked by Roave BackwardCompatibilityCheck, or "none"]
- **Published packages:** [FILL IN: the packages published on Packagist, the main Composer
  package registry, each of which needs its own README and `composer.json` metadata, or "none"]
- **API docs:** [FILL IN: how the API reference is built from docblocks, for example phpDocumentor
  writing `docs/api/`, or "docblocks only"]
- **Design docs:** [FILL IN: where each package's design is written up, for example
  `docs/packages/<package>.md`, or "none"]
- **Test layout:** [FILL IN: the test framework, folders, and naming, and the versions the tests
  run on, for example PHPUnit with `tests/Unit/` and `tests/Integration/` mirroring `src/`, files
  named `*Test.php`, and suites in `phpunit.xml.dist`, run on every version in the
  **PHP versions** in continuous integration (CI)]

## Decisions that are the user's

Stop and ask the user before you:

- add a dependency, including a development tool, a Composer plugin, or a PHP extension;
- change a public API, a route or URL, a console command or its options, a stored or exchanged
  data format, a queue message, or a database schema;
- change the **PHP versions**, the **Framework** or its major version, or the **Runtime**;
- change `php.ini` settings, session or cookie settings, or the **Framework**'s security settings,
  such as authentication, protection against cross-site request forgery (CSRF), or the list of
  trusted proxies;
- add native code, or turn on FFI;
- run code or rebuild objects that the program didn't ship, with `eval`, `unserialize`, an
  `include` of a computed path, or a plugin loader;
- or weaken the **Static analysis** level, a lint rule, a test, or a check, or add an entry to the
  baseline.

## Making a change

- **Read first.** Read the code around a change and the tests that cover it, and check the
  **Packages** to find where new code belongs. Before you write a helper, check what the
  **Framework** already provides, such as validation, the service container, the translator, and
  the cache, and check PHP's own functions: the `array_*`, `str_*`, and `mb_*` families and
  `filter_var` already hold many.
- **Check each step.** After each step, run the tests for the class you changed, such as
  `vendor/bin/phpunit --filter InvoiceTest`, and run the **Static analysis** on the folder you
  changed, such as `vendor/bin/phpstan analyse src/Billing`. Both are much faster than the full
  check.
- **Fix the cause, not the symptom.** For a bug, first write a test that fails, then fix the bug
  and show the test passing. Don't add `??`, `?->`, `isset()`, or a `catch (\Throwable)` to step
  past a value that should never be missing; find out why it is missing.
- **Don't silence the checkers.** Never add the `@` operator, a `@phpstan-ignore` or
  `@psalm-suppress` comment, a baseline entry, a `mixed` type, or a `/** @var */` comment that
  overrides the type the analyzer worked out, only to make an error go away. Work out what the
  error is saying, then fix the types or the design.

## Know which PHP you are writing

- Write code that runs on every version in the **PHP versions**: use only what the oldest of them
  has. Before you use a feature, check the PHP manual's migration guide for the version that added
  it, such as "Migrating from PHP 8.3.x to PHP 8.4.x". The main additions of recent versions are:
  - 8.0: union types, named arguments, `match`, the nullsafe operator `?->`, constructor property
    promotion, attributes, `mixed`, and `str_contains`, `str_starts_with`, and `str_ends_with`.
  - 8.1: enums, readonly properties, first-class callable syntax (`strlen(...)`), the `never`
    return type, fibers, intersection types, `new` in initializers such as parameter defaults,
    and `array_is_list`.
  - 8.2: readonly classes, disjunctive normal form (DNF) types such as `(A&B)|null`, standalone
    `null`, `false`, and `true` types, the `Random` extension, and `#[\SensitiveParameter]`. It
    deprecated dynamic properties (properties that a class doesn't declare).
  - 8.3: typed class constants, `#[\Override]`, and `json_validate`.
  - 8.4: property hooks, asymmetric visibility (`public private(set)`), `#[\Deprecated]`, lazy
    objects, `array_find`, `array_any`, and `array_all`, an HTML5 parser in `Dom\HTMLDocument`,
    and `BcMath\Number`. It deprecated implicitly nullable parameters such as `Foo $x = null`;
    write `?Foo $x = null`.
  - 8.5: the pipe operator (`|>`), `clone` with new property values, `#[\NoDiscard]`,
    `array_first` and `array_last`, closures in constant expressions, and the URI extension, with
    `Uri\Rfc3986\Uri` and `Uri\WhatWg\Url`. It deprecated the backtick operator, the cast names
    `(integer)`, `(boolean)`, `(double)`, and `(binary)`, and `null` as an array key.
  - 8.6: partial function application (a call with `?` or `...` placeholders for some arguments,
    which returns a closure that takes them), default values for readonly properties, `clamp()`,
    the `Time\Duration` class, the `SortDirection` enum, and `#[\Override]` on class constants. It
    turned on strict mode, the `HttpOnly` flag, and `SameSite=Lax` for session cookies by default,
    and deprecated `return` in a `finally` block and returning a value from a constructor.
- Set `config.platform.php` in `composer.json` to the oldest of the **PHP versions**, such as
  `"8.4.0"`. `composer update` then picks dependency versions that install on that version, even
  when your machine runs a newer PHP.
- Where versions really differ, compare `PHP_VERSION_ID`, as in `if (PHP_VERSION_ID >= 80400)`,
  and run the tests on both sides of the check.
- Each release deprecates features, and a later release removes them. Keep deprecations visible
  in development and tests (`error_reporting = E_ALL`), and fix each one when it first appears, so
  the next upgrade stays small. Rector, a tool that rewrites code by rule, can make many of these
  changes; review its diff like any other.
- Each PHP release from 8.2 on gets two years of bug fixes and two more of security fixes only,
  ending on December 31. Check the dates on php.net's "Supported Versions" page, and don't add a
  version that has reached its end of life.

## Design with types

- Start every PHP file with `declare(strict_types=1);`, right after the opening `<?php` tag.
  Without it, PHP converts a scalar argument to the declared type when it can: an `int` parameter
  accepts `"42"` as `42` and `true` as `1`. With it, both calls throw a `TypeError`. The setting
  covers the calls made from the file that declares it, built-in functions included, and the
  return values of the functions it declares. An `int` still widens to `float` in strict mode.
- Declare a type for every parameter, return value, property, and, from 8.3, class constant. Add
  docblock types only for what native types can't say, such as `list<Order>`,
  `array<string, int>`, `non-empty-string`, an array shape such as `array{id: int, name: string}`,
  or a generic class with `@template`. PHP doesn't check docblock types; the **Static analysis**
  does, so keep it passing.
- Avoid `mixed` and plain `array` in signatures. An array used as a record (`['id' => 1]`) can be
  missing any key or hold a misspelled one; make it a class with typed properties instead.
- Make invalid states unrepresentable:
  - Use an `enum` instead of string or integer constants. Back it with `string` or `int` only when
    the value is stored or sent, and convert with `Status::from()`, which throws on an unknown
    value, or `Status::tryFrom()`, which returns `null`.
  - Use a class for each state instead of one class whose properties are set only in some states.
  - Give IDs, amounts, and units classes of their own, such as `UserId` and `Money`, so a `UserId`
    can't be passed where an `OrderId` belongs.
- Parse at the boundary. Turn a request, a decoded JSON body, a database row, or console input
  into a typed object once, where it enters the program, with the **Framework**'s validation, so
  code inside never checks it again.
- Make value objects immutable: a `readonly class` (8.2) or `readonly` properties (8.1), with
  methods that return a changed copy. Use `DateTimeImmutable`, not `DateTime`, whose methods change
  the object that every holder shares.
- Make classes `final` unless they are designed to be extended. Share behavior through interfaces
  and composition, inject collaborators through the constructor, and keep no mutable state in
  static properties or globals.
- Mark each method that overrides a parent's method or implements an interface's with
  `#[\Override]` (8.3). PHP then reports an error when the parent's method is renamed or removed,
  instead of leaving yours behind as a new method that nothing calls.
- Use `match`, which compares with `===` and throws an `UnhandledMatchError` when no arm matches,
  instead of `switch`, which compares with `==` and falls through. When you `match` on an enum,
  list every case and leave out `default`, so the **Static analysis** reports each case that a new
  enum member leaves unhandled.
- Avoid magic methods (`__get`, `__set`, and `__call`) and dynamic properties, which hide from the
  static analyzer what a class holds. Dynamic properties are deprecated since 8.2.
- Organize namespaces by what the code does (`Billing`, `Import`), not by kind (`Helpers`,
  `Utils`). Keep functions short enough that none needs comments to separate its parts.

## Values, arrays, and common traps

- Compare with `===` and `!==`. `==` converts its operands first: `"1e3" == "1000"` is `true`,
  because both strings look like numbers, and so is `null == false`. PHP 8 fixed the worst case
  (`0 == "a"` is now `false`), but not these. `in_array` and `array_search` compare with `==` too,
  unless their third argument is `true`: `in_array("1e1", ["10"])` is `true`. PHPStan's
  phpstan-strict-rules extension reports each loose comparison.
- Don't test a value's truth when `0`, `"0"`, `""`, or an empty array is valid. The string `"0"`
  counts as false, so `if ($input)` and `empty($input)` both skip it. Compare explicitly:
  `$name !== ''`, `$count !== null`.
- `isset($row['key'])` is `false` when the key holds `null`. Use `array_key_exists('key', $row)`
  when `null` is a valid value.
- `strpos` returns 0 for a match at the start, so `if (strpos($text, 'x'))` misses it. Use
  `str_contains` or `str_starts_with`, or compare with `!== false`.
- Array keys change type. A string key that is a decimal integer, such as `"8"`, becomes the
  integer 8 (but `"08"` stays a string), `true` becomes 1, and `null` becomes `""`. `array_merge`
  renumbers integer keys, so `array_merge($usersById, $moreUsersById)` loses every ID. Use
  `$a + $b`, which keeps the first array's value for a key that both hold, or
  `array_replace($a, $b)`, which keeps the second's.
- `array_filter`, `array_unique`, and `unset` keep the remaining keys, so a list gets gaps, and
  `json_encode` writes a list with gaps as a JSON object: `json_encode(array_filter([1, 0, 2]))`
  is `{"0":1,"2":2}`. Call `array_values` before you encode a list, and check one with
  `array_is_list` (8.1).
- After `foreach ($items as &$item)`, `$item` still refers to the last element, and a later loop
  that assigns to `$item` overwrites it. Call `unset($item)` right after the loop, or avoid the
  reference and build a new array.
- Arrays behave as values: assigning or passing one gives the receiver its own copy. Objects
  don't: a function that receives an object can change the caller's object. `clone` copies only
  the top level, so the copy shares every object that the original's properties hold.
- `strlen`, `substr`, `strtolower`, `ucfirst`, `str_pad`, and `strrev` work on bytes, and can cut
  a multibyte UTF-8 character in half. Use the `mb_*` functions for text (see "Text for users and
  languages").
- Decode JSON with `json_decode($json, true, 512, JSON_THROW_ON_ERROR)`. Without the flag, invalid
  JSON returns `null`, the same value that the valid document `null` decodes to. Encode with
  `JSON_THROW_ON_ERROR` too: `json_encode` fails on a string that isn't valid UTF-8.
- Never use the `@` operator, which hides the warning that says what went wrong. Don't use
  `extract`, `compact`, variable variables (`$$name`), or `global`: the static analyzer can't
  follow them, and `extract` on input lets the input set any variable.
- Sort with `usort` and the `<=>` operator, which returns -1, 0, or 1. The sort functions change
  the array in place, and since 8.0 they keep equal elements in their original order. `sort`
  compares a mix of strings and numbers the way `<` does, treating numeric strings as numbers, so
  pass `SORT_STRING` or a comparator when the order matters.
- `assert()` doesn't run in production, where `php.ini` sets `zend.assertions = -1`. Never use it
  to check input.
- Call `exit` or `die` only in a command-line script's entry point. Everywhere else, throw an
  exception.
- Load classes through Composer's autoloader, not with `require_once`. Keep each file to one of
  two jobs, as PSR-1 says: declaring classes and functions, or doing work when it runs.

## Errors and exceptions

- Follow the **Errors** design.
- PHP reports a failure in one of three ways:
  - An exception (`Exception` and its subclasses), for a failure that a caller can handle.
  - An error (`Error` and its subclasses, such as `TypeError`, `ValueError`, and
    `DivisionByZeroError`), which means a bug in the calling code. Don't catch one to carry on.
  - A diagnostic (a warning, a notice, or a deprecation), which PHP reports while the code goes on
    with a fallback value, such as `null` for an array key that doesn't exist.
- Turn diagnostics into exceptions, so the program stops where something went wrong. The major
  frameworks do this in development. In plain PHP, register an error handler at the entry point:

  ```php
  set_error_handler(
      static function (int $severity, string $message, string $file, int $line): bool {
          if ((error_reporting() & $severity) === 0) {
              return false;
          }
          throw new ErrorException($message, 0, $severity, $file, $line);
      },
  );
  ```

  The check skips the diagnostics that `error_reporting` leaves out, including those that a
  dependency silences with `@`.
- Check every built-in function that reports failure through its return value: `file_get_contents`
  and `fopen` return `false`, `preg_match` returns `false`, and `array_search` returns `false`. The
  **Static analysis** reports a `string|false` passed where only a `string` belongs; handle the
  `false`, don't cast it away. Where a function can throw instead, make it throw:
  `JSON_THROW_ON_ERROR`, PDO's exception error mode (the default since 8.0), and mysqli's
  exception mode (the default since 8.1).
- A library throws its own exceptions. Give the package one marker interface, such as
  `Acme\Mailer\Exception\ExceptionInterface`, and make each of its exceptions extend the standard
  class that fits (`InvalidArgumentException`, `RuntimeException`, or `LogicException`) and
  implement that interface. A caller can then catch everything the library throws with one
  `catch`, or pick out one failure. Don't let a `PDOException` or a `JsonException` from inside the
  library reach callers.
- Keep the cause: pass the exception you caught as `previous` to the one you throw. Add context
  where an error crosses a layer, such as the path, the operation, or the record's ID.
- Catch the narrowest type you can handle, and keep each `try` block to the lines that can throw
  it. Catch `Throwable` only at the top of a request, a job, or a command, where the
  **Framework**'s handler or the worker's loop logs it and responds, and never let it pass
  silently.
- Don't `return` from a `finally` block: the return discards an exception that is on its way out.
  PHP 8.6 deprecates it.
- Write messages that say what failed and with which value:
  `sprintf('Unknown currency "%s"', $code)`. Name a value's type with `get_debug_type($value)`
  (8.0), which prints class names and `int`, not `object` and `integer`.
- Mark each parameter that receives a password, a token, or a key with `#[\SensitiveParameter]`
  (8.2), so stack traces show a placeholder instead of the value.
- Don't return `false`, `null`, or `-1` to report a failure in new code. Throw, or return what the
  **Errors** design says. Return `null` only when "nothing found" is a normal answer, and declare
  it with `?Type`.
- In production, set `display_errors = Off` and `log_errors = On`, and keep
  `error_reporting = E_ALL`, so users never see a stack trace and the logs still record
  everything.

## Files, processes, and the network

- Close what you open on every path: put `fclose` in a `finally` block. Check the result of
  `fopen`, `file_put_contents`, `mkdir`, `rename`, and `unlink`, which return `false` when they
  fail.
- Build paths from `__DIR__` or a configured root, never relative to the working directory, which
  differs between PHP-FPM, the command line, and cron.
- Make temporary files with `tmpfile()` or `tempnam()`, never with a name built from `uniqid()` or
  `time()`, which another process can guess and take first.
- To replace a file that must never be left half written, write a temporary file in the same
  folder, then move it into place with `rename()`. On POSIX systems, a rename within one file
  system happens in one step. `file_put_contents` with `LOCK_EX` doesn't give you this: a reader
  that doesn't lock the file can still see it half written.
- Run other programs with `proc_open` and an array of arguments (7.4 and later), or with the
  **Framework**'s process component and an array. Both start the program directly, without a
  shell. Put `--` before arguments from input when the program accepts it, so a value that starts
  with `-` can't become an option. Never pass input to `exec`, `shell_exec`, `system`, `passthru`,
  or backticks, which all run a shell. If a shell can't be avoided, quote each argument with
  `escapeshellarg`; `escapeshellcmd` doesn't make an argument safe.
- Put a timeout on every network call. PHP's own time limit doesn't reliably cover it: on most
  builds outside Windows, `max_execution_time` doesn't count time spent in system calls, streams,
  or database queries. Set cURL's `CURLOPT_CONNECTTIMEOUT` and `CURLOPT_TIMEOUT`, a stream
  context's `timeout`, or the HTTP client's timeouts. Guzzle, for one, waits forever by default.

## Logging and output

- Follow the **Logging** setup. Library code never writes output: it throws exceptions, and logs
  through a PSR-3 `Psr\Log\LoggerInterface` that it receives in its constructor, defaulting to
  `Psr\Log\NullLogger`.
- Keep each message constant, and pass the values in the context array, named by `{placeholders}`
  in the message:

  ```php
  $this->logger->info('Imported {count} rows from {file}', ['count' => $count, 'file' => $path]);
  ```

  Tools that group log messages then see one message instead of thousands. Pass a caught exception
  under the `exception` key, which PSR-3 reserves for it, so the handler records its stack trace.
- Never log passwords, tokens, session IDs, or personal data.
- Don't leave debugging output behind: `var_dump`, `print_r`, `dd`, `dump`, `echo`, `error_log`,
  or `xdebug_break()`.
- Leave out the closing `?>` tag in files that hold only PHP. Any whitespace after it is sent as
  output, and once output is sent, `header()` and `setcookie()` fail with "headers already sent".

## Time, numbers, and money

- Use `DateTimeImmutable` with an explicit `DateTimeZone`. Store and compare instants in UTC, and
  convert to the user's time zone only to show a time. `date()`, `strtotime()`, and a
  `DateTimeImmutable` made without a zone use the default zone from `date.timezone`, which differs
  between servers.
- Get the current time from a PSR-20 `Psr\Clock\ClockInterface` that the code receives, not from
  `new DateTimeImmutable()` or `time()` inside the logic, so tests can fix the time.
- Adding months overflows: `(new DateTimeImmutable('2026-01-31'))->modify('+1 month')` is March 3,
  because February 31 doesn't exist. Use `'last day of next month'`, or work out the day yourself,
  when months matter.
- Measure durations with `hrtime(true)`, which returns nanoseconds from a clock that only moves
  forward, not with `microtime(true)`, which jumps when the system clock is set.
- Floats are binary: `0.1 + 0.2 === 0.3` is `false`. Never use them for money. Use an `int` count
  of the smallest unit, such as cents, or decimal strings with the `bcmath` functions or, from 8.4,
  `BcMath\Number`, or a money library that the **Dependency policy** allows.
- `round()` rounds halves away from zero: `round(2.5)` is 3.0 and `round(-2.5)` is -3.0. Pass
  `PHP_ROUND_HALF_EVEN`, or from 8.4 a case of the `RoundingMode` enum, when the domain needs
  another mode.
- Integers are 64-bit on 64-bit builds, and a result past `PHP_INT_MAX` silently becomes a float,
  which can't hold every integer that large. Check sizes and counts from input against a limit
  before you compute with them. `json_decode` turns a JSON integer that is too large into a float
  too; pass `JSON_BIGINT_AS_STRING` to keep it as a string.
- `(int) "12abc"` is 12 and `(int) "abc"` is 0, with no error. Parse an integer from input with
  `filter_var($value, FILTER_VALIDATE_INT)`, which returns `false` for anything else; compare the
  result with `=== false`, because `0` is a valid result.
- `/` returns a float unless the division is exact: `7 / 2` is 3.5, and `6 / 2` is the integer 3.
  Use `intdiv` for integer division. `%` takes the sign of the left operand: `-7 % 3` is -1.
- For text that programs read, format floats with `%F` in `sprintf`, not `%f`, which uses the
  decimal separator of the current locale. Converting a float to a string doesn't depend on the
  locale since 8.0.

## Text for users and languages

This section covers the text a program shows people: its pages, emails, and console output, and
its errors as the user sees them. With "English only" as the **Languages** value, the first two
points still apply, so the program can be translated later.

- Keep user-facing text in the **Languages** catalogs, and look it up through the **Framework**'s
  translator, such as Symfony's `TranslatorInterface::trans()` or Laravel's `__()`, or the
  `gettext` extension's `_()`. Logs and the messages of exceptions that a library throws are for
  developers: keep them in English and out of the catalogs.
- Translate the template, then fill it in. Never build a sentence from pieces, and never choose a
  word form with `$count === 1`. Write plurals in International Components for Unicode (ICU)
  message format, which Symfony's translator reads from files named `+intl-icu`, such as
  `messages+intl-icu.fr.xlf`, and which the `intl` extension's `MessageFormatter` formats
  directly. Each language then gets its own plural forms: Arabic six, Chinese one.

  ```text
  {count, plural, one {# file deleted} other {# files deleted}}
  ```

  With gettext, use `ngettext`, and let each catalog state its plural rule in its `Plural-Forms`
  header.
- Format numbers, dates, and currencies for the user's locale with the `intl` extension's
  `NumberFormatter` and `IntlDateFormatter`, and pass the locale to each. Don't call `setlocale`:
  the locale belongs to the whole process, not to one thread, so on a server that runs PHP in
  threads it changes for every request at once.
- Check that text from outside is valid UTF-8, with `mb_check_encoding($text, 'UTF-8')`, before you
  store or show it.
- A string's length isn't what a reader sees. `strlen` counts bytes, `mb_strlen` counts code
  points, and `grapheme_strlen` counts the characters a reader sees: "é" written as "e" plus a
  combining accent is two code points but one grapheme. Shorten text with `grapheme_substr`, never
  `substr`. Normalize text with `Normalizer::normalize($text, Normalizer::FORM_C)` before you
  compare it, compare it without case after `mb_convert_case($text, MB_CASE_FOLD)`, and sort it
  for a language with a `Collator`.
- When you insert a name or a number into a sentence in a right-to-left language in plain text,
  wrap it in the invisible isolation marks FSI and PDI (U+2068 and U+2069), so it doesn't reorder
  the text around it. In HTML, use `<bdi>`, as `web-front-end.md` describes.
- Treat translations you write as drafts, and list their message IDs in your report for a native
  speaker to review.

## Untrusted input

Treat every byte from outside the program as possibly malformed or hostile, especially in the
**Untrusted input** code. That includes request parameters, headers, cookies, uploaded files,
webhook and queue payloads, and other services' responses. Where the **Static analysis** includes
taint analysis, which follows input to the SQL queries, HTML output, and shell commands that it
reaches, keep it on and fix what it reports. Psalm 7 runs it by default.

- **Escape output for where it goes.** To prevent cross-site scripting (XSS), let the template
  engine escape every value: Twig and Blade's `{{ }}` escape for HTML by default. Never mark input
  as safe with Twig's `|raw` filter or Blade's `{!! !!}`. In plain PHP templates, escape each value
  with `htmlspecialchars($value, ENT_QUOTES | ENT_SUBSTITUTE | ENT_HTML5, 'UTF-8')`, or with the
  **Framework**'s helpers, such as WordPress's `esc_html()` and `esc_attr()`. Escaping for HTML
  doesn't make a value safe everywhere:
  - In a URL attribute such as `href`, also check that the scheme is `https:` or `http:`, because
    a `javascript:` URL runs code.
  - In a `<script>` block, encode the value with `json_encode` and the flags `JSON_HEX_TAG`,
    `JSON_HEX_AMP`, `JSON_HEX_APOS`, `JSON_HEX_QUOT`, and `JSON_THROW_ON_ERROR`.
  - To accept HTML from users, clean it with a sanitizer that keeps only an allowlist of tags and
    attributes, such as Symfony's HtmlSanitizer component or HTML Purifier. `strip_tags` isn't one:
    it keeps every attribute of the tags it allows, such as `onmouseover`.
- **SQL.** Pass values as bound parameters: PDO's `prepare` with `?` or `:name` placeholders,
  Doctrine's `executeQuery($sql, $params)`, the ORM's query builder with `setParameter`, or
  WordPress's `$wpdb->prepare()`. Never put input into SQL by joining strings, including through an
  ORM's raw-SQL methods, such as Laravel's `whereRaw` and `DB::raw`. Table and column names, and
  `ASC` or `DESC`, can't be parameters: choose them from an allowlist. Set the connection's
  character set in the data source name (DSN), such as `charset=utf8mb4`, not with a `SET NAMES`
  query. PDO's MySQL driver emulates prepared statements by default and escapes each value itself,
  for the character set it was given; `SET NAMES` changes the server's character set without
  telling PDO.
- **Never run code or rebuild objects from input.** Don't pass input to `eval`, `include` or
  `require`, `unserialize`, `call_user_func`, `new $class`, or a call through a variable
  (`$name()`). `unserialize` can create an object of any class that the autoloader finds and run
  its `__wakeup`, `__unserialize`, or `__destruct` method, which attackers chain into running their
  own code. Its manual says not to pass it untrusted input, even with the `allowed_classes`
  option. Use JSON.
- **Paths and stream wrappers.** PHP's file functions (`file_get_contents`, `fopen`, `copy`,
  `file_exists`, `getimagesize`, and `include`, among others) also accept URLs and stream wrappers
  such as `php://filter`, `data:`, `phar://`, and `http://`. Never pass them a path from input as
  it is. Take a file name only, check that `basename($name) === $name`, join it to a fixed folder,
  resolve the result with `realpath`, and check that it starts with the folder's own `realpath`
  plus `DIRECTORY_SEPARATOR` before you open it.
- **Outgoing requests.** Fetch a URL that input chose only after you parse it, require `https`,
  and check its host against an allowlist, so a request can't reach internal addresses
  (server-side request forgery, or SSRF). Check again after each redirect, or turn redirects off.
- **Uploads.** Check that each file's `error` is `UPLOAD_ERR_OK`. Ignore the file name and `type`
  that the client sent: detect the type from the content with `finfo`, make up the stored name,
  and move the file with `move_uploaded_file` to storage outside the document root, or anywhere
  the web server never runs PHP.
- **Mass assignment.** Copy only the fields you expect into a model or an entity: the
  **Framework**'s validated data, such as Laravel's `$request->validated()`, or a request object
  with named fields. Never fill a model from all of a request's input, or a user can set fields
  such as `is_admin`.
- **Secrets and passwords.**
  - Compare tokens, signatures, and other secrets with `hash_equals($known, $given)`, whose timing
    doesn't reveal where two values differ. Never compare them with `==`: `"0e123" == "0e456"` is
    `true`, because both strings look like the number 0, and some hashes look like that.
  - Hash passwords with `password_hash($password, PASSWORD_DEFAULT)`, check them with
    `password_verify`, and call `password_needs_rehash` after a successful login to upgrade old
    hashes. The default algorithm, bcrypt, uses only a password's first 72 bytes. Never use `md5`,
    `sha1`, or `hash('sha256', …)` for passwords.
  - Make tokens and anything else an attacker must not guess with `random_bytes`, such as
    `bin2hex(random_bytes(32))`, with `random_int`, or with a `Random\Randomizer` (8.2), whose
    default engine is secure. Never use `rand`, `mt_rand`, `uniqid`, `lcg_value`, `shuffle`,
    `str_shuffle`, or `array_rand` for them.
- **Sessions and cookies.** Give the user a new session ID when they log in or gain rights, with
  the **Framework**'s method or `session_regenerate_id()`, so an ID that an attacker planted
  before the login stops working (session fixation). Set `session.use_strict_mode = 1`, which
  refuses session IDs that the server didn't create; it is the default only from 8.6. Give the
  session cookie, and every cookie you set with `setcookie`, the `secure`, `httponly`, and
  `samesite` options. Check a CSRF token on every request that changes state; the major
  frameworks build this in.
- **XML.** With libxml 2.9 and later, PHP doesn't load external entities by default, which blocks
  XML external entity (XXE) attacks. When you parse input, never pass `LIBXML_NOENT` or
  `LIBXML_DTDLOAD`, which turn that loading back on, or `LIBXML_PARSEHUGE`, which lifts libxml's
  limits on document size and depth.
- **Regular expressions.** `preg_match` returns `false`, not 0, when it fails, such as when a
  pattern backtracks more often than `pcre.backtrack_limit` allows. A check that rejects input
  only when the pattern matches then lets that input through. Compare the result with `=== 1` or
  `=== 0`, and throw on `false` with `preg_last_error_msg()`. Limit the length of the text first,
  and avoid nested repetition such as `(a+)+`.
- **Sizes.** Limit the size of every body, file, and list you accept, in the web server and in the
  code, before you parse it. `post_max_size`, `upload_max_filesize`, `max_input_vars` (1,000 by
  default), and `memory_limit` bound only what PHP itself parses. Give `json_decode` a `depth` that
  fits the format.
- **Headers that a client controls.** `$_SERVER['HTTP_HOST']` and the `X-Forwarded-For` and
  `X-Forwarded-Proto` headers come from the client, unless a proxy that you trust replaces them.
  Set the **Framework**'s trusted proxies and trusted hosts, and build absolute URLs, such as a
  password reset link, from configuration, never from the `Host` header, which an attacker can
  point at their own domain.
- **Redirects.** Redirect only to a relative path or an allowlisted host, never to a URL taken from
  a parameter as it is (an open redirect).
- **Certificates.** Keep Transport Layer Security (TLS) checks on. Never set
  `CURLOPT_SSL_VERIFYPEER` to `false`, `CURLOPT_SSL_VERIFYHOST` to anything but 2, a stream
  context's `verify_peer` to `false`, or Guzzle's `verify` to `false`.
- **Request values.** Read each value from its own source, such as `$_GET`, `$_POST`, or the
  **Framework**'s request object, never from `$_REQUEST`, which merges several sources in an order
  that `php.ini` decides.

## Requests, workers, and concurrency

- Follow the **Runtime**. Don't add a worker, a queue, or an event loop that it doesn't include.
- Under PHP-FPM, each request starts with none of the state of the requests before it: static
  properties, globals, and objects end with the request. In a worker runtime, such as
  FrankenPHP's worker mode, RoadRunner, Swoole, or Laravel Octane, and in queue workers and
  long-running console commands, one process serves many requests or jobs, and all of that state
  carries over to the next one. Write code that is correct under both:
  - Keep no request or user data in static properties, singletons, or a service's fields; one
    user's data would reach the next user's request.
  - Reset the services that keep state between requests through the **Framework**'s hook for it,
    such as Symfony's `ResetInterface`.
  - Bound every cache kept in memory, and restart workers after a set number of requests or jobs,
    or above a memory limit, so a slow leak can't grow forever.
  - Expect a database connection to drop while a worker waits, and reconnect.
- Requests run at the same time, so two can read the same row and both write it. Let the database
  decide which one wins: an atomic update such as
  `UPDATE stock SET count = count - 1 WHERE id = ? AND count > 0`, followed by a check of the
  number of rows it changed; a unique index; or a transaction with `SELECT … FOR UPDATE`. Lock a
  file with `flock`, and a job with the **Framework**'s lock component.
- PHP's file-based sessions lock the session for the whole request, so one user's requests run one
  at a time. Call `session_write_close()` once a request no longer changes the session.
- Make queue jobs idempotent (safe to run twice), because most queues deliver each message at least
  once. Pass IDs in a job, not whole objects, give each job a timeout, and retry with a growing
  delay.
- Fibers (8.1) take turns; they never run in parallel. A blocking call inside a fiber, such as a
  PDO query, `file_get_contents`, or `sleep`, stops every other fiber too. Use fibers only with an
  event loop and libraries that don't block, such as Revolt with AMPHP or ReactPHP, and only where
  the **Runtime** includes them.
- Send slow work to a queue rather than doing it after the response with
  `fastcgi_finish_request`, which keeps a PHP-FPM worker busy until the work ends.

## Databases

- Follow the **Database** value.
- Change the schema only with a new migration, and never edit a migration that has run anywhere
  else: it won't run there again.
- Write each migration so the code already running keeps working while it runs. Add a column as
  nullable or with a default, deploy the code that writes it, fill in the old rows, and only then
  make it required. Remove a column one release after the code stops reading it.
- Keep a change to several rows or tables in one transaction, and keep transactions short: no
  HTTP calls, and no waiting for a user, inside one.
- Load related rows in one query, not one query for each row (the N+1 query problem), with
  Doctrine's fetch joins or the `with()` method of Laravel's Eloquent. Count the queries a page
  runs, in a test or the profiler.
- Never load a table of unbounded size into memory: paginate, or iterate with Doctrine's
  `toIterable()` or Eloquent's `lazy()`.
- Enforce uniqueness and references in the database, with unique indexes and foreign keys, not
  only in PHP validation, which two requests can pass at the same time.
- Store money as `DECIMAL` or as an integer count of the smallest unit, and instants in UTC.

## Native code and extensions

- Follow the **Native code** value. Prefer PHP and the extensions the code already requires: a
  new extension must be installed on every server, container image, and CI runner.
- Declare each extension the code calls in `require`, such as `"ext-intl": "*"`, so Composer
  refuses to install the package where the extension is missing. `composer check-platform-reqs`
  checks the PHP that runs it. Check with `extension_loaded()` only for an optional feature.
- Install extensions the way the **Runtime** does, such as the official container image's
  `docker-php-ext-install`, or PIE (the PHP Installer for Extensions), which replaces the PHP
  Extension Community Library (PECL) installer.
- FFI is limited to preloaded code by default (`ffi.enable = preload`). Turning it on fully lets
  any PHP code on the server call any C function, so keep it to the command line, and keep each C
  library behind one class with exact declarations.

## Performance

- Measure before you optimize, with a profiler such as Xdebug's or SPX, on data the size of
  production's. Most slow PHP pages wait on database queries and HTTP calls, not on PHP code.
- Turn on OPcache in production, which keeps compiled code in memory. With
  `opcache.validate_timestamps = 0` it stops checking files for changes, so reload PHP-FPM on each
  deploy. Preloading (`opcache.preload`, 7.4) loads a framework's classes once, at startup. The
  just-in-time (JIT) compiler speeds up code that computes, and does little for code that waits on
  a database.
- Install production dependencies with an optimized autoloader (see "Dependencies and Composer").

## Public APIs

- Keep every API small. Make classes `final` and members `private` unless callers need them, and
  mark each class that is public only for technical reasons with `@internal`, which tells users
  that it may change in any release.
- Since 8.0, callers can pass arguments by name, so parameter names are part of the API: renaming
  a parameter breaks every caller that passes it by name.
- In the **Public API**, each of these breaks callers: removing or renaming a class, interface,
  method, function, constant, or parameter; adding a required parameter; narrowing a parameter's
  type or widening a return type; and changing the exceptions a method throws. For classes and
  interfaces that others extend or implement, so do adding a method to an interface; adding a
  parameter, or changing a parameter or return type, in a method that subclasses override; and
  making a class or a method `final`. Ask before you make one, and mark it as `commits.md`
  requires.
- Deprecate before you remove. Mark the old function, method, or class constant with
  `#[\Deprecated]` (8.4), or call `trigger_error('…', E_USER_DEPRECATED)` in it on older versions,
  and add an `@deprecated` tag that names what to use instead. Callers then see a deprecation for
  at least one minor release before the name goes.
- Follow semantic versioning: Composer's `^` constraints assume that only a major release breaks
  callers.
- Check the **Public API** with the tool it names, such as Roave BackwardCompatibilityCheck, which
  compares the code with the last release.

## Documentation

Three kinds of docs describe a package, and each has its own reader:

- Docblocks, which editors and static analyzers read.
- The API reference, which the **API docs** build from the docblocks.
- The README, which is the package's page on Packagist and in the repository.

Keep all three true. A change to behavior, a signature, an exception, or an option updates every
one of them that describes it, in the same change.

### Docblocks

- Give every public class, interface, method, function, and constant a docblock (`/** … */`) that
  starts with a one-line summary.
- Don't repeat the native types. Add `@param` and `@return` only to give a type that native types
  can't express, such as `list<Order>`, or to say what a value means. List each exception a caller
  should handle with `@throws`, and say when it is thrown.
- Say in each class's docblock what the class is for, and link to its package's write-up in the
  **Design docs**, if there is one.
- State only what the code does. A claim about cost, ordering, a limit, or behavior under
  concurrent requests must match the code, so check it there or in a test before you write it.
  Describe planned behavior as planned, never in the present tense.
- Write code comments that explain why, not what, and keep them true when the code changes. Delete
  commented-out code instead of leaving it.

### Package READMEs

Give each of the **Published packages** a `README.md`. Packagist shows it on the package's page,
which is often the first thing a new user reads, so write it for someone deciding whether to use
the package, in this shape:

1. `# <vendor>/<package>`, then one short paragraph on what the package is and does.
2. `## Installation`: `composer require <vendor>/<package>`, the **PHP versions** it supports, and
   the extensions it needs.
3. `## Usage`: a short example that runs, then what a user must know to avoid errors.
4. `## Status`: the version and how stable the API is. Then, kept apart, what is built today, what
   is left out by design, and what is planned.
5. `## Documentation`: links to the API reference, the package's write-up in the **Design docs**,
   and the project.
6. `## License`: the license, with a link to the license file.

- Use absolute URLs for links and images. Packagist rewrites a relative link only for some hosts,
  such as GitHub and GitLab, and points it at the default branch, which may not match the version a
  user installs.
- Run the README's examples: copy each into a test, or into a script in `examples/` that CI runs,
  so an example that stops working fails the build.
- Reread the README whenever the package's behavior or API changes. A test catches an example that
  stops working, but nothing catches a sentence that stops being true.

### Package metadata

For each of the **Published packages**, fill in `composer.json`, which Composer's documentation
describes:

- `name` (`<vendor>/<package>`, in lowercase), `description`, which is one plain-text sentence that
  Packagist's search results show, and `type` (`library` for most packages).
- `license`, as a Software Package Data Exchange (SPDX) identifier such as `"MIT"`.
- `keywords`, `homepage`, `authors`, and `support`, with links such as `issues`, `source`, and
  `docs`.
- `require`, with the `php` constraint from the **PHP versions** and each `ext-…` extension, and
  `autoload` with the PSR-4 namespace. Put test classes in `autoload-dev`.

Leave out `version`: Packagist reads each version from a Git tag, such as `v1.2.0`. Keep tests,
docs, CI files, and `composer.lock` out of what users install with `export-ignore` lines in
`.gitattributes`. For a tagged release on GitHub, GitLab, or Bitbucket, Composer downloads the
archive that `git archive` builds, which leaves those paths out.

## Tests

- Follow the **Test layout**. Where `testing.md` is adopted, it sets how strict and complete the
  tests must be.
- Give every behavior change a test. Start every bug fix with a test that fails before the fix.
- Name each test for the behavior it checks: `testRejectsAmountWithThreeDecimals`, not `test3`.
- Use PHPUnit's attributes, such as `#[Test]`, `#[DataProvider('invalidAmounts')]`, and
  `#[CoversClass(Money::class)]`, not docblock annotations, which PHPUnit 12 and later ignore. Make
  each data provider `public static`, and give each case a string key, which PHPUnit shows when the
  case fails.
- Make diagnostics fail the tests. In `phpunit.xml.dist`, set `failOnWarning`, `failOnNotice`,
  `failOnDeprecation`, and `failOnRisky` to `true`, and set `beStrictAboutOutputDuringTests`, so a
  test that prints fails. Run the tests with `error_reporting = E_ALL` and `zend.assertions = 1`.
- Keep tests independent: share no state through static properties, roll back or rebuild the
  database after each test, and delete the files a test writes. Fix the clock with a mock clock,
  such as Symfony's `MockClock`, and replace HTTP calls with the client's own mock, such as
  Symfony's `MockHttpClient` or Laravel's `Http::fake()`.
- Test the edges: empty, one, the maximum, one past the maximum, and malformed. Because of PHP's
  conversions, also test `0`, `"0"`, `""`, `null`, and numeric strings such as `"1e3"` wherever a
  value comes from input.
- Check the exception's class with `$this->expectException(InvalidAmount::class)`. Match the
  message only where the message itself is the contract, so rewording it doesn't break a test.
- Mock only what the test can't control, such as the network or the clock, and never the code
  under test.
- Run the tests on every version in the **PHP versions**. For a library, also run them after
  `composer update --prefer-lowest`, which installs the oldest dependency versions that the
  constraints allow, so a lower bound that is too low fails in CI and not in a user's project.
- Measure coverage with PCOV or Xdebug. Where `testing.md` asks for mutation testing (changing the
  code on purpose to check that a test fails), use Infection.

## Style, lints, and the toolchain

- Format with the formatter in the **Lint configuration**, and don't hand-format against it. The
  PHP Framework Interop Group (PHP-FIG) publishes the PHP Evolving Recommendation (PER) Coding
  Style, which extends and replaces PSR-12. Follow PSR-1's names: `PascalCase` for classes,
  `camelCase` for methods, and `UPPER_CASE` for constants. Put each class in a file of its own,
  named for the class, in the folder that its namespace maps to under PSR-4.
- Set lint rules and analyzer options only in the **Lint configuration** and the
  **Static analysis** settings, not on the command line or at the top of one file.
- When a lint or an analyzer error is wrong in one place, silence it on that line alone, by its
  identifier, and say why:
  - PHPStan: `// @phpstan-ignore argument.type (the stub declares the wrong type)`, with the
    reason in parentheses. Its `reportIgnoresWithoutComments` option (2.1.41 and later) rejects an
    ignore without one.
  - Psalm: `/** @psalm-suppress InvalidArgument */`, with the reason in a comment above it.
  - PHP_CodeSniffer: `// phpcs:ignore Generic.Files.LineLength -- the URL can't be split`.

  Never silence every error on a line, as PHPStan's `@phpstan-ignore-line` and
  `@phpstan-ignore-next-line` do.
- Turn on the checks that report a suppression nothing needs any more, so an exception can't
  outlive its reason: PHPStan's `reportUnmatchedIgnoredErrors` and Psalm's
  `findUnusedBaselineEntry`, which are on by default, and Psalm's `findUnusedPsalmSuppress`, which
  isn't. PHP_CodeSniffer has no such check, so remove its ignore comments yourself when the code
  they cover changes.
- Treat the analyzer's baseline (its saved list of known errors) as debt to pay off. Never add to
  it. When you fix an error it lists, regenerate it, as with `phpstan analyse --generate-baseline`,
  and check that the diff only removes lines.
- In development, run PHP with the settings of `php.ini-development`, which include
  `error_reporting = E_ALL`, `display_errors = On`, and `zend.assertions = 1`. Load Xdebug only
  while you debug or measure coverage, because it slows every request.
- Let Rector make large mechanical changes, such as an upgrade to a new PHP version, and review
  its diff as you would a person's.
- Keep the **PHP versions**. Don't raise the `php` constraint or drop a version from CI as a side
  effect of another task; a version change is a change of its own.

## Dependencies and Composer

- Follow the **Dependency policy**. Never add a package, a Composer plugin, or a development tool
  without asking. When you propose one, say what it does that PHP, the **Framework**, or existing
  code can't, and give its license, how well it is maintained, how many packages it brings in, and
  which extensions it needs.
- Put development tools, such as the test runner, the static analyzer, and the formatter, in
  `require-dev`, with `composer require --dev`.
- Declare each dependency as a range with a tested lower bound, such as `^2.3`, which allows every
  later 2.x release. A library allows every major version it is tested with, such as
  `^6.4 || ^7.0`. Never depend on `*` or on a branch such as `dev-main`, and keep
  `minimum-stability` at `stable`.
- Commit `composer.lock`, and update it in the same change as `composer.json`, with
  `composer update <vendor>/<package>` for only the package you mean to change.
  - In an application, install with `composer install` in CI and deployment, never
    `composer update`, so the versions that were tested are the versions that run. In production,
    add `--no-dev` and `--classmap-authoritative`, which builds a complete class map and stops the
    autoloader from searching the file system.
  - In a library, Composer's documentation also recommends committing the lock file: a newly
    published, possibly malicious, release of a dependency then can't reach CI or a contributor's
    machine until someone updates the lock. Users never get the locked versions, so also run CI
    after `composer update` and `composer update --prefer-lowest`, and give those jobs no secrets
    and no write access.
- Composer plugins, and the scripts in `composer.json`, run code during install. Allow each plugin
  by name in `config.allow-plugins`, never with `true` for all of them.
- Run `composer audit` in CI, which reports installed versions with known security advisories and
  packages that their authors have abandoned. Since Composer 2.9, `composer update` and
  `composer require` also refuse versions with known advisories. Don't turn that blocking off to
  get past an error; ask.
- Never edit or commit `vendor/`. To change a dependency's code, ask; don't patch it in place.
- Autoload with PSR-4 in `autoload`, and test classes in `autoload-dev`. Run
  `composer dump-autoload` after changing either, and never `require` a class file by hand.

## Before finishing

1. Run every **Check commands** command and read its output. Fix every warning, not only the
   errors.
2. Run the tests on each version in the **PHP versions** that you can, for example in the official
   `php:<version>-cli` container image, and say which versions you couldn't.
3. Check that the **Static analysis** reports no new errors, and that its baseline only lost
   lines.
4. If you changed `composer.json`, run `composer validate --strict`, which also reports a lock file
   that no longer matches it, and `composer audit`. Check that `composer.lock` is in the same
   change.
5. If you changed a template or other code that writes HTML, render the page with input that holds
   `<`, `"`, `'`, and `&`, and check that each arrives escaped. Then do the browser checks in
   `web-front-end.md`, where it is adopted.
6. If you changed public names, docblocks, or a README, build the API reference as the **API docs**
   say, run the README's examples, and reread the changed prose against the code.
7. If you changed what a published package ships, list what users will download with
   `git archive HEAD | tar -t`. Check that the README, the license, and `composer.json` are there,
   and that tests, secrets, and local settings aren't.
8. Review your diff as a reviewer would. Look for `var_dump` and `dd` calls, `==`, the `@`
   operator, a file without `declare(strict_types=1)`, a `false` return that nothing checks,
   `|raw` or `{!! !!}`, SQL built from strings, `unserialize`, a `catch` that hides an error,
   `mixed`, an ignore comment without an identifier, new baseline entries, `DateTime`, floats used
   for money, and missing docs or tests. Then report what you ran, what you didn't, and what
   remains.
