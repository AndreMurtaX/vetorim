"""Probe the dashboard from a separate interpreter, including abrupt exit."""
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from activity import activity, status_line


class Reports(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def child(self, script):
        return subprocess.check_output(
            [sys.executable, "-B", "-c",
             "from activity import *; root = Path(sys.argv[1])\n" + script, str(self.root)],
            text=True, timeout=5, cwd=Path(__file__).parent)

    def test_live_summary(self):
        import status
        def summary():
            return status.worker_summary([status_line(task, self.root) for task in status.TASKS])

        idle = "No local check or packaging job confirmed running."
        self.assertEqual(summary(), idle)
        with activity("validation", self.root) as update:
            update("RUNNING LOCALLY")
            with activity("native", self.root):
                self.assertEqual(summary(), "Confirmed local work | Workspace checks, Native checks")
            self.assertEqual(summary(), "Confirmed local work | Workspace checks")
        self.assertEqual(summary(), idle)
        self.child('with activity("source-kit", root): os._exit(0)')
        (self.root / "native.json").write_text("broken", encoding="utf-8")
        self.assertEqual(summary(), idle)

    def test_independent_workers(self):
        with activity("validation", self.root) as update:
            update("Clippy")
            with activity("source-kit", self.root):
                with self.assertRaises(RuntimeError):
                    with activity("validation", self.root):
                        self.fail("duplicate worker")
                lines = self.child("for task in TASKS: print(status_line(task, root))")
                self.assertEqual(lines.count("RUNNING LOCALLY"), 2)
                self.assertIn("RUNNING LOCALLY | Clippy", lines)
                self.assertIn("Authoring kit | no recorded run", lines)
        self.assertIn("passed | Clippy", status_line("validation", self.root))

    def test_abrupt_exit(self):
        self.child('with activity("source-kit", root): os._exit(0)')
        self.assertIn("no confirmed active worker", status_line("source-kit", self.root))

    def test_errors(self):
        for error, state in [(SystemExit, "failed"), (KeyboardInterrupt, "interrupted")]:
            with self.assertRaises(error):
                with activity("preview-kit", self.root):
                    raise error(str(self.root))
            self.assertIn(state, status_line("preview-kit", self.root))
            self.assertNotIn("tmp", (self.root / "preview-kit.json").read_text())

    def test_preview_paths(self):
        from unittest.mock import patch
        from status import preview_paths
        summary = "Latest approved Windows kit — target/VetorimPreview-P29/START.md.  "
        target = self.root / "target"
        kit = target / "VetorimPreview-P29"
        newer = target / "VetorimPreview-P99"
        members = ["FlightStudio.cmd", "vetorim-studio.exe", "examples/flight.json"]
        corrected = target / "VetorimPreview-P35b"
        invalid = target / "VetorimPreview-P29x"
        current = target / ("VS136-" + "0123456789abcdef" * 2)
        for directory in (newer, corrected, invalid, kit, current):
            (directory / "examples").mkdir(parents=True)
            for member in members:
                (directory / member).write_bytes(b"fixture")
            if directory == newer:
                self.assertIn("unavailable", preview_paths(self.root, summary))
        result = preview_paths(self.root, summary)
        for member in members[:2]:
            self.assertIn(str(kit / member), result)
        self.assertNotIn("P99", result)
        marker = summary.replace(kit.name, current.name)
        self.assertIn(str(current / members[0]), preview_paths(self.root, marker))
        self.assertIn("unavailable", preview_paths(self.root, marker + "\n" + summary))
        for bad_name in (current.name[:-1], current.name + "0", current.name.upper(),
                         current.name.replace("136", "0"), current.name[:-1] + "g"):
            with patch.object(Path, "lstat", side_effect=AssertionError("Invalid kit reached disk")):
                self.assertIn("unavailable", preview_paths(self.root, marker.replace(current.name, bad_name)))
        result = preview_paths(self.root, summary.replace("P29", "P35b"))
        for member in members[:2]:
            self.assertIn(str(corrected / member), result)
        for bad in ("", summary + "\n" + summary, summary.replace("P29", "P29/../VetorimPreview-P99"),
                    summary.replace("P29", "P29x"), summary.replace("P29", "P0")):
            self.assertIn("unavailable", preview_paths(self.root, bad))
        for member in members:
            path = kit / member
            path.write_bytes(b"")
            self.assertIn("unavailable", preview_paths(self.root, summary))
            path.write_bytes(b"fixture")
        with patch("status.stat.S_ISLNK", return_value=True):
            self.assertIn("unavailable", preview_paths(self.root, summary))
        with patch.object(Path, "lstat", side_effect=PermissionError):
            self.assertIn("unavailable", preview_paths(self.root, summary))

    def test_dashboard_error(self):
        import status
        from unittest.mock import patch
        from contextlib import redirect_stdout
        from io import StringIO
        output = StringIO()
        with patch.object(status, "show", side_effect=OSError("C:/private")), redirect_stdout(output):
            status.show_safely()
        self.assertIn("unavailable", output.getvalue())
        self.assertNotIn("private", output.getvalue())
        self.assertEqual(status.studio_binary("win32").name, "vetorim-studio.exe")
        self.assertEqual(status.studio_binary("linux").name, "vetorim-studio")

    def test_invalid_report(self):
        for data in ['[]', '{', '{"step":"C:/private","state":"passed"}']:
            (self.root / "validation.json").write_text(data)
            self.assertIn("report unavailable", status_line("validation", self.root))


if __name__ == "__main__":
    unittest.main()
