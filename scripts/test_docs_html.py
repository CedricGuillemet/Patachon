import tempfile
from pathlib import Path
import unittest

from build_docs_html import build, render_page
from node_navigation import write_navigation


class DocumentationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.docs = self.root / "docs"
        self.nodes = self.docs / "nodes"
        (self.nodes / "images").mkdir(parents=True)
        (self.docs / "examples").mkdir()
        (self.root / "README.md").write_text("# Patachon\n\n[Nodes](docs/nodes/index.md)\n")
        (self.docs / "guide.md").write_text("# Guide\n")
        (self.nodes / "README.md").write_text("# Built-in nodes\n\n[Browse](index.md)\n")
        (self.nodes / "shape.md").write_text(
            '# Shape\n\n[All nodes](index.md) · [Generators](category-generators.md)\n\n'
            '![Shape](images/shape-thumb.png)\n\n[Example](../examples/shape.json)\n',
            encoding="utf-8",
        )
        (self.nodes / "images" / "shape-thumb.png").write_bytes(b"thumbnail fixture")
        (self.docs / "examples" / "shape.json").write_text("{}")

    def test_thumbnails_in_both_parent_indexes_survive_regeneration(self):
        write_navigation(self.nodes)
        expected = (self.nodes / "index.md").read_text()
        write_navigation(self.nodes)
        self.assertEqual((self.nodes / "index.md").read_text(), expected)
        for name in ["index.md", "category-generators.md"]:
            text = (self.nodes / name).read_text()
            self.assertIn('<img src="images/shape-thumb.png"', text)
            self.assertIn('| [Shape](shape.md) |', text)
            self.assertIn('[JSON](../examples/shape.json)', text)

    def test_missing_thumbnail_fails_instead_of_hiding_the_node(self):
        (self.nodes / "images" / "shape-thumb.png").unlink()
        with self.assertRaisesRegex(FileNotFoundError, "Missing thumbnail for Shape"):
            write_navigation(self.nodes)

    def test_offline_build_rewrites_links_and_copies_images_and_examples(self):
        output = build(self.docs)
        parent = (output / "nodes" / "index.html").read_text()
        self.assertIn('<table>', parent)
        self.assertIn('href="shape.html"', parent)
        self.assertIn('src="images/shape-thumb.png"', parent)
        self.assertIn('href="../examples/shape.json"', parent)
        self.assertIn("<style>", parent)
        self.assertNotIn('rel="stylesheet"', parent)
        self.assertEqual((output / "nodes" / "images" / "shape-thumb.png").read_bytes(),
                         b"thumbnail fixture")
        self.assertEqual((output / "examples" / "shape.json").read_text(), "{}")
        self.assertIn('href="nodes/index.html"', (output / "index.html").read_text())
        self.assertEqual(build(self.docs), output)
        self.assertFalse((output / "html").exists())

    def test_fragment_and_external_links_preserved_broken_links_reported(self):
        source = self.docs / "links.md"
        source.write_text(
            '# Links\n\n[Section](nodes/shape.md#example)\n\n[Local](#links)\n\n'
            '[External](https://example.org/reference.md?q=1)\n'
        )
        output = self.docs / "html"
        destination = output / "links.html"
        render_page(source, destination, self.docs, output)
        text = destination.read_text()
        self.assertIn('href="nodes/shape.html#example"', text)
        self.assertIn('href="#links"', text)
        self.assertIn('href="https://example.org/reference.md?q=1"', text)
        source.write_text('[Missing](nodes/missing.md)')
        with self.assertRaisesRegex(FileNotFoundError, "Broken documentation link"):
            render_page(source, destination, self.docs, output)


if __name__ == "__main__":
    unittest.main()
