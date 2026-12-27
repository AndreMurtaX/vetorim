"""Run the complete Windows VS67 pair and compare only reports from this invocation."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import traceback

from activity import activity
from clean import ROOT
import templates

HOST = "x86_64-pc-windows-msvc"
TARGET = ROOT / "target"


def fresh(browser=None):
    with tempfile.TemporaryDirectory(prefix="VS67-", dir=TARGET) as work:
        return templates.check(Path(work), browser, compare=browser is None,
                               binary_dir=TARGET / HOST / "debug")


def collect(browser):
    browser = browser.resolve(strict=True)
    version = templates.browser_version(browser)
    print("Testing", browser.name, version, flush=True)
    results = fresh(browser)
    if templates.browser_version(browser) != version:
        raise RuntimeError("Browser changed during the suite")
    return templates.write_report(ROOT / "target", browser, results, version)


def run_pair(progress):
    progress("Building offline")
    subprocess.run(["cargo", "build", "--locked", "--offline", "--workspace",
                    "--target", HOST, "--target-dir", str(TARGET), "--profile", "dev"],
                   cwd=ROOT, check=True, timeout=600)
    reports = []
    failures = []
    for label, variable, relative in (
        ("Chrome", "ProgramFiles", "Google/Chrome/Application/chrome.exe"),
        ("Edge", "ProgramFiles(x86)", "Microsoft/Edge/Application/msedge.exe"),
    ):
        progress("Testing " + label)
        try:
            report = collect(Path(os.environ[variable]) / relative)
            reports.append(report)
        except Exception:
            failures.append(label)
            traceback.print_exc()
    if reports:
        progress("Comparing fresh exports")
        templates.compare_reports(reports, fresh())
    if failures:
        progress("Failed " + " and ".join(failures))
        raise RuntimeError("Missing browser evidence for " + ", ".join(failures))
    progress("Both reports matched")
    print("Chrome and Edge matched six fresh cases each.")


if __name__ == "__main__":
    if sys.platform != "win32" or not __debug__:
        sys.exit("Use Windows and Python without optimization.")
    with activity("browser-pair") as update:
        run_pair(update)
