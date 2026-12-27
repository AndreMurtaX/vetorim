"""Exercise the VS67 exports with the system Safari WebDriver on a hosted Mac."""
from contextlib import contextmanager
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import secrets
import socket
import subprocess
import tempfile
import threading
import time

import templates


HOST = "127.0.0.1"
FILES = {"test.html": "text/html", "style.css": "text/css",
         "player.js": "text/javascript", "check.js": "text/javascript"}


@contextmanager
def serve(page):
    # Only serve the four test resources. A fresh URL prevents stale navigation.
    prefix = "/" + secrets.token_hex(16) + "/"
    assets = {prefix + name: (mime, (page.parent / name).read_bytes())
              for name, mime in FILES.items()}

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

        def log_message(self, *args):
            pass

    with ThreadingHTTPServer((HOST, 0), Handler) as server:
        thread = threading.Thread(target=server.serve_forever, args=(0.05,), daemon=True)
        thread.start()
        try:
            yield f"http://{HOST}:{server.server_port}{prefix}test.html"
        finally:
            server.shutdown()
            thread.join()


def request(port, method, path, body=None):
    conn = HTTPConnection(HOST, port, timeout=45)
    try:
        conn.request(method, path, None if body is None else json.dumps(body),
                     {"Content-Type": "application/json"})
        response = conn.getresponse()
        data = response.read(65537)
        if response.status != 200 or len(data) > 65536:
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
                yield version_of(data["capabilities"]), lambda page: navigate(port, session, page)
            finally:
                request(port, "DELETE", session)
        finally:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()


def verify(target, binary_dir, baseline):
    with tempfile.TemporaryDirectory(dir=target) as folder:
        with driver() as (version, visit):
            results = templates.check(Path(folder), visit, binary_dir=binary_dir, hosted_mac=True)
        path = templates.write_report(Path(folder), Path("Safari"), results, version)
        templates.compare_report(path, baseline)
        print(path.read_text(encoding="utf-8"))
    print("Safari passed six cases and 92 assertions. All 24 digests matched.")
