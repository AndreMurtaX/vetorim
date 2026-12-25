"""Check the workspace and report active validation to the status panel."""
import os
from pathlib import Path
import subprocess
import sys
from activity import activity

ROOT = Path(__file__).resolve().parents[1]


def main(progress):
    os.environ["CARGO_INCREMENTAL"] = "0"
    checks = [
        ("Formatting", ["cargo", "fmt", "--all", "--check"]),
        ("Clippy", ["cargo", "clippy", "--offline", "--locked", "--workspace", "--all-targets", "-q", "--", "-D", "warnings"]),
        ("Build", ["cargo", "build", "--locked", "--offline", "--workspace", "-q"]),
        ("Tests", ["cargo", "test", "--locked", "--offline", "--workspace", "--lib", "--bins", "--tests", "-q"]),
        ("Architecture and RAG", [sys.executable, "-B", "tests/verify.py"]),
        ("Retrieved examples", [sys.executable, "-B", "tests/retrieval.py"]),
    ]
    for step, args in checks:
        progress(step)
        subprocess.run(args, cwd=ROOT, check=True, timeout=90)
    progress(f"{len(checks)} technical checks")


if __name__ == "__main__":
    with activity("validation") as update:
        main(update)
