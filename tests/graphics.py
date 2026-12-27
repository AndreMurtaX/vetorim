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
    elif system == "Darwin":
        windows = set()  # AppKit must run on the application main thread.
    elif system == "Windows":
        windows = {"desktop::gpu_window", "desktop::hidden_window", "desktop::native_menu_dispatch"}
    else:
        raise RuntimeError(f"No native window checks for {system}")
    checks = [
        ("vetorim-render", "--lib", windows | {"gpu::stage_pixels", "gpu::cached_stage"}, "Adapter:"),
        ("vetorim-player", "--bins", {"replay::rendered_projects"}, "Pixel checks:"),
        ("vetorim-studio", "--bins", {"tests::capture_stage", "browser::inline_rgb_export_pixels"}, "Studio adapter:"),
    ]
    if system == "Darwin":
        checks[2][2].add("tracks::tests::track_pixels")
    return checks


def run(*command):
    result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            encoding="utf-8", errors="replace", timeout=180)
    print(result.stdout, flush=True)
    result.check_returncode()
    return result.stdout


def verify(report, required, prefix, metal=False):
    passed = set(re.findall(r"^test (\S+) \.\.\. ok$", report, re.MULTILINE))
    missing = required - passed
    if missing:
        raise RuntimeError(f"Missing passing tests: {sorted(missing)}")
    lines = [line for line in report.splitlines() if line.startswith(prefix)]
    if metal and any(not re.fullmatch(re.escape(prefix) + r" .+ (IntegratedGpu|DiscreteGpu) Metal", line)
                     for line in lines):
        raise RuntimeError(f"Expected Metal hardware ({prefix})")
    if not any(line[len(prefix):].strip() for line in lines):
        raise RuntimeError(f"Missing adapter evidence ({prefix})")


APPKIT = ("vetorim-player", "vetorim-studio")


def verify_appkit(text, packages=APPKIT):
    markers = [line for line in text.splitlines() if line.startswith("Hidden AppKit passed:")]
    if markers != ["Hidden AppKit passed: " + package for package in packages]:
        raise RuntimeError("Missing or unexpected hidden AppKit evidence")


def main():
    system = platform.system()
    checks = suites(system, os.environ.get("DISPLAY", ""))
    print("Native graphics host:", platform.platform(), platform.machine(), flush=True)
    compiler = run("rustc", "-vV")
    host = next((line[6:] for line in compiler.splitlines() if line.startswith("host: ")), "")
    if system == "Darwin":
        expected = {"arm64": "aarch64-apple-darwin", "x86_64": "x86_64-apple-darwin"}
        if host != expected.get(platform.machine().lower()):
            raise RuntimeError(f"Expected a native Mac compiler, got {host}")
    elif f"-{system.lower()}-" not in host:
        raise RuntimeError(f"Unexpected Rust host for {system}: {host}")
    for package, target, required, evidence in checks:
        report = run("cargo", "test", "--offline", "--locked", "--color", "never", "--target", host,
                     "-p", package, target, "--", "--include-ignored", "--test-threads=1",
                     "--format", "pretty", "--color", "never", "--show-output")
        verify(report, required, evidence, system == "Darwin")
    if system == "Darwin":
        for package in APPKIT:
            output = run("cargo", "run", "--locked", "--offline", "--target", host,
                         "-p", package, "--bin", package, "--", "--check-appkit")
            verify_appkit(output, (package,))
    print("Native graphics checks passed. Inspect adapter types above. Visible windows were not tested.")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        sys.exit(f"Graphics verification failed: {error}")
