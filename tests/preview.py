"""Build and exercise a fresh, local desktop authoring kit."""
import argparse
import hashlib
from itertools import permutations
import xml.etree.ElementTree as ET
import json
import platform
import re
from typing import NamedTuple
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

import gallery
import check_gallery
from activity import activity
from clean import ROOT, copy_tool, execute

PROJECTS = {"Rush": 18, "Pace": 10, "Skiff": 6, "Fleet": 6, "Trio": 17, "Crosswind": 14, "Tandem": 13}
# Reviewed SVG bytes pin the entire drawing, including order, positions and colors.
GALLERY = {
    "Tandem": (32, "d5b7523136015f1cb9fe010207a761df2bfc746936a34184f1c927ceed98a772"),
    "Crosswind": (5, "de3802bf37438f0d3370d2501657483d9e11cb8df79958034399eff0297a7e56"),
    "Trio": (2, "8301de1d9d0e2947d5edc40205a281effcc9fb2af9d42214283123bb20472493"),
    "Rush": (6, "be1657010d3bf9f4e5ac4d565c7300e33f89a4672cd65479b632bdb171d972c5"),
    "Pace": (6, "f588b21e2ecd7453c4c5c62e92586decc0c4736994b8804a68cd532aad724071"),
    "Fleet": (17, "a92dbe59cd3115f82f8cd0c0e42cdfdabed84e6fc6a395167df9dad7c5a3d8a2"),
    "Skiff": (13, "d0eb152b6026ace12541cacf1b757d709e23692657f11e222afe61d006139025"),
}
DATA = {
    "svg": "drop capsule",
    "vcomp": "probe",
    "vts": "swell rotor pulse marquee vane lamps drop capsule prism glass harbor flight-crew twin-drift pivot fade local-position path-sum scaled-steps local-steps launch-state shuttle sun-clock speed-limit acceleration undo-steps trail palette-steps stride vector-step steps odometer carousel fractional inventory grid-formulas grid-step named-controls named-score controls scoreboard starlock flight docking pilot helm boarding lantern eclipse capacity hold bonus dispatch airmail tickets mooring safety clearance sunvault tidepost",
    "json": "swell rotor pulse marquee vane lamps prism glass harbor controls scoreboard starlock flight sunvault tidepost ball balloon duet empty fireflies lake orbit",
    "vplay": "balloon duet fireflies lake orbit",
    "recipe": "controls scoreboard starlock-board starlock sunvault tidepost beacon catch compass crosswind detour dusk fleet launch lilac pace recolor relay rename flyby reroute restart rewind rush signal skiff trio tandem tempo",
    "replay": ("swell rotor pulse marquee vane lamps swell-pixels rotor-pixels pulse-pixels marquee-pixels vane-pixels lamps-pixels drop drop-pixels capsule capsule-pixels prism prism-pixels glass glass-pixels harbor harbor-pixels flight-crew twin-drift pivot pivot-pixels fade fade-pixels local-position path-sum scaled-steps local-steps launch-state shuttle sun-clock speed-limit acceleration undo-steps trail palette-steps stride vector-step steps odometer carousel fractional inventory controls controls-pixels controls-state scoreboard scoreboard-pixels starlock starlock-pixels docking pilot pilot-pixels helm boarding boarding-pixels lantern eclipse eclipse-pixels capacity capacity-pixels hold hold-pixels bonus bonus-pixels dispatch dispatch-pixels airmail airmail-pixels tickets tickets-pixels flight flight-pixels mooring safety clearance sunvault sunvault-pixels tidepost tidepost-pixels balloon beacon beacon-pixels catch compass crosswind crosswind-pixels crosswind-svg detour duet dusk-pixels fireflies fireflies-pixels fleet fleet-pixels fleet-svg "
               "controls-input launch orbit orbit-pixels pace pace-pixels relay rename flyby reroute restart rewind rewind-frame rush rush-frame rush-pixels signal skiff skiff-pixels trio trio-pixels trio-svg tandem tandem-pixels tandem-svg tempo rush-svg pace-svg skiff-svg"),
}


class Layout(NamedTuple):
    host: str
    suffix: str
    guide: str

    @property
    def launcher(self):
        return "Play" + self.suffix

    def tool(self, name):
        return ROOT / "target" / self.host / "debug" / f"vetorim-{name}{self.suffix}"


def native_layout(system, compiler, machine=None, graphics=False):
    if graphics and system == "darwin" and sys.platform == "darwin":
        translated = subprocess.check_output(["/usr/sbin/sysctl", "-in", "sysctl.proc_translated"],
                                             text=True, timeout=5).strip()
        if translated == "1":
            raise RuntimeError("Metal verification requires native Python without Rosetta")
    hosts = [line[6:] for line in compiler.splitlines() if line.startswith("host: ")]
    if len(hosts) == 1:
        host = hosts[0]
        if system == "darwin":
            architectures = {"arm64": "aarch64-apple-darwin", "x86_64": "x86_64-apple-darwin"}
            if host == architectures.get(machine):
                return Layout(host, "", "docs/author-kit-macos.md")
        if system == "win32" and host == "x86_64-pc-windows-msvc":
            return Layout(host, ".exe", "docs/author-kit.md")
        if system == "linux" and host == "x86_64-unknown-linux-gnu":
            return Layout(host, "", "docs/author-kit-linux.md")
    raise RuntimeError(f"Unsupported kit host: {system} with Rust hosts {hosts}")


def inputs(layout):
    yield layout.guide, "START.md"
    if layout.suffix == ".exe":
        yield "tests/GridStudio.cmd", "GridStudio.cmd"
        yield "tests/FlightStudio.cmd", "FlightStudio.cmd"
        yield "tests/ControlsStudio.cmd", "ControlsStudio.cmd"
        yield "tests/ScoreboardStudio.cmd", "ScoreboardStudio.cmd"
    yield "docs/vetorim-script.md", "docs/vetorim-script.md"
    for item in ("guide.md", "search.py", "vetorim-v1.jsonl"):
        path = f"docs/rag/{item}"
        yield path, path
    for extension, names in DATA.items():
        for name in names.split():
            path = f"examples/{name}.{extension}"
            yield path, path


def verify_svg(name, data):
    elements, digest = GALLERY[name]
    svg = ET.fromstring(data)
    if (svg.tag != "{http://www.w3.org/2000/svg}svg" or svg.get("viewBox") != "0 0 900 540"
            or len(svg) != elements or hashlib.sha256(data).hexdigest() != digest):
        raise RuntimeError(f"Unexpected gallery image for {name}")


def gallery_image(work, dest, name, player):
    scene = dest / f"{name}.vplay"
    script = dest / "examples" / f"{name.lower()}-svg.replay"
    image = dest / "Gallery" / f"{name}.svg"
    before = scene.read_bytes(), script.read_bytes()
    execute(work, player, "--svg", scene, script, image)
    verify_svg(name, image.read_bytes())
    execute(work, player, "--svg", scene, script, image, expected=1)
    verify_svg(name, image.read_bytes())
    if before != (scene.read_bytes(), script.read_bytes()):
        raise RuntimeError("Gallery export changed its inputs")
    return image.relative_to(dest).as_posix()


PIXELS = {"Controls": (9, 10), "Scoreboard": (45, 45), "Bonus": (4, 7), "Hold": (4, 7), "Capacity": (4, 7), "Dispatch": (4, 7), "Airmail": (4, 8), "Starlock": (10, 11), "Boarding": (5, 9), "Tickets": (4, 7), "Flight": (6, 6), "Sunvault": (8, 9), "Tidepost": (12, 12), "Rush": (22, 26), "Pace": (7, 7), "Skiff": (7, 7), "Fleet": (8, 8), "Trio": (9, 11), "Crosswind": (12, 15), "Tandem": (10, 10)}
CAPTURES = ("rush", "rewind")


def adapter_line(stderr, host):
    lines = [line for line in stderr.splitlines() if line.startswith("Pixel checks:")]
    pattern = r"Pixel checks: .+ (IntegratedGpu|DiscreteGpu) Metal" if host.endswith("-apple-darwin") else (
        r"Pixel checks: .+ (IntegratedGpu|DiscreteGpu|Cpu|VirtualGpu|Other) (Vulkan|Dx12)")
    if len(lines) != 1 or not re.fullmatch(pattern, lines[0]):
        raise RuntimeError(f"Missing or unexpected adapter evidence for {host}")
    return lines[0]


def check_graphics(work, dest, name, binary, host, verified):
    script = dest / "examples" / f"{name.lower()}-pixels.replay"
    pixels, assertions = PIXELS[name]
    lines = script.read_text(encoding="utf-8").splitlines()
    if sum(line.startswith("pixel ") for line in lines) != pixels:
        raise RuntimeError(f"Unexpected pixel count for {name}")
    result = subprocess.run([binary, "--replay", script], cwd=work, capture_output=True,
                            encoding="utf-8", timeout=30)
    result.check_returncode()
    evidence = adapter_line(result.stderr, host)
    if result.stdout.strip() != f"Replay passed: {assertions} assertions":
        raise RuntimeError(f"Unexpected graphics report for {name}: {result.stdout}")
    verified.append(name)
    print(f"{name}: {pixels} pixels, {assertions} assertions. {evidence}")


def reject_dark_lamp(work, binary):
    script = work / "dark-lamp.replay"
    script.write_text("click 740 110\npixel 64 44 18263F\n", encoding="utf-8")
    result = subprocess.run([binary, "--replay", script], cwd=work,
                            capture_output=True, encoding="utf-8", timeout=30)
    if result.returncode != 1 or "pixel (64, 44): expected 18263F, got 7AF2CF" not in result.stderr:
        raise RuntimeError(f"Expected the first lamp to light, received {result.stderr}")
    print("Scoreboard rejected an unlit first lamp after earning five points.")


def reject_wrong_overlap(work, binary):
    script = work / "wrong-overlap.replay"
    script.write_text("advance 2050\npixel 417 203 D4F6FC\n", encoding="utf-8")
    result = subprocess.run([binary, "--replay", script], cwd=work,
                            capture_output=True, encoding="utf-8", timeout=30)
    if result.returncode != 1 or "pixel (417, 203): expected D4F6FC, got FFF0D1" not in result.stderr:
        raise RuntimeError(f"Expected the red balloon in front, received {result.stderr}")
    print("Tandem rejected the incorrect overlap color.")


def reject_wrong_arrow(work, binary):
    script = work / "wrong-arrow.replay"
    script.write_text("advance 800\npress left\npixel 650 270 141A38\n", encoding="utf-8")
    result = subprocess.run([binary, "--replay", script], cwd=work,
                            capture_output=True, encoding="utf-8", timeout=30)
    if result.returncode != 1 or "pixel (650, 270): expected 141A38, got 57DCFF" not in result.stderr:
        raise RuntimeError(f"Expected Crosswind's eastern star, received {result.stderr}")
    print("Crosswind rejected the wrong arrow as expected.")


def reject_missing_star(work, binary):
    script = work / "missing-star.replay"
    script.write_text("press left\nadvance 2000\npress right\nwon true\npixel 450 380 151331\n",
                      encoding="utf-8")
    result = subprocess.run([binary, "--replay", script], cwd=work,
                            capture_output=True, encoding="utf-8", timeout=30)
    if result.returncode != 1 or "pixel (450, 380): expected 151331, got 76EAD7" not in result.stderr:
        raise RuntimeError(f"Expected the surviving Trio star, received {result.stderr}")
    print("Trio rejected the missing star as expected.")


def reject_wrong_sail(work, binary):
    script = work / "wrong-sail.replay"
    script.write_text("click 169 146\nadvance 4800\npixel 169 146 FFF6DA\n", encoding="utf-8")
    result = subprocess.run([binary, "--replay", script], cwd=work,
                            capture_output=True, encoding="utf-8", timeout=30)
    if result.returncode != 1 or "pixel (169, 146): expected FFF6DA, got A1F3E5" not in result.stderr:
        raise RuntimeError(f"Expected a Fleet color mismatch, received {result.stderr}")
    print("Fleet rejected the incorrect sail color as expected.")


def reject_wrong_pixel(work, binary):
    script = work / "wrong.replay"
    script.write_text("pixel 150 120 000000\n", encoding="utf-8")
    result = subprocess.run([binary, "--replay", script], cwd=work,
                            capture_output=True, encoding="utf-8", timeout=30)
    if result.returncode != 1 or "pixel (150, 120): expected 000000, got FF7966" not in result.stderr:
        raise RuntimeError(f"Expected a Rush color mismatch, received {result.stderr}")
    print("Rush rejected the incorrect pixel as expected.")


def capture_checks(work, dest, studio, cli, player, host, verified):
    examples = dest / "examples"
    source = work / "rewind.json"
    execute(work, studio, "--edit", examples / "empty.json", examples / "rewind.recipe", source)
    execute(work, cli, "check", source)
    execute(work, cli, "build", source, work / "rewind.vplay")
    for scene, name, probes in [
        (dest / "Rush.vplay", "rush", [(150, 164, "FF7966"), (270, 376, "10192F"),
                                     (750, 376, "FF91B6"), (150, 120, "10192F")]),
        (work / "rewind.vplay", "rewind", [(250, 170, "101B36"), (280, 170, "48DFDA"),
                                           (480, 130, "30486E"), (150, 430, "FFCF43")]),
    ]:
        replay = examples / f"{name}-frame.replay"
        before = scene.read_bytes(), replay.read_bytes()
        output = work / f"{name} frame.bmp"
        result = subprocess.run([player, "--capture", scene, replay, output], cwd=work,
                                capture_output=True, encoding="utf-8", check=True, timeout=30)
        adapter_line(result.stderr, host)
        data = output.read_bytes()
        header = struct.unpack_from("<2sI4xIIIiHHII", data)
        if header != (b"BM", 1458054, 54, 40, 900, 540, 1, 24, 0, 1458000) or len(data) != header[1]:
            raise RuntimeError(f"Unexpected bitmap header: {header}")
        for x, y, color in probes:
            offset = 54 + ((539 - y) * 900 + x) * 3
            if data[offset:offset + 3][::-1].hex().upper() != color:
                raise RuntimeError(f"Incorrect {name} capture at {x}, {y}")
        execute(work, player, "--capture", scene, replay, output, expected=1)
        if output.read_bytes() != data or before != (scene.read_bytes(), replay.read_bytes()):
            raise RuntimeError("Capture overwrote existing data")
        verified.append(name)
        print(f"{name} BMP header, orientation, colors and collision checks passed")


def capture_errors(work, dest, player):
    scene = dest / "Rush.vplay"
    bad = work / "invalid.replay"
    bad.write_text("score 0 6\nscore 5 6\n", encoding="utf-8")
    output = work / "failed.bmp"
    execute(work, player, "--capture", scene, bad, output, expected=1)
    if output.exists():
        raise RuntimeError("Failed replay left an image")
    replay = dest / "examples/rush.replay"
    execute(work, player, "--capture", scene, replay, expected=1)
    execute(work, player, "--capture", scene, replay, output, "extra", expected=1)
    for invalid in [work / "bad.png", work / "bad", work / "stream:bad.bmp"]:
        execute(work, player, "--capture", scene, replay, invalid, expected=1)
        if invalid.exists() or output.exists():
            raise RuntimeError("Invalid capture arguments created files")


def check_auto_keys(work, dest, studio, cli):
    source = dest / "Rush.json"
    before = source.read_bytes()
    recipe = work / "arrows.recipe"
    recipe.write_text("auto-keys\n", encoding="utf-8")
    edited = work / "Keyboard.json"
    execute(work, studio, "--edit", source, recipe, edited)
    report = json.loads(execute(work, cli, "inspect", edited))
    if report["collection_controls"]["minimum_pointer_collections"] != 2:
        raise RuntimeError("Rush must still require two clicks")
    original = json.loads(before)
    changed = json.loads(edited.read_bytes())
    anchors = {"left": (0, 270), "up": (450, 0), "down": (450, 540)}

    def cost(layer, key):
        return sum((layer["pos"][axis] + layer["size"][axis] / 2 - value) ** 2
                   for axis, value in zip("xy", anchors[key]))

    candidates = [o for o in original["objects"] if "key" not in o]
    if len(candidates) != 5 or any("parent" in o for o in candidates):
        raise RuntimeError("Expected five unbound stage targets in Rush")
    optimum = min(sum(cost(o, key) for o, key in zip(order, anchors))
                  for order in permutations(candidates, 3))
    added = [o for o in changed["objects"] if o.get("key") in anchors]
    if len(added) != 3 or sum(cost(o, o["key"]) for o in added) != optimum:
        raise RuntimeError("Suboptimal Rush arrow assignment")
    for layer in added:
        del layer["key"]
    if changed != original or source.read_bytes() != before:
        raise RuntimeError("Arrow assignment changed unrelated data")
    print("Verified the Rush assignment against all 60 possibilities")


def check_rename(work, dest, studio, cli, player):
    base = dest / "Tandem.json"
    before = base.read_bytes()
    recipe = work / "rename-blue.recipe"
    edited = work / "Azure.json"
    export = work / "Azure.vplay"
    recipe.write_text("select-id blue_envelope\nrename azure\n", encoding="utf-8")
    execute(work, studio, "--edit", base, recipe, edited)
    expected = json.loads(before)
    layers = {o["id"]: o for o in expected["objects"]}
    balloon = layers["blue_envelope"]
    if balloon["on_click"] != "toggle blue_envelope" or balloon["key"] != "right":
        raise RuntimeError("Unexpected blue balloon controls")
    balloon.update(id="azure", on_click="toggle azure")
    for child in ("blue_stripe", "blue_panel", "blue_ropeLeft", "blue_ropeRight", "blue_basket"):
        if layers[child]["parent"] != "blue_envelope":
            raise RuntimeError(f"Unexpected parent of {child}")
        layers[child]["parent"] = "azure"
    if json.loads(edited.read_bytes()) != expected:
        raise RuntimeError("Unexpected changes in the Azure scene")
    execute(work, cli, "check", edited)
    execute(work, cli, "build", edited, export)
    replay = work / "azure.replay"
    original = (dest / "examples/tandem.replay").read_text(encoding="utf-8")
    replay.write_text(original.replace("position blue_envelope ", "position azure "), encoding="utf-8")
    report = execute(work, player, "--replay", export, replay)
    if report != "Replay passed: 13 assertions":
        raise RuntimeError(report)
    recipe.write_text("select-id blue_envelope\nrename envelope\n", encoding="utf-8")
    rejected = work / "duplicate.json"
    execute(work, studio, "--edit", base, recipe, rejected, expected=1)
    if rejected.exists() or base.read_bytes() != before:
        raise RuntimeError("Renaming changed the original or wrote a duplicate ID")
    print("Azure passed 13 assertions, exact reference changes and duplicate rejection")


def check_relatives(work, dest, studio, cli, player):
    fleet = dest / "Fleet.json"
    before = fleet.read_bytes()
    recipe = dest / "examples/lilac.recipe"
    edited = work / "Lilac.json"
    export = work / "Lilac.vplay"
    execute(work, studio, "--edit", fleet, recipe, edited)
    expected = json.loads(before)
    sail = next(o for o in expected["objects"] if o["id"] == "twin_sail")
    if sail["color"] != "#A1F3E5":
        raise RuntimeError("Expected the original mint sail")
    sail["color"] = "#D37DFF"
    if json.loads(edited.read_bytes()) != expected:
        raise RuntimeError("Unexpected changes in the Lilac scene")
    execute(work, cli, "check", edited)
    execute(work, cli, "build", edited, export)
    report = execute(work, player, "--replay", export, dest / "examples/fleet.replay")
    if report != "Replay passed: 6 assertions":
        raise RuntimeError(report)
    image = work / "Lilac.svg"
    execute(work, player, "--svg", export, dest / "examples/fleet-svg.replay", image)
    original = (dest / "Gallery/Fleet.svg").read_bytes()
    if original.count(b"#A1F3E5") != 1 or image.read_bytes() != original.replace(b"#A1F3E5", b"#D37DFF"):
        raise RuntimeError("Expected exactly one changed sail in Lilac.svg")
    # Repeat under an opaque stage-sized layer to exclude coordinate-based picking.
    cover = work / "cover.recipe"
    cover.write_text("add rect\nsize 900 540\nplace 0 0\n", encoding="utf-8")
    covered = work / "Covered.json"
    changed = work / "Changed.json"
    execute(work, studio, "--edit", fleet, cover, covered)
    execute(work, studio, "--edit", covered, recipe, changed)
    expected["objects"].append(json.loads(covered.read_bytes())["objects"][-1])
    if json.loads(changed.read_bytes()) != expected or fleet.read_bytes() != before:
        raise RuntimeError("Covered selection altered unrelated data")
    print("Lilac passed six assertions, SVG recoloring and covered selection")


def check_panel(work, dest, tools, launcher):
    studio, cli, player = tools
    samples = dest / "examples"
    generated = work / "Playback.vproj"
    program = work / "Playback.vplay"
    execute(work, studio, "--starter-controls", samples / "flight.json", generated)
    if (generated / "scene.json").read_bytes() != (samples / "controls.json").read_bytes():
        raise RuntimeError("Generated panel differs from the Controls drawing")
    execute(work, cli, "build", generated, program)
    for binary, args in [(player, [program]), (player, [dest / "Controls.vplay"]), (launcher, [])]:
        for script, count in (("controls", 18), ("controls-state", 18), ("controls-input", 21)):
            report = execute(work, binary, "--replay", *args, samples / f"{script}.replay")
            if report != f"Replay passed: {count} assertions":
                raise RuntimeError(report)
    wrong = work / "wrong-input.replay"
    wrong.write_text("press left\nenabled bar1 true\n", encoding="utf-8")
    result = subprocess.run([launcher, "--replay", wrong], cwd=work, capture_output=True,
                            encoding="utf-8", timeout=10)
    if result.returncode != 1 or "enabled bar1: expected true, got false" not in result.stderr:
        raise RuntimeError(f"Expected a blocked pause icon, received {result.stderr}")
    wrong.write_text("space\nclick 387 477\npress left\nspace\ncounter pauses 1\n", encoding="utf-8")
    result = subprocess.run([launcher, "--replay", wrong], cwd=work, capture_output=True,
                            encoding="utf-8", timeout=10)
    if result.returncode != 1 or "counter pauses: expected 1, got 0" not in result.stderr:
        raise RuntimeError(f"Expected global pause to block input, received {result.stderr}")
    print("Controls and generated panel passed behavior and input checks. Wrong input rejected.")


def scripted_project(work, dest, layout, tools, name, count, graphics, verified):
    studio, cli, player = tools
    base = dest / "examples" / name.lower()
    source, script, replay = [base.with_suffix(ext) for ext in (".json", ".vts", ".replay")]
    if name in ("Tickets", "Boarding", "Airmail", "Dispatch", "Hold", "Capacity", "Bonus"):
        source = base.with_name("flight.json")
    if name == "Tickets":
        alternate = work / "Clearance.vplay"
        execute(work, cli, "build", source, "--script", base.with_name("clearance.vts"), alternate)
        report = execute(work, player, "--replay", alternate, base.with_name("clearance.replay"))
        if report != "Replay passed: 21 assertions":
            raise RuntimeError(report)
    if name in ("Sunvault", "Tidepost", "Starlock", "Scoreboard", "Controls"):
        rebuilt = work / f"rebuilt-{name}.json"
        initial = source.with_name("flight.json" if name in ("Scoreboard", "Controls") else "empty.json")
        if name == "Starlock":
            board = work / "board.json"
            execute(work, studio, "--edit", initial, source.with_name("starlock-board.recipe"), board)
            initial = board
        execute(work, studio, "--edit", initial, base.with_suffix(".recipe"), rebuilt)
        if rebuilt.read_bytes() != source.read_bytes():
            raise RuntimeError(f"{name} drawing differs from its recipe")
    export = dest / f"{name}.vplay"
    folder = dest / name
    site = dest / f"{name}-Web"
    project = dest / f"{name}.vproj"
    execute(work, studio, "--project", source, script, project)
    members = {entry.name: entry.read_bytes() for entry in project.iterdir()}
    if (set(members) != {"scene.json", "controller.vts"}
            or json.loads(members["scene.json"]) != json.loads(source.read_bytes())
            or members["controller.vts"] != script.read_bytes()):
        raise RuntimeError(f"Studio saved an unexpected project for {name}")
    execute(work, studio, "--project", source, script, project, expected=1)
    execute(work, cli, "check", project)
    args = [source, "--script", script]
    execute(work, cli, "check", *args)
    baseline = work / f"explicit-{name}.vplay"
    execute(work, cli, "build", *args, baseline)
    execute(work, cli, "build", project, export)
    if baseline.read_bytes() != export.read_bytes():
        raise RuntimeError(f"Project bytecode mismatch for {name}")
    execute(work, player, "--bundle", export, folder)
    if (folder / "project.vplay").read_bytes() != export.read_bytes():
        raise RuntimeError(f"Wrong program in {name}")
    for binary, program in [(player, [export]), (folder / layout.launcher, [])]:
        report = execute(work, binary, "--replay", *program, replay)
        if report != f"Replay passed: {count} assertions":
            raise RuntimeError(report)
    if name == "Controls":
        check_panel(work, dest, tools, folder / layout.launcher)
    if graphics:
        check_graphics(work, dest, name, folder / layout.launcher, layout.host, verified)
    reference = work / f"explicit-{name}"
    execute(work, cli, "web", *args, reference)
    execute(work, cli, "web", project, site)
    pages = ["index.html", "style.css", "player.js"]
    if any(not (site / file).stat().st_size for file in pages):
        raise RuntimeError(f"Empty web output for {name}")
    for file in pages:
        if (site / file).read_bytes() != (reference / file).read_bytes():
            raise RuntimeError(f"Project web mismatch for {name}/{file}")
    releases = [project]
    if name in ("Starlock", "Tidepost"):
        built_in = work / f"Template-{name}.vproj"
        execute(work, studio, "--template", name.lower(), built_in)
        execute(work, studio, "--template", name.lower(), built_in, expected=1)
        if {p.name: p.read_bytes() for p in built_in.iterdir()} != members:
            raise RuntimeError(f"Unexpected embedded project for {name}")
        releases.append(built_in)
    if name == "Starlock":
        grid = work / "Signed-Grid.vproj"
        signed = base.with_name("grid-step.vts")
        execute(work, studio, "--project", source, signed, grid)
        if (grid / "controller.vts").read_bytes() != signed.read_bytes():
            raise RuntimeError("Signed grid controller changed")
        releases.append(grid)
        formulas = base.with_name("grid-formulas.vts")
        editable = work / "FormulaGrid.vproj"
        execute(work, studio, "--project", source, formulas, editable)
        if (editable / "controller.vts").read_bytes() != formulas.read_bytes():
            raise RuntimeError("Formula grid controller changed")
        releases.append(editable)
        overflow = work / "overflow.vts"
        overflow.write_bytes(formulas.read_bytes().replace(b"SCALE:int = 4", b"SCALE:int = 2147483647"))
        rejected_formula = work / "Overflow.vproj"
        execute(work, studio, "--project", source, overflow, rejected_formula, expected=1)
        if rejected_formula.exists():
            raise RuntimeError("Overflow created a project")
        scaled = work / "scaled.vts"
        scaled.write_bytes(formulas.read_bytes().replace(b"SCALE:int = 4", b"SCALE:int = 3"))
        short = work / "short.vplay"
        execute(work, cli, "build", source, "--script", scaled, short)
        steps = work / "short.replay"
        steps.write_text("press up\nposition ship 63 329\nposition cockpit 81 309\n", encoding="utf-8")
        if execute(work, player, "--replay", short, steps) != "Replay passed: 2 assertions":
            raise RuntimeError("Wrong reduced grid movement")
        invalid = work / "unfinished.vts"
        invalid.write_bytes(signed.read_bytes() + b"/* unfinished")
        rejected = work / "Rejected-Grid.vproj"
        execute(work, studio, "--project", source, invalid, rejected, expected=1)
        if rejected.exists():
            raise RuntimeError("Invalid script created an editable project")
    if name in ("Controls", "Scoreboard"):
        variant = work / f"Named-{name}.vproj"
        constants = "named-controls.vts" if name == "Controls" else "named-score.vts"
        execute(work, studio, "--project", source, base.with_name(constants), variant)
        releases.append(variant)
    expected_files = {"project.vplay": export.read_bytes(),
                      **{f"Web/{file}": (site / file).read_bytes() for file in pages}}
    for bundle in releases:
        combined = work / f"release-{bundle.stem}"
        execute(work, cli, "export", bundle, combined)
        execute(work, cli, "export", bundle, combined, expected=1)
        files = {p.relative_to(combined).as_posix(): p.read_bytes()
                 for p in combined.rglob("*") if p.is_file()}
        if files != expected_files:
            raise RuntimeError(f"Combined export mismatch for {bundle.name}")
        print(f"Verified combined export for {bundle.name}")
    for file, data in members.items():
        if (project / file).read_bytes() != data:
            raise RuntimeError(f"Changed project source for {name}/{file}")
    print(f"{name} matched explicit exports and passed {count} assertions in Player and launcher")
    return {export.name, *(f"{project.name}/{file}" for file in members), f"{name}/{layout.launcher}", f"{name}/project.vplay",
            *(f"{site.name}/{file}" for file in pages)}


def package(dest, layout, graphics=False, progress=lambda step: None):
    verified, captures = [], []
    progress("Copying tools and examples")
    dest.mkdir()
    expected = set()
    for filename, relative in inputs(layout):
        src = ROOT / filename
        if not src.is_file() or src.resolve() != src:
            raise RuntimeError(f"Missing or redirected input: {filename}")
        target = dest / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, target)
        expected.add(relative)
    tools = []
    for name in ("studio", "cli", "player"):
        src = layout.tool(name)
        if src.resolve() != src:
            raise RuntimeError(f"Redirected tool: {name}")
        tools.append(copy_tool(src, dest))
        expected.add(src.name)
    studio, cli, player = tools
    with tempfile.TemporaryDirectory(prefix="Vetorim kit ") as tmp:
        work = Path(tmp)
        progress("Verifying retrieval index")
        search = dest / "docs/rag/search.py"
        corpus = work / "index.jsonl"
        execute(work, Path(sys.executable), "-B", search, "--jsonl", corpus)
        if corpus.read_bytes() != (dest / "docs/rag/vetorim-v1.jsonl").read_bytes():
            raise RuntimeError("Outdated authoring index")
        edits = work / "edit.recipe"
        edits.write_text("background 201743\n", encoding="utf-8")
        (dest / "Gallery").mkdir()
        for name, count in PROJECTS.items():
            progress(f"Testing {name} exports and launchers")
            recipe = dest / "examples" / f"{name.lower()}.recipe"
            replay = recipe.with_suffix(".replay")
            source = dest / f"{name}.json"
            export = dest / f"{name}.vplay"
            folder = dest / name
            base = dest / {"Fleet": "Skiff.json", "Tandem": "examples/balloon.json"}.get(name, "examples/empty.json")
            original = base.read_bytes()
            execute(work, studio, "--edit", base, recipe, source)
            execute(work, cli, "check", source)
            before = source.read_bytes()
            modified = work / source.name
            execute(work, studio, "--edit", source, edits, modified)
            changed = json.loads(before)
            changed["background"] = "#201743"
            if source.read_bytes() != before or json.loads(modified.read_bytes()) != changed:
                raise RuntimeError(f"Unexpected edit to {name}")
            execute(work, cli, "check", modified)
            execute(work, cli, "build", modified, work / export.name)
            execute(work, cli, "build", source, export)
            if json.loads(execute(work, cli, "inspect", source)) != json.loads(execute(work, cli, "inspect", export)):
                raise RuntimeError(f"Inspection mismatch for {name}")
            execute(work, player, "--bundle", export, folder)
            if (folder / "project.vplay").read_bytes() != export.read_bytes():
                raise RuntimeError(f"Bundle differs from {export.name}")
            for binary, args in [(player, [work / export.name]), (folder / layout.launcher, [])]:
                report = execute(work, binary, "--replay", *args, replay)
                if report != f"Replay passed: {count} assertions":
                    raise RuntimeError(report)
            if base.read_bytes() != original:
                raise RuntimeError(f"Changed base scene for {name}")
            expected.add(gallery_image(work, dest, name, player))
            if graphics:
                check_graphics(work, dest, name, folder / layout.launcher, layout.host, verified)
            expected.update([source.name, export.name, f"{name}/{layout.launcher}", f"{name}/project.vplay"])
            print(f"{name} passed {count} assertions on each of the edited and bundled scenes")
        for name, count in [("Controls", 18), ("Scoreboard", 94), ("Bonus", 14), ("Hold", 12), ("Capacity", 9), ("Dispatch", 15), ("Airmail", 16), ("Flight", 13), ("Sunvault", 20), ("Tidepost", 30), ("Tickets", 16), ("Boarding", 14), ("Starlock", 29)]:
            progress(f"Testing {name} controller and exports")
            expected.update(scripted_project(work, dest, layout, tools, name, count, graphics, verified))
        progress("Rendering the offline gallery")
        expected.update(gallery.build(work, dest, player, layout))
        check_gallery.check(dest)
        progress("Generating an editable MovieClip controller")
        starter = work / "Starter.vproj"
        execute(work, studio, "--starter", dest / "examples/flight.json", "envelope", starter)
        program = work / "starter.vplay"
        execute(work, cli, "build", starter, program)
        steps = work / "starter.replay"
        steps.write_text("click 185 173\ncounter clicks 1\nadvance 800\nposition envelope 100 82\n"
                         "click 185 173\ncounter clicks 2\nadvance 4100\nposition envelope 564 142\n",
                         encoding="utf-8")
        if execute(work, player, "--replay", program, steps) != "Replay passed: 4 assertions":
            raise RuntimeError("Generated starter mismatch")
        print("Generated MovieClip passed four checks")
        group = work / "Tracks.vproj"
        drawing = dest / "examples/flight.json"
        execute(work, studio, "--starter-group", drawing, "envelope", "basket", group)
        program = work / "Tracks.vplay"
        execute(work, cli, "build", group, program)
        steps = work / "tracks.replay"
        steps.write_text("click 185 173\nadvance 800\nposition envelope 100 82\nposition badge 174 304\n"
                         "click 185 315\nadvance 800\nposition badge 174 304\nclick 740 110\ncounter clicks 2\n"
                         "restart\ncounter clicks 0\n", encoding="utf-8")
        if execute(work, player, "--replay", program, steps) != "Replay passed: 5 assertions":
            raise RuntimeError("Generated timeline controls mismatch")
        print("Shared MovieClip controls passed five checks")
        progress("Checking automatic arrows in Rush")
        check_auto_keys(work, dest, studio, cli)
        progress("Checking layer renaming in Tandem")
        check_rename(work, dest, studio, cli, player)
        progress("Checking relative selection in Fleet")
        check_relatives(work, dest, studio, cli, player)
        capture_errors(work, dest, player)
        if graphics:
            progress("Checking GPU captures")
            capture_checks(work, dest, studio, cli, player, layout.host, captures)
            reject_wrong_pixel(work, dest / "Rush" / layout.launcher)
            reject_wrong_sail(work, dest / "Fleet" / layout.launcher)
            reject_missing_star(work, dest / "Trio" / layout.launcher)
            reject_wrong_arrow(work, dest / "Crosswind" / layout.launcher)
            reject_dark_lamp(work, dest / "Scoreboard" / layout.launcher)
            reject_wrong_overlap(work, dest / "Tandem" / layout.launcher)
    progress("Checking kit inventory")
    guide = (dest / "START.md").read_text(encoding="utf-8")
    listing = next(line for line in guide.splitlines() if "each have a .vproj folder" in line)
    for project in dest.glob("*.vproj"):
        if project.stem not in listing.replace(",", "").split():
            raise RuntimeError(f"Missing editable project in guide: {project.name}")
    if "Inside the stage" not in guide or "Click Pause twice" in guide:
        raise RuntimeError("Distinguish stage controls from the web player pause button")
    for filename, relative in inputs(layout):
        if (dest / relative).read_bytes() != (ROOT / filename).read_bytes():
            raise RuntimeError(f"Changed kit input: {relative}")
    actual = {p.relative_to(dest).as_posix() for p in dest.rglob("*") if p.is_file()}
    if actual != expected:
        raise RuntimeError(f"Unexpected inventory: {actual ^ expected}")
    if graphics:
        if sorted(verified) != sorted(PIXELS) or sorted(captures) != sorted(CAPTURES):
            raise RuntimeError("Incomplete or duplicate kit graphics results")
        if layout.host.endswith("-apple-darwin"):
            print("Metal kit verified: " + json.dumps(dict(launchers=sorted(verified), captures=sorted(captures))))
    print(f"Verified {len(actual)} files in {dest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--graphics", action="store_true", help="Verify offscreen pixels in all bundled launchers")
    args = parser.parse_args()
    with activity("preview-kit") as update:
        update("Checking host and destination")
        compiler = subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True)
        layout = native_layout(sys.platform, compiler, platform.machine(), args.graphics)
        print(f"Building native kit for {layout.host}", flush=True)
        output = args.folder.absolute()
        if output.exists() or output.is_symlink():
            raise SystemExit("Choose a new folder")
        update("Building native tools")
        subprocess.run(["cargo", "build", "--locked", "--offline", "--workspace", "--target", layout.host,
                        "--target-dir", ROOT / "target"],
                       cwd=ROOT, check=True, timeout=180)
        package(output, layout, graphics=args.graphics, progress=update)
        update("Kit verified")
