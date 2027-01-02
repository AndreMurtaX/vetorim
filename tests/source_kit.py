"""Assemble the reviewed source inventory and verify a fresh offline extraction."""
import argparse
import hashlib
import io
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile
import zipfile

from activity import activity
from clean import ROOT, build_parent, inventory
from preview import DATA


def names():
    paths = set(inventory())
    paths.update(("VerifyMac.cmd", "tests/mac_mini.py", "tests/test_mac_mini.py"))
    paths.update(("tests/browser_pair.py", "tests/safari.py", "VerifyBrowsers.cmd", ".github/workflows/vs67.yml"))
    paths.update(("tests/gallery.html", "tests/web_host.js", "tests/web_report.js", "tests/web_report_test.cjs", "tests/test_web_report.py"))
    paths.update(("tests/FlightStudio.cmd", "tests/GridStudio.cmd", "tests/ScoreboardStudio.cmd", "tests/ControlsStudio.cmd"))
    paths.update(("AGENTS.md", "BrowserCheck.cmd", "README.md", "vetorim.md", ".gitignore", "Fireflies.cmd", "FlightStudio.cmd",
                  "StarlockStudio.cmd", "SpiresStudio.cmd", "TidepostStudio.cmd", "Player.cmd", "Studio.cmd", "Status.cmd", "START.md"))
    paths.update(f"docs/{name}.md" for name in (
        "README", "getting-started", "studio", "api", "script-api", "cookbook", "assistant", "studio-architecture",
        "architecture", "workflows", "vetorim-script", "arquitetura", "continuidade", "development", "platforms",
        "author-kit", "author-kit-linux", "author-kit-macos"))
    paths.update(("docs/rag/guide.md", "docs/rag/search.py", "docs/rag/vetorim-v1.jsonl"))
    paths.update(f"tests/{name}.py" for name in (
        "documentation", "activity", "test_activity", "bundle", "clean", "desktop", "graphics", "gallery", "check_gallery", "preview", "retrieval", "source_kit",
        "status", "templates", "ubuntu", "test_ubuntu", "workflows", "native", "test_native", "test_graphics", "test_source_kit", "validate", "verify", "web"))
    for extension, items in DATA.items():
        paths.update(f"examples/{item}.{extension}" for item in items.split())
    paths.update(("docs/api_catalog.py", "docs/api_search.py", "docs/api-catalog.json", "tests/check_api.py"))
    paths.add("crates/vetorim-render/examples/ember_run.rs")
    paths.update(("docs/ember-release.md", "crates/vetorim-render/examples/ember_run/art.rs",
                  "crates/vetorim-render/examples/ember_run/sound.rs"))
    return sorted(paths)


def safe_name(name):
    return all(re.fullmatch(r"[A-Za-z0-9_.-]+", piece)
               and not piece.endswith(".")
               and not re.fullmatch(r"CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9]", piece.split(".")[0], re.I)
               for piece in name.split("/"))


def read_input(root, name):
    if not safe_name(name):
        raise ValueError(f"Unsafe member: {name}")
    path = root
    for piece in name.split("/"):
        path = path / piece
        info = path.lstat()
        if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400):
            raise ValueError(f"Redirected input: {name}")
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or path.resolve(strict=True) != path:
        raise ValueError(f"Expected an ordinary single-link file: {name}")
    return path.read_bytes()


def snapshot(root):
    files = {}
    for name in names():
        files["vetorim/" + name] = read_input(root, name)
    if len({name.casefold() for name in files}) != len(files):
        raise ValueError("Case-insensitive name collision")
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        for name, data in files.items():
            entry = zipfile.ZipInfo(name)
            entry.create_system = 3
            entry.external_attr = (stat.S_IFREG | 0o644) << 16
            archive.writestr(entry, data, compress_type=zipfile.ZIP_DEFLATED)
    return buffer.getvalue(), files


def extract_checked(payload, files, directory):
    with zipfile.ZipFile(io.BytesIO(payload)) as archive:
        if archive.namelist() != list(files):
            raise ValueError("Unexpected ZIP inventory")
        for name, expected in files.items():
            if not safe_name(name) or archive.read(name) != expected:
                raise ValueError(f"Invalid ZIP member: {name}")
            path = directory / name
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open("xb") as output:
                output.write(archive.read(name))
            if path.read_bytes() != expected:
                raise ValueError(f"Extraction mismatch: {name}")


def build(output, progress=lambda step: None, *, templates=False):
    progress("Checking destination")
    if output.suffix.lower() != ".zip" or ":" in output.name or output.exists() or output.is_symlink():
        raise ValueError("Choose a fresh .zip path")
    progress("Reading source inventory")
    payload, files = snapshot(ROOT)
    with tempfile.TemporaryDirectory(prefix="vetorim-source-", dir=build_parent()) as tmp:
        directory = Path(tmp)
        progress("Verifying archive members")
        extract_checked(payload, files, directory)
        checkout = directory / "vetorim"
        env = os.environ.copy()
        for key in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_TARGET"):
            env.pop(key, None)
        env.update(CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(checkout / "target"),
                   CARGO_BUILD_BUILD_DIR="{workspace-root}/target", CARGO_PROFILE_DEV_DEBUG="0")
        progress("Validating extracted workspace offline")
        subprocess.run([sys.executable, "-B", "tests/validate.py"], cwd=checkout,
                       env=env, check=True, timeout=240)
        if templates:
            for script, step in (("templates", "Checking embedded projects and signed movement"),
                                 ("desktop", "Running desktop replays from the extraction")):
                progress(step)
                subprocess.run([sys.executable, "-B", f"tests/{script}.py"], cwd=checkout,
                               env=env, check=True, timeout=240)
    progress("Writing and verifying ZIP")
    with output.open("xb") as stream:
        stream.write(payload)
    if output.read_bytes() != payload:
        raise RuntimeError("Written archive differs from the verified snapshot")
    print(f"Verified {len(files)} files in {output}")
    print(f"SHA-256 {hashlib.sha256(payload).hexdigest()}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--templates", action="store_true",
                        help="Also run template and desktop replays with Node and GPU access")
    args = parser.parse_args()
    with activity("source-kit") as update:
        build(args.output, update, templates=args.templates)
        update("Archive verified")
