# Vetorim architecture

Vetorim is a Rust environment for authoring 2D games and interactive vector animations. A creator should be able to distribute a project to a standalone player without including the editor or compiler.

[Overview](../vetorim.md) · [Developer instructions](../AGENTS.md) · [Development log](development.md) · [Scene reference](rag/guide.md)

## Project language

On 2026-12-25 the maintainer established English as the language of the project. Use English for documentation, code comments, identifiers, examples, user-facing strings, diagnostics, records, review findings and version control metadata. Only direct interactive conversations with the maintainer in chat, a terminal or a CLI may use Portuguese. Keep user data, external names and existing history intact. See the [standing instructions](../AGENTS.md).

## Implementation status

The Rust 2024 workspace has twelve libraries in `crates/` and three applications in `apps/`. Each package has a `src/` directory. The repository also contains `examples/`, `docs/` and `tests/`.

- The Windows x64 preview has a fixed 900 × 540 stage. Stage resolves nested translations for rectangles, ellipses, triangles, diamonds and stars. A sprite with motion acts as a basic MovieClip with its own clock and up to 16 destinations with adjustable leg durations followed by a return to rest. Picking proceeds from front to back. Absolute keyframe times, rotation, scale and masks are pending.
- Studio can traverse every layer in either direction independently of hit testing. Cycling selects a source index and reports its rest position in stage space. Recipes can resolve the same selection by exact ID. Selection alone leaves the document and edit history unchanged. Repositioning computes a stage displacement from the current rest position and applies it to the local translation. The candidate must pass validation before it becomes an undoable edit. This preserves child offsets and motion paths. Studio supplies menu labels and input mappings to the Windows host. Native menu commands and keyboard shortcuts use the same edit handlers. The Player requests no menu. Studio supports selection, dragging, duplication, layer order, trajectory editing, click action assignment, bounded undo and redo, a close prompt, recovery after interruption, preview, source saves and export.
- The compiler emits a bounded program of up to 16 typed instructions per click. The VM calls the host for play, pause, toggle, reset, reverse and collect. The engine tracks score, time and victory separately from source data. The player reads JSON containing compiled instructions. There is no general scripting language or binary bytecode format yet.
- Windows prefers wgpu 27 for the Studio and Player stage, using lyon 1 meshes. GDI draws the editor overlays, presents the completed frame and supplies a fallback. WebAssembly and non-Windows playback are unverified.

## Confirmed decisions

| ID | Decision | Rationale and consequences |
| --- | --- | --- |
| V01 | Use Rust, one Cargo workspace and the `vetorim-` package prefix. | Packages can evolve together with explicit responsibilities. |
| V02 | Separate Studio, Player and runtime. | Player runs content without loading the authoring environment. The applications reuse runtime libraries. |
| V03 | Use lyon for geometry and tessellation and wgpu for GPU drawing. | Geometry preparation and device submission are separate. The final mesh representation is open. |
| V04 | Use a display list with Stage, Sprite, MovieClip, timelines and events. | Interactive scenes require visual hierarchy and changes over time. Nested update order remains open. |
| V05 | Keep compiler, bytecode and VM independent. | Bytecode defines the contract between production and execution. The VM must run precompiled programs without the compiler. |
| V06 | Target desktop and the web through WebAssembly. | Keep platform-specific storage, input and presentation at the host boundary. |
| V07 | Adopt P01 with 15 packages and 28 direct internal dependencies, approved 2026-12-25. | Reuse the engine without requiring the renderer or compiler. Keep the CLI independent of the engine. |

## P01 — Internal dependency graph

Approved under V07 on 2026-12-25. The table is the complete reference for regular direct internal dependencies. Each row names the consumer and the APIs it uses. Exclude third-party libraries, build tools and test-only dependencies.

| Package | Direct internal dependencies | Responsibility and reason |
| --- | --- | --- |
| `vetorim-core` | — | Shared identifiers, time and mathematical types independent of higher-level systems. |
| `vetorim-bytecode` | — | Instructions and programs independent of platform and scene types. |
| `vetorim-compiler` | `vetorim-bytecode` | Compile scripts to the instruction contract and report diagnostics. |
| `vetorim-vm` | `vetorim-bytecode` | Execute instructions and define the host interface. |
| `vetorim-assets` | `vetorim-core` | Associate resource IDs with host data. The preview stores a color palette. |
| `vetorim-display` | `vetorim-core` | Manage visual order, spatial bounds, picking and eventually hierarchical transformations. |
| `vetorim-timeline` | `vetorim-core` | Compute changes over time for the engine to apply. |
| `vetorim-events` | `vetorim-core` | Represent and route input using common coordinates and identities. |
| `vetorim-vector` | `vetorim-core` | Use shared geometry to prepare vector shapes and indexed lyon meshes. |
| `vetorim-format` | `vetorim-core`, `vetorim-bytecode` | Read, validate and write scene data including compiled instructions. |
| `vetorim-render` | `vetorim-core`, `vetorim-vector` | Draw ordered primitives using shared geometry. Own the graphics backend. |
| `vetorim-engine` | `vetorim-core`, `vetorim-format`, `vetorim-assets`, `vetorim-display`, `vetorim-timeline`, `vetorim-events`, `vetorim-vm`, `vetorim-vector` | Import documents, resolve resources, coordinate time, events and scripts, and prepare visible geometry. |
| `vetorim-studio` | `vetorim-format`, `vetorim-compiler`, `vetorim-engine`, `vetorim-render` | Edit, save and compile projects, then preview them with the same engine as Player. |
| `vetorim-player` | `vetorim-format`, `vetorim-engine`, `vetorim-render` | Decode exported content and present the running scene. |
| `vetorim-cli` | `vetorim-format`, `vetorim-compiler` | Check, inspect and compile documents without a window or running engine. |

### Reading the graph

Arrows in these partial views mean “depends directly on”. Package prefixes are omitted.

```mermaid
flowchart TD
    studio --> engine
    player --> engine
    studio --> render
    player --> render
    engine --> vector
    render --> vector
    render --> core
    engine --> core
    vector --> core
```

```mermaid
flowchart TD
    cli --> compiler
    cli --> format
    studio --> compiler
    studio --> format
    player --> format
    engine --> format
    engine --> vm
    compiler --> bytecode
    format --> bytecode
    vm --> bytecode
```

### Runtime contracts

1. Studio attaches an action to an object. The compiler translates it to bytecode. Studio and Player decode documents with the format library, while the engine owns the shared scene importer. Revisit this coupling if storage changes frequently.
2. The host provides input. The engine asks the display list which object is under the pointer and routes the event. The VM invokes the host interface. For example, a click on Lake’s sail toggles the sun’s motion. An object without a handler passes the click to the nearest ancestor with an action. Parent-first translation uses a separate evaluation order so array order remains the paint order. Cycles and collectible parents are invalid.
3. The engine processes queued input before advancing time, applies timeline changes and prepares geometry in draw order. Collected targets disappear from rendering and picking. A completed round freezes its timer until restart. The editable source remains unchanged.
4. The application passes the frame to the renderer. GPU types belong on the graphics side. The engine can run without a GPU but still depends on the vector library. Keep specialized instructions, meshes and playback rules outside core.

Preview and Player should show identical object states for the same initial content, input and time steps. The game regression tests cover both an embedded export and a freshly saved and recompiled scene.

### Build order and verification

1. `core`, `bytecode`
2. `assets`, `display`, `timeline`, `events`, `vector`, `compiler`, `vm`, `format`
3. `engine`, `render`, `cli`
4. `studio`, `player`

Run `python -B tests/verify.py` to compare package metadata against the table. Also check transitive dependencies. No library may depend on an application. Player must exclude Studio and compiler. CLI must exclude engine, VM and renderer. Engine must exclude renderer. Compiler and VM must remain independent of one another. Inspect third-party dependencies separately for each platform.

## Vector geometry and offscreen rendering

Diamond and star use a single normalized contour in core. Display tests edges and ray crossings in local space so a star notch exposes the layer behind it. Vector scales the same points for lyon. GDI rounds each vertex to a whole pixel. Tiny shapes may collapse in GDI and border coverage may differ on GPU. Use interior samples for replay. The new lowercase shape values extend v1. Existing scenes keep their original geometry and older readers reject scenes containing these new values.

The vector package tessellates fills in local coordinates, translates vertices to stage coordinates and retains paint order. Each visible slot holds at most one local mesh keyed by shape and dimensions. Movement and color changes reuse it. Removed slots are discarded and the cache is bounded by the 512-object scene limit. The desktop window retains only the last successful stage image. An identical background and ordered figure list reuse those pixels. Selection, path guides and status text are painted anew on every presentation. The shared Windows and Linux offscreen renderer packs position and opaque color attributes, submits one indexed draw to a BGRA8 texture and copies aligned rows into a top-down pixel buffer. Empty frames clear the entire attachment. The current path uses single sampling. The Windows host copies these pixels to the back buffer before drawing guides, selection and the status bar. Readback incurs synchronization and transfer costs. A direct surface is a future optimization. The host uses GDI for a CPU adapter or failed initialization. A failed render or stage transfer switches to GDI and redraws the same frame. The editor and runtime remain independent of that switch. No device type enters the runtime or scene format.

## Timed rounds

An optional scene time_limit_ms from 100 through 3600000 requires a collection target. Untimed scenes omit this field. Older readers reject the new field. For a running timed round the host advances the engine before dispatching new gameplay inputs. The host samples time once per update. The engine caps advancement at the remaining interval, including every track. At zero, timeout takes precedence over input. An earlier victory preserves remaining time. Both outcomes freeze input and motion until restart. Paused intervals do not count. A Studio step advances at most 100 ms, stopping at the deadline. Removing the last target requires disabling the limit first.

## Keyboard activation

The optional key field on a scene object binds a single arrow to its own click program. The compiler carries the binding into the export. Validation requires a program and at most one owner per direction. Old sources omit the field. Older strict readers reject exports containing it. The hosts translate physical presses to typed arrows and suppress repeats. Studio retains period controls in edit mode. Preview and Player pass arrows to the same engine method while running. Keyboard activation does not hit-test or bubble. It skips collected owners and stops after victory. Duplication leaves the original binding intact and clears the copy. No new opcodes or internal dependencies are required.

## Ordered click programs

T8 adds the reverse opcode. The compiler and VM use the existing action and target encoding. Only animated targets are valid. The VM flips the runtime track direction without changing elapsed phase or playback state. Each tick advances or subtracts milliseconds modulo the full period before weighted interpolation. Child translations compose as usual. Game time is independent of direction. Reset clears direction and pauses at zero. Restart restores forward playback and original autoplay. Existing files keep their meaning. Older Players cannot read programs containing reverse.

A v1 program retains the original op and target fields for the first command. An optional flat then array stores up to 15 more instructions. Single commands omit the array. The bytecode package enforces the same count and standalone collection rules during construction and deserialization. The format package resolves all motion references before playback. The VM evaluates the list in order on one host before time advances. Each instruction sees the effects of earlier instructions. Loops, recursion and external calls are unavailable. Older Players reject the then field. Use a matching Player for multi-action exports. Studio distinguishes assignment from explicit append. It compiles and validates the candidate scene before replacing the old one. Each successful append adds one undo step. The recipe equivalent is then followed by an action and target coordinates.

## Local desktop bundles

The optional authoring kit for Windows x64 MSVC and experimental GNU/Linux x86-64 checks the compiler host against the running platform. It builds explicitly for that host and reads binaries only from its target-specific debug directory. It selects the matching startup guide and native launcher filename. It assembles all three debug executables, editable examples and local retrieval material using an explicit inventory. Its two game and animation launchers remain independent Player bundles. The authoring kit is a local verification artifact. Distribution and release packaging remain separate decisions.

The Player accepts a compiled .vplay and a new destination directory. It validates and serializes the scene before exclusive directory creation, then writes project.vplay and copies its own executable as Play.exe on Windows or Play on Linux. Linux creates the new binary with mode 0755 filtered by umask and checks the owner execute bit. The host filesystem must allow execution. Existing permissions remain unchanged. Only that executable name selects a neighboring project by default. Explicit scene arguments take precedence. Both interactive and single-argument replay modes use the same neighboring project lookup. The Player does not compile source scripts. Distribution does not add a workspace dependency. The folder is local, unsigned and specific to its host build.

## Opening a project

Studio embeds the empty scene for --new and Ctrl+N. Windows also offers New project in the File menu. New and Open share the same clean-document check and input batch boundary. Bare N remains preview stepping. All blank sessions use a separate studio:blank recovery key with independent session directories. The --recover --new command selects the latest valid interrupted blank session under the launch directory. Saving a copy preserves the session key until the author explicitly opens a project. Default launch still opens Lake.

On Windows, File → Open source and Ctrl+O send a distinct Open event. The host requests an existing JSON path and checks the working directory after success, cancellation or failure. It restores and verifies the original directory if Windows changes it. Studio anchors numbered outputs and recovery storage to absolute launch paths. Studio ignores Open in preview and requires a clean document. It constructs and validates the replacement engine before retiring the previous clean recovery session. A successful switch uses the same absolute path key as CLI startup, clears selection and history, and discards the remaining input batch to protect the new scene. Canceled and invalid choices preserve the current document. Other desktop hosts retain command-line opening.

## Named outputs

Windows provides a Unicode path through the common save dialog. The host disables test file creation and requests no directory change. Studio handles extensions, compilation and the same exclusive file creation as numbered drafts. Only successful source saves clear the dirty flag. Named output is a copy. The startup document remains the session recovery key until the new source is opened. A failed write may leave a partial new file. Retry with a fresh name.

## Stage colors

Studio applies opaque RGB changes through the same scene validation and history as geometry edits. The stage palette works without a selected object. The Windows host owns the synchronous color dialog and converts COLORREF to and from RGB. Studio supplies the current value and applies only confirmed changes. Dialog time is excluded from the next tick. Custom swatches live for one invocation. Recipes take six bare hexadecimal digits to preserve the existing # comment syntax. JSON and export formats retain #RRGGBB.

## Scene inspection

CLI inspection compiles a JSON source in memory or validates a compiled .vplay file. It emits a version 1 JSON report only on success. Layer order and IDs are preserved. World positions sum validated parent translations at rest, independent of paint order. Timelines are described with explicit defaults for easing, waypoints and leg weights. Ordered actions come from the compiled program, so whitespace and separators in the source do not affect the report. The CLI uses the existing workspace serde_json version directly. No new internal dependencies or runtime execution are required. The report is for inspection and cannot replace editable source. Shape, direction, easing and opcode values use lowercase strings. Object-shaped enum wrappers accepted accidentally by earlier preview readers are rejected. The compiler and bytecode reader share the same opcode vocabulary.

## Retrieval examples

The version 1 index contains guide passages, small source scenes and explicitly selected workflow records. Each workflow cites a recipe, names its base scene and embeds the recipe and companion replay in separate code blocks. The generator does not scan draft directories. The offline validation pipeline extracts those blocks from JSONL, applies them in a temporary directory and checks exact Player assertion counts. Existing topic IDs and the three-result search limit are unchanged.

## Recipe targets

Studio resolves parent-id, bind-id and then-id against the current scene by exact ID. These commands bypass hit testing only during authoring. The selected layer remains the child or action owner. Coordinate commands and ID commands share the parent validation, program limits, compilation and history paths. Runtime clicks retain normal hit testing and ancestor dispatch.

## Object dimensions

Studio uses the local top left as the anchor for size changes. Width and height affect only the selected shape, including picking and tessellation. Children inherit translation alone. Center-based motion guides move with the center while the stored offsets remain unchanged. Keyboard changes stop at the scene bounds for dimensions. Recipe sizes outside those bounds fail before the edit.

## Layer identity edits

Studio validates the proposed ID with the scene format and checks uniqueness before changing a copy. Parent references use exact ID equality. The compiler replaces only matching target tokens, preserving whitespace, command order and unrelated targets. The candidate must compile and load before it replaces the current source in one history entry. External replays and other files are independent.

## Repeatable authoring

Studio accepts a bounded edit recipe as a second input mode. Each command maps to editor input events and uses the regular selection, history and validation logic. Recipe text has no file operations. The host opens the source and recipe and creates one new source file only after all commands succeed and the scene has changed. The CLI still owns standalone compilation. The Player consumes compiled scenes and optional replay assertions. None of the three paths require a window for these operations.

## Studio preview clock

Studio owns the preview pause flag. It suppresses scene clicks and automatic ticks while paused, so individual track states survive inspection. Step advances the same engine clock by 100 ms. Untimed previews discard the current update's wall time on pause, resume, step and restart. A timed preview charges the running interval before pause. Victory or timeout freezes the engine. Inspect from start restarts the engine and holds it at zero so stepping is independent of input latency. The flag never enters source, undo history, exports or Player. Player owns a separate pause flag. It discards the preceding interval on untimed updates containing Space or restart, including multiple transport events in one update. Timed games still check the deadline before processing input. Studio and Player independently run the same Rush and Pace replay scripts in tests. Studio maps the replay space command to F. This checks game state and motion without linking either application to the other.

Recipe period and autoplay edits change the selected motion through the same validated history path as timing weights. They set absolute values and do not add click handlers. Repeating a value preserves redo history. The file format is unchanged.

## Motion paths

T7 adds optional motion.easing. The timeline computes the current leg from time and weights, then interpolates its endpoints using the selected curve. Linear advances at constant speed within each leg, including the closing leg. Different lengths or weights may produce different speeds. Smooth retains the original full-cycle cosine for simple loops and the per-leg cosine for paths. Serialization omits smooth to keep legacy output compatible. Older readers reject linear tracks. Studio and Player sample the same engine before composing child translations.

T2 extends preview v1 with optional waypoints. By default the timeline samples each leg with cosine easing, using integer division to locate the leg before interpolation. The first destination remains delta. Each subsequent point is another offset from the rest position. A repeated destination holds the pose for one leg. T3 adds optional integer weights for every leg, including return. Validation requires exactly two more weights than waypoints, each from 1 to 100. Absent or uniform weights preserve legacy sampling. For nonuniform timing, multiply elapsed milliseconds by total weight and subtract each leg's weight times the period until the current leg is reached. This avoids accumulating rounding errors. The host samples at integer milliseconds, so very short legs may pass between samples. New destinations insert weight 1 before the return. Removing a destination removes its weight. Legacy Players reject the weights field. A parent translation applies after sampling the child. The editor shows a guide in the parent’s initial pose. The active destination is transient editor state. Nudging or centering the selected layer preserves the chosen index. It defaults to the last destination and resets on selection changes, undo, redo or preview. A right drag edits one offset in the parent’s initial pose. The closing segment is implicit and has no editable destination. The guide represents local motion and does not predict combined trajectories. Empty arrays are omitted to preserve existing files. Earlier builds reject the new field, so pair multi-point exports with an updated Player.

## Experimental Linux desktop host

The Linux host sends the shared wgpu stage to an X11 pixmap using x11rb, then copies the stage and a fixed-font status strip to the window. When a frame contains selection or motion guides, the Linux host paints them on a reusable copy. Dots are clipped along the dominant axis before iteration. The active handle is painted last. Player frames without guides borrow the unmodified stage. The stage is split at row boundaries to respect the server request limit. Only little-endian 32-bit BGRX with a depth of 24 and standard TrueColor masks is accepted. XKB detectable repeat and per-key state prevent repeated toggles. The host resolves the first keysym in the base keyboard group. It releases held state on focus loss. This approach reuses pixel checks and avoids changes to the runtime. The CPU readback and X11 transfer have a cost. An opt-in Linux test exercises the unmapped window and reads the backing pixmap before visible presentation. Studio maps base-group keysyms, modifiers and pointer gestures to shared inputs. Focus loss ends a drag. A window manager close request first applies queued edits. If the updated frame is dirty, Studio waits for Esc to return or Shift+F12 to discard. Unexpected destruction returns an error to preserve the recovery session. Native Wayland, menus, dialogs and native Linux execution tests remain open.

## Replay frame capture

Studio and Player use the same exclusive BMP writer in the render package. Windows Studio requests a new destination only for a paused or finished preview. It renders an immutable engine snapshot through a separate offscreen wgpu instance on demand. This avoids editing overlays and keeps the window renderer independent. Capture can fail on a GDI-only system. Standalone Player owns the optional --capture output path. Replay text cannot select a filesystem destination. Successful replay and final offscreen rendering precede exclusive file creation. Every time or input command invalidates the same pixel cache used for assertions. The final image consumes one of the 64 rendered frames unless already cached. The encoder writes uncompressed 24-bit BMP in bottom-up BGR order from opaque top-down BGRA pixels. Stage width makes each row a multiple of four bytes. Failure during a write can leave a partial new file. Existing paths are never replaced. Logical replay without pixels remains independent of graphics.

## Desktop test targets

Focus on desktop first. Windows is the immediate implementation and test platform. The next native verification targets are macOS (Apple Silicon and Intel), Debian and Ubuntu. Defer mobile work until the maintainer reopens it. The future web target remains part of V06. The Player accepts a bounded text replay using the same input and frame-update path as the desktop window. This keeps headless execution independent of window availability and adds no internal dependencies. Replay checks gameplay and stage positions by object ID. On Windows and experimental Linux Vulkan builds an optional pixel assertion renders the current frame through wgpu. Color checks share the readback until the next input or time command. The opt-in graphics runner checks required test names and adapter diagnostics. Visible window presentation requires separate testing. See the [native test matrix](platforms.md).

## Open questions

| Area | Remaining decision |
| --- | --- |
| Workspace | Minimum Rust version and target matrix beyond Windows x64 MSVC. |
| Scene and time | Nested identity, synchronization, propagation and script scheduling. |
| Rendering | Mesh interface, caching and reuse across frames. |
| Scripts | Language, values, execution limits and host APIs. |
| Persistence | Long-term versioning of projects, distribution files and bytecode. |
| Platforms | Native graphics integration, minimum supported OS versions and browser host responsibilities. |

Keep historical decision IDs when proposing replacements. Record the date, rationale, consequences and superseded decision. Keep planned work distinct from verified behavior.
