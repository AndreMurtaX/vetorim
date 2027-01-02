"""Run physical Apple Silicon checks locally or from a trusted SSH client."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile
import traceback

import browser_pair
import native
import safari
import source_kit
import templates
import ubuntu
from clean import ROOT

TARGET = ROOT / "target"
HOST = browser_pair.MAC
ALIAS = TARGET / "mac-host.txt"
# Only the sender's allowlisted snapshot is accepted. Never check out untrusted PRs.
BOOT = """
import hashlib, io, os, platform, subprocess, sys, tempfile, zipfile
if platform.system() != 'Darwin' or platform.machine() != 'arm64' or sys.version_info < (3, 10):
    sys.exit('Expected Apple Silicon and native Python 3.10 or newer')
data = sys.stdin.buffer.read()
if hashlib.sha256(data).hexdigest() != sys.argv[1]:
    sys.exit('Source transfer mismatch')
with tempfile.TemporaryDirectory(prefix='vetorim-mac-') as folder:
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        archive.extractall(folder)
    sys.exit(subprocess.call([sys.executable, '-B', '-u', 'tests/mac_mini.py'],
                             cwd=os.path.join(folder, 'vetorim'), stdin=subprocess.DEVNULL))
"""


def configure():
    extras = ["~/_tools/cargo/bin", "~/.cargo/bin", "/opt/homebrew/bin", "/usr/local/bin"]
    os.environ.update(CARGO_TARGET_DIR=str(TARGET), CARGO_INCREMENTAL="0",
                      PATH=os.pathsep.join([os.environ["PATH"], *map(os.path.expanduser, extras)]))


def local():
    if platform.system() != "Darwin" or native.architecture("Darwin") != "arm64":
        raise RuntimeError("Run on an Apple Silicon Mac or use --ssh with a trusted alias")
    configure()
    out = Path(tempfile.mkdtemp(dir=TARGET, prefix="physical-mac-"))
    print("Local evidence", out)
    before = native.fingerprint()
    results = {}

    def stage(name, action):
        print("Checking", name, flush=True)
        try:
            action()
            results[name] = True
        except Exception:
            traceback.print_exc()
            results[name] = False

    def cargo(*args):
        subprocess.run(["cargo", *args, "--locked", "--target", HOST], cwd=ROOT,
                       check=True, timeout=900)

    cargo("fetch")
    cargo("build", "--workspace", "--offline")
    binary = TARGET / HOST / "debug"
    stage("native", lambda: native.verify(out / "native.json", True, print, mac_kit=True))
    stage("ember", lambda: cargo("test", "--offline", "-p", "vetorim-render", "--example", "ember_run"))

    def gallery():
        cargo("build", "--offline", "-p", "vetorim-render", "--example", "ember_run")
        folder = out / "gallery"
        subprocess.run([binary / "examples" / "ember_run", "--gallery", folder],
                       cwd=ROOT, check=True, timeout=120)
        for level in range(3):
            for view in ("title", "race", "jump", "pause", "edge", "idle", "win"):
                bmp = folder / f"{level}-{view}.bmp"
                if bmp.stat().st_size < 900 * 540 * 3 or bmp.read_bytes()[:2] != b"BM":
                    raise RuntimeError("Invalid gallery capture " + bmp.name)

    stage("gallery", gallery)
    with tempfile.TemporaryDirectory(dir=TARGET) as work:
        baseline = templates.check(Path(work), compare=True, binary_dir=binary, hosted_mac=True)
    stage("chrome", lambda: browser_pair.run_mac_chrome(baseline))
    stage("safari", lambda: safari.verify(TARGET, binary, baseline))
    if before != native.fingerprint():
        raise RuntimeError("Source changed during validation")
    report = dict(inputs_sha256=before, host=HOST, checks=results)
    if results["native"]:
        report["native"] = ubuntu.check_report((out / "native.json").read_bytes(), before, HOST, True, True)
    (out / "result.json").write_text(json.dumps(report, indent=2), encoding="utf8")
    print("VETORIM_MAC_RESULT " + json.dumps(report), flush=True)
    if not all(results.values()):
        raise RuntimeError("Failed checks " + ", ".join(k for k, ok in results.items() if not ok))


def remote(alias):
    if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_-]*", alias):
        raise ValueError("Expected an SSH host alias")
    payload, _ = source_kit.snapshot(ROOT)
    digest = hashlib.sha256(payload).hexdigest()
    out = Path(tempfile.mkdtemp(dir=TARGET, prefix="mac-client-"))
    print("Evidence", out, flush=True)
    session = ubuntu.remote(alias, BOOT, [digest, "physical", HOST], payload, 3600)
    (out / "session.log").write_bytes(f"Snapshot SHA256 {digest}\nSSH exit {session.returncode}\n".encode() + session.stdout)
    print(session.stdout.decode("utf8", "replace"), flush=True)
    rows = [line for line in session.stdout.splitlines() if line.startswith(b"VETORIM_MAC_RESULT ")]
    result = json.loads(rows[0].split(b" ", 1)[1]) if len(rows) == 1 else None
    expected = dict.fromkeys(("native", "ember", "gallery", "chrome", "safari"), True)
    if (session.returncode or not result or result.get("host") != HOST
            or result.get("checks") != expected or any(v is not True for v in result["checks"].values()) or result.get("inputs_sha256") != native.fingerprint()):
        raise RuntimeError("No matching complete Mac pass. See " + str(out / "session.log"))
    ubuntu.check_report(json.dumps(result["native"]), native.fingerprint(), HOST, True, True)
    (out / "result.json").write_text(json.dumps(result, indent=2), encoding="utf8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ssh", nargs="?", const="", help="Trusted OpenSSH alias or target/mac-host.txt")
    args = parser.parse_args()
    TARGET.mkdir(exist_ok=True)
    if sys.version_info < (3, 10) or not __debug__:
        sys.exit("Use Python 3.10 or newer with assertions enabled")
    if args.ssh is None:
        local()
    else:
        remote(args.ssh or ALIAS.read_text(encoding="utf8").strip())
