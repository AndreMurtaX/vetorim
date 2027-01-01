"""Check exported logic in Node or generate browser checks for the same replays."""
import argparse
from contextlib import nullcontext
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/debug"
CLI = BIN / "vetorim-cli"
W4_LOGIC = {"flight": 13, "docking": 21, "pilot": 22, "helm": 24, "boarding": 14, "tickets": 16, "airmail": 16, "dispatch": 15, "eclipse": 22, "lantern": 14, "mooring": 8, "clearance": 21, "safety": 8, "tidepost": 30, "starlock": 29, "sunvault": 20, "fireflies": 14, "orbit": 9, "rush": 18, "pace": 10, "tempo": 6, "rewind": 10}

# (pixel samples, all additional assertions in the native graphics replay)
W4_GRAPHICS = {"starlock": (10, 11), "tidepost": (12, 12)}
W6_LOGIC = {**W4_LOGIC, "hold": 12, "capacity": 9}
W6_GRAPHICS = {**W4_GRAPHICS, "flight": (6, 6), "dispatch": (4, 7), "boarding": (5, 9),
            "tickets": (4, 7), "airmail": (4, 8), "sunvault": (8, 9),
            "hold": (4, 7), "capacity": (4, 7)}
W4_COUNTS = {name: count + W4_GRAPHICS.get(name, (0, 0))[1] for name, count in W4_LOGIC.items()}


W6_COUNTS = {name: count + W6_GRAPHICS.get(name, (0, 0))[1] for name, count in W6_LOGIC.items()}
CASES = {**W6_LOGIC, "scoreboard": 94, "bonus": 14, "controls": 18}
GRAPHICS = {**W6_GRAPHICS, "scoreboard": (45, 45), "bonus": (4, 7), "controls": (9, 10)}
INPUT_COUNTS = {"controls": 18}


def page_count(name):
    return CASES[name] + INPUT_COUNTS.get(name, 0) + GRAPHICS.get(name, (0, 0))[1]


def page_replay(name, rows):
    if name in INPUT_COUNTS:
        state = replay_rows((ROOT / f"examples/{name}-state.replay").read_text(encoding="utf-8"))
        rows = rows + [["restart"]] + state
    if name not in GRAPHICS:
        return rows
    extra = replay_rows((ROOT / f"examples/{name}-pixels.replay").read_text(encoding="utf-8"))
    if sum(row[:1] == ["pixel"] for row in extra) != GRAPHICS[name][0]:
        raise RuntimeError(f"Unexpected pixel count for {name}")
    return rows + [["restart"]] + extra


HARNESS = """
try {
    // Run the real DOM inputs with a deterministic clock.
    let now = 0;
    Object.defineProperty(performance, "now", {value: () => now});
    restart();
    let checks = 0;
    for (const [index, row] of REPLAY.entries()) {
        if (row.length === 0) continue;
        const line = "Replay line " + (index + 1) + ": ";
        const [cmd,a,b,c] = row;
        const key = (key, code) => window.dispatchEvent(new KeyboardEvent("keydown", {key, code}));
        let ok;
        switch (cmd) {
            case "advance": now += +a; sync(); continue;
            case "type":
                if (!focusedInput || !/^[A-Z0-9_]+$/.test(a)) throw Error(line + "expected a focused input and uppercase text");
                for (const ch of a) key(ch === "_" ? " " : ch,ch === "_" ? "Space" : "Key"+ch);
                continue;
            case "submit":
            case "backspace":
            case "escape":
                if (!focusedInput) throw Error(line + "expected a focused input");
                key({submit:"Enter",escape:"Escape",backspace:"Backspace"}[cmd],"");
                continue;
            case "drag": {
                const box = canvas.getBoundingClientRect();
                const fire = (type,x,y) => canvas.dispatchEvent(new MouseEvent(type,{
                    button:0,clientX:Math.ceil(box.left+x*box.width/900),clientY:Math.ceil(box.top+y*box.height/540)
                }));
                fire("pointerdown",a,b);
                fire("pointermove",c,row[4]);
                fire("pointerup",c,row[4]);
                fire("click",c,row[4]);
                continue;
            }
            case "click": {
                const box = canvas.getBoundingClientRect();
                canvas.dispatchEvent(new MouseEvent("click", {
                    clientX: Math.ceil(box.left + a*box.width/900),
                    clientY: Math.ceil(box.top + b*box.height/540)
                }));
                continue;
            }
            case "restart": document.getElementById("restart").click(); continue;
            case "space": key(" ", "Space"); continue;
            case "press": key("Arrow" + a[0].toUpperCase()+a.slice(1)); continue;
            case "pixel": {
                const coordinate = value => /^(0|[1-9][0-9]*)$/.test(value);
                if (row.length !== 4 || !coordinate(a) || !coordinate(b) ||
                    +a >= 900 || +b >= 540 || !/^[0-9a-fA-F]{6}$/.test(c))
                    throw Error(line + "invalid pixel assertion");
                const data = ctx.getImageData(+a,+b,1,1).data;
                const actual = Array.from(data, v => v.toString(16).padStart(2,"0")).join("").toUpperCase();
                const expected = c.toUpperCase() + "FF";
                if (actual !== expected)
                    throw Error(line + "pixel " + a + "," + b + " expected " + expected + ", got " + actual);
                ok = true;
                break;
            }
            case "status":
                ok = statusLine.textContent === row.slice(1).join(" ");
                break;
            case "counter":
            case "flag": {
                const fields = cmd === "counter" ? counters : flags;
                if (row.length !== 3) throw Error(line + "invalid argument count");
                if (!fields.has(a)) throw Error(line + "unknown " + cmd + " " + a);
                const actual = String(fields.get(a));
                if (actual !== b) throw Error(line + cmd + " " + a + ": expected " + b + ", got " + actual);
                ok = true;
                break;
            }
            case "local-enabled":
                ok = row.length === 3 && byId.has(a) && String(!disabled.has(a)) === b;
                break;
            case "enabled":
                ok = row.length === 3 && byId.has(a) && String(byId.get(a).world.enabled) === b;
                break;
            case "visible":
                ok = row.length === 3 && byId.has(a) && String(byId.get(a).world.visible) === b;
                break;
            case "position": {
                const o = byId.get(a);
                ok = !collected.has(a) && o.world.x === +b && o.world.y === +c;
                break;
            }
            case "score": ok = collected.size === +a && goal === +b; break;
            case "won": ok = String(won()) === a; break;
            case "remaining": ok = scene.time_limit_ms-elapsed === +a; break;
            case "timeout": ok = String(timeout()) === a; break;
            default: throw Error(line + "unexpected replay command");
        }
        if (!ok) throw Error(line + row.join(" ") + " after " + checks);
        checks++;
    }
    if (CHECK_PIXELS && ctx.getImageData(100,100,1,1).data[3] !== 255) throw Error("empty canvas");
    document.body.dataset.verdict = "pass-" + checks;
} catch (e) { document.body.dataset.verdict = "failed " + e.message; }
const verdict = document.createElement("h1");
verdict.textContent = document.body.dataset.verdict;
document.body.prepend(verdict);
"""


def run(*args, fail=False, timeout=15):
    result = subprocess.run(args, cwd=ROOT, capture_output=True, timeout=timeout)
    if bool(result.returncode) != fail:
        raise RuntimeError(result.stderr.decode(errors="replace")[:500])
    return result.stdout.decode("utf-8", errors="replace")


def replay_rows(text):
    return [line.partition("#")[0].split() for line in text.split("\n")]


def write_test_page(site, markup, script):
    # Binary writes keep the browser input identical on Windows and Unix.
    page = site / "test.html"
    html = markup.replace("</head>", '<script defer src="check.js"></script></head>')
    (site / "check.js").write_bytes(script.encode("utf-8"))
    page.write_bytes(html.encode("utf-8"))
    return page


def harness(rows, pixels):
    # Apply settings before inserting user tokens. Never rewrite replay data.
    return HARNESS.replace("CHECK_PIXELS", json.dumps(pixels)).replace("REPLAY", json.dumps(rows))


def check_node(node, dst, rows, count, reject_line=None, *, pixels=False, override="", reason=""):
    host = (ROOT / "tests/web_host.js").read_text(encoding="utf-8")
    logic = (dst / "player.js").read_text(encoding="utf-8")
    test = override + harness(rows, pixels)
    entry = dst / "logic.cjs"
    entry.write_text('"use strict";\n' + host + "\n" + logic + "\n" + test +
                     "\nconsole.log(document.body.dataset.verdict);", encoding="utf-8")
    verdict = run(node, entry).strip()
    if reject_line is not None:
        if not verdict.startswith(f"failed Replay line {reject_line}:") or reason not in verdict:
            raise RuntimeError(f"Unexpected result for {rows}: {verdict}")
        return
    if verdict != f"pass-{count}":
        raise RuntimeError(dst.name + ": " + verdict)


def check_overlap(root, node):
    source = root / "edges.json"
    script = root / "edges.vts"
    objects = [{"id": name, "shape": "ellipse", "color": "#B0DEEB",
                "pos": {"x": 10, "y": y}, "size": {"x": 10, "y": 10}}
               for name, y in [("coin", 10), ("other", 40), ("ship", 20), ("test", 60)]]
    source.write_text(json.dumps({"version": 1, "objects": objects, "background": "#112233"}), encoding="utf-8")
    script.write_text("""public class Edges {
        public var ship:Sprite;
        public var coin:Sprite;
        public var other:Sprite;
        public var test:Sprite;
        private var hits:int = 0;
        public function Edges() {
            ship.addEventListener(MouseEvent.CLICK, rise);
            ship.bindKey(Keyboard.UP);
            coin.addEventListener(MouseEvent.CLICK, take);
            coin.bindKey(Keyboard.LEFT);
            other.addEventListener(MouseEvent.CLICK, finish);
            test.addEventListener(MouseEvent.CLICK, probe);
            test.bindKey(Keyboard.RIGHT);
        }
        private function rise(e:MouseEvent):void { ship.moveBy(0, -1); }
        private function take(e:MouseEvent):void { coin.collect(); }
        private function finish(e:MouseEvent):void { other.collect(); }
        private function probe(e:MouseEvent):void {
            if (ship.hitTestObject(coin) && coin.hitTestObject(ship)) { hits++; }
        }
    }""", encoding="utf-8")
    steps = """press right
counter hits 0
press up
press right
counter hits 1
press left
visible coin false
press right
counter hits 1
restart
press up
press right
counter hits 1"""
    replay = root / "edges.replay"
    replay.write_text(steps, encoding="utf-8")
    binary = root / "edges.vplay"
    site = root / "edges-web"
    run(CLI, "build", source, "--script", script, binary)
    if run(BIN / "vetorim-player", "--replay", binary, replay).strip() != "Replay passed: 5 assertions":
        raise RuntimeError("Overlap boundary mismatch")
    run(CLI, "web", binary, site)
    check_node(node, site, replay_rows(steps), 5)
    print("5 overlap boundary assertions passed in Player and JS")


def check_counter_updates(root, node):
    scene = "examples/flight.json"
    source = (ROOT / "examples/tickets.vts").read_text(encoding="utf-8")
    script = root / "arithmetic.vts"
    script.write_text(source.replace("tickets++;", """
        if (tickets == 0) {
            tickets = 2147483647;
            tickets += 1;
        } else {
            tickets -= 1;
            tickets += 0;
        }""").replace("tickets--;", "tickets -= -2147483648;"), encoding="utf-8")
    steps = """click 740 110
counter tickets -2147483648
click 740 110
counter tickets 2147483647
click 185 310
counter tickets -1
click 740 110
counter tickets -2
restart
counter tickets 0"""
    replay = root / "arithmetic.replay"
    replay.write_text(steps, encoding="utf-8")
    binary = root / "arithmetic.vplay"
    site = root / "arithmetic-web"
    run(CLI, "build", scene, "--script", script, binary)
    if run(BIN / "vetorim-player", "--replay", binary, replay).strip() != "Replay passed: 5 assertions":
        raise RuntimeError("Counter arithmetic mismatch")
    run(CLI, "web", binary, site)
    check_node(node, site, replay_rows(steps), 5)
    print("5 counter arithmetic checks passed in Player and JS")


def check_movement_limits(root, node):
    text = (ROOT / "examples/pilot.vts").read_text(encoding="utf-8")
    script = root / "limits.vts"
    script.write_text(text.replace("envelope.moveBy(40, 0);", """
        if (envelope.playing) {
            envelope.moveBy(10000, -10000);
            envelope.moveBy(10000, -10000);
            envelope.moveBy(-5, 6);
        } else {
            envelope.moveBy(-10000, 10000);
            envelope.moveBy(-10000, 10000);
            envelope.moveBy(5, -6);
        }
    """), encoding="utf-8")
    steps = """press right
position envelope 10095 -9912
position badge 10169 -9696
restart
click 740 110
press right
position envelope -9895 10076
position badge -9821 10292
restart
position envelope 100 82"""
    replay = root / "limits.replay"
    replay.write_text(steps, encoding="utf-8")
    binary = root / "limits.vplay"
    site = root / "limits-web"
    run(CLI, "build", "examples/flight.json", "--script", script, binary)
    if run(BIN / "vetorim-player", "--replay", binary, replay).strip() != "Replay passed: 5 assertions":
        raise RuntimeError("Movement limit mismatch")
    run(CLI, "web", binary, site)
    check_node(node, site, replay_rows(steps), 5)
    print("5 movement boundary assertions passed in Player and JS")


def check_buttons(root, node):
    source = ROOT / "examples/controls.json"
    rebuilt = root / "controls.json"
    run(BIN / "vetorim-studio", "--edit", "examples/flight.json", source.with_suffix(".recipe"), rebuilt)
    if json.loads(source.read_bytes()) != json.loads(rebuilt.read_bytes()):
        raise RuntimeError("Controls recipe mismatch")

    def check(script, replay, expected):
        binary = root / (script.stem + ".vplay")
        site = root / (script.stem + "-site")
        run(CLI, "build", rebuilt, "--script", script, binary)
        run(CLI, "web", binary, site)
        outcome = run(BIN / "vetorim-player", "--replay", binary, replay)
        if outcome.strip() != f"Replay passed: {expected} assertions":
            raise RuntimeError("Button replay mismatch")
        check_node(node, site, replay_rows(replay.read_text(encoding="utf-8")), expected)
        return site

    studio = BIN / "vetorim-studio"
    generated = root / "generated-controls.vproj"
    run(studio, "--starter-controls", "examples/flight.json", generated)
    contents = {path.name: path.read_bytes() for path in generated.iterdir()}
    if set(contents) != {"scene.json", "controller.vts"} or json.loads(contents["scene.json"]) != json.loads(source.read_bytes()):
        raise RuntimeError("Playback panel project mismatch")
    run(studio, "--starter-controls", "examples/flight.json", generated, fail=True)
    if contents != {path.name: path.read_bytes() for path in generated.iterdir()}:
        raise RuntimeError("Existing controls project changed")
    for bad in [source, ROOT / "examples/empty.json"]:
        rejected = root / "rejected-controls.vproj"
        run(studio, "--starter-controls", bad, rejected, fail=True)
        if rejected.exists():
            raise RuntimeError("Unexpected project after panel rejection")
    binary = root / "generated-controls.vplay"
    generated_site = root / "generated-controls-web"
    run(CLI, "build", generated, binary)
    run(CLI, "web", generated, generated_site)
    steps = source.with_suffix(".replay")
    if run(BIN / "vetorim-player", "--replay", binary, steps).strip() != "Replay passed: 18 assertions":
        raise RuntimeError("Generated panel mismatch")
    check_node(node, generated_site, replay_rows(steps.read_text(encoding="utf-8")), 18)
    print("Generated playback controls passed 18 assertions per host")
    site = check(source.with_suffix(".vts"), source.with_suffix(".replay"), 18)
    states = source.with_name("controls-state.replay")
    named = source.with_name("named-controls.vts")
    if "private const ON:Boolean = true;" not in named.read_text(encoding="utf-8"):
        raise RuntimeError("Missing Boolean constant in Controls variant")
    named_site = check(named, steps, 18)
    named_program = root / "named-controls.vplay"
    if named_program.read_bytes() != (root / "controls.vplay").read_bytes() or any(
            (named_site / file).read_bytes() != (site / file).read_bytes()
            for file in ("index.html", "player.js", "style.css")):
        raise RuntimeError("Boolean constants changed the Controls exports")
    if run(BIN / "vetorim-player", "--replay", named_program, states).strip() != "Replay passed: 18 assertions":
        raise RuntimeError("Named Controls input mismatch")
    check_node(node, named_site, replay_rows(states.read_text(encoding="utf-8")), 18)
    print("Boolean constants matched literal exports and passed 36 checks per host")
    if run(BIN / "vetorim-player", "--replay", binary, states).strip() != "Replay passed: 18 assertions":
        raise RuntimeError("Input state mismatch")
    check_node(node, generated_site, replay_rows(states.read_text(encoding="utf-8")), 18)
    for malformed in ["enabled pausePad True", "enabled missing true", "enabled pausePad false",
                      "enabled pausePad true extra", "local-enabled pausePad", "local-enabled pausePad 1",
                      "local-enabled missing false"]:
        check_node(node, site, replay_rows(malformed), 0, reject_line=1)
    samples = source.with_name("controls-pixels.replay")
    check_node(node, site, replay_rows(samples.read_text(encoding="utf-8")), 10, pixels=True)
    nested = root / "nested-controls.vts"
    nested.write_text("""public class Nested {
    public var deck:Button;
    public var shadow:Button;
    public var pausePad:Button;
    public var bar1:Button;
    public var resumePad:Button;
    public var leaks:int = 0;
    public var taps:int = 0;
    public var local:int = 0;
    public function Nested() {
        deck.addEventListener(MouseEvent.CLICK, leak);
        shadow.addEventListener(MouseEvent.CLICK, leak);
        pausePad.addEventListener(MouseEvent.CLICK, stop);
        bar1.addEventListener(MouseEvent.CLICK, tap);
        resumePad.addEventListener(MouseEvent.CLICK, resetPad);
        bar1.bindKey(Keyboard.UP);
        pausePad.bindKey(Keyboard.LEFT);
        resumePad.bindKey(Keyboard.RIGHT);
    }
    private function stop(e:MouseEvent):void { e.currentTarget.enabled = false; }
    private function leak(e:MouseEvent):void { leaks++; }
    private function tap(e:MouseEvent):void {
        taps++;
        e.currentTarget.enabled = !e.currentTarget.enabled;
    }
    private function resetPad(e:MouseEvent):void {
        if (bar1.enabled) {
            local++;
            shadow.visible = false;
            pausePad.enabled = true;
        } else {
            bar1.enabled = true;
        }
    }
}
""", encoding="utf-8")
    replay = root / "nested-controls.replay"
    replay.write_text("""press left
click 387 477
click 361 477
press up
visible bar1 true
local-enabled bar1 true
enabled bar1 false
counter leaks 0
counter taps 0
press right
counter local 1
visible shadow false
enabled shadow true
local-enabled shadow true
enabled bar1 true
press up
local-enabled bar1 false
enabled bar1 false
counter taps 1
click 387 477
press up
counter taps 1
counter leaks 0
press right
click 387 477
counter taps 2
counter local 1
restart
click 387 477
counter taps 1
counter leaks 0
click 449 462
counter leaks 1
""", encoding="utf-8")
    check(nested, replay, 20)
    print("Button input passed 56 assertions per host and 9 simulated colors")


def check_scoreboard(root, node):
    source = ROOT / "examples/scoreboard.json"
    rebuilt = root / "scoreboard.json"
    run(BIN / "vetorim-studio", "--edit", "examples/flight.json", source.with_suffix(".recipe"), rebuilt)
    if json.loads(rebuilt.read_bytes()) != json.loads(source.read_bytes()):
        raise RuntimeError("Scoreboard recipe mismatch")
    binary = root / "scoreboard.vplay"
    site = root / "scoreboard-web"
    run(CLI, "build", rebuilt, "--script", source.with_suffix(".vts"), binary)
    # Compare against the pre-helper statements at all three call sites.
    text = source.with_suffix(".vts").read_text(encoding="utf-8")
    before, rest = text.split("private function refreshMeter():void {")
    _, after = rest.split("}", 1)
    body = " ".join(f"cover{i}.visible = points < {i * 5};" for i in range(1, 6))
    plain = root / "inline.vts"
    plain.write_text(before + after.replace("this.refreshMeter();", body).replace("refreshMeter();", body),
                     encoding="utf-8")
    baseline = root / "inline.vplay"
    run(CLI, "build", rebuilt, "--script", plain, baseline)
    if baseline.read_bytes() != binary.read_bytes():
        raise RuntimeError("Helper expansion changed Scoreboard bytecode")
    run(CLI, "web", binary, site)
    steps = source.with_suffix(".replay")
    if run(BIN / "vetorim-player", "--replay", binary, steps).strip() != "Replay passed: 94 assertions":
        raise RuntimeError("Scoreboard visibility mismatch")
    check_node(node, site, replay_rows(steps.read_text(encoding="utf-8")), 94)
    samples = source.with_name("scoreboard-pixels.replay")
    check_node(node, site, replay_rows(samples.read_text(encoding="utf-8")), 45, pixels=True)

    named = ROOT / "examples/named-score.vts"
    if "private const STEP:int = 5;" not in named.read_text(encoding="utf-8"):
        raise RuntimeError("Missing named step in Scoreboard variant")
    compiled = root / "named-score.vplay"
    named_site = root / "named-score-web"
    run(CLI, "build", rebuilt, "--script", named, compiled)
    run(CLI, "web", rebuilt, "--script", named, named_site)
    if compiled.read_bytes() != binary.read_bytes() or any(
            (named_site / file).read_bytes() != (site / file).read_bytes()
            for file in ("index.html", "player.js", "style.css")):
        raise RuntimeError("Named constants changed the Scoreboard exports")
    if run(BIN / "vetorim-player", "--replay", compiled, steps).strip() != "Replay passed: 94 assertions":
        raise RuntimeError("Named score replay failed")
    check_node(node, named_site, replay_rows(steps.read_text(encoding="utf-8")), 94)
    print("Integer constants matched literal exports and passed 94 checks per host")

    # Start each output opposite its expected state. Test all spellings at signed limits.
    edge = root / "scoreboard-edge.vts"
    script = source.with_suffix(".vts").read_text(encoding="utf-8")
    actions = [f"        cover{i}.visible = false;" for i in range(1, 5)]
    actions.append("        points = -2147483648;")
    for i, (op, value) in enumerate([("==", -2147483648), ("!==", 2147483647),
                                      ("<", 2147483647), (">=", -2147483648)], 1):
        actions.append(f"        cover{i}.visible = this.points {op} {value};")
    actions.append("        points = 2147483647;")
    for i, (op, value) in enumerate([("===", -2147483648), ("!=", 2147483647),
                                      ("<=", -2147483648), (">", 2147483647)], 1):
        actions.append(f"        lamp{i}.visible = points {op} {value};")
    for i in range(1, 5):
        script = script.replace("    public var points:", f"    public var lamp{i}:Sprite;\n    public var points:")
    start = script.index("        this.points +=")
    end = script.index("    }", start)
    edge.write_text(script[:start] + "\n".join(actions) + "\n" + script[end:], encoding="utf-8")
    binary = root / "scoreboard-edge.vplay"
    site = root / "scoreboard-edge-web"
    run(CLI, "build", rebuilt, "--script", edge, binary)
    run(CLI, "web", binary, site)
    steps = root / "scoreboard-edge.replay"
    lines = ["click 740 110", "counter points 2147483647"]
    for i in range(1, 5):
        lines.extend([f"visible cover{i} true", f"visible lamp{i} false"])
    steps.write_text("\n".join(lines), encoding="utf-8")
    if run(BIN / "vetorim-player", "--replay", binary, steps).strip() != "Replay passed: 9 assertions":
        raise RuntimeError("Scoreboard signed limits mismatch")
    check_node(node, site, replay_rows(steps.read_text(encoding="utf-8")), 9)
    print("Scoreboard passed 103 checks per host and 45 simulated color samples")


def check_boolean_literals(root, node):
    for name, before, after in [
        ("hold", "event.currentTarget.playing === false", "!event.currentTarget.playing"),
        ("clearance", "if (cleared)", "if (this.cleared !== false)"),
        ("safety", "overrideOnce || !envelope.playing && !basket.playing",
         "overrideOnce == true || envelope.playing != true && basket.playing === false"),
    ]:
        source = ROOT / f"examples/{name}.vts"
        original = source.read_text(encoding="utf-8")
        if original.count(before) != 1:
            raise RuntimeError("Missing Boolean example")
        variant = root / f"{name}-variant.vts"
        variant.write_text(original.replace(before, after), encoding="utf-8")
        binaries = []
        for script in (source, variant):
            program = root / (script.stem + "-bool.vplay")
            run(CLI, "build", "examples/flight.json", "--script", script, program)
            binaries.append(program)
        if binaries[0].read_bytes() != binaries[1].read_bytes():
            raise RuntimeError("Boolean comparison changed program")
        steps = source.with_suffix(".replay")
        result = run(BIN / "vetorim-player", "--replay", program, steps)
        if result.strip() != f"Replay passed: {CASES[name]} assertions":
            raise RuntimeError("Boolean replay mismatch")
        site = root / (name + "-bool")
        run(CLI, "web", program, site)
        check_node(node, site, replay_rows(steps.read_text(encoding="utf-8")), CASES[name])
    print("Boolean literal parity passed 41 assertions each in Player and JS")


def check_field_updates(root, node):
    def exercise(script, steps, expected):
        binary = root / (script.stem + ".vplay")
        site = root / (script.stem + "-web")
        run(CLI, "build", "examples/flight.json", "--script", script, binary)
        result = run(BIN / "vetorim-player", "--replay", binary, steps)
        if result.strip() != f"Replay passed: {expected} assertions":
            raise RuntimeError("Live counter mismatch")
        run(CLI, "web", binary, site)
        check_node(node, site, replay_rows(steps.read_text(encoding="utf-8")), expected)
    source = ROOT / "examples/bonus.vts"
    exercise(source, source.with_suffix(".replay"), 14)
    edge = root / "score-edge.vts"
    edge.write_text(source.read_text(encoding="utf-8")
                    .replace("points:int = 0", "points:int = 2147483647")
                    .replace("bonus:int = 5", "bonus:int = 1")
                    .replace("bonus += 5;", "saved = points; points -= bonus;")
                    .replace("saved = points;\n        bonus = 5;", "points += points; bonus -= bonus; saved = bonus;"),
                    encoding="utf-8")
    steps = root / "score-edge.replay"
    steps.write_text("""click 740 110
counter saved -2147483648
counter points 2147483647
click 185 315
counter points -2
counter bonus 0
counter saved 0
restart
counter points 2147483647
counter bonus 1
""", encoding="utf-8")
    exercise(edge, steps, 7)
    print("21 live integer updates and boundary checks passed in Player and JS")


def check_capacity(root, node):
    def exercise(label, script, replay, count):
        native = root / (label + ".vplay")
        site = root / (label + "-site")
        run(CLI, "build", "examples/flight.json", "--script", script, native)
        if run(BIN / "vetorim-player", "--replay", native, replay).strip() != f"Replay passed: {count} assertions":
            raise RuntimeError("Field comparison mismatch")
        run(CLI, "web", native, site)
        check_node(node, site, replay_rows(replay.read_text(encoding="utf-8")), count)

    example = ROOT / "examples/capacity.vts"
    exercise("capacity", example, example.with_suffix(".replay"), 9)
    extreme = root / "extreme.vts"
    extreme.write_text(example.read_text(encoding="utf-8")
                       .replace("seats:int = 2", "seats:int = 2147483647")
                       .replace("passengers:int = 0", "passengers:int = -2147483648")
                       .replace("seats >= 5", "seats <= passengers")
                       .replace("seats++;", "seats = -2147483648;")
                       .replace("this.passengers >= this.seats", "this.passengers > this.seats")
                       .replace("passengers === seats", "passengers !== seats"), encoding="utf-8")
    replay = root / "extreme.replay"
    replay.write_text("""click 740 110
counter seats -2147483648
click 185 173
advance 4100
position envelope 100 82
click 185 310
click 185 310
counter passengers -2147483647
click 185 173
advance 4100
position envelope 564 142
restart
counter seats 2147483647
click 185 310
counter passengers -2147483647""", encoding="utf-8")
    exercise("extreme", extreme, replay, 6)
    print("Live field comparisons passed 15 assertions in Player and JS")


def check_early_returns(root, node):
    native = root / "hold.vplay"
    site = root / "hold-site"
    replay = ROOT / "examples/hold.replay"
    run(CLI, "build", "examples/flight.json", "--script", "examples/hold.vts", native)
    if run(BIN / "vetorim-player", "--replay", native, replay).strip() != "Replay passed: 12 assertions":
        raise RuntimeError("Early return mismatch")
    run(CLI, "web", native, site)
    check_node(node, site, replay_rows(replay.read_text(encoding="utf-8")), 12)
    print("Early returns passed 12 assertions in Player and JS")


def check_dispatch(root, node):
    script = (ROOT / "examples/dispatch.vts").read_text(encoding="utf-8")
    # Expand the shared handler into two explicit receivers for comparison.
    start = script.index("    private function toggleTrack")
    end = script.index("    private function home")
    handlers = ""
    prefix = script[:start]
    for receiver in ("envelope", "basket"):
        method = "toggle" + receiver.title()
        prefix = prefix.replace("CLICK, toggleTrack", "CLICK, " + method, 1)
        handlers += script[start:end].replace("toggleTrack", method).replace("event.currentTarget", receiver)
    expanded = root / "expanded.vts"
    expanded.write_text(prefix + handlers + script[end:].replace("event.currentTarget", "sun"), encoding="utf-8")
    for label, controller in [("shared", ROOT / "examples/dispatch.vts"), ("expanded", expanded)]:
        run(CLI, "build", "examples/flight.json", "--script", controller, root / (label + ".vplay"))
        run(CLI, "web", root / (label + ".vplay"), root / label)
    for suffix in [".vplay", "/index.html", "/player.js", "/style.css"]:
        if (root / ("shared" + suffix)).read_bytes() != (root / ("expanded" + suffix)).read_bytes():
            raise RuntimeError("Receiver specialization mismatch " + suffix)
    replay = ROOT / "examples/dispatch.replay"
    count = CASES["dispatch"]
    if run(BIN / "vetorim-player", "--replay", root / "shared.vplay", replay).strip() != f"Replay passed: {count} assertions":
        raise RuntimeError("Shared handler replay mismatch")
    check_node(node, root / "shared", replay_rows(replay.read_text(encoding="utf-8")), count)
    print("Shared receivers matched explicit handlers and passed", count, "checks in Player and JS")


def check_explicit_members(root, node):
    source = ROOT / "examples/starlock.json"
    original = source.with_suffix(".vts")
    script = original.read_text(encoding="utf-8")
    for old, new in [
        ("north.", "this.north."), (", goNorth);", ", this.goNorth);"),
        ("if (row >", "if (this.row >"), ("row--;", "this.row--;"),
        ("ship.moveBy", "this.ship.moveBy"), ("ship.hitTestObject(goal)", "this.ship.hitTestObject(this.goal)"),
        ("lock.visible", "this.lock.visible"), ("prize.collect", "this.prize.collect"),
    ]:
        assert old in script
        script = script.replace(old, new)
    qualified = root / "qualified.vts"
    qualified.write_text(script, encoding="utf-8")
    for label, controller in [("implicit", original), ("qualified", qualified)]:
        run(CLI, "build", source, "--script", controller, root / (label + ".vplay"))
        run(CLI, "web", source, "--script", controller, root / label)
    for suffix in [".vplay", "/index.html", "/player.js", "/style.css"]:
        assert (root / ("implicit" + suffix)).read_bytes() == (root / ("qualified" + suffix)).read_bytes()
    replay = source.with_suffix(".replay")
    assert run(BIN / "vetorim-player", "--replay", root / "qualified.vplay", replay).strip() == "Replay passed: 29 assertions"
    check_node(node, root / "qualified", replay_rows(replay.read_text(encoding="utf-8")), 29)
    print("Explicit controller members passed 29 checks in Player and JS with identical exports")


def check_starlock(root, node):
    # Derive paths from the board independently of the controller guards.
    board = [".....", "#.#..", "..#.#", ".#..."]
    moves = [("up", 0, -1, 738, 285), ("right", 1, 0, 825, 370),
             ("down", 0, 1, 738, 455), ("left", -1, 0, 651, 370)]
    paths = {(0, 3): []}
    queue = [(0, 3)]
    steps = []
    for x, y in queue:
        for key, dx, dy, button_x, button_y in moves:
            a, b = x + dx, y + dy
            if not (0 <= a < 5 and 0 <= b < 4 and board[b][a] == "."):
                a, b = x, y
            elif (a, b) not in paths:
                paths[a, b] = [*paths[x, y], f"press {key}"]
                queue.append((a, b))
            for event in (f"press {key}", f"click {button_x} {button_y}"):
                steps.extend(["restart", *paths[x, y], event, f"position ship {63+100*a} {104+100*b}",
                              f"counter column {a}", f"counter row {b}", "click 738 145",
                              "visible lock " + ("false" if (a, b) == (4, 0) else "true")])
    if len(paths) != 15:
        raise RuntimeError("Some open cells are unreachable")
    scene = ROOT / "examples/starlock.json"
    script = ROOT / "examples/starlock.vts"
    before = scene.read_bytes(), script.read_bytes()
    board_file = root / "board.json"
    original = root / "original.json"
    studio = BIN / "vetorim-studio"
    run(studio, "--edit", "examples/empty.json", "examples/starlock-board.recipe", board_file)
    run(studio, "--edit", board_file, "examples/starlock.recipe", original)
    if original.read_bytes() != before[0]:
        raise RuntimeError("Starlock regeneration changed the drawing")
    recipe = root / "paint.recipe"
    recipe.write_text("select-id ship\nfill 3154A9\n", encoding="utf-8")
    painted = root / "painted.json"
    run(studio, "--edit", original, recipe, painted)
    expected = json.loads(before[0])
    next(o for o in expected["objects"] if o["id"] == "ship")["color"] = "#3154A9"
    if json.loads(painted.read_bytes()) != expected:
        raise RuntimeError("Unexpected Starlock edit")
    for drawing in (original, painted):
        program = drawing.with_suffix(".vplay")
        page = root / (drawing.stem + "-site")
        run(CLI, "build", drawing, "--script", script, program)
        run(CLI, "web", program, page)
        replay = drawing.with_suffix(".replay")
        text = "\n".join(steps) if drawing == original else (ROOT / "examples/starlock.replay").read_text()
        replay.write_text(text, encoding="utf-8")
        count = 480 if drawing == original else 29
        if run(BIN / "vetorim-player", "--replay", program, replay).strip() != f"Replay passed: {count} assertions":
            raise RuntimeError(f"Starlock replay mismatch for {drawing}")
        check_node(node, page, replay_rows(text), count)
    if (scene.read_bytes(), script.read_bytes()) != before or original.read_bytes() != before[0]:
        raise RuntimeError("Starlock inputs changed")
    print("Starlock passed 480 grid checks and 29 edited checks in Player and JS")


def check_arrows(root):
    scene = ROOT / "examples/flight.json"
    script = ROOT / "examples/helm.vts"
    original = scene.read_bytes()
    drawing = json.loads(original)
    sun = next(o for o in drawing["objects"] if o["id"] == "sun")
    conflict = root / "conflict.json"
    sun["key"] = "down"
    conflict.write_text(json.dumps(drawing), encoding="utf-8")
    bad = root / "invalid-arrows"
    for command in ("build", "web"):
        run(CLI, command, conflict, "--script", script, bad, fail=True)
        if bad.exists():
            raise RuntimeError("Arrow conflict produced an export")
    native = root / "helm.vplay"
    run(CLI, "build", scene, "--script", script, native)
    report = json.loads(run(CLI, "inspect", native))
    arrows = {o["id"]: o["key"] for o in report["layers"] if o["key"]}
    if arrows != {"sun": "up", "basket": "left", "envelope": "right", "badge": "down"}:
        raise RuntimeError(f"Unexpected controller shortcuts: {arrows}")
    if scene.read_bytes() != original or run(BIN / "vetorim-player", "--replay", native, "examples/helm.replay").strip() != "Replay passed: 24 assertions":
        raise RuntimeError("Helm source or native replay mismatch")


def check_starter(root, node):
    studio = BIN / "vetorim-studio"
    scene = ROOT / "examples/flight.json"
    before = scene.read_bytes()
    invalid = root / "invalid.vproj"
    run(studio, "--starter", scene, "missing", invalid, fail=True)
    inline = ROOT / "examples/balloon.json"
    run(studio, "--starter", inline, json.loads(inline.read_bytes())["objects"][0]["id"], invalid, fail=True)
    if invalid.exists():
        raise RuntimeError("Invalid starter left files")
    for layer, steps in [
        ("sun", ["click 740 110", "counter clicks 1", "click 740 110", "counter clicks 2"]),
        ("envelope", ["click 185 173", "counter clicks 1", "advance 800", "position envelope 100 82",
                      "click 185 173", "advance 4100", "counter clicks 2", "position envelope 564 142"]),
    ]:
        project = root / f"{layer}.vproj"
        run(studio, "--starter", scene, layer, project)
        run(studio, "--starter", scene, layer, project, fail=True)
        native = root / f"{layer}.vplay"
        site = root / f"starter-{layer}"
        run(CLI, "build", project, native)
        run(CLI, "web", project, site)
        replay = root / f"{layer}.replay"
        steps = ["counter clicks 0", *steps, "restart", "counter clicks 0"]
        count = sum(line.startswith(("counter ", "position ")) for line in steps)
        replay.write_text("\n".join(steps), encoding="utf-8")
        if run(BIN / "vetorim-player", "--replay", native, replay).strip() != f"Replay passed: {count} assertions":
            raise RuntimeError(f"Bad starter replay for {layer}")
        check_node(node, site, replay_rows(replay.read_text()), count)
        print(layer, count, "starter assertions passed in Player and JS")
    for ids in [["sun"], ["sun", "missing"], ["basket", "basket"]]:
        run(studio, "--starter-group", scene, *ids, invalid, fail=True)
    bad = root / "reserved.json"
    drawing = json.loads(before)
    drawing["objects"][0]["id"] = "class"
    bad.write_text(json.dumps(drawing), encoding="utf-8")
    run(studio, "--starter-group", bad, "class", "basket", invalid, fail=True)
    run(studio, "--starter-group", scene, "sun", "basket", bad, fail=True)
    if invalid.exists() or json.loads(bad.read_bytes()) != drawing:
        raise RuntimeError("Rejected group wrote an output")
    group = root / "group.vproj"
    run(studio, "--starter-group", scene, "envelope", "basket", "sun", group)
    files = {p.name: p.read_bytes() for p in group.iterdir()}
    run(studio, "--starter-group", scene, "basket", "sun", group, fail=True)
    if files != {p.name: p.read_bytes() for p in group.iterdir()}:
        raise RuntimeError("Existing group changed")
    native, site = root / "group.vplay", root / "group-web"
    run(CLI, "build", group, native)
    run(CLI, "web", group, site)
    steps = """counter clicks 0
click 185 173
advance 800
position envelope 100 82
position badge 174 304
click 185 315
advance 800
position badge 174 304
counter clicks 2
click 740 110
counter clicks 3
click 185 173
advance 4100
position envelope 564 142
position badge 638 364
counter clicks 4
restart
counter clicks 0"""
    replay = root / "group.replay"
    replay.write_text(steps, encoding="utf-8")
    if run(BIN / "vetorim-player", "--replay", native, replay).strip() != "Replay passed: 10 assertions":
        raise RuntimeError("Bad group replay")
    check_node(node, site, replay_rows(steps), 10)
    print("Group starter passed 10 assertions in Player and JS")
    tracks = root / "tracks.vproj"
    run(studio, "--starter-group", scene, "envelope", "basket", tracks)
    track_binary, track_site = root / "tracks.vplay", root / "tracks-web"
    run(CLI, "build", tracks, track_binary)
    run(CLI, "web", tracks, track_site)
    track_steps = steps.replace("counter clicks 3", "counter clicks 2").replace("counter clicks 4", "counter clicks 3")
    track_replay = root / "tracks.replay"
    track_replay.write_text(track_steps, encoding="utf-8")
    if run(BIN / "vetorim-player", "--replay", track_binary, track_replay).strip() != "Replay passed: 10 assertions":
        raise RuntimeError("Bad all-track replay")
    check_node(node, track_site, replay_rows(track_steps), 10)
    print("All-track starter passed 10 assertions in Player and JS")
    if scene.read_bytes() != before:
        raise RuntimeError("Starter modified drawing")


def check_combined_export(root, node):
    for name in ("starlock", "controls"):
        scene = ROOT / f"examples/{name}.json"
        project = root / f"{name} source.vproj"
        run(BIN / "vetorim-studio", "--project", scene, scene.with_suffix(".vts"), project)
        before = {p.name: p.read_bytes() for p in project.iterdir()}
        output = root / f"{name} distribution"
        run(CLI, "export", project, output)
        binary, site = output / "project.vplay", output / "Web"
        reference = root / f"{name}-single.vplay"
        pages = root / f"{name}-single-web"
        run(CLI, "build", project, reference)
        run(CLI, "web", project, pages)
        expected = {"project.vplay": reference.read_bytes(),
                    **{f"Web/{p.name}": p.read_bytes() for p in pages.iterdir()}}
        if set(expected) != {"project.vplay", "Web/index.html", "Web/style.css", "Web/player.js"}:
            raise RuntimeError("Unexpected single-target export inventory")
        run(CLI, "export", project, output, fail=True)
        actual = {p.relative_to(output).as_posix(): p.read_bytes() for p in output.rglob("*") if p.is_file()}
        if actual != expected or before != {p.name: p.read_bytes() for p in project.iterdir()}:
            raise RuntimeError(f"Combined export mismatch for {name}")
        replay = scene.with_suffix(".replay")
        if run(BIN / "vetorim-player", "--replay", binary, replay).strip() != f"Replay passed: {CASES[name]} assertions":
            raise RuntimeError(f"Combined Player output mismatch for {name}")
        rows = page_replay(name, replay_rows(replay.read_text(encoding="utf-8")))
        check_node(node, site, rows, page_count(name), pixels=True)
        print(f"Combined {name} passed {CASES[name]} Player and {page_count(name)} Node assertions")


def check_project(root):
    original = root / "Harbor.vproj"
    original.mkdir()
    drawing = ROOT / "examples/tidepost.json"
    script = ROOT / "examples/tidepost.vts"
    (original / "scene.json").write_bytes(drawing.read_bytes())
    bad = root / "rejected"
    run(CLI, "web", original, bad, fail=True)
    member = original / "controller.vts"
    member.mkdir()
    run(CLI, "build", original, bad, fail=True)
    member.rmdir()
    member.write_bytes((ROOT / "examples/flight.vts").read_bytes())
    run(CLI, "web", original, bad, fail=True)
    member.write_bytes(script.read_bytes())
    for name in ("scene.json", "controller.vts"):
        alias = root / name
        try:
            alias.hardlink_to(original / name)
        except PermissionError:
            print("Hard-link creation denied. Physical link export tests not run.")
            break
        for action in ("build", "web", "export"):
            run(CLI, action, original, bad, fail=True)
            if bad.exists():
                raise RuntimeError(f"Export accepted hard-linked {name}")
        alias.unlink()
    project = root / "Moved harbor.VPROJ"
    original.rename(project)
    run(CLI, "build", project, "--script", script, bad, fail=True)
    if bad.exists():
        raise RuntimeError("Invalid project produced output")
    run(CLI, "check", project)
    native = root / "port.vplay"
    explicit = root / "explicit.vplay"
    run(CLI, "build", project, native)
    run(CLI, "build", drawing, "--script", script, explicit)
    if native.read_bytes() != explicit.read_bytes() or run(CLI, "inspect", project) != run(CLI, "inspect", explicit):
        raise RuntimeError("Moved project changed bytecode or inspection")
    site, reference = root / "port-site", root / "explicit-site"
    run(CLI, "web", project, site)
    run(CLI, "web", drawing, "--script", script, reference)
    for name in ("index.html", "style.css", "player.js"):
        if (site / name).read_bytes() != (reference / name).read_bytes():
            raise RuntimeError(f"Moved project changed {name}")
    if (project / "controller.vts").read_bytes() != script.read_bytes() or (project / "scene.json").read_bytes() != drawing.read_bytes():
        raise RuntimeError("Project inputs changed")


REPORT_LIMIT = 256 * 1024


def unique_fields(pairs):
    fields = {}
    for key, value in pairs:
        if key in fields:
            raise ValueError("duplicate JSON field")
        fields[key] = value
    return fields


def check_report(report):
    """Verify W4, W6 or W7 data consistency. A file cannot attest to browser execution."""
    suites = {"Vetorim web": W4_COUNTS, "Vetorim web W6": W6_COUNTS,
              "Vetorim web W7": {name: page_count(name) for name in CASES}}
    if (not isinstance(report, dict) or set(report) != {"suite", "expected", "passed", "ok", "results"}
            or not isinstance(report["suite"], str) or report["suite"] not in suites):
        raise ValueError("unexpected report format")
    counts = suites[report["suite"]]
    rows = report["results"]
    if not isinstance(rows, list) or len(rows) != len(counts):
        raise ValueError(f"expected {len(counts)} projects")
    failures = []
    passed = 0
    for (name, count), row in zip(counts.items(), rows):
        if (not isinstance(row, dict) or set(row) != {"name", "expected", "ok", "verdict"}
                or row["name"] != name or type(row["expected"]) is not int or row["expected"] != count):
            raise ValueError(f"expected {name} with {count} checks")
        verdict = row["verdict"]
        if not isinstance(verdict, str) or not verdict.strip():
            raise ValueError(f"missing verdict for {name}")
        success = verdict == f"pass-{count}"
        if row["ok"] is not success:
            raise ValueError(f"inconsistent verdict for {name}")
        if success:
            passed += count
        else:
            failures.append((name, verdict))
    total = sum(counts.values())
    if (type(report["expected"]) is not int or report["expected"] != total
            or type(report["passed"]) is not int or report["passed"] != passed
            or report["ok"] is not (not failures)):
        raise ValueError("inconsistent report totals")
    return failures


def read_report(path):
    try:
        if not path.is_file():
            raise ValueError("expected a regular report file")
        with path.open("rb") as stream:
            data = stream.read(REPORT_LIMIT + 1)
        if len(data) > REPORT_LIMIT:
            raise ValueError("report exceeds 256 KiB")
        report = json.loads(data.decode("utf-8-sig"), object_pairs_hook=unique_fields)
        failures = check_report(report)
    except (OSError, ValueError, RecursionError) as error:
        print("Invalid report:", ascii(str(error)))
        return 2
    print(f"Report contents: {report['passed']}/{report['expected']} assertions in passing projects, "
          f"{len(failures)} of {len(report['results'])} projects failed ({report['suite']}). Execution origin unverified.")
    for name, verdict in failures:
        print(name, json.dumps(verdict, ensure_ascii=True))
    return 1 if failures else 0


def write_report(root):
    rows = "".join(
        f'<tr data-case="{name}" data-count="{page_count(name)}"><th scope="row">'
        f'<a href="{name}/test.html">{name.title()}</a></th><td>{page_count(name)}</td>'
        '<td><output>Waiting</output></td></tr>' for name in CASES)
    total = sum(map(page_count, CASES))
    page = """<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Vetorim · Web verification</title>
<style>
*{box-sizing:border-box}body{background:#101622;color:#e4effc;font:16px/1.5 system-ui;margin:0}
main{width:min(94%,860px);margin:3rem auto}h1{font-size:clamp(1.6rem,5vw,2.5rem);margin:0}
strong,a{color:#79e6d8}p{color:#b5c6de}progress,table{width:100%;accent-color:#79e6d8}
table{border-collapse:collapse;text-align:left;margin-top:1.4rem;background:#182338}
td,th{padding:.55rem .7rem;border-bottom:1px solid #354760}td{font-variant-numeric:tabular-nums}
output{overflow-wrap:anywhere}tr[data-state="passed"] output{color:#79e6d8}
tr[data-state="failed"] output{color:#ffaca4}tr[data-state="running"] output{color:#ffdc80}
iframe{position:fixed;left:-1500px;top:0;width:1200px;height:900px;border:0}
</style><script defer src="report.js"></script></head>
<body><main><strong>VETORIM / QA / W7</strong><h1>Web verification</h1>
<p id="summary" role="status">Waiting for the local test runner</p>
<progress aria-label="Assertions in passing projects" value="0" max="TOTAL"></progress>
<p>Open any project to replay it separately. Reload this page to run the full suite again.</p>
<a hidden id="download" download="vetorim-web-report.json">Save JSON report</a>
<table><thead><tr><th>Project</th><th>Expected</th><th>Result</th></tr></thead>
<tbody>ROWS</tbody></table></main></body></html>"""
    (root / "report.js").write_bytes((ROOT / "tests/web_report.js").read_bytes())
    (root / "index.html").write_text(page.replace("TOTAL", str(total)).replace("ROWS", rows), encoding="utf-8")


def main(browser, output, node):
    probe = [["flag", "CHECK_PIXELS", "false"], ["flag", "cleared", "CHECK_PIXELS"]]
    for pixels in (False, True):
        if json.dumps(probe) not in harness(probe, pixels):
            raise RuntimeError("Replay tokens changed during harness generation")
    if output:
        output.mkdir()
    with (nullcontext(output) if output else tempfile.TemporaryDirectory(dir=ROOT / "target", prefix="web-")) as folder:
        root = Path(folder)
        bad = root / "invalid"
        run(CLI, "web", "examples/empty.json", "--script", "examples/flight.vts", bad, fail=True)
        assert not bad.exists()
        if node:
            counts = {name: page_count(name) for name in CASES}
            reports = json.loads(run(node, ROOT / "tests/web_report_test.cjs", json.dumps(counts)))
            if check_report(reports[0]) or len(check_report(reports[1])) != 3:
                raise RuntimeError("Unexpected dashboard simulation")
            print("Dashboard report and validation passed success and failure simulations")
            check_project(root)
            check_combined_export(root, node)
            check_starter(root, node)
            check_arrows(root)
            check_starlock(root, node)
            check_counter_updates(root, node)
            check_movement_limits(root, node)
            check_buttons(root, node)
            check_scoreboard(root, node)
            check_boolean_literals(root, node)
            check_field_updates(root, node)
            check_capacity(root, node)
            check_early_returns(root, node)
            check_dispatch(root, node)
            check_explicit_members(root, node)
            check_overlap(root, node)
            visibility = root / "visibility"
            run(CLI, "web", "tests/visibility.vplay", visibility)
            checks = replay_rows((ROOT / "tests/visibility.replay").read_text(encoding="utf-8"))
            check_node(node, visibility, checks, 12)
            # Exercise signed overflow in the exported runtime with the same
            # drawing and clicks used by the Studio boundary test.
            tickets = (ROOT / "examples/tickets.vts").read_text(encoding="utf-8")
            for index, (start, condition, expected) in enumerate([
                (2147483647, "tickets > 2147483647 || tickets !== 2147483647", 2147483647),
                (-2147483648, "tickets < -2147483648 || tickets <= -2147483648", 0),
                (-1, "tickets != -1 || tickets === -1 && tickets > -2", 0),
                (1, "tickets < 0 || tickets <= 0 && tickets !== 0", 1),
            ]):
                base = root / f"comparison-{index}"
                script = base.with_suffix(".vts")
                script.write_text(tickets.replace("int = 0", f"int = {start}")
                                  .replace("tickets >= 2 && !envelope.playing", condition), encoding="utf-8")
                args = ["examples/flight.json", "--script", script]
                native = base.with_suffix(".vplay")
                replay = base.with_suffix(".replay")
                lines = f"counter tickets {start}\nclick 185 173\ncounter tickets {expected}"
                replay.write_text(lines, encoding="utf-8")
                run(CLI, "build", *args, native)
                if run(BIN / "vetorim-player", "--replay", native, replay).strip() != "Replay passed: 2 assertions":
                    raise RuntimeError(condition)
                run(CLI, "web", *args, base)
                check_node(node, base, replay_rows(lines), 2)
            print("8 comparison assertions passed in Player and JS")
            for label, initial, op, end in [("high", 2147483647, "++", -2147483648),
                                            ("low", -2147483648, "--", 2147483647)]:
                source = root / (label + ".vts")
                source.write_text(tickets.replace("int = 0", f"int = {initial}")
                                  .replace("tickets++;", f"tickets{op};")
                                  .replace("tickets >= 2", f"tickets == {end}"), encoding="utf-8")
                page = root / label
                run(CLI, "web", "examples/flight.json", "--script", source, page)
                rows = [line.split() for line in ("click 185 173", "click 740 110", "click 185 173",
                                                   "advance 4100", "position envelope 564 142")]
                rows.insert(0, ["counter", "tickets", str(initial)])
                rows.insert(3, ["counter", "tickets", str(end)])
                rows.append(["counter", "tickets", "0"])
                check_node(node, page, rows, 4)
        for name, count in CASES.items():
            dst = root / name
            source = Path("examples") / (name + ".json")
            if name in ("rush", "pace", "tempo", "rewind"):
                source = root / (name + ".json")
                base = "orbit" if name == "tempo" else "empty"
                run(BIN / "vetorim-studio", "--edit", f"examples/{base}.json", f"examples/{name}.recipe", source)
            if name == "orbit":
                source = Path("examples/orbit.vplay")
            if name in ("mooring", "clearance", "safety", "docking", "pilot", "helm", "boarding", "dispatch", "airmail", "tickets", "eclipse", "lantern", "hold", "capacity", "bonus"):
                source = Path("examples/flight.json")
            args = ["--script", f"examples/{name}.vts"] if name in ("flight", "mooring", "clearance", "safety", "docking", "pilot", "helm", "boarding", "dispatch", "airmail", "tickets", "eclipse", "lantern", "hold", "capacity", "sunvault", "tidepost", "starlock", "bonus", "scoreboard", "controls") else []
            run(CLI, "web", source, *args, dst)
            files = {p.name: p.read_bytes() for p in dst.iterdir()}
            assert set(files) == {"index.html", "style.css", "player.js"}
            run(CLI, "web", source, *args, dst, fail=True)
            assert files == {p.name: p.read_bytes() for p in dst.iterdir()}
            rows = replay_rows((ROOT / f"examples/{name}.replay").read_text(encoding="utf-8"))
            page_rows = page_replay(name, rows)
            test = harness(page_rows, True)
            if output:
                # Offline file origins can be opaque. Only send the public test result.
                test += f"""
if (window.parent !== window && window.name === "vetorim-test-{name}") {{
    window.parent.postMessage({{kind:"vetorim-result", name:"{name}", verdict:document.body.dataset.verdict}}, "*");
}}
"""
            check = write_test_page(dst, files["index.html"].decode(), test)
            if node:
                failures = {
                    "eclipse": ["visible missing false", "visible badge True", "visible badge true extra"],
                    "tickets": ["counter tickets 00", "counter tickets +0", "counter tickets 1",
                                "counter tickets 2147483648", "counter tickets 0 extra",
                                "flag tickets false", "counter Tickets 0", "counter tickets"],
                    "clearance": ["flag cleared False", "flag cleared 0", "flag cleared true",
                                  "flag absent false", "flag cleared CHECK_PIXELS", "counter cleared 0", "flag cleared false x"],
                }
                for bad in failures.get(name, []):
                    sample = replay_rows("# heading\n\nadvance 0 # initial\n" + bad)
                    check_node(node, dst, sample, 0, reject_line=4)
                check_node(node, dst, rows, count)
                print(name, count, "logic assertions passed")
                if name == "tickets":
                    check_node(node, dst, replay_rows("status Playing"), 1)
                if name == "airmail":
                    check_node(node, dst, replay_rows("""status Playing · lives: 3 · points: 0
click 740 110
status Playing · lives: 3 · points: 25
click 185 173
status Playing · lives: 2 · points: 15
space
click 740 110
status Paused · lives: 2 · points: 15
restart
status Playing · lives: 3 · points: 0"""), 5)
                    binary = root / "airmail.vplay"
                    run(CLI, "build", source, *args, binary)
                    result = run(BIN / "vetorim-player", "--replay", binary, ROOT / "examples/airmail.replay")
                    if result.strip() != f"Replay passed: {count} assertions":
                        raise RuntimeError("Airmail replay mismatch")
                if name in GRAPHICS:
                    check_node(node, dst, page_rows, page_count(name), pixels=True)
                    print(name, GRAPHICS[name][0], "simulated color samples passed")
                if name == "starlock":
                    for bad in ["-1 0 123456", "900 0 123456", "0 540 123456", "0 1.0 123456",
                                "0 0 FFF", "0 0 GGGGGG", "0 0 123456 extra"]:
                        check_node(node, dst, replay_rows("restart\npixel " + bad), 0, reject_line=2,
                                   pixels=True, reason="invalid pixel assertion")
                    sample = replay_rows("restart\npixel 105 405 1C3B60")
                    check_node(node, dst, sample, 0, reject_line=2, pixels=True,
                               override="ctx.getImageData = () => ({data:[28,59,96,0]});\n",
                               reason="expected 1C3B60FF, got 1C3B6000")
                    check_node(node, dst, replay_rows("pixel 105 405 000000"), 0, reject_line=1,
                               pixels=True, reason="expected 000000FF, got 1C3B60FF")
                continue
            if output:
                continue
            dom = run(browser, "--headless", "--no-first-run", "--no-default-browser-check",
                      "--window-size=1250,950", f"--user-data-dir={root / 'profile'}",
                      "--dump-dom", check.as_uri())
            if f'data-verdict="pass-{page_count(name)}"' not in dom:
                raise RuntimeError(name + ": " + dom[:850])
            print(name, page_count(name), "browser assertions passed", flush=True)


        if output:
            write_report(root)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--browser", type=Path)
    mode.add_argument("--pages", type=Path)
    mode.add_argument("--node", type=Path)
    mode.add_argument("--report", type=Path, help="Validate a saved offline dashboard report")
    args = parser.parse_args()
    if args.report is not None:
        raise SystemExit(read_report(args.report))
    main(args.browser, args.pages, args.node)
