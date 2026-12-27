"""Fast packaging checks without compilation or host changes."""
import io
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import source_kit as kit


class SourceTests(unittest.TestCase):
    @unittest.skipUnless(sys.platform == "win32", "Windows batch launcher")
    def test_flight_launcher(self):
        import os
        import subprocess
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / "Flight ! & test"
            (root / "examples").mkdir(parents=True)
            launcher = root / "FlightStudio.cmd"
            launcher.write_bytes((kit.ROOT / launcher.name).read_bytes())
            (root / "cargo.cmd").write_text(
                '@echo off\nif not exist "examples\\flight.json" exit /b 90\n'
                'echo ARGS %*\nexit /b %PROBE_RESULT%\n', encoding="ascii")
            def run(code):
                return subprocess.run(
                    f'"{os.environ["COMSPEC"]}" /d /v:off /s /c ""Flight ! & test\\FlightStudio.cmd" ignored"',
                    cwd=directory, env=dict(os.environ, PATH=str(root), PROBE_RESULT=str(code)),
                    stdin=subprocess.DEVNULL, capture_output=True, timeout=5)
            missing = run(0)
            self.assertEqual(missing.returncode, 1, missing)
            self.assertIn(b"Missing examples", missing.stdout, missing)
            self.assertNotIn(b"ARGS", missing.stdout)
            (root / "examples/flight.json").write_text("{}", encoding="ascii")
            for code in (0, 37):
                result = run(code)
                self.assertEqual(result.returncode, code, result)
                self.assertIn(b'ARGS run --locked --offline -p vetorim-studio -- "examples\\flight.json"',
                              result.stdout.splitlines())
                self.assertEqual(b"exited with code" in result.stdout, code != 0)

    def test_names(self):
        for bad in ("../draft.json", "a//b", "a/.", "/root", "C:/temp", "x:stream", "dir/x.",
                    "a/CON.txt", "dir\\other", ""):
            self.assertFalse(kit.safe_name(bad), bad)
        self.assertEqual(sum(n.endswith("/Cargo.toml") for n in kit.names()), 15)
        self.assertIn("docs/author-kit-macos.md", kit.names())
        self.assertIn("docs/workflows.md", kit.names())
        self.assertIn("tests/workflows.py", kit.names())
        self.assertIn("FlightStudio.cmd", kit.names())
        self.assertIn("tests/FlightStudio.cmd", kit.names())
        for path in ("BrowserCheck.cmd", "StarlockStudio.cmd", "TidepostStudio.cmd", "tests/templates.py",
                     "tests/gallery.py", "tests/gallery.html", "tests/check_gallery.py",
                     "examples/grid-step.vts", "docs/rag/vetorim-v1.jsonl"):
            self.assertIn(path, kit.names())

    def test_inventory(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            for name in ("README.md", ".env", "draft-1.json", "test.exe"):
                (root / name).write_bytes(b"fixture")
            with patch.object(kit, "names", return_value=["README.md"]):
                payload, files = kit.snapshot(root)
                self.assertEqual(files, {"vetorim/README.md": b"fixture"})
                self.assertEqual(payload, kit.snapshot(root)[0])
                with patch.object(kit.stat, "S_ISLNK", return_value=True):
                    with self.assertRaises(ValueError):
                        kit.snapshot(root)
            dest = root / "test.zip"
            dest.write_bytes(b"existing")
            for path in (dest, root / "bad.txt"):
                with self.assertRaises(ValueError):
                    kit.build(path)
            self.assertEqual(dest.read_bytes(), b"existing")
            for entry in ("../outside", "vetorim/README.md"):
                data = io.BytesIO()
                with zipfile.ZipFile(data, "w") as archive:
                    archive.writestr(entry, b"changed")
                with self.assertRaises(ValueError):
                    kit.extract_checked(data.getvalue(), files, root / "check")
            self.assertFalse((root / "outside").exists())


if __name__ == "__main__":
    unittest.main()
