"""Validate W4, W6 and W7 files offline, including malformed and inconsistent reports."""
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import web
import templates
import browser_pair
import safari
from unittest.mock import patch


class ReportTests(unittest.TestCase):
    SAFARI = ("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 "
              "(KHTML, like Gecko) Version/27.2 Safari/605.1.15")

    @patch("builtins.print")
    def test_safari_report(self, output):
        with tempfile.TemporaryDirectory() as tmp:
            site = Path(tmp)
            for name in ("index.html", "style.css", "player.js"):
                (site / name).write_bytes(b"<head></head>")
            results = []
            for case, count in templates.EXPECTED:
                templates.check_browser(lambda page: (f"pass-{count}", self.SAFARI),
                                        results, site, [], count, case)
            path = templates.write_report(site, Path("Safari"), results, "27.2")
            templates.compare_report(path, results)
            for name, version, agent in (("chrome.exe", "27.2", self.SAFARI),
                                         ("Safari", "26.1", self.SAFARI),
                                         ("Safari", "27.9999", self.SAFARI),
                                         ("Safari", "27.2", self.SAFARI.replace("27.2", "27...")),
                                         ("Safari", "27.2", self.SAFARI.replace("605.1.15", ".")),
                                         ("Safari", "27.2", self.SAFARI + "\n"),
                                         ("Safari", "27.2", "Chrome/27.0.0.0 Safari/537.36"),
                                         ("Safari", "27.2", self.SAFARI.replace("Macintosh", "iPad"))):
                with self.assertRaises((ValueError, RuntimeError)):
                    templates.write_report(site, Path(name), [dict(r, agent=agent) for r in results], version)
            with self.assertRaises(RuntimeError):
                templates.check_browser(lambda page: (None, self.SAFARI), [], site, [], 4, "Components")
            results[-1]["sha256"]["check.js"] = "0" * 64
            with self.assertRaises(RuntimeError):
                templates.compare_report(path, results)

    @patch("builtins.print")
    def test_safari_navigation(self, output):
        caps = dict(browserName="Safari", platformName="macOS", browserVersion="27.2")
        self.assertEqual(safari.version_of(caps), "27.2")
        for change in (dict(browserName="Chrome"), dict(platformName="iOS")):
            with self.assertRaises(RuntimeError):
                safari.version_of(dict(caps, **change))
        url = "http://127.0.0.1/test.html"
        record = [url, "MacIntel", self.SAFARI, self.SAFARI, "pass-4", "default"]
        with patch.object(safari, "serve") as serve, patch.object(safari, "request") as request:
            serve.return_value.__enter__.return_value = url
            request.side_effect = [None, record]
            self.assertEqual(safari.navigate(1, "/session/id", None), ("pass-4", self.SAFARI))
            request.side_effect = [None, record[:4] + ["failed readback", "InvalidStateError: probe"], "error"]
            self.assertEqual(safari.navigate(1, "/session/id", None)[0], "failed readback")
            for index in (0, 1, 2, 3, 5):
                bad = record.copy()
                bad[index] = "unexpected"
                request.side_effect = [None, bad]
                with self.assertRaises(RuntimeError):
                    safari.navigate(1, "/session/id", None)

    def test_canvas_readback_probe(self):
        script = templates.CANVAS_PROBE.removeprefix("<script>").removesuffix("</script>")
        for failure, expected in (("", 0), ("InvalidStateError", 1), ("SecurityError", 0)):
            code = """
                let calls = 0;
                const stage = {dataset:{}, getContext(kind, options) {
                    if (kind !== "2d" || options.willReadFrequently !== true) throw Error();
                    calls++;
                }};
                const probe = {getContext() { return {
                    fillRect(){}, getImageData(){ if (failure) throw {name:failure}; }
                }; }};
                const document = {querySelector:()=>stage, createElement:()=>probe};
            """
            subprocess.run(["node", "-e", f"const failure = '{failure}';" + code + script +
                            f"if (calls !== {expected}) throw Error();"], check=True, timeout=10)

    def test_original_safari_resources(self):
        from http.client import HTTPConnection
        from urllib.parse import urlsplit
        with tempfile.TemporaryDirectory() as tmp:
            page = Path(tmp) / "index.html"
            hashes = {}
            for name in (*safari.ORIGINAL, "test.html", "check.js"):
                data = b'canvas.getContext("2d")' if name == "player.js" else name.encode()
                (page.parent / name).write_bytes(data)
                hashes[name] = hashlib.sha256(data).hexdigest()
            with safari.serve(page, hashes) as address:
                url = urlsplit(address)
                self.assertTrue(url.path.endswith("/index.html"))
                for name in hashes:
                    conn = HTTPConnection(url.hostname, url.port, timeout=3)
                    try:
                        conn.request("GET", url.path.replace("index.html", name))
                        response = conn.getresponse()
                        if name in safari.ORIGINAL:
                            self.assertEqual(hashlib.sha256(response.read()).hexdigest(), hashes[name])
                        else:
                            self.assertEqual(response.status, 404)
                    finally:
                        conn.close()
            with self.assertRaisesRegex(RuntimeError, "Missing Safari"), safari.serve(page, hashes):
                pass
            page.write_bytes(b"changed")
            with self.assertRaisesRegex(RuntimeError, "export bytes"), safari.serve(page, hashes):
                pass

    @patch("builtins.print")
    @patch.object(safari, "request")
    @patch.object(safari, "serve")
    def test_original_safari_controls(self, serve, request, output):
        serve.return_value.__enter__.return_value = "url"
        record = dict(case="Components", agent=self.SAFARI)
        fresh = dict(sha256={key: "a" * 64 for key in safari.ORIGINAL})
        playing = ["url", "MacIntel", self.SAFARI, ["player.js"], 900, 540, False,
                   "Pause", "Playing", [900, 600, 0, 0, 900, 540]]
        paused = playing[:7] + ["Resume", "Paused", playing[-1]]
        click = [None]
        responses = [None, playing] + (click + [paused] + click + [playing]) * 2
        request.side_effect = responses
        safari.verify_original(1, "/session/id", None, record, fresh)
        self.assertEqual([call.args[3]["args"][0] for call in request.call_args_list
                          if ".click()" in call.args[3].get("script", "")], ["pause"] * 3 + ["restart"])
        for call in request.call_args_list:
            self.assertNotIn("getContext", call.args[3].get("script", ""))
        for index, value in ((0, "stale"), (3, ["player.js", "check.js"]), (6, True), (8, "Paused")):
            bad = playing.copy()
            bad[index] = value
            request.side_effect = [None, bad]
            with self.assertRaises(RuntimeError):
                safari.verify_original(1, "/session/id", None, record, fresh)
        request.reset_mock()
        request.side_effect = responses[:-1] + [paused, playing]
        safari.verify_original(1, "/session/id", None, record, fresh)
        self.assertEqual(sum(".click()" in c.args[3].get("script", "") for c in request.call_args_list), 4)
        request.side_effect = responses[:-1] + [paused]
        with patch.object(safari.time, "monotonic", side_effect=[0, 0, 0, 0, 0, 4]), self.assertRaises(RuntimeError):
            safari.verify_original(1, "/session/id", None, record, fresh)

    @patch("builtins.print")
    @patch.object(safari.time, "sleep")
    @patch.object(safari, "capture")
    def test_safari_paint_wait(self, capture, sleep, output):
        capture.side_effect = [RuntimeError("blank"), ["ff967c"]]
        self.assertEqual(safari.painted_view(1, "/session/id", [], []), ["ff967c"])
        self.assertEqual(capture.call_count, 2)
        capture.reset_mock()
        capture.side_effect = RuntimeError("blank")
        with self.assertRaisesRegex(RuntimeError, "blank"):
            safari.painted_view(1, "/session/id", [], [])
        self.assertEqual(capture.call_count, 3)

    @patch.object(safari, "request")
    def test_native_window(self, request):
        request.side_effect = [{"width": 800, "height": 700}, [800, 600, 16], None]
        safari.native_window(1, "/session/id")
        request.assert_called_with(1, "POST", "/session/id/window/rect", {"width": 1000, "height": 784})

    @patch("builtins.print")
    @patch.object(safari, "request")
    def test_canvas_srgb(self, request, output):
        samples = [(205, 420, "FF967C")]
        request.return_value = [[247, 158, 116, 255]]
        safari.check_canvas(1, "/session/id", samples, None)
        for bad in ([], [[246, 150, 124, 255]], [[255, 150, 124, 0]], [[239, 148, 123, 255]]):
            request.return_value = bad
            with self.assertRaises(RuntimeError):
                safari.check_canvas(1, "/session/id", samples, None)

    @patch("builtins.print")
    @patch.object(safari, "native_window")
    @patch.object(safari, "check_canvas")
    @patch.object(safari, "painted_view")
    @patch.object(safari, "request")
    @patch.object(safari, "serve")
    def test_original_native_pixels(self, serve, request, painted, canvas, window, output):
        serve.return_value.__enter__.return_value = "url"
        fresh = dict(sha256={key: "a" * 64 for key in safari.ORIGINAL})
        record = dict(case="starlock", agent=self.SAFARI)
        geometry = [1000, 684, 50, 72, 900, 540]
        playing = ["url", "MacIntel", self.SAFARI, ["player.js"], 900, 540, False,
                   "Pause", "Playing", geometry]
        paused = playing[:7] + ["Resume", "Paused", geometry]
        painted.return_value = ["ef947b", "633d42", "7cf5e0"]
        for stage in ("scaled", "capture", "canvas", "ok"):
            geometry[-2:] = [760, 456] if stage == "scaled" else [900, 540]
            request.side_effect = [None, playing] + [None, paused, None, playing] * 2
            painted.side_effect = RuntimeError("blank") if stage == "capture" else None
            canvas.side_effect = RuntimeError("bad color") if stage == "canvas" else None
            if stage == "ok":
                safari.verify_original(1, "/session/id", None, record, fresh)
            else:
                with self.assertRaises(RuntimeError):
                    safari.verify_original(1, "/session/id", None, record, fresh)
            self.assertEqual(request.call_count, 10)
            request.reset_mock()
        self.assertEqual(window.call_count, 4)
        self.assertEqual(painted.call_count, 3)
        self.assertEqual(canvas.call_count, 3)
        canvas.assert_called_with(1, "/session/id", safari.SAMPLES["starlock"], None)

    def test_original_safari_capture(self):
        import struct
        for rows, bits in ((2, 24), (-2, 32)):
            bmp = bytearray(70)
            bmp[:2] = b"BM"
            struct.pack_into("<IIiiHH", bmp, 10, 54, 40, 2, rows, 1, bits)
            start = 54 + (8 if rows > 0 else 0) + bits // 8
            bmp[start:start + 3] = bytes.fromhex("7c96ff")
            geometry = [2, 2, 0, 0, 2, 2]
            samples = [(738, 145, "FF967C")]
            self.assertEqual(safari.check_bitmap(bmp, geometry, samples), ["ff967c"])
            with self.assertRaises(RuntimeError):
                safari.check_bitmap(bmp[:-1], geometry, samples)
            bmp[start:start + 3] = bytes(3)
            with self.assertRaises(RuntimeError):
                safari.check_bitmap(bmp, geometry, samples)

    @patch("builtins.print")
    def test_safari_sample_diagnostics(self, output):
        import struct
        geometry = [900, 540, 0, 0, 900, 540]
        with tempfile.TemporaryDirectory() as tmp:
            for label, samples in safari.SAMPLES.items():
                path = Path(tmp) / (label + ".png")
                bmp = bytearray(54 + 900 * 540 * 4)
                bmp[:2] = b"BM"
                struct.pack_into("<IIiiHH", bmp, 10, 54, 40, 900, -540, 1, 32)
                for x, y, rgb in samples:
                    start = 54 + (900 * y + x) * 4
                    bmp[start:start + 3] = bytes.fromhex(rgb)[::-1]
                self.assertEqual(safari.check_bitmap(bmp, geometry, samples, path),
                                 [rgb.lower() for _, _, rgb in samples])
                bmp[54:] = bytes(len(bmp) - 54)
                if label == "starlock":
                    index = 54 + (900 * 420 + 210) * 4
                    bmp[index:index + 3] = bytes.fromhex("7c96ff")
                with self.assertRaises(RuntimeError) as error:
                    safari.check_bitmap(bmp, geometry, samples, path)
                readings = json.loads(path.with_suffix(".json").read_text())["readings"]
                self.assertEqual(len(readings), len(samples) + (label == "starlock"))
                for i, (x, y, rgb) in enumerate(samples):
                    self.assertIn(f"{x},{y} expected {rgb}", str(error.exception))
                    self.assertEqual(readings[i]["rgb"], "000000")
                if label == "starlock":
                    self.assertEqual(readings[-1], dict(point=[210, 420], pixel=[210, 420],
                                                        expected=None, rgb="ff967c"))

    @patch.object(safari.subprocess, "run", side_effect=subprocess.CalledProcessError(1, "sips"))
    @patch.object(safari, "request", return_value="iVBORw0KGgo=")
    def test_safari_keeps_png_on_conversion_error(self, request, run):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "view.png"
            with self.assertRaises(subprocess.CalledProcessError):
                safari.capture(1, "/session/id", [], [], path)
            self.assertEqual(path.read_bytes(), bytes.fromhex("89504e470d0a1a0a"))

    def test_safari_resources(self):
        from http.client import HTTPConnection
        from urllib.parse import urlsplit
        with tempfile.TemporaryDirectory() as tmp:
            for name in (*safari.FILES, "other"):
                (Path(tmp) / name).write_bytes(name.encode())
            with safari.serve(Path(tmp) / "test.html") as address:
                url = urlsplit(address)
                self.assertEqual(url.hostname, "127.0.0.1")
                for name in (*safari.FILES, "other", "../other"):
                    conn = HTTPConnection(url.hostname, url.port, timeout=3)
                    try:
                        conn.request("GET", url.path.replace("test.html", name))
                        response = conn.getresponse()
                        self.assertEqual(response.status, 200 if name in safari.FILES else 404)
                        if name in safari.FILES:
                            self.assertEqual(response.read(), name.encode())
                    finally:
                        conn.close()

    def test_browser_script_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            site = Path(tmp)
            markup = "<head>\n</head>\n"
            rows = [["flag", "line\r\nbreak", "false"]]
            for name in ("index.html", "style.css", "player.js"):
                (site / name).write_bytes(markup.encode())
            expected = (web.harness(rows, True) +
                        "\ndocument.body.dataset.agent = navigator.userAgent;\n").encode()
            results = []
            templates.check_browser(None, results, site, rows, 4, "Components")
            self.assertEqual((site / "check.js").read_bytes(), expected)
            self.assertIn(br"line\r\nbreak", expected)
            self.assertNotIn(b"\r", expected)
            self.assertEqual(results[0]["sha256"]["check.js"], hashlib.sha256(expected).hexdigest())
            self.assertEqual((site / "test.html").read_bytes(),
                             b'<head>\n<script defer src="check.js"></script></head>\n')
            self.assertEqual((site / "index.html").read_bytes(), markup.encode())
            with patch.object(web, "harness", return_value="bad\r\n"), \
                    self.assertRaisesRegex(RuntimeError, "Unexpected CRLF.*check.js"):
                templates.check_browser(None, [], site, rows, 4, "Components")

    def test_dashboard_page_preserves_utf8_and_final_newline(self):
        with tempfile.TemporaryDirectory() as tmp:
            site = Path(tmp)
            for ending in ("", "\n"):
                script = 'const label = "\\r\\n\\u2600";\n// \u2600' + ending
                page = web.write_test_page(site, "<head></head>" + ending, script)
                self.assertEqual((site / "check.js").read_bytes(), script.encode())
                self.assertEqual(page.read_bytes(), ('<head><script defer src="check.js"></script>'
                                                     '</head>' + ending).encode())

    def test_reject_crlf_in_exported_assets(self):
        with tempfile.TemporaryDirectory() as tmp:
            site = Path(tmp)
            names = ("index.html", "style.css", "player.js")
            for name in names:
                for file in names:
                    (site / file).write_bytes(b"<head></head>" + (b"\r\n" if file == name else b"\n"))
                with self.subTest(name=name), self.assertRaisesRegex(RuntimeError, "Unexpected CRLF"):
                    templates.check_browser(None, [], site, [], 4, "Components")

    def setUp(self):
        self.report = dict(suite="Vetorim web W7", expected=670, passed=670, ok=True, results=[
            dict(name=name, expected=web.page_count(name), ok=True,
                 verdict=f"pass-{web.page_count(name)}") for name in web.CASES
        ])

    def test_template_browser_timeout(self):
        with tempfile.TemporaryDirectory() as tmp:
            site = Path(tmp)
            for name in ("index.html", "player.js", "style.css"):
                (site / name).write_text("<head></head>", encoding="ascii")
            for exe, limit in [("chrome.exe", 60 if sys.platform == "win32" else 15), ("msedge.exe", 15)]:
                results = []
                with patch.object(subprocess, "run", side_effect=subprocess.TimeoutExpired(exe, limit)) as run:
                    with self.assertRaises(subprocess.TimeoutExpired):
                        templates.check_browser(Path(exe), results, site, [], 4, "Components")
                run.assert_called_once()
                self.assertEqual(run.call_args.kwargs["timeout"], limit)
                self.assertEqual(results, [])

    @patch("builtins.print")
    def test_template_evidence(self, _output):
        with tempfile.TemporaryDirectory() as tmp:
            site = Path(tmp)
            for name in ("index.html", "player.js", "style.css"):
                (site / name).write_text("<head></head>", encoding="ascii")
            browser = Path("fixture.exe")
            results = []
            for label, count in templates.EXPECTED:
                tag = f'<body data-verdict="pass-{count}" data-agent="HeadlessChrome/159.0.0.0">'
                for bad in ("", tag + tag, tag.replace("pass-", "failed-"), tag.replace("pass-", "pass-0")):
                    with patch.object(web, "run", return_value=bad), self.assertRaises(RuntimeError):
                        templates.check_browser(browser, results, site, [], count, label)
                with patch.object(web, "run", return_value=tag):
                    templates.check_browser(browser, results, site, [], count, label)
            for bad in (results[:-1], results[::-1], results[:-1] + [dict(results[-1], agent="other")]):
                with self.assertRaises(RuntimeError):
                    templates.write_report(site, browser, bad, "159.0.8154.113")
            self.assertFalse(list(site.glob("*.json")))
            for version in (None, "159", "159.0.0.0", "160.0.100.0", "1.2.3.4extra"):
                with self.assertRaises((ValueError, RuntimeError)):
                    templates.write_report(site, browser, results, version)
            templates.write_report(site, browser, results, "159.0.8154.113")
            report = json.loads(next(site.glob("VS67-*.json")).read_bytes())
            self.assertEqual(report["passed"], 92)
            self.assertEqual(len(report["results"][0]["sha256"]), 4)
            saved = next(site.glob("VS67-*.json"))
            templates.compare_report(saved, results)
            for version in (None, "159.0.0.0", "160.0.100.0"):
                saved.write_text(json.dumps(dict(report, version=version)), encoding="utf-8")
                with self.assertRaises((ValueError, RuntimeError)):
                    templates.compare_report(saved, results)
            report["results"][0]["sha256"]["player.js"] = "0" * 64
            saved.write_text(json.dumps(report), encoding="utf-8")
            with self.assertRaisesRegex(RuntimeError, "Different export"):
                templates.compare_report(saved, results)
            saved.write_bytes(b" " * 65537)
            with self.assertRaises(ValueError):
                templates.compare_report(saved, results)

    @patch("builtins.print")
    def test_shared_template_baseline(self, output):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            first, second = root / "one.json", root / "two.json"
            current = [dict(case=name, passed=count, sha256={key: "a" * 64 for key in
                       ("index.html", "player.js", "style.css", "check.js")})
                       for name, count in templates.EXPECTED]
            for path, major in ((first, 159), (second, 160)):
                report = dict(suite="Vetorim VS67", passed=92, executable=path.stem + ".exe",
                              version=f"{major}.0.1234.5", utc="2026-12-26T12:00:00+00:00",
                              results=[dict(row, agent=f"HeadlessChrome/{major}.0.0.0") for row in current])
                path.write_text(json.dumps(report), encoding="utf-8")
            original = [path.read_bytes() for path in (first, second)]
            templates.compare_reports([first, second], current)
            self.assertEqual([path.read_bytes() for path in (first, second)], original)
            self.assertEqual(output.call_count, 3)
            output.reset_mock()
            with self.assertRaises(ValueError):
                templates.compare_reports([], current)
            with self.assertRaisesRegex(RuntimeError, "missing.json"):
                templates.compare_reports([first, root / "missing.json"], current)
            for field, value in (("passed", 0), ("sha256", {})):
                bad = copy.deepcopy(report)
                bad["results"][-1][field] = value
                second.write_text(json.dumps(bad), encoding="utf-8")
                with self.assertRaisesRegex(RuntimeError, "two.json"):
                    templates.compare_reports([first, second], current)
            output.assert_not_called()

    def test_browser_pair(self):
        import os
        with patch.dict(os.environ, {"ProgramFiles": "primary", "ProgramFiles(x86)": "secondary"}), \
                patch.object(browser_pair.subprocess, "run") as build, \
                patch.object(browser_pair, "collect") as collect, \
                patch.object(browser_pair, "fresh", return_value=["baseline"]) as fresh, \
                patch.object(templates, "compare_reports") as compare, \
                patch.object(browser_pair.traceback, "print_exc"), patch("builtins.print"):
            steps = []
            collect.side_effect = [Path("first"), Path("second")]
            browser_pair.run_pair(steps.append)
            self.assertEqual([call.args[0].name for call in collect.call_args_list],
                             ["chrome.exe", "msedge.exe"])
            compare.assert_called_once_with([Path("first"), Path("second")], ["baseline"])
            fresh.assert_called_once_with()
            self.assertEqual(steps[-1], "Both reports matched")
            for attempts, kept in (([TimeoutError(), "edge"], ["edge"]),
                                   (["chrome", FileNotFoundError()], ["chrome"]),
                                   ([ValueError(), ValueError()], [])):
                collect.reset_mock()
                compare.reset_mock()
                collect.side_effect = attempts
                with self.assertRaisesRegex(RuntimeError, "Missing browser evidence"):
                    browser_pair.run_pair(steps.append)
                self.assertEqual(collect.call_count, 2)
                if kept:
                    compare.assert_called_once_with(kept, ["baseline"])
                else:
                    compare.assert_not_called()
            collect.side_effect = ["first", "second"]
            compare.side_effect = RuntimeError("Different export")
            with self.assertRaisesRegex(RuntimeError, "Different export"):
                browser_pair.run_pair(steps.append)
            self.assertEqual(steps[-1], "Comparing fresh exports")
            collect.reset_mock()
            build.side_effect = subprocess.CalledProcessError(1, "cargo")
            with self.assertRaises(subprocess.CalledProcessError):
                browser_pair.run_pair(steps.append)
            collect.assert_not_called()

    def test_pair_uses_explicit_windows_output(self):
        import os
        with tempfile.TemporaryDirectory() as directory, \
                patch.dict(os.environ, {"CARGO_TARGET_DIR": "elsewhere", "CARGO_BUILD_TARGET": "other",
                                        "ProgramFiles": "one", "ProgramFiles(x86)": "two"}), \
                patch.object(browser_pair, "TARGET", Path(directory)), \
                patch.object(browser_pair.subprocess, "run") as build, \
                patch.object(browser_pair, "collect", side_effect=browser_pair.fresh), \
                patch.object(templates, "check") as check, \
                patch.object(templates, "compare_reports"), patch("builtins.print"):
            browser_pair.run_pair(lambda _: None)
            cmd = build.call_args.args[0]
            host = "x86_64-pc-windows-msvc"
            self.assertEqual(cmd[cmd.index("--target") + 1], host)
            self.assertEqual(cmd[cmd.index("--target-dir") + 1], directory)
            self.assertEqual(check.call_count, 3)
            for call in check.call_args_list:
                self.assertEqual(call.kwargs["binary_dir"], Path(directory) / host / "debug")

    @patch("builtins.print")
    def test_windows_report_transfer(self, output):
        identity = {"commit": "a" * 40, "run": "123"}
        baseline = [dict(case=case, passed=count, sha256={key: "c" * 64 for key in
                    ("index.html", "style.css", "player.js", "check.js")})
                    for case, count in templates.EXPECTED]
        with tempfile.TemporaryDirectory() as tmp:
            paths = []
            for name, suffix in (("chrome.exe", ""), ("msedge.exe", " Edg/159.0.0.0")):
                report = dict(suite="Vetorim VS67", passed=92, executable=name,
                              version="159.0.1234.1", utc="2026-12-26T12:00:00+00:00",
                              results=[dict(item, agent="Chrome/159.0.0.0" + suffix) for item in baseline])
                path = Path(tmp) / (name + ".json")
                path.write_bytes(json.dumps(report, indent=2).replace("\n", "\r\n").encode())
                paths.append(path)
            payload = browser_pair.encode_pair(paths, identity)
            self.assertEqual(len(payload.splitlines()), 1)
            documents = json.loads(payload)["reports"]
            self.assertEqual([s.encode() for s in documents], [p.read_bytes() for p in paths])
            browser_pair.compare_pair(payload, identity, baseline)
            with self.assertRaises(ValueError):
                browser_pair.encode_pair(paths[:1], identity)
        output.reset_mock()
        for bad in ("", " " * 60001, payload.replace('"run": "123"', '"run": "456"'),
                    payload.replace("a" * 40, "b" * 40), payload.replace("Edg/159", "Edg/158"),
                    payload.replace("Edg/159", "Other/159"), payload.replace("msedge.exe", "chrome.exe"),
                    payload.replace('"run":', '"run": "123", "run":')):
            with self.assertRaises(ValueError):
                browser_pair.compare_pair(bad, identity, baseline)
        for bad in (documents[:1], documents[::-1], documents * 2, [documents[0]] * 2):
            with self.assertRaises(ValueError):
                browser_pair.compare_pair(json.dumps(dict(identity, reports=bad)), identity, baseline)
        for key in baseline[-1]["sha256"]:
            changed = copy.deepcopy(baseline)
            changed[-1]["sha256"][key] = "d" * 64
            with self.assertRaisesRegex(RuntimeError, "Different export"):
                browser_pair.compare_pair(payload, identity, changed)
        output.assert_not_called()

    def test_linux_chromium_identity(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(subprocess, "check_output") as version, \
                patch.object(browser_pair, "CHROMIUM_ELF", Path(tmp) / "chrome"):
            browser = Path(tmp) / "chrome"
            with self.assertRaises(FileNotFoundError):
                browser_pair.chromium_identity()
            for bad in (b"", b"MZ", b"\x7fELF\x02\x01" + bytes(12) + b"\xb7\x00"):
                browser.write_bytes(bad)
                with self.assertRaisesRegex(RuntimeError, "native x86-64"):
                    browser_pair.chromium_identity()
            version.assert_not_called()
            browser.write_bytes(b"\x7fELF\x02\x01" + bytes(12) + b"\x3e\x00")
            for bad in ("Google Chrome 159.0.1234.0", "Chromium 159.0.0.0", "Chromium 159"):
                version.return_value = bad
                with self.assertRaises((ValueError, RuntimeError)):
                    browser_pair.chromium_identity()
            for suffix in ("", " snap"):
                version.return_value = "Chromium 159.0.1234.0" + suffix + "\n"
                self.assertEqual(browser_pair.chromium_identity()[-1], "159.0.1234.0")
                self.assertEqual(version.call_args.args[0], [Path("/snap/bin/chromium"), "--version"])

    @patch("builtins.print")
    def test_chromium_platform(self, _output):
        agent = "Mozilla/5.0 (X11; Ubuntu; Linux x86_64) HeadlessChrome/159.0.0.0"
        tag = f'<body data-platform="Linux x86_64" data-agent="{agent}">'
        with tempfile.TemporaryDirectory() as folder, patch.object(web, "run", return_value=tag) as run:
            self.assertEqual(browser_pair.probe_chromium(Path(folder)), agent)
            for bad in ("", tag + tag, tag.replace("Linux x86_64", "Win32", 1),
                        tag.replace("Ubuntu; Linux", "Windows"), tag.replace("Ubuntu", "Android"),
                        tag.replace("HeadlessChrome", "Edg")):
                run.return_value = bad
                with self.assertRaises(RuntimeError):
                    browser_pair.probe_chromium(Path(folder))

    @patch("builtins.print")
    def test_linux_chromium_evidence(self, output):
        baseline = [dict(case=name, passed=count, sha256={key: "d" * 64 for key in
                    ("index.html", "style.css", "player.js", "check.js")})
                    for name, count in templates.EXPECTED]
        agent = "Mozilla/5.0 (X11; Linux x86_64) HeadlessChrome/159.0.0.0"
        results = [dict(row, agent=agent) for row in baseline]
        identity = (Path("chrome"), 1, 2, 3, 4, "159.0.1234.0")
        with tempfile.TemporaryDirectory() as folder, patch.object(browser_pair, "TARGET", Path(folder)), \
                patch.object(browser_pair, "chromium_identity", return_value=identity) as probe, \
                patch.object(browser_pair, "probe_chromium", return_value=agent), \
                patch.object(templates, "check", return_value=results) as check:
            browser_pair.run_chromium(baseline)
            self.assertEqual(check.call_args.args[1], Path("/snap/bin/chromium"))
            self.assertEqual(check.call_args.kwargs["binary_dir"], Path(folder) / browser_pair.LINUX / "debug")
            self.assertEqual(json.loads(output.call_args_list[-2].args[0])["passed"], 92)
            output.reset_mock()
            for bad in (results[:-1], [dict(r, agent=agent.replace("Linux", "Windows")) for r in results],
                        [dict(r, agent=agent + " Edg/159.0") for r in results],
                        results[:-1] + [dict(results[-1], sha256={})]):
                check.return_value = bad
                with self.assertRaises(RuntimeError):
                    browser_pair.run_chromium(baseline)
            check.return_value = results
            probe.side_effect = [identity, (*identity[:-1], "159.0.1234.1")]
            with self.assertRaisesRegex(RuntimeError, "changed"):
                browser_pair.run_chromium(baseline)
            self.assertNotIn("Linux Chromium passed", str(output.call_args_list))
            self.assertFalse(list(Path(folder).iterdir()))

    @patch("builtins.print")
    def test_mac_browser_command_and_replays(self, _output):
        command = ("/usr/bin/arch", "-arm64", Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"))
        self.assertEqual(browser_pair.MAC_COMMAND, command)
        source = Path("starlock")
        self.assertEqual(list(templates.player_replays(source, False)),
                         [Path("starlock.replay"), Path("starlock-pixels.replay")])
        self.assertEqual(list(templates.player_replays(source, True)), [Path("starlock.replay")])
        with tempfile.TemporaryDirectory() as tmp, patch.object(web, "run") as run:
            site = Path(tmp)
            for name in ("index.html", "style.css", "player.js"):
                (site / name).write_bytes(b"<head></head>")
            run.return_value = '<body data-verdict="pass-4" data-agent="HeadlessChrome/159.0.0.0">'
            templates.check_browser(command, [], site, [], 4, "Components")
            self.assertEqual(run.call_args.args[:4], (*command, "--headless"))
            self.assertNotIn("--no-sandbox", run.call_args.args)

    @patch("builtins.print")
    def test_mac_browser_evidence(self, output):
        baseline = [dict(case=name, passed=count, sha256={key: "c" * 64 for key in
                    ("index.html", "style.css", "player.js", "check.js")})
                    for name, count in templates.EXPECTED]
        agent = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) HeadlessChrome/159.0.0.0"
        results = [dict(row, agent=agent) for row in baseline]
        identity = (Path("Google Chrome"), 1, 2, 3, 4, "159.0.1234.0")
        with tempfile.TemporaryDirectory() as tmp, patch.object(browser_pair, "TARGET", Path(tmp)), \
                patch.object(browser_pair, "mac_chrome_identity", return_value=identity) as product, \
                patch.object(browser_pair, "probe_browser", return_value=("MacIntel", agent)) as probe, \
                patch.object(templates, "check", return_value=results) as check:
            browser_pair.run_mac_chrome(baseline)
            self.assertEqual(probe.call_args.args[1], browser_pair.MAC_COMMAND)
            self.assertEqual(check.call_args.args[1], browser_pair.MAC_COMMAND)
            self.assertEqual(check.call_args.kwargs["binary_dir"], Path(tmp) / browser_pair.MAC / "debug")
            self.assertTrue(check.call_args.kwargs["hosted_mac"])
            self.assertEqual(json.loads(output.call_args_list[-2].args[0])["passed"], 92)
            output.reset_mock()
            for bad in (("Linux x86_64", agent), ("MacIntel", agent + " Edg/159.0"),
                        ("MacIntel", agent.replace("159", "158"))):
                probe.return_value = bad
                with self.assertRaises(RuntimeError):
                    browser_pair.run_mac_chrome(baseline)
            probe.return_value = ("MacIntel", agent)
            for bad in (results[:-1], results[:-1] + [dict(results[-1], sha256={})]):
                check.return_value = bad
                with self.assertRaises(RuntimeError):
                    browser_pair.run_mac_chrome(baseline)
            check.return_value = results
            product.side_effect = [identity, (*identity[:-1], "159.0.1234.1")]
            with self.assertRaisesRegex(RuntimeError, "changed"):
                browser_pair.run_mac_chrome(baseline)
            self.assertNotIn("macOS Chrome passed", str(output.call_args_list))

    def test_reject_intel_mac_host_and_translation(self):
        import native
        import os
        with patch.dict(os.environ, {"VS67_REPORTS": "fixture"}), \
                patch.object(browser_pair, "workflow_identity", return_value={}), \
                patch.object(browser_pair.platform, "system", return_value="Darwin"), \
                patch.object(browser_pair.platform, "machine", return_value="x86_64"), \
                patch.object(native, "run", return_value="0") as command:
            with self.assertRaisesRegex(RuntimeError, "Apple Silicon"):
                browser_pair.verify_macos()
            os.environ["VS67_REPORTS"] = "fixture"
            command.return_value = "1"
            with self.assertRaisesRegex(RuntimeError, "Rosetta"):
                browser_pair.verify_macos()

    def test_legacy_and_mixed(self):
        legacy = dict(suite="Vetorim web", expected=383, passed=383, ok=True, results=[
            dict(name=name, expected=count, ok=True, verdict=f"pass-{count}")
            for name, count in web.W4_COUNTS.items()
        ])
        self.assertEqual(len(legacy["results"]), 22)
        self.assertEqual(web.check_report(legacy), [])
        for report, other in [(legacy, self.report), (self.report, legacy)]:
            with self.assertRaises(ValueError):
                web.check_report({**report, "suite": other["suite"]})
            mixed = copy.deepcopy(report)
            mixed["results"][0] = other["results"][0]
            with self.assertRaises(ValueError):
                web.check_report(mixed)
        legacy["results"][0].update(ok=False, verdict="Timeout")
        legacy.update(ok=False, passed=370)
        self.assertEqual(web.check_report(legacy), [("flight", "Timeout")])

    def test_w6_compatibility(self):
        previous = dict(suite="Vetorim web W6", expected=464, passed=464, ok=True,
                        results=self.report["results"][:24])
        self.assertEqual(web.check_report(previous), [])
        for report, suite in [(previous, "Vetorim web W7"), (previous, "Vetorim web"),
                              (self.report, "Vetorim web W6"), (self.report, [])]:
            with self.assertRaises(ValueError):
                web.check_report({**report, "suite": suite})
        wrong = copy.deepcopy(self.report)
        wrong["results"][-1].update(expected=28, verdict="pass-28")
        wrong.update(expected=652, passed=652)
        with self.assertRaises(ValueError):
            web.check_report(wrong)

    def test_controls_segments(self):
        def rows(suffix):
            return web.replay_rows((web.ROOT / f"examples/controls{suffix}.replay").read_text(encoding="utf-8"))
        logic = rows("")
        self.assertEqual(web.page_replay("controls", logic),
                         logic + [["restart"]] + rows("-state") + [["restart"]] + rows("-pixels"))

    def test_inconsistent(self):
        for key, value in [("passed", 463), ("expected", 670.0), ("ok", 1),
                           ("suite", "other"), ("extra", 1), ("results", None)]:
            with self.assertRaises(ValueError):
                web.check_report({**self.report, key: value})
        for key, value in [("name", "orbit"), ("ok", 1), ("expected", 19.0),
                           ("verdict", "pass-019"), ("verdict", None), ("extra", False)]:
            data = copy.deepcopy(self.report)
            data["results"][0][key] = value
            with self.assertRaises(ValueError):
                web.check_report(data)
        rows = self.report["results"]
        for bad in [rows[:-1], rows + rows[:1], rows[::-1], [rows[1], *rows[1:]]]:
            with self.assertRaises(ValueError):
                web.check_report({**self.report, "results": bad})

    def test_command(self):
        def verify(data, code):
            file.write_bytes(data)
            result = subprocess.run([sys.executable, "-B", web.__file__, "--report", file],
                                    capture_output=True, cwd=folder, timeout=5)
            self.assertEqual(result.returncode, code, result)
            self.assertEqual(file.read_bytes(), data)
            self.assertEqual(list(Path(folder).iterdir()), [file])
            self.assertFalse(result.stderr)
            return result.stdout

        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "local report.json"
            valid = json.dumps(self.report).encode()
            self.assertIn(b"670/670", verify(valid, 0))
            for bad in [b"{}", valid[:-1], b"\xff", b"[" * 2000,
                        b" " * web.REPORT_LIMIT + valid,
                        valid.replace(b'"ok": true', b'"ok": false, "ok": true', 1),
                        valid.replace(b'"name": "flight"', b'"name": "bad", "name": "flight"')]:
                self.assertIn(b"Invalid report", verify(bad, 2))
            self.report["results"][0].update(ok=False, verdict="failed Replay line 5\n\x1b[2J")
            self.report.update(ok=False, passed=651)
            output = verify(json.dumps(self.report).encode(), 1)
            self.assertIn(b"651/670", output)
            self.assertIn(b"Replay line 5", output)
            self.assertNotIn(b"\x1b", output)


if __name__ == "__main__":
    unittest.main()
