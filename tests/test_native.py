"""Offline checks for the native report contract."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import native

HOST = "x86_64-pc-windows-msvc"
RUST = "host: " + HOST + "\nrelease: 1.99.1\n"
EMPTY = ("running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; "
         "0 measured; 0 filtered out; finished in 0.00s\n\n")
TESTS = "running 7 tests\n" + "".join(f"test {name} ... ok\n" for name in (
    "recipe::tests::controls_preview_replay", "recipe::tests::scoreboard_preview_replay",
    "recipe::tests::tandem_preview_replay", "recipe::tests::crosswind_preview_replay",
    "recovery::tests::linux_source_browser", "browser::inline_rgb_controls",
    "rename::native_rename_dialog")) + "test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s\n" + EMPTY * 15
REPLAYS = RUST + "".join(f"{name}: Replay passed: {n} assertions\n" for name, n in native.EXPECTED.items())
REPLAYS += "Native Studio, CLI and Player passed in headless mode. No GPU or window was required.\n"


class NativeTests(unittest.TestCase):
    def test_native_host(self):
        for (system, machine), host in native.HOSTS.items():
            output = "host: " + host
            self.assertEqual(native.native_host(system, machine, output, output), host)
            for bad in ("", "host: other", output + "\n" + output):
                with self.assertRaises(RuntimeError):
                    native.native_host(system, machine, output, bad)
        with self.assertRaises(RuntimeError):
            native.native_host("Linux", "x86_64", RUST, RUST)

    def test_exact_results(self):
        self.assertEqual(native.quick_tests(TESTS, "Windows"), 7)
        self.assertEqual(sum(native.replay_counts(REPLAYS, HOST).values()), 268)
        for bad in (REPLAYS.replace("ControlsInput: Replay passed: 18 assertions\n", ""),
                    REPLAYS.replace("Starlock: Replay passed: 29", "Starlock: Replay passed: 28"),
                    REPLAYS.replace("ControlsInput:", "Controls:"),
                    REPLAYS[:-15], REPLAYS.replace("13 assertions", "14 assertions"),
                    REPLAYS.replace("Rush:", "Trio:"), "Rush: Replay passed: 18 assertions\n" + REPLAYS):
            with self.assertRaises(RuntimeError):
                native.replay_counts(bad, HOST)
        for bad in (TESTS.replace("controls_preview_replay", "missing_controls"),
                    TESTS.replace("scoreboard_preview_replay", "missing_scoreboard"),
                    TESTS.replace("... ok", "... ignored"), TESTS.replace("7 passed", "4 passed"),
                    TESTS[:-len(EMPTY)], TESTS + EMPTY, TESTS.split(" 0 ignored;")[0],
                    TESTS.replace("0 filtered", "183 filtered"), TESTS.rstrip()[:-1],
                    TESTS.replace("running 7", "running 4")):
            with self.assertRaises(RuntimeError):
                native.quick_tests(bad, "Windows")
        with self.assertRaises(RuntimeError):
            native.quick_tests(TESTS, "Linux")

    def test_cli_reserved_paths(self):
        with TemporaryDirectory() as folder, patch("native.TARGET", Path(folder)), \
             patch("native.activity") as activity:
            for task in native.TASKS:
                path = Path(folder) / (task + ".json")
                for existing in (False, True):
                    if existing:
                        path.write_bytes(b"keep")
                    with self.assertRaisesRegex(ValueError, "Reserved"):
                        native.main([str(path)])
                    activity.assert_not_called()
                    self.assertEqual(path.exists(), existing)
                    if existing:
                        self.assertEqual(path.read_bytes(), b"keep")

    def test_translated_kit(self):
        with patch.object(native.preview.sys, "platform", "darwin"), patch.object(
                native.preview.subprocess, "check_output", return_value="1"):
            with self.assertRaisesRegex(RuntimeError, "Rosetta"):
                native.preview.native_layout("darwin", "host: x86_64-apple-darwin", "x86_64", True)

    def test_metal_kit(self):
        import json
        kit = native.expected_kit()
        self.assertEqual((len(kit["launchers"]), kit["captures"]), (20, ["rewind", "rush"]))
        marker = "Metal kit verified: " + json.dumps(kit)
        self.assertEqual(native.kit_results(marker), kit)
        for bad in ("", marker + "\n" + marker, marker.replace("rush", "rewind"), marker[:-1]):
            with self.assertRaises(RuntimeError):
                native.kit_results(bad)
        line = "Pixel checks: Apple M IntegratedGpu Metal"
        for host in ("aarch64-apple-darwin", "x86_64-apple-darwin"):
            self.assertEqual(native.preview.adapter_line(line, host), line)
            for bad in ("", line + "\n" + line, line.replace("Metal", "Vulkan"),
                        line.replace("IntegratedGpu", "Cpu"), line + " extra"):
                with self.assertRaises(RuntimeError):
                    native.preview.adapter_line(bad, host)

    def test_metal(self):
        host = "aarch64-apple-darwin"
        checks = native.graphics.suites("Darwin", "")
        text = "host: " + host + "\n"
        for _, _, names, prefix in checks:
            text += "".join(f"test {name} ... ok\n" for name in names)
            text += prefix + " Apple IntegratedGpu Metal\n"
        text += "Hidden AppKit passed: vetorim-player\nHidden AppKit passed: vetorim-studio\n"
        text += "Native graphics checks passed."
        self.assertEqual(len(native.graphics_results(text, checks, host)), 3)
        for bad in (text.replace("Metal", "Vulkan", 1), text.replace("IntegratedGpu", "Cpu"),
                    text.replace("gpu::stage_pixels", "other"), text + "\nAdapter: unknown",
                    text.replace("Hidden AppKit passed: vetorim-studio", ""),
                    text + "\nHidden AppKit passed: vetorim-player", text.replace(host, HOST)):
            with self.assertRaises(RuntimeError):
                native.graphics_results(bad, checks, host)

    def test_graphics(self):
        checks = [("render", "--lib", {"gpu::cached_stage"}, "Adapter:")]
        text = RUST + "test gpu::cached_stage ... ok\nAdapter: device Cpu Vulkan\nNative graphics checks passed."
        result = native.graphics_results(text, checks, HOST)
        self.assertEqual(result["render"], [{"device": "Cpu", "backend": "Vulkan"}])
        with self.assertRaises(RuntimeError):
            native.graphics_results(text.replace("Cpu Vulkan", "unknown"), checks, HOST)

    def test_reject_changed_sources_and_collision(self):
        with TemporaryDirectory() as folder:
            path = Path(folder) / "report.json"
            with patch("native.run", side_effect=[RUST, RUST, TESTS, REPLAYS]), \
                 patch("native.platform.system", return_value="Windows"), \
                 patch("native.architecture", return_value="AMD64"), \
                 patch("native.fingerprint", side_effect=["one", "two"]):
                with self.assertRaisesRegex(RuntimeError, "changed"):
                    native.verify(path, False, lambda _: None)
            self.assertFalse(path.exists())
            path.write_bytes(b"keep")
            with self.assertRaises(ValueError):
                native.verify(path, False, lambda _: None)
            self.assertEqual(path.read_bytes(), b"keep")


if __name__ == "__main__":
    unittest.main()
