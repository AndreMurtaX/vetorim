"""Check a fresh source snapshot on an existing Ubuntu SSH host."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import uuid

import native
import source_kit
from activity import TARGET, activity

HOST = "x86_64-unknown-linux-gnu"
MAC = "aarch64-apple-darwin"
OPTIONS = ["-T", "-o", "BatchMode=yes", "-o", "StrictHostKeyChecking=yes",
           "-o", "ConnectTimeout=8", "-o", "ForwardAgent=no", "-o", "ClearAllForwardings=yes"]

# Receive only the ZIP whose digest was supplied over the authenticated SSH channel.
# No shared-folder watcher, persistent checkout or background process is needed.
REMOTE = r"""
import hashlib, io, json, os, platform, re, subprocess, sys, tempfile, zipfile
from pathlib import Path
digest = sys.argv[1]
payload = sys.stdin.buffer.read()
if hashlib.sha256(payload).hexdigest() != digest:
    raise SystemExit("Archive checksum mismatch")
target = sys.argv[3]
if target == "aarch64-apple-darwin":
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("Expected Apple Silicon macOS")
elif target != "x86_64-unknown-linux-gnu" or platform.system() != "Linux" or platform.machine() != "x86_64" or platform.freedesktop_os_release().get("ID") != "ubuntu":
    raise SystemExit("Expected Ubuntu x86_64")
os.environ["PATH"] = str(Path.home() / ".cargo/bin") + os.pathsep + os.environ["PATH"]
with tempfile.TemporaryDirectory(prefix="vetorim-check-", dir=Path.home()) as tmp:
    with zipfile.ZipFile(io.BytesIO(payload)) as archive:
        archive.extractall(tmp)
    root = Path(tmp) / "vetorim"
    extra = []
    if sys.argv[4:]:
        if target != "aarch64-apple-darwin" or sys.argv[4:] not in (["metal"], ["metal-kit"]):
            raise SystemExit("Unexpected graphics mode")
        extra = ["--graphics"] + (["--mac-kit"] if sys.argv[4] == "metal-kit" else [])
    print(target, "archive verified. Starting", "Metal tests." if extra else "headless tests.", file=sys.stderr, flush=True)
    if sys.argv[2] == "fetch":
        subprocess.run(["cargo","fetch","--locked","--target",target],
                       cwd=root, check=True, timeout=90, stdout=sys.stderr)
    result = subprocess.run([sys.executable,"-B","tests/native.py","target/host.json", *extra],
                            cwd=root, capture_output=True, timeout=540)
    if result.returncode:
        log = (result.stdout + result.stderr).decode("utf-8", errors="replace")
        print(log[-6000:], file=sys.stderr)
        failures = re.findall(r"^test ([a-zA-Z0-9_:]+) \.\.\. FAILED$", log, re.M)
        print(json.dumps({"failed": failures[:12], "exit": result.returncode}))
        sys.exit(1)
    print((root / "target/host.json").read_text(encoding="utf-8"))
"""

ADVISOR = r"""
import subprocess, sys, tempfile
with tempfile.TemporaryDirectory(prefix="vetorim-summary-") as folder:
    result = subprocess.run(["codex", "exec", "--sandbox", "read-only", "--ephemeral",
                             "--skip-git-repo-check", "--color", "never", "-"],
                            input=sys.stdin.buffer.read(), cwd=folder, capture_output=True, timeout=90)
    if result.returncode or not result.stdout.strip():
        raise SystemExit("Codex summary unavailable. Check codex login status on Ubuntu.")
    sys.stdout.buffer.write(result.stdout)
"""


def remote(alias, script, args, data, timeout):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]*", alias):
        raise ValueError("Expected a simple SSH host alias")
    ssh = Path(os.environ["SystemRoot"]) / "System32/OpenSSH/ssh.exe" if os.name == "nt" else "ssh"
    command = shlex.join(["python3", "-I", "-c", script, *args])
    # The Mac uses the SSH account's configured shell and its existing Cargo path.
    if args[2:3] != [MAC]:
        command = shlex.join(["bash", "-lc", "exec " + command])
    return subprocess.run([ssh, *OPTIONS, alias, command], input=data, stdout=subprocess.PIPE,
                          timeout=timeout)


def valid_metal(value):
    packages = {row[0] for row in native.graphics.suites("Darwin", "")}
    return (isinstance(value, dict) and set(value) == packages
            and all(isinstance(devices, list) and devices and all(
                isinstance(item, dict) and item.get("backend") == "Metal"
                and item.get("device") in ("IntegratedGpu", "DiscreteGpu")
                for item in devices) for devices in value.values()))


def check_report(data, fingerprint, host=HOST, metal=False, mac_kit=False):
    report = json.loads(data)
    if not (isinstance(report, dict) and report.get("version") == 1
            and report.get("inputs_sha256") == fingerprint and report.get("host") == host
            and isinstance(report.get("os"), dict)
            and ((host == MAC and report["os"].get("system") == "Darwin")
                 or (host == HOST and report["os"].get("system") == "Linux"
                     and report["os"].get("distribution") == "ubuntu"
                     and report["os"].get("version") == "26.04"))
            and type(report.get("quick_tests")) is int and report["quick_tests"] > 0
            and report.get("replays") == native.EXPECTED
            and "graphics" in report and (
                host == MAC and valid_metal(report["graphics"]) if metal else report["graphics"] is None)
            and (report.get("hidden_appkit") == list(native.graphics.APPKIT) if metal
                 else "hidden_appkit" not in report)
            and (metal and report.get("metal_kit") == native.expected_kit() if mac_kit
                 else "metal_kit" not in report)
            and report.get("visible_interaction") == "unverified"):
        raise ValueError("Unexpected native report or different source inputs")
    return report


def advise(alias, summary, path):
    prompt = ("Summarize the following Vetorim test evidence in English in at most four lines. "
              "Do not run commands or use tools. State what remains unverified. "
              "Never infer GPU or browser support. " + json.dumps(summary))
    try:
        result = remote(alias, ADVISOR, [], prompt.encode(), 110)
        if result.returncode or not result.stdout.strip():
            raise RuntimeError("No Codex response")
        with path.open("xb") as output:
            output.write(result.stdout)
        print("Codex summary:", path)
    except (OSError, RuntimeError, subprocess.TimeoutExpired) as error:
        print("Optional summary failed:", error, file=sys.stderr)


def verify(args, progress):
    progress("Checking source inventory")
    fingerprint = native.fingerprint()
    payload, files = source_kit.snapshot(source_kit.ROOT)
    if fingerprint != native.fingerprint():
        raise RuntimeError("Inputs changed during packaging")
    digest = hashlib.sha256(payload).hexdigest()
    print(f"Checked {len(files)} files. ZIP SHA-256 {digest}", flush=True)
    if not args.run:
        print("Local check only. Use --run to request Ubuntu verification.")
        return
    jobs = [] if args.mac_only else [(HOST, args.host, args.codex)]
    if args.mac_host:
        if not args.mac_only and args.host.casefold() == args.mac_host.casefold():
            raise ValueError("Choose distinct aliases for the two hosts")
        jobs.append((MAC, args.mac_host, False))
    progress("Running native tests over SSH")
    errors = []
    with ThreadPoolExecutor(max_workers=len(jobs)) as pool:
        futures = [(host, pool.submit(check_host, host, alias, codex, args.fetch, payload,
                                      digest, fingerprint, args.metal and host == MAC, args.mac_kit and host == MAC)) for host, alias, codex in jobs]
        for host, future in futures:
            try:
                future.result()
            except (OSError, ValueError, RuntimeError, subprocess.TimeoutExpired) as error:
                errors.append(f"{host} failed. {error}")
    if errors:
        raise RuntimeError(" | ".join(errors))
    progress("Mac report verified" if args.mac_only else "Both reports verified" if args.mac_host else "Ubuntu report verified")


def check_host(host, alias, codex, fetch, payload, digest, fingerprint, metal=False, mac_kit=False):
    label = "macos" if host == MAC else "ubuntu"
    name = label + "-" + uuid.uuid4().hex
    print(host, "starting", flush=True)
    mode = ["metal-kit"] if mac_kit else ["metal"] if metal else []
    result = remote(alias, REMOTE, [digest, "fetch" if fetch else "offline", host] + mode, payload, 680)
    note = TARGET / (name + ".txt")
    if result.returncode:
        if result.returncode == 1 and codex:
            try:
                failure = json.loads(result.stdout)
                names = failure["failed"]
                if isinstance(names, list) and all(isinstance(n, str) and re.fullmatch(
                        r"[a-zA-Z0-9_:]{1,200}", n) for n in names):
                    advise(alias, {"status": "failed", "failed_tests": names[:12]}, note)
            except (ValueError, KeyError, TypeError):
                pass
        raise RuntimeError(f"SSH runner exited with code {result.returncode}")
    report = check_report(result.stdout, fingerprint, host, metal, mac_kit)
    if native.fingerprint() != fingerprint:
        raise RuntimeError("Workspace inputs changed during remote verification")
    path = TARGET / (name + ".json")
    with path.open("xb") as output:
        output.write(result.stdout)
    checks = sum(report["replays"].values())
    print(host, "verified", report["quick_tests"], "tests and", checks, "replay assertions.")
    if metal:
        print("Metal verified for all three packages. Hidden AppKit checks passed for Player and Studio.")
    if mac_kit:
        print("Metal kit verified with 20 launchers and two BMP captures.")
    print(path, flush=True)
    if codex:
        print("Requesting optional Ubuntu Codex summary", flush=True)
        advise(alias, {"status": "passed", "host": HOST, "tests": report["quick_tests"],
                           "replay_assertions": checks, "graphics": "unverified"}, note)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default="vetorim-ubuntu")
    parser.add_argument("--mac-host", help="Also check this Apple Silicon Mac SSH alias")
    parser.add_argument("--run", action="store_true", help="Send the snapshot and run headless tests")
    parser.add_argument("--fetch", action="store_true", help="Fetch locked host dependencies first")
    parser.add_argument("--codex", action="store_true", help="Request one optional Codex CLI summary")
    parser.add_argument("--mac-only", action="store_true", help="Skip Ubuntu and check only the specified Mac")
    parser.add_argument("--metal", action="store_true", help="Require Mac Metal pixels and hidden AppKit checks")
    parser.add_argument("--mac-kit", action="store_true", help="With --metal, test a disposable Mac kit")
    args = parser.parse_args()
    if args.mac_kit and not args.metal:
        parser.error("--mac-kit requires --metal")
    if (args.mac_only or args.metal) and not (args.mac_host and args.run):
        parser.error("--mac-only and --metal require --run and --mac-host")
    if args.mac_only and args.codex:
        parser.error("--codex requires an Ubuntu run")
    if not args.run and (args.fetch or args.codex):
        parser.error("--fetch and --codex require --run")
    if args.run:
        with activity("ubuntu-ssh") as update:
            verify(args, update)
    else:
        verify(args, print)


if __name__ == "__main__":
    try:
        main()
    except (RuntimeError, OSError, ValueError, subprocess.TimeoutExpired) as error:
        sys.exit(str(error))
