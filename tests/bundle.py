"""Verify the native folder produced by the local Player. No GUI or publication."""
from pathlib import Path
import os
import platform
import shutil
import tempfile

from clean import ROOT, execute


def verify(player, work):
    launcher = "Play.exe" if os.name == "nt" else "Play"
    examples = ROOT / "examples"
    rejected = work / "rejected"
    bad = work / "invalid.vplay"
    bad.write_bytes((examples / "fireflies.json").read_bytes())
    for source in [bad, examples / "fireflies.json", work / "missing.vplay"]:
        execute(work, player, "--bundle", source, rejected, expected=1)
        if rejected.exists():
            raise RuntimeError("Invalid input created an output folder")
    # A misleading sidecar in the working directory must never win.
    (work / "project.vplay").write_bytes(b"invalid")
    for name, count in [("fireflies", 14), ("orbit", 9)]:
        project = examples / f"{name}.vplay"
        replay = examples / f"{name}.replay"
        folder = work / f"{name} package"
        execute(work, player, "--bundle", project, folder)
        if {p.name for p in folder.iterdir()} != {launcher, "project.vplay"}:
            raise RuntimeError("Unexpected bundle contents")
        if not os.access(folder / launcher, os.X_OK):
            raise RuntimeError("New launcher is not executable")
        before = (folder / "project.vplay").read_bytes()
        execute(work, player, "--bundle", examples / "lake.vplay", folder, expected=1)
        if (folder / "project.vplay").read_bytes() != before:
            raise RuntimeError("An existing package was modified")
        relocated = work / f"moved {name}"
        relocated.mkdir()
        binary = Path(shutil.copy(folder / launcher, relocated / launcher))
        execute(work, binary, "--replay", replay, expected=1)
        shutil.copyfile(folder / "project.vplay", relocated / "project.vplay")
        report = execute(work, binary, "--replay", replay)
        if report != f"Replay passed: {count} assertions":
            raise RuntimeError(f"Unexpected result: {report}")
        override = execute(work, binary, "--replay", examples / "duet.vplay", examples / "duet.replay")
        if override != "Replay passed: 8 assertions":
            raise RuntimeError("Explicit scene override failed")
        print(name, report, "Explicit override passed.")


if __name__ == "__main__":
    if platform.system() not in ("Windows", "Linux", "Darwin"):
        raise SystemExit("Bundle checks require Windows, Linux or macOS")
    player_name = "vetorim-player.exe" if os.name == "nt" else "vetorim-player"
    with tempfile.TemporaryDirectory(prefix="vetorim-bundles-") as directory:
        verify(ROOT / "target/debug" / player_name, Path(directory))
