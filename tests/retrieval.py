"""Replay the actual fenced snippets from the local JSONL corpus."""
import json
from pathlib import Path
import re
import subprocess
import tempfile

import check_api

ROOT = Path(__file__).resolve().parents[1]
SCRIPTED = {"starlock": 29, "tidepost": 30, "controls": 36, "scoreboard": 94}
EXPECTED = {**SCRIPTED, "tandem": 13, "rewind": 10, "pace": 10, "beacon": 6, "skiff": 6, "fleet": 6, "rush": 18, "trio": 17, "compass": 9, "crosswind": 14, "catch": 5, "signal": 4, "launch": 8, "relay": 6, "tempo": 6, "flyby": 6, "reroute": 5, "detour": 4, "rename": 6}


def run(*args, timeout=10):
    return subprocess.check_output(args, cwd=ROOT, timeout=timeout)


def extract(name, text):
    # The generated format uses canonical fences. Reject alternate spellings
    # rather than letting Markdown readers see blocks the runner skipped.
    expected = {"recipe", "replay"}
    if name == "starlock":
        expected.add("setup")
    if name in SCRIPTED:
        expected.add("vts")
    files = {}
    active = None
    lines = text.splitlines()
    for index, line in enumerate(lines):
        if "```" not in line and "~~~" not in line:
            continue
        if active is None:
            ext = line[3:]
            if line != "```" + ext or ext not in expected or ext in files:
                raise ValueError(f"Unexpected opening fence for {name}")
            active, start = ext, index + 1
        else:
            content = "\n".join(lines[start:index])
            if line != "```" or not content.strip():
                raise ValueError(f"Invalid {active} block for {name}")
            files[active] = content
            active = None
    if active is not None or set(files) != expected:
        raise ValueError(f"Missing or incomplete blocks for {name}")
    return files


def check_controller_blocks(name, text, files):
    if name in SCRIPTED:
        block = f"```vts\n{files['vts']}\n```"
        invalid = [text.replace(block, ""), text + "\n" + block]
    else:
        invalid = [text + "\n```vts\nunexpected\n```"]
    for ext in ("recipe", "replay"):
        invalid.append(text.replace(f"```{ext}\n{files[ext]}\n```", ""))
    invalid.extend([text + "\n```vts \nunexpected\n```", text + "\n```vts\n```",
                    text + "\n~~~vts\nunexpected\n~~~",
                    text + "\n> ```vts\n> unexpected\n> ``` ",
                    text + "\n- ~~~vts\n  unexpected\n  ~~~"])
    for sample in invalid:
        try:
            extract(name, sample)
        except ValueError:
            continue
        raise RuntimeError(f"Invalid controller block count accepted for {name}")


PROJECT_STEPS = (
    ("vetorim-studio", "--project", "scene.json", "controller.vts", "editable.vproj"),
    ("vetorim-cli", "check", "editable.vproj"),
    ("vetorim-cli", "build", "editable.vproj", "saved.vplay"),
    ("vetorim-cli", "web", "editable.vproj", "saved-site"),
    ("vetorim-player", "--replay", "saved.vplay", "checks.replay"),
)


def validate_steps(text):
    lines = [line for line in text.splitlines() if line.startswith(("vetorim-studio ", "vetorim-cli ", "vetorim-player "))]
    if lines != [" ".join(step) for step in PROJECT_STEPS] or text.count("--project") != 1:
        raise ValueError("Unexpected project commands")


def check_saved_project(apps, folder, name, text, source, export, site):
    validate_steps(text)
    for wrong in (text.replace("saved.vplay checks.replay", "missing.vplay checks.replay"),
                  text.replace("--project", "--starter"), text.replace("editable.vproj", "other.vproj"),
                  text.replace("vetorim-cli check editable.vproj\n", "")):
        try:
            validate_steps(wrong)
        except ValueError:
            continue
        raise RuntimeError(f"Accepted stale commands for {name}")
    # Only run fixed argument vectors. Never execute arbitrary text from a record.
    with tempfile.TemporaryDirectory(dir=folder) as scratch:
        base = Path(scratch)
        (base / "scene.json").write_bytes(source.read_bytes())
        (base / "controller.vts").write_bytes((folder / f"{name}.vts").read_bytes())
        command, *args = PROJECT_STEPS[0]
        subprocess.run([apps[command], *args], cwd=base, check=True, timeout=10, capture_output=True)
        saved = folder / f"{name}-saved"
        saved.mkdir()
        (base / "editable.vproj").rename(saved / "editable.vproj")
    for command, *args in PROJECT_STEPS[1:-1]:
        subprocess.run([apps[command], *args], cwd=saved, check=True, timeout=10, capture_output=True)
    if (saved / "saved.vplay").read_bytes() != export.read_bytes():
        raise ValueError(f"Saved bytecode differs for {name}")
    def pages(path):
        return {p.name: p.read_bytes() for p in path.iterdir()}
    if pages(saved / "saved-site") != pages(site):
        raise ValueError(f"Saved web export differs for {name}")
    (saved / "checks.replay").write_bytes((folder / f"{name}.replay").read_bytes())
    command, *args = PROJECT_STEPS[-1]
    result = subprocess.check_output([apps[command], *args],
                                     cwd=saved, timeout=10)
    if result.strip() != f"Replay passed: {EXPECTED[name]} assertions".encode():
        raise RuntimeError(f"Unexpected saved replay verdict for {name}")


def main():
    build = run("cargo", "build", "--locked", "--offline", "--workspace",
                "--message-format=json", timeout=80)
    apps = {}
    for line in build.splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable"):
            apps[message["target"]["name"]] = message["executable"]
    check_api.verify(apps["vetorim-cli"], apps["vetorim-player"])
    records = (ROOT / "docs/rag/vetorim-v1.jsonl").read_text(encoding="utf-8").splitlines()
    seen = set()
    with tempfile.TemporaryDirectory(prefix="vetorim-retrieval-") as directory:
        folder = Path(directory)
        for record in map(json.loads, records):
            if not record["id"].startswith("workflow-"):
                continue
            name = record["id"][9:]
            if name not in EXPECTED or name in seen:
                raise ValueError(f"Unexpected workflow {name}")
            seen.add(name)
            text = record["text"]
            base = re.match(r"Base source: (examples/(?:empty|orbit|balloon|flight)\.json)\n", text)
            if not base:
                raise ValueError(f"Missing base source for {name}")
            files = extract(name, text)
            check_controller_blocks(name, text, files)
            if name in ("controls", "scoreboard"):
                if base[1] != "examples/flight.json":
                    raise ValueError(f"Wrong base for {name}")
                for ext in ("recipe", "replay", "vts"):
                    expected = (ROOT / f"examples/{name}.{ext}").read_text(encoding="utf-8").rstrip("\n")
                    if name == "controls" and ext == "replay":
                        state = (ROOT / "examples/controls-state.replay").read_text(encoding="utf-8")
                        expected += "\nrestart\n" + state.rstrip("\n")
                    if files[ext] != expected:
                        raise ValueError(f"Unexpected {ext} for {name}")
            for ext, content in files.items():
                (folder / f"{name}.{ext}").write_text(content, encoding="utf-8")
            initial = base[1]
            if "setup" in files:
                initial = folder / f"{name}-board.json"
                run(apps["vetorim-studio"], "--edit", base[1], folder / f"{name}.setup", initial)
            source = folder / f"{name}.json"
            export = folder / f"{name}.vplay"
            run(apps["vetorim-studio"], "--edit", initial, folder / f"{name}.recipe", source)
            args = []
            if name in SCRIPTED:
                reference = ROOT / f"examples/{name}.json"
                if json.loads(source.read_bytes()) != json.loads(reference.read_bytes()):
                    raise ValueError(f"Scene drift for {name}")
                args = ["--script", folder / f"{name}.vts"]
                site = folder / f"{name}-site"
                run(apps["vetorim-cli"], "web", source, *args, site)
                if {file.name for file in site.iterdir() if file.stat().st_size} != {"index.html", "style.css", "player.js"}:
                    raise ValueError(f"Incomplete export for {name}")
            run(apps["vetorim-cli"], "check", source, *args)
            run(apps["vetorim-cli"], "build", source, *args, export)
            result = run(apps["vetorim-player"], "--replay", export, folder / f"{name}.replay")
            if result.strip() != f"Replay passed: {EXPECTED[name]} assertions".encode():
                raise RuntimeError(f"Unexpected replay verdict for {name}")
            if name in SCRIPTED:
                check_saved_project(apps, folder, name, text, source, export, site)
        for scene, controller, missing in (
            ("starlock", "tidepost", "day"),
            ("controls", "scoreboard", "cover1"),
            ("scoreboard", "controls", "pausePad"),
        ):
            mismatch = subprocess.run(
                [apps["vetorim-cli"], "check", folder / f"{scene}.json", "--script", folder / f"{controller}.vts"],
                cwd=ROOT, capture_output=True, timeout=10,
            )
            if mismatch.returncode == 0 or f"unknown scene object {missing}".encode() not in mismatch.stderr:
                raise RuntimeError(f"Expected a binding error for {controller} on {scene}")
    if seen != set(EXPECTED):
        raise ValueError(f"Missing workflows: {set(EXPECTED) - seen}")
    print(f"Verified {len(seen)} retrieved examples and {sum(EXPECTED.values())} assertions")


if __name__ == "__main__":
    main()
