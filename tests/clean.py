"""Cold local build and standalone execution with an explicit source inventory."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
LIBRARIES = "assets bytecode compiler core display engine events format render timeline vector vm".split()
APPS = ("cli", "studio", "player")
EXPORTS = ("balloon", "duet", "fireflies", "lake", "orbit")


def inventory():
    yield "Cargo.toml"
    yield "Cargo.lock"
    for kind, packages, entry in (("apps", APPS, "main.rs"), ("crates", LIBRARIES, "lib.rs")):
        for package in packages:
            prefix = f"{kind}/vetorim-{package}"
            yield f"{prefix}/Cargo.toml"
            yield f"{prefix}/src/{entry}"
    yield "crates/vetorim-compiler/src/script.rs"
    yield "crates/vetorim-core/src/affine.rs"
    yield "crates/vetorim-core/src/lettering.rs"
    yield "crates/vetorim-core/src/path.rs"
    yield "apps/vetorim-studio/src/preview3d.rs"
    yield "apps/vetorim-studio/src/preview3d/inspector.rs"
    yield "apps/vetorim-studio/src/preview3d/gizmo.rs"
    yield "examples/spires.json"
    yield "examples/spires.vts"
    yield "crates/vetorim-render/src/three_d.rs"
    yield "crates/vetorim-render/src/software.rs"
    for filename in ("tidepost.json","tidepost.recipe","tidepost.vts","tidepost.replay","tidepost-pixels.replay","sunvault.json","sunvault.recipe","sunvault.vts","sunvault.replay","sunvault-pixels.replay"):
        yield f"examples/{filename}"
    for name in ("flight-crew.vts","flight-crew.replay","twin-drift.vts","twin-drift.replay","pivot.vts","pivot.replay","pivot-pixels.replay","fade.vts","fade.replay","fade-pixels.replay","local-position.vts","local-position.replay","path-sum.vts","path-sum.replay","scaled-steps.vts","scaled-steps.replay","local-steps.vts","local-steps.replay","launch-state.vts","launch-state.replay","shuttle.vts","shuttle.replay","daybreak.vts","daybreak.replay","sun-clock.vts","sun-clock.replay","speed-limit.vts","speed-limit.replay","acceleration.vts","acceleration.replay","undo-steps.vts","undo-steps.replay","trail.vts","trail.replay","palette-steps.vts","palette-steps.replay","stride.vts","stride.replay","vector-step.vts","vector-step.replay","steps.vts","steps.replay","odometer.vts","odometer.replay","carousel.vts","carousel.replay","fractional.vts","fractional.replay","inventory.vts","inventory.replay","grid-step.vts","grid-formulas.vts","starlock.json","starlock-board.recipe","starlock.recipe","starlock.vts","starlock.replay","starlock-pixels.replay"):
        yield f"examples/{name}"
    for name in ("controls.recipe", "controls.vts", "controls.replay", "controls-state.replay",
                 "scoreboard.recipe", "scoreboard.vts", "scoreboard.replay"):
        yield f"examples/{name}"
    for ext in (".svg",".vts",".replay","-pixels.replay"):
        yield "examples/capsule"+ext
        yield "examples/drop"+ext
    yield "examples/signal-base.json"
    for number in range(1, 4):
        yield f"examples/signal-{number}.bmp"
    yield "examples/lagoon.bmp"
    yield "examples/shore.json"
    yield "examples/flight.json"
    for ext in (".json",".vts",".replay","-pixels.replay"):
        yield "examples/harbor" + ext
        yield "examples/overlays" + ext
        yield "examples/presets" + ext
        yield "examples/weatherdesk" + ext
        yield "examples/mixer" + ext
        yield "examples/manifest" + ext
        yield "examples/lagoon" + ext
        yield "examples/airlock" + ext
        yield "examples/scanline" + ext
        yield "examples/switchboard" + ext
        yield "examples/outpost" + ext
        yield "examples/duplex" + ext
        yield "examples/swell" + ext
        yield "examples/rotor" + ext
        yield "examples/pulse" + ext
        yield "examples/marquee" + ext
        yield "examples/vane" + ext
        yield "examples/lamps" + ext
        yield "examples/glass" + ext
        yield "examples/prism" + ext
    yield "examples/flight.vts"
    for item in ("lantern.vts","lantern.replay","eclipse.vts","eclipse.replay","eclipse-pixels.replay"):
        yield f"examples/{item}"
    yield "examples/docking.vts"
    yield "examples/docking.replay"
    yield "examples/pilot.vts"
    yield "examples/pilot.replay"
    yield "examples/pilot-pixels.replay"
    yield "examples/helm.vts"
    yield "examples/helm.replay"
    yield "examples/boarding.vts"
    yield "examples/boarding.replay"
    yield "examples/dispatch.vts"
    yield "examples/dispatch.replay"
    yield "examples/airmail.vts"
    yield "examples/airmail.replay"
    yield "examples/tickets.vts"
    yield "examples/tickets.replay"
    yield "examples/safety.vts"
    yield "examples/safety.replay"
    yield "examples/clearance.vts"
    yield "examples/clearance.replay"
    yield "examples/mooring.vts"
    yield "examples/mooring.replay"
    yield "examples/flight.replay"
    yield "examples/flight-pixels.replay"
    for item in ("web.rs", "index.html", "style.css", "player.js"):
        yield f"crates/vetorim-format/src/{item}"
    yield "apps/vetorim-cli/tests/project.rs"
    yield "tests/visibility.vplay"
    yield "tests/visibility.replay"
    yield "apps/vetorim-player/src/replay.rs"
    yield "apps/vetorim-player/src/bundle.rs"
    yield "examples/probe.vcomp"
    for module in ("tracks.rs","opacity.rs","lettering.rs","transforms.rs","groups.rs","sound.rs","video.rs","image.rs","svg.rs","vertices.rs","pen.rs","components.rs","recipe.rs", "starter.rs", "menus.rs", "recovery.rs", "bindings.rs", "browser.rs"):
        yield f"apps/vetorim-studio/src/{module}"
    for module in ("audio.rs", "bitmap.rs", "svg.rs", "desktop.rs", "desktop/toolbar.rs", "keyframes.rs", "rename.rs", "script_editor.rs", "script_editor/highlight.rs", "guides.rs", "desktop_input.rs", "macos.rs", "macos/host.rs", "linux.rs", "gpu.rs", "stage.wgsl"):
        yield f"crates/vetorim-render/src/{module}"
    for name in EXPORTS:
        yield f"examples/{name}.json"
        yield f"examples/{name}.vplay"
    for item in ("ball.json", "empty.json", "launch.recipe", "catch.recipe", "signal.recipe", "recolor.recipe",
                 "rewind.recipe", "rewind.replay", "pace.recipe", "pace.replay", "rush.recipe", "rush.replay", "trio.recipe", "trio.replay",
                 "crosswind.recipe", "crosswind.replay", "tandem.recipe", "tandem.replay",
                 "catch.replay", "signal.replay", "fireflies.replay", "balloon.replay", "orbit.replay",
                 "fireflies-pixels.replay", "orbit-pixels.replay"):
        yield f"examples/{item}"


def stage(destination):
    for relative in inventory():
        source = ROOT / relative
        if not source.is_file() or source.resolve() != source:
            raise RuntimeError(f"Missing or redirected input: {relative}")
        path = destination / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, path)


def copy_tool(source, directory):
    """Relocate a freshly built tool with its executable mode intact."""
    if not source.is_file() or not os.access(source, os.X_OK):
        raise RuntimeError(f"Build output is not executable: {source}")
    target = directory / source.name
    if target.exists() or target.is_symlink():
        raise RuntimeError(f"Tool destination already exists: {target}")
    shutil.copy(source, target)
    if not os.access(target, os.X_OK):
        raise RuntimeError(f"Cannot execute copied tool in {directory}. Check temporary storage.")
    return target


def execute(directory, binary, *args, expected=0):
    result = subprocess.run([binary, *args], cwd=directory, capture_output=True, timeout=15)
    if result.returncode != expected:
        raise RuntimeError(f"{binary.name} exited {result.returncode}: {result.stderr.decode(errors='replace')}")
    return result.stdout.decode().strip()


def same_export(left, right):
    """Ignore checkout line endings and surrounding JSON whitespace only."""
    def normalized(data):
        return data.replace(b"\r\n", b"\n").strip(b" \t\r\n")
    return normalized(left) == normalized(right)


def build_parent():
    # Cargo also parses braces in the expanded workspace path as variables.
    if any(c in tempfile.gettempdir() for c in "{}"):
        parent = ROOT / "target"
        parent.mkdir(exist_ok=True)
        return parent
    return None


def verify(work):
    source = work / "build source"
    target = work / "fresh artifacts"
    stage(source)
    env = os.environ.copy()
    env.update(CARGO_BUILD_BUILD_DIR="{workspace-root}/fresh-build", CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0")
    for name in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_TARGET"):
        env.pop(name, None)
    start = time.monotonic()
    subprocess.run(["cargo", "build", "--locked", "--offline", "--workspace", "--target-dir", target],
                   cwd=source, env=env, check=True, timeout=180)
    print(f"Cold build: {time.monotonic() - start:.1f} s", flush=True)
    author = work / "author tools"
    author.mkdir()
    suffix = ".exe" if os.name == "nt" else ""
    cli, studio, player = [target / "debug" / f"vetorim-{name}{suffix}" for name in APPS]
    cli, studio = [copy_tool(tool, author) for tool in (cli, studio)]
    execute(author, studio, "--new", "extra.json", expected=1)
    execute(author, studio, "--recover", "--new", "extra.json", expected=1)
    execute(author, studio, "--recover", "--new", expected=1)
    examples = source / "examples"
    for name in EXPORTS:
        output = author / f"{name}.vplay"
        execute(author, cli, "build", examples / f"{name}.json", output)
        if not same_export(output.read_bytes(), (examples / output.name).read_bytes()):
            raise RuntimeError(f"Stale bundled export: {name}")
    print("Five bundled exports match fresh compilation.", flush=True)
    for name, assertions in (("catch", 5), ("signal", 4)):
        original = author / f"{name}.json"
        edited = author / f"{name} edited.json"
        execute(author, studio, "--edit", examples / "empty.json", examples / f"{name}.recipe", original)
        before = original.read_bytes()
        execute(author, studio, "--edit", original, examples / "recolor.recipe", edited)
        expected = json.loads(before)
        expected["objects"][0]["color"] = "#FFE39C"
        if before != original.read_bytes() or json.dumps(expected, sort_keys=True) != json.dumps(json.loads(edited.read_bytes()), sort_keys=True):
            raise RuntimeError("Unexpected source change")
        execute(author, cli, "check", edited)
        package = work / f"standalone {name}"
        package.mkdir()
        binary = copy_tool(player, package)
        replay = f"{name}.replay"
        shutil.copyfile(examples / replay, package / replay)
        scene = f"{name}.vplay"
        execute(package, binary, "--replay", scene, replay, expected=1)
        execute(author, cli, "build", edited, package / scene)
        if {p.name for p in package.iterdir()} != {player.name, replay, scene}:
            raise RuntimeError("Unexpected standalone files")
        report = execute(package, binary, "--replay", scene, replay)
        if report != f"Replay passed: {assertions} assertions":
            raise RuntimeError(f"Unexpected replay result: {report}")
        print(name, report, flush=True)
    return examples, studio, cli, binary


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="vetorim-clean-", dir=build_parent()) as directory:
        verify(Path(directory))
