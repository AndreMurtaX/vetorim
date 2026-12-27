"""Offline checks for the Ubuntu runner. No SSH connection or model call."""
import contextlib
import io
import hashlib
import json
from pathlib import Path
import shlex
from subprocess import CompletedProcess
import sys
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import ubuntu


def report():
    return dict(version=1, inputs_sha256="current", host=ubuntu.HOST, quick_tests=400,
                os=dict(system="Linux", distribution="ubuntu", version="26.04"),
                graphics=None, visible_interaction="unverified", replays=ubuntu.native.EXPECTED)


class UbuntuTests(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        self.args = SimpleNamespace(host="test-host", mac_host=None, mac_only=False, metal=False, mac_kit=False, run=True, fetch=False, codex=False)

    def run_check(self, results, fingerprints=None):
        with patch.object(ubuntu, "TARGET", self.folder), patch.object(
                ubuntu.native, "fingerprint", side_effect=fingerprints or ["current"] * 3), patch.object(
                ubuntu.source_kit, "snapshot", return_value=(b"payload", {"source": b"data"})), patch.object(
                ubuntu, "remote", side_effect=results) as remote:
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                ubuntu.verify(self.args, lambda step: None)
            return remote

    def test_mac_metal_only(self):
        self.args.mac_host = "test-mac"
        self.args.mac_only = self.args.metal = True
        devices = {p: [dict(device="IntegratedGpu", backend="Metal")]
                   for p, *_ in ubuntu.native.graphics.suites("Darwin", "")}
        mac = dict(report(), host=ubuntu.MAC, os={"system": "Darwin"}, graphics=devices,
                   hidden_appkit=["vetorim-player", "vetorim-studio"])
        with self.assertRaises(ValueError):
            ubuntu.check_report(json.dumps(dict(mac, hidden_appkit=[])), "current", ubuntu.MAC, True)
        remote = self.run_check([CompletedProcess([], 0, json.dumps(mac).encode())])
        self.assertEqual(remote.call_count, 1)
        self.assertEqual(remote.call_args.args[0], "test-mac")
        self.assertEqual(remote.call_args.args[2][1:], ["offline", ubuntu.MAC, "metal"])
        self.args.mac_kit = True
        kit = ubuntu.native.expected_kit()
        enriched = dict(mac, metal_kit=kit)
        remote = self.run_check([CompletedProcess([], 0, json.dumps(enriched).encode())])
        self.assertEqual(remote.call_args.args[2][-1], "metal-kit")
        with self.assertRaises(ValueError):
            ubuntu.check_report(json.dumps(enriched), "current", ubuntu.MAC, True)
        for value in (None, {}, dict(kit, captures=["rush"]), dict(kit, launchers=kit["launchers"][:-1])):
            with self.assertRaises(ValueError):
                ubuntu.check_report(json.dumps(dict(mac, metal_kit=value)), "current", ubuntu.MAC, True, True)
        for value in (None, {}, dict(devices, extra=[]), dict(devices, **{"vetorim-player": []}),
                      dict(devices, **{"vetorim-render": [dict(device="IntegratedGpu", backend="Vulkan")]})):
            with self.assertRaises(ValueError):
                ubuntu.check_report(json.dumps(dict(mac, graphics=value)), "current", ubuntu.MAC, True)

    def test_report(self):
        data = report()
        self.assertEqual(ubuntu.check_report(json.dumps(data), "current"), data)
        for key, bad in (("version", 2), ("host", "other"), ("inputs_sha256", "old"),
                         ("quick_tests", True), ("quick_tests", 0), ("replays", {}),
                         ("os", {}), ("graphics", {}), ("visible_interaction", "verified")):
            with self.assertRaises(ValueError):
                ubuntu.check_report(json.dumps({**data, key: bad}), "current")

    def test_ssh_options_and_command(self):
        for script in (ubuntu.REMOTE, ubuntu.ADVISOR):
            compile(script, "<remote>", "exec")
            with patch.object(ubuntu.subprocess, "run") as run:
                ubuntu.remote("test-host", script, ["a", "b"], b"binary", 10)
                argv = run.call_args.args[0]
                self.assertIn("StrictHostKeyChecking=yes", argv)
                self.assertIn("BatchMode=yes", argv)
                self.assertIn("ForwardAgent=no", argv)
                outer = shlex.split(argv[-1])
                self.assertEqual(outer[:2], ["bash", "-lc"])
                self.assertEqual(shlex.split(outer[2]), ["exec", "python3", "-I", "-c", script, "a", "b"])
                self.assertEqual(run.call_args.kwargs["input"], b"binary")
        with self.assertRaises(ValueError):
            ubuntu.remote("-oProxyCommand", "", [], b"", 2)

    def test_bad_archive_before_extraction(self):
        result = ubuntu.subprocess.run([sys.executable, "-I", "-c", ubuntu.REMOTE, "bad", "offline"],
                                       input=b"not a zip", capture_output=True, timeout=5)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"Archive checksum mismatch", result.stderr)

    def test_remote_runner_in_isolated_fixture(self):
        self.exercise_runner(ubuntu.HOST, [], [])
        self.exercise_runner(ubuntu.MAC, ["metal"], ["--graphics"])
        self.exercise_runner(ubuntu.MAC, ["metal-kit"], ["--graphics", "--mac-kit"])

    def exercise_runner(self, host, modes, expected):
        payload = io.BytesIO()
        import zipfile
        with zipfile.ZipFile(payload, "w") as archive:
            archive.writestr("vetorim/tests/native.py", "fixture")
        data = payload.getvalue()
        digest = hashlib.sha256(data).hexdigest()

        def simulate(argv, **kwargs):
            root = kwargs["cwd"]
            self.assertEqual(argv[2:], ["tests/native.py", "target/host.json", *expected])
            self.assertEqual((root / argv[2]).read_text(), "fixture")
            with patch.object(ubuntu.native, "TARGET", root / "target"):
                ubuntu.native.validate_path(root / argv[3])
            (root / "target").mkdir()
            (root / "target/host.json").write_text(json.dumps(report()))
            return CompletedProcess([], 0, b"", b"")

        output = io.StringIO()
        with patch.object(Path, "home", return_value=self.folder), patch.dict(ubuntu.os.environ), \
                patch("platform.system", return_value="Darwin" if host == ubuntu.MAC else "Linux"), \
                patch("platform.machine", return_value="arm64" if host == ubuntu.MAC else "x86_64"), \
                patch("platform.freedesktop_os_release", return_value={"ID": "ubuntu"}, create=True), \
                patch.object(sys, "argv", ["-c", digest, "offline", host, *modes]), \
                patch.object(sys, "stdin", SimpleNamespace(buffer=io.BytesIO(data))), \
                patch.object(ubuntu.subprocess, "run", side_effect=simulate), \
                contextlib.redirect_stdout(output), contextlib.redirect_stderr(io.StringIO()):
            exec(ubuntu.REMOTE, {})
        self.assertEqual(json.loads(output.getvalue()), report())
        self.assertFalse(list(self.folder.iterdir()))

    def test_only_verified_reports(self):
        ok = CompletedProcess([], 0, json.dumps(report()).encode())
        with self.assertRaises(RuntimeError):
            self.run_check([CompletedProcess([], 255, b"")])
        with self.assertRaises(RuntimeError):
            self.run_check([ok], ["current", "current", "stale"])
        self.assertFalse(list(self.folder.iterdir()))
        remote = self.run_check([ok])
        self.assertEqual(remote.call_count, 1)
        self.assertEqual(remote.call_args.args[2], [hashlib.sha256(b"payload").hexdigest(), "offline", ubuntu.HOST])
        self.assertEqual(len(list(self.folder.glob("*.json"))), 1)

    def test_optional_summary_is_separate(self):
        self.args.codex = True
        self.args.fetch = True
        remote = self.run_check([CompletedProcess([], 0, json.dumps(report()).encode()),
                                 CompletedProcess([], 1, b"")])
        self.assertEqual(remote.call_count, 2)
        self.assertEqual(remote.call_args_list[0].args[2][1:], ["fetch", ubuntu.HOST])
        self.assertNotIn(b"current", remote.call_args.args[3])
        self.assertIn("read-only", remote.call_args.args[1])
        self.assertEqual(len(list(self.folder.glob("*.json"))), 1)
        with self.assertRaises(RuntimeError):
            self.run_check([CompletedProcess([], 1, b'{"failed":["test::broken"]}'),
                            CompletedProcess([], 0, b"passed")])
        self.assertEqual(len(list(self.folder.glob("*.json"))), 1)
        self.assertEqual(len(list(self.folder.glob("*.txt"))), 1)

    def test_parallel_hosts_keep_separate_evidence(self):
        self.args.mac_host = "test-mac"
        self.args.codex = True
        mac = dict(report(), host=ubuntu.MAC, os={"system": "Darwin", "version": "27"})
        with self.assertRaises(ValueError):
            ubuntu.check_report(json.dumps(mac), "current")
        with self.assertRaises(ValueError):
            ubuntu.check_report(json.dumps(report()), "current", ubuntu.MAC)

        def simulate(alias, script, args, payload, timeout):
            if script == ubuntu.ADVISOR:
                self.assertEqual(alias, "test-host")
                return CompletedProcess([], 0, b"Summary")
            self.assertEqual(payload, b"payload")
            self.assertEqual(args[-1], ubuntu.MAC if alias == "test-mac" else ubuntu.HOST)
            data = mac if alias == "test-mac" else report()
            return CompletedProcess([], 0, json.dumps(data).encode())

        remote = self.run_check(simulate, ["current"] * 4)
        self.assertEqual(remote.call_count, 3)
        self.assertEqual(len(list(self.folder.glob("*.json"))), 2)

        def fail_linux(alias, *params):
            if alias == "test-host":
                return CompletedProcess([], 255, b"")
            return simulate(alias, *params)

        with self.assertRaises(RuntimeError):
            self.run_check(fail_linux)
        self.assertEqual(len(list(self.folder.glob("macos-*.json"))), 2)
        self.assertEqual(len(list(self.folder.glob("ubuntu-*.json"))), 1)

    def test_preview_does_not_connect(self):
        self.args.run = False
        self.assertEqual(self.run_check([]).call_count, 0)


if __name__ == "__main__":
    unittest.main()
