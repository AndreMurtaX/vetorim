# Vetorim | Native desktop checks

This source snapshot contains 15 Rust packages, examples, offline authoring material and tests. It excludes build outputs and the Cargo cache. Run the commands from the extracted `vetorim` folder. Use a writable location that permits executable files. Keep temporary folder names free of curly braces.

## Before extraction

Compare the archive SHA-256 printed by the builder with the result from the receiving computer. On Windows use `Get-FileHash .\Vetorim-Desktop-P15.zip -Algorithm SHA256`. On Debian or Ubuntu use `sha256sum Vetorim-Desktop-P15.zip`. On macOS use `shasum -a 256 Vetorim-Desktop-P15.zip`. Adjust the filename if needed. Extract into a fresh directory.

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
- macOS Apple Silicon and Intel are headless verification targets only. Metal, windows, bundles and stage captures are unavailable on macOS in this snapshot.

Record adapter name, type and backend separately from the logical test results. Inspect [platform requirements](docs/platforms.md) before interpreting a failure. The [authoring guide](docs/rag/guide.md) and local search data are included.
