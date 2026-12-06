---
paths:
  - "**/*.cs"
  - "**/*.csproj"
  - "**/*.props"
  - "**/*.targets"
  - "**/*.sln"
  - "**/*.slnx"
  - "**/*.razor"
  - "**/*.cshtml"
  - "**/*.resx"
  - "**/packages.lock.json"
  - "**/.editorconfig"
  - "**/.globalconfig"
  - "global.json"
  - "nuget.config"
  - "NuGet.Config"
---

# C# standards

These rules cover the C# in this repository: libraries, applications, ASP.NET Core services, tests,
benchmarks, and the project, build, and package files around them. They describe how a senior
engineer writes C# on .NET. XML doc comments, error messages, and other text follow `writing.md`
in this folder. The HTML that Razor pages and Blazor components send to browsers also follows
`web-front-end.md` where it is adopted.

C# gives you strong tools against whole classes of bugs: nullable reference types, records,
`required` members, exhaustive `switch` expressions, `async` and `await`, and the analyzers that
ship with the .NET SDK. Most of them only warn, and a warning goes unnoticed in a long build log.
Much of this rule is about turning them on, treating their warnings as errors, and writing code in
which they can do their work.

Apply these rules to code you write or edit. Don't rewrite existing code only to make it conform;
fix a passage when you are already changing it, and mention anything else you notice.

## Project details

A repository fills in this section when it adopts the rule, and the rest of the rule refers to
each value by its bold name. If a value still reads `[FILL IN: …]`, the rule isn't set up here
yet. Work out that value from the repository itself, and tell the user which values are missing
so they can fill them in.

- **Projects:** [FILL IN: the solution and its projects and what each is for, for example
  `App.slnx` with a class library in `src/Billing/`, an ASP.NET Core app in `src/Api/`, and a test
  project for each in `tests/<Project>.Tests/`, or where a map of them lives]
- **Toolchain:** [FILL IN: the target frameworks, the C# version, and the .NET SDK and where each
  is set, for example `net10.0` and C# 14 (its default) in `Directory.Build.props`, with the SDK
  pinned in `global.json`]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  `dotnet format --verify-no-changes`, `dotnet build -warnaserror`, and `dotnet test`]
- **Lint configuration:** [FILL IN: the analyzers and code style rules and where they are set, for
  example `AnalysisLevel` set to `latest-recommended`, `EnforceCodeStyleInBuild`, and
  `TreatWarningsAsErrors` in `Directory.Build.props`, with severities in the root `.editorconfig`]
- **Nullable context:** [FILL IN: where nullable reference types are on and how strictly, for
  example `<Nullable>enable</Nullable>` for every project in `Directory.Build.props`, with
  `<WarningsAsErrors>nullable</WarningsAsErrors>`, or the projects that still have it off]
- **Dependency policy:** [FILL IN: "none" if no third-party packages are allowed, or how a package
  gets approved and where approved packages are listed, for example `docs/dependency-policy.md`]
- **Errors:** [FILL IN: the exception design, for example exceptions that derive from one
  `AppException` in `src/Core/Errors/`, mapped to Problem Details responses by the exception
  handler in `src/Api/ErrorHandling.cs`]
- **Logging:** [FILL IN: how code reports diagnostics, for example `ILogger<T>` from dependency
  injection, with `[LoggerMessage]` methods for frequent messages, exported through OpenTelemetry
  in `src/Api/Program.cs`, and which code may write to the console]
- **Concurrency:** [FILL IN: how work runs at the same time, for example `async` all the way down
  in request handling, `BackgroundService` classes reading a bounded `Channel<T>` for background
  work, and no shared mutable state outside `ConcurrentDictionary`, or "none"]
- **Languages:** [FILL IN: the languages users see the program's text in, which are right to left,
  where that text lives, for example `.resx` files in `src/Api/Resources/` read through
  `IStringLocalizer<T>`, and who reviews translations, or "English only"]
- **Untrusted input:** [FILL IN: the code that reads data from outside the program (requests,
  uploads, messages, files, and other services' responses), and where its limits are defined, or
  "none"]
- **Native code:** [FILL IN: platform invoke (P/Invoke) calls, `unsafe` code, and the native
  libraries the code loads, and what approval new native code needs, or "none"]
- **Deployment:** [FILL IN: how applications are published, for example framework-dependent
  container images built by `dotnet publish /t:PublishContainer`, or a self-contained Native AOT
  command-line tool, or "none" for a library]
- **Public API:** [FILL IN: the assemblies whose public types other code uses, and how breaking
  changes are caught, for example Microsoft.CodeAnalysis.PublicApiAnalyzers with
  `PublicAPI.Shipped.txt` in each library, plus package validation against the last release, or
  "none"]
- **Published packages:** [FILL IN: the NuGet packages published to nuget.org or another feed, each
  of which needs its own README and package metadata, or "none"]
- **API docs:** [FILL IN: how the API reference is built, for example XML doc comments with
  `GenerateDocumentationFile`, built into a site by DocFX, or "XML doc comments only"]
- **Design docs:** [FILL IN: where each project's design is written up, for example
  `docs/projects/<project>.md`, or "none"]
- **Test layout:** [FILL IN: the test framework, folders, and naming, for example xUnit v3 with one
  `tests/<Project>.Tests/` project for each project, and integration tests in
  `tests/Api.IntegrationTests/` that use `WebApplicationFactory<Program>`]

## Decisions that are the user's

Stop and ask the user before you:

- add a dependency, including a NuGet package, an analyzer, a source generator, or a .NET tool;
- change a public API, an HTTP route or a response's shape, a stored or exchanged data format, or
  a database schema or migration;
- change the **Toolchain**: a target framework, the C# version, or the SDK in `global.json`;
- turn off nullable reference types, or lower the **Lint configuration**'s analysis level;
- add P/Invoke, `unsafe` code, reflection that trimming or Native AOT (ahead-of-time compilation
  to machine code) can't see, or dynamic code generation;
- add a singleton that holds mutable state, a background service, or a new dependency injection
  lifetime for an existing service;
- or weaken an analyzer rule, a test, or a check.

## Making a change

- **Read first.** Read the code around a change, the XML doc comments of what it calls, and the
  tests that cover it. Check the **Projects** to find where new code belongs. Before you write a
  helper, check the base class library and ASP.NET Core: LINQ, `System.Collections.Frozen`,
  `System.Text.Json`, `TimeProvider`, the options pattern, and the built-in validation already do
  much of what projects once wrote themselves.
- **Check each step.** After each step, build the project you changed with `dotnet build`, and run
  its tests with a filter, such as `dotnet test tests/Billing.Tests --filter Invoice`, which is
  much faster than the full suite.
- **Fix the cause, not the symptom.** For a bug, first write a test that fails, then fix the bug
  and show the test passing. Don't add a null check, a `?.`, or a `catch` to step past a value
  that should never be missing; find out why it is missing.
- **Don't silence the compiler.** Never add the null-forgiving operator `!`, a cast, a
  `#pragma warning disable`, a `[SuppressMessage]`, or an entry in `NoWarn` only to make a warning
  go away. Work out what it is saying, then fix the types or the design.

## Know your .NET and C# version

- Write code that every target framework in the **Toolchain** supports. Each .NET release comes
  with a C# version, and the compiler uses that version by default: C# 12 for .NET 8, C# 13 for
  .NET 9, C# 14 for .NET 10, and C# 15 for .NET 11. Don't set `LangVersion` higher than the
  target framework's default, which Microsoft doesn't support, because newer features can need
  types and runtime support that the older framework lacks. Never set it to `latest`, which
  changes meaning with each SDK, and use `preview` only to try features out.
- The main additions of recent C# versions are:
  - C# 8: nullable reference types, async streams (`IAsyncEnumerable<T>`), default interface
    members, indices and ranges, `switch` expressions, and `using` declarations.
  - C# 9: records, `init` accessors, top-level statements, and target-typed `new()`.
  - C# 10: record structs, global `using` directives, and file-scoped namespaces.
  - C# 11: `required` members, raw string literals, list patterns, static abstract interface
    members (generic math), UTF-8 string literals (`"abc"u8`), and `file`-local types.
  - C# 12: primary constructors on classes and structs, collection expressions (`[1, 2, 3]`),
    default parameters in lambdas, and aliases for any type.
  - C# 13: `params` collections, the `System.Threading.Lock` type in `lock` statements, and
    partial properties.
  - C# 14: extension members, the `field` keyword in property accessors, and null-conditional
    assignment (`customer?.Order = order`).
  - C# 15: union types, `closed` class hierarchies, arguments in collection expressions
    (`[with(capacity: n), .. values]`), extension indexers, and labeled `break` and `continue`.
- Microsoft supports a Long Term Support (LTS) release, every even-numbered one, for three years,
  and a Standard Term Support (STS) release for two years, since .NET 9. Check the dates on the
  .NET support policy page, and don't add a target framework that no longer gets security fixes.
- Where frameworks really differ, use `#if NET10_0_OR_GREATER` and the other symbols the SDK
  defines for each target, and build and test every target.

## Design with types

- Turn on nullable reference types, as the **Nullable context** says, and treat their warnings as
  errors. A `string` parameter then promises a value, and `string?` says that `null` is allowed.
  Callers that compile without nullable checks can still pass `null`, so a public method still
  checks its arguments with `ArgumentNullException.ThrowIfNull`.
- Make invalid states unrepresentable:
  - Use a `record` for a value whose identity is its data, and `required` and `init` for
    properties that must be set when the object is made.
  - Use a class for each state, or a closed set of records, instead of one class whose
    properties are set only in some states. From C# 15, a `union` type or a `closed` hierarchy
    lets the compiler check that a `switch` handles every case without a discard arm.
  - Give IDs and units types of their own, such as `readonly record struct UserId(Guid Value)`, so
    a `UserId` can't be passed where an `OrderId` belongs.
- Parse at the boundary. Bind a request to a data transfer object (DTO), validate it once where it
  enters the program, and turn it into the domain's types, so code inside never checks it again.
- Seal classes that aren't designed for inheritance. A sealed class can still be tested, and the
  runtime can call its methods directly instead of through a virtual call.
- An enum variable can hold any value of its underlying type: `(OrderStatus)42` compiles and
  runs. Check enums that come from input with `Enum.IsDefined`, and end a `switch` expression over
  an enum with a discard arm that throws, because the compiler warns (CS8524) when unnamed values
  aren't handled.
- Treat `switch` expressions that don't cover every case as errors: the compiler warns (CS8509),
  and at run time an unmatched value throws a `SwitchExpressionException`.
- Primary constructor parameters (C# 12) are captured as mutable variables, not readonly fields.
  When a class must not change one after construction, assign it to a `readonly` field.
- Accept the most general type and return the most specific one that you're willing to promise:
  take `IEnumerable<T>` or `IReadOnlyList<T>`, and return `IReadOnlyList<T>` rather than a
  `List<T>` that callers can change.
- Inject dependencies through constructors. Don't resolve them from the service provider inside
  your code (the service locator pattern), and don't keep mutable state in `static` fields.
- Keep `struct`s small and immutable (`readonly struct`). A struct is copied on every assignment
  and every call, so a method that changes a copy leaves the original as it was.

## Values and common traps

- `==` on two class instances compares references, unless the class overloads it. Records and
  `string` compare values. Override `Equals` and `GetHashCode` together, or use a record.
- A record's generated equality compares each field with `EqualityComparer<T>.Default`, so two
  records that hold equal arrays or lists aren't equal: the collections compare by reference.
  `with` makes a shallow copy, so the copy shares those collections.
- LINQ queries run each time you enumerate them, not when you write them. Enumerating an
  `IEnumerable<T>` twice can run a database query twice, or give different results. Call
  `ToList()` once when you need the results more than once. Analyzer CA1851, which is off by
  default, reports multiple enumerations.
- An iterator method (one with `yield return`) runs none of its body until the first `MoveNext`,
  so argument checks in it run late. Check the arguments in a public method that then calls a
  private iterator.
- A lambda captures variables, not values. Each `foreach` iteration has its own variable, but a
  `for` loop has one variable for the whole loop, so lambdas made in a `for` loop all see its final
  value. Copy it into a local inside the loop.
- `First()`, `Single()`, and `Last()` throw when nothing matches, and `Single()` throws when more
  than one does. Use the `OrDefault` versions only when "none" is a normal answer.
- `Dictionary<TKey, TValue>` doesn't promise an iteration order. Sort before the order reaches
  output, files, or test expectations.
- Strings are immutable, so `+=` in a loop copies the whole string each time. Use a
  `StringBuilder`, or `string.Join` and `string.Concat`.
- `DateTime` has a `Kind` (`Utc`, `Local`, or `Unspecified`), and arithmetic and comparison ignore
  it. Use `DateTimeOffset` for instants.

## Errors and exceptions

- Follow the **Errors** design.
- Throw an exception for a failure the caller can't prevent, and check arguments with the guard
  methods: `ArgumentNullException.ThrowIfNull`, `ArgumentException.ThrowIfNullOrEmpty`,
  `ArgumentOutOfRangeException.ThrowIfNegative`, and `ObjectDisposedException.ThrowIf`.
- For failures that are normal outcomes, such as a lookup that finds nothing or input that doesn't
  parse, use the `Try` pattern, `bool TryParse(string s, out T value)`, or a result type that the
  **Errors** design defines.
- Rethrow with `throw;`, which keeps the original stack trace. `throw ex;` starts a new one at the
  `throw`, and analyzer CA2200 reports it.
- Keep the cause: pass the caught exception as the `innerException` of the one you throw, and add
  what failed and with which value.
- Catch the narrowest exception you can handle, and filter with `when` rather than catching and
  rethrowing. Catch `Exception` only at the top of a request, a job, or a background service, where
  the host logs it, and never let it pass silently.
- Let `OperationCanceledException` propagate when the caller canceled; it isn't a failure to log
  as an error.
- Don't use exceptions for control flow in a hot path: throwing costs far more than returning.

## Async code and concurrency

- Follow the **Concurrency** model.
- Go `async` all the way down. Never block on a task with `.Result`, `.Wait()`, or
  `.GetAwaiter().GetResult()`: where a synchronization context exists, as in desktop apps, that
  can deadlock, and everywhere it ties up a thread that could serve other work.
- Return `Task` or `ValueTask` from async methods, never `void`. An exception in an `async void`
  method can't be caught by the caller and can end the process. Use `async void` only for event
  handlers.
- Name async methods with an `Async` suffix, take a `CancellationToken` as the last parameter,
  and pass it to every call that accepts one. In library code, add `ConfigureAwait(false)` to each
  `await`, so the library doesn't need the caller's synchronization context.
- Await a `ValueTask` exactly once. Don't await it twice, read `.Result` before it completes, or
  store it; call `.AsTask()` when you need a `Task`.
- Never start work that nothing waits for (fire and forget) in a request: when the request ends,
  its services are disposed, and an exception goes nowhere. Queue the work to a `BackgroundService`
  through a bounded `Channel<T>`.
- Run independent operations at the same time with `Task.WhenAll`, and bound fan-out with
  `Parallel.ForEachAsync` and its `MaxDegreeOfParallelism`, or a `SemaphoreSlim`.
- `Dictionary`, `List`, and the other collections in `System.Collections.Generic` aren't safe for
  concurrent writes, and a race can corrupt them. Protect shared state with a `lock` on a private
  `System.Threading.Lock` object (.NET 9), use `System.Collections.Concurrent`, or give one task
  ownership. Keep the lock's field typed as `Lock`: cast to `object`, it makes the `lock` statement
  fall back to the older `Monitor` locking. `ConcurrentDictionary.GetOrAdd` can run its factory
  more than once.
- A `lock` block can't contain an `await`. Use `SemaphoreSlim.WaitAsync` to guard async code.
- Mind dependency injection lifetimes: a singleton that receives a scoped service, such as an
  Entity Framework (EF) Core `DbContext`, keeps that one instance for the life of the app and
  shares it between requests. ASP.NET Core checks for this in the Development environment.

## Resources

- Dispose what you create: use a `using` declaration (`using var stream = File.OpenRead(path);`)
  or `await using` for an `IAsyncDisposable`. Don't dispose services that dependency injection
  gave you; the container owns them.
- Don't create an `HttpClient` for each request: each one opens its own connections, and they can
  run out. Use `IHttpClientFactory`, or one long-lived client whose `SocketsHttpHandler` has a
  `PooledConnectionLifetime`, so it picks up DNS changes.
- Wrap a native handle in a `SafeHandle`, and write a finalizer only in that case.

## Logging and output

- Follow the **Logging** setup. Take an `ILogger<T>` through the constructor; a library defaults
  to `NullLogger<T>.Instance` when none is given.
- Use message templates with named placeholders, never string interpolation:
  `logger.LogInformation("Imported {Count} rows from {File}", count, path)`. The template stays the
  same for every call, so tools can group and search the messages, and the values are formatted
  only when the message is written. Analyzer CA2254 reports a template that isn't constant.
- For messages logged often, declare them as `[LoggerMessage]` methods, which the source
  generator turns into code that doesn't allocate when the level is off.
- Never log secrets, tokens, connection strings, or personal data.
- Don't leave `Console.WriteLine` or `Debug.WriteLine` calls used for debugging behind.

## Time, numbers, and money

- Get the current time from a `TimeProvider` (.NET 8) that the code receives, not from
  `DateTime.Now` or `DateTimeOffset.UtcNow` inside the logic, so tests can replace it with a
  `FakeTimeProvider`.
- Store and compare instants as UTC `DateTimeOffset` values, and convert to a user's time zone
  only to show a time. Use `DateOnly` and `TimeOnly` for dates and times of day without a zone.
- Measure durations with `Stopwatch.GetTimestamp()` and `Stopwatch.GetElapsedTime`, which use a
  clock that only moves forward.
- Use `decimal` for money, never `double` or `float`: `0.1 + 0.2 == 0.3` is `false` for `double`.
- `Math.Round` rounds halves to the even neighbor by default: `Math.Round(2.5)` is 2. Pass the
  `MidpointRounding` mode that the domain requires.
- Integer arithmetic wraps silently on overflow unless it runs in a `checked` context, or the
  project sets `CheckForOverflowUnderflow`. Use `checked` for sizes and counts computed from input.
  `decimal` arithmetic always throws an `OverflowException` instead of wrapping.

## Text for users and languages

This section covers the text a program shows people: its pages, messages, and console output, and
its errors as the user sees them. With "English only" as the **Languages** value, the first two
points still apply, so the program can be translated later.

- Keep user-facing text in `.resx` resources, as the **Languages** value says, and read it through
  `IStringLocalizer<T>` or the generated resource class. Logs and exception messages are for
  developers: keep them in English and out of the resources.
- Translate the template, then fill it in. Never build a sentence from pieces, and never choose a
  word form with `count == 1`. .NET's resources have no plural support, so use a library that
  follows the Unicode Common Locale Data Repository (CLDR) plural rules, where the **Dependency
  policy** allows it, or a resource for each form that the code picks with those rules.
- Formatting and parsing use the current culture unless you say otherwise. `double.Parse("1.5")`
  returns 15 in German, where the comma is the decimal separator and the period separates
  thousands. For text that programs read,
  pass `CultureInfo.InvariantCulture`; for text people read, pass their culture. Analyzer CA1305
  reports a call that relies on the current culture; it's off by default, so turn it on in the
  **Lint configuration**.
- Compare identifiers, keys, file paths, and protocol text with `StringComparison.Ordinal` or
  `OrdinalIgnoreCase`. `StartsWith(string)`, `EndsWith(string)`, `IndexOf(string)`, and
  `string.Compare` compare by the current culture's rules unless you pass a `StringComparison`.
  `ToUpper()` follows the culture too: in Turkish, `"i".ToUpper()` is `"İ"`. Analyzers CA1307,
  CA1309, CA1310, and CA1311 report these calls; turn them on too.
- .NET reads culture data from International Components for Unicode (ICU) on Linux, macOS, and
  current versions of Windows, so culture-aware results can change with the ICU version. A
  container image without ICU needs `InvariantGlobalization` set, and then every culture behaves
  like the invariant one.
- `string.Length` counts UTF-16 code units, not the characters a reader sees: an emoji can be two,
  and "é" written as "e" plus a combining accent is two. Count and cut text with
  `StringInfo` (text elements), normalize it with `string.Normalize()` before you compare it, and
  sort it for a language with `CompareInfo` or a culture-aware `StringComparer`.
- When you insert a name or a number into a sentence in a right-to-left language, wrap it in the
  invisible isolation marks FSI and PDI (U+2068 and U+2069), so it doesn't reorder the text around
  it.
- Treat translations you write as drafts, and list their resource names in your report for a
  native speaker to review.

## Untrusted input

Treat every byte from outside the program as possibly malformed or hostile, especially in the
**Untrusted input** code.

- **SQL.** Pass values as parameters: `SqlParameter` with ADO.NET, an anonymous object with
  Dapper, or EF Core's `FromSql` and `ExecuteSql`, which turn interpolated values into parameters.
  Never build SQL by joining strings, including with EF Core's `FromSqlRaw` and `ExecuteSqlRaw`.
  Choose table and column names from an allowlist.
- **HTML.** Razor encodes every `@` value for HTML. Never pass input to `Html.Raw` or wrap it in
  Blazor's `MarkupString`, which turn the encoding off. Outside Razor, encode with
  `HtmlEncoder.Default` or `JavaScriptEncoder.Default` for the context.
- **Deserialization.** Never deserialize outside data into types that the data names. Don't use
  `BinaryFormatter`, which .NET 9 no longer supports, or Newtonsoft.Json with any
  `TypeNameHandling` but `None`. Deserialize with `System.Text.Json` into types you define, and
  allow polymorphism only through a fixed list of `[JsonDerivedType]` attributes. By default it
  ignores properties it doesn't know and accepts duplicate properties; use
  `JsonSerializerOptions.Strict` (.NET 10), which rejects both and enforces nullable annotations
  and required constructor parameters, where the input should match the type exactly.
- **XML.** Keep `DtdProcessing.Prohibit`, the default for `XmlReader`, and never give an
  `XmlDocument` or an `XmlReader` an `XmlResolver` for input, so external entities stay off.
- **Paths.** `Path.Combine("/srv/data", "/etc/passwd")` returns `/etc/passwd`, because an absolute
  argument discards the ones before it. Resolve a joined path with `Path.GetFullPath`, and check
  that it starts with the root's full path plus `Path.DirectorySeparatorChar`, compared with
  `StringComparison.Ordinal`, before you open it. `ZipFile.ExtractToDirectory` refuses entries
  that would land outside the destination; code that extracts entries itself must check each one
  the same way.
- **Processes.** Start other programs with `ProcessStartInfo.ArgumentList`, adding one argument at
  a time, and keep `UseShellExecute` false, the default on .NET. Never build a command line for a
  shell from input.
- **Regular expressions.** A `Regex` has no timeout by default, and some patterns take exponential
  time on crafted input. Use `RegexOptions.NonBacktracking` (.NET 7), which runs in linear time, or
  pass a match timeout, and generate patterns at build time with `[GeneratedRegex]`. Never build a
  pattern from input: even `NonBacktracking` assumes the pattern itself is trusted.
- **Sizes.** Limit what you accept before you parse it: Kestrel's request body limit,
  `[RequestSizeLimit]`, the length of each string and collection in a DTO, and the `MaxDepth` of
  `System.Text.Json`.
- **Overposting.** Bind requests to DTOs that hold only the fields a caller may set, never to EF
  Core entities, or a caller can set fields such as `IsAdmin`.
- **Secrets.** Make tokens with `RandomNumberGenerator`, such as
  `RandomNumberGenerator.GetHexString(32)` (.NET 8), never with `Random` or `Random.Shared`.
  Compare secrets with `CryptographicOperations.FixedTimeEquals`, whose timing doesn't reveal where
  two values differ. Hash passwords with ASP.NET Core Identity's `PasswordHasher<TUser>`, or with
  `Rfc2898DeriveBytes.Pbkdf2`, and check the work factor against the OWASP Password Storage Cheat
  Sheet. `PasswordHasher`'s default is 100,000 iterations of PBKDF2 with HMAC-SHA512, which
  `PasswordHasherOptions.IterationCount` can raise.
- **Certificates.** Keep Transport Layer Security (TLS) checks on. Never return `true` from a
  `ServerCertificateCustomValidationCallback`, or use `DangerousAcceptAnyServerCertificateValidator`
  outside a test.
- **Outgoing requests.** Fetch a URL that input chose only after you check its host against an
  allowlist. To stop requests to internal addresses even after a Domain Name System (DNS) record
  changes, check each address in a `SocketsHttpHandler.ConnectCallback` (server-side request
  forgery, or SSRF).
- **ASP.NET Core.** Require authorization by default with a fallback policy, and mark public
  endpoints with `[AllowAnonymous]`. Keep cross-site request forgery (CSRF) protection on:
  antiforgery tokens for forms, and from ASP.NET Core 11 the cross-origin checks it applies by
  default where a request's form data is read. List the proxies you trust in `KnownProxies` and
  `KnownIPNetworks` (`KnownNetworks` is obsolete from ASP.NET Core 10) before you call
  `UseForwardedHeaders`: by default it trusts only loopback, and trusting more than your own
  proxies lets a client set its own `X-Forwarded-For` and `X-Forwarded-Proto` values.

## Native code, unsafe code, and trimming

- Follow the **Native code** value. Prefer managed code: native code must be built for every
  platform the **Deployment** targets, and brings native memory bugs into the process.
- Declare P/Invoke calls with `[LibraryImport]` (.NET 7), whose source generator writes the
  marshalling code at build time, rather than `[DllImport]`. Wrap each native handle in a
  `SafeHandle`.
- Use `unsafe` code only with approval; it needs `AllowUnsafeBlocks` in the project. Prefer
  `Span<T>` and `stackalloc` in safe code, which keep bounds checks.
- For trimmed or Native AOT deployments, treat the trimming and AOT warnings, such as IL2026 and
  IL3050, as errors: each marks code that can fail at run time once trimmed. Set `IsAotCompatible`
  in a library meant for AOT, and generate `System.Text.Json` code with a `JsonSerializerContext`
  instead of relying on reflection.

## Performance

- Measure before you optimize, with BenchmarkDotNet and its `[MemoryDiagnoser]`, and profile with
  `dotnet-counters` and `dotnet-trace`. Most slow services wait on the database or the network.
- In hot paths, cut allocations: `Span<T>` and `ReadOnlySpan<char>` instead of substrings,
  `ArrayPool<T>.Shared` for temporary buffers, and `StringBuilder` for strings built in pieces.
  Avoid LINQ in the hottest loops, where its delegates and enumerators allocate.
- Build lookup tables that never change once, as a `FrozenDictionary` or `FrozenSet` (.NET 8).
- Return `ValueTask` only where a benchmark shows that most calls finish without waiting.

## Public APIs

- Keep every API small. Make types `internal` and `sealed` unless other assemblies need them, and
  give tests access with `InternalsVisibleTo` rather than making members public.
- In the **Public API**, each of these breaks callers: removing or renaming a public type or
  member; changing a signature, a parameter's name (callers can pass arguments by name), or a
  return type; adding an abstract member to a public class, or a member without a default
  implementation to a public interface; and sealing a class. Some changes break only callers that
  were compiled against the old version, without a source change: adding an optional parameter,
  changing an optional parameter's default value, and changing a `const` value, which the compiler
  copies into callers. Use `static readonly` for a value that can change. Ask before you make any
  of these, and mark it as `commits.md` requires.
- Deprecate before you remove. Mark the old member with
  `[Obsolete("Use LoadAllAsync instead.", DiagnosticId = "ACME0001")]`, so callers see a warning
  they can suppress by ID, for at least one minor release before the member goes.
- Follow semantic versioning, and check the **Public API** with the tools it names before each
  release.

## Documentation

Three kinds of docs describe a library, and each has its own reader:

- XML doc comments, which editors and IntelliSense show.
- The API reference, which the **API docs** build from the doc comments.
- The README, which is the package's page on nuget.org and in the repository.

Keep all three true. A change to behavior, a signature, an exception, or an option updates every
one of them that describes it, in the same change.

### XML doc comments

- Give every public type and member a `///` doc comment with a `<summary>`, and turn on
  `GenerateDocumentationFile`, so the build reports a missing one (CS1591).
- Describe each parameter with `<param>`, the result with `<returns>`, and each exception a caller
  should handle with `<exception cref="…">` and when it is thrown. Use `<inheritdoc/>` for an
  override or an interface implementation that adds nothing.
- Say whether a type is safe to use from several threads at once. State only what the code does,
  and describe planned behavior as planned, never in the present tense.
- Write code comments that explain why, not what, and keep them true when the code changes. Delete
  commented-out code instead of leaving it.

### Package READMEs

Give each of the **Published packages** a `README.md`, packed with `PackageReadmeFile`. nuget.org
shows it on the package's page, which is often the first thing a new user reads, so write it for
someone deciding whether to use the package, in this shape:

1. `# <PackageId>`, then one short paragraph on what the package is and does.
2. `## Installation`: `dotnet add package <PackageId>`, and the target frameworks it supports.
3. `## Usage`: a short example that compiles, then what a user must know to avoid errors.
4. `## Status`: the version and how stable the API is. Then, kept apart, what is built today, what
   is left out by design, and what is planned.
5. `## Documentation`: links to the API reference, the package's write-up in the **Design docs**,
   and the project.
6. `## License`: the license, with a link to the license file.

- Use absolute URLs for links and images: nuget.org shows the README without the repository
  around it, renders no image with a relative path, and shows images only from the hosts its
  documentation lists.
- Keep the README's example in a test or a sample project that the build compiles, so it can't
  stop compiling unnoticed.

### Package metadata

For each of the **Published packages**, set in the project file: `PackageId`, `Version`,
`Authors`, `Description`, `PackageLicenseExpression` (a Software Package Data Exchange (SPDX)
expression such as `MIT`), `PackageReadmeFile`, `PackageProjectUrl`, `RepositoryUrl`, and
`PackageTags`. Publish symbols as a `.snupkg`, and build in continuous integration (CI) with
`ContinuousIntegrationBuild` set, so the build's paths are normalized and the package's Source
Link points to the exact commit. Turn on `EnablePackageValidation`, with
`PackageValidationBaselineVersion` set to the last release, so packing fails on a breaking
change. Publish from CI with nuget.org's Trusted Publishing, which gives the workflow a key that
lasts one hour instead of a stored API key.

## Tests

- Follow the **Test layout**. Where `testing.md` is adopted, it sets how strict and complete the
  tests must be.
- Give every behavior change a test. Start every bug fix with a test that fails before the fix.
- Name each test for the behavior it checks, such as `Parse_RejectsAmountWithThreeDecimals`, not
  `Test3`.
- Use the framework's data-driven tests, such as xUnit's `[Theory]` with `[InlineData]` or
  `[MemberData]`, for cases that differ only in their data.
- Test ASP.NET Core apps through `WebApplicationFactory<Program>`, which runs the real pipeline in
  memory, and replace only what the test can't control, such as the clock (`FakeTimeProvider`) or
  an outside service's HTTP handler.
- Keep tests independent: no shared mutable state between tests, which most frameworks run in
  parallel; a fresh database or a transaction rolled back for each test; and no dependence on the
  machine's culture or time zone.
- Test the edges: empty, one, the maximum, one past the maximum, `null` where the types allow it,
  and malformed input. Check the exception's type with the framework's `Throws` assertion, and its
  message only where the message itself is the contract.
- Pass the test's cancellation token, such as xUnit v3's `TestContext.Current.CancellationToken`,
  to async calls, so a hung test stops when the run is canceled.
- Run the tests on every target framework in the **Toolchain**: `dotnet test` runs each one in a
  multi-targeted test project.
- Measure coverage with the tool that fits the test runner: coverlet's collector works with
  VSTest, while projects on Microsoft.Testing.Platform, which xUnit v3, NUnit 5, and MSTest 4 use,
  need coverlet.MTP or Microsoft.Testing.Extensions.CodeCoverage. Where `testing.md` asks for
  mutation testing, use Stryker.NET (`dotnet stryker`).

## Style, analyzers, and the toolchain

- Keep the code style in `.editorconfig`, and format with `dotnet format`. Follow the .NET naming
  conventions: `PascalCase` for types, methods, properties, and constants; `camelCase` for
  parameters and locals; an `I` prefix for interfaces; and an `Async` suffix for async methods.
  Use file-scoped namespaces.
- Set analyzer and style severities only in the **Lint configuration** (`.editorconfig` and
  `Directory.Build.props`), not in single files. Run the style rules in the build with
  `EnforceCodeStyleInBuild`, and treat warnings as errors in CI.
- When an analyzer is wrong in one place, suppress that one rule on those lines, with a reason:
  `#pragma warning disable CA1062 // validated by the caller` with a matching `restore`, or
  `[SuppressMessage("Design", "CA1062", Justification = "…")]`. Never suppress a rule for the
  whole project to fix one place.
- Nothing in a command-line build reports a suppression that hides nothing: the compiler doesn't,
  and IDE0079, "Remove unnecessary suppression", runs only in the editor, even with
  `EnforceCodeStyleInBuild`. When you change code under a suppression, remove it and build again to
  see whether it still hides a warning.
- Turn on the security analyzers where the **Untrusted input** code lives. The rules for injection
  (CA2100 and CA3001–CA3012), insecure randomness (CA5394), and insecure deserializers
  (CA2300–CA2330) are off by default, even with `AnalysisLevel` set to `latest-recommended`; only
  `AnalysisMode` `All`, or a severity set for each rule in `.editorconfig`, turns them on.
- Don't leave debugging output, `#if DEBUG` blocks that hide a fix, or commented-out code behind.
- Keep the **Toolchain**. Don't change a target framework, the C# version, or the SDK in
  `global.json` as a side effect of another task; a version change is a change of its own.

## Builds and dependencies

- Follow the **Dependency policy**. Never add a package, an analyzer, or a .NET tool without
  asking. When you propose one, say what it does that the base class library or existing code
  can't, and give its license, how well it is maintained, and how many packages it brings in.
  Check the license of each new major version too: a package can change its license between
  versions, as FluentAssertions did in version 8, which needs a paid license for commercial use.
- Share settings across projects in `Directory.Build.props`, and pin the SDK in `global.json`.
- Manage package versions in one place with Central Package Management: a
  `Directory.Packages.props` file with `ManagePackageVersionsCentrally` set, and a
  `<PackageVersion>` for each package.
- Commit a lock file (`RestorePackagesWithLockFile`, which writes `packages.lock.json`), and
  restore with `--locked-mode` in CI, so the versions that were tested are the versions that build.
  Microsoft's docs advise pinning the SDK exactly (`"rollForward": "disable"` in `global.json`)
  with a lock file, because another SDK can resolve packages differently.
- Keep NuGet's audit on, so a restore warns about packages with known vulnerabilities (NU1901 to
  NU1904), and fail the build on those warnings. It checks transitive packages by default only in
  projects that target .NET 10 or later; set `NuGetAuditMode` to `all` for older targets.
- Map each package to its feed with package source mapping in `nuget.config` when the project uses
  more than one feed (NuGet warns with NU1507 until you do), so no one can publish a package of the
  same name on another feed and have it restored.
- Mark build-time packages, such as analyzers and source generators, with
  `PrivateAssets="all"`, so they don't become dependencies of your package's users.
- Never commit `bin/` or `obj/`.

## Before finishing

1. Run every **Check commands** command and read its output. Fix every warning, not only the
   errors.
2. Build every project in Release as well as Debug, because some analyzer and trimming warnings
   appear in only one of them, and run the tests on every target framework.
3. If you changed public types or members, check the **Public API** with its tools, build the API
   reference as the **API docs** say, and reread the doc comments and the README against the
   code.
4. If you changed what a published package ships, pack it with `dotnet pack`, and list what the
   `.nupkg` holds (it's a zip file). Check that the README, the license, the XML documentation
   file, and every target framework are there, and that secrets and local settings aren't.
5. If you changed dependencies, check that `Directory.Packages.props` and `packages.lock.json` are
   in the same change, and that the restore reports no vulnerable packages.
6. Review your diff as a reviewer would. Look for `!` on a value that can be null, `.Result` or
   `.Wait()`, `async void`, a `CancellationToken` that isn't passed on, `throw ex;`, a `catch` that
   hides an error, string interpolation in a log message, culture-sensitive parsing or comparison,
   SQL built from strings, `Html.Raw` on input, `Random` used for a token, a new `HttpClient` per
   call, a suppression without a reason, and missing docs or tests. Then report what you ran, what
   you didn't, and what remains.
