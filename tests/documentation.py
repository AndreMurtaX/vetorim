"""Verify the documentation hub and reproduce its examples without running Markdown as code."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile

import source_kit
from clean import ROOT


PAGES = ("README", "getting-started", "studio", "api", "script-api", "cookbook", "assistant", "studio-architecture")


def check_guides():
    inventory = set(source_kit.names())
    pages = {ROOT / "docs" / f"{name}.md" for name in PAGES}
    index = ROOT / "docs/README.md"
    linked = set()
    for page in pages:
        if page.relative_to(ROOT).as_posix() not in inventory:
            raise ValueError(f"Missing guide in source kit: {page.name}")
        for href in re.findall(r"\]\(([^)]+)\)", page.read_text(encoding="utf-8")):
            if "://" in href:
                continue
            path, _, fragment = href.partition("#")
            target = (page.parent / path).resolve() if path else page
            if not target.is_file() or target.relative_to(ROOT).as_posix() not in inventory:
                raise ValueError(f"Missing source kit link in {page.name}: {href}")
            if page == index:
                linked.add(target)
            if fragment:
                headings = re.findall(r"^#{1,6} (.+)$", target.read_text(encoding="utf-8"), re.M)
                anchors = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in headings}
                if fragment not in anchors:
                    raise ValueError(f"Missing heading in {page.name}: {href}")
    if pages - linked - {index}:
        raise ValueError(f"Unlisted documentation: {pages - linked - {index}}")
    # Each expression in the quick reference must appear in its cited controller.
    api = (ROOT / "docs/api.md").read_text(encoding="utf-8")
    rows = [row for row in api.splitlines() if row.startswith("| `")]
    if not rows:
        raise ValueError("Empty API quick reference")
    for row in rows:
        link = re.search(r"\]\((\.\./examples/[\w-]+\.vts)\)", row)
        if not link:
            raise ValueError(f"Missing controller link: {row}")
        controller = (index.parent / link[1]).read_text(encoding="utf-8")
        for expression in re.findall(r"`([^`]+)`", row.split("|")[1]):
            if expression + ";" not in controller:
                raise ValueError(f"Missing example expression: {expression}")
    print("Documentation index, headings, API examples and source kit links passed")


def walkthroughs(binaries):
    def run(tool, *args):
        exe = binaries / ("vetorim-" + tool + (".exe" if os.name == "nt" else ""))
        return subprocess.run([exe, *args], cwd=ROOT, stdout=subprocess.PIPE, check=True,
                              text=True, timeout=15).stdout.strip()

    def replay(game, checks, expected):
        result = run("player", "--replay", game, checks)
        if result != f"Replay passed: {expected} assertions":
            raise ValueError(f"Unexpected replay result for {game.name}: {result}")
        print(game.name, result)

    with tempfile.TemporaryDirectory() as folder:
        out = Path(folder)
        scene, game = out / "rush.json", out / "rush.vplay"
        run("studio", "--edit", "examples/empty.json", "examples/rush.recipe", scene)
        run("cli", "check", scene)
        run("cli", "build", scene, game)
        replay(game, "examples/rush.replay", 18)
        run("cli", "web", scene, out / "Web")
        for name in ("index.html", "player.js", "style.css"):
            if not (out / "Web" / name).read_bytes():
                raise ValueError(f"Empty browser export: {name}")

        drawing = "examples/mixer.json"
        controller = ROOT / "examples/mixer.vts"
        checks = ROOT / "examples/mixer.replay"
        run("cli", "check", drawing, "--script", controller)
        run("cli", "build", drawing, "--script", controller, out / "mixer.vplay")
        replay(out / "mixer.vplay", checks, 19)

        # Keep the original replay intact and check the two predicted changes independently.
        draft, variant = out / "preset.vts", out / "preset.replay"
        source = controller.read_text(encoding="utf-8")
        original = checks.read_text(encoding="utf-8")
        if source.count("speed.value = 25;") != 1 or original.count(
                "counter pace 25\nposition speedKnob 305 150\ncounter glow 30") != 1:
            raise ValueError("Review the documented Mixer preset exercise")
        draft.write_text(source.replace("speed.value = 25;", "speed.value = 40;"), encoding="utf-8")
        variant.write_text(original.replace("counter pace 25\nposition speedKnob 305 150",
                                            "counter pace 40\nposition speedKnob 380 150"), encoding="utf-8")
        run("cli", "check", drawing, "--script", draft)
        run("cli", "build", drawing, "--script", draft, out / "preset.vplay")
        replay(out / "preset.vplay", variant, 19)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, help="also run the examples with these built tools")
    args = parser.parse_args()
    check_guides()
    if args.bin_dir:
        walkthroughs(args.bin_dir.resolve(strict=True))
