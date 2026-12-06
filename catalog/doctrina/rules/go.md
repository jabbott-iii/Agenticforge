---
paths:
  - "**/*.go"
  - "**/go.mod"
  - "**/go.sum"
  - "go.work"
  - "go.work.sum"
  - ".golangci.yml"
  - ".golangci.yaml"
  - ".golangci.toml"
  - ".golangci.json"
  - "**/staticcheck.conf"
  - ".goreleaser.yml"
  - ".goreleaser.yaml"
  - "**/testdata/fuzz/**"
---

# Go standards

These rules cover the Go in this repository: modules, packages, commands, tests, benchmarks, fuzz
targets, generated code, and the module and tool files around them. They describe how a senior
engineer writes Go. Doc comments, error messages, and other text follow `writing.md` in this
folder.

Go keeps its language small and its tools strict: `gofmt` decides the layout, the compiler refuses
unused imports and variables, and `go vet`, the race detector, and the fuzzer ship with the
toolchain. What it leaves to the programmer is discipline that no compiler checks: handling every
error, giving every goroutine an owner and a way to stop, passing a `context.Context` to
everything that waits, and keeping packages small and their APIs stable. Much of this rule is about
that discipline.

Apply these rules to code you write or edit. Don't rewrite existing code only to make it conform;
fix a passage when you are already changing it, and mention anything else you notice.

## Project details

A repository fills in this section when it adopts the rule, and the rest of the rule refers to
each value by its bold name. If a value still reads `[FILL IN: …]`, the rule isn't set up here
yet. Work out that value from the repository itself, and tell the user which values are missing
so they can fill them in.

- **Packages:** [FILL IN: the modules and packages and what each is for, for example one module,
  `example.com/app`, with commands in `cmd/<name>/`, packages no other module may import in
  `internal/`, and importable packages at the root, or where a map of them lives]
- **Toolchain:** [FILL IN: the Go versions the code must build with, the `go` line in `go.mod`
  that states the oldest, and the version that continuous integration (CI) and releases use, for
  example `go 1.26.0` in `go.mod`, tested on Go 1.26 and 1.27, with `toolchain go1.27.4`]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  `gofmt -l .` printing nothing, `go vet ./...`, `golangci-lint run`, `go test -race ./...`, and
  `govulncheck ./...`]
- **Lint configuration:** [FILL IN: the linters and where they are set, for example golangci-lint
  in `.golangci.yml` with its `standard` linters plus `gosec` and `nolintlint`, or staticcheck with
  `staticcheck.conf`]
- **Dependency policy:** [FILL IN: "none" if no third-party modules are allowed, or how a module
  gets approved and where approved modules are listed, for example `docs/dependency-policy.md`]
- **Errors:** [FILL IN: the error design, for example sentinel errors and error types in each
  package's `errors.go`, wrapped with `%w` as they cross layers, and mapped to HTTP status codes in
  `internal/httpapi/errors.go` and to exit codes in `cmd/`]
- **Logging:** [FILL IN: how code reports diagnostics, for example `log/slog` with a JSON handler
  that `main` builds and passes down as a `*slog.Logger`, and which packages may write to stdout
  or stderr]
- **Languages:** [FILL IN: the languages users see the program's text in, which are right to left,
  where that text lives, for example go-i18n message files in `locales/active.<tag>.toml`, and who
  reviews translations, or "English only"]
- **Untrusted input:** [FILL IN: the packages that read data from outside the program (requests,
  files, messages, other services' responses), and where their limits are defined, or "none"]
- **Concurrency:** [FILL IN: how goroutines are started, bounded, and stopped, for example one
  `errgroup.Group` per request with `SetLimit`, worker pools in `internal/worker/`, and
  `signal.NotifyContext` in `main` for shutdown, or "none"]
- **Native code:** [FILL IN: cgo, `unsafe`, and assembly in the code, whether builds set
  `CGO_ENABLED=0`, and what approval new native code needs, or "none"]
- **Code generation:** [FILL IN: the generators that `go generate` or the build runs, such as
  `stringer`, `sqlc`, or `protoc-gen-go` through `buf generate`, and whether their output is
  committed, or "none"]
- **Public API:** [FILL IN: the packages that other modules import, and how breaking changes are
  caught, for example every package outside `internal/` and `cmd/`, checked by `gorelease`, or
  "none"]
- **Published modules:** [FILL IN: the modules that other projects import, each tagged as
  `vX.Y.Z` and listed on pkg.go.dev, and each needing a README and a license, or "none"]
- **Design docs:** [FILL IN: where each package's design is written up, for example
  `docs/packages/<package>.md`, or "none"]
- **Release builds:** [FILL IN: how binaries and container images are built and published, for
  example GoReleaser with `.goreleaser.yaml`, building with `CGO_ENABLED=0` and `-trimpath`, or
  "none" for a library]
- **Test layout:** [FILL IN: where tests, fixtures, fuzz targets, and integration tests live, and
  the Go versions they run on, for example `_test.go` files beside the code, fixtures and golden
  files in each package's `testdata/`, integration tests behind the `integration` build tag, and
  CI running every version in the **Toolchain**]

## Decisions that are the user's

Stop and ask the user before you:

- add a dependency, including a module from `golang.org/x/`, a tool in the `tool` block of
  `go.mod`, or a code generator;
- change an exported name in the **Public API**, a command-line flag, an HTTP route, a stored or
  exchanged data format (a JSON field name or a struct tag included), or a database schema;
- change the **Toolchain**: the `go` line, the `toolchain` line, or the versions CI tests;
- add cgo, `unsafe`, assembly, or a `//go:linkname` directive;
- add package-level mutable state, or a goroutine that outlives the call that starts it;
- move a package into or out of `internal/`, split a module, start a new major version, or tag a
  release;
- or weaken a linter, a vet check, the race detector, a test, or a check.

## Making a change

- **Read first.** Read the code around a change, the package's doc comment, and the tests that
  cover it. Check the **Packages** to find where new code belongs. Before you write a helper,
  check the standard library: `slices`, `maps`, `cmp`, `strings`, `bytes`, `errors`, `iter`, and
  `net/http`'s router already hold much of what projects once wrote themselves.
- **Check each step.** After each step, run `go build ./...` and `go vet ./...`, then the tests of
  the package you changed, such as `go test -race ./internal/billing/`, which is much faster than
  the full suite.
- **Fix the cause, not the symptom.** For a bug, first write a test that fails, then fix the bug
  and show the test passing. Don't add a nil check for a value that should never be nil, a
  `recover` to hide a panic, or a `time.Sleep` to hide a race; find out why it happens.
- **Don't silence the checkers.** Never discard an error with `_`, convert a value to `any` to get
  past the type checker, or add a `//nolint` or `//lint:ignore` comment only to make a warning go
  away. Work out what it is saying, then fix the code or the design.

## Know which Go you are writing

- The `go` line in `go.mod` states the oldest Go version that may build the module, and since Go
  1.21 the go command refuses to build the module with an older one. It also chooses the
  language's meaning: under `go 1.21`, every iteration of a `for` loop shares one variable, so
  three closures made in a loop all return 3; under `go 1.22` and later, each iteration has its
  own variable, and they return 0, 1, and 2. Read the `go` line before you reason about loop
  variables.
- Write code that every version in the **Toolchain** builds: use only what the oldest of them has.
  Check the release notes (go.dev/doc/go1.N) for the version that added a feature. The main
  additions of recent versions are:
  - 1.18: generics, fuzzing, and workspaces (`go.work`).
  - 1.19: doc comment syntax with headings, links, and lists; atomic types such as
    `atomic.Int64`; and a soft memory limit (`GOMEMLIMIT`).
  - 1.20: `errors.Join` and wrapping several errors with more than one `%w`;
    `context.WithCancelCause`; and `filepath.IsLocal`.
  - 1.21: the `min`, `max`, and `clear` built-ins; the `slices`, `maps`, `cmp`, and `log/slog`
    packages; `context.WithoutCancel` and `context.AfterFunc`; `sync.OnceValue`; and toolchain
    management through the `toolchain` line and `GOTOOLCHAIN`.
  - 1.22: a new variable for each loop iteration; `range` over an integer; methods and wildcards in
    `http.ServeMux` patterns, such as `"GET /items/{id}"` with `r.PathValue("id")`; and
    `math/rand/v2`.
  - 1.23: iterators, which `range` runs over functions, with the `iter` package; the `unique`
    package; and `slices.Collect` and `maps.Keys`, which return and take iterators.
  - 1.24: generic type aliases; the `tool` directive in `go.mod`; `testing.B.Loop`; `os.Root`;
    `T.Context`; `crypto/rand.Text`; and the `omitzero` option in `encoding/json` struct tags.
  - 1.25: `sync.WaitGroup.Go`; `testing/synctest`; `http.CrossOriginProtection`; and a
    `GOMAXPROCS` that follows a container's CPU limit.
  - 1.26: `new` with an expression, as in `new(42)`; `errors.AsType`; and a rewritten `go fix`
    that applies modernizers, such as turning `interface{}` into `any`.
  - 1.27: generic methods (a method with type parameters of its own, which can't implement an
    interface's method); any field selector as a key in a struct literal; `encoding/json/v2` and
    `encoding/json/jsontext`, with `encoding/json` itself now running on the v2 code; the `uuid`
    package; and timer channels that are always unbuffered.
- `go vet`'s `stdversion` check, which `go test` also runs from 1.27, reports a standard-library
  name that is newer than the `go` line.
- Where versions really differ, put the code for each in its own file behind a build constraint,
  such as `//go:build go1.26`, and test both files.
- Each Go release is supported until two newer major releases are out, so at any time the two
  newest releases get security fixes. Don't add a version to the **Toolchain** that no longer
  gets them.

## Packages and types

- Name a package for what it provides, in a short lowercase name with no underscores: `parse`,
  `billing`, `httpapi`. Never name one `util`, `common`, `misc`, `helper`, or `model`, which say
  nothing about what's inside and attract unrelated code. Don't repeat the package name in its
  exported names: callers write `billing.Invoice`, not `billing.BillingInvoice`.
- Put each command in `cmd/<name>/main.go`, and keep `main` to parsing flags, building
  dependencies, and running. Put code that other modules must not import in `internal/`; the go
  command refuses to build such an import.
- Make the zero value useful where you can, as `sync.Mutex` and `bytes.Buffer` do. Where a type
  needs setup, give it a `New` function and say in its doc comment that the zero value isn't
  ready.
- Accept interfaces and return concrete types. Define an interface in the package that uses it,
  with only the methods that package calls, not in the package that implements it. Keep
  interfaces small; a one-method interface is named for its method plus "-er", as `io.Reader` is.
- Make invalid states unrepresentable:
  - Give IDs and units types of their own, such as `type UserID int64`, so a `UserID` can't be
    passed where an `OrderID` belongs.
  - Give a set of constants a named type, starting at `iota + 1` so the zero value means "unset",
    and generate its `String` method with `stringer`. Go doesn't check that a `switch` covers every
    constant, so end such a `switch` with a `default` that returns an error.
  - Parse at the boundary: turn raw input into a validated value once, where it enters the
    program, so code inside never checks it again.
- Use generics when the same code works for several types, such as a container or an algorithm
  over a `cmp.Ordered` type. Use an interface when the types share behavior. Don't make a
  function generic only to accept `any`.
- Pass options as a config struct, or as functional options for a public constructor with many
  optional settings. Replace a `bool` parameter with a named type or two functions:
  `Open(path, ReadOnly)` says what `Open(path, true)` hides.
- Give a type's methods all pointer receivers or all value receivers. Use pointers when a method
  changes the value, when the type holds a `sync.Mutex` or another value that must not be copied,
  or when the type is large.
- Embed a type only when you mean to export its methods. A struct that embeds `sync.Mutex` gives
  every caller `Lock` and `Unlock`; give it a named field, `mu sync.Mutex`, instead.
- Keep package-level variables to values that never change after start-up. Don't do work in an
  `init` function beyond registering something; `init` runs before `main` can handle an error,
  and in tests of every package that imports it.

## Values and common traps

- An interface that holds a nil pointer isn't nil. A function that returns `error` and whose
  `var p *MyError` is still nil returns a non-nil error, because the interface holds a type and a
  nil value. Return a literal `nil` for success.
- Reading a nil map returns the zero value, but writing to one panics. Make maps with `make` or a
  literal before you write.
- `append` reuses the backing array when it has room, so two slices appended from the same slice
  can overwrite each other's new elements:

  ```go
  a := make([]int, 3, 10)
  b := append(a, 4)
  c := append(a, 5) // b[3] is now 5 too
  ```

  Copy with `slices.Clone` before you append to a slice you don't own, or limit its capacity with
  a full slice expression, `a[:len(a):len(a)]`. A small slice of a large array keeps the whole
  array in memory; clone it to let the array go.
- `encoding/json` writes a nil slice as `null` and an empty slice as `[]`. Make the slice with
  `[]T{}` or `make` when the format requires a list.
- `len` of a string counts bytes, and indexing returns a byte: `len("é")` is 2. `range` over a
  string yields runes (Unicode code points) and their byte offsets.
- A map's iteration order is random and changes from one run to the next. Sort the keys before
  the order reaches output, files, or test expectations: `slices.Sorted(maps.Keys(m))`.
- Integers wrap silently on overflow: an `int32` holding 2147483647 becomes -2147483648 after `++`.
  Converting a variable to a smaller integer type keeps only the low bits: an `int64` holding
  `1 << 40` becomes 0 as an `int32`. Only constants are checked at compile time. Check the range
  before you convert.
- `:=` in an inner block declares a new variable that hides the outer one. An `err` assigned with
  `:=` inside an `if` or a loop never reaches the `err` the function returns.
- `defer` evaluates its arguments when the `defer` statement runs, not when the deferred call
  runs, and deferred calls run when the function returns, not at the end of a loop's iteration.
  Move a loop body that opens files into a function of its own, so each `defer` runs in time.
- `for i, v := range items` copies each element into `v`. Assigning to `v` doesn't change
  `items`; assign to `items[i]`.
- Compare `time.Time` values with `Equal`, not `==`: `==` also compares the time zone and the
  monotonic clock reading, so the same instant can compare unequal.
- Never copy a value that holds a `sync.Mutex`, a `sync.WaitGroup`, or an atomic type; `go vet`'s
  `copylocks` check reports it.

## Errors

- Follow the **Errors** design. Return an error as the last result, and check every error a call
  returns. Discard one with `_` only where failure can't matter, with a comment that says why.
- Add context as an error crosses a layer: `fmt.Errorf("load config %s: %w", path, err)`. `%w`
  wraps the error, so callers can still match it, which makes it part of your API. Use `%v`
  instead when the cause is an implementation detail that callers mustn't depend on.
- Match errors with `errors.Is` for a value and `errors.As`, or `errors.AsType` from 1.26, for a
  type. `err == ErrNotFound` fails once anything wraps the error, and comparing error strings
  breaks when a message changes.
- Declare an error that callers check as a sentinel value, `var ErrNotFound = errors.New("not
  found")`, or as a type when it carries data, such as `type ParseError struct{ Line int }`. Name
  them `ErrX` and `XError`.
- Write error strings in lowercase with no final punctuation, because they end up inside other
  messages: `load config app.toml: open app.toml: no such file or directory`.
- Handle each error once: log it or return it, not both, or the same failure appears in the logs
  once for each layer.
- Panic only for a programmer's mistake that leaves no sensible way to continue, never for a
  failure that a caller could handle, and never across a package's API. A panic in a goroutine
  that nothing recovers ends the whole program. `net/http` recovers a panic in a handler, but not
  in a goroutine that the handler starts.
- Call `log.Fatal` or `os.Exit` only in `main`: both end the program without running deferred
  calls.
- Check the error from `Close` on a file you wrote: a write can fail only when the data is
  flushed, and `defer f.Close()` drops that error. Close the file explicitly, or return the error
  through a named result in the deferred call.

## Context, cancellation, and timeouts

- Pass a `context.Context` as the first parameter, named `ctx`, to every function that waits on
  I/O, a lock, or another goroutine. Never store one in a struct, and never pass `nil`; use
  `context.TODO()` while the caller doesn't have one yet.
- Pass the context on to everything that blocks: `db.QueryContext`, `http.NewRequestWithContext`,
  and `exec.CommandContext`.
- Call the `cancel` function that `context.WithTimeout`, `WithDeadline`, and `WithCancel` return,
  usually with `defer cancel()`. `go vet`'s `lostcancel` check reports one that is never called.
- In a long loop, check `ctx.Err()` or select on `ctx.Done()`, and return `ctx.Err()` once the
  context ends.
- For work that must finish after the request that started it ends, such as writing an audit
  record, use `context.WithoutCancel(ctx)` (1.21) with a timeout of its own.
- Put only request-scoped data that crosses APIs, such as a trace ID, in context values, keyed by
  an unexported type. Pass everything else as parameters.
- Put a timeout on every network call. `http.DefaultClient` and an `http.Client` without a
  `Timeout` wait forever. Give each `http.Server` a `ReadHeaderTimeout`, and a `ReadTimeout`,
  `WriteTimeout`, and `IdleTimeout` that fit its handlers, so slow clients can't hold
  connections open.

## Concurrency

- Follow the **Concurrency** model. Don't start goroutines it doesn't include.
- Before you start a goroutine, know who waits for it, how it stops, and where its error goes.
  Start related goroutines with `sync.WaitGroup.Go` (1.25), or with an `errgroup.Group` from
  `golang.org/x/sync` where the **Dependency policy** allows it, which cancels the others when one
  fails and bounds how many run with `SetLimit`. Never start one goroutine for each item of
  unbounded input.
- Put every channel send and receive that can block in a `select` with `ctx.Done()`, or a
  goroutine can wait forever after its partner leaves. That leak shows as memory that only grows.
- The sender closes a channel, and only once: sending on a closed channel panics. A receive from a
  closed channel returns the zero value at once, so check the second result, `v, ok := <-ch`. A
  nil channel blocks forever. Give a channel a buffer only for a reason you can state, such as a
  fixed number of results.
- Protect state that goroutines share with a `sync.Mutex` held for the shortest time, with
  `defer mu.Unlock()`, or give one goroutine ownership and pass it messages. Use the atomic types,
  such as `atomic.Int64`, for single counters and flags.
- Maps aren't safe for concurrent use. When the runtime notices two goroutines writing to one map,
  it stops the program with "fatal error: concurrent map writes", which `recover` can't catch. It
  notices only some of the time, so don't count on it; the race detector is the reliable check.
- A data race isn't only a wrong value. Interface values, maps, slices, and strings are several
  words in memory, and a racing read can see half of an update, which can crash the program or
  corrupt memory. Run the tests with `-race`, which needs cgo (`CGO_ENABLED=1`) and, except on
  macOS, a C compiler.
- In tests, check that no goroutine outlives the test with `go.uber.org/goleak`, where the
  **Dependency policy** allows it.
- Use `sync.OnceValue` (1.21) for a value made once on first use.
- Never use `time.Sleep` to order goroutines. Test code that depends on time with
  `testing/synctest` (1.25), which runs it with a fake clock.

## Files, processes, and the network

- Defer `Close` right after the error check that follows an `Open`, and check `Close`'s error on
  files you wrote (see "Errors").
- To replace a file that must never be left half written, write a temporary file in the same
  folder with `os.CreateTemp`, call `Sync` and `Close`, then move it into place with `os.Rename`.
  On POSIX systems the move happens in one step.
- Run other programs with `exec.CommandContext(ctx, "git", "log", "--", path)`. The `os/exec`
  package never starts a shell, so each argument reaches the program as it is. Never build a
  string for `sh -c` from input. Put `--` before arguments from input where the program accepts
  it, so a value that starts with `-` can't become an option.
- Close every HTTP response's `Body`, or the client can't reuse the connection. Before 1.27, also
  read the body to the end before you close it; from 1.27, `Close` does that for HTTP/1. Check the
  status code before you decode the body.
- Shut servers down gracefully: make the root context with `signal.NotifyContext`, and when it
  ends, call `srv.Shutdown` with a timeout, so requests in progress finish.

## Logging and output

- Follow the **Logging** setup. Use `log/slog` with a constant message and key-value attributes:
  `logger.Info("imported rows", "count", n, "file", path)`. Tools that group log messages then see
  one message instead of thousands. `go vet`'s `slog` check reports a key without a value.
- A library returns errors rather than logging them. If it must log, it takes a `*slog.Logger`
  from its caller and never replaces the default logger.
- Never log secrets, tokens, or personal data. Give a type that holds one a `LogValue` method
  (`slog.LogValuer`) that returns a redacted value, so it stays hidden however it's logged.
- Don't leave `fmt.Println` or `log.Printf` calls used for debugging behind.

## Time, numbers, and money

- Write durations with their unit: `5 * time.Second`. A bare number is nanoseconds, so
  `time.Duration(5)` is 5 ns.
- Store and compare instants in UTC, and convert to a user's time zone only to show a time.
  `time.LoadLocation` reads the time zone database from the system, which minimal container
  images lack; import `time/tzdata` to embed it in the program.
- Get the current time from a function or a clock that the code receives, not from `time.Now()`
  inside the logic, so tests can fix it. `time.Since` and `time.Until` use the monotonic clock, so
  they measure durations correctly even when the system clock is set.
- Never use `float64` for money. Use an integer count of the smallest unit, such as cents, or a
  decimal type that the **Dependency policy** allows.
- `encoding/json` decodes a number into an `any` as a `float64`, which can't hold every integer
  above 2^53: `9007199254740993` decodes as `9007199254740992`. Decode into an `int64` field, or
  call `Decoder.UseNumber`.
- Integer division truncates toward zero: `-7 / 2` is -3, and `-7 % 3` is -1. Parse integers from
  input with `strconv.ParseInt(s, 10, 32)` or the bit size you need, which reports a value out of
  range instead of wrapping it.

## Text for users and languages

This section covers the text a program shows people: its output, its help, and its errors as the
user sees them. With "English only" as the **Languages** value, the first two points still apply,
so the program can be translated later.

- Keep user-facing text in the **Languages** catalogs, and look it up through the project's
  library, such as go-i18n or `golang.org/x/text/message`. Logs and error values are for
  developers: keep them in English and out of the catalogs, and translate an error only where the
  program shows it to its user.
- Translate the template, then fill it in. Never build a sentence from pieces, and never choose a
  word form with `n == 1`; use the library's plural support, which follows the Unicode Common
  Locale Data Repository (CLDR) rules for each language, so Arabic gets its six forms and Chinese
  its one.
- `fmt` formats numbers the same way in every locale. Format numbers, dates, and currencies for
  the user's locale with the catalog library's printer, such as `message.NewPrinter(tag)`.
- Check that text from outside is valid UTF-8 with `utf8.ValidString` before you store or show it.
- A string's length isn't what a reader sees. `len` counts bytes, `utf8.RuneCountInString` counts
  code points, and neither counts the characters a reader sees: "é" written as "e" plus a
  combining accent is two code points but one character. Normalize text with
  `golang.org/x/text/unicode/norm` before you compare it, and sort it for a language with
  `golang.org/x/text/collate`.
- When you insert a name or a number into a sentence in a right-to-left language, wrap it in the
  invisible isolation marks FSI and PDI (U+2068 and U+2069), so it doesn't reorder the text around
  it.
- Treat translations you write as drafts, and list their message IDs in your report for a native
  speaker to review.

## Untrusted input

Treat every byte from outside the program as possibly malformed or hostile, especially in the
**Untrusted input** packages.

- **SQL.** Pass values as query parameters, with the driver's placeholders: `$1` for PostgreSQL,
  `?` for MySQL and SQLite. Never build SQL with `fmt.Sprintf` or `+`. Table and column names
  can't be parameters: choose them from an allowlist.
- **HTML.** Write HTML with `html/template`, which escapes each value for where it appears: text,
  an attribute, a URL, or a script. `text/template` escapes nothing, so never use it for HTML.
  Never convert input to `template.HTML`, `template.URL`, or `template.JS`, which mark a value as
  safe.
- **Paths.** `filepath.Join` cleans `..` but doesn't keep the result inside its first argument:
  `filepath.Join("/srv/data", "../../etc/passwd")` is `/etc/passwd`. Open files that input names
  through an `os.Root` (1.24), which refuses any path, `..` or symbolic link included, that leads
  outside its folder. Check a single name with `filepath.IsLocal`, and check each entry of a zip
  or tar archive the same way before you extract it.
- **Sizes.** Limit what you read before you parse it: wrap request bodies in `http.MaxBytesReader`
  and other readers in `io.LimitReader`. Check a length or a count from input against a limit
  before you pass it to `make`, which panics or exhausts memory on a huge size.
- **JSON.** `encoding/json` matches field names without regard to case, and accepts duplicate
  keys, letting a later one replace an earlier one: `{"NAME":"a","name":"b"}` sets `Name` to
  `"b"`. A proxy or a check that reads the first key can then see a different value than your
  code. `encoding/json/v2` (1.27) matches names exactly and rejects duplicate names by default, so
  prefer it for **Untrusted input** where the **Toolchain** allows. With `encoding/json`, call
  `DisallowUnknownFields` on the decoder for an API that should reject fields it doesn't know.
- **Code and objects.** Never decode outside data with `encoding/gob`, which isn't hardened
  against hostile input. Never load a plugin or run a script that input names.
- **Secrets.** Make tokens and keys with `crypto/rand`, such as `rand.Text()` (1.24), never with
  `math/rand` or `math/rand/v2`. Compare secrets with `subtle.ConstantTimeCompare` or `hmac.Equal`,
  whose timing doesn't reveal where two values differ. Hash passwords with bcrypt or Argon2id from
  `golang.org/x/crypto`, where the **Dependency policy** allows it. bcrypt uses at most 72 bytes of
  a password, and `bcrypt.GenerateFromPassword` returns `ErrPasswordTooLong` for a longer one, so
  limit the length where users choose it.
- **Certificates.** Keep Transport Layer Security (TLS) checks on. Never set `InsecureSkipVerify`
  to get past an error.
- **Outgoing requests.** Fetch a URL that input chose only after you check its host against an
  allowlist. To stop requests to internal addresses even after a Domain Name System (DNS) record
  changes, check each resolved address in the `Control` function of the `net.Dialer` that makes
  the connection (server-side request forgery, or SSRF).
- **Cookies and cross-site requests.** Set `Secure`, `HttpOnly`, and `SameSite` on cookies. Reject
  cross-site requests that change state, with `http.CrossOriginProtection` (1.25) or a token.
- Regular expressions from the `regexp` package run in time linear in the input's size, so they
  can't backtrack for hours; limit the input's size anyway.

## Native code, unsafe, and cgo

- Follow the **Native code** value. Prefer pure Go: cgo needs a C compiler on every build
  machine, makes cross-compiling hard, adds overhead to each call, and brings C's memory bugs.
  With `CGO_ENABLED=0`, the go command builds a static binary that runs in a minimal container.
- Follow cgo's rules for passing pointers: C code may not keep a Go pointer after the call
  returns, unless the memory is pinned with `runtime.Pinner` (1.21).
- Use `unsafe` only with approval, and only in the forms that the `unsafe.Pointer` documentation
  lists as valid; `go vet`'s `unsafeptr` check reports some invalid ones. Don't use
  `//go:linkname` to reach another package's unexported code.

## Performance

- Measure before you optimize. Write benchmarks with `for b.Loop()` (1.24), run them with
  `-count=10`, and compare runs with `benchstat`. Profile with `pprof`, and serve
  `net/http/pprof` only on an internal port, because its handlers expose the program's internals.
- Preallocate a slice whose final size you know, with `make([]T, 0, n)`, and build strings with
  `strings.Builder`.
- See which values escape to the heap with `go build -gcflags=-m`. Use `sync.Pool` only after a
  profile shows that allocation matters, and reset each object before you put it back.
- For a command, commit a CPU profile from production as `default.pgo` in the main package's
  folder, and the compiler uses it for profile-guided optimization (1.21).
- In a container, set `GOMEMLIMIT` near the memory limit, so the garbage collector works harder
  before the container is killed.

## Public APIs

- In the **Public API**, every exported name outside `internal/` is a promise. Keep it small: export
  only what callers need.
- Follow semantic versioning. From v2 on, a module's path ends in its major version, such as
  `example.com/lib/v2`, so v1 and v2 can be imported side by side.
- Each of these breaks callers, because Go has no overloading or default arguments: removing or
  renaming an exported name; changing a function's parameters or results, even by adding an
  optional-looking parameter; adding a method to an exported interface, which breaks every type
  that implements it outside the package; and changing a struct field's type. Adding a field to an
  exported struct breaks callers that build it without field names, and adding a field that can't
  be compared, such as a slice, breaks callers that compare the struct with `==`. Ask before you
  make one, and mark it as `commits.md` requires.
- Deprecate before you remove. Add a paragraph that starts with `Deprecated:` to the doc comment,
  naming what to use instead; staticcheck and gopls report each use.
- Never move or delete a tag after you publish it: the Go module proxy and checksum database have
  recorded it, and users keep getting the old version. To withdraw a broken version, publish a new
  one whose `go.mod` lists the bad one in a `retract` directive.
- Check the **Public API** with the tool it names, such as `gorelease` from `golang.org/x/exp`,
  which compares the code with the last release.

## Documentation

Two kinds of docs describe a module: doc comments, which `go doc`, editors, and pkg.go.dev show,
and the README, which is its page on pkg.go.dev and in the repository. Keep both true. A change to
behavior, a signature, an error, or an option updates every one that describes it, in the same
change.

### Doc comments

- Give every exported name a doc comment that starts with the name: `// Parse reads …`. Give each
  package one package comment, `// Package billing …`, in `doc.go` when it runs long. In a
  package's comment, also say where it fits, and link to its write-up in the **Design docs**, if
  there is one.
- Use the doc comment syntax that `gofmt` and pkg.go.dev understand (1.19): `# Heading` lines,
  links such as `[io.Reader]`, lists, and indented code blocks.
- Say what each function returns, the errors it returns and when, and whether a type is safe for
  concurrent use by multiple goroutines. State only what the code does, and describe planned
  behavior as planned, never in the present tense.
- Write examples as `Example` functions in `_test.go` files, such as `func ExampleParse()`, ending
  with an `// Output:` comment. `go test` runs them and checks the output, and pkg.go.dev shows
  them beside the function.
- Write code comments that explain why, not what, and keep them true when the code changes. Delete
  commented-out code instead of leaving it.

### Module READMEs

Give each of the **Published modules** a `README.md`. pkg.go.dev shows it on the module's page,
which is often the first thing a new user reads, so write it for someone deciding whether to use
the module, in this shape:

1. `# <module>`, then one short paragraph on what the module is and does.
2. `## Installation`: `go get <module path>`, and the Go versions it supports.
3. `## Usage`: a short example that runs, then what a user must know to avoid errors.
4. `## Status`: the version and how stable the API is. Then, kept apart, what is built today, what
   is left out by design, and what is planned.
5. `## Documentation`: links to the module on pkg.go.dev, its write-up in the **Design docs**, and
   the project.
6. `## License`: the license, with a link to the license file.

- Keep a license file that pkg.go.dev recognizes at the module's root. Without one, pkg.go.dev
  shows only limited information about the module.
- Keep the README's example in step with an `Example` function, so `go test` catches it when it
  stops working.

### Module paths and tags

- Make the module path the repository's path, such as `github.com/acme/lib`, so `go get` finds it.
  A module in a subfolder gets that folder in its path and in its tags: `tools/v1.2.0` for the
  module in `tools/`.
- Tag each release `vX.Y.Z` on the commit to release. Tags before v1.0.0 promise nothing about
  compatibility.

## Tests

- Follow the **Test layout**. Where `testing.md` is adopted, it sets how strict and complete the
  tests must be.
- Give every behavior change a test. Start every bug fix with a test that fails before the fix.
- Write table-driven tests: a slice of cases, each with a name, run as subtests with
  `t.Run(tc.name, …)`. Mark subtests that share nothing with `t.Parallel()`.
- Write failures that say what was called, what came back, and what was expected:
  `t.Errorf("Parse(%q) = %v, want %v", in, got, want)`. Use `t.Fatalf` only when the rest of the
  test can't run, and call it only from the test's own goroutine.
- Use the `testing` package's helpers: `t.Helper()` in helper functions, `t.Cleanup`, `t.TempDir`,
  `t.Setenv`, `t.Context` (1.24), and `t.Chdir` (1.24). `t.Setenv` and `t.Chdir` can't be used in
  parallel tests.
- Write checks as plain `if` statements with `t.Errorf`, not with an assertion library, unless the
  project already uses one; the Go FAQ and Google's Go Style Guide explain why plain checks give
  clearer failures. Compare structs and slices with `cmp.Diff` from `github.com/google/go-cmp`,
  where the **Dependency policy** allows it, which prints what differs. `reflect.DeepEqual` treats
  a nil slice and an empty one as different.
- Write a fuzz test, `func FuzzParse(f *testing.F)`, for every parser of **Untrusted input**. Seed
  it with `f.Add`, run it with `go test -fuzz=FuzzParse -fuzztime=60s`, and commit each failing
  input that it saves in `testdata/fuzz/FuzzParse/`, which `go test` then runs every time.
- Keep fixtures and golden files in `testdata/`, which the go command ignores when it builds.
  Update golden files through a flag, such as `-update`, never by hand.
- Use `net/http/httptest` for HTTP handlers and clients, and `testing/fstest.MapFS` for code that
  reads an `fs.FS`. Mock only what the test can't control, such as the network or the clock.
- Keep tests deterministic: no `time.Sleep` to wait for goroutines, a fixed clock, and seeded
  random numbers. Run the suite with `-shuffle=on` now and then, to find tests that depend on
  their order.
- Run `go vet ./...` on its own. `go test` runs only a few of vet's checks, such as `printf`; it
  doesn't run `copylocks` or `lostcancel`.
- Run the tests on every version in the **Toolchain**.

## Style, lints, and the toolchain

- Format every file with `gofmt`, or with `gofumpt` where the **Lint configuration** names it, and
  group imports as `goimports` does.
- Follow Effective Go, Go Code Review Comments, and Google's Go Style Guide for names:
  - `MixedCaps`, never underscores, with initialisms in one case: `userID`, `ServeHTTP`,
    `parseURL`.
  - Short receiver names, the same in every method, never `this` or `self`.
  - No `Get` prefix on getters: `Owner()` and `SetOwner()`.
  - Short names for short scopes, and longer, clearer names as the scope grows.
- Set linter options only in the **Lint configuration**, not on the command line.
- When a linter is wrong in one place, silence that one check on that one line, with a reason:
  `//nolint:gosec // the path comes from our own config` for golangci-lint, or
  `//lint:ignore SA1019 reason` for staticcheck. Write `//nolint:` with no space after the `//`
  or the colon; golangci-lint doesn't read `// nolint` as a directive.
- Report suppressions that nothing needs any more, so an exception can't outlive its reason.
  Turn on golangci-lint's `nolintlint` with `require-explanation` and `require-specific`: it then
  rejects a bare `//nolint`, and reports one that suppresses nothing. staticcheck reports a
  `//lint:ignore` line that matches nothing on its own.
- Run `go fix ./...` (1.26) when the **Toolchain**'s oldest version rises, and review its diff as
  you would a person's: its modernizers rewrite code to use newer features, such as `range 3` in
  place of a counting loop.
- Keep `go.mod` and `go.sum` tidy: run `go mod tidy`, and fail CI when `go mod tidy -diff` prints
  anything. Run `go generate ./...` for the **Code generation**, and fail CI when its committed
  output changes.
- Don't leave `fmt.Println` calls for debugging behind.
- Keep the **Toolchain**. Don't raise the `go` line as a side effect of another task. `go get` can
  raise it on its own when a new dependency requires a newer Go, so read the `go.mod` diff after
  every `go get`.

## Dependencies and modules

- Follow the **Dependency policy**. Never add a module or a tool without asking. When you propose
  one, say what it does that the standard library or existing code can't, and give its license,
  how well it is maintained, and how many modules it brings in. Modules under `golang.org/x/` are
  dependencies too: the Go team maintains them, but outside the Go 1 compatibility promise.
- Commit `go.mod` and `go.sum`. The go command picks the oldest version of each dependency that
  satisfies every requirement (minimal version selection), so a build uses the same versions until
  someone changes `go.mod`. `go.sum` holds checksums that the go command checks on every download.
- Change one dependency with `go get example.com/mod@v1.4.2`. Upgrading all of them with
  `go get -u ./...` is a change of its own.
- Manage development tools with the `tool` directive (1.24), `go get -tool <path>@<version>`, and
  run them with `go tool <name>`, instead of a `tools.go` file. A tool's dependencies join the
  module's dependency graph, so they can raise the versions your code builds with. Install a tool
  whose documentation says otherwise as it says: golangci-lint recommends its released binaries,
  because builds through `go install` or `go tool` aren't guaranteed to work.
- Use `replace` only while you develop against a local copy: dependents ignore it, and a `replace`
  that points into your machine breaks everyone else's build.
- Don't commit a `go.work` file, which ties a build to one checkout's folder layout.
- Run `govulncheck ./...` in CI. It reports only the known vulnerabilities in code the program
  can call.
- Never edit files in the module cache or in `vendor/` by hand.

## Builds and releases

- Follow the **Release builds**. Build with `-trimpath`, which removes the build machine's paths
  from the binary.
- Read the version at run time from `runtime/debug.ReadBuildInfo`, which holds the module's
  version and, when built from a repository, the commit, rather than setting a variable with
  `-ldflags -X`.
- A static binary built with `CGO_ENABLED=0` runs in a minimal image, but that image also needs the
  root certificates that TLS checks against, and the time zone database unless the program embeds
  `time/tzdata`.
- Embed files the program needs with `//go:embed`, instead of reading them from a path at run
  time.
- Check what a binary contains with `go version -m <binary>`, and scan it with
  `govulncheck -mode=binary`.

## Before finishing

1. Run every **Check commands** command and read its output. Fix every warning, not only the
   errors.
2. Check that `gofmt -l .` prints nothing, run `go vet ./...` and `go test -race ./...`, and check
   that `go mod tidy -diff` prints nothing.
3. Run the tests on each version in the **Toolchain** that you can, for example with
   `GOTOOLCHAIN=go1.26.0 go test ./...`, which downloads that toolchain, so ask first. Say which
   versions you couldn't run.
4. If you changed generated code's inputs, run `go generate ./...` and check that its output is in
   the same change.
5. If you changed the **Public API**, run its check, read `go doc` for each changed name, and
   reread the doc comments and the README against the code.
6. If you changed dependencies, check that `go.mod` and `go.sum` are in the same change, that the
   `go` line didn't move, and that `govulncheck ./...` reports nothing new.
7. Review your diff as a reviewer would. Look for an error discarded with `_`, a `panic`, a
   goroutine without an owner, a missing `defer cancel()`, `context.Background()` inside request
   code, `time.Sleep` in a test, `math/rand` used for a token, SQL built with `fmt.Sprintf`,
   `text/template` writing HTML, `InsecureSkipVerify`, a `//nolint` without a reason, an exported
   name without a doc comment, and missing tests. Then report what you ran, what you didn't, and
   what remains.
