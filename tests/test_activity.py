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
