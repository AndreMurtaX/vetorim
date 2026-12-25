"""Check package dependencies and retrieval data offline."""
import json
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
for name, base, _ in rag["WORKFLOWS"]:
    assert (root / f"examples/{base}.json").is_file()
    assert rag["search"](name)[0]["id"] == "workflow-" + name
for query, name in (("reverse direction shuttle", "rewind"), ("linear smooth easing", "pace"), ("star diamond polygon", "beacon"), ("sailboat width height", "skiff"), ("timed game countdown", "rush"), ("arrow key controls", "compass"), ("moving targets game", "catch"), ("autoplay off period", "launch"),
                    ("bind-id then-id", "relay"), ("weighted leg durations", "tempo"),
                    ("rename layers", "rename"), ("pause moving circle", "signal")):
    assert "workflow-" + name in [r["id"] for r in rag["search"](query)], query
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

# Verify both native kit layouts without executing foreign binaries.
preview = runpy.run_path(str(root / "tests/preview.py"))
layout_for = preview["native_layout"]
windows = "host: x86_64-pc-windows-msvc"
linux = "host: x86_64-unknown-linux-gnu"
for system, compiler, suffix, guide in [
    ("win32", windows, ".exe", "docs/author-kit.md"),
    ("linux", linux, "", "docs/author-kit-linux.md"),
]:
    layout = layout_for(system, compiler)
    assert layout.launcher == "Play" + suffix
    assert layout.tool("studio") == root / "target" / compiler[6:] / "debug" / ("vetorim-studio" + suffix)
    files = list(preview["inputs"](layout))
    assert files[0] == (guide, "START.md")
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
