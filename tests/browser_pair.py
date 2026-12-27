"""Collect the Windows VS67 pair and verify playback on Ubuntu and Apple Silicon."""
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile
import traceback

from activity import activity
from clean import ROOT
import templates
import web

HOST = "x86_64-pc-windows-msvc"
TARGET = ROOT / "target"
LINUX = "x86_64-unknown-linux-gnu"
MAC = "aarch64-apple-darwin"
MAC_CHROME = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
MAC_COMMAND = ("/usr/bin/arch", "-arm64", MAC_CHROME)
CHROMIUM = Path("/snap/bin/chromium")
CHROMIUM_ELF = Path("/snap/chromium/current/usr/lib/chromium-browser/chrome")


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
    return reports


def workflow_identity():
    sha = os.environ["GITHUB_SHA"]
    run = os.environ["GITHUB_RUN_ID"]
    head = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    if not re.fullmatch("[0-9a-f]{40}", sha) or head != sha or not re.fullmatch("[1-9][0-9]*", run):
        raise ValueError("Unexpected workflow identity or checkout")
    return {"commit": sha, "run": run}


def encode_pair(paths, identity):
    # Keep each original JSON document intact for the strict VS67 reader.
    documents = [path.read_bytes().decode("utf-8") for path in paths]
    payload = json.dumps(dict(identity, reports=documents), ensure_ascii=True)
    if len(documents) != 2 or len(payload) > 60000:
        raise ValueError("Expected two bounded VS67 reports")
    return payload


def compare_pair(payload, identity, baseline):
    if not payload or len(payload) > 60000:
        raise ValueError("Missing or oversized VS67 transfer")
    data = json.loads(payload, object_pairs_hook=web.unique_fields)
    documents = data.pop("reports", None)
    if data != identity or not isinstance(documents, list) or len(documents) != 2:
        raise ValueError("Wrong VS67 workflow or report count")
    with tempfile.TemporaryDirectory() as folder:
        paths = []
        for exe, raw in zip(("chrome.exe", "msedge.exe"), documents):
            report = json.loads(raw, object_pairs_hook=web.unique_fields)
            agent = report["results"][0]["agent"]
            edge = re.search(r"\bEdg/([0-9]+)\.", agent)
            if (report["executable"] != exe or (exe == "msedge.exe") != bool(edge)
                    or (edge and edge[1] != report["version"].split(".")[0])):
                raise ValueError("Unexpected browser in VS67 transfer")
            path = Path(folder) / (exe + ".json")
            path.write_bytes(raw.encode("utf-8"))
            paths.append(path)
        templates.compare_reports(paths, baseline)


def chromium_identity():
    # Inspect the payload, but always launch through Snap to retain confinement.
    binary = CHROMIUM_ELF.resolve(strict=True)
    with binary.open("rb") as stream:
        header = stream.read(20)
        info = os.fstat(stream.fileno())
    # ELF64, little endian, EM_X86_64.
    if header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\x3e\x00":
        raise RuntimeError("Expected a native x86-64 Chromium executable")
    product = subprocess.check_output([CHROMIUM, "--version"], text=True, timeout=15).strip()
    name, _, version = product.partition(" ")
    if name != "Chromium":
        raise RuntimeError("Expected Chromium on Linux")
    version = templates.validate_version(version.removesuffix(" snap"))
    return binary, info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, version


def probe_browser(folder, command):
    page = folder / "platform.html"
    page.write_bytes(b'<!doctype html><body><script>'
                     b'document.body.dataset.platform = navigator.platform;'
                     b'document.body.dataset.agent = navigator.userAgent;'
                     b'</script></body>')
    dom = web.run(*command, "--headless", "--no-first-run", "--no-default-browser-check",
                  "--window-size=1250,950", f"--user-data-dir={folder / 'identity-profile'}",
                  "--dump-dom", page.as_uri())
    records = re.findall(r'<body data-platform="([^"]*)" data-agent="([^"]+)">', dom)
    if len(records) != 1:
        raise RuntimeError("Missing or ambiguous Chromium platform")
    system, agent = records[0]
    print("Chromium platform and agent", repr(system), repr(agent), flush=True)
    return system, agent


def probe_chromium(folder):
    system, agent = probe_browser(folder, (CHROMIUM,))
    if (system != "Linux x86_64" or not re.search(r"\bLinux\b", agent)
            or re.search(r"\b(?:Windows|Android|Macintosh|Edg/|aarch64|arm64)\b", agent, re.I)):
        raise RuntimeError("Expected Linux x86-64 Chromium")
    return agent


def run_chromium(baseline):
    identity = chromium_identity()
    version = identity[-1]
    print("Testing native Chromium", version, identity[0], flush=True)
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        agent = probe_chromium(Path(folder))
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        results = templates.check(Path(folder), CHROMIUM, binary_dir=TARGET / LINUX / "debug")
    if chromium_identity() != identity:
        raise RuntimeError("Chromium changed during the suite")
    templates.validate_results(results, version)
    if agent != results[0]["agent"]:
        raise RuntimeError("Chromium user agent changed during the suite")
    # Keep candidate evidence private until it matches the independent VS144 export set.
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        path = templates.write_report(Path(folder), CHROMIUM, results, version)
        templates.compare_report(path, baseline)
        print(path.read_text(encoding="utf-8"))
    print("Linux Chromium passed six cases and 92 assertions. All 24 digests matched.")


def mac_chrome_identity():
    binary = MAC_CHROME.resolve(strict=True)
    info = binary.stat()
    product = subprocess.check_output([*MAC_COMMAND, "--version"], text=True, timeout=15).strip()
    if not product.startswith("Google Chrome "):
        raise RuntimeError("Expected Google Chrome on macOS")
    version = templates.validate_version(product.removeprefix("Google Chrome "))
    return binary, info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, version


def run_mac_chrome(baseline):
    identity = mac_chrome_identity()
    version = identity[-1]
    print("Testing macOS Chrome", version, "via /usr/bin/arch -arm64", identity[0], flush=True)
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        system, agent = probe_browser(Path(folder), MAC_COMMAND)
    # MacIntel is a web compatibility token. Architecture is enforced by arch, not the agent.
    if (system != "MacIntel" or "Macintosh" not in agent or "Mac OS X" not in agent
            or re.search(r"Windows|Android|Linux|Edg/|CriOS/", agent, re.I)):
        raise RuntimeError("Expected desktop macOS Chrome")
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        results = templates.check(Path(folder), MAC_COMMAND, binary_dir=TARGET / MAC / "debug",
                                  hosted_mac=True)
    if mac_chrome_identity() != identity:
        raise RuntimeError("Mac Chrome changed during the suite")
    templates.validate_results(results, version)
    if agent != results[0]["agent"]:
        raise RuntimeError("Mac Chrome user agent changed during the suite")
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        path = templates.write_report(Path(folder), MAC_CHROME, results, version)
        templates.compare_report(path, baseline)
        print(path.read_text(encoding="utf-8"))
    print("macOS Chrome passed six cases and 92 assertions. All 24 digests matched.")


def verify_macos():
    import native
    import safari
    payload = os.environ.pop("VS67_REPORTS")
    identity = workflow_identity()
    if platform.system() != "Darwin" or native.architecture("Darwin") != "arm64":
        raise RuntimeError("Expected native Apple Silicon")
    host = native.native_host("Darwin", "arm64", native.run("rustc", "-vV"), native.run("cargo", "-Vv"))
    if host != MAC or Path(os.environ["CARGO_TARGET_DIR"]).resolve() != TARGET:
        raise RuntimeError("Unexpected Apple Silicon toolchain or build directory")
    print("macOS", platform.mac_ver()[0], host, identity, flush=True)
    subprocess.run(["cargo", "build", "--locked", "--offline", "--workspace",
                    "--target", host, "--target-dir", str(TARGET), "--profile", "dev"],
                   cwd=ROOT, check=True, timeout=600)
    report = native.verify(TARGET / "macos-headless.json", False, print)
    if report["host"] != MAC or report["replays"] != native.EXPECTED:
        raise RuntimeError("Unexpected native Mac evidence")
    print("Native Mac report", json.dumps(report, sort_keys=True), flush=True)
    print("Headless Player logic and browser Canvas checks only. Metal and AppKit are separate.")
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        baseline = templates.check(Path(folder), compare=True, binary_dir=TARGET / host / "debug",
                                   hosted_mac=True)
    compare_pair(payload, identity, baseline)
    print("macOS matched all 48 Windows browser digests.")
    run_mac_chrome(baseline)
    safari.verify(TARGET, TARGET / host / "debug", baseline)


def verify_ubuntu():
    import native
    payload = os.environ.pop("VS67_REPORTS")
    identity = workflow_identity()
    if platform.system() != "Linux" or platform.freedesktop_os_release()["ID"] != "ubuntu":
        raise RuntimeError("Expected native Ubuntu")
    host = native.native_host("Linux", platform.machine(), native.run("rustc", "-vV"),
                              native.run("cargo", "-Vv"))
    if host != LINUX:
        raise RuntimeError("Expected native Linux x86-64 tools")
    print("Ubuntu", platform.freedesktop_os_release()["VERSION_ID"], host, identity)
    subprocess.run(["cargo", "build", "--locked", "--offline", "--workspace",
                    "--target", host, "--target-dir", str(TARGET), "--profile", "dev"],
                   cwd=ROOT, check=True, timeout=600)
    with tempfile.TemporaryDirectory(dir=TARGET) as folder:
        baseline = templates.check(Path(folder), compare=True, binary_dir=TARGET / host / "debug")
    compare_pair(payload, identity, baseline)
    print("Ubuntu matched all 48 Windows browser digests.")
    run_chromium(baseline)


if __name__ == "__main__":
    if not __debug__:
        sys.exit("Use Python without optimization.")
    if sys.argv[1:] == ["--verify-macos"]:
        verify_macos()
        sys.exit(0)
    if sys.argv[1:] == ["--verify-ubuntu"]:
        verify_ubuntu()
        sys.exit(0)
    if sys.platform != "win32" or sys.argv[1:] not in ([], ["--send-reports"]):
        sys.exit("Use Windows and Python without optimization.")
    with activity("browser-pair") as update:
        reports = run_pair(update)
        if sys.argv[1:]:
            payload = encode_pair(reports, workflow_identity())
            with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
                print("reports=" + payload, file=output)
