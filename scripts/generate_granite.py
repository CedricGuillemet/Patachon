"""Build the original cliff granite example through an isolated Patachon MCP editor."""

import argparse
import base64
import json
from pathlib import Path
import time

from test_mcp import Client


HEIGHT = """
vec2 random_seed(vec2 p) {
    p=mod(p,vec2(4.0,5.0));
    return fract(sin(vec2(dot(p,vec2(127.1,311.7)),dot(p,vec2(269.5,183.3)))+31.0)*43758.5453);
}
vec4 material(vec2 uv) {
    vec2 warp=vec2(texture(input_a,uv).r,texture(input_a,fract(uv+vec2(0.31,0.17))).r)-0.5;
    vec2 p=uv*vec2(4.0,5.0)+warp*0.85;
    vec2 cell=floor(p), local=fract(p);
    float first=100.0, second=100.0;
    for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++) {
        vec2 offset=vec2(x,y);
        vec2 seed=offset+0.18+random_seed(cell+offset)*0.64;
        float d=dot(seed-local,seed-local);
        if(d<first) { second=first; first=d; }
        else second=min(second,d);
    }
    float edge=max(sqrt(second)-sqrt(first),0.0);
    float roundness=smoothstep(0.008,0.30,edge);
    float grain=texture(input_b,uv).r-0.5;
    float strata=texture(input_c,fract(uv*vec2(1.0,3.0))).r-0.5;
    float h=0.23+0.46*roundness-0.07*sqrt(first)+strata*0.05+grain*0.012;
    return vec4(vec3(clamp(h,0.02,0.92)),1.0);
}
"""

COLOR = """
vec4 material(vec2 uv) {
    float h=texture(input_a,uv).r;
    float grain=texture(input_b,uv).r;
    float variation=texture(input_c,uv).r;
    vec3 stone=mix(vec3(0.37,0.31,0.23),vec3(0.73,0.68,0.55),smoothstep(0.22,0.80,variation));
    stone*=0.76+0.40*grain;
    stone=mix(stone,vec3(0.82,0.80,0.72),smoothstep(0.68,0.83,grain)*0.35);
    stone=mix(stone,vec3(0.19,0.16,0.12),(1.0-smoothstep(0.17,0.30,grain))*0.35);
    float seam=1.0-smoothstep(0.12,0.32,h);
    vec3 moss=mix(vec3(0.06,0.09,0.03),vec3(0.17,0.23,0.08),grain);
    return vec4(mix(stone,moss,seam*(0.50+0.50*variation)),1.0);
}
"""

ROUGHNESS = """
vec4 material(vec2 uv) {
    float h=texture(input_a,uv).r;
    float grain=texture(input_b,uv).r;
    return vec4(vec3(clamp(0.75+0.18*(1.0-h)+0.08*(grain-0.5),0.65,0.96)),1.0);
}
"""


def generate(client, path, captures):
    client.call("new_graph")
    labels = {}

    def add(kind, label, params, position):
        node = client.call("create_node", {"type": kind, "params": params, "position": position})["id"]
        labels[str(node)] = label
        return node

    def link(source, target, port):
        client.call("connect", {"source": {"node": source, "port": "out"},
                                "destination": {"node": target, "port": port}})

    warp = add("fractal_noise", "Weathered plate distortion", {
        "seed": 73, "scale": 6, "octaves": 4, "gain": 0.53,
    }, [0, 0])
    grain = add("fractal_noise", "Granite mineral grain", {
        "seed": 151, "scale": 104, "octaves": 6, "gain": 0.62,
    }, [0, 230])
    variation = add("fractal_noise", "Brown weathering and strata", {
        "seed": 39, "scale": 12, "octaves": 5, "gain": 0.55,
    }, [0, 460])
    height = add("glsl", "Rounded cliff plates - height", {"source": HEIGHT.strip()}, [280, 0])
    for source, port in [(warp, "in"), (grain, "b"), (variation, "c")]:
        link(source, height, port)
    color = add("glsl", "Brown granite and moss - color", {"source": COLOR.strip()}, [560, 0])
    for source, port in [(height, "in"), (grain, "b"), (variation, "c")]:
        link(source, color, port)
    roughness = add("glsl", "Rough weathered surface", {"source": ROUGHNESS.strip()}, [560, 230])
    link(height, roughness, "in")
    link(grain, roughness, "b")
    normal = add("normal_sobel", "OpenGL surface normals", {
        "strength": 0.035, "format": "OpenGL",
    }, [560, 460])
    link(height, normal, "in")
    ao = add("ambient_occlusion", "Crevice occlusion", {
        "radius": 32, "height_scale": 0.07, "strength": 1.1, "bias": 0.003,
    }, [560, 690])
    link(height, ao, "in")
    material = add("material_channels", "Large Cliff Brown Granite", {
        "base_metalness": 0.0,
    }, [860, 0])
    for source, port in [(color, "base_color"), (height, "height"),
                         (roughness, "specular_roughness"), (normal, "normal"), (ao, "ao")]:
        link(source, material, port)
    client.call("set_output", {"node": material, "port": "base_color"})
    path.parent.mkdir(parents=True, exist_ok=True)
    client.call("save", {"path": str(path.resolve())})
    doc = json.loads(path.read_text())
    for node, label in labels.items():
        doc["graph"]["nodes"][node]["label"] = label
    path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
    client.call("load", {"path": str(path.resolve())})
    client.call("set_app_options", {"preview_3d": {
        "mesh": "sphere", "show_grid": True, "height_scale": 0.45,
        "grid_fill_color": [0.25, 0.25, 0.27], "grid_color": [0.4, 0.4, 0.42],
        "light": {"enabled": True, "direction": [0.5, 0.9, 0.65], "intensity": 1.35, "softness": 4},
    }})
    started = time.monotonic()
    while client.call("get_graph")["rendering"]["texture_size"] < 4096:
        if time.monotonic() - started > 90:
            raise RuntimeError("Granite did not refine to 4K")
        time.sleep(0.2)
    captures.mkdir(parents=True, exist_ok=True)
    for name, args in [("granite-output", {"size": 1024}), ("granite-sphere", {"view": True, "size": 768})]:
        content, = client.call("render_preview", args)
        (captures / f"{name}.png").write_bytes(base64.b64decode(content["data"], validate=True))
    print(f"Saved {len(labels)}-node granite graph: {path}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", required=True)
    parser.add_argument("--path", type=Path, default=Path("library/Large Cliff Brown Granite.json"))
    parser.add_argument("--captures", type=Path, required=True)
    args = parser.parse_args()
    generate(Client(args.url), args.path, args.captures)
