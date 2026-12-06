"""Test progressive generation, vertex displacement and grid shadows on an isolated editor."""

import argparse
import base64
import io
from pathlib import Path
import time

from PIL import Image, ImageChops

from test_mcp import Client


def capture(client, **args):
    content, = client.call("render_preview", args)
    assert content["mimeType"] == "image/png"
    return Image.open(io.BytesIO(base64.b64decode(content["data"], validate=True))).convert("RGBA")


def changed_pixels(a, b):
    difference = ImageChops.difference(a, b).convert("RGB")
    return sum(max(pixel) > 5 for pixel in difference.getdata())


def check(client, output):
    output.mkdir(parents=True, exist_ok=True)
    client.call("new_graph")
    pixel = client.call("create_node", {"type": "glsl", "params": {
        "source": "vec4 material(vec2 uv) { return vec4(vec3(mod(floor(uv.x*resolution.x),2.0)),1.0); }",
    }})["id"]
    client.call("set_output", {"node": pixel, "port": "out"})
    started = time.monotonic()
    sizes = [(0.0, client.call("get_graph")["rendering"]["texture_size"])]
    assert sizes[0][1] == 1024, sizes
    # No input or MCP traffic: the event-loop deadline must cause refinement.
    time.sleep(1.2)
    sizes.append((time.monotonic() - started, client.call("get_graph")["rendering"]["texture_size"]))
    assert sizes[-1][1] == 2048, sizes
    time.sleep(1.2)
    sizes.append((time.monotonic() - started, client.call("get_graph")["rendering"]["texture_size"]))
    assert sizes[-1][1] == 4096, sizes
    assert [size for _, size in sizes] == [1024, 2048, 4096], sizes
    assert sizes[1][0] >= 0.9 and sizes[2][0] - sizes[1][0] >= 0.9, sizes
    full = capture(client, size=4096)
    assert full.size == (4096, 4096)
    # The shader uses the real GPU resolution: an upscaled 1024px render cannot pass.
    assert [full.getpixel((x, 200))[0] for x in range(8)] == [0, 255] * 4
    client.call("set_params", {"id": pixel, "params": {
        "source": "vec4 material(vec2 uv) { return vec4(vec3(uv.x),1.0); }",
    }})
    capture(client)
    assert client.call("get_graph")["rendering"]["texture_size"] == 1024
    print("True 1024 -> 2048 -> 4096 generation and edit reset:", sizes)

    client.call("new_graph")
    mask = client.call("create_node", {"type": "glsl", "params": {
        "source": "vec4 material(vec2 uv) { vec2 p=floor(uv*resolution); float v=(p.x>=3001.0 && p.x<3013.0 && p.y>=100.0 && p.y<112.0)?1.0:0.0; return vec4(vec3(v),1); }",
    }})["id"]
    labels = client.call("create_node", {"type": "flood_fill"})["id"]
    probe = client.call("create_node", {"type": "glsl", "params": {
        "source": "vec4 material(vec2 uv) { vec4 p=texture(input_a,uv); float v=p.a==0.0?0.0:(abs(p.r*resolution.x-3001.5)<0.1?1.0:0.5); return vec4(vec3(v),1); }",
    }})["id"]
    for source, target in [(mask, labels), (labels, probe)]:
        client.call("connect", {"source": {"node": source, "port": "out"},
                                "destination": {"node": target, "port": "in"}})
    client.call("set_output", {"node": probe, "port": "out"})
    time.sleep(3)
    assert client.call("get_graph")["rendering"]["texture_size"] == 4096
    full = capture(client, size=4096)
    assert full.getpixel((3005, 4095-104)) == (255,255,255,255), "4K region IDs lost integer precision"
    print("4K multipass region labels preserve exact seed coordinates beyond 2048.")

    client.call("new_graph")
    color = client.call("create_node", {"type": "solid", "params": {"color": [0.63, 0.43, 0.22, 1]}})["id"]
    height = client.call("create_node", {"type": "glsl", "params": {
        "source": "vec4 material(vec2 uv) { return vec4(vec3(0.5+0.48*sin(uv.x*31.4159)*sin(uv.y*25.1327)),1.0); }",
    }})["id"]
    material = client.call("create_node", {"type": "material_channels"})["id"]
    for node, port in [(color, "base_color"), (height, "height")]:
        client.call("connect", {"source": {"node": node, "port": "out"},
                                "destination": {"node": material, "port": port}})
    client.call("set_output", {"node": material, "port": "base_color"})
    client.call("set_app_options", {"preview_3d": {
        "mesh": "sphere", "show_grid": True, "height_scale": 0,
        "grid_fill_color": [0.7, 0.7, 0.7], "grid_color": [0.3, 0.3, 0.3],
        "light": {"enabled": True, "direction": [0.65, 0.85, 0.4], "shadows": False},
    }})
    plain = capture(client, view=True, size=768)
    client.call("set_app_options", {"preview_3d": {"height_scale": 0.7}})
    displaced = capture(client, view=True, size=768)
    plain.save(output / "plain.png")
    displaced.save(output / "displaced.png")
    assert changed_pixels(plain, displaced) > 8000, changed_pixels(plain, displaced)
    client.call("set_app_options", {"preview_3d": {"light": {"shadows": True, "softness": 0}}})
    hard = capture(client, view=True, size=768)
    assert changed_pixels(displaced, hard) > 500, changed_pixels(displaced, hard)
    client.call("set_app_options", {"preview_3d": {"light": {"softness": 5}}})
    soft = capture(client, view=True, size=768)
    assert changed_pixels(hard, soft) > 100
    client.call("set_app_options", {"preview_3d": {"light": {"enabled": False}}})
    unlit = capture(client, view=True, size=768)
    assert changed_pixels(soft, unlit) > 8000
    for name, image in [("plain", plain), ("displaced", displaced), ("hard-shadow", hard),
                        ("soft-shadow", soft), ("light-disabled", unlit)]:
        image.save(output / f"{name}.png")
    for mesh in ["plane", "box", "suzanne"]:
        client.call("set_app_options", {"preview_3d": {
            "mesh": mesh, "light": {"enabled": True},
        }})
        image = capture(client, view=True, size=768)
        image.save(output / f"{mesh}.png")
    client.call("set_app_options", {"preview_3d": {"mesh": "flat", "height_scale": 0}})
    flat = capture(client, view=True, size=256)
    client.call("set_app_options", {"preview_3d": {"height_scale": 1.0, "light": {"enabled": False}}})
    assert capture(client, view=True, size=256).tobytes() == flat.tobytes()
    print("Displacement, hard/soft grid shadows, light toggle, built-in meshes and unaffected 2D view passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    check(Client(args.url), args.output)
