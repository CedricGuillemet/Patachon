"""Generate offline documentation in docs/html; no editor or native binding required."""

import argparse
import html
from html.parser import HTMLParser
import os
from pathlib import Path
import shutil
from urllib.parse import quote, unquote, urlsplit, urlunsplit

import markdown

from node_navigation import write_navigation


ROOT = Path(__file__).resolve().parents[1]
STYLE = """
:root { color-scheme: dark light; }
body { margin: 0; background: #10151b; color: #e4eaf0;
       font: 16px/1.6 system-ui, sans-serif; }
header { padding: 14px max(24px, calc((100% - 1100px)/2)); background: #1b2530;
         position: sticky; top: 0; border-bottom: 1px solid #334353; }
header a { margin-right: 24px; }
main { max-width: 1100px; margin: 32px auto; padding: 0 24px 48px; overflow-wrap: anywhere; }
a { color: #8ac5ff; text-decoration: none; }
a:hover { text-decoration: underline; }
h1, h2, h3 { line-height: 1.25; scroll-margin-top: 80px; }
img { max-width: 100%; height: auto; border-radius: 4px; }
.node-thumbnail { width: 48px; height: 48px; vertical-align: middle; object-fit: contain; }
table { width: 100%; border-collapse: collapse; margin: 20px 0; }
th, td { padding: 10px 12px; text-align: left; border: 1px solid #334353; }
th { background: #1b2530; white-space: nowrap; }
td:has(.node-thumbnail) { width: 48px; }
tr:nth-child(even) { background: #151e27; }
pre, code { background: #1b2530; font-size: 0.9em; border-radius: 4px; }
code { padding: 2px 5px; }
pre { padding: 16px; overflow-x: auto; }
pre code { padding: 0; }
blockquote { border-left: 3px solid #617991; margin-left: 0; padding-left: 20px; }
@media (max-width: 650px) {
  main { padding: 0 12px 32px; }
  th, td { padding: 6px; }
  header a { margin-right: 12px; }
}
"""


def relative_url(target, page):
    return quote(Path(os.path.relpath(target, page.parent)).as_posix(), safe="/")


class LocalLinks(HTMLParser):
    def __init__(self, source, destination, docs, output):
        super().__init__(convert_charrefs=False)
        self.source, self.destination = source, destination
        self.docs, self.output = docs, output
        self.parts = []

    def rewrite(self, url):
        parsed = urlsplit(url)
        if parsed.scheme or parsed.netloc or not parsed.path:
            return url
        target = (self.source.parent / unquote(parsed.path)).resolve()
        if not target.is_file():
            raise FileNotFoundError(f"Broken documentation link in {self.source}: {url}")
        if target.is_relative_to(self.docs):
            local = self.output / target.relative_to(self.docs)
            if target.suffix.lower() == ".md":
                local = local.with_suffix(".html")
            else:
                local.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(target, local)
            target = local
        elif target == self.docs.parent / "README.md":
            target = self.output / "index.html"
        return urlunsplit(("", "", relative_url(target, self.destination), parsed.query, parsed.fragment))

    def tag(self, name, attrs, close=False):
        attributes = []
        for key, value in attrs:
            if value is not None and key in {"href", "src"}:
                value = self.rewrite(value)
            attributes.append(key if value is None else f'{key}="{html.escape(value, quote=True)}"')
        suffix = " " + " ".join(attributes) if attributes else ""
        self.parts.append(f"<{name}{suffix}{' /' if close else ''}>")

    def handle_starttag(self, tag, attrs):
        self.tag(tag, attrs)

    def handle_startendtag(self, tag, attrs):
        self.tag(tag, attrs, True)

    def handle_endtag(self, tag):
        self.parts.append(f"</{tag}>")

    def handle_data(self, data):
        self.parts.append(data)

    def handle_entityref(self, name):
        self.parts.append(f"&{name};")

    def handle_charref(self, name):
        self.parts.append(f"&#{name};")

    def handle_comment(self, data):
        self.parts.append(f"<!--{data}-->")


def render_page(source, destination, docs, output):
    converter = markdown.Markdown(extensions=["tables", "fenced_code", "toc", "sane_lists"])
    body = converter.convert(source.read_text(encoding="utf-8"))
    links = LocalLinks(source, destination, docs, output)
    links.feed(body)
    links.close()
    title = next((item["name"] for item in converter.toc_tokens), source.stem)
    navigation = [("Home", output / "index.html"), ("Node library", output / "nodes" / "index.html"),
                  ("Guide", output / "guide.html")]
    menu = " ".join(f'<a href="{relative_url(target, destination)}">{label}</a>'
                    for label, target in navigation)
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(
        '<!doctype html>\n<html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1">'
        f'<title>{html.escape(title)} — Patachon</title>'
        f'<style>{STYLE}</style>'
        f'</head><body><header>{menu}</header><main>{"".join(links.parts)}</main></body></html>\n',
        encoding="utf-8",
    )


def build(docs=ROOT / "docs"):
    docs = docs.resolve()
    output = docs / "html"
    write_navigation(docs / "nodes")
    sources = sorted(page for page in docs.rglob("*.md") if not page.is_relative_to(output))
    output.mkdir(parents=True, exist_ok=True)
    for source in sources:
        render_page(source, output / source.relative_to(docs).with_suffix(".html"), docs, output)
    if not (docs / "index.md").exists():
        render_page(docs.parent / "README.md", output / "index.html", docs, output)
    print(f"Built {len(sources)} documentation pages. Open {output / 'nodes' / 'index.html'}")
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--docs", type=Path, default=ROOT / "docs")
    build(parser.parse_args().docs)
