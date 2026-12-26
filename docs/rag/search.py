"""Search the authoring guide locally or export its JSONL records."""
import argparse
import json
import re
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def tokens(text):
    normal = unicodedata.normalize("NFKD", text.casefold())
    words = re.findall(r"[a-z0-9_]+", normal.encode("ascii", "ignore").decode())
    return set(words) - set("a an the and is are how of to for in on with".split())


# Only reviewed examples belong in the public index. Never scan user drafts.
CONTROLLERS = {"starlock", "tidepost", "controls", "scoreboard"}
WORKFLOWS = (
    ("controls", "flight", "Controls typed VTS pause and resume buttons with inherited input"),
    ("scoreboard", "flight", "Scoreboard typed VTS score meter with five lamps and saved points"),
    ("starlock", "empty", "Starlock typed VTS puzzle game with key bindings and collision checks"),
    ("tidepost", "empty", "Tidepost typed VTS ferry animation with synchronized timelines"),
    ("tandem", "balloon", "Tandem overlapping balloons with independent controls"),
    ("rewind", "empty", "Rewind reverse direction of a moving shuttle"),
    ("pace", "empty", "Pace linear and smooth motion easing comparison"),
    ("beacon", "empty", "Beacon star and diamond polygon picking"),
    ("skiff", "empty", "Skiff sailboat with independent width and height"),
    ("fleet", "empty", "Fleet duplicate a hierarchy of boats with duplicate-tree"),
    ("trio", "empty", "Trio win by collecting any two stars with a fixed collection goal"),
    ("rush", "empty", "Rush timed game with a countdown and a deadline"),
    ("crosswind", "empty", "Crosswind automatically assign free arrows to collectible targets with auto-keys"),
    ("compass", "empty", "Compass game with arrow key controls"),
    ("catch", "empty", "Catch moving targets in a collection game"),
    ("signal", "empty", "Signal button to pause a moving circle"),
    ("launch", "empty", "Launch on click with autoplay off and an exact period"),
    ("relay", "empty", "Relay controls with parent-id, bind-id and then-id"),
    ("flyby", "orbit", "Flyby insert a destination before a weighted stop"),
    ("reroute", "orbit", "Reroute reorder and remove motion destinations with weights"),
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
        provenance = recipe
        if name == "fleet":
            initial = "examples/skiff.recipe"
            edits = (ROOT / initial).read_text(encoding="utf-8").rstrip("\n") + "\n" + edits
            provenance = f"{initial} followed by {recipe}"
        commands = (ROOT / replay).read_text(encoding="utf-8").rstrip("\n")
        text = (f"Base source: examples/{base}.json\n"
                "Apply with Studio --edit to a fresh JSON path. Check and build with the CLI. "
                "Run the replay on the exported .vplay with Player --replay.\n\n"
                f"Studio edits from {provenance}\n```recipe\n{edits}\n```\n\n"
                f"Player checks from {replay}\n```replay\n{commands}\n```")
        if name in CONTROLLERS:
            if name == "controls":
                state = "examples/controls-state.replay"
                commands += "\nrestart\n" + (ROOT / state).read_text(encoding="utf-8").rstrip("\n")
                replay = f"{replay} followed by a restart and {state}"
            controller = f"examples/{name}.vts"
            script = (ROOT / controller).read_text(encoding="utf-8").rstrip("\n")
            setup = ""
            if name == "starlock":
                initial = "examples/starlock-board.recipe"
                board = (ROOT / initial).read_text(encoding="utf-8").rstrip("\n")
                setup = (f"Apply {initial} first with Studio --edit to a fresh board.json. "
                         "Use board.json as input to the next recipe. Keep the two passes separate.\n"
                         f"```setup\n{board}\n```\n\n")
            text = (f"Base source: examples/{base}.json\n" + setup +
                    f"Apply {recipe} with Studio --edit to a fresh scene.json.\n```recipe\n{edits}\n```\n\n"
                    f"Save {controller} separately as controller.vts.\n```vts\n{script}\n```\n\n"
                    "With VS41 or later, run these commands in the folder containing scene.json and controller.vts. "
                    "Use fresh outputs. Keep the two files inside editable.vproj together.\n"
                    "vetorim-studio --project scene.json controller.vts editable.vproj\n"
                    "vetorim-cli check editable.vproj\n"
                    "vetorim-cli build editable.vproj saved.vplay\n"
                    "vetorim-cli web editable.vproj saved-site\n"
                    "Save the replay as checks.replay before running the next command.\n"
                    "vetorim-player --replay saved.vplay checks.replay\n"
                    "For a separate direct export run vetorim-cli check scene.json --script controller.vts, then "
                    "vetorim-cli build scene.json --script controller.vts scene.vplay and "
                    "vetorim-cli web scene.json --script controller.vts site. Use fresh output paths. "
                    "Save the replay as checks.replay and run vetorim-player --replay scene.vplay checks.replay.\n"
                    f"Player checks from {replay}\n```replay\n{commands}\n```")
        yield dict(id="workflow-" + name, version=1, source=recipe, title=title, text=text)


def compounds(text):
    # Keep complete command names and key chords separate from ordinary terms.
    folded = unicodedata.normalize("NFC", text.casefold())
    # Python's Unicode word class excludes uncomposed combining marks.
    if not folded.isascii():
        folded = "".join("_" if unicodedata.category(c).startswith("M") else c for c in folded)
    options = re.findall(r"(?<![\w-])--[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?![\w-])", folded)
    return set(options) | set(re.findall(r"\w+(?:[+-]\w+)+", folded))


def search(query):
    terms = tokens(query)
    commands = compounds(query)
    ranked = []
    for doc in records():
        heading = doc["title"] + " " + doc["id"]
        body = doc["text"]
        exact = len(commands & compounds(heading + " " + body)) if commands else 0
        score = 3 * len(terms & tokens(heading)) + len(terms & tokens(body))
        if exact or score:
            # Break a tie with a guide entry for the same named example.
            named = doc["id"] == "workflow-" + query.strip().casefold()
            in_title = len(commands & compounds(heading)) if commands else 0
            ranked.append(((exact, score, in_title, named), doc))
    ranked.sort(key=lambda item: item[0], reverse=True)
    return [doc for _, doc in ranked[:3]]


if __name__ == "__main__":
    if not sys.stdout.isatty():
        sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("query", nargs="*")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--jsonl", type=Path, help="Write the entire index to a UTF-8 JSONL file")
    output.add_argument("--json", action="store_true", help="Print ranked search results as a JSON array")
    args = parser.parse_args()
    if args.json:
        query = " ".join(args.query).strip()
        if not query:
            parser.error("--json requires a search query")
        print(json.dumps(search(query), ensure_ascii=False))
    elif args.jsonl:
        with args.jsonl.open("w", encoding="utf-8", newline="\n") as out:
            for record in records():
                print(json.dumps(record, ensure_ascii=False), file=out)
    elif args.query:
        for doc in search(" ".join(args.query)):
            print(f"[{doc['id']}] {doc['source']} | {doc['title']}\n{doc['text']}\n")
    else:
        parser.print_help()
