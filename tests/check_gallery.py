"""Check the generated gallery without a browser."""
from hashlib import sha256
from html.parser import HTMLParser
from pathlib import Path
import sys

from gallery import FRAMES


class Catalog(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []
        self.images = []
        self.ids = set()
        self.text = []

    def handle_starttag(self, tag, attrs):
        assert tag in ("html meta title style body header strong nav main h1 h2 section "
                       "article div small img a p code span footer ul li").split(), tag
        data = dict(attrs)
        assert len(attrs) == len(data)
        assert not any(key.startswith("on") or key in ("srcset", "ping", "style") for key in data)
        if "id" in data:
            assert data["id"] not in self.ids
            self.ids.add(data["id"])
        if tag == "a":
            self.links.append(data["href"])
        if tag == "img":
            assert data["alt"].strip()
            self.images.append(data["src"])

    def handle_data(self, text):
        self.text.append(text)


def check(root):
    html = (root / "index.html").read_text(encoding="utf-8")
    page = Catalog()
    page.feed(html)
    page.close()
    assert all(token in html for token in ("@media", ":focus-visible", 'lang="en"', "width=device-width"))
    assert all(token not in html.lower() for token in ("url(", "@import", "refresh", "http:", "https:"))
    for link in page.links:
        if link.startswith("#"):
            assert link[1:] in page.ids
    for command in ("./vetorim-studio --template starlock MyGame.vproj",
                    "./vetorim-studio --template tidepost MyHarbor.vproj"):
        assert page.text.count(command) == 1, command
    assert len(FRAMES) == 13
    assert [a for a in page.links if not a.startswith("#")] == [f"{n}-Web/index.html" for n in FRAMES]
    assert page.images == [f"Gallery/{n}.svg" for n in FRAMES]
    for name, digest in FRAMES.items():
        assert f"{name}.vproj" in page.text and f"Play {name} " in page.text
        assert sha256((root / "Gallery" / f"{name}.svg").read_bytes()).hexdigest() == digest
        for file in ("index.html", "style.css", "player.js"):
            assert (root / f"{name}-Web" / file).stat().st_size > 0
        for file in ("controller.vts", "scene.json"):
            assert (root / f"{name}.vproj" / file).stat().st_size > 0
    print("Verified 13 offline gallery links, projects and SVG previews")


if __name__ == "__main__":
    check(Path(sys.argv[1]))
