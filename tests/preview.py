"""Build and exercise a fresh, local Windows or Linux authoring kit."""
import argparse
import json
from typing import NamedTuple
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

from activity import activity
from clean import ROOT, copy_tool, execute

PROJECTS = {"Rush": 18, "Pace": 10}
DATA = {
    "json": "ball balloon duet empty fireflies lake orbit",
    "vplay": "balloon duet fireflies lake orbit",
    "recipe": "beacon catch compass detour dusk launch pace recolor relay rename restart rewind rush signal skiff tempo",
    "replay": ("balloon beacon beacon-pixels catch compass detour duet dusk-pixels fireflies fireflies-pixels "
               "launch orbit orbit-pixels pace pace-pixels relay rename restart rewind rewind-frame rush rush-frame rush-pixels signal skiff skiff-pixels tempo"),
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


def native_layout(system, compiler):
    hosts = [line[6:] for line in compiler.splitlines() if line.startswith("host: ")]
    if len(hosts) == 1:
        host = hosts[0]
        if system == "win32" and host == "x86_64-pc-windows-msvc":
            return Layout(host, ".exe", "docs/author-kit.md")
        if system == "linux" and host == "x86_64-unknown-linux-gnu":
            return Layout(host, "", "docs/author-kit-linux.md")
    raise RuntimeError(f"Unsupported kit host: {system} with Rust hosts {hosts}")


def inputs(layout):
    yield layout.guide, "START.md"
    for item in ("guide.md", "search.py", "vetorim-v1.jsonl"):
        path = f"docs/rag/{item}"
        yield path, path
    for extension, names in DATA.items():
        for name in names.split():
            path = f"examples/{name}.{extension}"
            yield path, path


def check_graphics(work, dest, name, binary):
    script = dest / "examples" / f"{name.lower()}-pixels.replay"
    pixels, assertions = {"Rush": (22, 26), "Pace": (7, 7)}[name]
    lines = script.read_text(encoding="utf-8").splitlines()
    if sum(line.startswith("pixel ") for line in lines) != pixels:
        raise RuntimeError(f"Unexpected pixel count for {name}")
    result = subprocess.run([binary, "--replay", script], cwd=work, capture_output=True,
                            encoding="utf-8", timeout=30)
    result.check_returncode()
    evidence = [line for line in result.stderr.splitlines() if line.startswith("Pixel checks: ")]
    if len(evidence) != 1 or len(evidence[0].split()) < 5:
        raise RuntimeError(f"Missing adapter evidence for {name}")
    if result.stdout.strip() != f"Replay passed: {assertions} assertions":
        raise RuntimeError(f"Unexpected graphics report for {name}: {result.stdout}")
    print(f"{name}: {pixels} pixels, {assertions} assertions. {evidence[0]}")


def reject_wrong_pixel(work, binary):
    script = work / "wrong.replay"
    script.write_text("pixel 150 120 000000\n", encoding="utf-8")
    result = subprocess.run([binary, "--replay", script], cwd=work,
                            capture_output=True, encoding="utf-8", timeout=30)
    if result.returncode != 1 or "pixel (150, 120): expected 000000, got FF7966" not in result.stderr:
        raise RuntimeError(f"Expected a Rush color mismatch, received {result.stderr}")
    print("Rush rejected the incorrect pixel as expected.")


def capture_checks(work, dest, studio, cli, player):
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
        execute(work, player, "--capture", scene, replay, output)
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


def package(dest, layout, graphics=False, progress=lambda step: None):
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
        for name, count in PROJECTS.items():
            progress(f"Testing {name} exports and launchers")
            recipe = dest / "examples" / f"{name.lower()}.recipe"
            replay = recipe.with_suffix(".replay")
            source = dest / f"{name}.json"
            export = dest / f"{name}.vplay"
            folder = dest / name
            execute(work, studio, "--edit", dest / "examples/empty.json", recipe, source)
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
            if graphics:
                check_graphics(work, dest, name, folder / layout.launcher)
            expected.update([source.name, export.name, f"{name}/{layout.launcher}", f"{name}/project.vplay"])
            print(f"{name} passed {count} assertions on each of the edited and bundled scenes")
        capture_errors(work, dest, player)
        if graphics:
            progress("Checking GPU captures")
            capture_checks(work, dest, studio, cli, player)
            reject_wrong_pixel(work, dest / "Rush" / layout.launcher)
    progress("Checking kit inventory")
    actual = {p.relative_to(dest).as_posix() for p in dest.rglob("*") if p.is_file()}
    if actual != expected:
        raise RuntimeError(f"Unexpected inventory: {actual ^ expected}")
    print(f"Verified {len(actual)} files in {dest}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--graphics", action="store_true", help="Verify offscreen pixels in both bundled launchers")
    args = parser.parse_args()
    with activity("preview-kit") as update:
        update("Checking host and destination")
        layout = native_layout(sys.platform, subprocess.check_output(["rustc", "-vV"], cwd=ROOT, text=True))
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
