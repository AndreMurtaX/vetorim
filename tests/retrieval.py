"""Replay the actual fenced snippets from the local JSONL corpus."""
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
EXPECTED = {"rewind": 10, "pace": 10, "beacon": 6, "skiff": 6, "rush": 18, "compass": 9, "catch": 5, "signal": 4, "launch": 8, "relay": 6, "tempo": 6, "detour": 4, "rename": 6}


def run(*args, timeout=10):
    return subprocess.check_output(args, cwd=ROOT, timeout=timeout)


def main():
    build = run("cargo", "build", "--locked", "--offline", "--workspace",
                "--message-format=json", timeout=80)
    apps = {}
    for line in build.splitlines():
        message = json.loads(line)
        if message.get("reason") == "compiler-artifact" and message.get("executable"):
            apps[message["target"]["name"]] = message["executable"]
    records = (ROOT / "docs/rag/vetorim-v1.jsonl").read_text(encoding="utf-8").splitlines()
    seen = set()
    with tempfile.TemporaryDirectory(prefix="vetorim-retrieval-") as directory:
        folder = Path(directory)
        for record in map(json.loads, records):
            if not record["id"].startswith("workflow-"):
                continue
            name = record["id"][9:]
            if name not in EXPECTED or name in seen:
                raise ValueError(f"Unexpected workflow {name}")
            seen.add(name)
            text = record["text"]
            base = re.match(r"Base source: (examples/(?:empty|orbit)\.json)\n", text)
            if not base:
                raise ValueError(f"Missing base source for {name}")
            for ext in ("recipe", "replay"):
                blocks = re.findall(rf"^```{ext}\n(.*?)\n```$", text, re.MULTILINE | re.DOTALL)
                if len(blocks) != 1:
                    raise ValueError(f"Expected one {ext} for {name}")
                (folder / f"{name}.{ext}").write_text(blocks[0], encoding="utf-8")
            source = folder / f"{name}.json"
            export = folder / f"{name}.vplay"
            run(apps["vetorim-studio"], "--edit", base[1], folder / f"{name}.recipe", source)
            run(apps["vetorim-cli"], "check", source)
            run(apps["vetorim-cli"], "build", source, export)
            result = run(apps["vetorim-player"], "--replay", export, folder / f"{name}.replay")
            if result.strip() != f"Replay passed: {EXPECTED[name]} assertions".encode():
                raise RuntimeError(f"Unexpected replay verdict for {name}")
    if seen != set(EXPECTED):
        raise ValueError(f"Missing workflows: {set(EXPECTED) - seen}")
    print(f"Verified {len(seen)} retrieved examples and {sum(EXPECTED.values())} assertions")


if __name__ == "__main__":
    main()
