---
paths:
  - "**/*.c"
  - "**/*.h"
  - "**/*.h.in"
  - "**/CMakeLists.txt"
  - "**/*.cmake"
  - "CMakePresets.json"
  - "**/meson.build"
  - "meson.options"
  - "meson_options.txt"
  - "**/Makefile"
  - "**/*.mk"
  - "**/Makefile.am"
  - "configure.ac"
  - "**/*.pc.in"
  - ".clang-format"
  - ".clang-tidy"
---

# C standards

These rules cover the C in this repository: libraries, programs, headers, tests, fuzz targets, and
the build files around them. They describe how a senior engineer writes C. Doc comments, error
messages, and other text follow `writing.md` in this folder. The rules don't cover C++, but a
header that C++ code includes still follows them, with the `extern "C"` guard that "Headers and
public APIs" describes.

In C, memory safety is the programmer's job. The compiler accepts code whose behavior the
standard leaves undefined, and the optimizer may then remove checks or reorder code on the
assumption that such code never runs. Much of this rule keeps that kind of code out, and catches
it with warnings, sanitizers, and fuzzing when it gets in anyway.

Apply these rules to code you write or edit. Don't rewrite existing code only to make it conform;
fix a passage when you are already changing it, and mention anything else you notice.

## Project details

A repository fills in this section when it adopts the rule, and the rest of the rule refers to
each value by its bold name. If a value still reads `[FILL IN: …]`, the rule isn't set up here
yet. Work out that value from the repository itself, and tell the user which values are missing
so they can fill them in.

- **Components:** [FILL IN: the libraries and programs the build produces and what each is for,
  or where a map of them lives, for example `libparse` in `src/parse/` and the `parse` command in
  `src/cli/`]
- **Toolchain:** [FILL IN: the C standard, the compilers and the oldest version of each that the
  project supports, and the build system, and where each is pinned, for example `-std=c17` with
  GCC 12 or later and Clang 15 or later, built with CMake 3.25 through `CMakePresets.json`]
- **Platforms:** [FILL IN: the operating systems and processors the code runs on, whether it is
  hosted (with the whole standard library) or freestanding (on bare metal or in a kernel), any
  limits on memory or allocation, and where platform-specific code lives, for example Linux and
  macOS on x86-64 and arm64, with Windows code in `src/platform/win32.c`; or "freestanding
  Cortex-M4, no heap after startup, 4 KB stacks"]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  `cmake --preset dev && cmake --build --preset dev && ctest --preset dev`, or `make check`]
- **Build flags:** [FILL IN: the warning, hardening, and static-analysis settings, and where they
  are set, for example `-Wall -Wextra -Wpedantic -Wconversion -Werror` and the hardening flags in
  `cmake/flags.cmake`, with clang-tidy checks in `.clang-tidy`]
- **Sanitizer builds:** [FILL IN: the commands that build and run the tests under the sanitizers,
  for example `cmake --preset asan` for AddressSanitizer and UndefinedBehaviorSanitizer, and
  `cmake --preset tsan` for ThreadSanitizer, or "none"]
- **Coding standard:** [FILL IN: an outside coding standard the code must meet, and where its
  deviations are recorded, for example MISRA C:2023 with deviations in
  `docs/misra-deviations.md`, or the SEI CERT C Coding Standard, or "none"]
- **Dependency policy:** [FILL IN: "none" if no third-party libraries are allowed, or how a library
  gets approved, how it is brought in (system packages found through pkg-config, vcpkg, Conan, or
  a copy in `third_party/`), and where approved ones are listed]
- **Memory ownership:** [FILL IN: how code allocates and who frees, for example "every
  `foo_*_new` has a matching `foo_*_free`, callers own the buffers a function returns, and
  per-request memory comes from the arena in `src/arena.c`"]
- **Errors:** [FILL IN: how functions report failure, for example an `int` that is 0 on success
  and a negative `errno` value on failure, or one `foo_status` enum per library]
- **Logging:** [FILL IN: how code reports diagnostics, for example the `log_*` macros in
  `src/log.h`, and which components may write to stdout or stderr]
- **Concurrency:** [FILL IN: the threading model, for example POSIX threads with one mutex for
  each shared object, C11 `<threads.h>`, or a single-threaded event loop, or "none"]
- **Languages:** [FILL IN: the languages users see the program's text in, which are right to
  left, where that text lives, for example gettext catalogs in `po/<tag>.po`, and who reviews
  translations, or "English only"]
- **Untrusted input:** [FILL IN: the modules that read data from outside the program (files, the
  network, command-line arguments, environment variables, users), and where their limits are
  defined, or "none"]
- **Public API:** [FILL IN: the headers that other code includes, the shared libraries that other
  programs link to, and how the application binary interface (ABI) is versioned and checked, for
  example the headers in `include/foo/`, the soname `libfoo.so.2` (the library name and version
  that linked programs record), and `abidiff` against the last release, or "none"]
- **Published libraries:** [FILL IN: the libraries released for others to build against, each of
  which needs a README, a pkg-config file, and install rules, or "none"]
- **Design docs:** [FILL IN: where each component's design is written up, for example
  `docs/components/<name>.md`, or "none"]
- **Test layout:** [FILL IN: the test framework, folders, and naming, and where fuzz targets
  live, for example tests in `tests/test_<module>.c` run by CTest, and libFuzzer targets in
  `fuzz/`]

## Decisions that are the user's

Stop and ask the user before you:

- add a dependency, including a copied library, a code generator, or a build tool;
- change a public header, the ABI, the soname, a file format, or a network protocol;
- change the **Toolchain**: the C standard, the oldest supported compilers, or the build system;
- support a new platform, or use a compiler extension or inline assembly outside the platform
  layer;
- add threads, signal handlers, global mutable state, or a custom allocator;
- load code at run time with `dlopen` or `LoadLibrary`, or start other programs;
- or weaken the **Build flags**, the **Sanitizer builds**, a test, or a check.

## Making a change

- **Read first.** Read the code around a change, the header that declares each function you call,
  and the tests that cover it. A C function's header comment is often the only place that says
  who frees what it returns. Check the **Components** to find where new code belongs.
- **Check each step.** Build after each step with the **Build flags**, and run the tests of the
  component you changed in one of the **Sanitizer builds**, for example with
  `ctest --preset asan -R parse`; that is much faster than the full check.
- **Fix the cause, not the symptom.** For a bug, first write a test that fails, then fix the bug
  and show the test passing. When a sanitizer reports a bad read, follow its stack traces to where
  the memory was freed or the index went wrong. Don't add a `NULL` check for a pointer that should
  never be null, or zero memory to hide a read of memory that was never set.
- **Don't silence the compiler.** Never add a cast, a `(void)`, a `#pragma GCC diagnostic`, a
  `-Wno-…` flag, or `volatile` only to make a warning go away. A cast tells the compiler to stop
  checking: casting away `const`, or casting to another function pointer type, turns a compile
  error into a crash later. Work out what the warning is saying, then fix the types or the design.
- **Passing tests aren't proof.** Code with undefined behavior can pass every test at `-O0` and
  fail at `-O2`, or with the next compiler release. Test at the optimization level that ships, with
  every compiler in the **Toolchain**.

## Know which C you are writing

- Write for the C standard in the **Toolchain**, and use only what it and every listed compiler
  support. The main additions of each standard are:
  - C99: `<stdint.h>`, `<inttypes.h>`, and `<stdbool.h>`, `//` comments, declarations mixed with
    code, designated initializers, compound literals, flexible array members, `restrict`,
    `inline`, `long long`, and `snprintf`.
  - C11: `_Static_assert`, `_Generic`, `_Alignas`, `_Noreturn`, `_Thread_local`, anonymous
    structs and unions, `<stdatomic.h>`, `<threads.h>`, `aligned_alloc`, and the `"x"` mode of
    `fopen`, which fails if the file already exists. C11 also removed `gets`, and made
    variable-length arrays (VLAs) optional.
  - C17: corrections only, with no new features.
  - C23: `nullptr`; `bool`, `true`, `false`, `static_assert`, `alignas`, and `thread_local` as
    keywords; `constexpr` objects, `typeof`, and `auto` for objects; the `[[nodiscard]]`,
    `[[maybe_unused]]`, `[[fallthrough]]`, and `[[deprecated]]` attributes; `#embed`;
    `<stdckdint.h>` for checked arithmetic; binary literals (`0b1010`) and digit separators
    (`1'000'000`); `= {}` to zero an object; and `strdup`, `strndup`, `memset_explicit`,
    `gmtime_r`, and `localtime_r`. C23 also requires two's complement integers, makes `void f()`
    mean that `f` takes no arguments, and removes old-style function definitions, which list the
    parameter types after the parentheses.
- Check that every compiler supports a C23 feature before you use it. GCC 13 accepts much of C23
  under `-std=c2x`. GCC 14 adds `-std=c23` and `<stdckdint.h>`, and GCC 15 adds `#embed` and makes
  `-std=gnu23` the default. Clang 18 adds `-std=c23`, and Clang 19 adds `#embed` and `constexpr`.
- Always set the C standard, with `-std=` or the build system's setting. Without it, the
  compiler's default decides the language, and that default moves: GCC 15 switched to C23, so code
  that declares `typedef int bool;`, or calls a function declared `void f()` with arguments, stops
  compiling when the compiler is upgraded.
- Test the standard with `__STDC_VERSION__`: `199901L` for C99, `201112L` for C11, `201710L` for
  C17, and `202311L` for C23. GCC 13's `-std=c2x` reports `202000L`, so
  `#if __STDC_VERSION__ >= 202311L` is false there, even though many C23 features work.
- Check for optional features before you use them, with `__STDC_NO_VLA__`, `__STDC_NO_ATOMICS__`,
  and `__STDC_NO_THREADS__`. MSVC has no VLAs. Annex K's bounds-checked functions, such as
  `strcpy_s`, are optional too: glibc and musl don't provide them, and Microsoft's versions differ
  from the standard's.
- A strict mode such as `-std=c17` tells the C library's headers to declare only ISO C. With
  glibc, POSIX functions such as `fileno` are then undeclared, and so is `strdup` before C23.
  Request the interfaces you use with a feature-test macro, set once in the build
  (`-D_POSIX_C_SOURCE=200809L`), because it must come before the first `#include` of every file.
- Treat an undeclared function as a bug. GCC 13 and older accept a call to one with a warning, and
  assume that it returns `int`: GCC 13 compiles `char *s = strdup("x");` under `-std=c17`, and on
  x86-64 the returned pointer is cut to 32 bits. GCC 14 and later reject implicit function
  declarations, implicit `int`, and conversions between pointers and integers without a cast.

## Types and declarations

- Use the type that says what a value is:
  - `size_t` for sizes, counts, and indexes of objects in memory.
  - The exact-width types from `<stdint.h>` (`uint32_t`, `int64_t`) for file formats, network
    protocols, and hardware registers.
  - `bool` for truth values.
  - `int` where the range is small and known, such as a loop over a fixed table.
- Don't assume the sizes the platform you are on happens to have. `long` is 32 bits on 64-bit
  Windows and 64 bits on 64-bit Linux and macOS; use `int64_t` when you need 64 bits. Print the
  `<stdint.h>` types with the `<inttypes.h>` macros (`"%" PRId64`), and `size_t` with `%zu`.
- `char` may be signed or unsigned: it is signed on x86 and on Apple's arm64, and unsigned on
  Linux for Arm and AArch64. Use `unsigned char` or `uint8_t` for bytes. Cast a `char` to
  `unsigned char` before you pass it to a `<ctype.h>` function: `isdigit(c)` is undefined for a
  negative value other than `EOF`, and where `char` is signed, every byte above 0x7F is negative.
- Hide the fields of any struct that has invariants. Declare it in the header
  (`typedef struct parser parser;`) and define it in the `.c` file, so callers can't put it in a
  bad state, and its fields can change without breaking the ABI.
- Use an `enum` for a closed set of cases, and `switch` on it with no `default`. `-Wswitch`, in
  `-Wall`, then reports every `switch` that misses a newly added case. An enum variable can still
  hold any integer, so handle the values that no case matches after the `switch`, for example by
  returning an error.
- Replace `bool` parameters with an enum or named flags: `db_open(path, DB_READ_ONLY)` says what
  `db_open(path, true)` hides.
- Add `const` to every pointer parameter that the function doesn't write through:
  `size_t count_lines(const char *text, size_t len)`.
- Make every function and file-scope variable that no header declares `static`, so it stays
  private to its file, and the compiler warns when it is unused. Turn on `-Wmissing-prototypes`,
  so an exported function that no header declares is reported.
- C has one namespace for all exported names, so start each one with the project's prefix
  (`foo_parser_new`). Never start a name with an underscore followed by a capital letter or a
  second underscore, which are reserved for the compiler and the C library, and avoid names that
  end in `_t`, which POSIX reserves.
- Initialize every variable where you declare it. Use designated initializers
  (`struct buf b = { .cap = 64 };`), which set every field you don't name to zero.
- Check assumptions about sizes and layouts at compile time:
  `static_assert(sizeof(struct header) == 16, "header matches the file format");`, or
  `_Static_assert` before C23.
- Before C23, declare a function that takes no arguments as `void f(void)`. `void f()` declares a
  function whose arguments aren't checked: GCC 13 compiles `f(1, 2)` against it under
  `-Wall -Wextra` with no warning. `-Wstrict-prototypes` reports such declarations.
- Prefer `static inline` functions to function-like macros, and `enum` constants (or `constexpr`
  in C23) to `#define` for integer constants, because the compiler checks their types. Where a
  macro is needed:
  - Name it in `UPPER_SNAKE_CASE`.
  - Put parentheses around each use of a parameter, and around the whole expansion.
  - Wrap a macro that expands to statements in `do { … } while (0)`, so it works as one statement
    after an `if`.
  - Never pass an argument with a side effect, such as `i++`, which the macro may evaluate twice.
- Keep functions short enough that none needs comments to separate its parts, and organize files
  by what they do (`parse.c`, `cache.c`), not by kind (`utils.c`).

## Memory and ownership

- Follow the **Memory ownership** conventions. In the header, document for every pointer
  parameter and every returned pointer who owns it, how long it stays valid, and whether it may
  be `NULL`.
- Pair every allocation with exactly one release, on every path, error paths included. Release
  resources in one place at the end of the function, reached with `goto`, so that each early
  failure doesn't need its own copy of the cleanup:

  ```c
  int table_load(const char *path, struct table *out)
  {
      int status = -1;
      char *buf = NULL;
      FILE *f = fopen(path, "rb");
      if (f == NULL) {
          goto done;
      }
      buf = malloc(TABLE_MAX_BYTES);
      if (buf == NULL) {
          goto done;
      }
      if (table_read(f, buf, TABLE_MAX_BYTES, out) != 0) {
          goto done;
      }
      status = 0;
  done:
      free(buf);
      if (f != NULL) {
          fclose(f);
      }
      return status;
  }
  ```

- Check every `malloc`, `calloc`, and `realloc` for `NULL`, and report the failure as the
  **Errors** convention says.
- Never assign `realloc`'s result straight back to your only pointer to the block. When `realloc`
  fails, `p = realloc(p, n)` overwrites `p` with `NULL`, and the old block leaks. Assign the result
  to a temporary, check it, then replace `p`.
- Don't call `realloc(p, 0)`, which C23 makes undefined behavior. `malloc(0)` may return either
  `NULL` or a pointer you must not dereference, so don't treat its `NULL` as running out of memory.
- Compute sizes without overflow. With a large `count`, `malloc(count * size)` wraps around to a
  small buffer that later writes overrun. Use `calloc(count, size)`, `reallocarray` (glibc 2.26 and
  later, OpenBSD, and FreeBSD), `ckd_mul` from C23's `<stdckdint.h>`, or GCC's and Clang's
  `__builtin_mul_overflow`, or check `count > SIZE_MAX / size` first.
- Write `p = malloc(n * sizeof *p)` rather than `sizeof(struct item)`, so the size stays right
  when the type of `p` changes.
- An array parameter is a pointer: in `size_t len(int a[16])`, `sizeof a` is the size of a
  pointer, and GCC warns about it. Pass a length with every pointer to a buffer, as a
  `(const uint8_t *data, size_t len)` pair or a struct that holds both.
- After `free(p)`, set `p` to `NULL` when the pointer outlives the call, as a struct field does, so
  a later use crashes at once instead of reading memory that something else now owns.
- Never return a pointer to a local variable, or keep one after its block ends.
- Don't put a buffer whose size comes from input on the stack, as a VLA or with `alloca`. A stack
  overflow can't be detected or recovered from. `-Wvla` reports VLAs.
- End a struct whose data follows its header with a flexible array member
  (`unsigned char data[];`, sized when the struct is allocated), not the older `data[1]`, which
  hides the real size from the compiler and from `_FORTIFY_SOURCE`.
- For many small objects that are freed together, such as everything one request allocates, use an
  arena (one large block that objects are carved from in order, and that is freed all at once),
  where the **Memory ownership** conventions include one.

## Strings and buffers

- Never use `gets`, which C11 removed, or `scanf`'s `%s` and `%[` without a width. None of them
  knows how big the buffer is.
- Don't use `strcpy`, `strcat`, or `sprintf` on data whose length you haven't checked. Use
  `snprintf`, and check its result: a negative value is an error, and a value of at least the
  buffer's size means the output was cut off.
- `strncpy` isn't a safe `strcpy`. When the source is too long, it leaves the destination without
  a terminating zero byte; when the source is short, it fills the rest of the buffer with zeros.
  Use `memcpy` with a length you have checked, or `strlcpy` where the platform has it (the BSDs,
  macOS, glibc 2.38 and later, and POSIX.1-2024). `strlcpy` returns the length of the source, so
  a result of at least the buffer's size means the copy was cut off.
- Keep a length with every string that comes from input. Input can contain zero bytes, and a
  loop that calls `strlen` on each pass takes time that grows with the square of the string's
  length.
- A string literal has the type `char[]` in C, but writing to one is undefined behavior. Turn on
  `-Wwrite-strings`, which gives literals a `const` type for warnings, so the compiler reports
  `char *s = "abc";`.
- Wipe secrets with `memset_explicit` (C23), `explicit_bzero` (glibc 2.25 and later, OpenBSD, and
  FreeBSD), or `SecureZeroMemory` (Windows). The compiler may remove a plain `memset` of memory
  that is never read again: GCC 13 at `-O2` drops a `memset` that comes right before `free`.

## Undefined behavior and arithmetic

The C standard sets no requirements at all for code with undefined behavior. Compilers assume
that such code never runs, and optimize on that assumption. For example, GCC 13 at `-O2` compiles
`return x + 1 < x;`, a check for signed overflow, to `return 0;`, because signed overflow can't
happen in a valid program.

- Know the common kinds, and keep every one out:
  - signed integer overflow, including `INT_MIN / -1`;
  - division or remainder by zero;
  - shifting by a negative amount or by at least the type's width, and shifting a signed value
    left into or past its sign bit;
  - reading or writing outside an object, or forming a pointer more than one element past its end;
  - using memory after `free`, or freeing it twice;
  - dereferencing a null pointer, or passing one to `memcpy`, `memset`, and similar functions,
    even with a length of zero (C2y, the revision after C23, makes the zero-length case defined);
  - reading a local variable before it is set;
  - reading or writing an object through a pointer to an incompatible type, which breaks the
    strict aliasing rule;
  - modifying a variable twice, or reading and modifying it, with no ordering between the two, as
    in `i = i++;`;
  - a data race, in which two threads access the same memory, at least one of them writes, and
    nothing orders the accesses;
  - converting a floating-point value to an integer type that can't hold it, as in `(int)1e10`.
- Know what integer promotion does: arithmetic on types narrower than `int` happens in `int`. So
  two `uint16_t` values of 65535 multiply as signed `int`s, and the product overflows. The same
  applies to bytes: with `unsigned char b = 0x80`, `b << 24` shifts into the sign bit of an
  `int`. UndefinedBehaviorSanitizer reports both. Convert to the wide unsigned type first:
  `(uint32_t)b << 24`.
- Unsigned arithmetic wraps around (modulo 2^N for an N-bit type), which is defined, but rarely
  what a size calculation intends. A comparison between a signed and an unsigned value converts
  the signed one, so `-1 < 1u` is false: -1 becomes `UINT_MAX`. `-Wsign-compare`, in `-Wextra`,
  reports these comparisons.
- Check for overflow before the operation, not after it: `if (a > SIZE_MAX - b)` for unsigned
  values, or `ckd_add`, `ckd_sub`, and `ckd_mul` from C23's `<stdckdint.h>`, which return `true`
  when the result doesn't fit.
- Convert to a narrower type only after you check the range. `-Wconversion` reports implicit
  narrowing, and in C it also turns on `-Wsign-conversion`.
- Read a multi-byte value from a byte buffer with `memcpy` into a variable, or build it from its
  bytes with shifts, which also fixes the byte order:

  ```c
  uint32_t v = (uint32_t)b[0] | (uint32_t)b[1] << 8 | (uint32_t)b[2] << 16 | (uint32_t)b[3] << 24;
  ```

  Never cast a `char *` buffer to `uint32_t *` and read through it. The address may be
  misaligned, which faults on some processors, and the read breaks the strict aliasing rule.
- Compare floating-point results against a tolerance that fits their scale, not with `==`. Don't
  build with `-ffast-math`, which lets the compiler assume that no value is a NaN or infinite:
  under it, GCC 13 compiles `isnan(x)` to `0`.
- C23 requires two's complement, but signed overflow is still undefined. Code that needs wrapping
  arithmetic uses unsigned types.

## Errors

- Follow the **Errors** convention. Return a status, and pass results out through pointer
  parameters: `int config_parse(const char *text, size_t len, struct config *out)`. Don't return
  a special value that a valid result could also take: `atoi` returns 0 for both `"0"` and
  `"abc"`.
- Check the result of every call that can fail, including the ones that rarely do:
  - `fclose` and `fflush`, which report errors in writing buffered data, such as a full disk;
  - `fwrite` and `write`, which may write less than you asked for;
  - `read`, which may return fewer bytes than you asked for, and fails with `EINTR` when a signal
    interrupts it;
  - `snprintf`, which reports both errors and truncation.
- Mark your own functions whose results must be checked, with `[[nodiscard]]` in C23, or with
  `__attribute__((warn_unused_result))` behind a macro before that. GCC still warns when a call to
  a `warn_unused_result` function is cast to `(void)`, but the cast silences `[[nodiscard]]`. Add
  such a cast only with a comment that says why ignoring the result is correct.
- Read `errno` only right after a call that failed and that documents setting it, and save it
  before you call anything else, a logging function included, which may change it. POSIX threads
  functions return their error number instead of setting `errno`.
- Parse numbers with `strtol`, `strtoul`, `strtoll`, and `strtod`, never with `atoi`, `atof`, or
  `sscanf`, which have undefined behavior when the number doesn't fit. Set `errno = 0` before the
  call, then check for `ERANGE`, for no digits (`end == text`), and for text after the number
  (`*end != '\0'`). `strtoul` accepts a minus sign: `strtoul("-1", &end, 10)` returns `ULONG_MAX`
  and reports no error, so reject a leading `-` yourself.
- Use `assert` only for conditions that are bugs when false. Defining `NDEBUG` removes every
  `assert`, so never put a side effect in one, and never use one to check input.
- In a library, never call `exit` or `abort` for a failure the caller could handle; return an
  error. A program calls `abort` for a broken invariant, which stops it at once and, where core
  dumps are on, leaves one to debug.
- Say in each message what failed, with the identifying context (the path, the operation) and the
  system's reason from `strerror`, and never a secret. `strerror` may reuse one buffer for every
  call, so use `strerror_r` in threaded code. glibc has two versions of `strerror_r`: defining
  `_GNU_SOURCE` selects the one that returns a `char *` instead of an `int`.

## Logging and output

- Follow the **Logging** setup. Library code never prints to stdout or stderr: it returns errors,
  and logs through the project's logging or through a callback that the caller registers.
- Only programs print, from their top-level code, and only where the **Logging** value allows it.
  Write diagnostics to stderr and results to stdout, so a pipeline receives only the results.
- Mark your own `printf`-style functions with `__attribute__((format(printf, 1, 2)))` (the format
  is argument 1, and the values start at argument 2), so the compiler checks their arguments too.
- Never log secrets, tokens, or personal data.
- Don't leave debugging `printf` calls behind.

## Files, processes, and signals

- Open binary files with `"rb"` and `"wb"`. On Windows, text mode converts line endings, and
  treats the byte 0x1A as the end of the file.
- Loop around `read` and `write` until the whole buffer is done, and retry after `EINTR`.
- To replace a file that must never be left half written, write a temporary file in the same
  folder, flush it and call `fsync`, then `rename` it over the old one, which POSIX makes atomic.
  On Windows, `rename` fails when the target exists; use `MoveFileExW` with
  `MOVEFILE_REPLACE_EXISTING`.
- Create temporary files with `mkstemp` or `tmpfile`. Never use a name from `tmpnam` or `mktemp`,
  which another process can create first.
- Open file descriptors with `O_CLOEXEC`, so they don't leak into the programs the process starts.
- Never pass a string built from outside data to `system` or `popen`, which run it through the
  shell. Start programs with `posix_spawn`, or `fork` and `execve`, and an array of arguments.
- In a process with threads, the child of `fork` may call only async-signal-safe functions (the
  ones POSIX lists as safe to call from a signal handler) until it calls `exec`.
- Install signal handlers with `sigaction`, not `signal`, whose behavior differs between systems.
  A handler may call only async-signal-safe functions, which exclude `printf` and `malloc`. Set a
  `volatile sig_atomic_t` flag in the handler, and act on it in the main loop.
- Measure elapsed time with `clock_gettime(CLOCK_MONOTONIC, …)`, not `time` or `gettimeofday`,
  which jump when the system clock is set. Use `localtime_r` and `gmtime_r`, not `localtime` and
  `gmtime`, which return a pointer to one shared buffer.
- A 32-bit `time_t` overflows on January 19, 2038. On 32-bit Linux with glibc 2.34 or later, build
  with `-D_TIME_BITS=64 -D_FILE_OFFSET_BITS=64`; glibc requires the two together. For file
  offsets, use `off_t` with `fseeko` and `ftello` (`_fseeki64` and `_ftelli64` on Windows),
  because `fseek` takes a `long`, which is 32 bits on Windows and on 32-bit systems.

## Concurrency

- Follow the **Concurrency** model. Don't add threads it doesn't include.
- A data race is undefined behavior, not merely a wrong value. Protect shared mutable state with a
  mutex, or make it `_Atomic` with `<stdatomic.h>`.
- `volatile` doesn't make an access atomic, and doesn't order it with respect to other threads.
  Use it only for memory-mapped hardware registers, for a `sig_atomic_t` flag that a signal
  handler sets, and for local variables that change between `setjmp` and `longjmp`.
- Use the default ordering for atomics, which is sequentially consistent. Choose a weaker
  `memory_order` only with a comment that says why it is strong enough.
- Hold each lock as briefly as possible, and document the order when code takes more than one.
- Wait on a condition variable in a loop that rechecks the condition, because a wait can return
  without a signal (a spurious wakeup).
- Don't call functions that keep hidden state from more than one thread. Use `strtok_r` rather
  than `strtok`, `localtime_r` rather than `localtime`, and `strerror_r` rather than `strerror`.
  Don't call `setenv` or `putenv` once other threads are running, because another thread's
  `getenv` may read the environment while it changes.
- Give every thread an owner that joins it, and shut threads down in a known order.
- Run the tests of threaded code under ThreadSanitizer, in a build of its own: GCC rejects
  `-fsanitize=thread` together with `-fsanitize=address`.

## Text for users and languages

This section covers the text a program shows people: its output, its help, and its errors as the
user sees them. With "English only" as the **Languages** value, the first two points still apply,
so the program can be translated later.

- Keep user-facing text in the **Languages** catalogs. With gettext, mark each string with
  `_("…")`, call `setlocale(LC_ALL, "")`, `bindtextdomain`, and `textdomain` at startup, and use
  `ngettext` for text that contains a count. Logs, and the error text a library returns for
  developers, stay in English and out of the catalogs.
- Never build a sentence from pieces, and never choose a word form with `n == 1`. `ngettext`
  chooses the form from each catalog's `Plural-Forms` rule, so every language gets as many forms as
  it needs. Use numbered arguments (`%1$s`, `%2$d`) in a message with more than one value, so a
  translator can reorder them. They are POSIX, not ISO C, and MSVC's `printf` lacks them.
- `setlocale(LC_ALL, "")` also changes how numbers are read and written. In a German locale,
  `strtod("3.14", &end)` stops at the `.` and returns 3, and `printf("%f", 3.14)` writes
  `3,140000`. Read and write the formats that programs exchange, such as configuration files,
  JSON, and CSV, in the `"C"` locale: switch to it with POSIX `uselocale` around the call, or
  parse with code that doesn't depend on the locale.
- `strlen` counts bytes, not characters. Keep text in UTF-8, where one character takes one to four
  bytes, and never cut a string inside a character. Width on screen is a third measure: a Chinese
  character takes two terminal columns. Measure it with POSIX `wcwidth`, or a library the
  **Dependency policy** allows.
- `wchar_t` is 16 bits (UTF-16) on Windows and 32 bits on Linux and macOS, so don't use it for
  portable text. On Windows, call the wide (`W`) system functions in the platform layer, or set the
  UTF-8 code page in the application manifest (Windows 10 version 1903 and later), so the narrow
  functions take UTF-8.
- When you insert a name or a number into a sentence in a right-to-left language, wrap it in the
  invisible isolation marks FSI and PDI (U+2068 and U+2069), so it doesn't reorder the text around
  it.
- Treat translations you write as drafts, and list their message IDs in your report for a native
  speaker to review.

## Untrusted input

Treat every byte from outside the program as possibly malformed or hostile, especially in the
**Untrusted input** modules. In C, a parser bug is often a security hole: an out-of-bounds write
can let crafted input take over the process.

- Check every length and count that the input claims: against the bytes that remain, before you
  read, and against a limit, before you allocate.
- Compare lengths, not pointers. Write `if (len > (size_t)(end - p))`, not `if (p + len > end)`.
  Forming a pointer past the end of the buffer is undefined behavior, so the compiler may rewrite
  or remove the second check.
- Never pass outside text as a format string: `printf(input)` lets a `%n` in the input write to
  memory. Write `printf("%s", input)`, and keep `-Wformat=2` and `-Werror=format-security` on.
- Bound recursion with an explicit depth limit, and bound loops that follow links inside the data
  (chains, trees, offsets), so a cycle in damaged input is an error, not a hang.
- Treat paths from input as hostile. Reject absolute paths and `..` components before you join
  them to a root directory, and open them relative to that directory with `openat` and
  `O_NOFOLLOW`, or with `openat2` and `RESOLVE_BENEATH` on Linux 5.6 and later.
- Make limits configuration with named defaults, not constants buried in the code, and test that
  exceeding each one returns its documented error.
- Fuzz every parser: run it on generated input with libFuzzer (`-fsanitize=fuzzer` in Clang) or
  AFL++, under AddressSanitizer and UndefinedBehaviorSanitizer. Keep the corpus (the saved inputs
  the fuzzer builds on) where the **Test layout** says, and turn every crash into a regression
  test.
- Get tokens and keys from the system's secure random source: `getrandom` (Linux 3.17 and glibc
  2.25), `arc4random_buf` (the BSDs, macOS, and glibc 2.36), or `BCryptGenRandom` (Windows).
  Never use `rand`.
- Compare secrets in constant time, with a loop that combines the differences of every byte.
  Don't use `memcmp`, which may return at the first difference, so that its timing reveals where
  the difference is.

## Platforms and portability

- Keep the code for each operating system in the platform layer that the **Platforms** value
  names, behind one interface. With `#ifdef _WIN32` scattered through the code, each build
  compiles and tests only part of it.
- Never write a struct to a file or a socket with `fwrite` or `send`. Its padding, field sizes,
  and byte order differ between compilers and processors. Write each field, in the byte order the
  format defines.
- Don't depend on the processor's byte order. Build values from bytes with shifts, as "Undefined
  behavior and arithmetic" shows, which gives the same result on every processor.

### Freestanding and embedded code

When the **Platforms** value says the code is freestanding:

- Use only the headers that the standard guarantees there, such as `<stddef.h>`, `<stdint.h>`,
  `<stdbool.h>`, and `<limits.h>`, and what the platform's own library provides.
- Where the **Platforms** value forbids allocation after startup, allocate from static pools
  during initialization, and make running out a reported error.
- Bound stack use: no recursion, no VLAs, and no large local arrays. GCC's `-fstack-usage` writes
  each function's stack use to a `.su` file, and `-Wstack-usage=<bytes>` warns past a limit.
- Reach memory-mapped registers through `volatile` pointers, with the widths the hardware manual
  gives.
- Keep interrupt handlers short: copy the data into a buffer and set a flag. Share data with the
  main code only through `volatile` or atomic variables, and turn interrupts off around any update
  that takes more than one instruction.

## Headers and public APIs

- Make every header self-contained: it includes what it uses, compiles on its own, and has an
  include guard, or `#pragma once`, which GCC, Clang, and MSVC support. Include each module's own
  header first in its `.c` file, which proves that the header compiles on its own.
- Include each header you use directly, rather than relying on another header that happens to
  include it.
- Never define a variable in a header. GCC 10 and Clang 11 made `-fno-common` the default, so
  `int counter;` in a header that two files include fails to link, with "multiple definition".
  Declare it `extern` in the header, and define it in one `.c` file.
- Wrap the declarations of every header that C++ may include in `extern "C" {` and `}`, each
  inside `#ifdef __cplusplus`.
- Keep every API small. Build shared libraries with `-fvisibility=hidden`, and mark each public
  function with an export macro that expands to `__attribute__((visibility("default")))`, or to
  `__declspec(dllexport)` and `__declspec(dllimport)` on Windows.
- Pair every constructor with a destructor (`foo_new` and `foo_free`), and make the destructor
  accept `NULL`, as `free` does. Callers free what a library returns with that library's function,
  never with `free`, because on Windows a DLL may use a different C runtime, with its own heap,
  from the program that calls it.
- Give the library a version: macros such as `FOO_VERSION_MAJOR` for the version a caller compiled
  against, and a `foo_version()` function for the version loaded at run time.
- In the **Public API**, each of these breaks programs built against the old version, often with
  no error until they run:
  - removing or renaming a function, or changing its parameters or its return type;
  - changing a public struct's size, field order, or field types, including by adding a field;
  - changing the value of an enum constant or a macro, or the body of an inline function, because
    they are compiled into the callers;
  - changing what a function does with ownership, `NULL`, or errors.

  Ask before you make one of these changes. Raise the soname's major version, run the ABI check
  that the **Public API** names, and mark the change as `commits.md` requires.

## Documentation

Three kinds of docs describe a component, and each has its own reader:

- The comment on each declaration in a public header, which callers read in the header itself, in
  their editor, or in a reference that a tool such as Doxygen builds.
- Man pages, for the commands and functions a project installs, if it ships them.
- A published library's `README.md`, which is often the first thing a new user reads.

Keep all three true. A change to behavior, a signature, an error, or a limit updates every one of
them that describes it, in the same change.

### Header comments

- Document each public function where it is declared, in the header, not where it is defined,
  because callers read the header. Start with a one-sentence summary, then give:
  - each parameter, and whether it may be `NULL`;
  - who owns each pointer passed in and returned, and how long it stays valid;
  - the return value, and each error;
  - whether several threads may call it at once.
- Use the comment style the project already uses, for example Doxygen's `/** … */` with `@param`
  and `@return`. Where the project builds its docs with Doxygen, set `WARN_AS_ERROR = YES`, so a
  missing parameter or a broken reference fails the build.
- State only what the code does. A claim about cost, thread safety, or a limit must match the
  code, so check it there or in a test before you write it. Describe planned behavior as planned,
  never in the present tense.
- Write code comments that explain why, not what, and keep them true when the code changes.
  Delete commented-out code and `#if 0` blocks instead of leaving them.

### Library READMEs

Give each of the **Published libraries** a `README.md` of its own, in this shape:

1. `# <library-name>`, then one short paragraph on what the library is and does.
2. How it fits: the project it belongs to, with a link to the project.
3. `## Status`: the version, and how stable the API and the ABI are. Then, kept apart, what is
   built today, what is left out by design, and what is planned.
4. `## Building`: the compilers, the C standard, and the platforms it supports, and the commands
   that build, test, and install it.
5. `## Usage`: how a program finds it (`pkg-config --cflags --libs foo`, or the build system's
   package lookup), then a complete example, then what a user must know about ownership,
   threads, and errors.
6. `## Documentation`: links to the API reference, the man pages, and the library's write-up in
   the **Design docs**.
7. `## License`: the license, with a link to the license file.

- Keep every README example in a file that the build compiles, such as one in `examples/`, and
  copy it from there, so you know it works.
- Use absolute URLs for links that leave the library's folder; sites that republish the README
  resolve relative links differently, or not at all.
- Install a pkg-config file (`foo.pc`) whose `Cflags` and `Libs` match the installed headers and
  library, and check it with `pkg-config --cflags --libs foo` after a test install.

## Tests

- Follow the **Test layout**. Where `testing.md` is adopted, it sets how strict and complete the
  tests must be.
- Give every behavior change a test. Start every bug fix with a test that fails before the fix.
- Name each test for the behavior it checks: `rejects_length_past_end_of_input`, not `test3`.
- Run every test under the **Sanitizer builds**:
  - AddressSanitizer (`-fsanitize=address`) finds out-of-bounds access, use after free, and double
    frees, and on Linux it also reports leaks when the program exits.
  - UndefinedBehaviorSanitizer (`-fsanitize=undefined`) finds signed overflow, bad shifts, and
    misaligned pointers, among others. By default it prints a report and keeps running, so the
    test still passes; add `-fno-sanitize-recover=all` so that every report fails the test.
  - ThreadSanitizer (`-fsanitize=thread`) finds data races, in a build of its own.
  - MemorySanitizer (Clang only) finds reads of memory that was never set, but every library in
    the program must be built with it. Valgrind's Memcheck finds them too, more slowly, where the
    sanitizers aren't available.
  - Build with `-g -fno-omit-frame-pointer` for sanitizer runs, so reports show full stack traces.
- Keep tests deterministic: seed every random number generator, don't depend on the clock, the
  network, or a hash table's order, and give each test its own temporary directory.
- Test the edges: empty, one, the maximum, one past the maximum, and malformed. For a parser,
  include truncated and oversized input. Test that each allocation failure is handled, with an
  allocator the test can make fail.
- Assert on error codes and returned values, not on message text, so rewording a message doesn't
  break a test.
- Run the tests with optimization on, as the code ships, and with every compiler in the
  **Toolchain**.

## Warnings, style, and the toolchain

- Set warnings and hardening flags only in the **Build flags**. A strong set of warnings for GCC
  and Clang is `-Wall -Wextra -Wpedantic -Wconversion -Wshadow -Wformat=2 -Wstrict-prototypes`,
  plus `-Wmissing-prototypes -Wwrite-strings -Wvla`. MSVC's is `/W4`.
- Use `-Werror` in development builds and in continuous integration (CI), but not in the build
  files you distribute. Each new compiler release adds warnings, so a released source package
  built with `-Werror` would stop building for its users.
- Harden release builds as the OpenSSF
  [Compiler Options Hardening Guide for C and C++](https://best.openssf.org/Compiler-Hardening-Guides/Compiler-Options-Hardening-Guide-for-C-and-C++)
  describes, where the **Build flags** adopt it. Its recommended set includes:
  - `-U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3`, which adds bounds checks to string and memory
    functions wherever the compiler knows a buffer's size. Level 3 needs GCC 12 or Clang 9, and
    `_FORTIFY_SOURCE` does nothing without optimization (`-O1` or higher). The `-U` comes first so
    that your level replaces any that the compiler already sets: Ubuntu 24.04's GCC sets level 3
    on its own.
  - `-fstack-protector-strong` and `-fstack-clash-protection`, against stack buffer overflows and
    stack allocations large enough to skip over the guard page at the stack's end.
  - `-fstrict-flex-arrays=3` (GCC 13, Clang 16), so that only `[]` counts as a flexible array
    member, and arrays declared with a size get bounds checks.
  - `-Wl,-z,relro`, `-Wl,-z,now`, and `-Wl,-z,noexecstack` for the linker, and `-fPIE -pie` for
    executables.
- Run a static analyzer where the **Build flags** include one: GCC's `-fanalyzer` (GCC 10 and
  later), the Clang Static Analyzer, clang-tidy, or cppcheck. Treat its findings as you treat
  warnings.
- When a warning is wrong in one place, silence it around that one line, and say why in a comment
  above it: `#pragma GCC diagnostic push`, then `#pragma GCC diagnostic ignored "-Wcast-qual"`,
  the line, and `#pragma GCC diagnostic pop`.
- Follow the **Coding standard** where it is stricter than this rule, and record each deviation
  where it says.
- Format with the project's formatter, for example clang-format with the repository's
  `.clang-format`, rather than by hand.
- Brace the body of every `if`, `else`, `for`, and `while`, even when it is one line. Apple's 2014
  "goto fail" bug was a duplicated, unbraced `goto fail;` that skipped the check of a server's
  signature in its Transport Layer Security code. `-Wmisleading-indentation`, in `-Wall`, reports
  that pattern.
- Name functions and variables in `snake_case`, and macros and enum constants in
  `UPPER_SNAKE_CASE`, and start every exported name with the project's prefix.
- Export a compilation database (`compile_commands.json`), so editors and clang-tidy see the real
  flags. CMake writes one when `CMAKE_EXPORT_COMPILE_COMMANDS` is `ON`, Meson writes one by
  default, and Bear records one from a Make build.
- Keep the **Toolchain**. Don't change the C standard, the oldest supported compilers, or the
  build system as a side effect of another task; each is a change of its own.

## Builds and dependencies

- Follow the **Dependency policy**. Never add a library without asking. When you propose one, say
  what it does that the C library, the platform, or existing code can't, and give its license, how
  well it is maintained, its record of security fixes, and what it brings in with it.
- Find installed libraries through pkg-config or the build system's lookup (CMake's
  `find_package`, Meson's `dependency()`), never through hard-coded paths.
- Keep copied third-party code in a folder of its own, with a note of its upstream URL, version,
  and license. Don't edit it in place: keep local changes as patch files, so an update can apply
  them again.
- Build outside the source tree (`cmake -B build`, `meson setup build`), and never commit build
  output.
- In hand-written Makefiles, generate header dependencies with `-MMD -MP`, so a change to a header
  rebuilds every file that includes it. CMake and Meson do this on their own.
- Keep builds reproducible: don't use `__DATE__` or `__TIME__` (`-Wdate-time` reports them), and
  keep the build machine's paths out of the output with `-ffile-prefix-map`.

## Before finishing

1. Run every **Check commands** command and read its output. Fix every warning, not only the
   errors.
2. Run the tests in each of the **Sanitizer builds**, and fix every report.
3. Build and test with optimization on, with every compiler in the **Toolchain** and on every
   platform in the **Platforms** that you can reach, and say which you couldn't.
4. If you changed code in the **Untrusted input** modules, run their fuzz targets for a few
   minutes, for example with libFuzzer's `-max_total_time=300`, and add each crash they find as a
   test.
5. If you changed a **Public API** header or library, run its ABI check, and explain every change
   it reports.
6. If you changed public headers, header comments, man pages, or a README, build the docs and the
   examples, and reread the changed prose against the code.
7. Review your diff as a reviewer would. Look for unchecked results from `malloc`, `realloc`,
   `fclose`, `read`, `write`, and `snprintf`; an error path that skips a `free` or a `close`;
   `p = realloc(p, …)`; `n * size` without an overflow check; `gets`, `strcpy`, `strcat`,
   `sprintf`, `strncpy`, `atoi`, and `system`; `printf` with a format that isn't a literal;
   `sizeof` on a pointer; casts that drop `const`; an `assert` with a side effect; a new `#pragma`
   or `-Wno-` flag; and missing docs or tests. Then report what you ran, what you didn't, and what
   remains.
