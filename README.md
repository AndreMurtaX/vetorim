# Vetorim

Vetorim is a Rust development environment for creating interactive vector animations and 2D games. Draw a scene in **Studio**, give objects motion and click actions, then export it for the standalone **Player**. The **CLI** validates projects and compiles them from the command line.

**Windows x64 preview** · [Quick start](#quick-start) · [Studio controls](#studio-controls) · [Scene format](docs/rag/guide.md) · [Architecture](docs/architecture.md) · [Development log](docs/development.md)

## Quick start

Install Rust with Cargo and the MSVC build tools on Windows x64. Open PowerShell in the project root and run the following commands.

```powershell
cargo build --locked --workspace
.\Studio.cmd
```

Studio opens **Lake** in edit mode. Press **Space** to preview the animation, then click the sail to pause or resume the sun. Press **Space** again to return to editing.

To start with an empty stage, run `.\Studio.cmd --new` or press **Ctrl+N** in edit mode. On Windows choose **File → New project**. Press V for a star, A for motion and Space to preview. Click the star to pause it. Return to editing with Space and press S to save a fresh JSON file. Recover an interrupted blank session with `.\Studio.cmd --recover --new` from the launch directory. After reopening saved JSON, use that file path for recovery.

To play a game immediately after building, run `.\Fireflies.cmd`. To play Lake without opening Studio, run `.\Player.cmd`. The launchers reuse existing debug executables. Rebuild after changing the Rust source. Python is optional for running the applications.

## Native source checks

See [START.md](START.md) for testing an extracted copy on Windows, Debian, Ubuntu or macOS. Run `python -B tests/source_kit.py target/Vetorim-Desktop-P15.zip` from a built workspace with an offline Cargo cache and a fresh output name. The builder validates a temporary extraction before writing the archive and prints its SHA-256 digest. No transfer or publication is performed.

## Local desktop authoring kits

Run `python -B tests/preview.py target/AuthorKit` with a populated Cargo cache to create a new local debug preview. Use a fresh destination each time. Open START.md in that folder for [the walkthrough](docs/author-kit.md). It includes the editor, CLI, Player, editable Rush and Pace projects, standalone launchers and offline retrieval examples. The Python script exercises both projects without opening windows. Add `--graphics` to check stage colors using the copied launchers. See [desktop verification](docs/platforms.md). This is a local development build.

On x86-64 Debian or Ubuntu with the native GNU toolchain and cached dependencies, try `python3 -B tests/preview.py target/LinuxKit`. See [the experimental Linux guide](docs/author-kit-linux.md). Native Linux verification remains pending.

## Inspect a scene without running it

Run `cargo run --locked -q -p vetorim-cli -- inspect examples/balloon.json` or use the matching .vplay file. The CLI prints one JSON report with the layer order, local and stage coordinates at rest, motion, actions and key bindings. Use this read-only report to choose IDs for a recipe or compare a freshly compiled export with its source. See the [report fields](docs/rag/guide.md#inspect--inspect-layers-world-coordinates-and-actions-as-json).

## Capture the final frame

From a Windows authoring kit, open PowerShell and run `.\vetorim-player.exe --capture Rush.vplay examples\rush-frame.replay Rush.bmp`. This saves a 900 × 540 stage image after the gold target disappears. Choose a new filename on each run. A working wgpu adapter is required. See [the Rush script](examples/rush-frame.replay) and [the Rewind script](examples/rewind-frame.replay).

## Explore the examples

| Project | Try it in Studio | What to look for |
| --- | --- | --- |
| [Fireflies](examples/fireflies.json) | `.\Studio.cmd examples\fireflies.json` | Collect moving targets and race the clock. |
| [Orbit](examples/orbit.json) | `.\Studio.cmd examples\orbit.json` | Follow a multi-point path and pause the probe while its lens keeps moving. |
| [Balloon](examples/balloon.json) | `.\Studio.cmd examples\balloon.json` | Control the balloon and basket independently. |
| [Ball](examples/ball.json) | `.\Studio.cmd examples\ball.json` | Pause the ball or reset it with a separate button. |

## Race the clock in Rush

In [Rush](examples/rush.recipe) you have six seconds to click six moving targets. The right arrow can collect the pink square. R restarts and Space pauses the Player. From the project root after building on Windows, choose new output paths.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\rush.recipe rush.json
.\target\debug\vetorim-cli.exe build rush.json rush.vplay
.\target\debug\vetorim-player.exe rush.vplay
```

The [replay](examples/rush.replay) checks timeout and a win with one millisecond left. In a recipe set `limit 6000` after adding a collectible. Use `limit off` before removing the last target. The optional JSON field is `time_limit_ms` at the scene root. Timed games require the updated Player.

## Play Compass with the arrow keys

Start with the [Compass recipe](examples/compass.recipe). After building the workspace on Windows, use fresh output names.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\compass.recipe compass.json
.\target\debug\vetorim-cli.exe build compass.json compass.vplay
.\target\debug\vetorim-player.exe compass.vplay
```

Collect west, north, east and south with Left, Up, Right and Down. You can also click the moving targets. Space pauses the Player and R starts another round. Run the [replay](examples/compass.replay) to verify both control methods. Use the current Player for scenes with keyboard bindings.

## Play Fireflies

Run **Fireflies.cmd** or `.\Player.cmd examples\fireflies.vplay`. Click the six moving golden lights above the lake. Each one disappears and awards a point. Collect them all as quickly as possible. Victory freezes the clock. Press **R** to restart or **Space** to pause playback and clicks in Player.

Open `.\Studio.cmd examples\fireflies.json` to edit the game. Create a shape, press **G** to make it collectible, then **A** to add motion. Right-drag to set its destination. In preview, R restarts the round and Space returns to editing. Save with S and export with E. The score is never written into the project.

## Draw and animate a sailboat

Apply [Rewind](examples/rewind.recipe) to `examples/empty.json`. Click the gold diamond or press Left to reverse the shuttle at its current position. Click the shuttle to pause or resume. Press Up to reset and play forward. Verify with the [Rewind replay](examples/rewind.replay).

Apply [Pace](examples/pace.recipe) to `examples/empty.json`. The orange circle accelerates and slows down. The turquoise diamond moves at a constant speed on each leg. Both take two seconds to reach the right end. Click either object to pause it independently. Down toggles the diamond. See the [position replay](examples/pace.replay) and [pixel checks](examples/pace-pixels.replay).

Apply [Beacon](examples/beacon.recipe) to `examples/empty.json`. Click the gold star to pause and the turquoise tip below it to resume. The [interaction replay](examples/beacon.replay) clicks through the star’s bottom notch. The [pixel replay](examples/beacon-pixels.replay) checks both shapes before and after movement.

Apply [Skiff](examples/skiff.recipe) to `examples/empty.json`. The hull is a 196 × 42 ellipse, the mast is a 6 × 180 rectangle and the sail is a 152 × 142 triangle. Click the sail or press Right during playback to pause or resume the crossing. Use the [position replay](examples/skiff.replay) and optional [pixel replay](examples/skiff-pixels.replay) on the export.

In a recipe, use `size 196 42` on the selected layer before specifying a destination. Width and height are whole pixels from 1 through 10000. The top left stays fixed, so the center changes. Existing motion offsets and child positions remain unchanged.

## Animate a group

Open `.\Studio.cmd examples\orbit.json` and select the yellow rim of the probe. The dotted guide shows the path including its automatic return. Press **J** to select the second of three destinations and right-drag its gold handle to change the route. Use **Motion → Next destination** or **L** to cycle forward. Press K and right-drag to add a stop. Press Space to preview. Click the lens to pause the probe while the lens keeps moving. By default the full period is split evenly across all legs. Up to 16 destinations are supported. Use the updated Player for multi-point projects.

Open `.\Studio.cmd examples\balloon.json`. Press Space and click the center stripe. The envelope stops while the attached basket keeps bobbing. Click its badge to toggle the basket’s own clock. Restart with R.

In edit mode select a child, press **P**, then click its new parent. Press **Esc** to cancel the choice or **U** to detach a selected child. The editor preserves the original stage position when linking. Dragging a parent moves its descendants. Move the child to change its local position. Global layer order still determines which shape receives a click. Duplicate copies one selected shape and its parent link, not its descendants. Detach children before deleting their parent.

## Make your first animation

1. Open Studio and press **Space**. Click the sail to pause the sun. Click again to resume.
2. Return to editing with Space. Press **2** and drag the new ellipse to the left of the sun.
3. Press **C** to change color and **A** to add vertical motion. Preview and click the ellipse.
4. Press **S** to save editable JSON and **E** to export a Player scene. Each creates a new numbered file in the working directory. The two extensions use independent counters. Check the status bar for the path.

## Connect a button to an animation

Open Ball in Studio and select the orange rectangle. Press **0** to clear its reset action, then **6** and click the ball. In preview, clicking the rectangle now pauses the ball. Click the ball itself to resume. Press **Esc** before selecting a target to cancel a pending assignment.

### Control two animations with one click

Open `.\Studio.cmd examples\duet.json` and press Space. The blue button pauses both circles. The yellow button restarts them together. Its source uses `"on_click":"reset coral; reset mint; play coral; play mint"`. Compose actions in Studio or edit the [source JSON](examples/duet.json). Use up to 16 motion commands. The Player executes them in order before advancing time. Collection remains a standalone action. Use the updated Player for multi-action exports.

To make a restart button, open Ball in edit mode, select the orange rectangle and press **Shift+5**. Click the ball. The button now runs reset followed by play. Press Space and click the rectangle to see the ball restart immediately. Use Ctrl+Z in edit mode to undo just the last addition.

## Studio controls

On Windows, use **File**, **Edit**, **Shape**, **Motion**, **Action** and **Playback** above the stage. Commands with an ellipsis wait for a target click or a right-drag. Press Esc to cancel before choosing the target. Opening a native menu suspends the preview clock until the menu closes. Editing commands are ignored during preview. Choose **Playback → Preview or edit** to return to the editor. The standalone Player has no authoring menus.

Use the number row for keyboard shortcuts. Select a shape before changing its properties.

| Studio control | Effect |
| --- | --- |
| Click and drag | Select and move the topmost object. |
| Tab, Shift+Tab | Cycle through all layers, including covered and offstage shapes. Tab starts at the front and moves toward the back. Shift+Tab reverses the order. |
| Home | Center the selected shape on stage, including covered or offstage layers. |
| Shift+arrow | Move the selected layer by one pixel. Unmodified Left and Right still adjust timing. |
| X, V | Add a diamond or a five-point star. |
| 1, 2, 3 | Add a rectangle, ellipse or triangle. |
| Ctrl+Left, Ctrl+Right | Decrease or increase width by ten pixels. |
| Ctrl+Up, Ctrl+Down | Decrease or increase height by ten pixels. |
| + and - on the number row | Adjust both dimensions. |
| D, Page Up, Page Down | Duplicate, move forward one layer or move backward one layer. |
| I, O | In edit mode choose the selected fill or stage background with the Windows color dialog. |
| H | Cycle the stage background, even with no selection. Undo restores custom colors. |
| C, Delete | Cycle colors or delete the selection. Deletion cannot break another action. |
| Q, Shift+Q | Bind or append reverse. Click an animated target to choose it. |
| 4, 5, 6, 7 | Choose toggle, play, pause or reset, respectively. Then click an animated target. |
| Shift+4, Shift+5, Shift+6, Shift+7 | Append toggle, play, pause or reset to an existing motion program. Click the animated target. Esc cancels. |
| 0 | Clear the entire click program. Undo restores all its actions. |
| P, U | Choose a parent with the next click or detach the selected child. |
| Ctrl+N | Start an empty project. Save changes and exit preview first. |
| Ctrl+B | Save the paused or finished preview as a new BMP on Windows. Requires a wgpu adapter. |
| Ctrl+O | Open an existing JSON source on Windows. Leave preview and save changes first. |
| Shift+S, Shift+E | Choose a new name and folder for editable JSON or compiled Player output on Windows. |
| S, E | Save editable JSON or export a compiled `.vplay` file. |
| T | Cycle the collection time limit through 5, 10, 30 and 60 seconds, then off. A custom limit switches off first. |
| W | Cycle the selected action through available arrow keys and then clear its binding. In preview an arrow runs that action. |
| G | Add or remove collection. Other actions are protected. Use G before A on a new target. |
| M | Switch the selected motion between smooth and linear interpolation. |
| A | Add a round trip and, if no action exists, a self-toggle. On animated objects, toggle autoplay. |
| 8, 9 | Decrease or increase the relative duration of the leg leading to the selected destination. |
| Shift+8, Shift+9 | Decrease or increase the return leg weight. |
| J, L | Select the previous or next destination. The gold handle marks the current destination. Centering or nudging the layer keeps that destination selected. Esc returns to the last one. |
| Right-drag, ← and → | Move the chosen destination of the animated object's center. The last destination is active by default. Adjust the full period by 100 ms. |
| K, then right-drag | Append a destination to the selected animation. Esc cancels before the drag. |
| Backspace | Remove the last extra destination. The first destination stays. |
| Space | Switch between edit and preview. Each switch resets playback. |
| B | In preview, choose Playback → Inspect from start to reset the scene and pause at zero. R resets and plays. |
| F / N | In Studio preview, pause or resume with F. N advances 100 ms and stays paused unless the round ends first. Scene clicks are ignored while paused. |
| Ctrl+Z, Ctrl+Y | Undo and redo up to 50 edits. One drag counts as a single edit. |

To vary speed in Orbit, select the probe, press **J** to choose the second destination, then **9** once and **Shift+9** once. The four legs now have weights 1, 2, 1 and 2. Their durations are 800, 1600, 800 and 1600 ms. The full loop remains 4800 ms. Press Space, then B and tap N eight times. The probe should reach its first destination at exactly 800 ms. Left and Right change that total while retaining the proportions. Each weight ranges from 1 to 100. Use a matching Player for exports with custom timing.

For overlapping objects, choose **Edit → Select next layer** or **Select previous layer**. The status bar shows the layer number (1 is the back), total layer count, stage position and object ID. Offstage means the bounding box is entirely outside the stage. Cycling wraps without changing drawing order or undo history. A new pointer click still selects the topmost hit. To recover a lost object, cycle to its ID, then choose **Edit → Center on stage**. Shift+arrow moves it without changing the layer order. Children follow their parent. Moves that would exceed the local coordinate range are rejected.

Use **File → Save source as...** or **Export as...** to choose a new path. Omit the extension to append .json or .vplay automatically. Existing files are protected. Use a new name for each revision. Named copies leave S and E writing numbered drafts in the working directory. Reopen the saved JSON to start a new session under its recovery key.

An asterisk indicates changes since the last source save. Closing an edited project asks whether to discard. Choose No to return and save with S. Exporting does not mark the source as saved. To reopen files, drag the JSON onto Studio.cmd or a .vplay onto Player.cmd.

## Recover after interruption

Studio snapshots the first unsaved change and checks for changed content at intervals of at least two seconds. It keeps up to two snapshots per active session. Saving, undoing to the saved state or closing normally ends the current recovery session.

Run `.\Studio.cmd --recover examples\ball.json` with the original path spelling and working directory. For the built-in demo, use `.\Studio.cmd --recover`. Recovery is explicit. Studio checks interrupted sessions for the newest valid snapshot of this project. Save the recovered document with S to create a new JSON file. Earlier interrupted sessions remain available for retry. A crash can lose the most recent changes. Recovery requires writable local storage. Keep `.vetorim-recovery` private.

## Command line

```powershell
.\Studio.cmd examples\empty.json
.\target\debug\vetorim-cli.exe check examples\ball.json
.\target\debug\vetorim-cli.exe build examples\ball.json ball.vplay
.\Player.cmd ball.vplay
```

Build refuses to overwrite existing files. A .vplay is JSON with compiled instructions and needs Player to run. The embedded Player demo uses examples/lake.vplay. When updating a bundled scene, compile to a fresh path and compare behavior before replacing the example export. Existing saved projects keep their own IDs. Use the example filenames from the same revision as the applications.

## Create a project without opening a window

Run these commands after the workspace build. They create a game from an empty scene, reopen it to change one color, compile it and play through a round in simulated time. Choose fresh output names on subsequent runs.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\catch.recipe draft-catch.json
.\target\debug\vetorim-studio.exe --edit draft-catch.json examples\recolor.recipe draft-edited.json
.\target\debug\vetorim-cli.exe build draft-edited.json catch.vplay
.\target\debug\vetorim-player.exe --replay catch.vplay examples\catch.replay
```

Expect five assertions. Open the edited project with `.\Studio.cmd draft-edited.json` or play it with `.\Player.cmd catch.vplay`. To build an interactive animation, substitute [signal.recipe](examples/signal.recipe) and [signal.replay](examples/signal.replay) and choose new output names. See the [recipe reference](docs/rag/guide.md). Edits use the same controls as Studio. An invalid command stops the recipe before saving. The output must be a new file ending in `.json`.

## Connect layers by ID

The [Relay recipe](examples/relay.recipe) starts from an empty scene. It uses `parent-id carrier` to attach a circle to a rectangle without changing the circle's stage position. A separate triangle uses `bind-id reset carrier` and `then-id play carrier` to restart motion. Click the moving circle to pause its parent. Click the triangle again to restart. Check the result with [Relay replay](examples/relay.replay).

These commands resolve an exact, case-sensitive ID even if a layer is covered or offstage. Runtime clicks still use the visible scene.

## Rename a layer

Use `select-id probe` and then `rename satellite` on separate recipe lines. Studio updates parent links and click instructions across the scene. Choose a unique, case-sensitive ID with 1–64 ASCII letters, digits or underscores. Update external replay commands separately. See [Rename](examples/rename.recipe) applied to [Orbit](examples/orbit.json) and its [matching replay](examples/rename.replay).

## Start an animation on click

The [Launch recipe](examples/launch.recipe) starts from an empty stage. It sets `period 2500` for a full loop and `autoplay off` so the beacon waits for a click. The weights 1, 2, 1 and 1 give the four legs 500, 1000, 500 and 500 ms. Use a new output path for each run.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\launch.recipe launch.json
.\target\debug\vetorim-cli.exe build launch.json launch.vplay
.\target\debug\vetorim-player.exe --replay launch.vplay examples\launch.replay
.\target\debug\vetorim-player.exe launch.vplay
```

Click the mint circle to start. Click it again to pause or resume. Press R to reset and wait for another click. The [replay](examples/launch.replay) checks eight positions. On an animated selection, `period` accepts whole milliseconds from 100 through 3600000. Use `autoplay on` to start immediately. Changing autoplay preserves the click program.

## macOS, Debian and Ubuntu

Native testing on macOS (Apple Silicon and Intel), Debian and Ubuntu is a project priority. Experimental Linux Studio and Player windows for X11 or XWayland and Vulkan passed cross-compilation. Linux Studio uses keyboard and mouse controls. Press S and E for numbered drafts and exports. If prompted on close, Esc returns to editing and Shift+F12 discards unsaved work. Native menus and file and color dialogs are Windows-only. Native graphics checks are pending. See [Linux checks](docs/platforms.md). Studio recipes, the CLI and headless Player can be tested independently of a window system. With Rust, a native linker and Python 3 installed, run the following command from the repository root.

```sh
python3 -B tests/desktop.py
```

See the [desktop test matrix](docs/platforms.md) for evidence, limitations, replay syntax and the remaining native checks.

## Development and verification

This Rust 2024 workspace was tested with Rust 1.99.1 on Windows x64 MSVC. Studio and Player prefer wgpu for the 900 × 540 Windows stage. Lyon tessellates the shapes. Changed stages are copied back to a GDI buffer for editor overlays and window presentation. Paused or unchanged stages reuse the last image while editor controls continue to update. This transfer can affect performance. The console reports the selected adapter or fallback. For a GDI-only session, set `$env:VETORIM_RENDERER = "gdi"` in PowerShell before launching. Set `$env:VETORIM_RENDERER = "auto"` to restore automatic selection. Run `python -B tests/graphics.py` for optional native graphics checks on Windows. On Linux use `python3 -B tests/graphics.py` with X11 or XWayland. See [graphics checks](docs/platforms.md) for details. The timeline supports relative durations. WebAssembly playback is planned. See the [architecture](docs/architecture.md) and [development log](docs/development.md).

After the initial build, run `python -B tests/validate.py` with Python 3.9 or later, rustfmt, Clippy and cached dependencies. This runs the following checks offline.

```powershell
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --workspace
cargo test --locked --workspace --lib --bins --tests
python -B tests/verify.py
python -B tests/retrieval.py
```

Use `cargo test -p vetorim-studio` for focused iteration. **Status.cmd** displays the log, recent writes and separate results for workspace checks, the source ZIP and the authoring kit every five seconds. It does not start agents or read chat activity.

## Make a portable Windows folder

After building the workspace, run the following command in PowerShell from the project root. Use a new folder name each time.

```powershell
.\target\debug\vetorim-player.exe --bundle examples\fireflies.vplay target\Fireflies
```

Open `target\Fireflies` and double-click **Play.exe**. Keep its name and the adjacent **project.vplay** together when copying the folder. The executable is a copy of the Player used to create it. It needs a compatible Windows environment. This local preview creates no installer and does not publish anything. If a write fails, treat the folder as incomplete and retry with a new name.

To test playback from the project root without a window, run `.\target\Fireflies\Play.exe --replay examples\fireflies.replay`. Expect 14 passing assertions. An explicit scene argument overrides the neighboring project. The standard `vetorim-player.exe` still opens Lake when started without arguments.

## Make an experimental Linux folder

After building on Linux, run these commands from the project root with a new output folder.

```sh
./target/debug/vetorim-player --bundle examples/orbit.vplay target/Orbit
./target/Orbit/Play --replay examples/orbit.replay
./target/Orbit/Play
```

Keep `Play` and `project.vplay` together. Preserve the executable bit and the exact names. The launcher needs a compatible Linux system. Visible playback additionally requires X11 or XWayland and Vulkan. This path is cross-checked only. Run `python3 -B tests/bundle.py` on Linux after a native debug build to verify both relocation and explicit scene overrides.

## Verify a standalone project

Use the Player executable from the same build as the compiler. In a new folder, place `vetorim-player.exe` from `target\debug` beside the exported scene and run `.\vetorim-player.exe catch.vplay`. A replay file is optional for interactive use. The Studio source JSON and CLI are unnecessary for playback. Keep the editable project separately.

For an offline rebuild with fresh artifacts, run `python -B tests/clean.py` after the first successful workspace build. See [desktop verification](docs/platforms.md) for prerequisites and limitations.

## Check rendered frames

On Windows run `.\target\debug\vetorim-player.exe --replay examples\orbit.vplay examples\orbit-pixels.replay` after building. The Player checks ten pixels as the probe moves, pauses and restarts. See [desktop verification](docs/platforms.md) for the Fireflies game and the adapter requirements.

## Exact colors

Select a shape and press **I** to choose its fill. Press **O** to choose the background with or without a selection. The Windows color picker starts at the current RGB value. Confirm to apply one change or cancel to keep the current color. Custom swatches in the dialog are temporary.

Use **Shape → Cycle background** or **H** for the stage and **C** for the selected shape. For an exact palette, [Dusk](examples/dusk.recipe) uses `background 21193F` and `fill FFB463`. Give each command six hexadecimal digits. In a recipe, `#` starts a comment. Studio adds the prefix when saving JSON.

```powershell
.\target\debug\vetorim-studio.exe --edit examples\empty.json examples\dusk.recipe dusk.json
.\target\debug\vetorim-cli.exe build dusk.json dusk.vplay
.\target\debug\vetorim-player.exe --replay dusk.vplay examples\dusk-pixels.replay
```

The pixel check requires a working wgpu backend. Windows is verified. The [Linux Vulkan path](docs/platforms.md) has been cross-checked but still needs native validation. Use fresh output paths.

## AI-assisted authoring

The [scene reference](docs/rag/guide.md) supplies the retrieval passages. The [JSONL corpus](docs/rag/vetorim-v1.jsonl) contains one record per topic or small example with id, version, source, title and text. Filter by version and retain the source when indexing. The included lexical search uses the Python standard library. It does not require an embedding service or training.

```powershell
python docs/rag/search.py "how to animate and pause on click"
python docs/rag/search.py --jsonl docs/rag/vetorim-v1.jsonl
```

The second command regenerates the corpus. Search for Rewind, Pace, Beacon, Skiff, Rush, Compass, Catch, Signal, Launch, Relay, Tempo, Detour or Rename to retrieve a tested workflow. Each workflow names its base JSON and includes both an editable recipe and a Player replay. Use the two code blocks as separate UTF-8 files. Run `python -B tests/retrieval.py` to verify all thirteen workflows directly from the JSONL corpus offline. The runner uses a temporary directory and the local Cargo cache.

Try this prompt with a coding agent.

> Read the Vetorim v1 sections on shapes, motion and clicks. Make a circle travel across the stage and add a button that pauses it. Save a new JSON file, validate it with vetorim-cli check and compile a fresh .vplay. Report the output paths, expected behavior and checks performed.

Read [AGENTS.md](AGENTS.md) before contributing. All repository content, including comments and project records, uses English.
