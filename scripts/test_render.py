"""Run per-node and graph-combination regressions through the Python binding."""
import argparse
import io
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops, ImageStat

import patachon
from node_examples import example, image_fixture

REFS = Path(__file__).resolve().parents[1] / "tests" / "reference"


def decoded(data):
    with Image.open(io.BytesIO(data)) as image:
        return image.convert("RGBA")


def compare(name, frame, update):
    path = REFS / f"{name}.png"
    reduced = frame.resize((48, 48), Image.Resampling.BOX)
    if update:
        path.parent.mkdir(parents=True, exist_ok=True)
        reduced.save(path)
    with Image.open(path) as golden:
        diff = ImageChops.difference(reduced, golden.convert("RGBA"))
        mean = ImageStat.Stat(diff).mean
        outliers = sum(max(rgb) > 12 for rgb in zip(*(channel.tobytes() for channel in diff.split())))
        assert max(mean) <= 1.75 and outliers <= 50, (name, mean, outliers)


def regression(work, store):
    fixture = image_fixture(work)
    registry = patachon.nodes()
    assert {"rectangle", "sphere"}.isdisjoint(spec["type"] for spec in registry)
    for spec in registry:
        kind = spec["type"]
        graph, node = example(kind, fixture)
        frame = decoded(graph.node_png(node))
        assert frame.size == (256, 256)
        assert graph.diagnostics()["render"] == [], kind
        assert all(param["help"] for param in patachon.parameters(kind))
        compare(kind, frame, store)
        bounds = graph.bounds(node)
        assert bounds[2] > bounds[0] and bounds[3] > bounds[1]
        assert decoded(graph.screenshot_png(bounds)).size == (int(bounds[2] - bounds[0]), int(bounds[3] - bounds[1]))
        assert decoded(graph.screenshot_png()).width > 0
        if kind == "transform":
            assert graph.screenshot_png(bounds) != graph.screenshot_png(bounds, show_input_names=False)

    graph = patachon.Graph()
    shape = graph.add_node("shape")
    assert "color" not in {param["name"] for param in patachon.parameters("shape")}
    for mode in ("Disk", "Rectangle", "NGon", "Heart", "Diamond", "Capsule"):
        graph.set_parameter(shape, "shape", mode)
        frame = decoded(graph.node_png(shape))
        assert frame.getpixel((128, 128)) == (255, 255, 255, 255), mode
        assert frame.getpixel((0, 0)) == (0, 0, 0, 255), mode
    shader = graph.add_node("glsl")
    transform = graph.add_node("transform")
    graph.set_parameter(shader, "source", "vec4 material(vec2 uv) { return vec4(uv, 0, 1); }")
    graph.connect(shader, transform, "in")
    assert graph.node_png(shader) == graph.node_png(transform)
    graph.set_parameter(transform, "x", 0.25)
    graph.set_parameter(transform, "angle", 90.0)
    graph.set_parameter(transform, "scale_x", 0.5)
    frame = decoded(graph.node_png(transform))
    assert frame.getpixel((1, 128))[3] == 0
    r, g, b, a = frame.getpixel((192, 96))
    assert abs(r - 190) <= 2 and abs(g - 127) <= 2 and (b, a) == (0, 255), (r, g, b, a)

    sine = graph.add_node("sine")
    graph.set_parameter(sine, "frequency", 1.0)
    wave = decoded(graph.node_png(sine))
    assert wave.getpixel((64, 128))[0] <= 1 and wave.getpixel((192, 128))[0] >= 254
    graph.set_parameter(sine, "orientation", 90.0)
    wave = decoded(graph.node_png(sine))
    assert wave.getpixel((128, 64))[0] >= 254 and wave.getpixel((128, 192))[0] <= 1
    normal = graph.add_node("normalize")
    graph.connect(sine, normal, "in")
    graph.set_parameter(normal, "strength", 0.0)
    assert decoded(graph.node_png(normal)).getpixel((128, 128)) == (128, 128, 255, 255)
    graph.set_parameter(normal, "strength", 1.0)
    normal_y = decoded(graph.node_png(normal)).getpixel((128, 128))
    assert normal_y[0] == 128 and normal_y[1] < 30 and normal_y[2] > 128
    graph.set_parameter(sine, "orientation", -90.0)
    assert decoded(graph.node_png(normal)).getpixel((128, 128))[1] > 225

    height = graph.add_node("glsl")
    ao = graph.add_node("ambient_occlusion")
    graph.connect(height, ao, "in")
    graph.set_parameter(height, "source", "vec4 material(vec2 uv){return vec4(vec3(0.5),1);}")
    assert decoded(graph.node_png(ao)).getpixel((128, 128)) == (255, 255, 255, 255)
    graph.set_parameter(height, "source",
                        "vec4 material(vec2 uv){return vec4(vec3(step(0.055,length(uv-0.5))),1);}")
    ao_frame = decoded(graph.node_png(ao))
    assert ao_frame.getpixel((128, 128))[0] < 180
    assert ao_frame.getpixel((10, 10)) == (255, 255, 255, 255)
    graph.set_parameter(ao, "radius", 4)
    assert decoded(graph.node_png(ao)).getpixel((128, 128)) == (255, 255, 255, 255)
    graph.set_parameter(ao, "radius", 24)
    graph.set_parameter(ao, "strength", 0)
    assert decoded(graph.node_png(ao)).getpixel((128, 128)) == (255, 255, 255, 255)
    perturb = graph.add_node("perturb")
    graph.connect(shader, perturb, "in")
    assert graph.node_png(shader) == graph.node_png(perturb)
    bias = graph.add_node("solid")
    graph.set_parameter(bias, "color", [1, 1, 1, 1])
    graph.connect(bias, perturb, "u")
    graph.set_parameter(perturb, "strength_u", 0.25)
    assert abs(decoded(graph.node_png(perturb)).getpixel((64, 128))[0] - 128) <= 2

    wide = work / "wide.png"
    pixels = Image.new("RGBA", (16, 8), (128, 128, 128, 255))
    pixels.paste((255, 255, 255, 255), (8, 0, 16, 8))
    pixels.save(wide)
    file_node = graph.add_node("file")
    graph.set_parameter(file_node, "path", str(wide))
    assert abs(decoded(graph.node_png(file_node)).getpixel((32, 128))[0] - 55) <= 1
    graph.set_parameter(file_node, "color_space", "Linear")
    graph.set_parameter(file_node, "fit", "Fit")
    frame = decoded(graph.node_png(file_node))
    assert frame.getpixel((32, 128)) == (128, 128, 128, 255)
    assert frame.getpixel((32, 10)) == (0, 0, 0, 255)
    graph.set_parameter(file_node, "fit", "Expand")
    for x, value in [(0.0, 128), (1.0, 255)]:
        graph.set_parameter(file_node, "scroll_x", x)
        assert decoded(graph.node_png(file_node)).getpixel((128, 10))[0] == value

    for kind in ("rectangle", "sphere"):
        graph = patachon.Graph()
        try:
            graph.add_node(kind)
        except RuntimeError as err:
            assert "Unknown built-in node type" in str(err)
        else:
            raise AssertionError(f"Retired node {kind} should not be creatable")
        doc = json.loads(graph.save_json())
        params = {param["name"]: param["default"] for param in patachon.parameters(kind)}
        doc["graph"]["nodes"]["1"] = {"id": 1, "type": kind, "type_version": 1, "params": params}
        graph.load_json(json.dumps(doc))
        assert "legacy node retained" in graph.diagnostics()["warnings"][0]
        compare(kind, decoded(graph.node_png(1)), store)

    graph = patachon.Graph()
    a = graph.add_node("noise", 0, 0)
    blur = graph.add_node("blur", 220, 0)
    cutoff = graph.add_node("threshold", 440, 0)
    graph.connect(a, blur, "in")
    graph.connect(blur, cutoff, "in")
    graph.set_output(cutoff)
    compare("noise-blur-threshold", decoded(graph.node_png(cutoff)), store)
    before = graph.node_png(cutoff)
    graph.set_parameter(a, "seed", 7)
    after = graph.node_png(cutoff)
    assert before != after, "upstream edits must invalidate the final image"
    try:
        graph.set_parameter(a, "scale", -1)
    except RuntimeError as err:
        assert "Invalid value for scale" in str(err)
    else:
        raise AssertionError("an invalid parameter value must be rejected")
    assert graph.node_png(cutoff) == after
    path = work / "roundtrip.json"
    graph.save(str(path))
    reopened = patachon.Graph()
    reopened.load(str(path))
    assert reopened.node_png(cutoff) == after

    solid_graph = patachon.Graph()
    solid = solid_graph.add_node("solid")
    solid_graph.set_parameter(solid, "color", [0.25, 0.5, 0.75, 1.0])
    assert all(abs(a - b) <= 1 for a, b in zip(
        decoded(solid_graph.node_png(solid)).getpixel((90, 90)), (64, 128, 191, 255)
    ))
    solid_graph.remove_node(solid)
    assert solid_graph.bounds() == [0, 0, 0, 0]

    surface, pbr = example("pbr", fixture)
    uv_map = surface.add_node("glsl")
    surface.set_parameter(uv_map, "source", "vec4 material(vec2 uv){return vec4(uv.x,0,0,1);}")
    surface.connect(uv_map, pbr, "emission_color")
    surface.set_parameter(pbr, "emission_luminance", 1.0)
    surface.set_parameter(pbr, "base_weight", 0.0)
    surface.set_parameter(pbr, "coat_weight", 0.0)
    x, y, _, _ = surface.bounds(pbr)
    card = decoded(surface.screenshot_png([x, y, x+168, y+192], show_input_names=False))
    assert card.getpixel((10, 34)) == (46, 46, 46, 255)
    assert 87 <= card.getpixel((39, 108))[0] <= 111
    assert decoded(surface.node_png(pbr)).getpixel((54, 128))[0] < 65
    surface, pbr = example("pbr", fixture)
    geometry = {param["name"]: param["type"] for param in patachon.parameters("pbr")}
    for key in ("geometry_normal", "geometry_coat_normal", "geometry_tangent", "geometry_coat_tangent"):
        assert geometry[key] == "vector3"
    before = surface.node_png(pbr)
    surface.set_parameter(pbr, "specular_roughness", 0.8)
    assert surface.node_png(pbr) != before
    surface.set_parameter(pbr, "specular_roughness", 0.3)
    assert surface.node_png(pbr) == before
    surface.set_parameter(pbr, "geometry_normal", [-0.5, 0.6, 0.7])
    assert surface.node_png(pbr) != before
    surface.set_parameter(pbr, "geometry_normal", [0, 0, 0])
    assert surface.node_png(pbr) == before
    for lobe, prefix in (("specular", "geometry_"), ("coat", "geometry_coat_")):
        before = surface.node_png(pbr)
        surface.set_parameter(pbr, f"{lobe}_roughness_anisotropy", 0.9)
        surface.set_parameter(pbr, f"{prefix}tangent", [-0.5, 1, 0])
        assert surface.node_png(pbr) != before

    graph = patachon.Graph()
    shader = graph.add_node("glsl")
    downstream = graph.add_node("blur")
    graph.connect(shader, downstream, "in")
    valid = graph.node_png(downstream)
    other = patachon.Graph()
    other.node_png(other.add_node("shape"))
    graph.set_parameter(shader, "source", "not GLSL")
    assert graph.node_png(downstream) == valid
    assert graph.diagnostics()["render"][0]["blocked"] is False
    loaded = patachon.Graph()
    loaded.load_json(graph.save_json())
    compare("broken-shader", decoded(loaded.node_png(shader)), store)
    assert loaded.diagnostics()["render"][0]["blocked"] is True
    try:
        loaded.node_png(downstream)
    except RuntimeError as err:
        assert "blocked" in str(err)
    else:
        raise AssertionError("a broken loaded graph must not evaluate downstream")
    loaded.set_parameter(shader, "source", "vec4 material(vec2 uv){return vec4(0.5,0.2,0.1,1);}")
    assert loaded.node_png(downstream) != valid
    assert not loaded.diagnostics()["render"]

    graph = patachon.Graph()
    file_node = graph.add_node("file")
    graph.set_parameter(file_node, "path", fixture.name)
    loaded.load_json(graph.save_json(), str(work))
    assert not loaded.diagnostics()["render"]
    assert decoded(loaded.node_png(file_node)).getpixel((100, 100))[3] == 255
    loaded.set_parameter(file_node, "path", "missing.png")
    compare("broken-file", decoded(loaded.node_png(file_node)), store)
    assert loaded.diagnostics()["render"][0]["blocked"] is True
    print(f"Rendered all {len(registry)} built-ins, connected graphs, and failure/recovery cases.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--update", action="store_true", help="Replace the checked-in references.")
    with TemporaryDirectory() as work:
        regression(Path(work), parser.parse_args().update)
