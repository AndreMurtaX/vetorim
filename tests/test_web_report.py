"""Validate W4, W6 and W7 files offline, including malformed and inconsistent reports."""
import copy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import web
import templates
from unittest.mock import patch


class ReportTests(unittest.TestCase):
    def setUp(self):
        self.report = dict(suite="Vetorim web W7", expected=670, passed=670, ok=True, results=[
            dict(name=name, expected=web.page_count(name), ok=True,
                 verdict=f"pass-{web.page_count(name)}") for name in web.CASES
        ])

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
