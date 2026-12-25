"""Opt-in native stage, hidden window and exported scene verification."""
import os
import platform
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def suites(system, display):
    if system == "Linux":
        if not display.strip():
            raise RuntimeError("Linux window tests need DISPLAY for X11 or XWayland")
        windows = {"linux::tests::hidden_player_window", "linux::tests::hidden_studio_window"}
    elif system == "Windows":
        windows = {"desktop::gpu_window", "desktop::hidden_window", "desktop::native_menu_dispatch"}
    else:
        raise RuntimeError(f"No native window checks for {system}")
    checks = [
        ("vetorim-render", "--lib", windows | {"gpu::stage_pixels", "gpu::cached_stage"}, "Adapter:"),
        ("vetorim-player", "--bins", {"replay::rendered_projects"}, "Pixel checks:"),
    ]
    if system == "Windows":
        checks.append(("vetorim-studio", "--bins", {"tests::capture_stage"}, "Studio adapter:"))
    return checks


def run(*command):
    result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            encoding="utf-8", errors="replace", timeout=180)
    print(result.stdout, flush=True)
    result.check_returncode()
    return result.stdout


def verify(report, required, prefix):
    passed = set(re.findall(r"^test (\S+) \.\.\. ok$", report, re.MULTILINE))
    missing = required - passed
    if missing:
        raise RuntimeError(f"Missing passing tests: {sorted(missing)}")
    if not any(line.startswith(prefix) and line[len(prefix):].strip() for line in report.splitlines()):
        raise RuntimeError(f"Missing adapter evidence ({prefix})")


def main():
    system = platform.system()
    checks = suites(system, os.environ.get("DISPLAY", ""))
    print("Native graphics host:", platform.platform(), platform.machine(), flush=True)
    compiler = run("rustc", "-vV")
    host = next((line[6:] for line in compiler.splitlines() if line.startswith("host: ")), "")
    if f"-{system.lower()}-" not in host:
        raise RuntimeError(f"Unexpected Rust host for {system}: {host}")
    for package, target, required, evidence in checks:
        report = run("cargo", "test", "--locked", "--color", "never", "--target", host,
                     "-p", package, target, "--", "--include-ignored", "--test-threads=1",
                     "--format", "pretty", "--color", "never", "--show-output")
        verify(report, required, evidence)
    print("Native graphics checks passed. Inspect adapter types above. Visible windows were not tested.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        sys.exit(f"Graphics verification failed: {error}")
