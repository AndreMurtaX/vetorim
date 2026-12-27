# Vetorim | Native desktop checks

This source snapshot contains 15 Rust packages, examples, offline authoring material and tests. It excludes build outputs and the Cargo cache. Run the commands from the extracted `vetorim` folder. Use a writable location that permits executable files. Keep temporary folder names free of curly braces.

## Check templates and signed movement

Extract Vetorim-Desktop-P41.zip into a fresh folder. After the offline workspace build, run `target/debug/vetorim-studio --template starlock MyGame.vproj` or `target/debug/vetorim-studio --template tidepost MyHarbor.vproj` from the extracted vetorim folder. Choose unused output names. Check the signed movement controller with `target/debug/vetorim-cli check examples/starlock.json --script examples/grid-step.vts`. On Windows with Node and GPU access run `python -B tests/templates.py` to compare both templates with the sources and replay edits. P44 is a separate portable kit with signed constant operands and computed grid formulas.

## Open a scripted example

On Windows open StarlockStudio.cmd or TidepostStudio.cmd from the current source workspace. Both use offline Cargo with a populated cache. Press Space for preview. In Starlock press Up to move the ship. In Tidepost click the sun to reveal the moon. Press Space again and F7 to save a new project-N.vproj copy in the workspace. Reopen that copy before editing its script. The P41 source ZIP includes both launchers. In the P44 portable kit use `./vetorim-studio Starlock.vproj` or `./vetorim-studio Tidepost.vproj` from the kit directory.

## Open Flight on Windows

Once the Cargo cache is ready, open FlightStudio.cmd from the extracted workspace root. It runs Studio offline with examples/flight.json. Press F9 to create the controller and Space to preview. The separate tests/FlightStudio.cmd file is a template for the portable kit.

## Rebuild the interactive examples

The source ZIP includes the Controls and Scoreboard recipes, scripts and replays. Run `python -B docs/rag/search.py --json Controls` from the extracted root to retrieve the instructions. Run `python -B tests/retrieval.py` to exercise all 23 workflows with a populated Cargo cache. For the offline W7 dashboard, build the debug workspace, run `python -B tests/web.py --pages target/web-w7` with a new destination and open its index.html. A complete run covers 27 projects and 670 checks.

The portable Windows kit includes compiled tools and its own FlightStudio.cmd, ControlsStudio.cmd and ScoreboardStudio.cmd. Keep them beside vetorim-studio.exe. The templates under tests in the source ZIP only work after packaging.

## Record a native run

After populating the Cargo cache as described below, run `python3 -B tests/native.py target/native-run.json` on Linux or macOS. Use Python 3.10 or newer on Linux. On Windows use `python -B tests/native.py --graphics target/windows-run.json`. Use a new name on every run. The [report guide](docs/platforms.md#native-verification-report) explains the fingerprint and graphics fields.

## Before extraction

Compare the archive SHA-256 printed by the builder with the result from the receiving computer. On Windows use `Get-FileHash .\Vetorim-Desktop-P41.zip -Algorithm SHA256`. On Debian or Ubuntu use `sha256sum Vetorim-Desktop-P41.zip`. On macOS use `shasum -a 256 Vetorim-Desktop-P41.zip`. Adjust the filename if needed. Extract into a fresh directory.

## Build and verify

Use a native stable Rust toolchain with Rust 2024 support, Cargo, rustfmt, Clippy and Python 3.9 or newer. Windows x64 requires the MSVC linker and Windows SDK. Debian and Ubuntu need a working native GNU linker. On macOS use the Apple developer command line tools. Run `rustc -vV` and record the host. A cross-check alone does not verify a native desktop.

For a new machine with registry access, populate the host cache once. Skip this step if the required packages are already cached.

```sh
cargo fetch --locked --target "$(rustc -vV | sed -n 's/^host: //p')"
```

In Windows PowerShell use `cargo fetch --locked --target x86_64-pc-windows-msvc` instead. For offline testing on Debian, Ubuntu or macOS run the following commands in a shell.

```sh
export CARGO_NET_OFFLINE=true
python3 -B tests/validate.py
python3 -B tests/desktop.py
```

On Windows use PowerShell.

```powershell
$env:CARGO_NET_OFFLINE = 'true'
python -B tests/validate.py
python -B tests/desktop.py
```

Stop on any error. Record the OS version, compiler host, failing step and error text. The first script checks formatting, Clippy, builds, tests, the architecture and retrieval examples. The second authors projects, checks sources and replays fresh exports through the native Player without opening a window.

## Graphics and distribution

- Windows x64 is the tested preview platform. Run `python -B tests/graphics.py` and see the [quick start](README.md).
- Debian and Ubuntu x86-64 graphics are experimental. Use X11 or XWayland with a compatible visual and Vulkan. Run `python3 -B tests/graphics.py`. Build the kit with `python3 -B tests/preview.py target/LinuxKit` using a new destination. Change into `target/LinuxKit` and follow the [Linux guide](docs/author-kit-linux.md). Native results remain pending.
- macOS Apple Silicon and Intel support headless checks and experimental graphical builds. Run `python3 -B tests/preview.py target/MacKit` with a fresh destination to test recipes, command-line bundles, replay and static SVG frames. Change into `target/MacKit` and follow the [macOS guide](docs/author-kit-macos.md). Add --graphics for Metal checks across the bundled launchers and two bitmap captures. See docs/platforms.md for opt-in Metal and hidden window checks from source.

Record adapter name, type and backend separately from the logical test results. Inspect [platform requirements](docs/platforms.md) before interpreting a failure. The [authoring guide](docs/rag/guide.md) and local search data are included.
