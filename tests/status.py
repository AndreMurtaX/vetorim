"""Read-only local dashboard. It does not start development."""
from datetime import datetime
from pathlib import Path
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


def show():
    log = ROOT / "docs/development.md"
    print("VETORIM    |    Local status    |   ", stamp(time.time()))
    for task in TASKS:
        print(status_line(task))
    print("\nLatest team update:", stamp(log.stat().st_mtime))
    age = max(0, int(time.time() - log.stat().st_mtime))
    print(f"Updated {age // 60} min {age % 60} s ago. " +
          ("No recent updates." if age >= 300 else "Recent update."))
    print(log.read_text(encoding="utf-8").split("## Protocol")[0].strip())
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
