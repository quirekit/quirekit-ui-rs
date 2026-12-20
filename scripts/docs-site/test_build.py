#!/usr/bin/env python3
"""Tests of build.py with a small set of components. They need Python only."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import build

README = build.ROOT / "scripts/public/templates"
README = README if README.is_dir() else build.ROOT
SITE = "https://example.com"
CODE = 'ui.new_thing("a < b", |value| {\n    use_it(&value);\n})'


def both(text):
    return {"zh": f"{text} 中文", "en": text}


def component(name):
    return {
        "name": name, "label": both(name), "summary": both(f"Summary of {name}."), "signature": both(CODE),
        "usage": both("Usage."), "pointer": both("Pointer."), "sizes": both("Sizes."),
        "keyboard": [[both("Tab"), both("Moves on.")]],
        "parameters": [{"name": ".on_change", "type": both("|&T|"), "default": both("None"), "help": both("Either | or.")}],
        "examples": [{"title": both("First example"), "tip": both("Try it."), "code": both(CODE)}],
    }


class Build(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.out = Path(folder.name).resolve() / "site"
        # The guide links to these, and NewThing is in no table of build.py.
        known = [name for _, _, names in build.GROUPS for name in names.split()]
        self.data = {"groups": [{"title": both("Overlays"), "pages": [component(name) for name in [*known, "NewThing"]]}]}

    def make(self, **options):
        build.clear(self.out)
        build.Site(self.data, self.out, SITE, README, **options).build()
        return build.problems(self.out, SITE, None)

    def read(self, path):
        return (self.out / path).read_text()

    def test_a_new_component_appears_everywhere(self):
        self.assertEqual(self.make(), [])
        for home, folder in (("/gpui/", "gpui"), ("/en/gpui/", "en/gpui")):
            page = f"{home}components/new-thing/"
            for place in ("components/index.html", "components/button/index.html"):
                self.assertIn(f'href="{page}"', self.read(f"{folder}/{place}"))
            self.assertIn(f"{SITE}{page}", self.read("gpui/sitemap.xml"))
            self.assertIn(f"({SITE}{home}raw/components/new-thing.md)", self.read(f"{folder}/llms.txt"))
            self.assertIn(CODE, self.read(f"{folder}/llms-full.txt"))
            self.assertIn(f'href="{home}raw/components/new-thing.md"', self.read(f"{folder}/components/new-thing/index.html"))
            self.assertEqual(self.read(f"{folder}/raw/components/new-thing.md"), self.read(f"{folder}/components/new-thing/llms.txt"))

    def test_cells_keep_their_bars(self):
        self.make()
        self.assertIn(r"| `.on_change` | `\|&T\|` | None | Either \| or. |", self.read("en/gpui/raw/components/new-thing.md"))

    def test_the_start_page_is_also_the_home_page(self):
        self.make()
        self.assertEqual(self.read("en/gpui/index.html"), self.read("en/gpui/components/getting-started/index.html"))

    def test_the_repository_only_shows_when_it_is_given(self):
        self.make()
        self.assertNotIn("GitHub repository", self.read("en/gpui/index.html"))
        self.make(source="https://example.org/code")
        self.assertIn('href="https://example.org/code"', self.read("en/gpui/index.html"))

    def test_mistakes_are_found(self):
        self.make()
        page = self.out / "gpui/components/new-thing/index.html"
        text = page.read_text()
        page.write_text(text.replace("use_it", "lose_it", 1).replace("/gpui/components/button/", "/gpui/components/gone/", 1))
        found = "\n".join(build.problems(self.out, SITE, None))
        self.assertIn("the code differs", found)
        self.assertIn("/gpui/components/gone/", found)
        self.assertEqual(build.gaps({"a": {"zh": "字", "en": " "}}), ["/a/en"])
        self.assertIn("Button", build.stale({"groups": []}))

    def test_other_folders_are_left_alone(self):
        self.out.mkdir()
        (self.out / "notes.txt").write_text("mine")
        with self.assertRaises(SystemExit):
            build.clear(self.out)
        self.assertTrue((self.out / "notes.txt").is_file())


if __name__ == "__main__":
    unittest.main()
