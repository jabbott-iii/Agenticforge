---
paths:
  - "**/project.godot"
  - "**/*.gd"
  - "**/*.tscn"
  - "**/*.tres"
  - "**/*.gdshader"
  - "**/*.gdshaderinc"
  - "**/*.import"
  - "**/*.gdextension"
  - "**/export_presets.cfg"
  - "**/*.cs"
---

# Godot and GDScript standards

These rules cover games built with Godot Engine 4 in this repository: GDScript and C# scripts,
scenes and resources, the game loop and physics, input, interface, audio, save data,
accessibility, translation, performance, tests, version control, and exports. They describe how a
professional game developer builds a game with Godot. C# scripts also follow `csharp.md`, native
code for GDExtension follows `cpp.md`, and text follows `writing.md`.

Apply them to code you write or edit. Don't rewrite existing code only to make it conform; fix a
passage when you are already changing it, and mention anything else you notice.

The Godot facts here held for Godot 4.8, released December 10, 2026. "Godot versions" lists what
changed from 4.4 on; check anything else against the documentation for the **Engine version**.

## Project details

A repository fills in this section when it adopts the rule, and the rest of the rule refers to
each value by its bold name. If a value still reads `[FILL IN: …]`, the rule isn't set up here
yet. Work out that value from the repository itself, and tell the user which values are missing
so they can fill them in.

- **Engine version:** [FILL IN: the Godot version and build the game uses, and where it is
  pinned, for example Godot 4.8, standard build, in `project.godot` and in the continuous
  integration (CI) workflow]
- **Godot command:** [FILL IN: how to run the editor binary from a terminal, for example `godot`
  on the `PATH`, `flatpak run org.godotengine.Godot` for the Flathub build, or
  `~/bin/Godot_v4.8-stable_linux.x86_64`]
- **Scripting languages:** [FILL IN: GDScript, C#, or both, and any GDExtension libraries, for
  example "GDScript only", or "C# with a GDExtension library in `native/`"]
- **Platforms:** [FILL IN: the platforms the game exports to, the name of each export preset, and
  each platform's minimum hardware, for example the "Windows Desktop" and "Linux" presets on a
  four-core CPU with 8 GB of RAM and a GTX 1050]
- **Renderer and physics:** [FILL IN: the rendering method for each platform and the physics
  engine, for example Forward+ on desktop, Compatibility on the web, and Jolt Physics for 3D]
- **Project layout:** [FILL IN: how folders are organized, for example by feature, with
  `autoload/`, `common/` for shared scenes, `tests/`, and `addons/` for third-party plugins]
- **Autoloads:** [FILL IN: each autoload and what it owns, for example `Settings`, `SaveGame`,
  and `Music`, or "none"]
- **Design documents:** [FILL IN: where the game design document, the plan, and the credits
  live, for example `design/GDD.md`, `design/PLAN.md`, and `design/CREDITS.md`]
- **Check commands:** [FILL IN: the commands that must pass before you report done, for example
  the import, the test scene, and the smoke run that "Tests" describes]
- **Lint configuration:** [FILL IN: the GDScript warnings set to Error in `project.godot`, and any
  linter or formatter, for example every untyped and unsafe warning, and gdtoolkit's `gdlint`]
- **Dependency policy:** [FILL IN: how an addon, a GDExtension library, or a platform's software
  development kit (SDK) gets approved, for example "ask first; addons pinned to a release and
  committed under `addons/`", or "see `dependencies.md`"]
- **Test layout:** [FILL IN: where tests live and what runs them, for example `tests/*_test.gd`
  run by `tests/run_tests.tscn`, or GUT tests in `test/`]
- **Performance targets:** [FILL IN: the frame rate, memory, loading times, and download size for
  each platform, and the hardware they are measured on, for example 60 fps on the minimum PC]
- **Input:** [FILL IN: the input devices the game supports and how its Input Map actions are
  named, for example keyboard, mouse, and gamepads, with actions such as `move_left` and `jump`]
- **Save data:** [FILL IN: what the game saves, in which format and format version, and where,
  for example JSON in `user://saves/`, format version 3, and settings in `user://settings.cfg`]
- **Accessibility:** [FILL IN: the game's accessibility commitments, for example rebindable
  controls, subtitles, text size, reduced motion, and menus a screen reader can read]
- **Localization:** [FILL IN: the languages the game ships, its translation files and where they
  live, and who reviews translations, for example CSV files in `localization/`, or "English only"]
- **Release:** [FILL IN: how builds are numbered, exported, signed, and shipped, for example
  exported in CI from version tags, with signing keys in CI secrets, and uploaded to Steam]

## Decisions that are the user's

Stop and ask the user before you:

- change the **Engine version**, the **Renderer and physics**, or the **Scripting languages**;
- add an addon, a GDExtension library, a platform SDK, or a service that collects player data;
- add an autoload, or change what one owns;
- change the **Save data** format in a way that older saves can't load;
- change the game's design beyond what was asked: its mechanics, the tuning values the
  **Design documents** record, its content, story, or art and audio direction;
- add or remove a platform or an export preset, or change how builds are signed;
- add an asset that someone else made, or one whose license is unclear;
- or weaken a GDScript warning, a test, or a check.

## Making a change

- **Read first.** Read the scene and its script, the scenes that use it, the resources it loads,
  the **Autoloads** it calls, its tests, and the part of the **Design documents** it implements.
  Check the **Project layout** to find where new files belong.
- **Check each step in the game.** Run the changed scene on its own, then the game from its main
  scene, and read every error and warning in the output and the debugger.
- **Fix the cause, not the symptom.** For "Invalid access to property or key on a base object of
  type 'null instance'", find out why the node is missing (freed, renamed, or not ready yet); don't
  wrap the line in `if node:`. For an object that jitters, move its movement into
  `_physics_process`; don't raise the physics tick rate. For "Can't change this state while
  flushing queries", defer the change (see "Scenes, nodes, and resources").
- **Don't silence the parser.** Never remove a type, add `@warning_ignore`, or add an `as` cast
  only to make a warning or an error go away. Work out what it is telling you, then fix the types
  or the design.

## Godot versions

Read this table from the **Engine version** on when you change a project, and before you use an
API, check that the **Engine version** has it.

| Version | What changed |
| --- | --- |
| 4.4 | Godot writes a `.uid` file beside each script and shader, such as `player.gd.uid`, which holds the ID that scenes use to find it. Typed dictionaries, such as `Dictionary[String, int]`. Physics interpolation for 3D. Jolt Physics as an experimental option for 3D |
| 4.5 | `@abstract` classes and methods. Variadic functions, such as `func sum(first: float, ...rest: Array) -> float`. Experimental screen reader support through AccessKit. The shader baker, which compiles shaders at export so they don't stutter the first time they appear. Script backtraces in release builds, with **Always Track Call Stacks** on. `duplicate_deep()` for nested resources |
| 4.6 | Jolt is the default physics engine for new 3D projects. Direct3D 12 is the default renderer for new Windows projects. Scene files store unique node IDs, so resave old scenes with **Project > Tools > Upgrade Project Files**. CSV translation files gain `?context` and `?plural` columns. Patch packs can store only the changed bytes |
| 4.7 | The Project Manager gives new projects stretch mode `canvas_items` and aspect `expand`; the settings' own defaults, which a `project.godot` written by hand gets, stay `disabled` and `keep`. A `VirtualJoystick` node for touch screens. Keyboard and mouse events carry `InputEvent.DEVICE_ID_KEYBOARD` and `InputEvent.DEVICE_ID_MOUSE` instead of device 0. Setting one element of a packed array no longer calls the property's setter. A method that overrides one with a typed return value needs an explicit `return`. macOS 11 is the oldest supported version |
| 4.8 | C# needs .NET 10 or later, and Visual Studio 2026. An inner class can no longer extend another inner class; extend a script by its path (`extends "res://…"`) instead. A string used as a comment raises a "standalone expression" warning. Scene and resource files store each property of an object on its own line. Alt+Enter toggles full screen through the built-in `ui_toggle_fullscreen` action. The editor's Android SDK Manager sets up the Android and Java SDKs, and the layout of `res://android/build` changed |

Upgrading the engine is the user's decision, made as a change of its own: read the migration
guide for each version in between, back the project up, open it in the new editor, run
**Project > Tools > Upgrade Project Files**, and run every check.

## GDScript

### Types

- Give every variable, parameter, and return value a static type, written (`var speed: float`) or
  inferred with `:=` where the right side makes it plain. Typed code catches mistakes when the
  script loads instead of while someone plays, and Godot runs it with faster, typed instructions.
- Set the warnings **Untyped Declaration**, **Unsafe Property Access**,
  **Unsafe Method Access**, **Unsafe Cast**, and **Unsafe Call Argument** to **Error**, under
  **Debug > GDScript** in Project Settings (`debug/gdscript/warnings/untyped_declaration` and
  its neighbors), as the **Lint configuration** records. GDScript has no single switch that turns
  every warning into an error.
- Type collections: `Array[Enemy]`, `Dictionary[StringName, int]`, and `for item: Item in items`.
- Give a script a `class_name` when other code refers to it by type. Every `class_name` is a
  global name, so don't add one to a script nothing names.
- `as` returns `null` when the object isn't of that type, so check the result before you use it,
  and test a type with `is`.
- Model a closed set of choices with an `enum`, and match it with a `match` that names every value.
- Mark a base class that must not be created on its own `@abstract` (Godot 4.5 and later).

### Style

Follow Godot's GDScript style guide:

- Files and folders in `snake_case`, classes and nodes in `PascalCase`, functions, variables, and
  signals in `snake_case`, and constants and enum values in `CONSTANT_CASE`. Name signals in the
  past tense, such as `door_opened`.
- Order a script as `@tool`, `class_name`, `extends`, the `##` doc comment, signals, enums,
  constants, `@export` variables, other variables, `@onready` variables, the built-in callbacks
  (`_init`, `_enter_tree`, `_ready`, `_process`, `_physics_process`, and the rest), then other
  methods, public before private. Start private names with an underscore.
- Indent with tabs, keep lines under 100 characters, and use double quotes.
- Document each class and each public member with a `##` comment, which the editor's built-in help
  shows.

### Errors

- GDScript has no exceptions. Check every `Error` code an engine method returns, such as
  `ResourceSaver.save()` and `Signal.connect()`, and every `null` it can return:
  `FileAccess.open()` returns `null` on failure, and `FileAccess.get_open_error()` says why.
- Report a problem with `push_error()` or `push_warning()`, which the debugger shows with the stack,
  and return a value the caller can check.
- Use `assert()` only for mistakes in the program, never to check input. Godot leaves assertions
  out of release builds, so an `assert` must have no side effects.
- A variable keeps its reference to an object after the object is freed, and using it is an error
  ("previously freed"). Check a reference to a node that may be gone with `is_instance_valid()`.

### Signals, coroutines, and lambdas

- Connect signals through the signal and a `Callable`, as in `died.connect(_on_died)`, not through
  names in strings, so the parser checks both. Use `CONNECT_ONE_SHOT` for a connection that must
  fire once.
- After an `await`, the world may have changed: the node may have left the tree, the target may
  be freed, and the game may be paused. Check what you rely on before you continue.
- A lambda copies the local variables it uses when it is created, so it doesn't see later changes
  to them. Share changing state through a member variable or an object, such as an `Array`.

### Numbers, time, and randomness

- `int` is 64-bit and wraps silently on overflow. `float` is 64-bit, but the components of
  `Vector2`, `Vector3`, and transforms are 32-bit in standard builds, so positions lose precision
  far from the origin. Keep a large world near the origin, or read Godot's documentation on large
  world coordinates.
- Dividing two `int` values discards the remainder (`5 / 2` is `2`), which the
  **Integer Division** warning flags. Convert to `float` first when you want a fraction.
- Compare floats with `is_equal_approx()` and `is_zero_approx()`, never with `==`.
- Measure game time with `delta`, and real time with `Time.get_ticks_msec()`. Never count frames
  to time anything.
- Give each system that needs reproducible randomness, such as procedural generation, replays, and
  tests, its own `RandomNumberGenerator` with a seed. The global `randi()` and `randf()` share one
  generator with every other caller.

## Scenes, nodes, and resources

A Godot game is a tree of nodes. A scene is a saved branch of that tree, such as a player, an
enemy, a menu, or a level, which the game can create any number of times.

- **Make each scene work on its own.** Run it alone with **Run Current Scene**. A scene that needs
  its parent breaks wherever else it is used.
- **Pass dependencies down, and report up with signals.** A parent gives a child what it needs by
  setting an `@export` property, calling a method, or assigning a `Callable`. A child reports what
  happened by emitting a signal. Children never reach up with `get_parent()` or `../` paths, and
  siblings talk through their parent.
- **Compose, don't inherit deeply.** Build behavior from small child nodes and scenes, such as a
  hurtbox, a health component, or a state machine. Keep inheritance to one or two levels, for a
  class that is a kind of its parent, as a boss is a kind of enemy.
- **Find children by name, not by path.** Mark a node as unique in its scene and reach it with
  `%Name` in a typed `@onready` variable, or take it as an `@export` property, so rearranging the
  scene doesn't break the script. Use groups, such as `enemies`, for categories.
- **Know the order of the callbacks.** `_init` runs before the node is in the tree, and
  `_enter_tree` when it joins. `_ready` runs once, after every child's `_ready`, and the `@onready`
  variables are set immediately before it. Don't reach other nodes from `_init`.
- **Change the tree safely.** Free nodes with `queue_free()`, not `free()`. Inside a physics
  callback, such as `body_entered`, change physics state with `set_deferred()` or
  `call_deferred()`, as in `shape.set_deferred("disabled", true)`.
- **Stop work that has nothing to do.** Turn off `_process` and `_physics_process` with
  `set_process(false)` and `set_physics_process(false)` when a node is idle, and prefer a signal or
  a timer to checking a condition every frame.
- **Keep data in resources.** A resource is a data object that Godot saves as a file, edits in the
  Inspector, and shares. Put tunable data, such as movement speeds or enemy stats, in a resource
  class of your own, saved as a `.tres` file, so designers can change it without code.
- **Remember that resources are shared.** Every node that loads the same `.tres` file shares one
  object, so changing it while the game runs changes it for all of them. Keep per-instance state
  in variables, or call `duplicate()` (or `duplicate_deep()` for nested resources), or turn on
  **Local to Scene**.
- **Load at the right time:** `preload()` for what a script always needs, `load()` for what it
  needs only sometimes, and `ResourceLoader.load_threaded_request()` for a large level behind a
  loading screen.
- **Keep autoloads few.** An autoload is a node or script that Godot creates at startup and keeps
  for the whole game. Add one only for a system that owns its own data, must be reachable from
  everywhere, and works on its own, as the **Autoloads** list. Godot's documentation names the
  costs of global state, global access, and resources that stay loaded: any code can change the
  state, and a bug can come from anywhere.

### Scenes and resources as text

`.tscn` (scene) and `.tres` (resource) files are text in Godot's own format:

- To create one without the editor's interface, build the nodes in a script, set each node's
  `owner` to the root (Godot saves only the nodes the root owns), and save it with
  `PackedScene.pack()` and `ResourceSaver.save()`, so Godot writes valid IDs. A file saved outside
  the editor has no `uid` until you give it one with
  `ResourceSaver.set_uid(path, ResourceUID.create_id())`.
- To edit one by hand, copy the structure of a file the editor saved in this project. Refer to
  other files with `ext_resource` entries that give their `res://` paths, give each new
  `ext_resource` and `sub_resource` an ID that no other entry in the file uses, and never change a
  `uid` value. Then import the project and load the scene to check it, and list the file in your
  report, so the user can resave it in the editor.
- Never edit anything in `.godot/`, the editor's cache. Change an asset's import settings in its
  `.import` file only by copying a working one.

## Game loop and physics

- Move bodies, and run gameplay that touches physics, in `_physics_process(delta)`, which runs at
  the physics tick rate (60 times a second by default). Use `_process(delta)` for visuals and the
  interface.
- Turn on **Physics > Common > Physics Interpolation**, so motion looks smooth on screens that
  refresh faster than the physics ticks. Moving an object in `_process` then makes it jitter, and
  after a teleport, `reset_physics_interpolation()` stops it gliding to its new position.
- Multiply every rate by `delta`, the seconds since the last tick, so the game plays the same at
  any frame rate.
- Use `CharacterBody2D` or `CharacterBody3D` with `move_and_slide()` for characters the game
  controls, `RigidBody2D` or `RigidBody3D` for objects the physics engine simulates, and areas for
  triggers and hitboxes.
- Name the physics layers in Project Settings (**Layer Names > 2D Physics** or **3D Physics**),
  and set each body's layers and masks so it checks only what it must.
- Pause with `get_tree().paused = true`, and give the pause menu `PROCESS_MODE_ALWAYS` so it keeps
  running.
- Start timers with `get_tree().create_timer()` and animations in code with `create_tween()`. A
  tween that a node creates stops when that node is freed.

## Input

- Read only Input Map actions in gameplay code, never key codes or button indexes, so that players
  can rebind them and every device in **Input** works.
- Handle gameplay input in `_unhandled_input()`, or by polling `Input` in `_physics_process()`, so
  that menus receive events first.
- Let players rebind every action, with `InputMap.action_erase_events()` and
  `InputMap.action_add_event()`. Save the bindings with the settings, and warn about conflicts.
- Show the button prompts for the device the player used last.
- Don't add a full-screen toggle on Alt+Enter: Godot 4.8 has one built in, which
  `display/window/size/enable_toggle_fullscreen_shortcut` turns off.

## Interface

- Build menus and the heads-up display (HUD) from Control nodes inside containers, with anchors,
  so they adapt to every resolution and aspect ratio. Style them with one `Theme` resource, not
  overrides on single controls.
- Make every menu work with a keyboard or a gamepad alone. When a menu opens, give its first
  control focus with `grab_focus()`, and check that focus moves between controls in the order a
  player expects.
- Check every changed screen at the aspect ratios of the **Platforms**, such as 16:9, 16:10, 21:9,
  and 4:3, and a phone's tall screen. On phones, keep controls inside the safe area that
  `DisplayServer.get_display_safe_area()` returns, away from notches and rounded corners.
- Take every string a player sees from a translation key (see "Localization").

## Audio

- Route sounds through buses, such as Master, Music, Effects, and Voice, and give players a volume
  setting for each. Convert a slider's linear value to decibels with `linear_to_db()`.
- Import short sounds as WAV and music as Ogg Vorbis, which Godot streams instead of holding
  decoded in memory.
- Use `AudioStreamPlayer2D` or `AudioStreamPlayer3D` for sounds that come from a place in the
  world, limit how many copies of a frequent sound play at once with `max_polyphony`, and vary
  repeated sounds with an `AudioStreamRandomizer`.

## Save data

- Follow the **Save data** setup. Write only under `user://`; `res://` holds the game's own files,
  which are read-only once it is exported. On the web, `user://` lives in the browser's IndexedDB
  storage, which a player loses by clearing the site's data.
- Keep settings in a `ConfigFile`, and load them before the first scene appears.
- Save games as plain data, such as dictionaries, arrays, numbers, and strings, written as JSON or
  with `FileAccess.store_var()`. Give every save a format version. When the format changes,
  convert older saves when they load, and test each older version, so saves survive every patch.
- Write a save to a temporary file, check that it reads back, then replace the old save with it,
  and keep the previous save as a backup, so a crash in the middle of a write loses no progress.
- **Never load a save as a resource or an object.** A `.tres`, `.res`, or `.tscn` file can carry
  a script of its own, whose code runs when Godot creates the resource, and
  `FileAccess.get_var(true)` decodes objects, which Godot's documentation warns against for files
  from untrusted sources. Players edit saves and share them online, so every save is untrusted,
  and so is every mod or level that players make. Read saves with `JSON`, or with `get_var()` and
  its `allow_objects` left `false`, and check every value's type and range before you use it.

## Accessibility

Meet the **Accessibility** commitments. The
[Game Accessibility Guidelines](https://gameaccessibilityguidelines.com/) and Microsoft's
[Xbox Accessibility Guidelines](https://learn.microsoft.com/xbox/accessibility/guidelines) explain
each practice. In every game:

- Let players rebind every action, and give every rapid repeated press or long hold an
  alternative, such as a toggle.
- Subtitle all speech, with the speaker's name and settings for size and background, and caption
  the sounds a player needs to hear.
- Never show anything by color alone: add a shape, an icon, or text.
- Give players settings for text size and for reducing or turning off screen shake, flashing, and
  camera motion. Nothing flashes more than three times in any one second, the threshold that
  the Web Content Accessibility Guidelines (WCAG) 2.2 set for seizures.
- Let a single-player game pause anywhere.
- Give each control without visible text, such as an icon button, an `accessibility_name`, so a
  screen reader can read the menus. Godot's screen reader support, through AccessKit, is
  experimental, so test it with a real screen reader, such as NVDA on Windows, VoiceOver on macOS
  and iOS, Orca on Linux, or TalkBack on Android.

## Localization

- Follow the **Localization** setup, and make every string a player sees translatable from the
  first prototype, because finding every string again later costs more.
- A `Label` or `Button` whose text matches a translation key shows the translation automatically.
  In code, use `tr()`, and `tr_n()` for text with a count. Never build a sentence from pieces,
  because word order differs between languages.
- Godot reads CSV files and gettext's portable object (PO) files, which the **Localization** tab
  of Project Settings registers; for gettext, that tab also generates the template (POT file) from
  the scenes and scripts. A CSV file can give a string's context and plural forms in `?context`
  and `?plural` columns (Godot 4.6 and later).
- Find untranslated text, and layouts that break when text grows, with pseudolocalization
  (**Internationalization > Pseudolocalization** in Project Settings).
- Check that the fonts, or their fallback fonts, cover every script the game ships in.
- Treat translations you write as drafts, and list their keys in your report for a fluent
  reviewer.

## Performance

- Meet the **Performance targets** on each platform's minimum hardware. The frame time is the
  budget: 33.3 ms at 30 frames per second, 16.7 ms at 60, and 8.3 ms at 120. The busiest moment of
  play, not the average, decides whether frames drop, so leave headroom.
- Measure in an exported build, not in the editor, which adds its own work. Measure before you
  optimize: the debugger's **Profiler** shows time per script function, the **Visual Profiler**
  shows processor and graphics time for each rendering step, and **Monitors** shows frame time,
  physics time, draw calls, object counts, and memory. Add monitors of your own with
  `Performance.add_custom_monitor()`.
- Fix the biggest measured cost first:
  - a stutter the first time an effect appears: turn on the shader baker in the export preset
    (Godot 4.5 and later);
  - slow scripts: type the code, and stop creating objects or looking up nodes every frame;
  - too many draw calls: `MultiMeshInstance2D` or `MultiMeshInstance3D`, texture atlases, and
    merged meshes;
  - high physics time: tighter collision layers and masks, and simpler shapes;
  - a hitch when something spawns: preload it, and reuse instances if the profiler still shows the
    cost;
  - a freeze while a level loads: threaded loading behind a loading screen;
  - slow 3D drawing: level of detail, occlusion culling, and baked lighting.
- The scene tree isn't thread-safe. Run heavy work on other threads with `WorkerThreadPool`, and
  hand results back to nodes with `call_deferred()`.

## C# and GDExtension

- **C#** follows `csharp.md` too. Make each script class `partial`, as Godot's source generators
  require: `public partial class Player : CharacterBody2D`. Declare a signal as a delegate marked
  `[Signal]` whose name ends in `EventHandler`, and an exported property with `[Export]`. Keep data
  in .NET collections inside C# code, and use Godot's collections only where an engine API needs
  them, because passing them between C# and the engine costs time. C# needs the .NET build of the
  editor, and Godot 4.8 needs .NET 10 or later; a C# game can't export to the web, and its Android
  and iOS export is experimental.
- **Keep each system in one language,** because calls between GDScript and C# go through untyped
  `Call()` and `Get()`, which no compiler checks.
- **GDExtension** (native libraries that Godot loads) follows `cpp.md`. Write it with godot-cpp,
  in the version that its README pairs with the **Engine version**. Build the library for every
  platform and processor architecture in the **Platforms**, and list each build in the
  `.gdextension` file. Use native code only for a hot path that the profiler found, or to bind a
  native library.

## Tests

- Follow the **Test layout**. Test pure logic, such as damage, inventory, scoring, and save
  conversion, with unit tests, and keep that logic in classes that don't need a scene. Test a
  scene's behavior by creating it, pressing actions with `Input.action_press()`, waiting for
  physics frames, and checking its state.
- Give every behavior change a test, and start every bug fix with a test that fails before the
  fix.
- Seed every random number generator in tests, and run the game with `--fixed-fps`, which turns
  off real-time synchronization so that each frame advances the game by the same time.
- Run the tests headless with the **Godot command**. Run a test scene rather than a script given
  to `--script`, which compiles before the autoloads exist and so can't name them. The test scene
  ends with `get_tree().quit(1)` when a test fails, because `SceneTree.quit()` passes its exit code
  on. A script error ends only the function it happens in, so make sure no error can stop the
  test scene before it calls `quit()`, or the run never ends.
- A script error while the game runs doesn't change Godot's exit status, so a smoke run, such as
  `godot --headless --path . --fixed-fps 60 --quit-after 600`, passes only when its output has no
  line that starts with `ERROR:` or `SCRIPT ERROR:`.
- `--headless` skips drawing, so check what the game looks like in a normal run.
- Add a test framework, such as GUT or gdUnit4, only as the **Dependency policy** allows.

## Version control

- Ignore `.godot/`, which also holds `export_credentials.cfg`, and `*.translation`, the files Godot
  builds beside each CSV translation. Ignore the folders that exports go to, and `/android/`, where
  Godot installs the Android build template, as Godot's own `.gitignore` does, unless the game
  changes that template.
- Commit `project.godot`, `export_presets.cfg`, every `.import` file, which holds an asset's
  import settings and ID, and every `.uid` file. Without them, a fresh clone loses settings and
  breaks the references between files.
- Move and rename files in the editor's **FileSystem** dock, which updates the references. A file
  moved any other way needs its `.uid` file moved with it, and the scenes that use it resaved.
- Keep `* text=auto eol=lf` in `.gitattributes`, as Godot's own file does, so files keep the same
  line endings on every OS.
- Never commit signing keystores or certificates, their passwords, store or platform logins, or
  console SDKs and documents, which the console makers' agreements keep confidential.

## Export and release

- Follow the **Release** process. Keep each platform's export preset in `export_presets.cfg`,
  which is safe to commit; Godot keeps passwords and encryption keys in
  `.godot/export_credentials.cfg`.
- Export with the editor binary and the export templates for exactly the same version, named by
  the preset's name in `export_presets.cfg`. A relative output path is relative to the project's
  folder, not the current one:

  ```bash
  godot --headless --path . --export-release "Linux" build/linux/game.x86_64
  ```

- Number every build in `application/config/version`, and show the number on the title screen and
  in bug reports.
- Put every debug-only feature and cheat behind `OS.is_debug_build()`.
- Include Godot's license, which the MIT License requires: on the credits screen or in a
  "Third-party licenses" menu, after the line "This game uses Godot Engine, available under the
  following license:", show the text that `Engine.get_license_text()` returns. List the
  third-party components inside Godot from `Engine.get_copyright_info()` and
  `Engine.get_license_info()`, or ship Godot's `COPYRIGHT.txt` beside the game. Credit every asset
  in the credits that the **Design documents** name.
- Know each platform's limits: the web needs the Compatibility renderer and GDScript, and with
  **Thread Support** on, a server that sends the `Cross-Origin-Opener-Policy` and
  `Cross-Origin-Embedder-Policy` headers. macOS needs signing and notarization, Windows a
  code-signing certificate to avoid SmartScreen warnings, and Android a release keystore that is
  backed up. Consoles need a developer account with each console maker and a port, such as the
  middleware that W4 Games sells; Godot's [console support page](https://godotengine.org/consoles/)
  lists porting companies.

## Before finishing

1. Run every **Check commands** command with the **Godot command**, and read its output. Fix
   every error and warning, not only the ones that fail the command.
2. Run each changed scene on its own, then the game from its main scene, and play the change with
   each device in **Input**. If you changed save data, save and load, and load a save from the
   last release. If you changed the interface, check it at each aspect ratio and with
   pseudolocalization.
3. If you edited a `.tscn` or `.tres` file by hand, import the project, load the file, and list it
   in your report.
4. If your change could affect the frame time, measure it against the **Performance targets** in an
   exported build, and say on what hardware. If you couldn't, say so.
5. Run `git status`, and check that each new script, shader, and asset has its `.uid` or `.import`
   file next to it, and that nothing from `.godot/` or an export folder is listed.
6. Review your diff as a reviewer would. Look for untyped declarations, `@warning_ignore` without a
   reason, `get_parent()` and `../` paths, key codes in gameplay code, movement in `_process`,
   rates without `delta`, strings a player sees without a translation key, saves loaded as
   resources or objects, and `print` calls left from debugging. Then report what you checked, what
   you didn't, and what remains.
