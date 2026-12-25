"""Fast packaging checks without compilation or host changes."""
import io
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import zipfile

import source_kit as kit


class SourceTests(unittest.TestCase):
    def test_names(self):
        for bad in ("../draft.json", "a//b", "a/.", "/root", "C:/temp", "x:stream", "dir/x.",
                    "a/CON.txt", "dir\\other", ""):
            self.assertFalse(kit.safe_name(bad), bad)
        self.assertEqual(sum(n.endswith("/Cargo.toml") for n in kit.names()), 15)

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
