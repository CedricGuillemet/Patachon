"""Generate built-in pages and palette thumbnails using Patachon's native graph API.

Pass --mcp-url for an isolated running editor to rebuild the library example
JSON and render its output through Streamable HTTP.
"""
import argparse
import base64
from collections import defaultdict
import io
import json
from pathlib import Path
import tempfile

from PIL import Image

import patachon
from node_examples import LIBRARY_EXAMPLES, example, image_fixture, library_example, primary_output
from test_mcp import Client


ROOT = Path(__file__).resolve().parents[1]


def cell(value):
    return str(value).replace("|", r"\|").replace("\n", "<br>")


def category_page(category):
    return "category-" + "-".join(category.lower().split()) + ".md"


def mcp_preview(client, node=None):
    args = {"size": 256}
    if node is not None:
        args["node"] = node
    content, = client.call("render_preview", args)
    assert content["type"] == "image" and content["mimeType"] == "image/png"
    data = base64.b64decode(content["data"], validate=True)
    with Image.open(io.BytesIO(data)) as image:
        assert image.size == (256, 256)
        return data, image.convert("RGBA").getextrema()


def mcp_example(client, kind, path, output):
    def socket(node, port="out"):
        return {"node": node, "port": port}

    def add(node_type, params, position):
        return client.call("create_node", {"type": node_type, "params": params, "position": position})["id"]

    def connect(source, target, slot, output="out"):
        client.call("connect", {"source": socket(source, output), "destination": socket(target, slot)})

    client.call("new_graph")
    if kind in {"hald_clut", "file"}:
        with tempfile.NamedTemporaryFile(dir=path.parent, suffix=".json", delete=False) as draft:
            draft_path = Path(draft.name)
        try:
            client.call("save", {"path": str(draft_path.resolve())})
        finally:
            draft_path.unlink()
    def set_params(node, params):
        client.call("set_params", {"id": node, "params": params})

    node = library_example(kind, add, connect, set_params)
    port = primary_output(kind)
    client.call("set_output", socket(node, port))
    client.call("save", {"path": str(path.resolve())})
    document = json.loads(path.read_text(encoding="utf-8"))
    assert document["output"] == socket(node, port) and document["graph"]["nodes"][str(node)]["type"] == kind
    data, bounds = mcp_preview(client, node if kind == "pbr" else None)
    if kind == "min_max":
        assert bounds[:3] == ((69, 69),) * 3 and bounds[3] == (255, 255), kind
    elif kind == "blackbody":
        red, green, blue, alpha = bounds
        assert red == alpha == (255, 255) and red[0] > green[0] > blue[0], kind
    elif kind == "metal_reflectance":
        assert all(lo == hi and abs(lo - expect) <= 1
                   for (lo, hi), expect in zip(bounds, (255, 183, 86, 255))), kind
    elif kind == "solid":
        assert all(lo == hi for lo, hi in bounds) and bounds[3] == (255, 255), kind
    else:
        assert any(lo != hi for lo, hi in bounds[:3]), kind
    output.write_bytes(data)
    if kind == "height_visibility":
        client.call("set_output", socket(node, "bent_normal"))
        try:
            normal, bounds = mcp_preview(client)
            assert any(lo != hi for lo, hi in bounds[:2]), kind
            output.with_name(f"{kind}-bent-normal.png").write_bytes(normal)
        finally:
            client.call("set_output", socket(node, port))


def generate(markdown: Path, mcp_url=None, mcp_kinds=()):
    screenshots = markdown.parent / "images"
    examples = markdown.parent.parent / "examples"
    screenshots.mkdir(parents=True, exist_ok=True)
    examples.mkdir(parents=True, exist_ok=True)
    specs = patachon.nodes()
    client = Client(mcp_url) if mcp_url else None
    available_examples = LIBRARY_EXAMPLES.keys() & {spec["type"] for spec in specs}
    refresh = set(mcp_kinds) or available_examples
    if client:
        advertised = {node["type"] for node in client.call("list_node_types")["node_types"]}
        assert refresh <= available_examples & advertised, "Use an editor and binding built with the requested library nodes"
    categories = defaultdict(list)
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as work:
        fixture = image_fixture(Path(work))
        for spec in specs:
            kind, title = spec["type"], spec["title"]
            category = spec["category"]
            categories[category].append((title, kind))
            if client and mcp_kinds and kind not in refresh:
                continue
            example_file = examples / f"{kind}.json"
            output = screenshots / f"{kind}-output.png"
            if kind in LIBRARY_EXAMPLES:
                if client and kind in refresh:
                    mcp_example(client, kind, example_file, output)
                if not (example_file.exists() and output.exists()):
                    raise ValueError(f"Generate the {kind} example via --mcp-url first")
                graph = patachon.Graph()
                graph.load(str(example_file.resolve()))
                node = json.loads(example_file.read_text(encoding="utf-8"))["output"]["node"]
                (screenshots / f"{kind}-graph.png").write_bytes(graph.screenshot_png())
            else:
                graph, node = example(kind, fixture)
            left, top, right, bottom = graph.bounds(node)
            card = graph.screenshot_png([left - 8, top - 8, right + 8, bottom + 8], show_input_names=False)
            (screenshots / f"{kind}.png").write_bytes(card)
            with Image.open(io.BytesIO(card)) as picture:
                # The thumbnail is cropped from the in-card preview.
                picture.crop((14, 38, 170, 194)).save(screenshots / f"{kind}-thumb.png")
            inputs = ", ".join(f"`{port}`" for port in spec["inputs"])
            if spec["variable_inputs"]:
                inputs = "`layer_1`, `layer_2`, … (one spare input)"
            output_ports = ", ".join(f"`{port}`" for port in spec["outputs"])
            output_label = "Output" if len(spec["outputs"]) == 1 else "Outputs"
            lines = [
                f"# {title}", "", f"[All built-in nodes]({markdown.name}) · [{category}]({category_page(category)})", "",
                spec["help"], "",
                f"![{title} node](images/{kind}.png)", "",
                f"**Type:** `{kind}`. **Inputs:** {inputs or 'none'}. **{output_label}:** {output_ports}.", "",
            ]
            parameters = patachon.parameters(kind)
            if parameters:
                lines += ["| Parameter | Type | Default | Description |", "| --- | --- | --- | --- |"]
                for param in parameters:
                    value = param["default"]
                    if isinstance(value, str) and "\n" in value:
                        default = "See GLSL example below."
                    else:
                        default = f"`{cell(json.dumps(value, ensure_ascii=False))}`"
                    description = cell(param["help"])
                    if choices := param.get("choices"):
                        description += " Choices: " + ", ".join(f"`{cell(choice)}`" for choice in choices) + "."
                    lines.append(f"| `{param['name']}` | {param['type']} | {default} | {description} |")
                lines.append("")
            if kind == "glsl":
                source = next(p["default"] for p in parameters if p["name"] == "source")
                lines += ["```glsl", source.rstrip(), "```", ""]
            if kind in LIBRARY_EXAMPLES:
                lines += [
                    "## Example", "",
                    f"[Open the editable example graph](../examples/{kind}.json) in Patachon.", "",
                ]
                if kind == "hald_clut":
                    lines += [
                        "Keep the [example LUT](../examples/assets/hald-cinema.png) at "
                        "`assets/hald-cinema.png` relative to the graph. The node reads 8- and "
                        "16-bit PNG lookup tables and interpolates between eight lattice entries "
                        "with red varying fastest. Lookup coordinates clamp to 0–1. A missing "
                        "or malformed table blocks evaluation; an empty path bypasses grading.", "",
                    ]
                lines += [
                    f"![Example graph for {title}](images/{kind}-graph.png)", "",
                    f"![Rendered output from {title}](images/{kind}-output.png)", "",
                ]
                if kind == "height_visibility":
                    lines += [
                        "The saved graph displays `ao`. Select `bent_normal` as the material output to see the mean open direction.", "",
                        "![Bent normal output](images/height_visibility-bent-normal.png)", "",
                    ]
                if kind == "file":
                    lines += [
                        "Keep the [sample image](../examples/assets/file-example.png) at "
                        "`assets/file-example.png` relative to the saved graph.", "",
                    ]
                if kind == "pbr":
                    lines += [
                        "The capture shows the shaded sphere preview; the graph output remains "
                        "a flat RGBA swatch. Editor and API sphere presentation settings differ.", "",
                    ]
            (markdown.parent / f"{kind}.md").write_text("\n".join(lines), encoding="utf-8")
    lines = [
        "# Built-in nodes", "",
        "Generated by `scripts/generate_node_docs.py` using Patachon's native graph API. "
        "Examples are built and rendered through the desktop MCP server.", "",
    ]
    for category, entries in sorted(categories.items()):
        page = category_page(category)
        lines.append(f"- [{category}]({page}) ({len(entries)})")
        section = [f"# {category}", "", f"[All built-in nodes]({markdown.name})", ""]
        for title, kind in sorted(entries):
            links = f"- [{title}]({kind}.md)"
            if kind in LIBRARY_EXAMPLES:
                links += (f" — [example JSON](../examples/{kind}.json) · [node](images/{kind}.png) · "
                          f"[graph](images/{kind}-graph.png) · [output](images/{kind}-output.png)")
            section.append(links)
        (markdown.parent / page).write_text("\n".join(section) + "\n", encoding="utf-8")
    markdown.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "docs" / "nodes" / "index.md")
    parser.add_argument("--mcp-url", help="URL of a dedicated editor instance; replaces its open graph")
    parser.add_argument("--mcp-kind", action="append", default=[],
                        help="Regenerate only this example JSON and output; repeat for multiple types")
    args = parser.parse_args()
    if args.mcp_kind and not args.mcp_url:
        parser.error("--mcp-kind requires --mcp-url")
    generate(args.output, args.mcp_url, args.mcp_kind)
