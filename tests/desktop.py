"""Build and exercise the native CLI and headless Player on this machine."""
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]


def run(*args, fail=False, timeout=90):
    result = subprocess.run(args, cwd=ROOT, capture_output=True, timeout=timeout)
    if (result.returncode != 0) != fail or (fail and result.returncode != 1):
        raise RuntimeError(f"{args[0]} exited {result.returncode}: {result.stderr.decode(errors='replace')}")
    return result.stdout


def svg_checks(player, skiff, rush, work):
    script = work / "frame.replay"
    def inspect(scene, commands, filename):
        output = work / filename
        script.write_text(commands, encoding="ascii")
        original = scene.read_bytes(), script.read_bytes()
        run(player, "--svg", scene, script, output)
        data = output.read_bytes()
        run(player, "--svg", scene, script, output, fail=True)
        if output.read_bytes() != data or original != (scene.read_bytes(), script.read_bytes()):
            raise RuntimeError("SVG export changed existing data")
        root = ET.fromstring(data)
        ns = "{http://www.w3.org/2000/svg}"
        if root.tag != ns + "svg" or root.get("viewBox") != "0 0 900 540":
            raise RuntimeError("Wrong SVG viewport")
        if any(item.tag not in {ns + name for name in ("rect", "ellipse", "polygon")} for item in root):
            raise RuntimeError("Unexpected SVG content")
        return root

    boat = inspect(skiff, "advance 4800\nposition sail 653 234\n", "Boat frame.SVG")
    if (len(boat) != 13 or boat[0].get("fill") != "#FFBB85"
            or boat[-2].get("transform") != "translate(653 234)"
            or boat[-2].get("points") != "76,0 0,142 152,142"
            or boat[-2].get("fill") != "#FFF6DA"):
        raise RuntimeError("Incorrect nested SVG motion")
    game = inspect(rush, "advance 500\nclick 270 376\nscore 1 6\n", "Game.svg")
    if [item.get("fill") for item in game] != [
            "#10192F", "#FF7966", "#968BFF", "#50FFDB", "#7896FF", "#FF91B6"]:
        raise RuntimeError("Wrong SVG layer order or collected target")
    bad = work / "failed.svg"
    run(player, "--svg", rush, script, bad, "extra", fail=True)
    run(player, "--svg", rush, script, fail=True)
    for name in ["wrong.bmp", "no-extension", "stream:bad.svg"]:
        run(player, "--svg", rush, script, work / name, fail=True)
        if (work / name).exists():
            raise RuntimeError("Invalid SVG name accepted")
    script.write_text("score 0 6\nscore 5 6\n", encoding="ascii")
    run(player, "--svg", rush, script, bad, fail=True)
    if bad.exists():
        raise RuntimeError("Failed replay created an SVG")
    print("SVG: Skiff and Rush geometry, visibility and exclusive files verified")


def scripted_projects(work, studio, cli, player):
    samples = ROOT / "examples"
    board = work / "board.json"
    run(studio, "--edit", samples / "empty.json", samples / "starlock-board.recipe", board)
    for name, initial, wrong, missing, checks in (
        ("starlock", board, "controls", "pausePad", [("Starlock", "starlock", 29)]),
        ("controls", samples / "flight.json", "starlock", "north",
         [("Controls", "controls", 18), ("ControlsInput", "controls-state", 18)]),
    ):
        project = work / f"{name} copy.vproj"
        drawing = work / f"{name} drawing.json"
        script = samples / f"{name}.vts"
        run(studio, "--edit", initial, samples / f"{name}.recipe", drawing)
        saved = drawing.read_bytes(), script.read_bytes()
        if json.loads(saved[0]) != json.loads((samples / f"{name}.json").read_bytes()):
            raise RuntimeError(f"Unexpected drawing for {name}")
        bad = subprocess.run([cli, "check", drawing, "--script", samples / f"{wrong}.vts"],
                             cwd=ROOT, capture_output=True, timeout=10)
        if bad.returncode != 1 or f"unknown scene object {missing}".encode() not in bad.stderr:
            raise RuntimeError(f"Expected a binding failure for {wrong} on {name}")
        for invalid in ([drawing, samples / f"{wrong}.vts", project],
                        [drawing, script, project, "extra"], [drawing, script]):
            run(studio, "--project", *invalid, fail=True)
            if project.exists():
                raise RuntimeError(f"Rejected input left a project: {project}")
        for path, data in [(work / "drawing.txt", saved[0]), (work / "script.txt", saved[1])]:
            path.write_bytes(data)
        for src, vts, dst in [(work / "drawing.txt", script, project),
                              (drawing, work / "script.txt", project),
                              (drawing, script, work / "bad.out")]:
            run(studio, "--project", src, vts, dst, fail=True)
            if dst.exists():
                raise RuntimeError(f"Invalid extension left output: {dst}")
        occupied = work / f"{name}-occupied.vproj"
        occupied.mkdir()
        run(studio, "--project", drawing, script, occupied, fail=True)
        if list(occupied.iterdir()):
            raise RuntimeError("Studio populated an existing destination")
        run(studio, "--project", drawing, script, project)

        def members():
            return {file.name: file.read_bytes() for file in project.iterdir()}
        expected = {"scene.json": saved[0], "controller.vts": saved[1]}
        if members() != expected:
            raise RuntimeError(f"Incorrect project contents for {name}")
        run(studio, "--project", drawing, script, project, fail=True)
        run(cli, "check", project)
        outputs = []
        for label, args in (("saved", [project]), ("explicit", [drawing, "--script", script])):
            export = work / f"{name}-{label}.vplay"
            site = work / f"{name}-{label}"
            run(cli, "build", *args, export)
            run(cli, "web", *args, site)
            pages = {file.name: file.read_bytes() for file in site.iterdir()}
            if set(pages) != {"index.html", "style.css", "player.js"} or not all(pages.values()):
                raise RuntimeError(f"Incomplete web export for {name}")
            outputs.append((export, pages))
        (binary, web), (reference, pages) = outputs
        if binary.read_bytes() != reference.read_bytes() or web != pages:
            raise RuntimeError(f"Project and explicit exports differ for {name}")
        for title, replay, count in checks:
            verdict = run(player, "--replay", binary, samples / f"{replay}.replay").strip()
            if verdict != f"Replay passed: {count} assertions".encode():
                raise RuntimeError(f"Unexpected replay for {title}")
            print(f"{title}:", verdict.decode())
        if saved != (drawing.read_bytes(), script.read_bytes()) or members() != expected:
            raise RuntimeError(f"Changed saved project: {name}")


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
        scripted_projects(Path(directory), studio, cli, player)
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
        reroute = Path(directory) / "reroute.json"
        exported = reroute.with_suffix(".vplay")
        base = ROOT / "examples/orbit.json"
        before = base.read_bytes()
        run(studio, "--edit", base, "examples/reroute.recipe", reroute)
        expected = json.loads(before)
        motion = next(o["motion"] for o in expected["objects"] if o["id"] == "probe")
        motion["waypoints"], motion["delta"] = [motion["delta"]], motion["waypoints"][0]
        motion["weights"] = [2, 1, 1]
        if json.loads(reroute.read_bytes()) != expected or base.read_bytes() != before:
            raise RuntimeError("Reroute changed unrelated fields")
        run(cli, "check", reroute)
        run(cli, "build", reroute, exported)
        report = run(player, "--replay", exported, "examples/reroute.replay")
        if report.strip() != b"Replay passed: 5 assertions":
            raise RuntimeError("Unexpected Reroute assertion count")
        print("Reroute:", report.decode().strip())
        flyby = Path(directory) / "flyby.json"
        compiled_flyby = flyby.with_suffix(".vplay")
        run(studio, "--edit", base, "examples/flyby.recipe", flyby)
        expected = json.loads(before)
        motion = next(o["motion"] for o in expected["objects"] if o["id"] == "probe")
        motion["waypoints"].insert(0, {"x": 556, "y": -150})
        motion["weights"] = [1, 1, 2, 1, 1]
        if json.loads(flyby.read_bytes()) != expected or base.read_bytes() != before:
            raise RuntimeError("Flyby changed unrelated fields")
        run(cli, "check", flyby)
        run(cli, "build", flyby, compiled_flyby)
        report = run(player, "--replay", compiled_flyby, "examples/flyby.replay")
        if report.strip() != b"Replay passed: 6 assertions":
            raise RuntimeError("Unexpected Flyby assertion count")
        print("Flyby:", report.decode().strip())
        bad = flyby.with_name("out-of-range.recipe")
        bad.write_text("select-id probe\nfill FFFFFF\ninsert-stop 4 700 120\n", encoding="utf-8")
        rejected = flyby.with_name("rejected-insertion.json")
        run(studio, "--edit", base, bad, rejected, fail=True)
        if rejected.exists() or base.read_bytes() != before:
            raise RuntimeError("Rejected insertion wrote a project")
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
        fleet = Path(directory) / "fleet.json"
        fleet_export = fleet.with_suffix(".vplay")
        run(studio, "--edit", skiff, "examples/fleet.recipe", fleet)
        run(cli, "check", fleet)
        run(cli, "build", fleet, fleet_export)
        report = run(player, "--replay", fleet_export, "examples/fleet.replay")
        if report.strip() != b"Replay passed: 6 assertions":
            raise RuntimeError("Unexpected Fleet assertion count")
        print("Fleet:", report.decode().strip())
        original_fleet = fleet.read_bytes()
        recipe = fleet.with_name("relatives.recipe")
        changed = fleet.with_name("relatives.json")
        steps = "select-id twin_sail\nselect-parent\nselect-child\nfill FFFFFF\nselect-sibling\nfill FF00FF\n"
        recipe.write_text(steps, encoding="utf-8")
        run(studio, "--edit", fleet, recipe, changed)
        run(cli, "check", changed)
        expected = json.loads(original_fleet)
        layers = {o["id"]: o for o in expected["objects"]}
        layers["twin_pennant"]["color"] = "#FFFFFF"
        layers["twin_sail"]["color"] = "#FF00FF"
        if json.loads(changed.read_bytes()) != expected:
            raise RuntimeError("Relative selection changed unexpected layers")
        recipe.write_text(steps + "select-child\n", encoding="utf-8")
        rejected = fleet.with_name("no-child.json")
        run(studio, "--edit", fleet, recipe, rejected, fail=True)
        if rejected.exists() or original_fleet != fleet.read_bytes():
            raise RuntimeError("Failed relative selection changed files")
        print("Fleet relative selection and atomic rejection verified")
        crosswind = Path(directory) / "crosswind.json"
        game = crosswind.with_suffix(".vplay")
        run(studio, "--edit", "examples/empty.json", "examples/crosswind.recipe", crosswind)
        run(cli, "check", crosswind)
        run(cli, "build", crosswind, game)
        summary = json.loads(run(cli, "inspect", crosswind))
        if summary != json.loads(run(cli, "inspect", game)) or summary["collection_controls"] != {
            "required": 4, "arrows": ["down", "right", "up", "left"], "minimum_pointer_collections": 0
        }:
            raise RuntimeError("Unexpected Crosswind controls")
        report = run(player, "--replay", game, "examples/crosswind.replay")
        if report.strip() != b"Replay passed: 14 assertions":
            raise RuntimeError("Unexpected Crosswind assertion count")
        print("Crosswind:", report.decode().strip())
        tandem = Path(directory) / "tandem.json"
        animation = tandem.with_suffix(".vplay")
        run(studio, "--edit", "examples/balloon.json", "examples/tandem.recipe", tandem)
        run(cli, "check", tandem)
        run(cli, "build", tandem, animation)
        report = run(player, "--replay", animation, "examples/tandem.replay")
        if report.strip() != b"Replay passed: 13 assertions":
            raise RuntimeError("Unexpected Tandem assertion count")
        print("Tandem:", report.decode().strip())
        trio = Path(directory) / "trio.json"
        trio_export = trio.with_suffix(".vplay")
        run(studio, "--edit", "examples/empty.json", "examples/trio.recipe", trio)
        run(cli, "check", trio)
        run(cli, "build", trio, trio_export)
        summary = json.loads(run(cli, "inspect", trio))
        if (summary != json.loads(run(cli, "inspect", trio_export))
                or summary["collection_goal"] != 2 or summary["counts"]["collectibles"] != 3):
            raise RuntimeError("Trio inspection lost the goal or available target count")
        if summary["collection_controls"] != {
            "required": 2, "arrows": ["left", "up", "right"], "minimum_pointer_collections": 0
        }:
            raise RuntimeError("Unexpected keyboard coverage for Trio")
        report = run(player, "--replay", trio_export, "examples/trio.replay")
        if report.strip() != b"Replay passed: 17 assertions":
            raise RuntimeError("Unexpected Trio assertion count")
        print("Trio:", report.decode().strip())
        for project in (trio, trio_export):
            data = json.loads(project.read_bytes())
            if data["collection_goal"] != 2:
                raise RuntimeError("Missing fixed goal")
            invalid = project.with_name("invalid-goal" + project.suffix)
            for goal in (None, 0, 4, -1, 1.5, "2"):
                data["collection_goal"] = goal
                invalid.write_text(json.dumps(data), encoding="utf-8")
                run(cli, "inspect", invalid, fail=True)
                if project == trio:
                    run(cli, "check", invalid, fail=True)
                    rejected = trio.with_name("invalid-output.vplay")
                    run(cli, "build", invalid, rejected, fail=True)
                    if rejected.exists():
                        raise RuntimeError("Impossible goal produced an export")
                else:
                    run(player, "--replay", invalid, "examples/trio.replay", fail=True)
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
        if summary["collection_controls"] != {
            "required": 6, "arrows": ["right"], "minimum_pointer_collections": 5
        }:
            raise RuntimeError("Unexpected keyboard coverage for Rush")
        for project in (rush, rush_export):
            if json.loads(project.read_bytes())["time_limit_ms"] != 6000:
                raise RuntimeError("Time limit changed during export")
        report = run(player, "--replay", rush_export, "examples/rush.replay")
        if report.strip() != b"Replay passed: 18 assertions":
            raise RuntimeError("Unexpected Rush assertion count")
        print("Rush:", report.decode().strip())
        svg_checks(player, skiff_export, rush_export, Path(directory))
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
    print("Native Studio, CLI and Player passed in headless mode. No GPU or window was required.")


if __name__ == "__main__":
    main()
