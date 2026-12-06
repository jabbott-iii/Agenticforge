---
paths:
  - "**/*.cpp"
  - "**/*.cc"
  - "**/*.cxx"
  - "**/*.c++"
  - "**/*.hpp"
  - "**/*.hh"
  - "**/*.hxx"
  - "**/*.h++"
  - "**/*.h"
  - "**/*.ipp"
  - "**/*.tpp"
  - "**/*.inl"
  - "**/*.cppm"
  - "**/*.ixx"
  - "**/*.hpp.in"
  - "**/*.h.in"
  - "**/CMakeLists.txt"
  - "**/*.cmake"
  - "CMakePresets.json"
  - "**/meson.build"
  - "meson.options"
  - "meson_options.txt"
  - "**/BUILD.bazel"
  - "MODULE.bazel"
  - "**/Makefile"
  - "**/*.mk"
  - "vcpkg.json"
  - "vcpkg-configuration.json"
  - "conanfile.txt"
  - "conanfile.py"
  - "**/*.pc.in"
  - ".clang-format"
  - ".clang-tidy"
---

# C++ standards

These rules cover the C++ in this repository: libraries, programs, headers, modules, tests,
benchmarks, fuzz targets, and the build files around them. They describe how a senior engineer
writes C++. Doc comments, error messages, and other text follow `writing.md` in this folder. C
source files, and headers that C code also includes, follow `c.md` where it is adopted. If the
repository's `.h` files are all C, remove `**/*.h` from the `paths` above.

C++ gives you the tools to make most memory errors impossible: destructors that release resources
on every path, containers that know their size, and types that the compiler checks. It also keeps
all of C's undefined behavior, and adds its own, such as a reference or a view that outlives the
object it refers to. Much of this rule is about writing code in which the tools do that work, and
catching the rest with warnings, sanitizers, the standard library's checked modes, and fuzzing.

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
- **Toolchain:** [FILL IN: the C++ standard, the compilers and the oldest version of each that the
  project supports, the standard libraries, and the build system, and where each is pinned, for
  example C++20 with GCC 12 or later and Clang 17 or later on libstdc++, and MSVC 19.38 (Visual
  Studio 2022 17.8) or later, built with CMake 3.28 through `CMakePresets.json`]
- **Platforms:** [FILL IN: the operating systems and processors the code runs on, whether it is
  hosted (with the whole standard library) or freestanding (on bare metal or in a kernel), any
  limits on memory or allocation, and where platform-specific code lives, for example Linux,
  macOS, and Windows on x86-64 and arm64, with Windows code in `src/platform/win32.cpp`; or
  "freestanding Cortex-M7, no heap after startup"]
- **Language subset:** [FILL IN: the language features the project turns off or bans, and the
  flags that do it, for example "no exceptions (`-fno-exceptions`) and no run-time type
  information (`-fno-rtti`)", "no coroutines outside `src/net/`", or "none"]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  `cmake --preset dev && cmake --build --preset dev && ctest --preset dev`]
- **Build flags:** [FILL IN: the warning, hardening, and static-analysis settings, the standard
  library's checked mode, and where each is set, for example the flags in `cmake/flags.cmake`,
  `-D_GLIBCXX_ASSERTIONS` in every build, and the clang-tidy checks in `.clang-tidy`]
- **Sanitizer builds:** [FILL IN: the commands that build and run the tests under the sanitizers,
  for example `cmake --preset asan` for AddressSanitizer and UndefinedBehaviorSanitizer, and
  `cmake --preset tsan` for ThreadSanitizer, or "none"]
- **Coding standard:** [FILL IN: an outside coding standard the code must meet, and where its
  deviations are recorded, for example the C++ Core Guidelines, MISRA C++:2023 with deviations in
  `docs/misra-deviations.md`, or the SEI CERT C++ Coding Standard, or "none"]
- **Dependency policy:** [FILL IN: "none" if no third-party libraries are allowed, or how a library
  gets approved, how it is brought in (vcpkg in manifest mode, Conan, system packages found through
  CMake's `find_package` or pkg-config, or a copy in `third_party/`), and where approved ones are
  listed]
- **Memory ownership:** [FILL IN: how objects own memory and other resources, for example "owners
  hold values or `std::unique_ptr`, `std::shared_ptr` only in the session cache, raw pointers and
  references never own, and per-frame memory comes from the `std::pmr` arena in
  `src/frame.cpp`"]
- **Errors:** [FILL IN: how functions report failure, for example exceptions derived from
  `foo::error` for failures callers handle far away, and `std::expected<T, foo::error>` for
  failures they handle at once; or `std::error_code` throughout]
- **Logging:** [FILL IN: how code reports diagnostics, for example the `FOO_LOG_*` macros in
  `src/log.hpp`, and which components may write to stdout or stderr]
- **Concurrency:** [FILL IN: the threading and async model, for example `std::jthread` workers with
  one mutex for each shared object, the thread pool in `src/pool.cpp`, or Asio with coroutines, or
  "none"]
- **Languages:** [FILL IN: the languages users see the program's text in, which are right to
  left, where that text lives, for example gettext catalogs in `po/<tag>.po` or Qt `.ts` files in
  `i18n/`, and who reviews translations, or "English only"]
- **Untrusted input:** [FILL IN: the modules that read data from outside the program (files, the
  network, command-line arguments, environment variables, users), and where their limits are
  defined, or "none"]
- **Public API:** [FILL IN: the headers or modules that other code uses, the shared libraries
  that other programs link to, and how the application binary interface (ABI) is versioned and
  checked, for example the headers in `include/foo/`, the soname `libfoo.so.3` (the library name
  and version that linked programs record), and `abidiff` against the last release; or
  "header-only"; or "none"]
- **Published libraries:** [FILL IN: the libraries released for others to build against, each of
  which needs a README, a CMake package configuration, and install rules, or "none"]
- **Design docs:** [FILL IN: where each component's design is written up, for example
  `docs/components/<name>.md`, or "none"]
- **Test layout:** [FILL IN: the test framework, folders, and naming, and where benchmarks and
  fuzz targets live, for example GoogleTest tests in `tests/<module>_test.cpp` run by CTest,
  benchmarks in `bench/`, and libFuzzer targets in `fuzz/`]

## Decisions that are the user's

Stop and ask the user before you:

- add a dependency, including a header-only or copied library, a code generator, or a build tool;
- change a public header or module, the ABI, the soname, a file format, or a network protocol;
- change the **Toolchain**: the C++ standard, the oldest supported compilers, a standard library,
  or the build system;
- turn exceptions or run-time type information on or off, or use a feature that the **Language
  subset** bans;
- move a component from headers to C++20 modules;
- support a new platform, or use a compiler extension or inline assembly outside the platform
  layer;
- add threads, coroutines, signal handlers, global mutable state, or a custom allocator;
- load code at run time with `dlopen` or `LoadLibrary`, or start other programs;
- or weaken the **Build flags**, the **Sanitizer builds**, a test, or a check.

## Making a change

- **Read first.** Read the code around a change, the header that declares each function you call,
  and the tests that cover it. A declaration's comment is often the only place that says who owns
  what it returns, how long a returned reference stays valid, and what it throws. Before you
  change a virtual function or an overload, read the whole class hierarchy or overload set. Check
  the **Components** to find where new code belongs.
- **Check each step.** Build after each step with the **Build flags**, and run the tests of the
  component you changed in one of the **Sanitizer builds**, for example with
  `ctest --preset asan -R parse`; that is much faster than the full check. The compiler checks a
  template's body fully only when something uses it with real types, so write a test that does,
  with each kind of type the template accepts.
- **Fix the cause, not the symptom.** For a bug, first write a test that fails, then fix the bug
  and show the test passing. When a sanitizer reports a use after free, follow its stack traces to
  where the memory was freed; the cause is often an iterator, a reference, or a `std::string_view`
  that outlived what it pointed into. Don't add a null check for a pointer that should never be
  null, or copy a value only to hide a lifetime bug.
- **Don't silence the compiler.** Never add a cast, `mutable`, a `std::shared_ptr` or a copy in
  place of an ownership decision, a `// NOLINT`, a `#pragma GCC diagnostic`, or a `-Wno-…` flag
  only to make a warning go away. A C-style cast can quietly become a `const_cast` or a
  `reinterpret_cast`, which turns a compile error into a crash later. Work out what the warning is
  saying, then fix the types or the design.
- **Passing tests aren't proof.** Code with undefined behavior can pass every test at `-O0` and
  fail at `-O2`, or with the next compiler release. Test at the optimization level that ships, with
  every compiler and standard library in the **Toolchain**.

## Know which C++ you are writing

- Write for the C++ standard in the **Toolchain**, and use only what it and every listed compiler
  and standard library support. The main additions of each standard are:
  - C++11: move semantics, `auto`, range-based `for`, lambdas, `constexpr`, `nullptr`,
    `enum class`, `override` and `final`, `= default` and `= delete`, variadic templates,
    `std::unique_ptr` and `std::shared_ptr`, a memory model for threads, and `<thread>`,
    `<mutex>`, `<atomic>`, and `<chrono>`.
  - C++14: generic lambdas, deduced return types, loops and branches in `constexpr` functions,
    `std::make_unique`, and binary literals and digit separators (`0b1010`, `1'000'000`).
  - C++17: structured bindings, `if constexpr`, `if` and `switch` with initializers, fold
    expressions, inline variables, guaranteed copy elision for returned temporaries,
    `[[nodiscard]]`, `[[maybe_unused]]`, `[[fallthrough]]`, `std::optional`, `std::variant`,
    `std::string_view`, `std::filesystem`, `std::from_chars` and `std::to_chars`, and
    polymorphic memory resources (`std::pmr`).
  - C++20: concepts and `requires`, ranges, coroutines (the language support only), modules, the
    three-way comparison operator `<=>`, designated initializers, `consteval` and `constinit`,
    `std::span`, `std::format`, `std::jthread` and `std::stop_token`, `<bit>` with
    `std::bit_cast`, `std::source_location`, calendars and time zones in `<chrono>`, `char8_t`,
    `std::erase_if`, and `contains` on associative containers. C++20 also requires two's
    complement integers.
  - C++23: `std::expected`, `std::print` and `std::println`, `std::generator`, `std::mdspan`,
    `std::flat_map`, `std::move_only_function`, deducing `this`, `if consteval`,
    `std::unreachable`, `std::to_underlying`, `std::byteswap`, `std::ranges::to`, `import std;`,
    and longer lifetimes for temporaries in a range-based `for` statement.
  - C++26, which the standards committee finished in March 2026: static reflection, contracts
    (`pre`, `post`, and `contract_assert`), `std::execution` for asynchronous work, a hardened
    standard library, `#embed`, `std::inplace_vector`, `= delete("reason")`, and "erroneous
    behavior", a defined but still wrong result, in place of undefined behavior for reads of
    uninitialized local variables. Compilers are still adding it, so check each feature before
    you use it.
- Check library features separately from language features. The standard library decides which
  library features exist: Clang with GCC's libstdc++ has libstdc++'s features, not those of LLVM's
  libc++. GCC 13 has `std::format` and `std::expected`, for example, but not `std::print`, which
  arrived in GCC 14. Check each feature in cppreference's compiler support tables, or in each
  library's status page, for every compiler and library in the **Toolchain**.
- Test for a library feature with its feature-test macro (a macro that the standard library
  defines when it has the feature) from `<version>` (C++20), such as
  `#if defined(__cpp_lib_expected)`, rather than with the standard's version number. Under
  `-std=c++23`, GCC 13 defines `__cpp_lib_expected` and doesn't define `__cpp_lib_print`.
- Always set the C++ standard, with `-std=` or the build system's setting. Without it, the
  compiler's default decides the language, and that default moves: GCC 11 through 15 default to
  `gnu++17`, GCC 16 to `gnu++20`, Clang 16 and later to `gnu++17`, and MSVC to C++14. In CMake, set
  `CMAKE_CXX_STANDARD`, set `CMAKE_CXX_STANDARD_REQUIRED` to `ON`, and set `CMAKE_CXX_EXTENSIONS`
  to `OFF`; without that last setting, CMake passes `-std=gnu++20` rather than `-std=c++20`.
- Turn off GNU extensions (`-std=c++20`, not `-std=gnu++20`) and turn on `-Wpedantic`, so code
  that compiles only with GCC fails at once. Even under `-std=c++20 -Wall -Wextra`, GCC 13 accepts
  a variable-length array such as `int buf[n];` with no warning; `-Wpedantic` reports it, because
  ISO C++ has no such arrays.
- `__cplusplus` is `201103L` for C++11, `201402L` for C++14, `201703L` for C++17, `202002L` for
  C++20, and `202302L` for C++23. GCC 13's `-std=c++23` reports `202100L`, so
  `#if __cplusplus >= 202302L` is false there even though most C++23 features work. MSVC reports
  `199711L` unless you pass `/Zc:__cplusplus`; its `_MSVC_LANG` macro holds the real value.
- Follow the **Language subset**. Under `-fno-exceptions`, `throw`, `try`, and `catch` don't
  compile, and nothing can catch what the standard library throws: with GCC 13, `at` with a bad
  index still throws, and the program ends through `std::terminate`. Under `-fno-rtti`,
  `dynamic_cast` and `typeid` on polymorphic types don't compile.

## Design with types

- Prefer value types: classes that copy and compare like an `int`, and own what they hold. Values
  have no lifetime questions, because nothing else points into them.
- Follow the rule of zero: build classes from members that manage their own resources
  (`std::string`, `std::vector`, `std::unique_ptr`), and declare none of the five special
  members (the destructor, and the copy and move constructors and assignment operators). A class
  that manages a resource directly declares or deletes all five (the rule of five). Declaring only
  a destructor removes the implicit move operations, so the class then copies wherever it used to
  move, with no error.
- Mark move constructors, move assignment operators, and `swap` functions `noexcept`. When
  `std::vector` grows, it copies elements that can be copied unless their move constructor is
  `noexcept`: with GCC 13, growing a vector of four elements whose move constructor isn't
  `noexcept` makes four copies, and with `noexcept` it makes none.
- Mark every constructor that can be called with one argument, other than the copy and move
  constructors, `explicit`, and every conversion operator too, so a value doesn't turn into
  another type without a visible conversion.
- Keep the fields of any class that has invariants `private`, so callers can't put it in a bad
  state. Use a `struct` with public fields only when every combination of their values is valid.
- Use an `enum class` for a closed set of cases, and `switch` on it with no `default`. `-Wswitch`,
  in `-Wall`, then reports every `switch` that misses a newly added case. An enum variable can
  still hold a value that no enumerator names, so handle that case after the `switch`, for example
  by returning an error.
- Give quantities their own types: `std::chrono::milliseconds timeout`, not `int timeout_ms`.
  Replace `bool` parameters with an enum: `open(path, mode::read_only)` says what
  `open(path, true)` hides.
- Use `std::optional<T>` for a value that may be absent, and `std::variant` for one of a closed set
  of types, with `std::visit` to handle each. Check an `optional` before you use `*` or `->`,
  which don't check; `value()` throws when it is empty.
- Make everything `const` that doesn't change: member functions, reference parameters, and local
  variables. Use `constexpr` for constants known at compile time, and `constinit` (C++20) for a
  global that must be initialized before the program starts.
- Choose how to pass each parameter by what it costs to copy:
  - Pass small types that are cheap to copy (an `int`, a `std::string_view`, a `std::span`) by
    value.
  - Pass a read-only argument that is expensive to copy by `const T&`, or take a read-only string
    or sequence as `std::string_view` or `std::span<const T>`, which accept many kinds of
    argument.
  - Take a value the function keeps (a "sink" argument) by value, and `std::move` it into place.
- Return results by value. C++17 guarantees that a returned temporary isn't copied, and compilers
  usually avoid the copy for a named local variable too. Never write `return std::move(local);`,
  which prevents that: GCC reports it with `-Wpessimizing-move`, in `-Wall`.
- Initialize every variable where you declare it, and give every member a default value where it
  is declared (`int count = 0;`), so a constructor that forgets one doesn't leave it unset.
- Braces reject narrowing conversions at compile time (`int n{2.5};` is an error), but they also
  prefer a constructor that takes a `std::initializer_list`: `std::vector<int> v{10, 1}` holds two
  elements, while `std::vector<int> v(10, 1)` holds ten ones.
- Cast with `static_cast`. Never use a C-style cast, which `-Wold-style-cast` reports. Use
  `reinterpret_cast` only in the platform layer, and `std::bit_cast` (C++20) to read an object's
  bytes as another type. Use `const_cast` only to pass a pointer to a C function that doesn't write
  through it, with a comment that says so. A chain of `dynamic_cast` calls usually means a missing
  virtual function or a `std::variant`.
- Use `auto` where the type is clear from the right-hand side, or can't be written, as for a
  lambda. Spell out the type where it carries meaning. Don't use `std::vector<bool>`: it packs its
  values into bits, its `operator[]` returns a proxy object rather than a `bool&`, and `auto` then
  holds that proxy, not a `bool`.
- Put all code in the project's namespace. Never write `using namespace` in a header, where it
  reaches every file that includes it. In a `.cpp` file, put helpers that no other file uses in an
  unnamed namespace. Never add declarations to namespace `std`, which is undefined behavior; only
  the specializations the standard allows, such as `std::hash` and `std::formatter` for your own
  types, may go there.
- Overload an operator only for its usual meaning. Default comparisons where member-by-member
  comparison is correct: `auto operator<=>(const version&) const = default;` (C++20).
- Prefer composition to inheritance, and use public inheritance only where the derived class can
  stand in for the base everywhere. For a class with virtual functions:
  - Give the base class a public virtual destructor, or a protected non-virtual one. Deleting a
    derived object through a base pointer without a virtual destructor is undefined behavior. GCC
    reports such a `delete` with `-Wdelete-non-virtual-dtor`, in `-Wall`, and reports the class
    itself with `-Wnon-virtual-dtor`, which neither `-Wall` nor `-Wextra` turns on.
  - Mark every overriding function `override`, or `final`, and don't repeat `virtual` on it.
    `-Wsuggest-override` (GCC) and `-Winconsistent-missing-override` (Clang) report the ones you
    miss.
  - Don't call virtual functions from a constructor or destructor: the call goes to the class
    being built or destroyed, not to the derived class, and calling a pure virtual function there
    is undefined behavior.
  - Delete the copy operations of a polymorphic base, or make them protected. Copying a derived
    object into a base object by value keeps only the base part (slicing).
- Constrain every template parameter, with a concept (C++20, a named set of requirements on a
  type) such as `std::integral` or `std::ranges::range`, or with a `static_assert` before C++20.
  Errors then name the broken requirement, not a line deep inside the template. Write a template
  only when it serves more than one type; with one type, write a function.
- Name every capture in a lambda that outlives the current scope: one you store, hand to another
  thread, or register as a callback. `[&]` there captures references to local variables that are
  gone when it runs. In a member function, `[=]` captures `this`, not copies of the members.
  Default captures are fine in a lambda that runs before the function returns, as one passed to
  `std::sort` does.
- Prefer `constexpr` variables, `inline` functions, and templates to macros, because the compiler
  checks their types and they obey scopes. Where a macro is needed, name it in `UPPER_SNAKE_CASE`
  with the project's prefix, and put parentheses around each use of a parameter and around the
  whole expansion.
- Keep functions short enough that none needs comments to separate its parts, and organize files
  by what they do (`parse.cpp`, `cache.cpp`), not by kind (`utils.cpp`).

## Ownership and lifetimes

C++ releases resources through RAII (resource acquisition is initialization): a constructor
acquires a resource and the destructor releases it, so the release runs on every path out of a
scope, early returns and exceptions included. This is how C++ code avoids the cleanup labels that
C needs:

```cpp
struct file_closer {
    void operator()(std::FILE* f) const noexcept { std::fclose(f); }
};
using file_ptr = std::unique_ptr<std::FILE, file_closer>;

std::expected<table, load_error> table_load(const std::string& path)
{
    file_ptr f{std::fopen(path.c_str(), "rb")};
    if (!f) {
        return std::unexpected{load_error::cannot_open};
    }
    std::vector<std::byte> buf(table_max_bytes);
    return table_read(f.get(), buf);  // closes the file and frees buf on every path
}
```

- Follow the **Memory ownership** conventions. Hold what you own as a value or a
  `std::unique_ptr`. Raw pointers and references never own: they borrow an object, and must not
  outlive its owner. Use `std::shared_ptr` only when several owners share an object and none of
  them is known to outlive the others.
- Create objects with `std::make_unique` and `std::make_shared`. Don't write `new` and `delete`
  outside a class whose job is to manage memory. Freeing memory from `new[]` with `delete`, not
  `delete[]`, is undefined behavior; AddressSanitizer reports it as an alloc-dealloc mismatch.
- Wrap every C resource in an RAII type where it is created: a `std::unique_ptr` with a deleter for
  a pointer, as above, or a small move-only class for a handle that isn't a pointer, such as a
  file descriptor.
- A destructor can't report failure. Where releasing a resource can fail in a way that matters,
  such as closing a file you wrote, where a full disk shows up, give the class a `close()` that
  reports the error. Call it on the success path, and let the destructor clean up only after a
  failure.
- Pass a smart pointer only to a function that takes part in ownership: `std::unique_ptr<T>` by
  value to take ownership, and `std::shared_ptr<T>` by value to share it. A function that only uses
  the object takes `T&`, or `T*` when it may be null.
- Never make two `std::shared_ptr` objects from the same raw pointer: each keeps its own count, and
  both delete the object. Inherit from `std::enable_shared_from_this` when an object needs a
  `std::shared_ptr` to itself. Break reference cycles, which never free, with `std::weak_ptr`.
- A reference, pointer, iterator, `std::string_view`, `std::span`, or reference capture keeps
  nothing alive. Each must not outlive the object it refers into:
  - Never bind a view to a temporary. With GCC 13, `std::string_view name = make_name();` compiles
    with no warning under `-Wall -Wextra`, and the view points into a string destroyed at the end
    of that line; AddressSanitizer reports a heap use after free on the next read.
  - Don't loop over part of a temporary: in `for (const auto& n : load().items())`, the object
    that `load()` returns is destroyed before the loop body runs. C++23 makes such temporaries
    last for the whole loop, but GCC 13 doesn't implement that change even under `-std=c++23`.
    Store the object in a variable first. GCC reports the pattern with `-Wdangling-reference`,
    which `-Wextra` turns on.
  - Know when a container invalidates what points into it. Growing a `std::vector` (with
    `push_back`, `insert`, or `resize`) can move every element, invalidating all iterators,
    pointers, and references to them. `erase` invalidates everything from the erased element to
    the end. Rehashing an unordered container invalidates its iterators, but not references to its
    elements.
  - Never add to or erase from a container while a range-based `for` loops over it. Use
    `std::erase_if` (C++20), or the iterator that `erase` returns.
  - A `std::string_view` may not end in a zero byte. Don't pass its `data()` to a function that
    expects a C string; make a `std::string` first.
- Don't read a moved-from object. `std::move` moves nothing: it is a cast that lets a move happen.
  The standard library leaves a moved-from object valid but with no particular value, so you may
  assign to it or destroy it, and nothing else. Moving from a `const` object copies it, silently.
  clang-tidy's `bugprone-use-after-move` check reports reads after a move.
- Use `std::vector`, `std::array`, and `std::string` rather than owning arrays, and `std::span`
  (C++20) rather than a pointer and a length.
- Don't put a buffer whose size comes from input on the stack, with `alloca` or a variable-length
  array. A stack overflow can't be detected or recovered from.
- For many small objects that are freed together, such as everything one request allocates, use an
  arena (one large block that objects are carved from in order, and that is freed all at once),
  where the **Memory ownership** conventions include one. `std::pmr::monotonic_buffer_resource`
  (C++17) is one, and `std::pmr::vector` and the other `std::pmr` containers allocate from it.
- Avoid global objects with constructors. Their order of initialization across files is
  unspecified, so a global that uses a global from another file may run before that one exists.
  Use `constexpr` or `constinit` for globals, or a function-local `static`, which C++11 initializes
  on first use, safely even when several threads reach it at once.

## Undefined behavior and arithmetic

The C++ standard sets no requirements at all for code with undefined behavior. Compilers assume
that such code never runs, and optimize on that assumption. For example, GCC 13 at `-O2` compiles
`return x + 1 < x;`, a check for signed overflow, to `return false;`, because signed overflow
can't happen in a valid program.

- Know the common kinds, and keep every one out:
  - signed integer overflow, including `INT_MIN / -1`, and division or remainder by zero;
  - shifting by a negative amount or by at least the type's width (C++20 defines left shifts of
    negative values, which C leaves undefined);
  - reading or writing outside an object, through `operator[]`, an iterator past `end()`, or a
    pointer more than one element past the end;
  - using an object after its lifetime ends: freed memory, a destroyed temporary, an invalidated
    iterator, or a dangling reference or view;
  - freeing memory twice, freeing it with the wrong form of `delete`, or deleting a derived object
    through a base pointer without a virtual destructor;
  - dereferencing a null pointer, an empty `std::unique_ptr`, or an empty `std::optional`, or
    calling `front()` or `back()` on an empty container;
  - reading a variable before it is set (for local variables, C++26 makes this erroneous
    behavior, which is defined but still a bug);
  - reading or writing an object through a pointer to an unrelated type, which breaks the strict
    aliasing rule: `*reinterpret_cast<float*>(&i)` for an `int i`;
  - writing to an object defined `const`, through a `const_cast`;
  - a data race, in which two threads access the same memory, at least one of them writes, and
    nothing orders the accesses;
  - a comparison for `std::sort`, `std::set`, or `std::map` that isn't a strict weak ordering (it
    must be false for equal values and consistent across values). With GCC 13, sorting 100 equal
    values with `[](int a, int b) { return a <= b; }` reads past the end of the vector, which
    AddressSanitizer reports as a heap buffer overflow;
  - reaching the end of a non-`void` function without a `return`, which is undefined in C++ even
    when the caller ignores the result;
  - two definitions of the same inline function, class, or template that differ between files,
    which breaks the one-definition rule (ODR), often with no error from the compiler or linker;
  - converting a floating-point value to an integer type that can't hold it, as in
    `static_cast<int>(1e10)`.
- Know what integer promotion does: arithmetic on types narrower than `int` happens in `int`. So
  two `std::uint16_t` values of 65535 multiply as signed `int`s, and the product overflows.
  Convert to the wide unsigned type first: `std::uint32_t{a} * b`.
- Unsigned arithmetic wraps around (modulo 2^N for an N-bit type), which is defined, but rarely
  what a size calculation intends. A comparison between a signed and an unsigned value converts
  the signed one, so `-1 < 1u` is false. `-Wsign-compare`, which `-Wall` turns on for C++, reports
  these comparisons. Compare mixed-sign integers with `std::cmp_less` and its relatives (C++20),
  and use `std::ssize` (C++20) for a signed size.
- Check for overflow before the operation, not after it: for unsigned values,
  `if (a > std::numeric_limits<T>::max() - b)`, or GCC's and Clang's `__builtin_add_overflow` and
  `__builtin_mul_overflow`, which return `true` when the result doesn't fit.
- Convert to a narrower type only after you check the range, for example with
  `std::in_range<std::uint16_t>(n)` (C++20). `-Wconversion` reports implicit narrowing. Unlike in
  C, in C++ it doesn't turn on `-Wsign-conversion`, so turn that on too.
- Read a multi-byte value from a byte buffer with `std::memcpy` into a variable, or build it from
  its bytes with shifts, which also fixes the byte order. For a buffer `b` of `unsigned char`:

  ```cpp
  std::uint32_t v = std::uint32_t{b[0]} | std::uint32_t{b[1]} << 8 | std::uint32_t{b[2]} << 16 |
                    std::uint32_t{b[3]} << 24;
  ```

  Never `reinterpret_cast` a byte buffer to `const std::uint32_t*` and read through it. The
  address may be misaligned, which faults on some processors, and the read breaks the strict
  aliasing rule. Where you need the processor's byte order, test `std::endian::native` (C++20),
  and swap with `std::byteswap` (C++23).
- Compare floating-point results against a tolerance that fits their scale, not with `==`. Don't
  build with `-ffast-math`, which lets the compiler assume that no value is a NaN or infinite, so
  that checks for them may be removed.

## Errors

- Follow the **Errors** convention. Report each kind of failure in its own way:
  - Check for bugs, such as a broken invariant, with `assert`, or with a contract check in C++26.
    Defining `NDEBUG` removes every `assert`, so never put a side effect in one, and never use one
    to check input.
  - Return a failure the caller expects and handles at once, such as malformed input or a missing
    key: `std::expected<T, E>` (C++23), or `std::optional<T>` when there is only one way to fail.
  - Throw a failure the caller handles far up the stack, such as an I/O error deep inside a
    parser, where the **Language subset** allows exceptions.
- Throw exceptions by value, as objects of a class derived from `std::exception`, usually through
  the project's own base class. Catch them by `const` reference: catching by value copies the
  exception and keeps only the part of it that the `catch` names. Rethrow with `throw;`, never
  `throw e;`, which does the same.
- Catch only what you can handle. Never write a `catch (...)` that carries on as if nothing
  happened.
- Never throw from a destructor. Destructors are `noexcept` unless declared otherwise, and an
  exception that leaves a `noexcept` function calls `std::terminate`, which ends the program.
- Mark a function `noexcept` only when it can't throw, and always mark move operations and `swap`.
- Give every function at least the basic guarantee: if it throws, nothing leaks and every object
  is still valid. Give the operations the **Errors** convention names the strong guarantee: if
  they throw, nothing has changed. Build the new state in a local variable, then swap it in with
  operations that can't throw. RAII gives the basic guarantee on its own.
- Never let an exception reach code that can't handle it: a C library calling back into your code,
  an `extern "C"` function, or the top of a thread's function, where an escaping exception calls
  `std::terminate`. Catch it at that boundary and convert it to an error code. To hand an error to
  another thread, use `std::future`, or `std::exception_ptr` from `std::current_exception`.
- Mark functions whose results must be checked `[[nodiscard]]`, and mark types such as a status
  type `[[nodiscard]]` too, so every function that returns one is checked. C++20 accepts a reason:
  `[[nodiscard("the handle must be closed")]]`.
- The `std::filesystem` functions throw `std::filesystem_error`, unless you call the overload that
  takes a `std::error_code&`. Use that overload where failure is expected, such as a file that may
  not exist.
- Parse numbers with `std::from_chars`, never with `atoi`, `atof`, or `sscanf`, which have
  undefined behavior when the number doesn't fit. `std::from_chars` doesn't throw, ignores the
  locale, skips no spaces, and rejects a leading `+`. Check both the error code it returns and that
  its end pointer reached the end of the text: it stops at the first character that can't be part
  of the number, so `"5x"` parses as 5. `std::stoi` also skips leading spaces and ignores text
  after the number (`std::stoi("12abc")` returns 12), and throws when there are no digits. The
  floating-point overloads of `std::from_chars` reached each standard library later than the
  integer ones, so check that the **Toolchain** has them.
- Read `errno` only right after a call that failed and that documents setting it, and save it
  before you call anything else, a logging function included, which may change it.
- In a library, never call `exit`, `std::abort`, or `std::terminate` for a failure the caller
  could handle; report an error.
- Say in each message what failed, with the identifying context (the path, the operation) and the
  system's reason, from `std::error_code::message()` or the exception, and never a secret.

## Logging and output

- Follow the **Logging** setup. Library code never writes to `std::cout`, `std::cerr`, stdout, or
  stderr: it reports errors, and logs through the project's logging or through a callback that the
  caller registers.
- Only programs print, from their top-level code, and only where the **Logging** value allows it.
  Write diagnostics to stderr and results to stdout, so a pipeline receives only the results.
- Write `'\n'`, not `std::endl`, which also flushes the stream; a flush on every line in a loop can
  take more time than the formatting.
- Format with `std::format` (C++20) or `std::print` (C++23), which check their format strings
  against their arguments at compile time. Give your own formatting functions a
  `std::format_string<Args...>` parameter, so their callers' format strings are checked too.
- Never log secrets, tokens, or personal data.
- Don't leave debugging output behind.

## Files, processes, and signals

- Hold paths in `std::filesystem::path`. On Windows, paths are UTF-16, and `path::string()`
  converts them to the active code page, which can't represent every file name. Pass the `path`
  itself to functions that open files, and convert it to text with `path::u8string()`.
- Open binary files with `std::ios::binary`, or `"rb"` and `"wb"`. On Windows, text mode converts
  line endings.
- Streams don't throw by default. Check a stream's state after each read and write, and call
  `close()` on a file you wrote and check it, because buffered data is written then, and errors
  such as a full disk show up there.
- To replace a file that must never be left half written, write a temporary file in the same
  folder, flush it to the disk (`fsync` on POSIX systems, `FlushFileBuffers` on Windows, in the
  platform layer), then rename it over the old file.
- Create temporary files with `std::tmpfile` or `mkstemp`. Never use a name from `std::tmpnam`,
  which another process can create first. `std::filesystem::temp_directory_path()` returns a
  folder, not a unique file.
- Never pass a string built from outside data to `std::system` or `popen`, which run it through the
  shell. Start programs with `posix_spawn`, or `fork` and `execve`, and an array of arguments.
- Install signal handlers with `sigaction`. A handler may call only async-signal-safe functions
  (the ones POSIX lists as safe to call from a signal handler), so it can't allocate, lock a mutex,
  or throw. Set a `volatile std::sig_atomic_t` flag, or a lock-free `std::atomic`, and act on it in
  the main loop.
- Measure elapsed time with `std::chrono::steady_clock`. `std::chrono::system_clock` jumps when the
  system clock is set. Carry durations as `std::chrono` types, not as bare integers.

## Concurrency

- Follow the **Concurrency** model. Don't add threads or coroutines it doesn't include.
- A data race is undefined behavior, not merely a wrong value. Protect shared mutable state with a
  `std::mutex`, or make it a `std::atomic`.
- Lock through `std::scoped_lock` (C++17) or `std::lock_guard`, never with bare `lock()` and
  `unlock()` calls, which leave the mutex locked when an exception or an early return skips the
  `unlock()`. `std::scoped_lock` locks several mutexes at once without deadlock.
- Keep each mutex next to the data it protects, and say which data in a comment. Where the **Build
  flags** use Clang, its `-Wthread-safety` analysis checks those claims through annotations.
- Hold each lock as briefly as possible. Never call code you don't control, such as a callback,
  while holding one; if that code takes the same lock, the thread deadlocks.
- Use `std::jthread` (C++20), which joins its thread when destroyed and passes it a
  `std::stop_token` to ask it to stop. A `std::thread` that is still joinable when destroyed calls
  `std::terminate`. Give every thread an owner that joins it, and shut threads down in a known
  order.
- Call `std::async` with `std::launch::async`; with the default policy, the task may run later, on
  the thread that asks for the result. The `std::future` that `std::async` returns waits for the
  task in its destructor, so a call that discards it waits right there until the task finishes.
- Wait on a condition variable with a predicate, `cv.wait(lock, [&] { return ready; });`, which
  rechecks the condition, because a wait can return without a notification (a spurious wakeup).
- Use the default ordering for atomics, which is sequentially consistent. Choose a weaker
  `std::memory_order` only with a comment that says why it is strong enough.
- `volatile` doesn't make an access atomic, and doesn't order it with respect to other threads.
  Use it only for memory-mapped hardware registers and for a `sig_atomic_t` flag that a signal
  handler sets.
- A `std::shared_ptr` updates its count safely from several threads, but the object it points to
  gets no protection from it.
- C++20 coroutines (functions that can suspend at a `co_await` and resume later) come with no task
  types of their own: use `std::generator` (C++23), or the task type of a library that the
  **Dependency policy** allows. When you write one, follow the C++ Core Guidelines:
  - Take coroutine parameters by value (CP.53). A reference parameter is kept as a reference, so
    it dangles when the caller's argument is destroyed while the coroutine is suspended.
  - Don't write a lambda that captures and is also a coroutine (CP.51). Its captures live in the
    lambda object, which may be destroyed while the coroutine is suspended.
  - Don't hold a lock across a `co_await` (CP.52). The coroutine may resume on another thread, and
    unlocking a `std::mutex` from a thread that doesn't own it is undefined behavior.
- Run the tests of threaded code under ThreadSanitizer, in a build of its own: GCC rejects
  `-fsanitize=thread` together with `-fsanitize=address`.

## Text for users and languages

This section covers the text a program shows people: its output, its help, and its errors as the
user sees them. With "English only" as the **Languages** value, the first two points still apply,
so the program can be translated later.

- Keep user-facing text in the **Languages** catalogs, marked the way their tool expects, such as
  `_("…")` with gettext or `tr("…")` with Qt. Logs, and the error text a library returns for
  developers, stay in English and out of the catalogs.
- Never build a sentence from pieces, and never choose a word form with `n == 1`. Let the catalog
  choose the plural form, with gettext's `ngettext` or the equivalent, so every language gets as
  many forms as it needs. Number the arguments in a message with more than one value, as
  `std::format` allows with `{0}` and `{1}`, so a translator can reorder them.
- A translated format string is known only at run time, so it goes to `std::vformat`, not
  `std::format`, which rejects a format string that isn't a constant. `std::vformat` throws
  `std::format_error` when a translation names an argument that doesn't exist, such as `{2}` in a
  message with two values, so check every catalog's format strings in a test.
- Know which functions follow which locale:
  - `std::setlocale` changes the C functions: in a German locale, `std::stod("3.14")` returns 3,
    and with GCC 13 under C++20, `std::to_string(3.14)` returns `3,140000`. C++26 redefines
    `std::to_string` in terms of `std::format`.
  - C++ streams follow their own `std::locale`, which `std::setlocale` doesn't change.
    `std::locale::global` changes it for streams created afterward; `std::cout` keeps its locale
    until you call `imbue` on it.
  - `std::to_chars` and `std::from_chars` ignore the locale, and so does `std::format`, unless a
    format uses the `L` option, as in `{:L}`.

  Read and write the formats that programs exchange, such as configuration files, JSON, and CSV,
  with `std::from_chars`, `std::to_chars`, and `std::format` without `L`.
- Keep text in UTF-8, in `std::string`. `size()` counts bytes, not characters; one character takes
  one to four bytes, so never cut a string inside a character. Width on screen is a third measure:
  a Chinese character takes two terminal columns.
- C++20 gives `u8"…"` literals the type `const char8_t[]`, so `const char* s = u8"é";` stops
  compiling when a project moves to C++20. Write UTF-8 text as ordinary literals, and compile with
  MSVC's `/utf-8` so it reads source files and writes literals as UTF-8.
- `wchar_t` is 16 bits (UTF-16) on Windows and 32 bits on Linux and macOS, so don't use
  `std::wstring` for portable text. Convert between UTF-8 and UTF-16 in the platform layer.
  `std::wstring_convert` and the `<codecvt>` conversions were deprecated in C++17, and C++26
  removes them.
- When you insert a name or a number into a sentence in a right-to-left language, wrap it in the
  invisible isolation marks FSI and PDI (U+2068 and U+2069), so it doesn't reorder the text around
  it.
- Treat translations you write as drafts, and list their message IDs in your report for a native
  speaker to review.

## Untrusted input

Treat every byte from outside the program as possibly malformed or hostile, especially in the
**Untrusted input** modules. In C++, as in C, a parser bug is often a security hole: an
out-of-bounds write can let crafted input take over the process.

- Check every length and count that the input claims: against the bytes that remain, before you
  read, and against a limit, before you allocate or `reserve`.
- Compare lengths, not pointers. Write `if (len > static_cast<std::size_t>(end - p))`, not
  `if (p + len > end)`. Forming a pointer past the end of the buffer is undefined behavior, so the
  compiler may rewrite or remove the second check.
- Check an index that comes from input against `size()` before you use it. `operator[]` on
  `std::vector`, `std::span`, and `std::string` doesn't check: with GCC 13, reading `v[3]` from a
  three-element vector returns whatever memory follows it. The checked modes in the **Build flags**
  turn that into a crash with a message, but only as a last line of defense.
- Never pass outside text as a format string, to `std::vformat` or to `printf`, where a `%n` in the
  input writes to memory.
- Bound recursion with an explicit depth limit, and bound loops that follow links inside the data
  (chains, trees, offsets), so a cycle in damaged input is an error, not a hang.
- Treat paths from input as hostile. `std::filesystem::path`'s `/` operator replaces the whole path
  when the right side is absolute, so `path("/srv/data") / "/etc/passwd"` is `/etc/passwd`, and
  `..` components climb out: `/srv/data/../../etc/passwd` normalizes to `/etc/passwd`. Reject
  absolute paths and `..` components before you join a path to a root folder. Then open it
  relative to that folder with `openat2` and `RESOLVE_BENEATH` on Linux 5.6 and later, which also
  stops symbolic links from leading out, or with `openat` and `O_NOFOLLOW`, which checks only the
  last component.
- Make limits configuration with named defaults, not constants buried in the code, and test that
  exceeding each one returns its documented error.
- Never read a whole struct out of a buffer with `std::memcpy` or `reinterpret_cast`: its padding,
  field sizes, and byte order are the compiler's, not the format's. Read each field, in the byte
  order the format defines.
- Fuzz every parser: run it on generated input with libFuzzer (`-fsanitize=fuzzer` in Clang, with a
  target function `extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t*, std::size_t)`) or
  AFL++, under AddressSanitizer and UndefinedBehaviorSanitizer. Keep the corpus (the saved inputs
  the fuzzer builds on) where the **Test layout** says, and turn every crash into a regression
  test.
- Get tokens and keys from the system's secure random source: `getrandom` on Linux,
  `arc4random_buf` on the BSDs and macOS, or `BCryptGenRandom` on Windows. Never use `std::rand` or
  the engines in `<random>`, such as `std::mt19937`, whose future output can be predicted from
  past output. `std::random_device` isn't guaranteed to be unpredictable either: where no source
  of randomness is available, the standard lets it fall back to a pseudo-random engine.
- Compare secrets in constant time, with a loop that combines the differences of every byte.
  Don't use `==` or `std::memcmp`, which may return at the first difference, so that its timing
  reveals where the difference is.

## Platforms and portability

- Keep the code for each operating system in the platform layer that the **Platforms** value
  names, behind one interface. With `#ifdef _WIN32` scattered through the code, each build compiles
  and tests only part of it.
- Never write an object to a file or a socket as raw bytes. Padding, field sizes, byte order, and
  the layout of standard library types differ between compilers, standard libraries, and
  processors.
- Don't assume the sizes of the platform you are on: `long` is 32 bits on 64-bit Windows and 64
  bits on 64-bit Linux and macOS, and `char` is signed on x86 and unsigned on Linux for Arm. Use
  `std::int64_t` and the other types from `<cstdint>`, `std::size_t` for sizes, and
  `unsigned char` or `std::byte` for raw bytes.
- Include the header that declares everything you use, rather than relying on another header
  that happens to include it. Each standard library release changes those inner includes: with GCC
  13, a file that includes only `<string>` can't use `std::uint32_t`, which earlier releases
  brought in through `<string>`.
- Build with every compiler in the **Toolchain** before you report done. Code that one accepts,
  another often rejects: a missing `typename` before a name that depends on a template parameter,
  a missing include, or a GNU extension. Build with MSVC's `/permissive-`, which turns off its
  nonstandard behaviors.

### Freestanding and embedded code

When the **Platforms** value says the code is freestanding or has limits on memory:

- Follow the **Language subset**, which often turns off exceptions and run-time type information
  to save code size and to keep timing predictable.
- Where the **Platforms** value forbids allocation after startup, allocate from fixed pools during
  initialization, and use `std::array`, `std::pmr` containers over a static buffer, or C++26's
  `std::inplace_vector`. Watch for allocations that common types hide: `std::function` with a large
  capture, a `std::string` longer than its small built-in buffer, a growing `std::vector`,
  `std::make_shared`, and a thrown exception.
- Bound stack use: no recursion, no variable-length arrays, and no large local arrays. GCC's
  `-fstack-usage` writes each function's stack use to a `.su` file, and `-Wstack-usage=<bytes>`
  warns past a limit.
- Make globals `constexpr` or `constinit`. The constructors of other globals run before `main`,
  from startup code that bare-metal projects often write themselves, and before anything can
  report an error from them.
- Avoid `<iostream>`, which adds static initialization and much code size; format into a buffer
  with `std::format_to_n` or `snprintf` instead.
- Reach memory-mapped registers through `volatile` pointers, with the widths the hardware manual
  gives. Keep interrupt handlers short: copy the data into a buffer and set a flag.

## Headers, modules, and public APIs

- Make every header self-contained: it includes what it uses, compiles on its own, and has an
  include guard, or `#pragma once`, which GCC, Clang, and MSVC support. Include each file's own
  header first in its `.cpp` file, which proves that the header compiles on its own.
- Keep headers light. Forward-declare a class when a header only names it through a pointer or a
  reference, and keep includes that only the implementation needs in the `.cpp` file. Every file
  that includes a header pays to compile what it includes.
- Define a function in a header only when it is `inline`, `constexpr`, a template, or a member
  defined inside its class, which the linker accepts from every file that includes it. Define a
  constant there as `inline constexpr` (C++17), so the program has one copy. Never put an unnamed
  namespace or a `static` definition in a header, which gives every including file its own copy.
- Keep every definition of an inline function, class, or template identical in every file. A macro
  that changes a class's members between files, such as a debug-only field behind `#ifdef`, breaks
  the one-definition rule, and the program may crash with no error at build time. With link-time
  optimization (`-flto`), GCC's `-Wodr` reports some of these mismatches.
- Use C++20 modules only where the **Toolchain** supports them in every compiler and in the build
  system. CMake supports named modules from 3.28, with the Ninja and Visual Studio generators, for
  GCC 14, Clang 16, and MSVC toolset 14.34 (Visual Studio 2022 17.4) and later; `import std;` is
  experimental in CMake 3.30. Moving a component to modules is the user's decision.
- Keep every API small. Build shared libraries with `-fvisibility=hidden` and
  `-fvisibility-inlines-hidden`, and mark each public class and function with an export macro that
  expands to `__attribute__((visibility("default")))`, or to `__declspec(dllexport)` and
  `__declspec(dllimport)` on Windows. Export every exception type, and every class used with
  `dynamic_cast` or `typeid`, that crosses the library's boundary: a hidden type may not match its
  own `catch` in another library.
- C++ has many more ways to break the ABI than C. In the **Public API**, each of these breaks
  programs built against the old version, often with no error until they run:
  - removing or renaming a function, or changing its parameters, its return type, or the class or
    namespace it belongs to;
  - changing a class's size, base classes, or members, private ones included, because callers
    compile the layout into their code;
  - adding, removing, or reordering virtual functions, which changes the class's vtable (the table
    of virtual function addresses that each of its objects points to);
  - changing anything that callers compile into their own code: an inline function, a template, a
    `constexpr` value, an enum constant, a macro, or a default argument;
  - changing what a function does with ownership, lifetimes, null pointers, or errors, including
    which exceptions it throws.
- Standard library types in a public interface tie callers to the same standard library, built
  the same way. libstdc++ and libc++ can't be mixed in one interface. libstdc++'s
  `_GLIBCXX_USE_CXX11_ABI` setting changes `std::string` and `std::list`, and its debug mode
  changes container layouts: with GCC 13, `sizeof(std::vector<int>)` is 24 bytes normally and 56
  under `-D_GLIBCXX_DEBUG`. MSVC's debug and release runtime libraries can't be mixed either.
- A library that must keep working across compilers and standard libraries offers a C interface
  (`extern "C"` functions over opaque handles), and gives C++ callers a header-only wrapper over
  it.
- Hide a public class's private members behind a pointer to an implementation class ("pimpl"):
  declare `struct impl;` in the header, define it in the `.cpp` file, and hold it in a
  `std::unique_ptr<impl>`. Members can then change without changing the class's size. Declare the
  destructor in the header and define it in the `.cpp` file, even as `= default`, because
  `std::unique_ptr` can't destroy a type the header leaves incomplete.
- Give the library a version: macros such as `FOO_VERSION_MAJOR` for the version a caller compiled
  against, and a `foo::version()` function for the version loaded at run time. Put the API in an
  inline namespace for each major version (`namespace foo::inline v3`, C++20), so a program built
  against one version fails to link against another instead of crashing.
- Ask before you make any change that breaks the ABI. Then raise the soname's major version, run
  the ABI check that the **Public API** names, and mark the change as `commits.md` requires.

## Documentation

Three kinds of docs describe a component, and each has its own reader:

- The comment on each declaration in a public header, which callers read in the header itself, in
  their editor, or in a reference that a tool such as Doxygen builds.
- Man pages, for the commands a project installs, if it ships them.
- A published library's `README.md`, which is often the first thing a new user reads.

Keep all three true. A change to behavior, a signature, an error, or a limit updates every one of
them that describes it, in the same change.

### Header comments

- Document each public class and function where it is declared, in the header. Start with a
  one-sentence summary, then give:
  - each parameter, and whether a pointer may be null;
  - who owns each object passed in and returned, and how long a returned reference, pointer, or
    view stays valid;
  - the return value, and each error, or each exception and when it is thrown, or that the
    function is `noexcept`;
  - what each template parameter must support, unless a concept already says it;
  - whether several threads may call it at once;
  - its cost, where callers need to know it, such as a lookup that is linear in the size.
- Use the comment style the project already uses, for example Doxygen's `/** … */` with `@param`,
  `@return`, and `@throws`. Where the project builds its docs with Doxygen, set
  `WARN_AS_ERROR = YES`, so a missing parameter or a broken reference fails the build.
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
4. `## Building`: the compilers, the C++ standard, the standard libraries, and the platforms it
   supports, and the commands that build, test, and install it.
5. `## Usage`: how a program finds it, then a complete example, then what a user must know about
   ownership, threads, and errors. For CMake, that is:

   ```cmake
   find_package(foo 3.1 CONFIG REQUIRED)
   target_link_libraries(app PRIVATE foo::foo)
   ```

6. `## Documentation`: links to the API reference, the man pages, and the library's write-up in
   the **Design docs**.
7. `## License`: the license, with a link to the license file.

- Keep every README example in a file that the build compiles, such as one in `examples/`, and
  copy it from there, so you know it works.
- Use absolute URLs for links that leave the library's folder; sites that republish the README
  resolve relative links differently, or not at all.
- Install a CMake package configuration (`fooConfig.cmake` and `fooConfigVersion.cmake`, written
  with `install(EXPORT …)`), and a pkg-config file (`foo.pc`) for other build systems. After a
  test install, check both with a small project outside the source tree that finds and links the
  library.

## Tests

- Follow the **Test layout**. Where `testing.md` is adopted, it sets how strict and complete the
  tests must be.
- Give every behavior change a test. Start every bug fix with a test that fails before the fix.
- Name each test for the behavior it checks: `rejects_length_past_end_of_input`, not `test3`.
- Run every test under the **Sanitizer builds**:
  - AddressSanitizer (`-fsanitize=address`) finds out-of-bounds access, use after free, double
    frees, and mismatched `new` and `delete`, and on Linux it also reports leaks when the program
    exits.
  - UndefinedBehaviorSanitizer (`-fsanitize=undefined`) finds signed overflow, bad shifts, and
    misaligned pointers, among others. By default it prints a report and keeps running, so the
    test still passes; add `-fno-sanitize-recover=all` so that every report fails the test.
  - ThreadSanitizer (`-fsanitize=thread`) finds data races, in a build of its own.
  - MemorySanitizer (Clang only) finds reads of memory that was never set, but every library in
    the program, the C++ standard library included, must be built with it. Valgrind's Memcheck
    finds them too, more slowly, where the sanitizers aren't available.
  - Build with `-g -fno-omit-frame-pointer` for sanitizer runs, so reports show full stack traces.
- Turn on the standard library's checks in test builds, as the **Build flags** say:
  - libstdc++'s `-D_GLIBCXX_ASSERTIONS` checks indexes and other preconditions without changing
    the ABI; with GCC 13, reading `v[3]` from a three-element vector then stops the program with a
    message. Keep it on in every build where the **Build flags** allow it.
  - libstdc++'s debug mode, `-D_GLIBCXX_DEBUG`, also checks iterators and comparison functions:
    with GCC 13, it reports the `<=` comparison above as not irreflexive. It changes container
    layouts, so every file and library in the program must be built with it.
  - libc++'s hardening modes (libc++ 18 and later) are set with `_LIBCPP_HARDENING_MODE`, for
    example `-D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_EXTENSIVE` in tests.
- Test templates with each kind of type they accept: move-only types, types with no default
  constructor, and types whose copy throws. Check compile-time properties with `static_assert`,
  for example `static_assert(std::is_nothrow_move_constructible_v<buffer>);`, and check that a
  constraint rejects what it should, with a `requires` expression inside a `static_assert`.
- Test exception safety: use a type that throws on its Nth copy, run the operation for each N, and
  check after each throw that nothing leaked and that the object still meets its invariants.
- Test that each allocation failure is handled, with an allocator the test can make fail.
- Keep tests deterministic: seed every random number generator, don't depend on the clock, the
  network, or the order of an unordered container, and give each test its own temporary
  directory. The standard fixes the output of engines such as `std::mt19937`, but not of
  distributions such as `std::uniform_int_distribution`, which give different values from the same
  seed in libstdc++, libc++, and MSVC's library. Where tests need the same numbers everywhere, map
  the engine's output to a range yourself.
- Assert on error codes, exception types, and returned values, not on message text, so rewording a
  message doesn't break a test.
- Run the tests with optimization on, as the code ships, and with every compiler and standard
  library in the **Toolchain**.

## Warnings, style, and the toolchain

- Set warnings and hardening flags only in the **Build flags**. A strong set of warnings for GCC
  and Clang is `-Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wformat=2`,
  plus `-Wnon-virtual-dtor -Wold-style-cast -Wcast-qual -Woverloaded-virtual -Wsuggest-override`
  and `-Wnull-dereference -Wextra-semi`. MSVC's is `/W4 /permissive-`, with `/Zc:__cplusplus`,
  `/utf-8`, and `/EHsc`, its standard exception handling model.
- Use `-Werror` in development builds and in continuous integration (CI), but not in the build
  files you distribute. Each new compiler release adds warnings, so a released source package
  built with `-Werror` would stop building for its users.
- Harden release builds as the OpenSSF
  [Compiler Options Hardening Guide for C and C++](https://best.openssf.org/Compiler-Hardening-Guides/Compiler-Options-Hardening-Guide-for-C-and-C++)
  describes, where the **Build flags** adopt it. Its recommended set includes:
  - `-D_GLIBCXX_ASSERTIONS`, the libstdc++ checks described under "Tests". With libc++, the
    closest setting is `-D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_FAST`, from libc++'s own
    documentation.
  - `-U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3`, which adds bounds checks to C string and memory
    functions wherever the compiler knows a buffer's size. It does nothing without optimization
    (`-O1` or higher). The `-U` comes first so that your level replaces any the compiler already
    sets.
  - `-fstack-protector-strong` and `-fstack-clash-protection`, against stack buffer overflows and
    stack allocations large enough to skip over the guard page at the stack's end.
  - `-Wl,-z,relro`, `-Wl,-z,now`, and `-Wl,-z,noexecstack` for the linker, and `-fPIE -pie` for
    executables.

  GCC 14 adds `-fhardened`, which turns on most of these with one flag; `gcc --help=hardened`
  lists what it sets. GCC 13 rejects it.
- Run clang-tidy where the **Build flags** include it, with checks such as `bugprone-*`,
  `cppcoreguidelines-*`, `performance-*`, and the `modernize-*` checks that fit the **Toolchain**.
  Treat its findings as you treat warnings.
- When a warning or a check is wrong in one place, silence it for that one line, and say why in
  the same comment: `// NOLINTNEXTLINE(bugprone-narrowing-conversions): the value fits in 16 bits`,
  or `#pragma GCC diagnostic push`, `#pragma GCC diagnostic ignored "-W…"`, the line, and
  `#pragma GCC diagnostic pop`.
- Follow the **Coding standard** where it is stricter than this rule, and record each deviation
  where it says.
- Format with the project's formatter, for example clang-format with the repository's
  `.clang-format`, rather than by hand.
- Brace the body of every `if`, `else`, `for`, and `while`, even when it is one line. Apple's 2014
  "goto fail" bug was a duplicated, unbraced `goto fail;` that skipped the check of a server's
  signature in its Transport Layer Security code. `-Wmisleading-indentation`, in `-Wall`, reports
  that pattern.
- Follow the naming convention the code already uses. C++ has no single one: the standard library
  uses `snake_case` everywhere, while many projects use `PascalCase` for types. Never mix two in
  one project.
- Export a compilation database (`compile_commands.json`), so editors and clang-tidy see the real
  flags. CMake writes one when `CMAKE_EXPORT_COMPILE_COMMANDS` is `ON`, and Meson writes one by
  default.
- Keep the **Toolchain**. Don't change the C++ standard, the oldest supported compilers, a
  standard library, or the build system as a side effect of another task; each is a change of its
  own.

## Performance

- Measure before you optimize, with a profiler such as `perf`, the Visual Studio profiler, or
  Instruments, and with benchmarks in the **Test layout**. Report every gain as numbers before and
  after, with the hardware, the compiler, and the flags.
- Use `std::vector` unless a measurement says otherwise. Its elements sit next to each other in
  memory, which the processor's caches reward. `std::list`, `std::map`, and `std::unordered_map`
  allocate each element separately and scatter them. Call `reserve` when you know the final size.
- Avoid copies you don't need: take read-only arguments as references or views, move values into
  place, and build long strings with one `std::string` and `append`, not with `+` in a loop.
- `emplace_back` builds an element in place, but it also calls `explicit` constructors: on a
  `std::vector<std::vector<int>>`, `emplace_back(10)` adds a vector of 10 zeros, where
  `push_back(10)` doesn't compile. Use `push_back` unless you are passing constructor arguments.
- Know what each abstraction costs: copying a `std::shared_ptr` changes an atomic count, a
  `std::function` may allocate for a large capture, a virtual call in a tight loop usually can't
  be inlined, and a thrown exception costs far more than a returned error. Don't use exceptions
  for control flow.
- Build time is part of performance. Keep headers light, hide implementations behind pimpl,
  declare `extern template` for templates that many files use with the same types, and find the
  most expensive headers and templates with Clang's `-ftime-trace`.

## Builds and dependencies

- Follow the **Dependency policy**. Never add a library without asking, header-only libraries
  included. When you propose one, say what it does that the standard library, the platform, or
  existing code can't, and give its license, how well it is maintained, its record of security
  fixes, and what it brings in with it.
- Pin every dependency's version: a `builtin-baseline` in `vcpkg.json`, a Conan lockfile, or, with
  CMake's `FetchContent`, a commit hash or an archive URL with its `URL_HASH`. Never fetch a
  branch, whose contents change under you.
- Find installed libraries through CMake's `find_package`, Meson's `dependency()`, or pkg-config,
  never through hard-coded paths.
- Keep copied third-party code in a folder of its own, with a note of its upstream URL, version,
  and license. Don't edit it in place: keep local changes as patch files, so an update can apply
  them again.
- In CMake, set everything on targets: `target_compile_features`, `target_compile_options`,
  `target_include_directories`, and `target_link_libraries`, each with `PRIVATE`, `PUBLIC`, or
  `INTERFACE`. Make warning flags `PRIVATE`, so programs that use the library don't inherit them.
  Don't set `CMAKE_CXX_FLAGS` inside the project, which reaches every target, dependencies
  included.
- Build outside the source tree (`cmake -B build`, `meson setup build`), and never commit build
  output.
- Keep builds reproducible: don't use `__DATE__` or `__TIME__` (`-Wdate-time` reports them), and
  keep the build machine's paths out of the output with `-ffile-prefix-map`.

## Before finishing

1. Run every **Check commands** command and read its output. Fix every warning, not only the
   errors.
2. Run the tests in each of the **Sanitizer builds**, and fix every report.
3. Build and test with optimization on, with every compiler and standard library in the
   **Toolchain** and on every platform in the **Platforms** that you can reach, and say which you
   couldn't.
4. If you changed code in the **Untrusted input** modules, run their fuzz targets for a few
   minutes, for example with libFuzzer's `-max_total_time=300`, and add each crash they find as a
   test.
5. If you changed a **Public API** header or library, run its ABI check, and explain every change
   it reports.
6. If you changed public headers, header comments, man pages, or a README, build the docs and the
   examples, and reread the changed prose against the code.
7. Review your diff as a reviewer would. Look for `new` and `delete` outside a class that manages
   memory; `std::string_view`, `std::span`, references, or iterators that can outlive what they
   point into; `[&]` in a lambda that is stored or runs on another thread; containers changed
   while being looped over; reads of moved-from objects; `return std::move(local)`; a class that
   declares a destructor but no moves; move operations without `noexcept`; a polymorphic base
   without a virtual destructor; an override without `override`; C-style casts,
   `reinterpret_cast`, and `const_cast`; `catch (...)` that carries on; a throw from a destructor;
   an index from input used without a check; `std::stoi`, `atoi`, and `std::system`; a format
   string that comes from input; `using namespace` in a header; a new `NOLINT`, `#pragma`, or
   `-Wno-` flag; and missing docs or tests. Then report what you ran, what you didn't, and what
   remains.
