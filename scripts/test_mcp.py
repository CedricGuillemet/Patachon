"""Exercise Patachon's live Streamable HTTP server using raw JSON-RPC."""

import argparse
import base64
import json
from pathlib import Path
import struct
import tempfile
import time
from urllib import error, request


class Client:
    def __init__(self, url):
        self.url = url
        self.id = 0
        self.headers = {"Content-Type": "application/json",
                        "Accept": "application/json, text/event-stream"}
        init = self.rpc("initialize", {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": {"name": "Patachon HTTP smoke", "version": "1"},
        })
        self.headers["MCP-Protocol-Version"] = init["protocolVersion"]
        self.rpc("notifications/initialized", notify=True)

    def rpc(self, method, params=None, notify=False):
        self.id += 1
        message = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            message["params"] = params
        if not notify:
            message["id"] = self.id
        req = request.Request(self.url, json.dumps(message).encode(), self.headers)
        with request.urlopen(req, timeout=40) as response:
            if session := response.headers.get("Mcp-Session-Id"):
                self.headers["Mcp-Session-Id"] = session
            if notify:
                assert response.status == 202
                return None
            if response.headers.get_content_type() == "text/event-stream":
                for line in response:
                    if line.startswith(b"data: ") and line[6:].strip():
                        payload = json.loads(line[6:])
                        if payload.get("id") == self.id:
                            break
                else:
                    raise AssertionError("SSE stream ended without a JSON-RPC response")
            else:
                payload = json.load(response)
        assert payload["id"] == self.id, payload
        assert "error" not in payload, payload
        return payload["result"]

    def call(self, name, args=None, expected_error=None):
        result = self.rpc("tools/call", {"name": name, "arguments": args or {}})
        if expected_error:
            assert result["isError"] and expected_error in result["content"][0]["text"], result
            return None
        assert not result.get("isError"), result
        return result.get("structuredContent", result["content"])


def check_app_options(client, options_file=None):
    before = client.call("get_app_options")
    patch = {
        "windows": {"palette": not before["windows"]["palette"]},
        "colors": {"active_title": [0.25, 0.5, 0.75, 1]},
        "preview_3d": {"grid_line_thickness": 3.25,
                       "mesh": "box" if before["preview_3d"]["mesh"] == "sphere" else "sphere",
                       "show_grid": not before["preview_3d"]["show_grid"]},
    }
    try:
        updated = client.call("set_app_options", patch)
        for group, leaves in patch.items():
            assert updated[group] == {**before[group], **leaves}, updated
        assert client.call("get_app_options") == updated
        client.call("set_app_options", {"windows": {"palette": before["windows"]["palette"]},
                                        "preview_3d": {"grid_line_thickness": 6}}, "between 0.5 and 5")
        assert client.call("get_app_options") == updated
        if options_file is not None:
            assert json.loads(options_file.read_text()) == updated
    finally:
        assert client.call("set_app_options", before) == before


def disable_mcp(url, options_file=None):
    client = Client(url)
    updated = client.call("set_app_options", {"mcp_enabled": False})
    assert updated["mcp_enabled"] is False
    if options_file is not None:
        assert json.loads(options_file.read_text()) == updated
    for _ in range(50):
        try:
            Client(url)
        except error.HTTPError:
            raise
        except error.URLError:
            return
        time.sleep(0.1)
    raise AssertionError("MCP server still accepts connections")


def smoke(url, options_file=None):
    # An arbitrary web page must not be able to use the local server.
    web_request = request.Request(url, b"{}", {
        "Origin": "https://example.invalid", "Content-Type": "application/json",
        "Accept": "application/json, text/event-stream",
    })
    try:
        request.urlopen(web_request, timeout=5).close()
    except error.HTTPError as exc:
        assert exc.code == 403, exc
        exc.close()
    else:
        raise AssertionError("Browser Origin was accepted")

    client = Client(url)
    tools = {tool["name"]: tool for tool in client.rpc("tools/list")["tools"]}
    assert {"get_app_options", "set_app_options"} <= tools.keys()
    assert "type" in tools["create_node"]["inputSchema"]["required"]
    types = {node["type"]: node for node in client.call("list_node_types")["node_types"]}
    assert "Multiply" in types["blend"]["params"]["blend"]["enum"]

    def socket(node, port="out"):
        return {"node": node, "port": port}

    def connect(source, destination, port):
        client.call("connect", {"source": socket(source), "destination": socket(destination, port)})

    def material():
        return client.call("get_graph")

    previous = material()["graph"]
    client.call("new_graph")
    assert not material()["graph"]["nodes"]
    check_app_options(client, options_file)
    assert client.call("undo")["changed"] and material()["graph"] == previous
    assert client.call("redo")["changed"] and not material()["graph"]["nodes"]
    assert "create_note" in tools and "create_rug" not in tools
    before_export = material()["graph"]
    with tempfile.TemporaryDirectory() as export_dir:
        leaf = Path(__file__).resolve().parents[1] / "library" / "leaf.json"
        report = client.call("export_code", {"paths": [str(leaf)], "output_dir": export_dir,
                                             "size": 256})
        assert report["textures"][0]["define"] == "LEAF_TEXTURE0", report
        assert "#define LEAF_TEXTURE0 0" in (Path(export_dir) / "patachon.h").read_text()
        client.call("export_code", {"paths": []}, "at least one")
    assert material()["graph"] == before_export
    position = [-30, -90]
    markdown = "# Example\n\nA live graph built through MCP."
    client.call("create_note", {"position": position, "size": [5, 10]}, "canvas limits")
    note = client.call("create_note", {"position": position, "markdown": markdown})["id"]
    assert material()["graph"]["rugs"][str(note)]["markdown"] == markdown
    assert client.call("undo")["changed"] and "rugs" not in material()["graph"]
    assert client.call("redo")["changed"] and str(note) in material()["graph"]["rugs"]
    legacy = client.call("create_rug", {"position": [0, 0], "markdown": "Legacy call"})["id"]
    assert material()["graph"]["rugs"][str(legacy)]["markdown"] == "Legacy call"
    assert client.call("undo")["changed"] and str(legacy) not in material()["graph"]["rugs"]
    client.call("create_node", {"type": "does_not_exist"}, "Unknown built-in node type")
    shape = client.call("create_node", {"type": "shape", "params": {"shape": "Heart"}})["id"]
    noise = client.call("create_node", {"type": "noise"})["id"]
    solid = client.call("create_node", {"type": "solid", "params": {
        "color": [0.05, 0.65, 0.55, 1.0],
    }})["id"]
    mixed = client.call("create_node", {"type": "interpolate"})["id"]
    connect(noise, mixed, "a")
    connect(solid, mixed, "b")
    connect(shape, mixed, "mask")
    client.call("connect", {"source": socket(mixed), "destination": socket(mixed, "a")}, "cycle")
    client.call("set_params", {"id": shape, "params": {"width": 20, "height": 0.7}}, "Invalid value")
    client.call("set_output", socket(mixed))
    grouped = client.call("group", {"ids": [solid, mixed], "name": "Heart Mix"})["id"]
    assert material()["graph"]["nodes"][str(grouped)]["group"]["name"] == "Heart Mix"
    client.call("ungroup", {"id": grouped})
    mixed = material()["output"]["node"]
    revision = client.call("publish", {"name": "Heart Material"})["revision"]
    instance = client.call("create_node", {"type": "published", "revision": revision})["id"]
    client.call("delete_node", {"id": instance})
    client.call("disconnect", socket(mixed, "mask"))
    assert "mask" not in material()["graph"]["nodes"][str(mixed)]["inputs"]
    assert client.call("undo")["changed"]
    assert material()["graph"]["nodes"][str(mixed)]["inputs"]["mask"] == socket(shape)
    client.call("auto_layout")
    nodes = material()["graph"]["nodes"]
    assert nodes[str(shape)]["position"][0] < nodes[str(mixed)]["position"][0]

    with tempfile.TemporaryDirectory() as directory:
        path = str(Path(directory) / "material.json")
        client.call("save", {"path": path})
        assert json.loads(Path(path).read_text())["output"] == socket(mixed)
        client.call("new_graph")
        client.call("load", {"path": path})
        assert material()["graph"]["nodes"] == nodes
        assert material()["graph"]["rugs"][str(note)]["position"] == position
        assert client.call("undo")["changed"] and not material()["graph"]["nodes"]
        assert client.call("redo")["changed"] and material()["graph"]["nodes"] == nodes

    output, = client.call("render_preview", {"size": 128})
    assert output["type"] == "image" and output["mimeType"] == "image/png"
    png = base64.b64decode(output["data"], validate=True)
    assert png[:8] == b"\x89PNG\r\n\x1a\n" and struct.unpack(">II", png[16:24]) == (128, 128)

    assert types["rgba_split"]["outputs"] == ["r", "g", "b", "a"]
    split = client.call("create_node", {"type": "rgba_split"})["id"]
    connect(solid, split, "in")
    client.call("set_output", socket(split, "b"))
    assert material()["output"] == socket(split, "b")
    blue = client.call("render_preview", {"size": 128})[0]["data"]
    reference = client.call("create_node", {"type": "solid", "params": {
        "color": [0.55, 0.55, 0.55, 1.0],
    }})["id"]
    assert client.call("render_preview", {"size": 128, "node": reference})[0]["data"] == blue
    return png


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", default="http://127.0.0.1:7878/mcp")
    parser.add_argument("--preview", type=Path)
    parser.add_argument("--options-file", type=Path, help="Verify the isolated editor's options.json")
    parser.add_argument("--disable-mcp", action="store_true",
                        help="Finally stop the isolated server and persist its disabled state")
    args = parser.parse_args()
    png = smoke(args.url, args.options_file)
    if args.preview:
        args.preview.write_bytes(png)
    if args.disable_mcp:
        disable_mcp(args.url, args.options_file)
    print("MCP initialized, listed tools, built and rendered a graph, and verified undo/redo.")
