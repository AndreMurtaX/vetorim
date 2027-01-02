"""Exercise the VS67 exports with the system Safari WebDriver on a hosted Mac."""
from contextlib import contextmanager
import base64
import hashlib
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import secrets
import socket
import struct
import subprocess
import tempfile
import threading
import time
import zlib

import templates


HOST = "127.0.0.1"
FILES = {"test.html": "text/html", "style.css": "text/css",
         "player.js": "text/javascript", "check.js": "text/javascript"}
ORIGINAL = {"index.html": "text/html", "style.css": "text/css", "player.js": "text/javascript"}


@contextmanager
def serve(page, expected=None):
    # A fresh URL prevents stale navigation. Hash the exact bytes served.
    prefix = "/" + secrets.token_hex(16) + "/"
    files = FILES if expected is None else ORIGINAL
    assets = {prefix + name: (mime, (page.parent / name).read_bytes())
              for name, mime in files.items()}
    if expected is not None:
        if page.name != "index.html" or any(
                hashlib.sha256(assets[prefix + name][1]).hexdigest() != expected[name]
                for name in ORIGINAL):
            raise RuntimeError("Unexpected Safari export bytes")
        player = assets[prefix + "player.js"][1]
        if b'canvas.getContext("2d")' not in player or b"willReadFrequently" in player:
            raise RuntimeError("Expected the default Canvas context")
    served = set()

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path not in assets:
                self.send_error(404)
                return
            mime, data = assets[self.path]
            self.send_response(200)
            self.send_header("Content-Type", mime + "; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(data)
            served.add(self.path)

        def log_message(self, *args):
            pass

    with ThreadingHTTPServer((HOST, 0), Handler) as server:
        thread = threading.Thread(target=server.serve_forever, args=(0.05,), daemon=True)
        thread.start()
        try:
            yield f"http://{HOST}:{server.server_port}{prefix}{page.name}"
            if expected is not None and served != set(assets):
                raise RuntimeError("Missing Safari export requests")
        finally:
            server.shutdown()
            thread.join()


def request(port, method, path, body=None):
    conn = HTTPConnection(HOST, port, timeout=45)
    try:
        conn.request(method, path, None if body is None else json.dumps(body),
                     {"Content-Type": "application/json"})
        response = conn.getresponse()
        limit = 16 * 1024 * 1024 if path.endswith("/screenshot") else 65536
        data = response.read(limit + 1)
        if response.status != 200 or len(data) > limit:
            raise RuntimeError(f"Safari WebDriver {method} {path}: {response.status} {data[:500]!r}")
        return json.loads(data)["value"]
    finally:
        conn.close()


def navigate(port, session, page):
    with serve(page) as url:
        request(port, "POST", session + "/url", {"url": url})
        result = request(port, "POST", session + "/execute/sync", {
            "script": """return [location.href, navigator.platform, navigator.userAgent,
                         document.body.dataset.agent, document.body.dataset.verdict,
                         document.querySelector("canvas").dataset.readback];""",
            "args": []})
        print("Safari page", result[1:], flush=True)
        if len(result) == 6 and str(result[4]).startswith("failed"):
            print("Safari stage readback", request(port, "POST", session + "/execute/sync", {
                "script": """try {
                    return Array.from(document.querySelector("canvas").getContext("2d")
                        .getImageData(100, 100, 1, 1).data);
                } catch (e) { return e.name + ": " + e.message; }""", "args": []}), flush=True)
        if (len(result) != 6 or result[:2] != [url, "MacIntel"] or not result[2]
                or not result[5] or not (result[5] == "default" or result[5].startswith("InvalidStateError:"))
                or result[2] != result[3]):
            raise RuntimeError("Unexpected Safari page or agent")
        return result[4], result[3]


def version_of(capabilities):
    print("Safari session", {k: capabilities.get(k) for k in
                             ("browserName", "browserVersion", "platformName")}, flush=True)
    if (capabilities["browserName"].lower() != "safari"
            or capabilities["platformName"].lower() not in ("mac", "macos", "mac os x")):
        raise RuntimeError("Expected desktop Safari on macOS")
    return capabilities["browserVersion"]


@contextmanager
def driver():
    with socket.socket() as probe:
        probe.bind((HOST, 0))
        port = probe.getsockname()[1]
    with subprocess.Popen(["/usr/bin/arch", "-arm64", "/usr/bin/safaridriver", "-p", str(port)]) as proc:
        try:
            for _ in range(100):
                if proc.poll() is not None:
                    raise RuntimeError("Safari WebDriver exited before startup")
                try:
                    with socket.create_connection((HOST, port), timeout=1):
                        break
                except ConnectionRefusedError:
                    time.sleep(0.1)
            else:
                raise RuntimeError("Safari WebDriver startup timed out")
            data = request(port, "POST", "/session", {"capabilities": {"alwaysMatch": {
                "browserName": "Safari", "pageLoadStrategy": "normal"}}})
            if not re.fullmatch(r"[a-zA-Z0-9-]{1,128}", data["sessionId"]):
                raise RuntimeError("Unexpected Safari session ID")
            session = "/session/" + data["sessionId"]
            try:
                yield version_of(data["capabilities"]), port, session
            finally:
                request(port, "DELETE", session)
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()


# Stable interior colors from the Starlock and Tidepost pixel replays.
SAMPLES = {"starlock": [(205, 420, "FF967C"), (738, 145, "633D41"), (738, 285, "65F5E0")],
           "tidepost": [(50, 50, "FA9B78"), (742, 86, "FFF3BE"), (745, 201, "FFFAC6")]}


def native_window(port, session):
    # The exported stylesheet reserves 9rem above and below the 900x540 stage.
    rect = request(port, "GET", session + "/window/rect")
    width, height, rem = request(port, "POST", session + "/execute/sync", {
        "script": """return [innerWidth, innerHeight,
                     parseFloat(getComputedStyle(document.documentElement).fontSize)];""", "args": []})
    request(port, "POST", session + "/window/rect", {
        "width": rect["width"] - width + 1000,
        "height": rect["height"] - height + 540 + round(9 * rem)})


def check_canvas(port, session, samples, folder):
    pixels = request(port, "POST", session + "/execute/sync", {
        "script": """const ctx = document.querySelector("canvas").getContext("2d");
            return arguments[0].map(([x,y]) => Array.from(
                ctx.getImageData(x,y,1,1,{colorSpace:"srgb"}).data));""",
        "args": [samples]})
    print("Safari Canvas sRGB", samples, pixels, flush=True)
    if folder:
        (folder / "canvas.json").write_text(json.dumps(dict(samples=samples, rgba=pixels)), encoding="utf8")
    if not isinstance(pixels, list) or len(pixels) != len(samples):
        raise RuntimeError("Missing Safari Canvas pixels")
    for (x, y, expected), pixel in zip(samples, pixels, strict=True):
        if (not isinstance(pixel, list) or len(pixel) != 4 or pixel[3] != 255
                or any(type(v) is not int or not 0 <= v <= 255 for v in pixel)
                or any(abs(a-b) > 8 for a, b in zip(pixel[:3], bytes.fromhex(expected), strict=True))):
            raise RuntimeError(f"Safari Canvas {x},{y} expected {expected}, got {pixel}")


def sips(*args):
    subprocess.run(["/usr/bin/sips", *map(str, args)], check=True, timeout=15, stdout=subprocess.DEVNULL)


def display_samples(source, samples):
    # Project known sRGB colors through the same display gamut as the PNG.
    # BMP conversion alone cannot recover channels clipped by the monitor.
    profile = source.with_suffix(".icc")
    sips("-x", profile, source)
    if not profile.exists():
        if b"iCCP" in source.read_bytes():
            raise RuntimeError("Cannot extract Safari ICC profile")
        return samples, "untagged/sRGB"

    def chunk(name, data):
        return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data))

    count = len(samples)
    colors = b"".join(bytes.fromhex(rgb) for _, _, rgb in samples)
    palette = source.parent / "reference.png"
    matched = source.parent / "matched.png"
    bitmap = source.parent / "reference.bmp"
    palette.write_bytes(b"\x89PNG\r\n\x1a\n"
                        + chunk(b"IHDR", struct.pack(">IIBBBBB", count, 1, 8, 2, 0, 0, 0))
                        + chunk(b"sRGB", b"\0") + chunk(b"IDAT", zlib.compress(b"\0" + colors))
                        + chunk(b"IEND", b""))
    sips("-m", profile, palette, "--out", matched)
    sips("-s", "format", "bmp", matched, "--out", bitmap)
    data = bitmap.read_bytes()
    offset, _, width, height, planes, bits = struct.unpack_from("<IIiiHH", data, 10)
    if (data[:2] != b"BM" or width != count or abs(height) != 1 or planes != 1
            or bits not in (24, 32) or offset < 54 or offset + count * (bits // 8) > len(data)):
        raise RuntimeError("Invalid Safari reference palette")
    projected = []
    for i, (x, y, _) in enumerate(samples):
        start = offset + i * (bits // 8)
        projected.append((x, y, data[start:start+3][::-1].hex()))
    return projected, hashlib.sha256(profile.read_bytes()).hexdigest()


def check_bitmap(data, geometry, samples, evidence=None, profile=None):
    width, height, left, top, w, h = geometry
    offset, _, columns, rows, planes, bits = struct.unpack_from("<IIiiHH", data, 10)
    stride = ((columns * bits + 31) // 32) * 4
    if (data[:2] != b"BM" or planes != 1 or bits not in (24, 32) or columns <= 0 or not rows
            or offset < 54 or offset + stride * abs(rows) > len(data)
            or not (0 <= left < left + w <= width + 1 and 0 <= top < top + h <= height + 1)
            or abs(columns / width - abs(rows) / height) > 0.02):
        raise RuntimeError(f"Unexpected Safari screenshot {columns}x{rows}/{bits} {geometry}")
    colors = []
    readings = []
    failures = []
    extra = [(210, 420, None)] if [(x, y) for x, y, _ in samples] == [(205, 420), (738, 145), (738, 285)] else []
    for x, y, expected in [*samples, *extra]:
        col = int((left + (x + 0.5) * w / 900) * columns / width)
        row = int((top + (y + 0.5) * h / 540) * abs(rows) / height)
        readings.append(dict(point=[x, y], pixel=[col, row], expected=expected))
        if rows > 0:
            row = rows - 1 - row
        start = offset + stride * row + col * (bits // 8)
        color = data[start:start + 3][::-1]
        readings[-1]["rgb"] = color.hex()
        if expected is None:
            continue
        colors.append(color.hex())
        # Allow minor color conversion differences in the compositor screenshot.
        if any(abs(a - b) > 8 for a, b in zip(color, bytes.fromhex(expected), strict=True)):
            failures.append(f"{x},{y} expected {expected}, got {color.hex()}")
    if evidence:
        report = dict(profile=profile, geometry=geometry, size=[columns, abs(rows)], readings=readings)
        evidence.with_suffix(".json").write_text(json.dumps(report, indent=2), encoding="utf8")
        print("Safari samples", evidence.name, json.dumps(report), flush=True)
    if failures:
        raise RuntimeError("Safari screenshot " + ", ".join(failures) + f" at {columns}x{rows} {geometry}")
    return colors


def capture(port, session, geometry, samples, evidence=None):
    png = base64.b64decode(request(port, "GET", session + "/screenshot"), validate=True)
    if not png.startswith(b"\x89PNG\r\n\x1a\n"):
        raise RuntimeError("Expected a Safari viewport PNG")
    if evidence:
        evidence.write_bytes(png)
    with tempfile.TemporaryDirectory() as directory:
        source, bitmap = Path(directory) / "view.png", Path(directory) / "view.bmp"
        source.write_bytes(png)
        sips("-s", "format", "bmp", source, "--out", bitmap)
        projected, profile = display_samples(source, samples)
        return check_bitmap(bitmap.read_bytes(), geometry, projected, evidence, profile)


def painted_view(port, session, geometry, samples, evidence=None):
    # The DOM can reach Paused before the window compositor presents a frame.
    for delay in (0.25, 1, 3):
        time.sleep(delay)
        try:
            path = evidence / f"delay-{delay}.png" if evidence else None
            return capture(port, session, geometry, samples, path)
        except RuntimeError as error:
            print("Safari viewport after delay", delay, error, flush=True)
            if delay == 3:
                raise


def diagnose_surface(port, session):
    # Run only after failures and outside the original document.
    request(port, "POST", session + "/url", {"url": "about:blank"})
    result = request(port, "POST", session + "/execute/sync", {
        "script": """if (location.href !== "about:blank") throw Error("Expected a blank page");
            const surface = document.createElement("canvas");
            surface.width = surface.height = 32;
            document.body.appendChild(surface);
            const pen = surface.getContext("2d");
            pen.fillStyle = "#ff967c";
            pen.fillRect(0, 0, 32, 32);
            try { return Array.from(pen.getImageData(8, 8, 1, 1).data); }
            catch (error) { return error.name + ": " + error.message; }""", "args": []})
    print("Standalone Safari default Canvas on about:blank", result, flush=True)


def verify_original(port, session, page, record, fresh, evidence_root=None):
    label = record["case"]
    states = []
    colors = []
    visual_error = None
    with serve(page, fresh["sha256"]) as url:
        request(port, "POST", session + "/url", {"url": url})
        if label in SAMPLES:
            native_window(port, session)
        for button, paused in ((None, False), ("pause", True), ("pause", False),
                               ("pause", True), ("restart", False)):
            if button:
                # Exercise the shipped listener through DOM activation. Safari's remote
                # pointer command returned success without activating hosted buttons.
                request(port, "POST", session + "/execute/sync", {
                    "script": "document.getElementById(arguments[0]).click();", "args": [button]})
            read = {
                "script": """const canvas = document.querySelector("canvas");
                    const r = canvas.getBoundingClientRect();
                    return [location.href, navigator.platform, navigator.userAgent,
                        Array.from(document.scripts, s => s.getAttribute("src")),
                        canvas.width, canvas.height, canvas.hasAttribute("data-readback"),
                        document.querySelector("#pause").textContent,
                        document.querySelector("#status").textContent.split(" ")[0],
                        [innerWidth, innerHeight, r.left, r.top, r.width, r.height]];""", "args": []}
            expected = [url, "MacIntel", record["agent"], ["player.js"], 900, 540, False,
                        "Resume" if paused else "Pause", "Paused" if paused else "Playing"]
            # Poll only the previous state and never retry the click.
            previous = (["Pause", "Playing"] if paused else ["Resume", "Paused"])
            deadline = time.monotonic() + 3
            while True:
                state = request(port, "POST", session + "/execute/sync", read)
                if state[:-1] == expected and min(state[-1][-2:]) > 0:
                    break
                if (not button or state[:-1] != expected[:7] + previous
                        or time.monotonic() >= deadline):
                    raise RuntimeError(f"Unexpected original Safari state for {label} step {len(states)} "
                                       f"after {button}: {state}")
                time.sleep(0.1)
            print("Safari control", label, len(states), button, state[-2], flush=True)
            states.append(state[-2])
            if len(states) == 2 and label in SAMPLES:
                try:
                    folder = evidence_root / label if evidence_root else None
                    if folder:
                        folder.mkdir()
                    geometry = state[-1]
                    if geometry[-2:] != [900, 540]:
                        raise RuntimeError(f"Expected native Safari stage, got {geometry}")
                    try:
                        colors = painted_view(port, session, geometry, SAMPLES[label], folder)
                    finally:
                        check_canvas(port, session, SAMPLES[label], folder)
                except RuntimeError as error:
                    visual_error = error
    evidence = dict(case=label, states=states, colors=colors,
                    sha256={name: fresh["sha256"][name] for name in ORIGINAL})
    if visual_error:
        print("Safari controls only", json.dumps(evidence), flush=True)
        raise visual_error
    print("Original Safari", json.dumps(evidence), flush=True)


def verify(target, binary_dir, baseline):
    with tempfile.TemporaryDirectory(dir=target) as folder:
        pages = []
        with driver() as (version, port, session):
            def visit(page):
                pages.append(page.with_name("index.html"))
                return navigate(port, session, page)

            results = templates.check(Path(folder), visit, binary_dir=binary_dir, hosted_mac=True)
        path = templates.write_report(Path(folder), Path("Safari"), results, version)
        templates.compare_report(path, baseline)
        print(path.read_text(encoding="utf-8"))
        with driver() as (release, port, session):
            if release != version or len(pages) != len(templates.EXPECTED):
                raise RuntimeError("Unexpected Safari release or page count")
            evidence = Path(tempfile.mkdtemp(dir=target, prefix="safari-views-"))
            print("Safari evidence", evidence, flush=True)
            failures = []
            for page, record, fresh in zip(pages, results, baseline, strict=True):
                try:
                    verify_original(port, session, page, record, fresh, evidence)
                except RuntimeError as error:
                    print("Original Safari failure", record["case"], error, flush=True)
                    failures.append(record["case"])
            if failures:
                diagnose_surface(port, session)
                raise RuntimeError(f"Failed original Safari exports: {failures}")
        print("Safari original exports passed six cases and 18 file comparisons.")
    print("Safari passed six cases and 92 assertions. All 24 digests matched.")
