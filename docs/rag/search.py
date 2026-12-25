"""Search the authoring guide locally or export its JSONL records."""
import argparse
import json
import re
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def tokens(text):
    normal = unicodedata.normalize("NFKD", text.casefold())
    words = re.findall(r"[a-z0-9_]+", normal.encode("ascii", "ignore").decode())
    return set(words) - set("a an the and is are how of to for in on with".split())


# Only reviewed examples belong in the public index. Never scan user drafts.
WORKFLOWS = (
    ("rewind", "empty", "Rewind reverse direction of a moving shuttle"),
    ("pace", "empty", "Pace linear and smooth motion easing comparison"),
    ("beacon", "empty", "Beacon star and diamond polygon picking"),
    ("skiff", "empty", "Skiff sailboat with independent width and height"),
    ("rush", "empty", "Rush timed game with a countdown and a deadline"),
    ("compass", "empty", "Compass game with arrow key controls"),
    ("catch", "empty", "Catch moving targets in a collection game"),
    ("signal", "empty", "Signal button to pause a moving circle"),
    ("launch", "empty", "Launch on click with autoplay off and an exact period"),
    ("relay", "empty", "Relay controls with parent-id, bind-id and then-id"),
    ("tempo", "orbit", "Tempo and weighted leg durations"),
    ("detour", "orbit", "Detour through a different waypoint"),
    ("rename", "orbit", "Rename layers and preserve script references"),
)


def records():
    source = "docs/rag/guide.md"
    for section in (ROOT / source).read_text(encoding="utf-8").split("\n## ")[1:]:
        title, text = section.split("\n", 1)
        key, heading = title.split(" | ")
        yield dict(id=key, version=1, source=source, title=heading, text=text.strip())
    for name in ("ball", "empty"):
        source = f"examples/{name}.json"
        yield dict(id="example-" + name, version=1, source=source,
                   title="Example project: " + name, text=(ROOT / source).read_text(encoding="utf-8"))

    for name, base, title in WORKFLOWS:
        recipe = f"examples/{name}.recipe"
        replay = f"examples/{name}.replay"
        edits = (ROOT / recipe).read_text(encoding="utf-8").rstrip("\n")
        commands = (ROOT / replay).read_text(encoding="utf-8").rstrip("\n")
        text = (f"Base source: examples/{base}.json\n"
                "Apply with Studio --edit to a fresh JSON path. Check and build with the CLI. "
                "Run the replay on the exported .vplay with Player --replay.\n\n"
                f"Studio edits from {recipe}\n```recipe\n{edits}\n```\n\n"
                f"Player checks from {replay}\n```replay\n{commands}\n```")
        yield dict(id="workflow-" + name, version=1, source=recipe, title=title, text=text)


def search(query):
    terms = tokens(query)
    def score(doc):
        return 3 * len(terms & tokens(doc["title"] + " " + doc["id"])) + len(terms & tokens(doc["text"]))
    return sorted((d for d in records() if score(d)), key=score, reverse=True)[:3]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("query", nargs="*")
    parser.add_argument("--jsonl", type=Path)
    args = parser.parse_args()
    if args.jsonl:
        with args.jsonl.open("w", encoding="utf-8", newline="\n") as out:
            for record in records():
                print(json.dumps(record, ensure_ascii=False), file=out)
    elif args.query:
        for doc in search(" ".join(args.query)):
            print(f"[{doc['id']}] {doc['source']} | {doc['title']}\n{doc['text']}\n")
    else:
        parser.print_help()
