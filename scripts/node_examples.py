"""Reproducible, non-empty example graphs for all built-in nodes."""
from pathlib import Path

from PIL import Image

import patachon


def image_fixture(directory: Path) -> Path:
    path = directory / "file-example.png"
    image = Image.new("RGBA", (32, 32))
    image.putdata([
        (32 + 6 * x, 30 + 6 * y, 225 if ((x // 8) ^ (y // 8)) & 1 else 72, 255)
        for y in range(32) for x in range(32)
    ])
    image.save(path)
    return path


def example(kind: str, fixture: Path):
    graph = patachon.Graph()
    target = graph.add_node(kind, 510, 20)
    graph.set_output(target)
    if kind == "file":
        graph.set_parameter(target, "path", str(fixture.resolve()))
    if kind in {"blur", "threshold", "layers", "blend", "multiply", "interpolate", "pbr", "glsl", "transform", "normalize", "ambient_occlusion", "perturb"}:
        def add(kind, left, top, **params):
            node = graph.add_node(kind, left, top)
            for key, value in params.items():
                graph.set_parameter(node, key, value)
            return node

        def connect(source, slot):
            graph.connect(source, target, slot)

        if kind in {"blur", "threshold"}:
            connect(add("noise", 0, 20, scale=12.0, noise="Perlin"), "in")
        elif kind == "normalize":
            connect(add("sine", 0, 20, frequency=3.0, orientation=45), "in")
            graph.set_parameter(target, "strength", 0.18)
        elif kind == "ambient_occlusion":
            connect(add("noise", 0, 20, noise="Worley Edge", scale=8.0), "in")
            graph.set_parameter(target, "strength", 1.65)
        elif kind == "perturb":
            connect(add("shape", 0, 20, shape="Disk"), "in")
            connect(add("sine", 0, 245, frequency=3.0, orientation=90), "u")
            connect(add("sine", 0, 470, frequency=2.0), "v")
        elif kind == "glsl":
            connect(add("noise", 0, 20, scale=7.0), "in")
            graph.set_parameter(target, "source",
                                "vec4 material(vec2 uv) { return vec4(uv, texture(input_a, uv).r, 1.0); }")
        elif kind == "transform":
            connect(add("shape", 0, 20, shape="Heart", width=0.76, height=0.83), "in")
            for name, value in {"x": 0.13, "y": -0.07, "angle": 27, "scale_x": 0.68, "scale_y": 0.81}.items():
                graph.set_parameter(target, name, value)
        elif kind == "pbr":
            graph.set_parameter(target, "base_color", [0.2, 0.41, 0.69])
            graph.set_parameter(target, "base_metalness", 0.3)
            graph.set_parameter(target, "coat_weight", 0.3)
        else:
            a = add("solid", 0, 20, color=[0.1, 0.25, 0.72, 1])
            if kind == "interpolate":
                b = add("solid", 0, 245, color=[0.95, 0.22, 0.14, 1])
                mask = add("noise", 0, 470, noise="Worley Edge")
                connect(a, "a")
                connect(b, "b")
                connect(mask, "mask")
                graph.set_parameter(target, "space", "Oklab")
            else:
                shape = add("shape", 0, 245)
                b = add("glsl", 238, 245, source=(
                    "vec4 material(vec2 uv) { return vec4(0.85, 0.32, 0.12, "
                    "0.85 * texture(input_a, uv).r); }"
                ))
                graph.connect(shape, b, "in")
                if kind == "layers":
                    connect(a, "layer_1")
                    connect(b, "layer_2")
                    disk = add("shape", 0, 470, shape="Disk", width=0.32, height=0.32, x=0.65, y=0.65)
                    overlay = add("glsl", 238, 470, source=(
                        "vec4 material(vec2 uv) { return vec4(0.85, 0.93, 1.0, texture(input_a, uv).r); }"
                    ))
                    graph.connect(disk, overlay, "in")
                    connect(overlay, "layer_3")
                    graph.set_parameter(target, "opacity_2", 0.72)
                else:
                    connect(a, "base")
                    connect(b, "top")
                    if kind == "blend":
                        graph.set_parameter(target, "blend", "Screen")
                        graph.set_parameter(target, "opacity", 0.78)
    return graph, target
