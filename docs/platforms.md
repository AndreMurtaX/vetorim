# Desktop verification

## Primary Mac mini check

Use a trusted checkout on an Apple Silicon Mac with a logged-in desktop, native Python 3.10 or newer, Rust, Node.js, Google Chrome and Safari with remote automation already enabled. Run `python3 -B -u tests/mac_mini.py` at the repository root. The first Cargo fetch may require network access. The runner leaves system and Safari settings unchanged.

The [verifier](../tests/mac_mini.py) checks native tests, 27 replays, Metal, hidden AppKit windows, a temporary Mac kit, Ember Run tests and 21 offscreen captures. It checks Chrome and both Safari replays and original exports against fresh Mac exports. It checks capture presence and BMP headers. Inspect the gallery separately for visual quality. Keep the terminal output and the new target/physical-mac-* folder. Only a zero exit with every check true is a pass. A missing prerequisite or incomplete report is not a pass. Physical audio and visible interaction remain separate checks.

For MAC01-R1, keep the new target/safari-views-* directory with the physical report. The verifier needs space for a 1000 by 684 browser viewport at the default font size. A scaled stage fails the visual check. The verifier uses the built-in macOS ColorSync tools and leaves the monitor profile unchanged.

From Windows, use `python -B tests/mac_mini.py --ssh my-mac` with an existing trusted SSH alias. For [VerifyMac.cmd](../VerifyMac.cmd), put only that alias in the local ignored target/mac-host.txt file. The SSH account must resolve native python3 in its noninteractive shell. Only run this on reviewed local sources. The client transfers a source inventory ZIP over SSH, checks the digest before extraction and runs the same suite in a temporary directory. Remote captures are temporary. The client keeps stdout, the SSH exit code and a report only for verified passes under target/mac-client-*. Diagnostics on stderr appear in the terminal. The local and remote source fingerprints must match. No private network information belongs in the repository.

Windows and Ubuntu continue on pushes to main. Use Run workflow on main in [Vetorim browser checks](https://github.com/AndreMurtaX/vetorim/actions/workflows/vs67.yml) for a complementary hosted Mac comparison, including the 48 Windows digests. A skipped hosted job gives no evidence of a physical Mac pass. Keep the two verdicts separate.

Windows is the current product target. VS132 passed native headless checks on Windows x64 (438 Rust tests), Ubuntu 26.04 x86-64 (402) and macOS 27.3.1 Apple Silicon (401). All three reports matched the same 27 named replays and 268 expected assertions. Intel Mac and Debian runs remain pending.

The 2026-12-26 reports share input fingerprint 5d65070e13bd309f5f1a077d71368ab8a44da97d1e453336f0da6f11cad9e6df. Windows and Ubuntu used Rust 1.99.1. macOS used Rust 1.100.1. The reports record aggregate test counts and per-replay assertion counts. They do not list individual Rust tests or verify graphics, audio output, visible interaction or browsers.

## Native verification report

From a source checkout with a populated Cargo cache, run `python3 -B tests/native.py target/native-run.json` on Debian, Ubuntu or macOS. Use Python 3.10 or later on Linux. On Windows x64 use `python -B tests/native.py --graphics target/windows-run.json`. Choose a fresh filename every time. The dashboard uses target/native.json for progress. The runner checks the OS architecture and both Rust host triples before running native tests and the 27 desktop replays offline. The N8 runner expects 268 assertions. It builds Starlock and Controls from Studio recipes, uses Studio --project to pair their drawings with typed controllers in temporary .vproj folders in VS41 and reopens them through the CLI. Bytecode and all three web files must match explicit scene and script exports. ControlsInput replays inherited button states separately. File comparison does not demonstrate browser rendering. On Linux, add --graphics only with X11 or XWayland and Vulkan. On macOS, --graphics requires a Metal GPU and access to an active desktop session for hidden AppKit windows.

The report records the OS version, Linux distribution where applicable, Rust release, host, quick test count and exact per-project assertion counts. The input fingerprint hashes the sorted source inventory under apps, crates, examples and tests plus Cargo.toml and Cargo.lock. Each entry contributes its ASCII relative name, a NUL byte and its binary SHA-256 digest. File bytes include line endings. The check compares inputs before and after the run. It excludes documentation, local drafts and build outputs. Compare reports only for matching input fingerprints.

A null graphics field means no graphics evidence. Otherwise inspect each package's device types and backends. CPU rendering can validate pixels without proving hardware acceleration. Visible interaction stays unverified. Reports are local observations, not signed attestations. A failing run can leave a partial file if writing fails. Check the exit code before using a report.

VS135 on 2026-12-26 passed 402 native tests on Apple Silicon and 439 on Windows x64 with identical input fingerprint ddc3eab156bc09f87e780670b6b6c58472bc0da9c5a4990de60b1a24fab1a74e. All 27 replay counts matched (268 assertions). Render, Player and Studio reported integrated Metal on the Mac and discrete Vulkan on Windows. Both hidden AppKit checks passed. That run did not exercise the portable kit or visible input.

VS138 passed 439 Windows and 403 Ubuntu tests with matching native inputs and 268 assertions across 27 replays. Separately, the Mac mini M1 kit verified 20 Metal launchers and two captures. The maintainer confirmed the shorter Controls sequence requested in chat, including clicks, arrows, Space, R and window closure. The [extended checklist](author-kit-macos.md#visible-native-input) also tests input during global pause and pressing Left immediately before R. These two variations remain unverified manually. No VS138 Mac source fingerprint or visible Studio test was supplied.

## Desktop verification evidence

The VS146 Apple Silicon job uses the same Windows job output and checkout as Ubuntu. Its native report covers Rust tests and 27 desktop replays. Look for 48 matching Windows digests, six headless Chrome verdicts on macOS and 24 matching Mac report digests. Chrome uses its ARM64 slice and temporary profiles. The hosted Mac template passes run native logic replays and browser Canvas pixel reads without requiring a Metal device. Use the separate Mac graphics checks below for Metal and hidden AppKit windows. Visible interaction requires a desktop session.

VS147 enables Safari WebDriver only on the disposable GitHub Mac. The system Safari automation window runs the same six export cases with synthetic keyboard and mouse events and Canvas reads. Look for the Safari session version, 92 passing assertions and 24 matching digests after Chrome. The Safari report uses the existing VS67 comparison command. This checks loopback HTTP playback and does not cover manual input, file URLs or the native Metal renderer.

VS148 additionally checks all six original index pages on loopback HTTP. Look for six Original Safari records with 18 file hashes and the playing, paused, playing, paused, playing sequence after launch, pause, resume, pause and restart. Starlock and Tidepost include three viewport color samples each. The original session uses the shipped Canvas defaults and no replay scripts. These checks cover the exported controls and selected visible colors separately from the deterministic VS147 suite.

The original-page control checks use DOM button activation through SafariDriver. Pointer delivery and physical input require separate desktop testing.

The maintainer confirmed that Starlock and Tidepost worked as expected in Safari on a physical Mac mini. The distributed VS148 kit contains the same 18 original export files checked in [run 16](https://github.com/AndreMurtaX/vetorim/actions/runs/52121067327/job/161342788325). This manual observation covers those two scenes only. The hosted Safari 27.2 session passed the controls but returned the page background at the first sampled location in each scene. A separate default Canvas on a blank page also failed readback. Keep the screenshot checks mandatory and record the physical and hosted results separately.

The maintainer accepted the two physical scenes for VS148 closure. The GitHub Actions limitation remains open. A failed hosted screenshot still fails the job and requires investigation on a runner with a working default Canvas.

The Ubuntu 24.04 job follows the Windows browser job. It verifies the checkout and Rust host, builds the native Linux tools, and runs the template suite with Player, Node and offscreen Vulkan. Mesa provides a software rendering option for pixel replays. The VS144 comparison requires both Windows reports and 48 matching file digests. VS145 then launches the stable Chromium snap through /snap/bin/chromium on a fresh set of exports. Look for six real browser verdicts, the Linux JSON report and 24 matching file digests. The 92 assertions include synthetic DOM events and Canvas pixel reads. Neither headless playback nor software rendering establishes visible window support or hardware acceleration.

| Platform | Rust target | Workspace check | Native execution | Window |
| --- | --- | --- | --- | --- |
| Windows x64 | x86_64-pc-windows-msvc | Passed | Fresh exports passed 14 Fireflies, 10 Balloon, 9 Orbit, 8 Duet, 5 Catch, 4 Signal, 3 Restart, 4 Detour, 6 Tempo, 5 Reroute, 6 Flyby, 8 Launch, 6 Rename, 6 Relay, 9 Compass, 18 Rush, 17 Trio, 14 Crosswind, 13 Tandem, 6 Skiff, 6 Fleet, 6 Beacon, 10 Pace, 10 Rewind, 29 Starlock, 18 Controls and 18 ControlsInput assertions | GPU and GDI pixel and hidden-window tests passed |
| macOS Apple Silicon | aarch64-apple-darwin | Passed from Windows | VS135 passed 402 tests. VS138 Metal kit passed | Hidden Player and Studio passed. Visible Controls Player confirmed manually on M1 |
| macOS Intel | x86_64-apple-darwin | Passed from Windows | Pending | Metal and AppKit pending |
| Debian x86-64 | x86_64-unknown-linux-gnu | Shared GNU target passed from Windows | Pending | Experimental Studio and Player, unverified |
| Ubuntu x86-64 | x86_64-unknown-linux-gnu | Shared GNU target passed from Windows | VS138 passed 403 headless tests on 26.04 | Experimental Studio and Player, unverified |

The cross-check command was `cargo check --locked --offline --workspace --all-targets --target TARGET` with Rust 1.99.1. It checks the Rust sources for the chosen target. It does not link, run or exercise the graphical backend. The GNU target is one check shared by both distributions. WebAssembly is separate and unverified.

## Native Apple Silicon evidence

On 2026-12-26 macOS 27.3.1 with native Rust 1.100.1 passed 374 Rust tests and 268 assertions across 27 Studio, CLI and Player replays using the VS114 source snapshot. The returned report matched every expected replay count and the archive input fingerprint af7bdd0fb5711a67dce8fb37d45fb14fa0b5532b30137141052d6dd30193c7df. An older cached serde failed initial resolution. Populating the cache with `cargo fetch --locked --target aarch64-apple-darwin` enabled the offline run. Metal, interactive windows and the relocatable kit require separate verification.

The maintainer also reported viewing exported examples on the Mac. This informal observation does not certify browser parity or native window support.

## macOS Metal verification

Run `cargo fetch --locked --target aarch64-apple-darwin` on Apple Silicon or substitute `x86_64-apple-darwin` on Intel. Then run `python3 -B tests/native.py target/metal-run.json --graphics` with a new report path. From Windows with a trusted Apple Silicon SSH alias, use `python -B tests/ubuntu.py --run --fetch --mac-host my-mac --mac-only --metal`. Add --mac-kit to this SSH command to verify the temporary kit after the source tests. The report retains the launcher and capture names. The remote temporary copy is removed on exit. Omit --mac-only to include headless Ubuntu. No Codex CLI invocation is needed.

The renderer selects only Metal through wgpu. The check requires a hardware adapter for the renderer, Player and Studio, stage and cache pixels, rendered project replays, frame captures, RGB export and track pixels. It also runs both application binaries with --check-appkit. Each creates a hidden window on its main thread with a built-in scene, checks the stage image and status, and verifies that the delegate intercepts close. It does not check a visible window or the packaged kit.

## Experimental macOS windows

In a logged-in desktop session build with `cargo build --locked --offline --workspace`. Run `target/debug/vetorim-player examples/fireflies.vplay` and `target/debug/vetorim-studio` separately. Check the 900 by 540 stage, status strip, Player clicks and Space pause. Minimize and restore without advancing the simulation by the hidden time. In Studio, try keyboard tools, drag a shape, then test Command+B on a paused preview for a numbered bitmap. Command+O uses the source browser. S and E use numbered files. With unsaved edits, close should offer Escape to return and Shift+F12 to discard. Test on a disposable draft.

AppKit displays a CPU copy of the Metal output. The fixed-size host omits native menus, dialogs, audio and the Windows toolbar. These steps are a manual checklist. Native presentation and interaction await confirmation.

## macOS command-line preview

From the source root on macOS, use Python 3 and a native Rust toolchain with a system linker and populated Cargo cache. Match the Python process architecture to the Rust host (arm64 with aarch64-apple-darwin or x86_64 with x86_64-apple-darwin). Run `python3 -B tests/preview.py target/MacKit` with a fresh destination and executable temporary storage. Add --graphics for all 20 bundled pixel replays (194 pixel comparisons, 229 assertions) and two BMP captures. Each requires a hardware Metal diagnostic. The runner checks editable scenes, logical replays and SVG gallery output for Rush, Pace, Skiff, Fleet, Trio, Crosswind and Tandem. Follow the [Terminal walkthrough](author-kit-macos.md). To check relocation and refusal to replace an existing folder, run `cargo build --locked --offline --workspace` and then `python3 -B tests/bundle.py` from the source root. The kit is a local development build. The packaged kit still needs its own native test.

## Native graphics runner

After building, run `python -B tests/graphics.py` on Windows or `python3 -B tests/graphics.py` on Linux with DISPLAY set. This opt-in check runs native renderer and Player tests serially. It requires the expected passing test names and adapter diagnostics even when Cargo exits successfully. It rejects unsupported hosts, missing tests and missing adapter evidence. Each subprocess has a 180-second limit. Use `python -B tests/test_graphics.py` for device-free runner checks.

Record the reported device name, type and backend. A CPU adapter can pass pixel checks. Only an actual hardware adapter provides evidence of GPU use. A hidden-window pass cannot establish visible presentation. The default tests/desktop.py command still runs without a display.

## Linux offscreen graphics

The GNU/Linux x86-64 cross-check includes the Vulkan renderer and Player pixel assertions. Run these commands from the repository on Debian or Ubuntu with a working Vulkan adapter. Record the reported device type and backend. A software adapter does not establish hardware acceleration. Native Vulkan rendering and Linux window presentation remain unverified.

```sh
cargo build --locked --workspace
cargo test --locked -p vetorim-render --lib gpu:: -- --include-ignored --nocapture --test-threads=1
cargo test --locked -p vetorim-player rendered_projects -- --ignored --nocapture
./target/debug/vetorim-player --replay examples/orbit.vplay examples/orbit-pixels.replay
./target/debug/vetorim-player --replay examples/fireflies.vplay examples/fireflies-pixels.replay
```

Replays without pixel assertions do not initialize wgpu. The experimental Linux desktop host uses X11 or XWayland for presentation. It requires an active DISPLAY, XKB detectable repeat, the fixed X11 font, a Vulkan adapter and a 24-bit TrueColor root visual with little-endian 32-bit BGRX storage. A Wayland-only session without XWayland is unsupported. Studio uses pointer input and keyboard shortcuts without native menus or file and color dialogs. The first keysym in the base keyboard group determines shortcuts. Use a layout with ASCII letters and digits on the unshifted row. The fixed-width status strip shows up to 120 ASCII characters and substitutes separators for other characters.

Run `cargo test --locked -p vetorim-render hidden_studio_window -- --ignored --nocapture` with X11, Vulkan and 2, Escape and F12 available in the base keyboard group. This optional four-frame test sends an edit and close together, rejects Ctrl+Shift+F12 and Alt+Shift+F12, cancels and then explicitly discards a simulated change. It writes no project files.

For a Linux color check, open a blank project and press 2 to add an ellipse. Enter I then 002ABF and Enter. Enter O then 0123DE and Enter. Verify the center and background against the inline RGB export pixel test.

For a Linux modifier check, open Orbit in Studio, select the probe and press J. On X11 keyboards with AltGr mapped to Mod5, AltGr+Shift+Backspace must leave the path untouched. Shift+Backspace alone removes the chosen point. Undo restores it. Conventional Caps Lock and Num Lock should allow the same edit. Studio ignores shortcuts while Mod1, Mod3, Mod4 or Mod5 is active.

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

The graphics suite requires `tests::capture_stage` on Windows and Linux. Windows injects a temporary destination. Linux dispatches the capture command in a temporary working folder. The test renders a paused preview after ten 100 ms steps. It checks the resulting bitmap at the expected object position, its former location and a vertically reflected location. This exercises offscreen wgpu output independently of the native file dialog.

## Studio and Player parity

Run `cargo test --locked --offline -p vetorim-studio preview_replay` and `python -B tests/desktop.py` with cached dependencies. The first command exercises Studio preview, including 18 Rush, 10 Pace and 10 Rewind assertions after applying the recipes. The second runs Player against fresh CLI exports. Its 268 checks include 29 Starlock, 18 Controls and 18 ControlsInput assertions. The VS40 Studio suite also runs 18 Controls motion, 18 Controls input and 94 Scoreboard checks. These use the same replay files as Player. They check the preview frame at each assertion and verify editing state after leaving preview. The 94 Scoreboard checks are separate from the 268 Player checks in the native report. Studio also checks editing state after preview. Replay commands advance the clock explicitly. Separate input tests exercise nonzero frame intervals on pause, resume, restart and deadline boundaries. This checks logical playback. It does not measure visible presentation or physical input latency.

## Experimental Linux authoring kit

On x86-64 Debian or Ubuntu, use a native x86_64-unknown-linux-gnu Rust toolchain with cached Cargo dependencies. From the repository root run `python3 -B tests/preview.py target/LinuxKit` with a fresh destination on a filesystem that allows execution. Use `--graphics` with a working Vulkan adapter. The script runs logical tests without opening windows. See [Linux kit instructions](author-kit-linux.md). Both native Linux kit runs and visible windows remain unverified. Host selection and kit paths are tested on Windows using simulated compiler descriptions.

## Windows authoring kit

From the workspace root, run `python -B tests/preview.py target/AuthorKit` with a fresh destination and a populated Cargo cache. The runner builds offline and copies only explicitly named files. It reconstructs Rush, Pace, Skiff, Fleet, Trio, Crosswind and Tandem from packaged inputs, edits a separate copy of each source and runs both edited exports and standalone launchers from an unrelated working directory. Each gallery image must match the reviewed SVG bytes. A separate Azure edit renames the blue balloon and verifies all five direct links, its action, the remaining source fields and 13 replay checks. A separate Lilac edit must change only the mint sail, preserve the six Fleet assertions and work through a full-stage cover. Inspect geometry and colors before revising a digest in tests/preview.py. The runner checks the retrieval corpus and exact file inventory. A failure may leave a partial folder. Use another fresh destination for retries. See [the kit guide](author-kit.md).

To include offscreen graphics checks run `python -B tests/preview.py --graphics target/KitWithGraphics` with a fresh destination. All seven copied launchers must report an adapter and pass their exact assertion counts. Tandem checks ten pixels and rejects a blue panel at the red crossing. Rush checks 22 pixels and four game states. Pace and Skiff each check seven pixels. Crosswind checks twelve pixels, three game states and a deliberate arrow mismatch. The kit also verifies automatic bindings on Rush by independently enumerating all 60 choices. Trio checks nine pixels and two game states. It rejects a replay that expects the uncollected star to vanish after victory. Fleet checks eight pixels and rejects a swapped sail color after a click. The same run checks new BMP captures against freshly compiled Rush and Rewind scenes, including their headers, color channels, row order, input changes and refusal to overwrite. An intentionally wrong color in a temporary replay must produce the expected mismatch. This does not verify visible presentation. The default kit build skips adapter initialization.

## Isolated source snapshot

Follow [the source walkthrough](../START.md). The local builder takes a fixed list of source inputs and compares every archived entry against that snapshot before checking an extracted workspace. The archive contains no Cargo registry cache or native application binaries. Source validation requires a locally populated native cache. Record native results separately from the builder's own host.

## Clean build and standalone playback

On Windows x64 with Rust, the MSVC linker, Python 3.9 or later, a populated Cargo registry cache and writable temporary storage, run `python -B tests/clean.py`. Use a temporary path without curly braces because Cargo expands build directory templates. The script copies only the listed sources, manifests, lockfile, shader and example inputs to a new temporary tree. It uses a locked offline debug build without incremental compilation or debug symbols. The build timeout is 180 seconds. Each execution has a 15-second timeout.

For a native headless check on Debian, Ubuntu or macOS use `python3 -B tests/clean.py` with a native Rust toolchain, system linker, populated Cargo cache and writable temporary filesystem that permits execution. The runner copies the mode of each newly built executable and checks execution access before and after relocation. Ordinary examples remain data files. These hosts still need native verification. This check does not require a graphics adapter or display.

The native desktop runner compares the Rush source and export inspection reports and checks its six targets and six-second limit. The authoring kit compares the Rush, Pace, Skiff, Fleet, Trio, Crosswind and Tandem reports.

The script compares five bundled exports byte for byte with freshly compiled JSON, allowing checkout line endings and surrounding JSON whitespace, runs Studio recipes for Catch and Signal, reopens and recolors each, and checks the original source. The CLI builds new exports. Each playback folder contains only the copied Player executable, a scene and its test replay. The test also verifies failure with a missing scene. Temporary files are discarded after the run.

The Windows x64 run on 2026-12-25 built in 32.0 seconds on the final verification run. Five bundled exports matched fresh compilation. Catch passed five assertions and Signal passed four.

This tests source completeness and playback on the existing host. It does not establish that the host has no system prerequisites, that a registry can be reached, or that window rendering works on a clean OS. The temporary tree is outside the checkout when the system temporary directory is outside it.

## Windows bundle checks

After the default workspace build run `python -B tests/bundle.py`. This test creates local Fireflies and Orbit folders and copies their files into new directories. It checks missing input, uncompiled source, existing directories, missing sidecars and a misleading file in the working directory. Fireflies passed 14 assertions and Orbit passed nine. Each copy also passed eight assertions with an explicit Duet scene. A headless replay verifies project resolution. Explorer double-click and another machine remain manual checks.

## Native smoke test

From the root of a clean checkout with Rust, a native linker, Python 3.9 or later and access to the locked crates, run `python3 -B tests/desktop.py` on Unix or `python -B tests/desktop.py` on Windows. The script prints the platform and compiler, targets the compiler host explicitly, builds the workspace, checks Fireflies, compiles a fresh game in a temporary folder and runs the actual Player. It expects failures for missing input, a missing replay and an attempted overwrite. It also drives Studio from an empty scene through Catch and Signal recipes, reopens and edits the projects, checks that existing sources remain intact, compiles both and verifies five and four playback assertions respectively. One edit replaces the Signal pause action with reset followed by play. Another changes the middle destination of Orbit with detour.recipe and checks all three stops and the return in the exported scene. Reroute moves the second destination ahead of the first and removes the third. The runner checks the complete source against the expected edit and replays five positions. Tempo assigns relative motion durations to Orbit and checks all destinations, pause, return and restart. Invalid recipe commands must leave no output. It never publishes the report. Run `cargo test --locked --workspace --lib --bins --tests` separately for the broader suite.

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

## Windows template verification

Run `cargo test --locked --offline -p vetorim-studio native_template_workflow` for hidden native dispatch, controller reload, interaction, F7 copy, reopen and F11 export. Then run `python -B tests/templates.py` after a debug workspace build for native and Node replays. Manual pointer interaction, menu appearance, browser rendering and accessibility require separate checks.

Run `cargo test --locked --offline -p vetorim-studio native_script_correction` on Windows with the VS54 sources to exercise the F4 dialog for both embedded templates. The test drives controls during dialog initialization. It bypasses active window ownership and does not measure visible layout, focus changes between applications or manual pointer interaction.

## Ubuntu VM from Windows

Set up a trusted OpenSSH alias with noninteractive authentication and a verified host key. The default alias is vetorim-ubuntu. Run the following in PowerShell from the repository root with the VM online.

```powershell
python -B tests/ubuntu.py --run --fetch --codex
```

The runner sends the current source inventory, including local changes in listed files, to the selected host. Check that you trust the inputs and destination. It uses a private temporary directory on Ubuntu x86_64, verifies the archive digest, optionally fetches locked Cargo dependencies and runs tests/native.py without graphics. It needs Python 3.10 or newer, Rust, Cargo and a native build toolchain. The current report check expects Ubuntu 26.04. Temporary source and build files are released on normal exit. The VM Cargo dependency cache remains available.

Use `python -B tests/ubuntu.py` for packaging checks only. Use `python -B tests/ubuntu.py --run` for an offline build with cached dependencies and no model call. Add `--host alias` for a different configured host. The runner starts only when invoked. Open Status.cmd to see the Ubuntu and optional Mac checks row. The Windows process checks the native input fingerprint and all expected replay counts before saving a new target/ubuntu-*.json report. A failed or interrupted run does not produce a passing report.

The optional `--codex` flag requests one noninteractive summary using the authenticated CLI in the remote login shell. This uses account allowance. The read-only assistant receives aggregate counts or failing test names, without the project archive or raw logs in its prompt. The summary is advisory and saved separately as a matching .txt file. A missing summary does not invalidate test evidence. SSH and setup errors may prevent analysis entirely. No background daemon or automatic publication is installed.

To check the same source snapshot on a trusted Apple Silicon Mac at the same time, append --mac-host followed by its SSH alias. The Mac must expose python3, cargo and rustc in its SSH shell. Each host gets the same archive and produces an independent report. Only Ubuntu can receive the optional Codex summary request. A failed host fails the overall command and preserves the other host's verified report. Check target/macos-*.json and target/ubuntu-*.json for the paths printed during this run.
