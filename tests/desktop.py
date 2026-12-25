"""Build and exercise the native CLI and headless Player on this machine."""
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def run(*args, fail=False, timeout=90):
    result = subprocess.run(args, cwd=ROOT, capture_output=True, timeout=timeout)
    if (result.returncode != 0) != fail or (fail and result.returncode != 1):
        raise RuntimeError(f"{args[0]} exited {result.returncode}: {result.stderr.decode(errors='replace')}")
    return result.stdout


def main():
    system = platform.platform()
    if platform.system() == "Linux" and hasattr(platform, "freedesktop_os_release"):
        system = platform.freedesktop_os_release().get("PRETTY_NAME", system)
    print("Native host:", system, platform.machine(), flush=True)
    compiler = run("rustc", "-vV").decode().strip()
    print(compiler, flush=True)
    host = next(line.split(": ", 1)[1] for line in compiler.splitlines() if line.startswith("host: "))
    run("cargo", "build", "--locked", "--workspace", "--target", host, timeout=180)
    metadata = json.loads(run("cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"))
    binaries = Path(metadata["target_directory"]) / host / "debug"
    suffix = ".exe" if os.name == "nt" else ""
    cli = binaries / ("vetorim-cli" + suffix)
    studio = binaries / ("vetorim-studio" + suffix)
    player = binaries / ("vetorim-player" + suffix)
    with tempfile.TemporaryDirectory(prefix="vetorim-native-") as directory:
        scene = "examples/fireflies.json"
        compiled = Path(directory) / "game.vplay"
        replay = "examples/fireflies.replay"
        run(player, "--replay", compiled, replay, fail=True)
        run(cli, "check", scene)
        run(cli, "build", scene, compiled)
        expected = compiled.read_bytes()
        run(cli, "build", "examples/ball.json", compiled, fail=True)
        if expected != compiled.read_bytes():
            raise RuntimeError("CLI overwrote an existing file")
        run(player, "--replay", compiled, Path(directory) / "missing", fail=True)
        report = run(player, "--replay", compiled, replay)
        if b"Replay passed:" not in report:
            raise RuntimeError("No replay verdict")
        if report.strip() != b"Replay passed: 14 assertions":
            raise RuntimeError("Unexpected game assertion count")
        print("Fireflies:", report.decode().strip())
        animation = Path(directory) / "balloon.vplay"
        run(cli, "build", "examples/balloon.json", animation)
        report = run(player, "--replay", animation, "examples/balloon.replay")
        if report.strip() != b"Replay passed: 10 assertions":
            raise RuntimeError("Unexpected animation assertion count")
        print("Balloon:", report.decode().strip())
        orbit = Path(directory) / "orbit.vplay"
        run(cli, "build", "examples/orbit.json", orbit)
        report = run(player, "--replay", orbit, "examples/orbit.replay")
        if report.strip() != b"Replay passed: 9 assertions":
            raise RuntimeError("Unexpected waypoint assertion count")
        print("Orbit:", report.decode().strip())
        duet = Path(directory) / "duet.vplay"
        run(cli, "build", "examples/duet.json", duet)
        report = run(player, "--replay", duet, "examples/duet.replay")
        if report.strip() != b"Replay passed: 8 assertions":
            raise RuntimeError("Unexpected script assertion count")
        print("Duet:", report.decode().strip())
        for name, count in [("catch", 5), ("signal", 4)]:
            original = Path(directory) / f"{name}.json"
            edited = Path(directory) / f"{name}-edited.json"
            export = Path(directory) / f"{name}.vplay"
            run(studio, "--edit", "examples/empty.json", f"examples/{name}.recipe", original)
            before = original.read_bytes()
            run(studio, "--edit", original, "examples/recolor.recipe", original, fail=True)
            run(studio, "--edit", original, "examples/recolor.recipe", edited)
            expected_scene = json.loads(before)
            expected_scene["objects"][0]["color"] = "#FFE39C"
            if original.read_bytes() != before or json.loads(edited.read_bytes()) != expected_scene:
                raise RuntimeError("Reopening and recoloring changed unexpected project data")
            run(cli, "check", edited)
            run(cli, "build", edited, export)
            report = run(player, "--replay", export, f"examples/{name}.replay")
            if report.strip() != f"Replay passed: {count} assertions".encode():
                raise RuntimeError(f"Unexpected result for {name}")
            print(name, report.decode().strip())
        restart = Path(directory) / "restart.json"
        output = Path(directory) / "restart.vplay"
        run(studio, "--edit", Path(directory) / "signal.json", "examples/restart.recipe", restart)
        run(cli, "build", restart, output)
        report = run(player, "--replay", output, "examples/restart.replay")
        if report.strip() != b"Replay passed: 3 assertions":
            raise RuntimeError("Unexpected restart assertion count")
        print("Restart:", report.decode().strip())
        detour = Path(directory) / "detour.json"
        compiled_detour = Path(directory) / "detour.vplay"
        run(studio, "--edit", "examples/orbit.json", "examples/detour.recipe", detour)
        run(cli, "build", detour, compiled_detour)
        report = run(player, "--replay", compiled_detour, "examples/detour.replay")
        if report.strip() != b"Replay passed: 4 assertions":
            raise RuntimeError("Unexpected detour assertion count")
        print("Detour:", report.decode().strip())
        tempo = Path(directory) / "tempo.json"
        compiled_tempo = Path(directory) / "tempo.vplay"
        run(studio, "--edit", "examples/orbit.json", "examples/tempo.recipe", tempo)
        run(cli, "build", tempo, compiled_tempo)
        report = run(player, "--replay", compiled_tempo, "examples/tempo.replay")
        if report.strip() != b"Replay passed: 6 assertions":
            raise RuntimeError("Unexpected timing assertion count")
        print("Tempo:", report.decode().strip())
        rewind = Path(directory) / "rewind.json"
        rewind_export = Path(directory) / "rewind.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/rewind.recipe", rewind)
        run(cli, "check", rewind)
        run(cli, "build", rewind, rewind_export)
        report = run(player, "--replay", rewind_export, "examples/rewind.replay")
        if report.strip() != b"Replay passed: 10 assertions":
            raise RuntimeError("Unexpected Rewind assertion count")
        print("Rewind:", report.decode().strip())
        pace = Path(directory) / "pace.json"
        pace_export = Path(directory) / "pace.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/pace.recipe", pace)
        run(cli, "check", pace)
        run(cli, "build", pace, pace_export)
        report = run(player, "--replay", pace_export, "examples/pace.replay")
        if report.strip() != b"Replay passed: 10 assertions":
            raise RuntimeError("Unexpected Pace assertion count")
        print("Pace:", report.decode().strip())
        beacon = Path(directory) / "beacon.json"
        beacon_export = Path(directory) / "beacon.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/beacon.recipe", beacon)
        run(cli, "check", beacon)
        run(cli, "build", beacon, beacon_export)
        report = run(player, "--replay", beacon_export, "examples/beacon.replay")
        if report.strip() != b"Replay passed: 6 assertions":
            raise RuntimeError("Unexpected Beacon assertion count")
        print("Beacon:", report.decode().strip())
        skiff = Path(directory) / "skiff.json"
        skiff_export = Path(directory) / "skiff.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/skiff.recipe", skiff)
        run(cli, "check", skiff)
        run(cli, "build", skiff, skiff_export)
        report = run(player, "--replay", skiff_export, "examples/skiff.replay")
        if report.strip() != b"Replay passed: 6 assertions":
            raise RuntimeError("Unexpected Skiff assertion count")
        print("Skiff:", report.decode().strip())
        rush = Path(directory) / "rush.json"
        rush_export = Path(directory) / "rush.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/rush.recipe", rush)
        run(cli, "check", rush)
        run(cli, "build", rush, rush_export)
        summary = json.loads(run(cli, "inspect", rush))
        if summary != json.loads(run(cli, "inspect", rush_export)):
            raise RuntimeError("Rush source and export differ")
        if summary["time_limit_ms"] != 6000 or summary["counts"] != {
            "animated": 6, "collectibles": 6, "layers": 6, "instructions": 6
        }:
            raise RuntimeError("Unexpected timed game report")
        for project in (rush, rush_export):
            if json.loads(project.read_bytes())["time_limit_ms"] != 6000:
                raise RuntimeError("Time limit changed during export")
        report = run(player, "--replay", rush_export, "examples/rush.replay")
        if report.strip() != b"Replay passed: 18 assertions":
            raise RuntimeError("Unexpected Rush assertion count")
        print("Rush:", report.decode().strip())
        compass = Path(directory) / "compass.json"
        compass_export = Path(directory) / "compass.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/compass.recipe", compass)
        run(cli, "check", compass)
        run(cli, "build", compass, compass_export)
        for project in (compass, compass_export):
            bindings = [obj["key"] for obj in json.loads(project.read_bytes())["objects"]]
            if bindings != ["left", "up", "right", "down"]:
                raise RuntimeError("Arrow bindings changed during export")
        report = run(player, "--replay", compass_export, "examples/compass.replay")
        if report.strip() != b"Replay passed: 9 assertions":
            raise RuntimeError("Unexpected Compass assertion count")
        print("Compass:", report.decode().strip())
        relay = Path(directory) / "relay.json"
        relay_export = Path(directory) / "relay.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/relay.recipe", relay)
        run(cli, "check", relay)
        run(cli, "build", relay, relay_export)
        report = run(player, "--replay", relay_export, "examples/relay.replay")
        if report.strip() != b"Replay passed: 6 assertions":
            raise RuntimeError("Unexpected Relay assertion count")
        print("Relay:", report.decode().strip())
        renamed = Path(directory) / "renamed.json"
        renamed_export = Path(directory) / "renamed.vplay"
        run(studio, "--edit", "examples/orbit.json", "examples/rename.recipe", renamed)
        run(cli, "check", renamed)
        run(cli, "build", renamed, renamed_export)
        report = run(player, "--replay", renamed_export, "examples/rename.replay")
        if report.strip() != b"Replay passed: 6 assertions":
            raise RuntimeError("Unexpected rename assertion count")
        print("Rename:", report.decode().strip())
        launch = Path(directory) / "launch.json"
        compiled_launch = Path(directory) / "launch.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/launch.recipe", launch)
        run(cli, "check", launch)
        run(cli, "build", launch, compiled_launch)
        motion = json.loads(launch.read_bytes())["objects"][0]["motion"]
        if (motion["period_ms"], motion["playing"], motion["weights"]) != (2500, False, [1, 2, 1, 1]):
            raise RuntimeError("Unexpected Launch timing")
        if motion != json.loads(compiled_launch.read_bytes())["objects"][0]["motion"]:
            raise RuntimeError("Launch timing changed during export")
        report = run(player, "--replay", compiled_launch, "examples/launch.replay")
        if report.strip() != b"Replay passed: 8 assertions":
            raise RuntimeError("Unexpected Launch assertion count")
        print("Launch:", report.decode().strip())
        dusk = Path(directory) / "dusk.json"
        compiled_dusk = Path(directory) / "dusk.vplay"
        run(studio, "--edit", "examples/empty.json", "examples/dusk.recipe", dusk)
        run(cli, "check", dusk)
        run(cli, "build", dusk, compiled_dusk)
        for path in (dusk, compiled_dusk):
            data = json.loads(path.read_bytes())
            if data["background"] != "#21193F" or data["objects"][0]["color"] != "#FFB463":
                raise RuntimeError("Dusk colors changed during authoring or export")
        print("Dusk: source and export colors verified")
        invalid = Path(directory) / "invalid.recipe"
        invalid.write_text("add rect\nselect 0 0\n", encoding="utf-8")
        rejected = Path(directory) / "rejected.json"
        run(studio, "--edit", "examples/empty.json", invalid, rejected, fail=True)
        if rejected.exists():
            raise RuntimeError("Invalid edits created an output")
    print("Native Studio, CLI and Player passed in headless mode. Graphics were not exercised.")


if __name__ == "__main__":
    main()
