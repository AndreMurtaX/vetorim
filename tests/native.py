"""Verify the current desktop host offline and write a new local JSON report."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

from activity import TASKS, TARGET, activity
from clean import ROOT
import graphics
import source_kit
import preview
import tempfile

EXPECTED = dict(Fireflies=14, Balloon=10, Orbit=9, Duet=8, catch=5, signal=4, Restart=3,
                Detour=4, Tempo=6, Reroute=5, Flyby=6, Rewind=10, Pace=10, Beacon=6,
                Skiff=6, Fleet=6, Crosswind=14, Tandem=13, Trio=17, Rush=18, Compass=9,
                Relay=6, Rename=6, Launch=8, Starlock=29, Controls=18, ControlsInput=18)
HOSTS = {("Windows", "amd64"): "x86_64-pc-windows-msvc",
         ("Windows", "x86_64"): "x86_64-pc-windows-msvc",
         ("Linux", "x86_64"): "x86_64-unknown-linux-gnu",
         ("Darwin", "arm64"): "aarch64-apple-darwin",
         ("Darwin", "x86_64"): "x86_64-apple-darwin"}


def fingerprint():
    digest = hashlib.sha256()
    for name in source_kit.names():
        if name.startswith(("apps/", "crates/", "examples/", "tests/", "Cargo.")):
            data = source_kit.read_input(ROOT, name)
            digest.update(name.encode("ascii") + b"\0" + hashlib.sha256(data).digest())
    return digest.hexdigest()


def run(*command):
    result = subprocess.run(command, cwd=ROOT, timeout=240, capture_output=True,
                            env=dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_INCREMENTAL="0",
                                     PYTHONUTF8="1"))
    if result.returncode:
        sys.stderr.buffer.write(result.stdout + result.stderr)
        raise RuntimeError(f"Native check exited with code {result.returncode}")
    return result.stdout.decode("utf-8", errors="replace").replace("\r\n", "\n")


def architecture(system):
    if system == "Windows":
        # platform.machine() can be empty in a restricted desktop session.
        import ctypes
        process = ctypes.c_ushort()
        native = ctypes.c_ushort()
        if not ctypes.windll.kernel32.IsWow64Process2(
                ctypes.c_void_p(-1), ctypes.byref(process), ctypes.byref(native)):
            raise RuntimeError("Cannot verify Windows architecture")
        if process.value or native.value != 0x8664:
            raise RuntimeError("Expected a native x64 Python process on Windows x64")
        return "amd64"
    if system == "Darwin" and run("/usr/sbin/sysctl", "-in", "sysctl.proc_translated").strip() == "1":
        raise RuntimeError("Use a native Python process instead of Rosetta")
    return platform.machine()


def native_host(system, machine, compiler, cargo):
    host = HOSTS.get((system, machine.lower()))
    if not host or any(text.splitlines().count("host: " + host) != 1
                       or sum(line.startswith("host:") for line in text.splitlines()) != 1
                       for text in (compiler, cargo)):
        raise RuntimeError("Unsupported architecture or mismatched Rust toolchain")
    return host


def replay_counts(text, host):
    items = re.findall(r"^(\w+):? Replay passed: (\d+) assertions$", text, re.M)
    if (len(items) != len(EXPECTED) or {k: int(v) for k, v in items} != EXPECTED
            or "host: " + host not in text.splitlines()
            or not text.rstrip().endswith("Native Studio, CLI and Player passed in headless mode. No GPU or window was required.")):
        raise RuntimeError("Missing or inconsistent desktop playback evidence")
    return EXPECTED.copy()


def quick_tests(text, system):
    names = {"recipe::tests::controls_preview_replay", "recipe::tests::scoreboard_preview_replay",
             "recipe::tests::tandem_preview_replay", "recipe::tests::crosswind_preview_replay",
             "recovery::tests::linux_source_browser", "browser::inline_rgb_controls"}
    if system == "Linux":
        names.add("browser::linux_link_replacement_is_rejected")
    if system == "Windows":
        names.add("rename::native_rename_dialog")
    # One target per workspace package plus the CLI integration test binary.
    suites = re.split(r"^running (\d+) tests?\n", text, flags=re.M)
    if len(suites) != 33 or suites[0].strip():
        raise RuntimeError("Missing native test suites")
    passed = []
    for total, body in zip(suites[1::2], suites[2::2]):
        lines = [line for line in body.splitlines() if line]
        summary = lines.pop() if lines else ""
        ok = [line[5:-7] for line in lines if re.fullmatch(r"test \S+ \.\.\. ok", line)]
        ignored = sum(bool(re.fullmatch(r"test \S+ \.\.\. ignored(?:, .+)?", line)) for line in lines)
        expected = (rf"test result: ok\. {len(ok)} passed; 0 failed; {ignored} ignored; "
                    r"0 measured; 0 filtered out; finished in \d+(?:\.\d+)?s")
        if (len(lines) != int(total) or len(ok) + ignored != int(total)
                or not re.fullmatch(expected, summary)):
            raise RuntimeError("Incomplete native test suite")
        passed.extend(ok)
    if not names.issubset(passed):
        raise RuntimeError("Missing native test results")
    return len(passed)


def graphics_results(text, checks, host):
    if "host: " + host not in text.splitlines() or "Native graphics checks passed." not in text:
        raise RuntimeError("Missing native graphics verdict")
    if host.endswith("-apple-darwin"):
        graphics.verify_appkit(text)
    evidence = {}
    for package, _, required, prefix in checks:
        metal = host.endswith("-apple-darwin")
        graphics.verify(text, required, prefix, metal)
        backend = "(Metal)" if metal else "(Vulkan|Dx12)"
        # Keep only device type and backend, never the free-form driver name.
        devices = set(re.findall("^" + re.escape(prefix) +
                                 r" .+ (DiscreteGpu|IntegratedGpu|VirtualGpu|Cpu|Other) " + backend + "$", text, re.M))
        if not devices:
            raise RuntimeError(f"Missing adapter type for {package}")
        evidence[package] = [dict(device=d, backend=b) for d, b in sorted(devices)]
    return evidence


def os_info(system):
    if system == "Linux":
        if not hasattr(platform, "freedesktop_os_release"):
            raise RuntimeError("Linux distribution reporting requires Python 3.10 or newer")
        release = platform.freedesktop_os_release()
        return dict(system=system, distribution=release["ID"], version=release["VERSION_ID"])
    return dict(system=system, version=platform.mac_ver()[0] if system == "Darwin" else platform.version())


def validate_path(output):
    if output.resolve() in {(TARGET / f"{task}.json").resolve() for task in TASKS}:
        raise ValueError("Reserved dashboard path")
    if output.suffix != ".json" or ":" in output.name or output.exists() or output.is_symlink():
        raise ValueError("Choose a new .json output path")


def expected_kit():
    return dict(launchers=sorted(preview.PIXELS), captures=sorted(preview.CAPTURES))


def kit_results(text):
    prefix = "Metal kit verified: "
    records = [line[len(prefix):] for line in text.splitlines() if line.startswith(prefix)]
    if len(records) != 1 or records[0] != json.dumps(expected_kit()):
        raise RuntimeError("Missing or unexpected Metal kit evidence")
    return json.loads(records[0])


def verify(output, graphics_enabled, progress, mac_kit=False):
    validate_path(output)
    progress("Identifying native host")
    system = platform.system()
    if mac_kit and (system != "Darwin" or not graphics_enabled):
        raise RuntimeError("Mac kit checks require macOS and --graphics")
    compiler = run("rustc", "-vV")
    host = native_host(system, architecture(system), compiler, run("cargo", "-Vv"))
    release = re.findall(r"^release: ([0-9a-zA-Z.+-]+)$", compiler, re.M)
    if len(release) != 1:
        raise RuntimeError("Missing Rust version")
    checks = graphics.suites(system, os.environ.get("DISPLAY", "")) if graphics_enabled else []
    before = fingerprint()
    report = dict(version=1, host=host, os=os_info(system), rust=release[0],
                  inputs_sha256=before, graphics=None, visible_interaction="unverified")
    progress("Running native Rust tests")
    report["quick_tests"] = quick_tests(run(
        "cargo", "test", "--locked", "--offline", "--workspace", "--lib", "--bins", "--tests",
        "--target", host, "--color", "never", "--", "--format", "pretty", "--test-threads=1"), system)
    progress("Authoring and replaying desktop projects")
    report["replays"] = replay_counts(run(sys.executable, "-B", "tests/desktop.py"), host)
    if checks:
        progress("Checking native graphics")
        report["graphics"] = graphics_results(run(sys.executable, "-B", "tests/graphics.py"), checks, host)
        if system == "Darwin":
            report["hidden_appkit"] = list(graphics.APPKIT)
    if mac_kit:
        progress("Checking bundled Metal replays and captures")
        with tempfile.TemporaryDirectory(prefix="vetorim-metal-") as tmp:
            report["metal_kit"] = kit_results(run(sys.executable, "-B", "tests/preview.py",
                                                  str(Path(tmp) / "kit"), "--graphics"))
    progress("Verifying source fingerprint")
    if fingerprint() != before:
        raise RuntimeError("Source inputs changed during validation. Run again.")
    report["completed_utc"] = datetime.now(timezone.utc).isoformat()
    data = (json.dumps(report, indent=2, sort_keys=True) + "\n").encode("utf-8")
    with output.open("xb") as stream:
        stream.write(data)
    if output.read_bytes() != data:
        raise RuntimeError("Written report did not match")
    progress("Native report verified")
    return report


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--graphics", action="store_true", help="Require offscreen pixels and available hidden window checks")
    parser.add_argument("--mac-kit", action="store_true", help="Also test a temporary Metal kit on macOS")
    args = parser.parse_args(argv)
    validate_path(args.output)
    with activity("native") as update:
        result = verify(args.output, args.graphics, update, args.mac_kit)
    print(result["host"], result["quick_tests"], "tests,", sum(result["replays"].values()), "replay assertions")


if __name__ == "__main__":
    main()
