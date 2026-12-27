"""Check five authoring workflows with staged examples and freshly built tools."""
from pathlib import Path
import tempfile

import clean
import web

# Each tuple identifies the drawing, controller/replay stem and expected checks.
CASES = {
    "Script": [("flight", "fractional", 8), ("flight", "flight-crew", 20),
               ("flight", "scaled-steps", 19), ("flight", "path-sum", 19),
               ("flight", "shuttle", 20), ("flight", "launch-state", 19)],
    "Display": [("flight", "pivot", 22), ("flight", "fade", 14)],
    "Drawing": [("harbor", "harbor", 9), ("prism", "prism", 6),
                ("glass", "glass", 9), ("vane", "vane", 13),
                ("marquee", "marquee", 11), ("lamps", "lamps", 18)],
    "Timeline": [("swell", "swell", 12), ("duplex", "duplex", 21),
                 ("pulse", "pulse", 11), ("rotor", "rotor", 20),
                 ("flight", "daybreak", 22), ("outpost", "outpost", 26)],
    "Components": [(name, name, count) for name, count in (
        ("switchboard", 9), ("manifest", 15), ("overlays", 20), ("presets", 22),
        ("weatherdesk", 21), ("mixer", 19), ("lagoon", 10), ("airlock", 7),
        ("scanline", 19))],
}


def verify(work):
    examples, studio, cli, player = clean.verify(work)
    total = 0
    for area, projects in CASES.items():
        for drawing, name, count in projects:
            scene = examples / f"{drawing}.json"
            script = examples / f"{name}.vts"
            replay = examples / f"{name}.replay"
            project = work / f"{name}.vproj"
            release = work / f"{name}-release"
            before = scene.read_bytes(), script.read_bytes()
            clean.execute(work, cli, "check", scene, "--script", script)
            clean.execute(work, studio, "--project", scene, script, project)
            clean.execute(work, cli, "export", project, release)
            if before != (scene.read_bytes(), script.read_bytes()):
                raise RuntimeError(f"Changed input for {name}")
            result = clean.execute(release, player, "--replay", "project.vplay", replay)
            if result != f"Replay passed: {count} assertions":
                raise RuntimeError(f"{name} returned {result}")
            web.check_node(Path("node"), release / "Web",
                           web.replay_rows(replay.read_text(encoding="utf-8")), count)
            total += count
        print(f"{area} passed {len(projects)} staged projects", flush=True)
    print(f"{total} behavior checks per host (Player and simulated web)")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="vetorim-workflows-", dir=clean.build_parent()) as folder:
        verify(Path(folder))
