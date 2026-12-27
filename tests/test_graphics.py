"""Failure cases for the native graphics runner without any device access."""
import subprocess
import unittest
from unittest.mock import patch

import graphics


class GraphicsTests(unittest.TestCase):
    def test_host(self):
        for system in ("FreeBSD", "Linux"):
            with self.assertRaises(RuntimeError):
                graphics.suites(system, "")
        self.assertIn("linux::tests::hidden_studio_window", graphics.suites("Linux", ":0")[0][2])
        self.assertIn("tests::capture_stage", graphics.suites("Windows", "")[2][2])
        self.assertEqual(graphics.suites("Linux", ":0")[2], ("vetorim-studio", "--bins", {"tests::capture_stage", "browser::inline_rgb_export_pixels"}, "Studio adapter:"))
        self.assertIn("desktop::native_menu_dispatch", graphics.suites("Windows", "")[0][2])

    def test_require_real_results(self):
        required = {"gpu::stage_pixels"}
        valid = "test gpu::stage_pixels ... ok\nAdapter: software Cpu Vulkan\n"
        graphics.verify(valid, required, "Adapter:")
        for report in ("running 0 tests\nAdapter: Cpu", valid.replace("ok", "ignored"),
                       valid.replace("pixels", "pixels_extra"), valid.splitlines()[0],
                       valid.replace("Adapter:", "Pixel checks:")):
            with self.assertRaises(RuntimeError):
                graphics.verify(report, required, "Adapter:")

    def test_failed_process(self):
        with patch("graphics.subprocess.run", return_value=subprocess.CompletedProcess(
                ["cargo"], 1, stdout="")):
            with self.assertRaises(subprocess.CalledProcessError):
                graphics.run("cargo")


if __name__ == "__main__":
    unittest.main()
