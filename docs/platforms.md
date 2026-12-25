# Desktop verification

Windows is the current product target. Native macOS, Debian and Ubuntu runs are deferred until the shared graphics path is ready. Studio recipes, the CLI and headless Player provide an earlier smoke test when needed.

## Evidence recorded on 2026-12-25

| Platform | Rust target | Workspace check | Native execution | Window |
| --- | --- | --- | --- | --- |
| Windows x64 | x86_64-pc-windows-msvc | Passed | Fresh exports passed 14 Fireflies, 10 Balloon, 9 Orbit, 8 Duet, 5 Catch, 4 Signal, 3 Restart, 4 Detour, 6 Tempo, 8 Launch, 6 Rename, 6 Relay, 9 Compass, 18 Rush, 6 Skiff, 6 Beacon, 10 Pace and 10 Rewind assertions | GPU and GDI pixel and hidden-window tests passed |
| macOS Apple Silicon | aarch64-apple-darwin | Passed from Windows | Pending | Unavailable |
| macOS Intel | x86_64-apple-darwin | Passed from Windows | Pending | Unavailable |
| Debian x86-64 | x86_64-unknown-linux-gnu | Shared GNU target passed from Windows | Pending | Experimental Studio and Player, unverified |
| Ubuntu x86-64 | x86_64-unknown-linux-gnu | Shared GNU target passed from Windows | Pending | Experimental Studio and Player, unverified |

The cross-check command was `cargo check --locked --offline --workspace --all-targets --target TARGET` with Rust 1.99.1. It checks the Rust sources for the chosen target. It does not link, run or exercise the graphical backend. The GNU target is one check shared by both distributions. WebAssembly is separate and unverified.

## Native graphics runner

After building, run `python -B tests/graphics.py` on Windows or `python3 -B tests/graphics.py` on Linux with DISPLAY set. This opt-in check runs native renderer and Player tests serially. It requires the expected passing test names and adapter diagnostics even when Cargo exits successfully. It rejects unsupported hosts, missing tests and missing adapter evidence. Each subprocess has a 180-second limit. Use `python -B tests/test_graphics.py` for device-free runner checks.

Record the reported device name, type and backend. A CPU adapter can pass pixel checks. Only an actual hardware adapter provides evidence of GPU use. A hidden-window pass cannot establish visible presentation. The default tests/desktop.py command still runs without a display.

## Linux offscreen graphics

The GNU/Linux x86-64 cross-check includes the Vulkan renderer and Player pixel assertions. Run these commands from the repository on Debian or Ubuntu with a working Vulkan adapter. Record the reported device type and backend. A software adapter does not establish hardware acceleration. Native execution and Linux window presentation remain unverified.

```sh
cargo build --locked --workspace
cargo test --locked -p vetorim-render --lib gpu:: -- --include-ignored --nocapture --test-threads=1
cargo test --locked -p vetorim-player rendered_projects -- --ignored --nocapture
./target/debug/vetorim-player --replay examples/orbit.vplay examples/orbit-pixels.replay
./target/debug/vetorim-player --replay examples/fireflies.vplay examples/fireflies-pixels.replay
```

Replays without pixel assertions do not initialize wgpu. The experimental Linux desktop host uses X11 or XWayland for presentation. It requires an active DISPLAY, XKB detectable repeat, the fixed X11 font, a Vulkan adapter and a 24-bit TrueColor root visual with little-endian 32-bit BGRX storage. A Wayland-only session without XWayland is unsupported. Studio uses pointer input and keyboard shortcuts without native menus or file and color dialogs. The first keysym in the base keyboard group determines shortcuts. Use a layout with ASCII letters and digits on the unshifted row. The fixed-width status strip shows up to 120 ASCII characters and substitutes separators for other characters.

Run `cargo test --locked -p vetorim-render hidden_studio_window -- --ignored --nocapture` with X11, Vulkan and 2, Escape and F12 available in the base keyboard group. This optional four-frame test sends an edit and close together, rejects Ctrl+Shift+F12 and Alt+Shift+F12, cancels and then explicitly discards a simulated change. It writes no project files.

For manual verification run `./target/debug/vetorim-studio examples/empty.json` from a writable checkout. Press 2, G and A. Move the ellipse by left-dragging and its destination by right-dragging. Press Space, click the moving target, restart with R, then return to editing with Space. Request close and press Esc to keep the project. Press E for a numbered .vplay export and S for a numbered .json draft. Confirm a clean close, then reopen both outputs separately. On a disposable edit only, test Shift+F12 at the unsaved changes prompt. A repeated close request alone must never discard edits. Shift+F12 ignores the conventional Caps Lock and Num Lock toggles (Lock and Mod2). Additional modifiers or pressed mouse buttons block discard.

With an active X11 display, run `cargo test --locked -p vetorim-render hidden_player_window -- --ignored --nocapture`. The test keeps its own window unmapped. It reads the backing pixmap, checks the stage, status strip and a gold motion handle over a reused stage and sends synthetic events only to its own window. It needs Space and R in the base keyboard group. It does not verify visible presentation or a physical keyboard.

After the pixel checks, run `./target/debug/vetorim-player examples/orbit.vplay`. Verify the 900 × 540 stage, status strip and absence of seams across image strips. Click the lens, pause with Space, hold Space to check repeat suppression, release and resume. Press R and close the window. Repeat with `examples/fireflies.vplay`, checking the score and victory. Record any font, adapter, keyboard mapping or visual-layout error. These native checks are pending.

## Linux bundle checks

After a native `cargo build --locked --workspace`, run `python3 -B tests/bundle.py`. Both the destination and temporary filesystem must allow executable files. The script uses only temporary output folders. It runs relocated Fireflies and Orbit launchers with their adjacent scenes and verifies explicit overrides without opening a window. Native Linux bundle checks are pending.

## Windows graphics

The explicit Windows test `cargo test --locked -p vetorim-render --lib stage_pixels -- --ignored --nocapture` passed on an NVIDIA GeForce RTX 3080 discrete GPU via Vulkan. It checks clipping, paint order, three shape types, color channels, row padding and clearing the following frame. This adapter-dependent test runs separately from the quick suite. For the full renderer suite run `cargo test --locked -p vetorim-render --lib -- --include-ignored --nocapture --test-threads=1`. It also checks top-down transfer, path overlays, the hidden window loop and same-frame fallback after a synthetic geometry failure. The cached_stage test requires one GPU draw for 20 identical stage requests. The local_mesh_reuse test in vetorim-vector compares moving and recolored geometry against fresh tessellation and checks that two unchanged shapes require only two mesh builds over 20 frames. These counts do not measure display frame rate. The hidden-window menu test checks the client dimensions, menu command routing and release on close. Physical display output, manual menu use and device loss require separate testing.

### Check rendered examples

Run the following commands after building on Windows. The Player requests a wgpu adapter only when a valid pixel check needs a frame. It reports the adapter and tests the stage before editor overlays and screen transfer. A software adapter is possible. Check the reported device type before claiming hardware acceleration.

```powershell
.\target\debug\vetorim-player.exe --replay examples\orbit.vplay examples\orbit-pixels.replay
.\target\debug\vetorim-player.exe --replay examples\fireflies.vplay examples\fireflies-pixels.replay
cargo test --locked -p vetorim-player --bins rendered_projects -- --ignored --nocapture
```

Orbit checks ten pixels across nested motion, a click and restart. Fireflies checks six pixels and the score after collection. Both passed on the RTX 3080 via Vulkan. The explicit test also verifies a deliberately incorrect color is reported with a line number. These checks require a working wgpu adapter, even when GDI is selected for windows.

## Studio frame capture

The Windows graphics suite requires `tests::capture_stage`. It selects a temporary destination through an injected choice and renders a paused preview after ten 100 ms steps. It checks the resulting bitmap at the expected object position, its former location and a vertically reflected location. This exercises offscreen wgpu output independently of the native file dialog.

## Studio and Player parity

Run `cargo test --locked --offline -p vetorim-studio preview_replay` and `python -B tests/desktop.py` with cached dependencies. The first runs 18 Rush , 10 Pace and 10 Rewind assertions against Studio preview after applying the recipes. The second tests the same scripts against fresh CLI exports in Player. Studio also checks editing state after preview. Replay commands advance the clock explicitly. Separate input tests exercise nonzero frame intervals on pause, resume, restart and deadline boundaries. This checks logical playback. It does not measure visible presentation or physical input latency.

## Experimental Linux authoring kit

On x86-64 Debian or Ubuntu, use a native x86_64-unknown-linux-gnu Rust toolchain with cached Cargo dependencies. From the repository root run `python3 -B tests/preview.py target/LinuxKit` with a fresh destination on a filesystem that allows execution. Use `--graphics` with a working Vulkan adapter. The script runs logical tests without opening windows. See [Linux kit instructions](author-kit-linux.md). Both native Linux kit runs and visible windows remain unverified. Host selection and kit paths are tested on Windows using simulated compiler descriptions.

## Windows authoring kit

From the workspace root, run `python -B tests/preview.py target/AuthorKit` with a fresh destination and a populated Cargo cache. The runner builds offline and copies only explicitly named files. It reconstructs Rush and Pace from packaged inputs, edits a separate copy of each source and runs both edited exports and standalone launchers from an unrelated working directory. It checks the retrieval corpus and exact file inventory. A failure may leave a partial folder. Use another fresh destination for retries. See [the kit guide](author-kit.md).

To include offscreen graphics checks run `python -B tests/preview.py --graphics target/KitWithGraphics` with a fresh destination. Both copied launchers must report an adapter and pass their exact assertion counts. Rush checks 22 pixels and four game states. Pace checks seven pixels. The same run checks new BMP captures against freshly compiled Rush and Rewind scenes, including their headers, color channels, row order, input changes and refusal to overwrite. An intentionally wrong color in a temporary replay must produce the expected mismatch. This does not verify visible presentation. The default kit build skips adapter initialization.

## Isolated source snapshot

Follow [the source walkthrough](../START.md). The local builder takes a fixed list of source inputs and compares every archived entry against that snapshot before checking an extracted workspace. The archive contains no Cargo registry cache or native application binaries. Source validation requires a locally populated native cache. Record native results separately from the builder's own host.

## Clean build and standalone playback

On Windows x64 with Rust, the MSVC linker, Python 3.9 or later, a populated Cargo registry cache and writable temporary storage, run `python -B tests/clean.py`. Use a temporary path without curly braces because Cargo expands build directory templates. The script copies only the listed sources, manifests, lockfile, shader and example inputs to a new temporary tree. It uses a locked offline debug build without incremental compilation or debug symbols. The build timeout is 180 seconds. Each execution has a 15-second timeout.

For a native headless check on Debian, Ubuntu or macOS use `python3 -B tests/clean.py` with a native Rust toolchain, system linker, populated Cargo cache and writable temporary filesystem that permits execution. The runner copies the mode of each newly built executable and checks execution access before and after relocation. Ordinary examples remain data files. These hosts still need native verification. This check does not require a graphics adapter or display.

The native desktop runner compares the Rush source and export inspection reports and checks its six targets and six-second limit. The authoring kit compares the Rush and Pace reports.

The script compares five bundled exports byte for byte with freshly compiled JSON, allowing checkout line endings and surrounding JSON whitespace, runs Studio recipes for Catch and Signal, reopens and recolors each, and checks the original source. The CLI builds new exports. Each playback folder contains only the copied Player executable, a scene and its test replay. The test also verifies failure with a missing scene. Temporary files are discarded after the run.

The Windows x64 run on 2026-12-25 built in 32.0 seconds on the final verification run. Five bundled exports matched fresh compilation. Catch passed five assertions and Signal passed four.

This tests source completeness and playback on the existing host. It does not establish that the host has no system prerequisites, that a registry can be reached, or that window rendering works on a clean OS. The temporary tree is outside the checkout when the system temporary directory is outside it.

## Windows bundle checks

After the default workspace build run `python -B tests/bundle.py`. This test creates local Fireflies and Orbit folders and copies their files into new directories. It checks missing input, uncompiled source, existing directories, missing sidecars and a misleading file in the working directory. Fireflies passed 14 assertions and Orbit passed nine. Each copy also passed eight assertions with an explicit Duet scene. A headless replay verifies project resolution. Explorer double-click and another machine remain manual checks.

## Native smoke test

From the root of a clean checkout with Rust, a native linker, Python 3.9 or later and access to the locked crates, run `python3 -B tests/desktop.py` on Unix or `python -B tests/desktop.py` on Windows. The script prints the platform and compiler, targets the compiler host explicitly, builds the workspace, checks Fireflies, compiles a fresh game in a temporary folder and runs the actual Player. It expects failures for missing input, a missing replay and an attempted overwrite. It also drives Studio from an empty scene through Catch and Signal recipes, reopens and edits the projects, checks that existing sources remain intact, compiles both and verifies five and four playback assertions respectively. One edit replaces the Signal pause action with reset followed by play. Another changes the middle destination of Orbit with detour.recipe and checks all three stops and the return in the exported scene. Tempo assigns relative motion durations to Orbit and checks all destinations, pause, return and restart. Invalid recipe commands must leave no output. It never publishes the report. Run `cargo test --locked --workspace --lib --bins --tests` separately for the broader suite.

To reproduce gameplay without Python, use the following command.

```sh
cargo run --locked -p vetorim-player -- --replay examples/fireflies.vplay examples/fireflies.replay
```

Expect 14 passing assertions for Fireflies. The native script also builds Balloon and verifies 10 assertions with `examples/balloon.replay`, then 9 more on a fresh Orbit export using `examples/orbit.replay`. This result covers gameplay, not rendering or OS input.

## Replay contract

Supply a UTF-8 file of at most 64 KiB. Each line has one command. Blank lines and comments starting with `#` are ignored. Only `advance` moves time. The first invalid command or failed expectation stops the run with a nonzero exit code. Include at least one assertion.

| Command | Behavior |
| --- | --- |
| `advance 150` | Advance 150 simulated milliseconds without waiting. Use an unsigned 32-bit integer. |
| `click 67 118` | Click stage coordinates. X ranges from 0 to 899 and Y from 0 to 539. |
| `press left` | Activate a bound arrow once. Other directions are up, right and down. |
| `space` | Toggle pause. Clicks and elapsed time are ignored while paused. |
| `restart` | Restore the initial scene, clear the score and resume playback. |
| `position badge 174 298` | Assert the top left of an uncollected object in stage coordinates, including motion and all parent offsets. Coordinates are signed 32-bit integers. Offstage positions are valid. |
| `pixel 67 118 FFCF43` | Windows or experimental Linux Vulkan. Check a stage pixel at integer x and y, followed by six RGB hex digits without a hash. Consecutive checks share the same frame until an input or time command. Limit 64 rendered frames per replay. |
| `score 1 6` | Assert one target collected out of six. |
| `remaining 500` | Assert the exact milliseconds left in a timed round. Untimed scenes fail this assertion. |
| `timeout true` | Assert whether the deadline has ended the round. |
| `won false` | Assert the victory flag. Use true or false. |

## Windows input checks

Run `cargo test --locked -p vetorim-render native_menu_dispatch` and `cargo test --locked -p vetorim-studio playback_shortcuts`. The first uses a hidden window with a test menu. It interleaves queued keyboard messages, repeated keys and synchronous commands from the Playback submenu. It checks event order, suppression of repeats, menu timing and cleanup. The second checks the actual Studio menu labels and bindings. Neither test drives a physical keyboard or opens a visible popup.

## Windows save dialog checklist

Open a scene, make an edit and cancel Shift+S. Check the dirty indicator. Export with Shift+E to a new folder using a Unicode name without extension. Confirm that .vplay was added and the source remains dirty. Save with Shift+S to a different name. Check that the .json reopens in Studio. Try the same path again and verify the original bytes are untouched. Press S to confirm the next numbered draft is in the original working directory. Automated tests simulate the dialog and perform real temporary file writes.

## Windows color dialog checklist

In Studio edit mode press O on an empty stage. Set red to 33, green to 25 and blue to 63. Confirm and check #21193F. Add an ellipse, release the mouse and press I. Set RGB to 255, 180 and 99. Confirm and check #FFB463. Reopen the picker, check the initial channels and cancel. Undo should restore the original ellipse color. Redo should restore the chosen fill. Check that preview ignores both commands. Automated tests use a simulated dialog response.

## Native graphics checklist

For each platform, record OS version, architecture, graphics adapter, backend, revision and observed results. Verify opening Studio, editing and saving a scene, close cancellation, recovery, DPI scaling, target selection, playback, pause and restart. Compare the same game in Studio and Player. A passing replay alone is insufficient to mark a window as supported.

## Local verification activity

Run Status.cmd on Windows or `python3 -B tests/status.py --watch` on Linux. The panel refreshes every five seconds. Each row shows the latest reported step and its local timestamp. RUNNING LOCALLY requires a running report and a busy task lock. An abandoned report has no confirmed active worker. A passed result describes that run only. Editing, reviews and chat activity are outside the panel's scope. Run `python -B tests/test_activity.py` to probe lock handling in a temporary folder.
