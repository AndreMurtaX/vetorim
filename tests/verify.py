"""Check package dependencies and retrieval data offline."""
import json
import os
import sys
import re
import runpy
import shutil
import tempfile
from unittest.mock import patch
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
doc = (root / "docs/architecture.md").read_text(encoding="utf-8")
table = doc.split("| Package | Direct internal dependencies |")[1].split("###")[0]
expected = {}
for row in table.splitlines():
    names = re.findall(r"`(vetorim-[a-z]+)`", row)
    if names:
        expected[names[0]] = set(names[1:])
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--offline", "--no-deps", "--format-version", "1"], cwd=root))
actual = {p["name"]: {d["name"] for d in p["dependencies"]
                      if d["kind"] is None and d["name"].startswith("vetorim-")}
          for p in metadata["packages"]}
assert actual == expected, (expected, actual)
assert len(actual) == 15
rag = runpy.run_path(str(root / "docs/rag/search.py"))
rows = (root / "docs/rag/vetorim-v1.jsonl").read_text(encoding="utf-8").splitlines()
assert [json.loads(row) for row in rows] == list(rag["records"]())
records = list(rag["records"]())
assert len({r["id"] for r in records}) == len(records)
# Redirected Windows streams may otherwise inherit an ANSI code page.
search_script = root / "docs/rag/search.py"
for encoding in ("cp1252", "ascii"):
    env = dict(os.environ, PYTHONIOENCODING=encoding + ":strict")
    def pipe(script, *argv):
        data = subprocess.check_output([sys.executable, "-B", script, *argv],
                                       cwd=root, env=env, timeout=10)
        return data.decode("utf-8").replace("\r\n", "\n")
    hits = rag["search"]("Ctrl+O")
    text = "".join(f"[{hit['id']}] {hit['source']} | {hit['title']}\n{hit['text']}\n\n" for hit in hits)
    assert "→" in text and pipe(search_script, "Ctrl+O") == text
    assert json.loads(pipe(search_script, "--json", "Ctrl+O")) == hits
    assert json.loads(pipe(search_script, "--json", "overlapping", "balloons")) == rag["search"]("overlapping balloons")
    assert json.loads(pipe(search_script, "--json", "--", "--project"))[0]["id"] == "pair-sources"
    assert json.loads(pipe(search_script, "--json", "zzmissing-zzmissing")) == []
    summary = (root / "docs/development.md").read_text(encoding="utf-8").split("## Protocol")[0].strip()
    assert summary in pipe(root / "tests/status.py")
with tempfile.TemporaryDirectory() as scratch:
    index = Path(scratch) / "index.jsonl"
    for args in (["--json"], ["--json", " "], ["--json", "--jsonl", index, "ball"]):
        result = subprocess.run([sys.executable, "-B", search_script, *args],
                                cwd=root, capture_output=True, timeout=10)
        assert result.returncode == 2 and not result.stdout and not index.exists()
    assert pipe(search_script, "--jsonl", index) == ""
    assert index.read_text(encoding="utf-8").splitlines() == rows

for name, base, _ in rag["WORKFLOWS"]:
    assert (root / f"examples/{base}.json").is_file()
    assert rag["search"](name)[0]["id"] == "workflow-" + name
assert "--project" not in rag["compounds"]("--project-extra pre--project --project2")
assert rag["compounds"]("front-tree-extra Shift+Ctrl+B myfront-tree") == {
    "front-tree-extra", "shift+ctrl+b", "myfront-tree"
}
for partial in ("éfront-tree", "front-treeé", "Shift+Vñ", "Shift+Vé",
                "front-tree\u0301", "Shift+V\u0301", "船front-tree", "Shift+V2"):
    assert not rag["compounds"](partial) & {"front-tree", "shift+v"}, partial
assert rag["search"]("front-treeé fleet")[0]["id"] == "workflow-fleet"
assert not rag["search"]("zzmissing-zzmissing")
assert not rag["search"]("")
for title in ("Starlock", "Tidepost"):
    name = title.lower()
    launcher = root / f"{title}Studio.cmd"
    command = fr'run --locked --offline -p vetorim-studio -- "examples\{name}.json" --script "examples\{name}.vts"'
    assert "call cargo " + command in launcher.read_text(encoding="ascii").splitlines()
    if os.name == "nt":
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder) / "Workspace with spaces"
            (work / "examples").mkdir(parents=True)
            shutil.copyfile(launcher, work / launcher.name)
            # Limit command lookup to the isolated fixture. Never start a window.
            (work / "cargo.cmd").write_text("@echo off\necho called %*\nexit /b %STUB_EXIT%\n", encoding="ascii")
            for missing, status in (("Cargo.toml", 1), (fr"examples\{name}.json", 1),
                                    (fr"examples\{name}.vts", 1), (None, 7), (None, 0)):
                result = subprocess.run(
                    [os.environ["ComSpec"], "/d", "/c", "call", str(work / launcher.name), "ignored"],
                    cwd=folder, timeout=5, input="\n", capture_output=True, text=True,
                    env=dict(os.environ, PATH=str(work), PATHEXT=".CMD", STUB_EXIT=str(status)))
                assert result.returncode == status, result
                if missing:
                    assert "Missing " + missing in result.stdout and "called " not in result.stdout, result
                    (work / missing).touch()
                else:
                    assert result.stdout.splitlines().count("called " + command) == 1, result

reference = (root / "docs/vetorim-script.md").read_text(encoding="utf-8")
for rule in ('intRef      = member [ "[" ( index | intConstant ) "]" ]',
             'fixed       = integer | [ "-" ] ( intConstant | member "." ( "length" | "capacity" ) | conversion )',
             'intOperand  = fixed | intRef | liveLength', 'action      = call | assignment | updateRef', 'updateRef   = intRef | member "[" intField "]"',
             'threshold   = intRef', '| ( intRef | liveLength ) ("=="'):
    assert rule in reference, rule

for query, expected in (
    ("five workflows workspace tour", "workspace-tour"),
    ("scanline Video sequence", "scanline-video"),
    ("airlock Audio pcm8", "airlock-audio"),
    ("lagoon BMP Image", "lagoon-image"),
    ("manifest TextInput bindText", "manifest-input"),
    ("mixer Slider bindThumb", "mixer-slider"),
    ("weatherdesk ComboBox bindList", "weatherdesk-combo"),
    ("presets radioButton bindChoice", "presets-radio"),
    ("overlays checkbox gridTick", "overlays-checkbox"),
    ("switchboard lettering Label", "switchboard-label"),
    ("outpost landscapes SceneGroup", "outpost-scenes"),
    ("navigate sunrise dusk labels", "daybreak-labels"),
    ("daybreak one-shot scene frame cues", "daybreak-scene-frames"),
    ("duplex nested symbol clocks", "duplex-group-playback"),
    ("coincident track markers distinct key time", "studio-track-navigation"),
    ("four local tracks panel quarter water", "studio-track-overview"),
    ("studio shape target editor handles", "studio-shape-target"),
    ("swell shape tween curved paths", "swell-shape-tween"),
    ("studio rotation curve quarter turns", "studio-rotation-curve"),
    ("rotor rotation keyframes turns", "rotor-rotation-keys"),
    ("studio opacity curve graph editing", "studio-opacity-curve"),
    ("pulse timeline opacity keyframes", "pulse-opacity-keys"),
    ("studio add text edit text commands", "studio-edit-text"),
    ("marquee vector lettering", "marquee-lettering"),
    ("studio transform handles mirror shortcuts", "studio-transform-handles"),
    ("vane authored rotation mirrored", "vane-transforms"),
    ("studio grouping siblings", "studio-group-layers"),
    ("lamps display groups", "lamps-groups"),
    ("drop svg cubic handle", "drop-cubic-import"),
    ("capsule svg import", "capsule-import"),
    ("studio gradient editing recipes", "studio-gradient-edit"),
    ("prism linear gradient", "prism-gradient"),
    ("glass.json opacity percent", "glass-opacity"),
    ("studio vertex editing control points", "studio-vertices"),
    ("studio pen tool Bezier drawing", "studio-pen"),
    ("harbor.json custom path sail", "harbor-path"),
    ("closed contour geometry Bezier handles", "closed-contour"),
    ("flight-crew.vts inherited instance methods", "flight-crew"),
    ("twin-drift.vts typed instances extends new", "twin-drift"),
    ("pivot.vts rotation scaleX scaleY", "pivot"),
    ("native transformed rendering set_transform", "native-transform"),
    ("affine geometry inverse picking", "affine-geometry"),
    ("fade.vts inherited alpha", "fade"),
    ("local-position.vts fractional coordinates", "local-position"),
    ("path-sum.vts bounded for loops", "bounded-for"),
    ("scaled-steps.vts typed parameters return", "numeric-helpers"),
    ("local-steps.vts numeric local variables", "numeric-locals"),
    ("StarlockStudio.cmd", "workspace-launch"),
    ("TidepostStudio.cmd", "workspace-launch"),
    ("pause resume buttons inherited input", "workflow-controls"),
    ("score meter five lamps", "workflow-scoreboard"),
    ("FlightStudio.cmd", "preview-location"),
    ("Vetorim-Desktop-P41.zip", "desktop-snapshot"),
    ("launch-state.vts String fields Unicode", "launch-state"),
    ("shuttle.vts Number comparisons", "fractional-condition"),
    ("sun-clock.vts TimerEvent.TIMER", "sun-clock"),
    ("speed-limit.vts Math.min Math.max", "speed-limit"),
    ("acceleration.vts live Number expressions", "live-formula"),
    ("undo-steps.vts typed pop results", "undo-steps"),
    ("trail.vts Array.withCapacity", "bounded-array"),
    ("palette-steps.vts reverse fill", "array-methods"),
    ("stride.vts dynamic fractional indices", "stride-array"),
    ("vector-step.vts velocity", "fraction-array"),
    ("steps.vts live moveBy", "runtime-axes"),
    ("odometer.vts mutable Number", "live-number"),
    ("carousel.vts variable cursor", "live-indices"),
    ("fractional.vts Math.round", "number-constants"),
    ("inventory.vts Array<int> items.length", "typed-arrays"),
    ("probe.vcomp component library", "reusable-components"),
    ("BrowserCheck.cmd Chromium template replays", "vs67-browser"),
    ("syntax highlighting error underline", "syntax-overlay"),
    ("drag keyframes retime", "visual-retiming"),
    ("covered objects Layers panel", "layer-tree"),
    ("properties panel local coordinates", "object-properties"),
    ("Windows Design and Preview command bar", "studio-command-bar"),
    ("GridStudio.cmd", "portable-formulas"),
    ("GridRelease", "portable-grid"),
    ("grid-formulas.vts", "formula-grid"),
    ("calculate moveBy axis offsets", "movement-formulas"),
    ("checked constant arithmetic", "constant-arithmetic"),
    ("fine millisecond navigation", "fine-seek"),
    ("purple destination markers", "destination-markers"),
    ("scrub preview timeline", "preview-timeline"),
    ("native_script_correction", "native-correction"),
    ("Check script before saving", "check-draft"),
    ("script error column", "diagnostic-caret"),
    ("multiline comments", "block-comments"),
    ("grid-step.vts", "grid-step"),
    ("native_template_workflow", "template-reload"),
    ("New Starlock game", "template-menu"),
    ("New Tidepost animation", "template-menu"),
    ("--template", "built-in-project"),
    ("--project", "pair-sources"),
    ("export desktop web together", "dual-export"),
    ("F11", "studio-release"),
    ("Boolean constants button input", "named-switches"),
    ("private integer constant score meter", "named-steps"),
    ("select-next", "shape"), ("FRONT-tree", "parent"), ("back-tree", "parent"), ("duplicate-tree", "workflow-fleet"),
    ("auto-keys", "workflow-crosswind"), ("Shift+V", "capture"), ("shift+w", "keyboard"),
    ("Ctrl+B", "capture"), ("How to use `front-tree` in Fleet", "parent"),
):
    hits = rag["search"](query)
    assert 1 <= len(hits) <= 3 and hits[0]["id"] == expected, (query, [d["id"] for d in hits])
    assert hits == rag["search"](query.lower())
for guide in (rag["search"]("grid-step.vts")[0]["text"],
              (root / "docs/vetorim-script.md").read_text(encoding="utf-8")):
    assert "requires VS51 for its block comment" in guide
    assert "P41 includes the uncommented VS50 version" in guide
location = rag["search"]("FlightStudio.cmd")[0]["text"]
assert all(word in location for word in ("P41 source ZIP", "P44 portable", "Status.cmd", "packaging templates"))
readme = (root / "README.md").read_text(encoding="utf-8")
assert "20 standalone launchers" in readme and "13 scripted projects" in readme
assert all("P35 Windows kit" not in text for text in [readme, *(r["text"] for r in records)])
assert "P44 Windows kit" in next(r["text"] for r in records if r["id"] == "inspect-input")
for entry, scene, script, output in [("named-steps", "scoreboard", "named-score", "named"),
                                     ("named-switches", "controls", "named-controls", "switches")]:
    instructions = next(r["text"] for r in records if r["id"] == entry)
    assert f"./vetorim-cli build examples/{scene}.json --script examples/{script}.vts {output}.vplay" in instructions
    assert f"./vetorim-player --replay {output}.vplay examples/{scene}.replay" in instructions
    assert "target/" not in instructions
fleet = rag["search"]("duplicate hierarchy boats")[0]
assert fleet["id"] == "workflow-fleet"
combined = "\n".join((root / f"examples/{name}.recipe").read_text(encoding="utf-8").rstrip("\n")
                     for name in ("skiff", "fleet"))
assert f"```recipe\n{combined}\n```" in fleet["text"]
for query, name in (("overlapping balloons", "tandem"), ("reverse direction shuttle", "rewind"), ("linear smooth easing", "pace"), ("star diamond polygon", "beacon"), ("sailboat width height", "skiff"), ("timed game countdown", "rush"), ("any two stars fixed collection goal", "trio"), ("arrow key controls", "compass"), ("automatically assign free arrows", "crosswind"), ("moving targets game", "catch"), ("autoplay off period", "launch"),
                    ("bind-id then-id", "relay"), ("weighted leg durations", "tempo"), ("reorder remove destinations", "reroute"), ("insert destination before stop", "flyby"),
                    ("rename layers", "rename"), ("pause moving circle", "signal")):
    assert "workflow-" + name in [r["id"] for r in rag["search"](query)], query
assert rag["search"]("slider speed mixer")[0]["id"] == "mixer-slider"
assert rag["search"]("play sound audio airlock")[0]["id"] == "airlock-audio"
assert rag["search"]("six hexadecimal digits fill")[0]["id"] == "shape"
assert rag["search"]("Ctrl+O")[0]["id"] == "save"
assert rag["search"]("F2")[0]["id"] == "recipe"
assert rag["search"]("inspect world coordinates actions")[0]["id"] == "inspect"
for term in ("capture", "motion", "click", "validate", "shape", "collect", "replay", "parent", "recipe", "program", "standalone", "timing"):
    assert rag["search"](term)[0]["id"] == term
print(len(actual), "packages,", sum(map(len, actual.values())), "dependencies,", len(rows), "records OK")

# The documentation and sample source are part of the release contract.
for document in [*root.glob("*.md"), *(root / "docs").rglob("*.md")]:
    for href in re.findall(r"\]\(([^)]+)\)", document.read_text(encoding="utf-8")):
        if "://" not in href and not href.startswith("#"):
            assert (document.parent / href.split("#")[0]).is_file(), (document, href)
for row in map(json.loads, rows):
    assert (root / row["source"]).is_file(), row["source"]
assert "Use English for all project content" in (root / "AGENTS.md").read_text(encoding="utf-8")
assert "## Project language" in doc

clean = runpy.run_path(str(root / "tests/clean.py"))
same_export = clean["same_export"]
assert not same_export(b'{"playing":true}', b'{"playing":1}')
assert not same_export(b'{"x":1}', b'{"x":1.0}')
assert same_export(b'{\r\n  "playing":true\r\n}\r\n', b'{\n  "playing":true\n}')

# Simulate permission failures without changing host or source permissions.

with tempfile.TemporaryDirectory(prefix="vetorim-tools-") as tmp:
    source = Path(tmp) / "sample"
    source.write_bytes(b"test fixture")
    for case, checks, message in [
        ("input", [False], "Build output is not executable"),
        ("output", [True, False], "Cannot execute copied tool"),
        ("collision", [True], "Tool destination already exists"),
    ]:
        dest = Path(tmp) / case
        dest.mkdir()
        target = dest / source.name
        if case == "collision":
            target.write_bytes(b"existing")
        with patch("os.access", side_effect=checks):
            try:
                clean["copy_tool"](source, dest)
            except RuntimeError as error:
                assert message in str(error), error
            else:
                raise AssertionError(case)
        if case == "input":
            assert not target.exists()
        elif case == "collision":
            assert target.read_bytes() == b"existing"
    dest = Path(tmp) / "valid"
    dest.mkdir()
    with patch("os.access", side_effect=[True, True]), patch("shutil.copymode", wraps=shutil.copymode) as mode:
        copied = clean["copy_tool"](source, dest)
        mode.assert_called_once()
    assert copied.read_bytes() == source.read_bytes() == b"test fixture"

# Verify native kit layouts without executing foreign binaries.
preview = runpy.run_path(str(root / "tests/preview.py"))
assert set(preview["GALLERY"]) == set(preview["PROJECTS"]) == {"Skiff", "Pace", "Rush", "Fleet", "Trio", "Crosswind", "Tandem"}
for name, (count, _) in preview["GALLERY"].items():
    impostor = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 540">' + "<rect/>" * count + "</svg>"
    try:
        preview["verify_svg"](name, impostor.encode())
    except RuntimeError:
        pass
    else:
        raise AssertionError(f"Accepted incorrect {name} artwork")
layout_for = preview["native_layout"]
windows = "host: x86_64-pc-windows-msvc"
linux = "host: x86_64-unknown-linux-gnu"
apple = "host: aarch64-apple-darwin"
intel = "host: x86_64-apple-darwin"
for compiler, machine in [(apple, "arm64"), (intel, "x86_64")]:
    layout = layout_for("darwin", compiler, machine)
    assert layout.launcher == "Play" and layout.suffix == ""
    assert layout.guide == "docs/author-kit-macos.md"
    assert layout.tool("player") == root / "target" / compiler[6:] / "debug" / "vetorim-player"
    items = list(preview["inputs"](layout))
    assert items[0] == (layout.guide, "START.md")
    assert all((root / src).is_file() for src, _ in items)
    assert len(set(out for _, out in items)) == len(items)
    assert layout_for("darwin", compiler, machine, True) == layout
    for system, cpu, graphics in [("darwin", "", True), ("darwin", "", False),
                                  ("darwin", "arm64" if machine == "x86_64" else "x86_64", True),
                                  ("darwin", "arm64" if machine == "x86_64" else "x86_64", False),
                                  ("linux", machine, False), ("win32", machine, False)]:
        try:
            layout_for(system, compiler, cpu, graphics)
        except RuntimeError:
            pass
        else:
            raise AssertionError((system, compiler, cpu, graphics))

for system, compiler, suffix, guide in [
    ("win32", windows, ".exe", "docs/author-kit.md"),
    ("linux", linux, "", "docs/author-kit-linux.md"),
]:
    layout = layout_for(system, compiler)
    assert layout.launcher == "Play" + suffix
    assert layout.tool("studio") == root / "target" / compiler[6:] / "debug" / ("vetorim-studio" + suffix)
    files = list(preview["inputs"](layout))
    assert files[0] == (guide, "START.md")
    assert (("tests/GridStudio.cmd", "GridStudio.cmd") in files) == (system == "win32")
    assert ("examples/grid-formulas.vts", "examples/grid-formulas.vts") in files
    assert (root / "tests/GridStudio.cmd").read_text() == (
        root / "tests/FlightStudio.cmd").read_text().replace(
            r'examples\flight.json"', r'examples\starlock.json" --script ".\examples\grid-formulas.vts"')
    assert (("tests/ScoreboardStudio.cmd", "ScoreboardStudio.cmd") in files) == (system == "win32")
    if system == "win32":
        assert (root / "tests/ScoreboardStudio.cmd").read_text() == (
            root / "tests/FlightStudio.cmd").read_text().replace(r"examples\flight.json", "Scoreboard.vproj")
        assert r'".\vetorim-studio.exe" ".\Scoreboard.vproj"' in (
            root / "tests/ScoreboardStudio.cmd").read_text().splitlines()
    assert len(set(out for _, out in files)) == len(files)
    assert all((root / src).is_file() for src, _ in files)
for system, compiler in [("win32", linux), ("linux", windows), ("linux", ""), ("darwin", linux),
                         ("linux", linux + "\n" + linux), ("linux", "host: ../../invalid")]:
    try:
        layout_for(system, compiler)
    except RuntimeError:
        pass
    else:
        raise AssertionError((system, compiler))

subprocess.run([sys.executable, "-B", "tests/documentation.py"], cwd=root, check=True, timeout=15)
subprocess.run([sys.executable, "-B", "tests/test_activity.py"], cwd=root, check=True, timeout=15)
subprocess.run([sys.executable, "-B", "tests/test_source_kit.py"], cwd=root, check=True, timeout=15)
subprocess.run([sys.executable, "-B", "tests/test_web_report.py"], cwd=root, check=True, timeout=15)
subprocess.run([sys.executable, "-B", "tests/test_mac_mini.py"], cwd=root, check=True, timeout=15)
subprocess.run([sys.executable, "-B", "tests/test_ubuntu.py"], cwd=root, check=True, timeout=15)
subprocess.run([sys.executable, "-B", "tests/test_native.py"], cwd=root, check=True, timeout=15)
