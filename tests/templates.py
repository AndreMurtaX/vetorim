"""Exercise built-in templates outside the workspace with native and JS playback."""
import argparse
import hashlib
import json
import os
import re
from datetime import datetime, timezone
from pathlib import Path
import shutil
import subprocess
import tempfile
import wave

from clean import ROOT, execute
import web


EXPECTED = [("Components", 4), ("Orbit", 4), ("starlock", 40), ("starlock edited", 1),
            ("tidepost", 42), ("tidepost edited", 1)]


def validate_version(version):
    if not isinstance(version, str) or not re.fullmatch(r"[1-9][0-9]{0,3}\.[0-9]{1,5}\.[1-9][0-9]{0,5}\.[0-9]{1,6}", version):
        raise ValueError("Expected a full Chromium product version")
    return version


def browser_version(browser):
    if os.name == "nt":
        version = subprocess.check_output(
            ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
             "(Get-Item -LiteralPath $env:VETORIM_BROWSER_FILE).VersionInfo.ProductVersion"],
            env=dict(os.environ, VETORIM_BROWSER_FILE=str(browser.resolve(strict=True))),
            text=True, timeout=10).strip()
    else:
        output = subprocess.check_output([browser, "--version"], text=True, timeout=10)
        version = next((word for word in output.split() if word.count(".") == 3), "")
    return validate_version(version)


def validate_results(results, version, executable=None):
    if executable == "Safari":
        if not isinstance(version, str) or not re.fullmatch(r"[1-9][0-9]{0,2}(?:\.[0-9]{1,4}){1,3}", version):
            raise ValueError("Expected a Safari product version")
        release = re.escape(".".join(version.split(".")[:2]))
        pattern = (r"\AMozilla/5\.0 \(Macintosh; Intel Mac OS X [0-9]+(?:[_.][0-9]+){1,3}\) "
                   r"AppleWebKit/[0-9]+(?:\.[0-9]+)+ \(KHTML, like Gecko\) Version/"
                   + release + r"(?:\.[0-9]+){0,2} Safari/[0-9]+(?:\.[0-9]+)+\Z")
    else:
        major = validate_version(version).split(".")[0]
        pattern = r"\b(?:HeadlessChrome|Chrome|Chromium)/" + major + r"\."
    if [(item["case"], item["passed"]) for item in results] != EXPECTED:
        raise RuntimeError("Incomplete VS67 browser suite")
    if len({item["agent"] for item in results}) != 1:
        raise RuntimeError("Inconsistent browser identity")
    if not all(type(item["passed"]) is int and isinstance(item["agent"], str)
               and re.search(pattern, item["agent"])
               for item in results):
        raise RuntimeError("Invalid browser record")


def compare_report(path, current):
    with path.open("rb") as stream:
        data = stream.read(65537)
    if len(data) > 65536:
        raise ValueError("Browser report exceeds 64 KiB")
    report = json.loads(data.decode("utf-8"), object_pairs_hook=web.unique_fields)
    if (report["suite"] != "Vetorim VS67" or type(report["passed"]) is not int
            or report["passed"] != sum(n for _, n in EXPECTED)
            or not isinstance(report["executable"], str) or not report["executable"].strip()
            or datetime.fromisoformat(report["utc"]).tzinfo != timezone.utc):
        raise ValueError("Invalid VS67 summary")
    validate_results(report["results"], report.get("version"), report["executable"])
    if [(item["case"], item["passed"]) for item in current] != EXPECTED:
        raise RuntimeError("Incomplete local comparison")
    for item, fresh in zip(report["results"], current):
        if item["sha256"] != fresh["sha256"]:
            raise RuntimeError("Different export or test for " + fresh["case"])
    return report["utc"], report["executable"], report["version"], report["results"][0]["agent"]


def compare_reports(paths, current):
    if not paths:
        raise ValueError("Specify at least one VS67 report")
    summaries = []
    for path in paths:
        try:
            summaries.append((path, compare_report(path, current)))
        except (OSError, ValueError, RuntimeError, KeyError, TypeError, IndexError) as error:
            raise RuntimeError(f"Cannot verify {path}: {error}") from error
    for path, identity in summaries:
        print(path, *identity)
    print("All supplied reports match six fresh exports and 92 expected assertions each. "
          "No browser was rerun.")


def write_report(folder, browser, results, version):
    validate_results(results, version, browser.name)
    report = dict(suite="Vetorim VS67", utc=datetime.now(timezone.utc).isoformat(),
                  executable=browser.name, version=version, passed=sum(count for _, count in EXPECTED), results=results)
    with tempfile.NamedTemporaryFile(mode="w", dir=folder, prefix="VS67-", suffix=".json",
                                     encoding="utf-8", delete=False) as out:
        json.dump(report, out, indent=2)
    print("Browser evidence:", out.name)
    return Path(out.name)


# The VS67 page can run on a VM without a usable accelerated Canvas surface.
# Probe a separate surface before the deferred player acquires its own context.
CANVAS_PROBE = """<script>
(() => {
    const probe = document.createElement("canvas");
    const stage = document.querySelector("canvas");
    probe.width = stage.width;
    probe.height = stage.height;
    try {
        const c = probe.getContext("2d");
        c.fillRect(0, 0, 1, 1);
        c.getImageData(0, 0, 1, 1);
        stage.dataset.readback = "default";
    } catch (error) {
        stage.dataset.readback = error.name + ": " + error.message;
        if (error.name === "InvalidStateError")
            stage.getContext("2d", {willReadFrequently: true});
    }
})();
</script>"""


def check_browser(browser, results, site, rows, count, label):
    if not browser and results is None:
        return
    markup = (site / "index.html").read_text(encoding="utf-8")
    script = web.harness(rows, True) + "\ndocument.body.dataset.agent = navigator.userAgent;\n"
    page = web.write_test_page(site, markup.replace("</body>", CANVAS_PROBE + "</body>"), script)
    hashes = {}
    for file in ("index.html", "style.css", "player.js", "check.js"):
        data = (site / file).read_bytes()
        if b"\r\n" in data:
            raise RuntimeError(f"Unexpected CRLF in exported {file}")
        hashes[file] = hashlib.sha256(data).hexdigest()
    if not browser:
        results.append(dict(case=label, passed=count, sha256=hashes))
        return
    if callable(browser):
        verdicts = [browser(page)]
    else:
        command = browser if isinstance(browser, tuple) else (browser,)
        # Each Windows Chrome export starts with a fresh profile on hosted runners.
        timeout = 60 if os.name == "nt" and Path(command[0]).name.lower() == "chrome.exe" else 15
        dom = web.run(*command, "--headless", "--no-first-run", "--no-default-browser-check",
                      "--window-size=1250,950", f"--user-data-dir={site.parent / 'profile'}",
                      "--dump-dom", page.as_uri(), timeout=timeout)
        verdicts = re.findall(r'<body data-verdict="([^"]*)" data-agent="([^"]+)">', dom)
    if len(verdicts) != 1 or verdicts[0][0] != f"pass-{count}":
        raise RuntimeError(f"{label}: unexpected browser verdict {verdicts!r}")
    results.append(dict(case=label, passed=count, agent=verdicts[0][1], sha256=hashes))
    print(f"{label}: {count} real browser assertions passed", flush=True)


def player_replays(source, hosted_mac):
    # Hosted Mac checks exercise all Canvas pixels without requiring a Metal adapter.
    yield source.with_suffix(".replay")
    if not hosted_mac:
        yield source.with_name(source.name + "-pixels.replay")


def check_long_deadline(work, cli, player, node):
    controller = work / "long-deadline.vts"
    script = (ROOT / "examples/daybreak.vts").read_text(encoding="utf-8")
    script = script.replace("public var sun:Sprite;", "public var sun:Sprite; public var peak1:Sprite;")
    script = script.replace("sun.addEventListener", "peak1.addEventListener(MouseEvent.CLICK, take); sun.addEventListener")
    script = script.replace("private function rise",
                            "private function take(event:MouseEvent):void { peak1.collect(); } private function rise")
    controller.write_text(script.replace("DAWN:int = 50;", "DAWN:int = 300;").replace("dip, 300", "dip, 290"),
                          encoding="utf-8")
    scene = json.loads((ROOT / "examples/flight.json").read_bytes())
    drawing = controller.with_suffix(".json")
    replay = controller.with_suffix(".replay")
    for limit in (5999, 6000, 6001):
        scene["time_limit_ms"] = limit
        drawing.write_text(json.dumps(scene), encoding="utf-8")
        execute(work, cli, "check", drawing, "--script", controller)
        program = work / f"deadline-{limit}.vplay"
        execute(work, cli, "build", drawing, "--script", controller, program)
        site = work / f"deadline-{limit}"
        execute(work, cli, "web", program, site)
        pair = limit > 6000
        steps = []
        for advance, ticks in [(f"advance {limit}", 5), ("advance 10000", 5),
                               ("advance 5000\nadvance 5000", 6 if pair else 5)]:
            frozen = ["remaining 0", "timeout true", "score 0 1", f"counter ticks {ticks}",
                      f"counter changes {2 if pair else 1}", f"counter seen {2 if pair else 0}",
                      f"position sun {575 if pair else 675} 135"]
            steps.extend([advance, *frozen, "advance 1000", *frozen, "restart", f"remaining {limit}",
                          "timeout false", "counter ticks 0", "counter changes 0", "counter seen 0",
                          "position sun 675 45"])
        replay.write_text("\n".join(steps) + "\n", encoding="utf-8")
        result = execute(work, player, "--replay", program, replay)
        assert result.strip() == "Replay passed: 60 assertions", result
        web.check_node(node, site, web.replay_rows(replay.read_text()), 60)
        print("Deadline", limit, "passed 60 assertions each in native Player and Node")

        if limit in (6000, 6001):
            steps = []
            changes = 2 if pair else 1
            for delta in (limit - 1, limit, 10000):
                win = delta < limit
                frozen = [f"score {int(win)} 1", f"remaining {int(win)}",
                          "won true" if win else "won false", "timeout false" if win else "timeout true",
                          "counter ticks 5", f"counter changes {changes}", f"counter seen {2 if pair else 0}",
                          f"position sun {575 if pair else 675} 135"]
                steps.extend([f"advance {delta}", "click 290 350", *frozen, "advance 1000", "click 290 350",
                              *frozen, "restart", "score 0 1", f"remaining {limit}", "won false",
                              "timeout false", "counter ticks 0"])
            replay.write_text("\n".join(steps) + "\n", encoding="utf-8")
            result = execute(work, player, "--replay", program, replay)
            assert result.strip() == "Replay passed: 63 assertions", result
            web.check_node(node, site, web.replay_rows(replay.read_text()), 63)
            print("Collection", limit, "passed 63 assertions each in native Player and Node")

    check_combined_collection(work, cli, player, node, scene, controller.read_text(encoding="utf-8"))


def check_combined_collection(work, cli, player, node, scene, script):
    controller = work / "combined.vts"
    drawing = controller.with_suffix(".json")
    program = controller.with_suffix(".vplay")
    replay = controller.with_suffix(".replay")
    site = work / "combined-web"
    script = script.replace("public var peak1:", "public var peak3:Sprite; public var peak1:")
    script = script.replace("sun.addEventListener", "peak1.bindKey(Keyboard.LEFT); "
                            "peak3.addEventListener(MouseEvent.CLICK, other); sun.addEventListener")
    script = script.replace("private function rise",
                            "private function other(event:MouseEvent):void { peak3.collect(); } private function rise")
    controller.write_text(script, encoding="utf-8")
    drawing.write_text(json.dumps({**scene, "time_limit_ms": 6000}), encoding="utf-8")
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, cli, "build", drawing, "--script", controller, program)
    execute(work, cli, "web", program, site)
    steps = []
    cues = ["counter ticks 5", "counter changes 1", "counter seen 0"]
    partial = ["score 1 2", "remaining 1", "won false", "timeout false"]
    win = ["score 2 2", "remaining 1", "won true", "timeout false"]
    expired = ["score 0 2", "remaining 0", "won false", "timeout true"]
    missed = ["score 1 2", "remaining 0", "won false", "timeout true"]
    for single in ("press left", "click 290 350"):
        steps.extend(["advance 5999", single, *partial, "position peak3 485 309", "restart"])
    for delta, x, initial, later in [(5999, 290, partial, missed), (5999, 700, win, win),
                                     (6000, 290, expired, expired), (6000, 700, expired, expired)]:
        click = f"click {x} 350"
        for batch in [("press left", click), (click, "press left")]:
            steps.extend([f"advance {delta}", *batch, *initial, *cues,
                          "advance 1", "press left", "click 700 350", *later, *cues,
                          "restart", "score 0 2", "remaining 6000", "position peak1 75 309", "position peak3 485 309"])
    replay.write_text("\n".join(steps) + "\n", encoding="utf-8")
    result = execute(work, player, "--replay", program, replay)
    assert result.strip() == "Replay passed: 154 assertions", result
    web.check_node(node, site, web.replay_rows(replay.read_text()), 154)
    print("Combined collection passed 154 assertions each in native Player and Node")
    # Pause is a UI control outside the replay grammar.
    web.check_node(node, site, [], 0, override="""
{
    let now = 0;
    Object.defineProperty(performance, "now", {configurable:true, value:() => now});
    const key = () => window.dispatchEvent(new KeyboardEvent("keydown", {key:"ArrowLeft"}));
    const click = x => canvas.dispatchEvent(new MouseEvent("click", {clientX:x, clientY:350}));
    for (const x of [290,700]) for (const keyFirst of [true,false]) {
        const batch = () => { if (keyFirst) key(); click(x); if (!keyFirst) key(); };
        const check = (stage, frozen, time, score) => {
            if (paused !== frozen || elapsed !== time || goal !== 2 || collected.size !== score ||
                won() !== (score === 2) || timeout() !== (time === 6000) ||
                counters.get("ticks") !== (time <= 1 ? 0 : 5) ||
                counters.get("changes") !== (time <= 1 ? 0 : 1) || counters.get("seen") !== 0)
                throw Error("Combined input " + stage + " x=" + x + " keyFirst=" + keyFirst);
        };
        restart();
        now += 5999;
        pauseButton.click();
        batch();
        check("pause", true, 5999, 0);
        now += 8000;
        batch();
        check("hold", true, 5999, 0);
        now += 9000;
        pauseButton.click();
        check("resume", false, 5999, 0);
        batch();
        const score = x === 700 ? 2 : 1;
        check("collect", false, 5999, score);
        now += 1;
        key();
        click(700);
        check("deadline", false, score === 2 ? 5999 : 6000, score);

        const first = keyFirst ? key : () => click(x);
        const second = keyFirst ? () => click(x) : key;
        const firstPeak1 = keyFirst || x === 290;
        for (const [delta, retry] of [[5999,0],[5999,1],[6000,0]]) {
            const live = delta === 5999;
            const win = live && retry === 0 && x === 700;
            const verify = (stage, frozen, time, victory = false) => {
                check(stage, frozen, time, Number(live) + Number(victory));
                if (collected.has("peak1") !== (victory || live && firstPeak1) ||
                    collected.has("peak3") !== (victory || live && !firstPeak1))
                    throw Error("Wrong target at " + stage + " delta=" + delta + " retry=" + retry);
            };
            restart();
            now += delta;
            first();
            pauseButton.click();
            second();
            verify("interleaved pause", live, delta);
            now += 8000;
            second();
            verify("held", live, delta);
            now += 9000;
            pauseButton.click();
            verify("bare resume", false, delta);
            now += retry;
            second();
            verify("retry", false, delta + retry, win);
            now += 1;
            key();
            click(700);
            verify("terminal", false, win ? 5999 : 6000, win);
        }

        const reset = () => window.dispatchEvent(new KeyboardEvent("keydown", {key:"r"}));
        const secondPeak1 = !keyFirst || x === 290;
        const other = secondPeak1 ? () => click(700) : key;
        for (const delta of [5999,6000]) for (const finish of [5999,6000]) {
            const targets = (stage, peak1, peak3) => {
                if (collected.has("peak1") !== peak1 || collected.has("peak3") !== peak3)
                    throw Error("Wrong target at " + stage + " delta=" + delta + " finish=" + finish);
            };
            restart();
            now += delta;
            first();
            const live = delta === 5999;
            check("old round", false, delta, Number(live));
            targets("old round", live && firstPeak1, live && !firstPeak1);
            reset();
            check("restart", false, 0, 0);
            second();
            for (const ms of [0,1]) {
                if (ms === 1) {
                    now++;
                    second();
                }
                check("new round", false, ms, 1);
                targets("new round", secondPeak1, !secondPeak1);
            }
            now += finish - 1;
            const win = finish === 5999;
            for (const extra of [0,1]) {
                now += extra;
                other();
                check("new deadline", false, finish, 1 + Number(win));
                targets("new deadline", win || secondPeak1, win || !secondPeak1);
            }
        }

        // Use distinct targets so a leaked paused hit cannot hide behind a fresh hit.
        if (x === 700) for (const partial of [false,true]) for (const fresh of [false,true]) {
            const expectOther = (stage, frozen, time, hit) => {
                check(stage, frozen, time, Number(hit));
                if (collected.has("peak1") !== (hit && firstPeak1) ||
                    collected.has("peak3") !== (hit && !firstPeak1))
                    throw Error("Wrong target at " + stage + " partial=" + partial + " fresh=" + fresh);
            };
            restart();
            now += 5999;
            if (partial) first();
            pauseButton.click();
            now += 8000;
            second();
            expectOther("paused input", true, 5999, partial);
            now += 9000;
            second();
            reset();
            check("paused restart", false, 0, 0);
            if (fresh) first();
            expectOther("after restart", false, 0, fresh);
            now++;
            sync();
            expectOther("idle tick", false, 1, fresh);
            second();
            check("explicit retry", false, 1, 1 + Number(fresh));
            if (!collected.has(secondPeak1 ? "peak1" : "peak3")) throw Error("Retry missed");
            first();
            check("fresh win", false, 1, 2);
        }

        if (x === 700 && !keyFirst) for (const partial of [false,true]) for (const [retry, pointer] of [
            [null,false], [0,false], [1,false], [0,true], [1,true]
        ]) {
            const collect = pointer ? () => click(290) : key;
            restart();
            if (partial) click(700);
            now += 5999;
            pauseButton.click();
            const events = [];
            const record = event => events.push(event.type);
            window.addEventListener("blur", record, {once:true});
            window.addEventListener("focus", record, {once:true});
            for (const [delay, event] of [[1000,"blur"],[8000,null],[1000,"focus"],[1000,"collect"]]) {
                now += delay;
                if (event === "collect") collect();
                else if (event) window.dispatchEvent(new Event(event));
                sync();
                check(event || "away", true, 5999, Number(partial));
                if (collected.has("peak3") !== partial) throw Error("Focus changed target");
            }
            if (events.join(",") !== "blur,focus") throw Error("Missing focus transition");
            now += 9000;
            if (retry !== null) {
                pauseButton.click();
                check("bare resume after focus", false, 5999, Number(partial));
                if (collected.has("peak3") !== partial) throw Error("Resume changed target");
                const hit = retry === 0;
                const win = partial && hit;
                const score = Number(partial) + Number(hit);
                now += retry;
                collect();
                check("retry after focus", false, 5999 + retry, score);
                if (collected.has("peak1") !== hit || collected.has("peak3") !== partial)
                    throw Error("Wrong target on focus retry");
                now++;
                collect();
                check("repeated input after focus", false, win ? 5999 : 6000, score);
                now++;
                click(700);
                check("terminal click after focus", false, win ? 5999 : 6000, score);
                continue;
            }
            reset();
            check("restart after focus", false, 0, 0);
            now++;
            sync();
            check("idle after focus", false, 1, 0);
            key();
            check("new key after focus", false, 1, 1);
            if (!collected.has("peak1")) throw Error("Wrong target after focus");
            click(700);
            check("win after focus", false, 1, 2);
        }

        // A browser may suppress click when focus changes during the gesture.
        if (x === 700 && !keyFirst) for (const partial of [false,true]) for (const away of [0,1])
        for (const releaseAway of [false,true]) for (const deliver of [false,true]) {
            restart();
            if (partial) click(700);
            now += 5999;
            sync();
            const sequence = [];
            const record = e => sequence.push(e.type);
            for (const type of ["mousedown","mouseup"]) canvas.addEventListener(type, record, {once:true});
            for (const type of ["blur","focus"]) window.addEventListener(type, record, {once:true});
            const button = type => canvas.dispatchEvent(new MouseEvent(type, {
                button:0, buttons:type === "mousedown" ? 1 : 0, clientX:290, clientY:350
            }));
            button("mousedown");
            check("press before blur", false, 5999, Number(partial));
            window.dispatchEvent(new Event("blur"));
            now += away;
            sync();
            if (releaseAway) button("mouseup");
            window.dispatchEvent(new Event("focus"));
            if (!releaseAway) button("mouseup");
            const order = releaseAway ? "mousedown,blur,mouseup,focus" : "mousedown,blur,focus,mouseup";
            if (sequence.join(",") !== order) throw Error("Unexpected focus sequence");
            check("release without click", false, 5999 + away, Number(partial));
            if (deliver) click(290);
            const hit = deliver && !away;
            const score = Number(partial) + Number(hit);
            check("interrupted click", false, 5999 + away, score);
            if (collected.has("peak1") !== hit || collected.has("peak3") !== partial)
                throw Error("Unexpected interrupted collection");
            now++;
            click(700);
            check("late retry", false, score === 2 ? 5999 : 6000, score);
        }

        if (x === 700 && !keyFirst) for (const retry of [0,1]) {
            restart();
            now += 5999;
            sync();
            const send = (type, x) => canvas.dispatchEvent(new MouseEvent(type, {
                button:0, pointerId:7, clientX:x, clientY:350, buttons:type === "pointerdown" ? 1 : 0
            }));
            send("pointerdown", 290);
            send("lostpointercapture", 290);
            check("lost capture without click", false, 5999, 0);
            now += retry;
            send("pointerdown", 700);
            send("pointerup", 700);
            click(700);
            const hit = retry === 0;
            check("fresh click after capture loss", false, 5999 + retry, Number(hit));
            if (collected.has("peak1") || collected.has("peak3") !== hit)
                throw Error("Capture loss changed the next target");
            now++;
            click(290);
            check("late click after capture loss", false, 6000, Number(hit));
        }
    }
}
""")
    print("2 capture loss cases passed in Node")
    print("16 interrupted mouse cases passed in Node")
    print("2 focus restart, 4 keyboard resume and 4 mouse resume cases passed in Node")
    print("8 paused restart cases passed in Node")
    print("Paused collection, 12 interleaved pause cases and 16 interleaved restart cases passed in Node")


def check(work, browser=None, compare=False, binary_dir=ROOT / "target/debug", *, hosted_mac=False):
    results = [] if browser or compare else None
    suffix = ".exe" if os.name == "nt" else ""
    studio, cli, player = [
        Path(shutil.copy2(binary_dir / ("vetorim-" + name + suffix), work))
        for name in ("studio", "cli", "player")
    ]
    node = shutil.which("node")
    if not node:
        raise RuntimeError("Node is required for the web replay checks")
    for name, checks in (("capsule", 7), ("drop", 8)):
        drawing = work / f"{name}.json"
        artwork = ROOT / f"examples/{name}.svg"
        controller = artwork.with_suffix(".vts")
        execute(work, studio, "--import-svg", ROOT / "examples/empty.json", artwork, drawing)
        execute(work, cli, "check", drawing, "--script", controller)
        project = work / f"{name}.vproj"
        release = work / f"{name}-release"
        execute(work, studio, "--project", drawing, controller, project)
        execute(work, cli, "export", project, release)
        replay = artwork.with_suffix(".replay")
        assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == f"Replay passed: {checks} assertions"
        web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), checks)
        samples = artwork.with_name(f"{name}-pixels.replay")
        web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 9, pixels=True)
        print(f"{name} SVG passed {checks} behavior and 9 simulated pixel checks")
    drawing = ROOT / "examples/harbor.json"
    controller = drawing.with_suffix(".vts")
    project = work / "harbor.vproj"
    release = work / "harbor-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 9 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 9)
    samples = drawing.with_name("harbor-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 9, pixels=True)
    print("Harbor paths preserved, 9 input assertions and 9 simulated pixel samples passed")
    drawing = ROOT / "examples/glass.json"
    controller = drawing.with_suffix(".vts")
    project = work / "glass.vproj"
    release = work / "glass-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["opacity"] for o in compiled] == [60, 50]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 9 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 9)
    samples = drawing.with_name("glass-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 9, pixels=True)
    print("Glass opacity preserved, 9 input assertions and 9 simulated pixel samples passed")
    drawing = ROOT / "examples/vane.json"
    controller = drawing.with_suffix(".vts")
    blocked = work / "blocked.recipe"
    blocked.write_text("drag 420 300 440 300\nopacity 50\n")
    partial = work / "partial.json"
    result = subprocess.run([studio, "--edit", drawing, blocked, partial], cwd=work,
                            capture_output=True, text=True, timeout=10)
    assert result.returncode != 0 and "Recipe line 1" in result.stderr + result.stdout
    assert not partial.exists()
    project = work / "vane.vproj"
    release = work / "vane-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["id"] for o in compiled if o["shape"]=="group"] == ["hub"]
    for field in ("angle", "scale_x_percent", "scale_y_percent"):
        assert compiled[1][field] == original[1][field]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 13 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 13)
    samples = drawing.with_name("vane-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 6, pixels=True)
    print("Vane transforms preserved, 13 input assertions and 6 simulated pixel samples passed")
    drawing = ROOT / "examples/marquee.json"
    controller = drawing.with_suffix(".vts")
    project = work / "marquee.vproj"
    release = work / "marquee-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["id"] for o in compiled if o["shape"]=="group"] == ["sign"]
    assert compiled[2]["shape"] == {"text":"GO!"}
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 11 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 11)
    samples = drawing.with_name("marquee-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 9, pixels=True)
    edits = work / "marquee.recipe"
    edits.write_text('select-id caption\nedit-text "GO."\n')
    revised = work / "revised.json"
    execute(work, studio, "--edit", drawing, edits, revised)
    changed = work / "changed-marquee.vproj"
    edited = work / "edited-marquee"
    execute(work, studio, "--project", revised, controller, changed)
    execute(work, cli, "export", changed, edited)
    original[2]["shape"] = {"text":"GO."}
    assert json.loads(revised.read_bytes())["objects"] == original
    assert json.loads((edited / "project.vplay").read_bytes())["objects"][2]["shape"] == {"text":"GO."}
    assert execute(work, player, "--replay", edited / "project.vplay", replay).strip() == "Replay passed: 11 assertions"
    web.check_node(Path(node), edited / "Web", web.replay_rows(replay.read_text()), 11)
    updated_pixels = samples.read_text().replace("570 210 B4784C", "570 210 14283C")
    web.check_node(Path(node), edited / "Web", web.replay_rows(updated_pixels), 9, pixels=True)
    print("Marquee lettering preserved, 11 input assertions and 9 simulated pixel samples passed")
    drawing = ROOT / "examples/pulse.json"
    controller = drawing.with_suffix(".vts")
    project = work / "pulse.vproj"
    release = work / "pulse-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["id"] for o in compiled if o["shape"]=="group"] == ["beacon"]
    for i in (0,2):
        assert compiled[i]["motion"]["opacity_keys"] == original[i]["motion"]["opacity_keys"]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 11 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 11)
    samples = drawing.with_name("pulse-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 16, pixels=True)
    curve = work / "pulse.recipe"
    curve.write_text("select-id signal\nopacity-key 500 60\n")
    adjusted = work / "adjusted.json"
    execute(work, studio, "--edit", drawing, curve, adjusted)
    adjusted_project = work / "adjusted.vproj"
    adjusted_release = work / "adjusted-release"
    execute(work, studio, "--project", adjusted, controller, adjusted_project)
    execute(work, cli, "export", adjusted_project, adjusted_release)
    assert execute(work, player, "--replay", adjusted_release / "project.vplay", replay).strip() == "Replay passed: 11 assertions"
    web.check_node(Path(node), adjusted_release / "Web", web.replay_rows(replay.read_text()), 11)
    revised_samples = samples.read_text().replace("620 250 999999", "620 250 CCCCCC").replace("620 250 333333", "620 250 999999")
    web.check_node(Path(node), adjusted_release / "Web", web.replay_rows(revised_samples), 16, pixels=True)
    print("Pulse opacity keys preserved, 11 input assertions and 16 simulated pixel samples passed")
    drawing = ROOT / "examples/rotor.json"
    controller = drawing.with_suffix(".vts")
    project = work / "rotor.vproj"
    release = work / "rotor-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["id"] for o in compiled if o["shape"]=="group"] == ["hub"]
    assert compiled[0]["motion"] == original[0]["motion"]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 20 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 20)
    samples = drawing.with_name("rotor-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 11, pixels=True)
    turn = work / "turn.recipe"
    turn.write_text("select-id hub\nrotation-key 750 90\n")
    turned = work / "turned.json"
    execute(work, studio, "--edit", drawing, turn, turned)
    turned_project = work / "turned.vproj"
    turned_release = work / "turned-release"
    execute(work, studio, "--project", turned, controller, turned_project)
    execute(work, cli, "export", turned_project, turned_release)
    original[0]["motion"]["rotation_keys"][1][1] = 90
    assert json.loads(turned.read_bytes())["objects"] == original
    updated = work / "turned.replay"
    updated.write_text(replay.read_text().replace("advance 1000\nposition blade 480 230", "advance 1000\nposition blade 400 250").replace("455 261", "399 275"))
    assert execute(work, player, "--replay", turned_release / "project.vplay", updated).strip() == "Replay passed: 20 assertions"
    web.check_node(Path(node), turned_release / "Web", web.replay_rows(updated.read_text()), 20)
    revised = samples.read_text().replace("520 240 FFFFFF","360 240 FFFFFF").replace("480 300 FFFFFF","360 300 FFFFFF")
    web.check_node(Path(node), turned_release / "Web", web.replay_rows(revised), 11, pixels=True)
    print("Rotor rotation keys preserved, 20 input assertions and 11 simulated pixel samples passed")
    drawing = ROOT / "examples/overlays.json"
    controller = drawing.with_suffix(".vts")
    project = work / "overlays.vproj"
    release = work / "overlays-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 20 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 20)
    samples = drawing.with_name("overlays-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 8, pixels=True)
    print("Overlay checkboxes passed 20 behavior and 8 simulated pixel assertions")
    drawing = ROOT / "examples/presets.json"
    controller = drawing.with_suffix(".vts")
    project = work / "presets.vproj"
    release = work / "presets-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 22 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 22)
    samples = drawing.with_name("presets-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 10, pixels=True)
    print("Preset radio groups passed 22 behavior and 10 simulated pixel assertions")
    drawing = ROOT / "examples/weatherdesk.json"
    controller = drawing.with_suffix(".vts")
    project = work / "weatherdesk.vproj"
    release = work / "weatherdesk-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 21 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 21)
    samples = drawing.with_name("weatherdesk-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 11, pixels=True)
    print("Weather Desk combo boxes passed 21 behavior and 11 simulated pixel assertions")
    drawing = ROOT / "examples/mixer.json"
    controller = drawing.with_suffix(".vts")
    project = work / "mixer.vproj"
    release = work / "mixer-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 19 assertions"
    held = """
{
    const send = (type,x,id=7,y=170) => canvas.dispatchEvent(new MouseEvent(type,{
        button:0, pointerId:id, clientX:x, clientY:y
    }));
    send("pointerdown",450);
    if (sliderDrag?.id !== 7 || counters.get("pace") !== 50) throw Error("Missing initial drag");
    send("lostpointercapture",450,8);
    if (sliderDrag?.id !== 7) throw Error("Foreign pointer stopped drag");
    send("lostpointercapture",450);
    send("pointermove",700);
    if (sliderDrag !== null || counters.get("pace") !== 50) throw Error("Stale drag after capture loss");
    send("pointerdown",700);
    send("pointerup",700);
    send("click",700);
    if (sliderDrag !== null || counters.get("pace") !== 100) throw Error("Fresh slider click failed");
    const speed = ["speedKnob","pace",170], light = ["lightKnob","glow",305];
    for (const [first,second] of [[speed,light],[light,speed]]) {
        const checkTracks = (a,b) => {
            for (const [[thumb,field,y],value] of [[first,a],[second,b]]) {
                const pose = byId.get(thumb).world;
                if (pose.x !== 180 + 5*value || pose.y !== y-20 || counters.get(field) !== value)
                    throw Error("Wrong slider state for " + field + " expected " + value);
            }
        };
        for (const [moveBeforeLoss,restoreEarly] of [[false,false],[true,false],[true,true]])
        for (const late of [false,true]) {
            restart();
            send("pointerdown",300,7,first[2]);
            send("pointermove",450,7,first[2]);
            send("lostpointercapture",450,7,first[2]);
            checkTracks(50,0);
            send("pointerdown",550,7,second[2]);
            if (sliderDrag?.id !== 7) throw Error("Missing recovery drag");
            // Model both retained and already transferred pointer capture.
            let captured = late ? 8 : 7;
            canvas.hasPointerCapture = id => id === captured;
            canvas.releasePointerCapture = id => {
                if (id !== captured) throw Error("Released a foreign pointer");
                captured = null;
            };
            checkTracks(50,70);
            const retained = moveBeforeLoss ? 85 : 70;
            if (moveBeforeLoss) {
                send("pointermove",625,7,second[2]);
                checkTracks(50,85);
            }
            window.dispatchEvent(new Event("blur"));
            checkTracks(50,retained);
            if (captured !== (late ? 8 : null)) throw Error("Wrong capture after blur");
            delete canvas.hasPointerCapture;
            delete canvas.releasePointerCapture;
            if (restoreEarly) {
                window.dispatchEvent(new Event("focus"));
                if (sliderDrag !== null) throw Error("Focus restored an abandoned drag");
                checkTracks(50,85);
            }
            send("pointermove",500,7,first[2]);
            if (sliderDrag !== null) throw Error("Recovery drag survived blur");
            checkTracks(50,retained);
            if (!restoreEarly) window.dispatchEvent(new Event("focus"));
            send("pointermove",700,7,second[2]);
            checkTracks(50,retained);
            if (late) send("pointerup",350,7,first[2]);
            checkTracks(50,retained);
            if (sliderDrag !== null) throw Error("Drag resumed without a press");
            send("pointerdown",400,7,second[2]);
            if (sliderDrag?.id !== 7) throw Error("Fresh press did not start a drag");
            checkTracks(50,40);
            send("pointermove",500,7,first[2]);
            checkTracks(50,60);
            send("pointerup",500,7,first[2]);
            send("click",500,7,first[2]);
            send("pointermove",200,7,second[2]);
            checkTracks(50,60);
            send("pointerdown",200,7,first[2]);
            send("pointerup",200,7,first[2]);
            send("click",200,7,first[2]);
            checkTracks(0,60);
        }
        for (const interleaveMove of [false,true])
        for (const releaseFirst of [true,false]) {
            restart();
            send("pointerdown",300,7,first[2]);
            send("pointermove",450,7,first[2]);
            send("lostpointercapture",450,7,first[2]);
            if (sliderDrag !== null) throw Error("Drag survived transfer");
            checkTracks(50,0);
            const up = () => send("pointerup",350,7,first[2]);
            const down = () => send("pointerdown",550,7,second[2]);
            const [start,end] = releaseFirst ? [up,down] : [down,up];
            start();
            if (interleaveMove) {
                checkTracks(50,releaseFirst ? 0 : 70);
                send("pointermove",500,7,first[2]);
                checkTracks(50,releaseFirst ? 0 : 60);
            }
            end();
            const afterBatch = interleaveMove && !releaseFirst ? 60 : 70;
            checkTracks(50,afterBatch);
            if (releaseFirst ? sliderDrag?.id !== 7 : sliderDrag !== null)
                throw Error("Wrong drag after batched release and press");
            send("pointermove",700,7,first[2]);
            const moved = releaseFirst ? 100 : afterBatch;
            checkTracks(50,moved);
            send("pointerup",200,7,second[2]);
            if (sliderDrag !== null) throw Error("Unreleased slider after batch");
            send("pointermove",300,7,second[2]);
            checkTracks(50,moved);
            for (const [track,x,a,b] of [[first,200,0,moved],[second,400,0,40]]) {
                send("pointerdown",x,7,track[2]);
                send("pointerup",x,7,track[2]);
                send("click",x,7,track[2]);
                checkTracks(a,b);
            }
        }
        for (const late of [false,true])
        for (const secondLate of (late ? [null,false,true] : [null,false,true,"same","distinct"])) {
            restart();
            send("pointerdown",300,7,first[2]);
            send("pointermove",450,7,first[2]);
            checkTracks(50,0);
            send("lostpointercapture",450,7,first[2]);
            send("pointermove",700,7,first[2]);
            if (late) send("pointerup",700,7,first[2]);
            checkTracks(50,0);
            const id = secondLate === "distinct" ? 8 : 7;
            send("pointerdown",550,id,second[2]);
            checkTracks(50,70);
            send("pointermove",700,id,first[2]);
            checkTracks(50,100);
            if (secondLate === "same" || secondLate === "distinct") {
                send("pointerup",350,7,first[2]);
                checkTracks(50,100);
                if (id === 7 ? sliderDrag !== null : sliderDrag?.id !== id)
                    throw Error("Wrong drag after late release");
                send("pointermove",200,id,second[2]);
                checkTracks(50,id === 7 ? 100 : 0);
                send("pointerup",200,id,second[2]);
                if (sliderDrag !== null) throw Error("Current release did not end drag");
                send("pointermove",300,id,first[2]);
                checkTracks(50,id === 7 ? 100 : 0);
                send("pointerdown",400,id,second[2]);
                checkTracks(50,40);
                send("pointermove",500,id,first[2]);
                checkTracks(50,60);
                send("pointerup",500,id,first[2]);
                send("click",500,id,first[2]);
                checkTracks(50,60);
                send("pointerdown",200,id,first[2]);
                send("pointerup",200,id,first[2]);
                send("click",200,id,first[2]);
                checkTracks(0,60);
                continue;
            }
            if (secondLate !== null) {
                send("lostpointercapture",700,7,first[2]);
                if (sliderDrag !== null) throw Error("Second drag survived capture loss");
                send("pointermove",200,7,second[2]);
                checkTracks(50,100);
                if (secondLate) send("pointerup",200,7,second[2]);
                send("pointermove",350,7,first[2]);
                checkTracks(50,100);
                send("pointerdown",400,7,first[2]);
                checkTracks(40,100);
                send("pointermove",500,7,second[2]);
                checkTracks(60,100);
                send("pointerup",500,7,second[2]);
                send("click",500,7,second[2]);
                if (sliderDrag !== null) throw Error("Recovery drag survived release");
                checkTracks(60,100);
                for (const [track,x,a,b] of [[second,300,60,20],[first,200,0,20]]) {
                    send("pointerdown",x,7,track[2]);
                    send("pointerup",x,7,track[2]);
                    send("click",x,7,track[2]);
                    checkTracks(a,b);
                }
                continue;
            }
            send("pointerup",700,7,first[2]);
            send("click",700,7,first[2]);
            if (sliderDrag !== null) throw Error("Second slider still dragging");
            checkTracks(50,100);
            send("pointerdown",200,7,first[2]);
            send("pointerup",200,7,first[2]);
            send("click",200,7,first[2]);
            checkTracks(0,100);
        }
    }
    restart();
    const pointer = (type,x) => canvas.dispatchEvent(new MouseEvent(type,{button:0,clientX:x,clientY:170}));
    const lock = () => window.dispatchEvent(new KeyboardEvent("keydown",{key:"ArrowLeft",code:"ArrowLeft"}));
    pointer("pointerdown",450);
    lock();
    pointer("pointermove",500);
    lock();
    pointer("pointermove",700);
    if (counters.get("pace") !== 50 || sliderDrag !== null) throw Error("Disabled slider retained capture");
    pointer("pointerup",700);
    pointer("click",700);
}
"""
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 19, override=held)
    samples = drawing.with_name("mixer-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 10, pixels=True)
    print("Four cross-slider recovery cases passed in Node")
    print("Four slider focus round trips passed in Node")
    print("Four focus between moves cases passed in Node")
    print("Four slider focus cases passed in Node")
    print("Four interleaved move cases passed in Node")
    print("Four batched release cases passed in Node")
    print("Four late release cases passed in Node")
    print("Eight double capture loss cases passed in Node")
    print("Mixer sliders passed 19 behavior and 10 simulated pixel assertions")
    drawing = ROOT / "examples/manifest.json"
    controller = drawing.with_suffix(".vts")
    project = work / "manifest.vproj"
    release = work / "manifest-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 15 assertions"
    focus = """
{
    clickStage(195,170);
    if (focusedInput !== "pilot") throw Error("Missing initial focus");
    execute({op:"disable",target:"pilot",then:[{op:"enable",target:"pilot"}]},false);
    if (focusedInput !== null) throw Error("Re-enabling restored focus");
}
"""
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 15, override=focus)
    samples = drawing.with_name("manifest-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 10, pixels=True)
    print("Manifest text inputs passed 15 behavior and 10 simulated pixel assertions")
    drawing = ROOT / "examples/lagoon.json"
    imported = work / "imported.json"
    bmp = work / "tile.bmp"
    bmp.write_bytes(drawing.with_suffix(".bmp").read_bytes())
    source = drawing.with_name("shore.json")
    execute(work, studio, "--import-bmp", source, bmp, imported)
    assert json.loads(imported.read_text()) == json.loads(drawing.read_text())
    saved = imported.read_bytes()
    execute(work, studio, "--import-bmp", source, bmp, imported, expected=1)
    assert imported.read_bytes() == saved
    for kind, sample in (("bmp", bmp), ("svg", drawing.with_name("capsule.svg"))):
        wrong = work / f"{kind}.txt"
        wrong.write_bytes(sample.read_bytes())
        output = work / f"wrong-{kind}.json"
        execute(work, studio, f"--import-{kind}", source, wrong, output, expected=1)
        assert not output.exists()
    bmp.write_bytes(b"BM")
    execute(work, studio, "--import-bmp", source, bmp, work / "bad-image.json", expected=1)
    assert not (work / "bad-image.json").exists()
    controller = drawing.with_suffix(".vts")
    project = work / "lagoon.vproj"
    release = work / "lagoon-release"
    execute(work, cli, "check", imported, "--script", controller)
    execute(work, studio, "--project", imported, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 10 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 10)
    samples = drawing.with_name("lagoon-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 11, pixels=True)
    print("Lagoon image passed 10 behavior and 11 simulated pixel assertions")
    drawing = ROOT / "examples/airlock.json"
    controller = drawing.with_suffix(".vts")
    original = json.loads(drawing.read_text())
    dry = json.loads(drawing.read_text())
    samples = dry["objects"][1].pop("pcm8")
    silent = work / "dry.json"
    silent.write_text(json.dumps(dry))
    wav = work / "vent.wav"
    attached = work / "attached.json"
    with wave.open(str(wav), "wb") as output:
        output.setparams((1, 1, 8000, 0, "NONE", "not compressed"))
        output.writeframes(bytes(samples))
    execute(work, studio, "--attach-wav", silent, "vent", wav, attached)
    assert json.loads(attached.read_text()) == original
    execute(work, studio, "--attach-wav", silent, "vent", wav, attached, expected=1)
    assert json.loads(attached.read_text()) == original
    wav.write_bytes(b"RIFF")
    execute(work, studio, "--attach-wav", silent, "vent", wav, work / "bad-wave.json", expected=1)
    assert not (work / "bad-wave.json").exists()
    project = work / "airlock.vproj"
    release = work / "airlock-release"
    execute(work, cli, "check", attached, "--script", controller)
    execute(work, studio, "--project", attached, controller, project)
    execute(work, cli, "export", project, release)
    assert json.loads((release / "project.vplay").read_text())["objects"][1]["pcm8"] == samples
    probe = """
const emitted = [];
window.AudioContext = class {
    createBuffer(channels, count, rate) {
        if (channels !== 1 || rate !== 8000) throw Error("Wrong audio format");
        const data = new Float32Array(count);
        return {getChannelData: () => data};
    }
    createBufferSource() {
        return {
            connect(){}, disconnect(){},
            start(){emitted.push(Array.from(this.buffer.getChannelData(0), x=>x*128+128))},
            stop(){emitted.push("stop")}
        };
    }
};
clickStage(285,260);
clickStage(285,260);
clickStage(610,260);
clickStage(285,260);
restart();
const expectedPCM = PCM_BYTES;
if (JSON.stringify(emitted) !== JSON.stringify([expectedPCM,"stop",expectedPCM,"stop",expectedPCM,"stop"]))
    throw Error("Audio mismatch");
""".replace("PCM_BYTES", json.dumps(samples))
    web.check_node(Path(node), release / "Web", [], 0, override=probe)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 7 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 7)
    samples = drawing.with_name("airlock-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 6, pixels=True)
    print("Airlock audio passed 7 behavior and 6 simulated pixel assertions")
    drawing = ROOT / "examples/scanline.json"
    controller = drawing.with_suffix(".vts")
    source = drawing.with_name("signal-base.json")
    frames = [work / f"signal-{n}.bmp" for n in range(1, 4)]
    for frame in frames:
        frame.write_bytes(drawing.with_name(frame.name).read_bytes())
    imported = work / "video.json"
    execute(work, studio, "--import-video", source, imported, "200", *frames)
    assert json.loads(imported.read_text()) == json.loads(drawing.read_text())
    saved = imported.read_bytes()
    execute(work, studio, "--import-video", source, imported, "200", *reversed(frames), expected=1)
    assert imported.read_bytes() == saved
    mismatch = work / "different.bmp"
    # Same width, one fewer row. Update file length, height and image size.
    smaller = bytearray(frames[0].read_bytes()[:-28])
    for offset, value in [(2, len(smaller)), (22, 8), (34, len(smaller) - 54)]:
        smaller[offset:offset+4] = value.to_bytes(4, "little")
    mismatch.write_bytes(smaller)
    execute(work, studio, "--import-bmp", source, mismatch, work / "valid-smaller.json")
    for delay, sequence in [("19", frames), ("60001", frames), ("200", frames[:1]),
                            ("200", frames + [mismatch]), ("200", frames * 7)]:
        execute(work, studio, "--import-video", source, work / "bad-video.json",
                delay, *sequence, expected=1)
        assert not (work / "bad-video.json").exists()
    for frame in frames:
        frame.write_bytes(b"BM")
    execute(work, studio, "--import-video", source, work / "bad-video.json",
            "200", *frames, expected=1)
    assert not (work / "bad-video.json").exists()
    project = work / "scanline.vproj"
    release = work / "scanline-release"
    execute(work, cli, "check", imported, "--script", controller)
    execute(work, studio, "--project", imported, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 19 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 19)
    boundary = """
let videoNow = 0;
Object.defineProperty(performance, "now", {configurable:true, value: () => videoNow});
restart();
videoNow = 200;
window.dispatchEvent(new KeyboardEvent("keydown", {key:"ArrowRight"}));
if (!world(byId.get("video1Frame1")).visible) throw Error("Early playback");
videoNow = 399;
sync();
videoNow++;
window.dispatchEvent(new KeyboardEvent("keydown", {key:"ArrowLeft"}));
videoNow += 200;
sync();
if (!world(byId.get("video1Frame2")).visible) throw Error("Wrong pause boundary");
"""
    web.check_node(Path(node), release / "Web", [], 0, override=boundary)
    samples = drawing.with_name("scanline-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 10, pixels=True)
    print("Scanline video passed 19 behavior and 10 simulated pixel assertions")
    drawing = ROOT / "examples/switchboard.json"
    controller = drawing.with_suffix(".vts")
    project = work / "switchboard.vproj"
    release = work / "switchboard-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 9 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 9)
    samples = drawing.with_name("switchboard-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 9, pixels=True)
    print("Switchboard labels passed 9 behavior and 9 simulated pixel assertions")
    drawing = ROOT / "examples/outpost.json"
    controller = drawing.with_suffix(".vts")
    project = work / "outpost.vproj"
    release = work / "outpost-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 26 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 26)
    samples = drawing.with_name("outpost-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 10, pixels=True)
    print("Outpost named scenes passed 26 behavior and 10 simulated pixel assertions")
    drawing = ROOT / "examples/duplex.json"
    controller = drawing.with_suffix(".vts")
    project = work / "duplex.vproj"
    release = work / "duplex-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 21 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 21)
    samples = drawing.with_name("duplex-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 10, pixels=True)
    print("Duplex independent groups passed 21 behavior and 10 simulated pixel assertions")
    drawing = ROOT / "examples/swell.json"
    controller = drawing.with_suffix(".vts")
    project = work / "swell.vproj"
    release = work / "swell-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["id"] for o in compiled if o["shape"]=="group"] == ["bay"]
    assert compiled[2]["motion"] == original[2]["motion"]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 12 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 12)
    samples = drawing.with_name("swell-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 11, pixels=True)
    shape_edit = work / "swell.recipe"
    shape_edit.write_text("select-id water\nshape-point 1 out 3000 6000\n")
    edited_swell = work / "edited-swell.json"
    execute(work, studio, "--edit", drawing, shape_edit, edited_swell)
    updated_project = work / "edited-swell.vproj"
    updated_release = work / "edited-swell-release"
    execute(work, studio, "--project", edited_swell, controller, updated_project)
    execute(work, cli, "export", updated_project, updated_release)
    original[2]["motion"]["shape_target"][0][5] = 6000
    assert json.loads(edited_swell.read_bytes())["objects"] == original
    assert execute(work, player, "--replay", updated_release / "project.vplay", replay).strip() == "Replay passed: 12 assertions"
    web.check_node(Path(node), updated_release / "Web", web.replay_rows(replay.read_text()), 12)
    revised = samples.read_text().replace("pixel 450 435 54DCD8", "pixel 450 385 54DCD8")
    web.check_node(Path(node), updated_release / "Web", web.replay_rows(revised), 11, pixels=True)
    print("Swell shape tween preserved, 12 input assertions and 11 simulated pixel samples passed")
    drawing = ROOT / "examples/lamps.json"
    controller = drawing.with_suffix(".vts")
    project = work / "lamps.vproj"
    release = work / "lamps-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["id"] for o in compiled if o["shape"]=="group"] == ["rack","dimmer","spare"]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 18 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 18)
    samples = drawing.with_name("lamps-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 10, pixels=True)
    print("Lamps groups preserved, 18 input assertions and 10 simulated pixel samples passed")
    drawing = ROOT / "examples/prism.json"
    controller = drawing.with_suffix(".vts")
    project = work / "prism.vproj"
    release = work / "prism-release"
    execute(work, cli, "check", drawing, "--script", controller)
    execute(work, studio, "--project", drawing, controller, project)
    execute(work, cli, "export", project, release)
    original = json.loads(drawing.read_bytes())["objects"]
    compiled = json.loads((release / "project.vplay").read_bytes())["objects"]
    assert [(o["id"],o["shape"]) for o in compiled] == [(o["id"],o["shape"]) for o in original]
    assert [o["gradient"] for o in compiled] == [o["gradient"] for o in original]
    replay = drawing.with_suffix(".replay")
    assert execute(work, player, "--replay", release / "project.vplay", replay).strip() == "Replay passed: 6 assertions"
    web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), 6)
    samples = drawing.with_name("prism-pixels.replay")
    web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 9, pixels=True)
    group = work / "group.recipe"
    group.write_text("group duo tile bar\n")
    grouped = work / "grouped.json"
    execute(work, studio, "--edit", drawing, group, grouped)
    execute(work, cli, "check", grouped, "--script", controller)
    group_project = work / "duo.vproj"
    group_release = work / "duo-release"
    execute(work, studio, "--project", grouped, controller, group_project)
    execute(work, cli, "export", group_project, group_release)
    grouped_layers = json.loads((group_release / "project.vplay").read_bytes())["objects"]
    assert [o.get("parent") for o in grouped_layers] == ["duo", "duo", None]
    assert execute(work, player, "--replay", group_release / "project.vplay", replay).strip() == "Replay passed: 6 assertions"
    web.check_node(Path(node), group_release / "Web", web.replay_rows(replay.read_text()), 6)
    web.check_node(Path(node), group_release / "Web", web.replay_rows(samples.read_text()), 9, pixels=True)
    group.write_text("select-id duo\nungroup\n")
    restored = work / "restored.json"
    execute(work, studio, "--edit", grouped, group, restored)
    assert json.loads(restored.read_bytes()) == json.loads(drawing.read_bytes())
    print("Prism grouped export and restored layers passed")
    edits = work / "change-paint.recipe"
    edits.write_text("select-id tile\ngradient vertical A028F0\nselect-id bar\ngradient off\n")
    painted = work / "painted.json"
    execute(work, studio, "--edit", drawing, edits, painted)
    execute(work, cli, "check", painted, "--script", controller)
    edited_project = work / "painted.vproj"
    execute(work, studio, "--project", painted, controller, edited_project)
    edited_release = work / "painted-release"
    execute(work, cli, "export", edited_project, edited_release)
    layers = json.loads((edited_release / "project.vplay").read_bytes())["objects"]
    assert layers[0]["gradient"] == {"axis": "vertical", "end": "#A028F0"}
    assert "gradient" not in layers[1] and layers[1]["opacity"] == 60
    assert execute(work, player, "--replay", edited_release / "project.vplay", replay).strip() == "Replay passed: 6 assertions"
    colors = web.replay_rows("pixel 550 150 2828F0\npixel 450 250 7828F0\npixel 140 250 900000\n")
    web.check_node(Path(node), edited_release / "Web", colors, 3, pixels=True)
    print("Prism gradients and edited export passed, including three edited Canvas samples")
    for script, count in [("inventory", 9), ("fractional", 8), ("carousel", 16), ("odometer", 13), ("steps", 12), ("vector-step", 11), ("stride", 20), ("palette-steps", 17), ("trail", 28), ("undo-steps", 27), ("acceleration", 27), ("speed-limit", 22), ("daybreak", 22), ("sun-clock", 51), ("shuttle", 20), ("launch-state", 19), ("local-steps", 20), ("scaled-steps", 19), ("path-sum", 19), ("local-position", 19), ("fade", 14), ("pivot", 22), ("twin-drift", 23), ("flight-crew", 20)]:
        original = (ROOT / "examples/flight.json").read_bytes()
        project = work / (script + ".vproj")
        source = ROOT / "examples" / (script + ".vts")
        replay = source.with_suffix(".replay")
        execute(work, cli, "check", ROOT / "examples/flight.json", "--script", source)
        execute(work, studio, "--project", ROOT / "examples/flight.json", source, project)
        assert (project / "controller.vts").read_bytes() == source.read_bytes()
        release = work / (script + "-release")
        execute(work, cli, "export", project, release)
        result = execute(work, player, "--replay", release / "project.vplay", replay)
        assert result.strip() == f"Replay passed: {count} assertions", result
        web.check_node(Path(node), release / "Web", web.replay_rows(replay.read_text()), count)
        assert (ROOT / "examples/flight.json").read_bytes() == original
        if script == "daybreak":
            check_long_deadline(work, cli, player, Path(node))
            compiled = json.loads((release / "project.vplay").read_bytes())
            labels = {o["id"]: o["code"]["frame_label"] for o in compiled["objects"] if "frame_label" in o.get("code", {})}
            assert labels == {"sun": "Sunrise", "peak0": "Record", "hill0": "Dusk"}
            assert all(label in (release / "Web/player.js").read_text(encoding="utf-8") for label in labels.values())
        if script == "pivot":
            samples = ROOT / "examples/pivot-pixels.replay"
            web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 6, pixels=True)
        if script == "fade":
            samples = ROOT / "examples/fade-pixels.replay"
            web.check_node(Path(node), release / "Web", web.replay_rows(samples.read_text()), 8, pixels=True)
        print(script, count, "native and Node assertions passed")
    source = work / "loop-limit.vts"
    source.write_text("""public class LoopLimit {
        public var sun:Sprite;
        public var basket:MovieClip;
        private var limit:int = 32;
        public var sum:int = 0;
        public var ticks:int = 0;
        public function LoopLimit() {
            sun.addEventListener(MouseEvent.CLICK, run);
            basket.addEventListener(MouseEvent.CLICK, below);
            basket.bindKey(Keyboard.LEFT);
        }
        private function run(event:MouseEvent):void {
            if (limit == 0) { ticks++; }
            else {
                for (var index:int = 0; index < limit; index++) {
                    sum += index;
                    limit++;
                }
                ticks++;
            }
        }
        private function below(event:MouseEvent):void { limit = -1; }
    }""", encoding="ascii")
    program = source.with_suffix(".vplay")
    site = work / "LoopLimitWeb"
    replay = source.with_suffix(".replay")
    replay.write_text("click 740 110\ncounter sum 496\ncounter ticks 1\nclick 740 110\n"
                      "counter sum 496\ncounter ticks 2\npress left\nclick 740 110\n"
                      "counter sum 496\ncounter ticks 3\nrestart\nclick 740 110\ncounter sum 496\n", encoding="ascii")
    execute(work, cli, "build", ROOT / "examples/flight.json", "--script", source, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 7)
    source = work / "text-limit.vts"
    source.write_text("""public class TextLimit {
        public var sun:Sprite;
        private var label:String = "%s";
        public var size:int = 0;
        public function TextLimit() { sun.addEventListener(MouseEvent.CLICK, append); }
        private function append(event:MouseEvent):void {
            label += "%s";
            label += "x";
            size = label.length;
        }
    }""" % ("\U0001F680" * 255, "\U0001F680"), encoding="utf-8")
    program = source.with_suffix(".vplay")
    site = work / "TextLimitWeb"
    replay = source.with_suffix(".replay")
    replay.write_text("click 740 110\ncounter size 256\nclick 740 110\ncounter size 256\n"
                      "restart\ncounter size 0\nclick 740 110\ncounter size 256\n", encoding="ascii")
    execute(work, cli, "build", ROOT / "examples/flight.json", "--script", source, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 4)
    clock = work / "deadline.vts"
    clock.write_text((ROOT / "examples/sun-clock.vts").read_text(encoding="utf-8")
                     .replace("public var sun:", "public var prize:Sprite;\n    public var sun:")
                     .replace("basket.bindKey", "prize.addEventListener(MouseEvent.CLICK, win);\n"
                              "        prize.bindKey(Keyboard.LEFT);\n        basket.bindKey")
                     .replace("private function freeze", "private function win(e:MouseEvent):void { prize.collect(); }\n"
                              "    private function freeze"), encoding="utf-8")
    doc = json.loads((ROOT / "examples/flight.json").read_text(encoding="utf-8"))
    doc["objects"][1]["id"] = "prize"
    doc["time_limit_ms"] = 120
    scene = clock.with_suffix(".json")
    scene.write_text(json.dumps(doc), encoding="utf-8")
    program = clock.with_suffix(".vplay")
    site = work / "DeadlineWeb"
    replay = clock.with_suffix(".replay")
    replay.write_text("advance 119\ncounter frames 5\ncounter pulses 1\nadvance 1\ncounter frames 5\n"
                      "counter pulses 1\nadvance 200\ncounter frames 5\nrestart\nadvance 20\npress left\n"
                      "advance 500\ncounter frames 1\ncounter pulses 0\n", encoding="ascii")
    execute(work, cli, "build", scene, "--script", clock, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 7)
    for kind, maximum in (("int", 31), ("Number", 32)):
        source = work / f"limit{maximum}.vts"
        source.write_text(f"""public class Limit {{
            public var sun:Sprite;
            public var envelope:MovieClip;
            private var a:Array<{kind}> = Array.withCapacity({maximum});
            public function Limit() {{ sun.addEventListener(MouseEvent.CLICK, add); }}
            private function add(e:MouseEvent):void {{
                if (a.length == a.capacity) {{
                    a.push(99);
                    envelope.moveBy(3, 0);
                }} else {{
                    a.push(1);
                    a.reverse();
                    a.fill(2);
                }}
            }}
        }}""", encoding="ascii")
        program = source.with_suffix(".vplay")
        site = work / f"Limit{maximum}Web"
        replay = source.with_suffix(".replay")
        replay.write_text("click 740 110\n" * maximum + "position envelope 100 82\n"
                          "click 740 110\nclick 740 110\nposition envelope 106 82\n", encoding="ascii")
        execute(work, cli, "build", ROOT / "examples/flight.json", "--script", source, program)
        execute(work, cli, "web", program, site)
        print(execute(work, player, "--replay", program, replay))
        web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 2)
    invalid = work / "invalid-fill.vts"
    invalid.write_text((ROOT / "examples/palette-steps.vts").read_text(encoding="utf-8").replace(
        "cursor:int = 1", "cursor:int = -1"), encoding="utf-8")
    program = invalid.with_suffix(".vplay")
    site = work / "InvalidFillWeb"
    replay = invalid.with_suffix(".replay")
    replay.write_text("press left\ncounter xStep 2\ncounter yStep -1\npress right\ncounter xStep 8\ncounter yStep 4\n",encoding="ascii")
    execute(work, cli, "build", ROOT / "examples/flight.json", "--script", invalid, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 4)
    for n in (0, 1, 32):
        values = ", ".join(str(i+1) for i in range(n))
        floats = ", ".join(f"{i+1}.25" for i in range(n))
        motion = "sun.moveBy(1, 1);" if not n else "sun.moveBy(a[0], Math.ceil(b[0]));"
        bounds = work / f"methods{n}.vts"
        bounds.write_text(f"""public class Methods {{
            public var sun:Sprite;
            private var a:Array<int> = [{values}];
            private var b:Array<Number> = [{floats}];
            public function Methods() {{ sun.addEventListener(MouseEvent.CLICK, test); }}
            private function test(e:MouseEvent):void {{
                a.reverse(); b.reverse(); {motion}
                a.fill(-2); b.fill(2.5);
                a.reverse(); b.reverse(); {motion}
            }}
        }}""", encoding="ascii")
        program = bounds.with_suffix(".vplay")
        site = work / f"MethodsWeb{n}"
        replay = bounds.with_suffix(".replay")
        x, y = (675 + n - 2, 45 + n + 1 + 3) if n else (677,47)
        replay.write_text(f"click 740 110\nposition sun {x} {y}\nrestart\nposition sun 675 45\n", encoding="ascii")
        execute(work, cli, "build", ROOT / "examples/flight.json", "--script", bounds, program)
        execute(work, cli, "web", program, site)
        print(execute(work, player, "--replay", program, replay))
        web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 2)
    last = work / "last.vts"
    floats = ", ".join(["0.125"] * 31 + ["2.25"])
    last.write_text("""public class Last {
        public var sun:Sprite;
        public var score:int = 0;
        private var index:int = 31;
        private var table:Array<Number> = [""" + floats + """];
        public function Last() { sun.addEventListener(MouseEvent.CLICK, test); }
        private function test(event:MouseEvent):void {
            table[index] += table[index];
            score = Math.round(table[index]);
            sun.moveBy(1, Math.ceil(table[index]));
            index = 2147483647;
            table[31] = table[index];
            table[index] = 20.0;
            score = Math.floor(table[index]);
            sun.moveBy(20, Math.round(table[index]));
            index = 31;
        }
    }""", encoding="ascii")
    program = work / "last.vplay"
    site = work / "LastWeb"
    replay = work / "last.replay"
    replay.write_text("click 740 110\ncounter score 5\nposition sun 676 50\n"
                      "click 740 110\ncounter score 9\nposition sun 677 59\n",encoding="ascii")
    execute(work, cli, "build", ROOT / "examples/flight.json", "--script", last, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 4)
    axes = work / "axes-test.vts"
    axes.write_text((ROOT / "examples/steps.vts").read_text(encoding="utf-8").replace(
        "envelope.moveBy(offsets[cursor], Math.round(rise));",
        "envelope.moveBy(Math.floor(rise), offsets[0]); "
        "envelope.moveBy(cursor, Math.ceil(rise)); "
        "rise = 10001.0; envelope.moveBy(100, Math.round(rise));"), encoding="utf-8")
    program = work / "axes-test.vplay"
    site = work / "AxesTestWeb"
    replay = work / "axes-test.replay"
    replay.write_text("press right\nposition envelope 98 93\ncounter cursor 1\n", encoding="ascii")
    execute(work, cli, "build", ROOT / "examples/flight.json", "--script", axes, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 2)
    numeric = work / "numeric.vts"
    numeric.write_text("""public class Numeric {
        public var sun:Sprite;
        private var value:Number = 0.1;
        private var divisor:Number = 0.0;
        private var large:Number = 2147483648.0;
        public var result:int = 42;
        public var kept:int = 9;
        public var limit:int = 9;
        public var exact:int = 0;
        public function Numeric() { sun.addEventListener(MouseEvent.CLICK, test); }
        private function test(event:MouseEvent):void {
            limit = Math.round(large);
            value *= 25.0;
            value /= divisor;
            result = Math.round(value);
            divisor = value;
            divisor /= 2;
            divisor += 0.25;
            exact = Math.floor(divisor);
            value = 0.49999999999999994;
            value *= 1;
            large = value;
            kept = Math.round(large);
            value = divisor;
        }
    }""", encoding="ascii")
    program = work / "numeric.vplay"
    site = work / "NumericWeb"
    replay = work / "numeric.replay"
    replay.write_text("click 740 110\ncounter result 3\ncounter limit 9\ncounter exact 1\ncounter kept 0\n"
                      "click 740 110\ncounter result 25\ncounter exact 12\n", encoding="ascii")
    execute(work, cli, "build", ROOT / "examples/flight.json", "--script", numeric, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 6)
    edge = work / "edge.vts"
    values = ", ".join(str(n) for n in range(29))
    edge.write_text("""public class Edge {
        public var sun:Sprite;
        public var score:int = 0;
        private var cursor:int = 28;
        private var pad:Array<int> = [100];
        private var table:Array<int> = [""" + values + """];
        public function Edge() { sun.addEventListener(MouseEvent.CLICK, test); }
        private function test(event:MouseEvent):void {
            table[cursor] += table[cursor];
            table[cursor] -= 2;
            table[cursor]++;
            score = table[cursor];
            pad[cursor] = 0;
            table[cursor] = pad[cursor];
            score += table[cursor];
            score -= pad[0];
            cursor = 2147483647;
            score = table[cursor];
            cursor = 28;
        }
    }""", encoding="utf-8")
    program = work / "edge.vplay"
    site = work / "EdgeWeb"
    replay = work / "edge.replay"
    replay.write_text("click 740 110\ncounter score 10\nclick 740 110\ncounter score 118\n", encoding="ascii")
    execute(work, cli, "build", ROOT / "examples/flight.json", "--script", edge, program)
    execute(work, cli, "web", program, site)
    print(execute(work, player, "--replay", program, replay))
    web.check_node(Path(node), site, web.replay_rows(replay.read_text()), 2)
    component = ROOT / "examples/probe.vcomp"
    single = work / "single.json"
    pair = work / "pair.json"
    execute(work, studio, "--insert-component", ROOT / "examples/empty.json", component, single)
    execute(work, studio, "--insert-component", single, component, pair)
    snapshot = pair.read_bytes()
    execute(work, studio, "--insert-component", single, component, pair, expected=1)
    assert pair.read_bytes() == snapshot
    release = work / "PairRelease"
    release.mkdir()
    execute(work, cli, "check", pair)
    execute(work, cli, "build", pair, release / "project.vplay")
    execute(work, cli, "web", release / "project.vplay", release / "Web")
    actions = work / "components.replay"
    actions.write_text("click 135 263\nadvance 1200\nposition part1_0_probe 120 246\n"
                       "position part2_0_probe 450 95\nclick 462 109\nclick 135 263\n"
                       "advance 1200\nposition part1_0_probe 426 71\nposition part2_0_probe 450 95\n",
                       encoding="utf-8")
    print(execute(work, player, "--replay", release / "project.vplay", actions))
    web.check_node(Path(node), release / "Web", web.replay_rows(actions.read_text()), 4)
    check_browser(browser, results, release / "Web", web.replay_rows(actions.read_text()), 4, "Components")
    print("Reusable probe instances reacted independently")
    # Match the VS64 Studio round trip at all destinations and the loop boundary.
    orbit = json.loads((ROOT / "examples/orbit.json").read_bytes())
    next(obj for obj in orbit["objects"] if obj["id"] == "probe")["motion"]["weights"] = [3, 1, 2, 2]
    timed = work / "retimed.json"
    timed.write_text(json.dumps(orbit), encoding="utf-8")
    program = work / "retimed.vplay"
    site = work / "retimed-web"
    execute(work, cli, "check", timed)
    execute(work, cli, "build", timed, program)
    execute(work, cli, "web", program, site)
    timing = work / "retimed.replay"
    timing.write_text("advance 1800\nposition probe 426 71\nadvance 600\nposition probe 732 246\n"
                      "advance 1200\nposition probe 426 421\nadvance 1200\nposition probe 120 246\n",
                      encoding="utf-8")
    print(execute(work, player, "--replay", program, timing))
    web.check_node(Path(node), site, web.replay_rows(timing.read_text()), 4)
    check_browser(browser, results, site, web.replay_rows(timing.read_text()), 4, "Orbit")
    print("Retimed Orbit matched all four boundary positions")
    for args in [(), ("starlock",), ("unknown", "bad.vproj"), ("starlock", "bad.vproj", "extra"),
                 ("tidepost", "bad.json")]:
        execute(work, studio, "--template", *args, expected=1)
        assert not (work / "bad.vproj").exists() and not (work / "bad.json").exists()
    for name in ("starlock", "tidepost"):
        project = work / f"My {name}.vproj"
        execute(work, studio, "--template", name, project)
        assert not (work / "examples").exists()
        source = ROOT / "examples" / name
        output = work / name
        execute(work, cli, "export", project, output)
        original = output
        baseline = work / (name + "-baseline")
        baseline.mkdir()
        for command, dest in [("build", "project.vplay"), ("web", "Web")]:
            execute(work, cli, command, source.with_suffix(".json"), "--script",
                    source.with_suffix(".vts"), baseline / dest)
        for file in ("project.vplay", "Web/index.html", "Web/player.js", "Web/style.css"):
            assert (baseline / file).read_bytes() == (output / file).read_bytes()
        if name == "starlock":
            grid = work / "Grid.vproj"
            execute(work, studio, "--project", source.with_suffix(".json"),
                    source.with_name("grid-step.vts"), grid)
            signed = work / "grid-step"
            execute(work, cli, "export", grid, signed)
            for file in ("project.vplay", "Web/index.html", "Web/player.js", "Web/style.css"):
                assert (signed / file).read_bytes() == (output / file).read_bytes()
            print("Signed grid step matched all four original files")
            derived = work / "derived.vts"
            derived.write_text(source.with_name("grid-step.vts").read_text(encoding="utf-8").replace(
                "private const STEP:int = 100;",
                "private const CELL:int = 24;\n    private const STEP:int = (this.CELL + 1) * 4;"),
                encoding="utf-8")
            assert "(this.CELL + 1) * 4" in derived.read_text(encoding="utf-8")
            project_copy = work / "Derived.vproj"
            execute(work, studio, "--project", source.with_suffix(".json"), derived, project_copy)
            output = work / "derived"
            execute(work, cli, "export", project_copy, output)
            for file in ("project.vplay", "Web/index.html", "Web/player.js", "Web/style.css"):
                assert (output / file).read_bytes() == (baseline / file).read_bytes()
            print("Computed cell size matched all four original files")
            axes = work / "axes.vts"
            formulas = derived.read_text(encoding="utf-8").replace(
                "moveBy(0, -this.STEP)", "moveBy(0, 0 - (CELL + 1) * 4)").replace(
                "moveBy(STEP, 0)", "moveBy(this.CELL * 4 + 4, 0)")
            assert "0 - (CELL + 1)" in formulas and "this.CELL * 4" in formulas
            axes.write_text(formulas, encoding="utf-8")
            axes_project = work / "Axes.vproj"
            execute(work, studio, "--project", source.with_suffix(".json"), axes, axes_project)
            output = work / "axes"
            execute(work, cli, "export", axes_project, output)
            for file in ("project.vplay", "Web/index.html", "Web/player.js", "Web/style.css"):
                assert (output / file).read_bytes() == (baseline / file).read_bytes()
            print("Direct movement formulas matched all four original files")
        for replay in player_replays(source, hosted_mac):
            print(execute(work, player, "--replay", output / "project.vplay", replay))
        rows = web.replay_rows(source.with_suffix(".replay").read_text(encoding="utf-8"))
        web.check_node(Path(node), output / "Web", web.page_replay(name, rows), web.page_count(name), pixels=True)
        check_browser(browser, results, original / "Web", web.page_replay(name, rows), web.page_count(name), name)
        if name == "starlock":
            editable = source.with_name("grid-formulas.vts")
            copy = work / "FormulaGrid.vproj"
            execute(work, studio, "--project", source.with_suffix(".json"), editable, copy)
            draft = copy / "controller.vts"
            code = draft.read_text(encoding="utf-8")
            assert code == editable.read_text(encoding="utf-8")
            release = work / "FormulaRelease"
            execute(work, cli, "export", copy, release)
            for file in ("project.vplay", "Web/index.html", "Web/player.js", "Web/style.css"):
                assert (release / file).read_bytes() == (baseline / file).read_bytes()
            for replay in player_replays(source, hosted_mac):
                print(execute(work, player, "--replay", release / "project.vplay", replay))
            web.check_node(Path(node), release / "Web", web.page_replay(name, rows),
                           web.page_count(name), pixels=True)
            draft.write_text(code.replace("SCALE:int = 4", "SCALE:int = 3"), encoding="utf-8")
            scaled = work / "ShortStep"
            execute(work, cli, "export", copy, scaled)
            steps = work / "short.replay"
            steps.write_text("press up\nposition ship 63 329\nposition cockpit 81 309\n"
                             "press right\nposition ship 138 329\nposition cockpit 156 309\n"
                             "press left\nposition ship 63 329\npress down\nposition ship 63 404\n",
                             encoding="utf-8")
            print(execute(work, player, "--replay", scaled / "project.vplay", steps))
            web.check_node(Path(node), scaled / "Web", web.replay_rows(steps.read_text()), 6)
            assert editable.read_text(encoding="utf-8") == code
            print("Editable formula grid and reduced scale passed in both hosts")
        controller = project / "controller.vts"
        code = controller.read_text(encoding="utf-8")
        if name == "starlock":
            edited = code.replace("Keyboard.UP", "Keyboard.TEMP").replace("Keyboard.DOWN", "Keyboard.UP").replace("Keyboard.TEMP", "Keyboard.DOWN")
            replay = "press down\nposition ship 63 304\n"
        else:
            edited = code.replace("light.visible = true;", "light.visible = false;")
            replay = "click 742 86\nvisible light false\n"
        assert edited != code
        controller.write_text(edited, encoding="utf-8")
        execute(work, studio, "--template", name, project, expected=1)
        assert controller.read_text(encoding="utf-8") == edited
        changed = work / (name + "-edited")
        execute(work, cli, "export", project, changed)
        steps = work / (name + ".replay")
        steps.write_text(replay, encoding="utf-8")
        execute(work, player, "--replay", output / "project.vplay", steps, expected=1)
        print(execute(work, player, "--replay", changed / "project.vplay", steps))
        web.check_node(Path(node), changed / "Web", web.replay_rows(replay), 1)
        check_browser(browser, results, changed / "Web", web.replay_rows(replay), 1, name + " edited")
        print(name, web.page_count(name), "composite checks and edited behavior passed")


    return results


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--verify-report", type=Path, action="append",
                      help="Compare a VS67 result against fresh exports. Repeat for additional files.")
    mode.add_argument("--browser", type=Path, help="Run a local Chromium executable on fresh exports")
    args = parser.parse_args()
    if args.browser:
        args.browser = args.browser.resolve(strict=True)
        version = browser_version(args.browser)
        print("Testing", args.browser.name, version, flush=True)
    with tempfile.TemporaryDirectory(prefix="Template check ") as tmp:
        results = check(Path(tmp).resolve(), args.browser, args.verify_report is not None)
    if args.verify_report:
        compare_reports(args.verify_report, results)
    if args.browser:
        if browser_version(args.browser) != version:
            raise RuntimeError("Browser changed during the suite")
        write_report(ROOT / "target", args.browser, results, version)
