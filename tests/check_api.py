"""Verify catalog identity, live CLI checks, invalid spellings and Player replays."""
import argparse
from collections import Counter
from copy import deepcopy
from io import StringIO
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from unittest.mock import patch

from clean import ROOT
import source_kit

sys.path.insert(0, str(ROOT / "docs"))
import api_catalog as catalog
import api_search


# Public IDs form a compatibility baseline. New entries may extend it.
BASE = {
    "": "Array Audio Boolean Button CheckBox ComboBox Event Image Keyboard Label Math MouseEvent "
        "MovieClip Number RadioButton SceneGroup Slider Sprite String TextInput TimerEvent Video int",
    "Array": "capacity clear fill length pop push reverse withCapacity",
    "Audio": "play stop",
    "CheckBox": "bindMark checked",
    "ComboBox": "bindList choose expanded",
    "Control": "enabled",
    "Display": "addEventListener alpha bindKey collect hitTestObject moveBy rotation scaleX scaleY visible x y",
    "Event": "AT_FRAME ENTER_FRAME SUBMIT currentTarget",
    "Group": "pauseTree playTree resetTree",
    "Keyboard": "DOWN LEFT RIGHT UP",
    "Label": "text",
    "Math": "abs ceil floor max min round",
    "MouseEvent": "CLICK currentTarget",
    "MovieClip": "pause play playing reset reverse toggle",
    "RadioButton": "bindChoice select selected",
    "SceneGroup": "activate",
    "Slider": "bindThumb value",
    "String": "length",
    "TextInput": "bindText text",
    "TimerEvent": "TIMER",
    "Video": "pause play reset",
}


def check_index(data):
    catalog.validate(data)
    required = {f"{owner}.{name}" if owner else name
                for owner, names in BASE.items() for name in names.split()}
    missing = required - {item["id"] for item in data["symbols"]}
    if missing:
        raise ValueError(f"Missing API entries: {sorted(missing)}")
    inventory = set(source_kit.names())
    for files in data["examples"].values():
        for key in ("drawing", "controller", "replay"):
            name = files[key]
            if name not in inventory or not (ROOT / name).is_file():
                raise ValueError(f"Missing API evidence: {name}")
    members = Counter(item["id"].split(".")[-1] for item in data["symbols"])
    for item in data["symbols"]:
        path = ROOT / data["examples"][item["example"]]["controller"]
        source = path.read_text(encoding="utf-8")
        if item["snippet"] not in source:
            raise ValueError(f"Stale example for {item['id']}")
        owner, _, member = item["id"].rpartition(".")
        if members[member] > 1:
            # Shared member names need a typed receiver in the cited fixture.
            start = source.index(item["snippet"]) + catalog.token_span(item)[0]
            receiver = re.search(r"(\w+)\.$", source[:start])
            declarations = re.findall(r"\b" + receiver[1] + r"\s*:\s*(\w+)", source[:start]) if receiver else []
            if not declarations or declarations[-1] != owner:
                raise ValueError(f"Wrong receiver for {item['id']} in {path.name}")
    if catalog.render(data) != catalog.REFERENCE.read_text(encoding="utf-8"):
        raise ValueError("Regenerate docs/script-api.md with docs/api_catalog.py --write")


def check_queries(data):
    for query, expected in [
        ("Slider.bindThumb", ["Slider.bindThumb"]),
        ("speed.bindThumb()", ["Slider.bindThumb"]),
        ("play", ["Audio.play", "MovieClip.play", "Video.play"]),
        ("Slider.play", []), ("slider.bindthumb", []), ("", []),
    ]:
        actual = sorted(s["id"] for s in catalog.lookup(data, query))
        if actual != expected:
            raise ValueError(f"{query!r}: {actual} != {expected}")
    bad = deepcopy(data)
    by_id = {s["id"]: s for s in bad["symbols"]}
    for key in ("example", "snippet"):
        by_id["Audio.play"][key] = by_id["Video.play"][key]
    try:
        check_index(bad)
    except ValueError as error:
        if "Wrong receiver for Audio.play" not in str(error):
            raise
    else:
        raise ValueError("Accepted video evidence for Audio.play")
    for change in ({"help": ""}, {"example": "missing"}, {"kind": "typo"},
                   {"signature": "wrong()"}, {"snippet": "unknown"}):
        bad = deepcopy(data)
        bad["symbols"][0].update(change)
        try:
            catalog.validate(bad)
        except ValueError:
            continue
        raise ValueError(f"Accepted a malformed record: {change}")
    bad = deepcopy(data)
    bad["symbols"].append(bad["symbols"][0])
    try:
        catalog.validate(bad)
    except ValueError:
        return
    raise ValueError("Accepted a duplicate API ID")


def check_receivers(data, model, port=11434, *, live=False):
    cases = [
        ("How do I use play()?", "Audio.play MovieClip.play Video.play"),
        ("Which objects support pause()?", "MovieClip.pause Video.pause"),
        ("Does Video support play()?", "Video.play"),
        ("How do I use reset()?", "MovieClip.reset Video.reset"),
        ("What does reverse() do?", "Array.reverse MovieClip.reverse"),
        ("Who exposes `length`?", "Array.length String.length"),
        ("Which event has `currentTarget`?", "Event.currentTarget MouseEvent.currentTarget"),
        ("Where is `text` declared?", "Label.text TextInput.text"),
        ("Can I call Slider.play()?", ""),
        ("Can I call play() on a Slider?", ""),
        ("Can I call stop() on a Slider?", ""),
        ("Can I use Slider . play()?", ""),
        ("How does MovieClip.pause() work?", "MovieClip.pause"),
        ("I need help. How does Audio.play() work?", "Audio.play"),
        ("How do I teleport a Sprite using Sprite.teleport()?", ""),
        ("What about Engine.Video.play()?", ""),
        ("What about Engine. Video.play()?", ""),
        ("What does Unknown. play() do?", ""),
        ("How do I call teleport (x, y)?", ""),
        ("Does Math support play()?", ""),
        ("How do I use Video. play ()?", "Video.play"),
        ("Can I use teleport()?", ""),
        ("How do I use Video.play() and Slider.play()?", ""),
        ("How do I use speed.bindThumb(knob)?", "Slider.bindThumb"),
    ]
    if live:
        cases += [
            ("How do I play a video?", "Video.play"),
            ("How do I connect to a PostgreSQL database?", ""),
            ("How can I send an HTTP request?", ""),
        ]
    for question, expected in cases:
        entries = api_search.search(data, question, model, port)
        ids = sorted(s["id"] for s in entries)
        if ids != sorted(expected.split()):
            raise ValueError(f"{question!r}: expected {expected!r}, got {ids}")
    print(f"API receiver and missing-feature checks passed: {len(cases)} cases")


def check_search(data):
    model = "test:local"
    question = "How do I pause a movie clip?"
    info = {"details": {"format": "gguf"}}
    answer = {"done": True, "response": '{"ids":["MovieClip.pause"]}'}
    with patch.object(api_search, "request", side_effect=AssertionError("Unexpected network access")):
        check_receivers(data, model)
        for symbol in data["symbols"]:
            key = symbol["id"]
            assert api_search.search(data, key, model) == catalog.lookup(data, key)
        assert api_search.search(data, "speed.bindThumb()", model)[0]["id"] == "Slider.bindThumb"
        assert api_search.search(data, "play", model) == catalog.lookup(data, "play")
        assert not api_search.search(data, "Slider.play", model)
        assert not api_search.search(data, question)
    with patch.object(api_search, "request", side_effect=[info, answer]) as send:
        assert api_search.search(data, question, model) == catalog.lookup(data, "MovieClip.pause")
        first, second = send.call_args_list
        assert first.args == (11434, "/api/show", {"model": model})
        assert second.args[1] == "/api/generate" and second.args[2]["prompt"] == question
        assert "examples/" not in str(second.args[2])
    with patch.object(api_search, "request", side_effect=[info, dict(answer, response='{"ids":[]}')]) as send:
        assert not api_search.search(data, "How can I check for overlap between objects?", model)
        prompt = send.call_args.args[2]["system"]
        assert "Display.hitTestObject - Test overlap" in prompt
        assert prompt.count(" - ") <= 4
    for bad in ('{"ids":["Fake.play"]}', '{"ids":["Audio.play","Audio.play"]}',
                '{"ids":[],"command":"save"}', '{"ids":[],"ids":[]}', 'invalid',
                '{"ids":["String","Array","Audio","Slider"]}', '{"ids":[{}]}'):
        with patch.object(api_search, "request", side_effect=[info, dict(answer, response=bad)]):
            try:
                api_search.search(data, question, model)
            except ValueError:
                continue
            raise ValueError("Accepted untrusted API selection")
    # A duplicate key can put arbitrary terminal text into the decoder exception.
    malicious = dict(answer, response='{"extra\\nFORGED":1,"extra\\nFORGED":2}')
    with patch.object(api_search, "request", side_effect=[info, malicious]), \
            patch.object(sys, "argv", ["api_search.py", "--model", model, question]), \
            patch.object(sys, "stderr", new_callable=StringIO) as errors:
        try:
            api_search.main()
        except SystemExit as exc:
            assert exc.code == 2 and "FORGED" not in errors.getvalue()
            assert "Invalid question" in errors.getvalue()
        else:
            raise ValueError("Accepted a duplicate model key")
    for remote in (dict(info, remote_host="remote"), dict(info, remote_model="remote"), {}):
        with patch.object(api_search, "request", return_value=remote) as send:
            try:
                api_search.search(data, question, model)
            except ValueError:
                assert send.call_count == 1
                continue
            raise ValueError("Sent a question without confirming a local model")
    with patch("http.client.HTTPConnection") as connect:
        reply = connect.return_value.getresponse.return_value
        for reply.status, payload in [(302, b"{}"), (200, b"x" * (api_search.MAX_REPLY + 1))]:
            reply.read.return_value = payload
            try:
                api_search.search(data, question, model)
            except ValueError:
                continue
            raise ValueError("Accepted redirect or oversized response")
        assert connect.call_count == 2
        connect.assert_called_with("127.0.0.1", 11434, timeout=120)
    print("API search passed offline symbol, model selection and isolation checks")


def verify(cli, player):
    data = catalog.load()
    check_index(data)
    check_queries(data)
    check_search(data)
    checks = 0
    with tempfile.TemporaryDirectory(prefix="vetorim-api-") as directory:
        work = Path(directory)
        for name, files in data["examples"].items():
            source = ROOT / files["controller"]
            drawing = ROOT / files["drawing"]
            game = work / (name + ".vplay")
            for command in ([cli, "check", drawing, "--script", source],
                            [cli, "build", drawing, "--script", source, game]):
                subprocess.run(command, cwd=work, check=True, stdout=subprocess.PIPE, timeout=15)
            result = subprocess.check_output([player, "--replay", game, ROOT / files["replay"]],
                                             cwd=work, text=True, timeout=15)
            if result.strip() != f"Replay passed: {files['assertions']} assertions":
                raise ValueError(f"Unexpected replay result for {name}: {result}")
            checks += files["assertions"]
        draft = work / "invalid.vts"
        for item in data["symbols"]:
            files = data["examples"][item["example"]]
            text = (ROOT / files["controller"]).read_text(encoding="utf-8")
            start = text.index(item["snippet"])
            _, end = catalog.token_span(item)
            pos = start + end
            draft.write_bytes((text[:pos] + "Invalid" + text[pos:]).encode("utf-8"))
            result = subprocess.run([cli, "check", ROOT / files["drawing"], "--script", draft],
                                    cwd=work, capture_output=True, timeout=15)
            if result.returncode != 1 or not re.search(rb"invalid\.vts:", result.stderr):
                raise ValueError(f"Expected a script diagnostic for {item['id']}: {result.stderr[:200]}")
    print(f"API catalog verified: {len(data['symbols'])} symbols, {len(data['examples'])} replays, "
          f"{checks} assertions and {len(data['symbols'])} rejected spellings")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, required=True)
    parser.add_argument("--live-model", help="also test relevance on an installed local Ollama model")
    parser.add_argument("--port", type=int, default=11434)
    args = parser.parse_args()
    folder = args.bin_dir.resolve(strict=True)
    ext = ".exe" if os.name == "nt" else ""
    verify(folder / ("vetorim-cli" + ext), folder / ("vetorim-player" + ext))
    if args.live_model:
        check_receivers(catalog.load(), args.live_model, args.port, live=True)
