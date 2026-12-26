"""Static offline catalog for the portable authoring kit."""
import hashlib
from pathlib import Path
from string import Template

from clean import execute

# Player frames from the approved P38 projects.
FRAMES = {
    "Starlock": "ec9b9aed01cac91a812b4efb32dbbecb67cfad5a017ed1e4468cd3c3fc7abfb0",
    "Tidepost": "65ac94fa404688dcabd694d98c257b856a96c402b1acbbd7b4e6661fffa226e9",
    "Sunvault": "44694c2712c3d3c1602c30ddf3ba57f7e4263b5c6d6ee56720b2daa572f4a6b0",
    "Controls": "dc7338fed120f77a746c4e81d7256b77274c7cbd14cc0ade4c574613e3ef2e4d",
    "Scoreboard": "03f33f2385e87871e5d3accc8440091a4a38a2c9f698a9ecd93b549d419a32c6",
    "Flight": "3ed928394025ad3355fedc28d67d4af971a77325ae0fa5fb8824314c67d0b3e7",
    "Dispatch": "a99ee4fef4aa8309a2868898cd39b05b836719b994c9a6d0438095d6f63f7385",
    "Hold": "ac7cb03d2fc8fa3155fde69aefb731342062f7e7ff2d1a6384e7ebcaa1e65330",
    "Tickets": "cc94faaaff93645d72ad5d5c757d098177d52609f69277fb6d793d8782cb2252",
    "Boarding": "19f21600eea32b47b0d1ab0bd6d0e1ec8f72af7f35ea28416aa02eb44b8b1429",
    "Capacity": "8334fbd9c54e90499341c5c49a79bd004b1bfbd84a97c2f7ca94ee2ff7af6da1",
    "Airmail": "0e50f6e12fe7cc0a5e588835bf4da3ae9c3be30e280b9cf46a4ff86bd4663ae2",
    "Bonus": "fdf74f178fb0bfd9965ceb04a4664aa8186bebe43ac6c2577a37bc9cbd50b9ca",
}

FEATURES = {
    "Starlock": ("Grid game", "A ship in a maze with a gold station",
                 "Steer with the arrow keys or turquoise buttons. Reach the gold station, click the padlock and collect the star.",
                 "position ship 63 404\nadvance 800"),
    "Tidepost": ("Animation", "A ferry next to a lighthouse at night",
                 "Click the moon or sun to change the sky. Switch the tower light and click the ferry to pause its trip.",
                 "click 742 86\nvisible moon true\nadvance 4500"),
    "Sunvault": ("Puzzle", "Three raised lamps beneath the locked vault",
                 "Match the solid symbols with the switches. Submit on the right, wait for the gate and click the prize.",
                 "click 194 454\nclick 357 454\nclick 520 454\nadvance 200\nposition amberLamp 165 364"),
    "Controls": ("Input", "Playback panel with two stage buttons",
                 "Press Left to pause and Right to resume. Try the amber and green controls inside the stage.",
                 "enabled pausePad true\nadvance 2650"),
    "Scoreboard": ("Scoring", "A balloon under three lit score indicators",
                   "Click the sun twice to light the first three lamps. Click the basket to save the score, then spend points on the balloon.",
                   "click 740 110\nclick 740 110\ncounter points 15\nadvance 3200"),
}
FLIGHTS = {
    "Flight": "Click the balloon and basket independently. Click the sun to restart both tracks.",
    "Dispatch": "Press Right to toggle the balloon and Left to toggle the basket.",
    "Hold": "Stop the balloon with Right and the basket with Left. Click the sun to resume. You have two stops.",
    "Tickets": "Pause with the balloon. Click the sun twice for tickets, then click the balloon to launch.",
    "Boarding": "Click the sun for a ticket. Spend it on the balloon to toggle both tracks.",
    "Capacity": "Click the balloon to stop. Click the basket twice to fill both seats, then click the balloon to depart.",
    "Airmail": "Click the sun for 25 points. The balloon costs a life and 10 points. Click the basket to reset.",
    "Bonus": "Click the sun for increasing rewards. Click the basket to save and reset the bonus, then spend it on the balloon.",
}


def build(work, dest, player, layout):
    projects = set(FEATURES) | set(FLIGHTS)
    if projects != set(FRAMES) or projects != {p.stem for p in dest.glob("*.vproj")}:
        raise RuntimeError("Gallery project mismatch")
    entries = dict(FEATURES)
    for i, (name, hint) in enumerate(FLIGHTS.items()):
        entries[name] = ("Flight study", f"Balloon and basket at {100+i*520} ms", hint,
                         f"position envelope 100 82\nadvance {100+i*520}")
    files = {"index.html"}
    cards = []
    for title, (kind, alt, hint, replay) in entries.items():
        web = f"{title}-Web/index.html"
        project = f"{title}.vproj"
        for path in (web, project + "/scene.json", project + "/controller.vts", f"{title}/{layout.launcher}"):
            if not (dest / path).is_file():
                raise RuntimeError(f"Missing gallery item {path}")
        svg = f"Gallery/{title}.svg"
        steps = work / f"gallery-{title}.replay"
        steps.write_text(replay + "\n", encoding="utf-8")
        result = execute(work, player, "--svg", dest / f"{title}.vplay", steps, dest / svg)
        if not result.endswith("after 1 assertions") or hashlib.sha256((dest / svg).read_bytes()).hexdigest() != FRAMES[title]:
            raise RuntimeError(f"Unexpected gallery frame for {title}")
        files.add(svg)
        cards.append(f"""<article><img src="{svg}" width="900" height="540" alt="{alt}">
<div><small>{kind}</small><h2>{title}</h2><p>{hint}</p>
<a href="{web}">Play {title} <span aria-hidden="true">→</span></a>
<code>{project}</code></div></article>""")
    if layout.suffix:
        desktop = "Open vetorim-studio.exe and choose File → New Starlock game or New Tidepost animation to create an editable copy. Open Starlock/Play.exe to play. Open GridStudio.cmd to inspect movement formulas. Launch ControlsStudio.cmd or ScoreboardStudio.cmd to edit scripts. FlightStudio.cmd opens the original drawing without a controller."
    elif "apple" in layout.host:
        desktop = "The experimental Mac kit supports headless replay. Run <code>./Starlock/Play --replay examples/starlock.replay</code> in the kit directory."
    else:
        desktop = "In the experimental Linux kit run <code>./Starlock/Play</code> or edit with <code>./vetorim-studio Starlock.vproj</code>."
    template = Template(Path(__file__).with_name("gallery.html").read_text(encoding="utf-8"))
    page = template.substitute(hero=cards[0], examples="\n".join(cards[1:len(FEATURES)]),
                               studies="\n".join(cards[len(FEATURES):]), desktop=desktop)
    with (dest / "index.html").open("x", encoding="utf-8") as out:
        out.write(page)
    return files
