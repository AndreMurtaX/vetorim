# Ember Run | Windows release gates

The candidate targets the native 900 by 540 Windows game. Each gate has a functional judge and an integrity judge. A rejection returns to implementation with a regression check. Re-run affected gates after changes. Preserve the negative results in the development log.

```mermaid
flowchart TD
    A[Course graph and simulation] --> B[Visual and control checks]
    A --> C[Sound and device checks]
    B --> D[Windows release rehearsal]
    C --> D
    D --> E{Both judges approve?}
    E -->|No| F[Fix and reproduce]
    F --> A
    E -->|Yes| G[Publish and check CI]
```

## A. Challenge

Three distinct profiles must have a reachable finish through normal inputs. Require victory on each, defeat when idle, a difficult but recoverable expert route, consistent scoring and no lost final input. Exercise a graph of legal game states and a repeatable gauntlet of runs at multiple input cadences. Verify that jumps have an airborne phase, a landing and a one-time skill reward. Difficulty metrics are proxies for playtesting.

## B. Art direction

Inspect native GPU images at the selector and in motion on every mountain. Require distinct light and snow palettes, clear silhouettes for hazards and pickups, readable goals, stable controls, visible steering guidance, feedback for streaks, damage, boost and landing, and differentiated win, pause and defeat screens. Stay within the existing stage limits. Inspect the vehicle and track at the edges and in flight.

## C. Sound

Require original, distinct feedback for navigation, launch, gems, jumps, landing, impacts and results. Test speed-responsive ambience, stable output levels, mute and restart, clean device shutdown and silent operation without a device. Audit a deterministic PCM render for peak, energy and silence. Review the rendered sound and record any playback limitations.

## D. Release

Require a standalone optimized Windows executable, a portable package with instructions, repeatable test commands and a digest. Check the extracted candidate, source inventory, local workspace suite, Windows CI and the status of unrelated hosted checks. No cross-platform or browser game claim. Treat any unresolved issue in this game's required checks as a release blocker.

## Reproduction

Use a Windows x64 checkout with the workspace toolchain, dependencies and a compatible GPU. Choose fresh output names for each run.

```powershell
cargo test --locked -p vetorim-render --example ember_run
cargo build --release --locked -p vetorim-render --example ember_run
$game = Join-Path (Get-Location) 'target/release/examples/ember_run.exe'
& $game --gallery alpine-gallery
& $game --sound-check alpine.wav
& $game --device-check
python -B tests/validate.py
```

The gallery contains a selector, a two-second race view, a jump, a pause, a synthetic edge stress fixture, an idle defeat and an assisted win per course. The pilot knows the layout and sends keyboard commands. It does not set the result. It samples inputs every 150 ms for gallery wins. The tests also use 60, 100, 125, 180 and 200 ms. The mode graph checks exits from reachable mode and level pairs. It does not enumerate continuous physics states.

The sound render cycles through selection, launch, jump, pickup, braking, touchdown, perfect landing, impact, defeat and victory. The device check queues silence, verifies recycling and closes the Windows device. A machine without a device can still run the game. For an interactive check, launch without arguments and follow the [controls](README.md#try-ember-run). Check response on physical speakers separately. No music or external asset files are required.
