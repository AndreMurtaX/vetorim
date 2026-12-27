"""Read-only local dashboard. It does not start development."""
from datetime import datetime
from pathlib import Path
import re
import stat
import sys
import time
import os
from activity import TASKS, status_line

ROOT = Path(__file__).resolve().parents[1]


def stamp(seconds):
    return datetime.fromtimestamp(seconds).strftime("%Y-%m-%d %H:%M:%S")


def studio_binary(platform):
    return ROOT / "target/debug" / ("vetorim-studio.exe" if platform == "win32" else "vetorim-studio")


def show_safely():
    try:
        show()
    except OSError:
        print("Some local status information is unavailable. Refresh to retry.")


def worker_summary(lines):
    # Only the second column is a lock-backed state. A step label is free text.
    active = [line.partition(" | ")[0] for line in lines
              if line.partition(" | ")[2].partition(" | ")[0] == "RUNNING LOCALLY"]
    if active:
        return "Confirmed local work | " + ", ".join(active)
    return "No local check or packaging job confirmed running."


def preview_paths(root, summary):
    # The approved version is explicit. An unfinished build may have a higher number.
    markers = [line.strip() for line in summary.splitlines()
               if line.strip().startswith("Latest approved Windows kit")]
    if len(markers) != 1:
        return "Windows starter unavailable. Check the approved kit entry."
    name = r"VetorimPreview-P(?:[1-9][0-9]*|35b)|VS[1-9][0-9]*-[0-9a-f]{32}"
    match = re.fullmatch(rf"Latest approved Windows kit — target/({name})/START\.md\.", markers[0])
    if not match:
        return "Windows starter unavailable. Check the approved kit entry."
    kit = root / "target" / match[1]
    shortcut = kit / "FlightStudio.cmd"
    editor = kit / "vetorim-studio.exe"
    unavailable = f"Windows starter unavailable. Check the files for {kit.name}."
    try:
        for path in (root / "target", kit, kit / "examples", shortcut, editor, kit / "examples/flight.json"):
            info = path.lstat()
            if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT:
                return unavailable
            if path in (root / "target", kit, kit / "examples"):
                if not stat.S_ISDIR(info.st_mode):
                    return unavailable
            elif not stat.S_ISREG(info.st_mode) or not info.st_size or info.st_nlink != 1:
                return unavailable
    except OSError:
        return unavailable
    return (f"Windows demo  | {shortcut}\n"
            f"Studio        | {editor}\n"
            "Open FlightStudio.cmd, press F9, then Space to preview.")


def show():
    log = ROOT / "docs/development.md"
    print("VETORIM    |    Local status    |   ", stamp(time.time()))
    lines = [status_line(task) for task in TASKS]
    print(worker_summary(lines))
    print("Agent activity and goal status are visible in the project chat, outside this panel.")
    for line in lines:
        print(line)
    print("\nLatest team update:", stamp(log.stat().st_mtime))
    age = max(0, int(time.time() - log.stat().st_mtime))
    print(f"Updated {age // 60} min {age % 60} s ago. " +
          ("No recent updates." if age >= 300 else "Recent update."))
    summary = log.read_text(encoding="utf-8").split("## Protocol")[0].strip()
    print(summary)
    if sys.platform == "win32":
        print("\n" + preview_paths(ROOT, summary))
    files = [p for d in ("apps", "crates", "tests", "docs", "examples")
             for p in (ROOT / d).rglob("*") if p.is_file() and "__pycache__" not in p.parts]
    print("\nRecent local writes (any author)")
    for p in sorted(files, key=lambda p: p.stat().st_mtime, reverse=True)[:5]:
        print(stamp(p.stat().st_mtime), p.relative_to(ROOT))
    print("\nWorkspace debug Studio binary:", end=" ")
    exe = studio_binary(sys.platform)
    print(stamp(exe.stat().st_mtime) if exe.exists() else "missing")
    print("Writes and records do not prove an agent is currently running.")
    if "--watch" in sys.argv:
        print("Refreshes every 5 s. Ctrl+C exits.")


if __name__ == "__main__":
    if not sys.stdout.isatty():
        sys.stdout.reconfigure(encoding="utf-8", errors="backslashreplace")
    try:
        while True:
            if "--watch" in sys.argv:
                os.system("cls" if sys.platform == "win32" else "clear")
            show_safely()
            if "--watch" not in sys.argv:
                break
            time.sleep(5)
    except KeyboardInterrupt:
        pass
