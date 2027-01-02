"""Offline checks for the physical Mac verifier."""
import contextlib
import io
import json
from pathlib import Path
from subprocess import CompletedProcess
import tempfile
import unittest
from unittest.mock import patch

import mac_mini as mac


class MacTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.path = Path(temp.name)
        devices = {p: [dict(device="IntegratedGpu", backend="Metal")]
                   for p, *_ in mac.native.graphics.suites("Darwin", "")}
        native = dict(version=1, inputs_sha256="current", host=mac.HOST, quick_tests=400,
                      os=dict(system="Darwin"), graphics=devices, visible_interaction="unverified",
                      replays=mac.native.EXPECTED, hidden_appkit=list(mac.native.graphics.APPKIT),
                      metal_kit=mac.native.expected_kit())
        self.result = dict(host=mac.HOST, inputs_sha256="current", native=native,
                           checks=dict(native=True, ember=True, gallery=True, chrome=True, safari=True))

    def verify(self, count=1, code=0):
        line = b"VETORIM_MAC_RESULT " + json.dumps(self.result).encode() + b"\n"
        with patch.object(mac, "TARGET", self.path), patch.object(
                mac.source_kit, "snapshot", return_value=(b"zip", {})), patch.object(
                mac.native, "fingerprint", return_value="current"), patch.object(
                mac.ubuntu, "remote", return_value=CompletedProcess([], code, line * count)) as run, \
                contextlib.redirect_stdout(io.StringIO()):
            mac.remote("test-mac")
            self.assertEqual(run.call_args.args[2][-1], mac.HOST)
            self.assertEqual(run.call_args.args[3], b"zip")

    def test_complete(self):
        self.verify()
        self.assertEqual(json.loads(next(self.path.glob("*/result.json")).read_bytes()), self.result)

    def test_missing_duplicate_and_failure(self):
        for count, code in [(0, 0), (2, 0), (1, 1)]:
            with self.assertRaises(RuntimeError):
                self.verify(count, code)
            self.assertFalse(list(self.path.glob("*/result.json")))
        self.assertTrue(any(b"SSH exit 1" in p.read_bytes() for p in self.path.glob("*/session.log")))

    def test_failed_safari(self):
        self.result["checks"]["safari"] = False
        with self.assertRaises(RuntimeError):
            self.verify()

    def test_wrong_metal_and_source(self):
        self.result["native"]["graphics"] = {}
        with self.assertRaises(ValueError):
            self.verify()
        self.result["inputs_sha256"] = "stale"
        with self.assertRaises(RuntimeError):
            self.verify()

        self.assertFalse(list(self.path.glob("*/result.json")))

    def test_alias(self):
        for value in ("-p22", "host name", "user@host"):
            with self.assertRaises(ValueError):
                mac.remote(value)


if __name__ == "__main__":
    unittest.main()
