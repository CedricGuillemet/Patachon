"""Run per-node and graph-combination regressions through the Python binding."""
import argparse
import io
import json
from math import cos, sin, tau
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


def library_regression():
    graph = patachon.Graph()

    def add(kind, **params):
        node = graph.add_node(kind)
        for key, value in params.items():
            graph.set_parameter(node, key, value)
        return node

    def render(node):
        return decoded(graph.node_png(node))

    checker = add("checker", columns=2, rows=2, color_a=[1, 0, 0, 0.5], color_b=[0, 1, 0, 1])
    frame = render(checker)
    assert frame.getpixel((40, 180)) == (255, 0, 0, 128)
    assert frame.getpixel((180, 180)) == frame.getpixel((40, 40)) == (0, 255, 0, 255)
    brick = add("brick", columns=2, rows=2, mortar=0.2, bevel=0)
    frame = render(brick)
    assert frame.getpixel((5, 192))[0] == 0 and frame.getpixel((5, 64))[0] == 255
    graph.set_parameter(brick, "pattern", "Stacked")
    assert render(brick).getpixel((5, 64))[0] == 0

    ramp = add("linear_gradient", angle=90, width=0.5)
    frame = render(ramp)
    assert frame.getpixel((128, 32)) == (255, 255, 255, 255)
    assert frame.getpixel((128, 224)) == (0, 0, 0, 255)
    assert 126 <= frame.getpixel((128, 128))[0] <= 129
    radial = add("radial_gradient", radius=0.35)
    frame = render(radial)
    assert frame.getpixel((127, 127))[0] >= 252 and frame.getpixel((0, 0))[0] == 0
    graph.set_parameter(radial, "mode", "Circular")
    graph.set_parameter(radial, "angle", 90)
    frame = render(radial)
    assert 61 <= frame.getpixel((64, 127))[0] <= 65   # left, one quarter turn from the seam
    assert 190 <= frame.getpixel((192, 128))[0] <= 194

    rgb = add("solid", color=[1, 0.25, 0, 0.5])
    invert = add("invert")
    gray = add("grayscale")
    for node in (invert, gray):
        graph.connect(rgb, node, "in")
    assert render(invert).getpixel((80, 80)) == (0, 191, 255, 128)
    assert render(gray).getpixel((80, 80)) == (100, 100, 100, 128)
    graph.set_parameter(invert, "amount", 0)
    assert graph.node_png(invert) == graph.node_png(rgb)

    step = add("glsl", source="vec4 material(vec2 uv) { return vec4(vec3(mix(0.25, 0.75, step(0.5, uv.x))), 0.5); }")
    edge = add("edge_detect")
    sharp = add("sharpen")
    for node in (edge, sharp):
        graph.connect(step, node, "in")
    frame = render(edge)
    assert frame.getpixel((32, 64)) == (0, 0, 0, 128)
    assert frame.getpixel((127, 64)) == (64, 64, 64, 128)
    frame = render(sharp)
    assert frame.getpixel((32, 64)) == (64, 64, 64, 128)
    assert 30 <= frame.getpixel((127, 64))[0] <= 34
    assert 221 <= frame.getpixel((128, 64))[0] <= 225
    graph.set_parameter(sharp, "amount", 0)
    assert graph.node_png(sharp) == graph.node_png(step)

    def pixel(node, xy=(80, 80)):
        return render(node).getpixel(xy)

    def near(node, expected, xy=(80, 80)):
        actual = pixel(node, xy)
        assert all(abs(a - b) <= 1 for a, b in zip(actual, expected)), (actual, expected)

    gray_base = add("solid", color=[0.5, 0.5, 0.5, 1])
    red_top = add("solid", color=[1, 0, 0, 1])
    blend_test = add("blend", blend="Color")
    graph.connect(gray_base, blend_test, "base")
    graph.connect(red_top, blend_test, "top")
    near(blend_test, (255, 93, 93, 255))
    graph.set_parameter(blend_test, "blend", "Luminosity")
    near(blend_test, (54, 54, 54, 255))
    graph.set_parameter(blend_test, "blend", "Dissolve")
    graph.set_parameter(blend_test, "opacity", 0.4)
    mixed = render(blend_test)
    counts = dict((color, count) for count, color in mixed.getcolors())
    assert set(counts) == {(255, 0, 0, 255), (128, 128, 128, 255)}
    assert 0.38 < counts[(255, 0, 0, 255)] / (256*256) < 0.42
    graph.set_parameter(blend_test, "seed", 7)
    assert render(blend_test).tobytes() != mixed.tobytes()
    graph.set_parameter(blend_test, "opacity", 0)
    near(blend_test, (128, 128, 128, 255))

    replace_range = add("replace_color_range", tolerance=0.03, fade=0.04)
    graph.connect(checker, replace_range, "in")
    result = render(replace_range)
    assert result.getpixel((40, 180)) == (0, 255, 0, 128)
    assert result.getpixel((180, 180)) == (0, 255, 0, 255)
    graph.connect(rgb, replace_range, "in")
    near(replace_range, pixel(rgb))

    color_match = add("color_match", target=[0, 0, 1])
    graph.connect(rgb, color_match, "in")
    near(color_match, (0, 0, 255, 128))
    graph.set_parameter(color_match, "source_mode", "Texture")
    graph.set_parameter(color_match, "target_mode", "Texture")
    graph.connect(rgb, color_match, "source_color")
    graph.connect(gray_base, color_match, "target_color")
    near(color_match, (128, 128, 128, 128))
    graph.connect(gray_base, color_match, "mask")
    mask_probe = add("invert", amount=0)
    graph.connect(color_match, mask_probe, "in", "mask")
    near(mask_probe, (64, 64, 64, 255))
    graph.set_parameter(color_match, "strength", 0)
    near(color_match, pixel(rgb))

    blackbody = add("blackbody", kelvin=1800)
    warm = pixel(blackbody)
    assert warm[0] == 255 and warm[0] > warm[1] > warm[2] and warm[3] == 255
    graph.set_parameter(blackbody, "kelvin", 20000)
    cool = pixel(blackbody)
    assert cool[2] == 255 and cool[2] > cool[1] > cool[0]

    exposure = add("exposure", stops=4)
    inverse = add("exposure", stops=-4)
    graph.connect(rgb, exposure, "in")
    graph.connect(exposure, inverse, "in")
    near(inverse, pixel(rgb))
    graph.set_parameter(exposure, "stops", -1)
    near(exposure, (*[round(value * 0.5) for value in pixel(rgb)[:3]], pixel(rgb)[3]))

    white = add("white_balance")
    neutral = add("solid", color=[0.3, 0.3, 0.3, 0.5])
    graph.connect(neutral, white, "in")
    assert graph.node_png(white) == graph.node_png(neutral)
    graph.set_parameter(white, "target", 2400)
    warmer = pixel(white)
    assert warmer[0] > warmer[1] > warmer[2] and warmer[3] == 128
    cooled = add("white_balance", source=2400)
    graph.connect(white, cooled, "in")
    near(cooled, pixel(neutral))
    graph.set_parameter(white, "target", 6504)
    graph.set_parameter(white, "space", "sRGB")
    graph.set_parameter(white, "tint", 1)
    near(white, (76, 107, 76, 128))

    for mode, level in (("Desaturation", 128), ("Average", 106), ("Max", 255), ("Min", 0)):
        graph.set_parameter(gray, "mode", mode)
        near(gray, (level, level, level, 128))

    mask = add("color_mask", fade=0)
    graph.connect(checker, mask, "in")
    frame = render(mask)
    assert frame.getpixel((40, 180)) == (128, 128, 128, 255)
    assert frame.getpixel((180, 180)) == (0, 0, 0, 255)
    graph.connect(checker, mask, "reference")
    assert render(mask).getpixel((180, 180)) == (255, 255, 255, 255)
    dark = add("solid", color=[0, 0, 0, 1])
    graph.connect(dark, mask, "reference")
    graph.set_parameter(mask, "distance", "Luminance")
    graph.set_parameter(mask, "threshold", 0.1126)
    graph.set_parameter(mask, "fade", 0.2)
    assert render(mask).getpixel((40, 180)) == (64, 64, 64, 255)

    normal = add("normal_sobel", strength=1)
    diagonal = add("glsl", source="vec4 material(vec2 uv) { return vec4(vec3((uv.x+uv.y)*0.5),1); }")
    graph.connect(diagonal, normal, "in")
    near(normal, (75, 75, 232, 255))
    graph.set_parameter(normal, "format", "DirectX")
    near(normal, (75, 180, 232, 255))
    graph.set_parameter(normal, "strength", 0)
    near(normal, (128, 128, 255, 255))

    uv_source = add("glsl", source="vec4 material(vec2 uv) { return vec4(uv,0,1); }")
    vector = add("solid", color=[1, 0.75, 0, 0])
    warp = add("vector_warp", amount=0.5)
    graph.connect(uv_source, warp, "in")
    assert graph.node_png(warp) == graph.node_png(uv_source)
    graph.connect(vector, warp, "vector")
    near(warp, (208, 239, 0, 255))
    frame = render(warp)
    assert frame.getpixel((192, 80))[0] == 64
    graph.set_parameter(warp, "boundary", "Clamp")
    assert render(warp).getpixel((192, 80))[0] == 255
    graph.set_parameter(warp, "format", "DirectX")
    near(warp, (208, 111, 0, 255))

    skew = add("skew", amount=1)
    graph.connect(uv_source, skew, "in")
    near(skew, (33, 175, 0, 255))
    assert render(skew).getpixel((0, 80)) == (0, 0, 0, 0)
    graph.set_parameter(skew, "axis", "Vertical")
    graph.set_parameter(skew, "align", "Top left")
    near(skew, (80, 95, 0, 255))

    postage = add("glsl", source=(
        "vec4 material(vec2 uv){ivec2 px=ivec2(uv*256);"
        "bool inside=px.x>=16&&px.x<80&&px.y>=136&&px.y<168;"
        "return inside ? vec4(0,0,0,1) : vec4(0);}"
    ))
    crop = add("auto_crop", filter="Nearest")
    graph.connect(postage, crop, "in")
    assert render(crop).getbbox() is None
    graph.set_parameter(crop, "detect", "Alpha")
    assert render(crop).getbbox() == (0, 64, 256, 192)
    graph.set_parameter(crop, "mode", "Center")
    assert render(crop).getbbox() == (96, 112, 160, 144)
    graph.set_parameter(crop, "mode", "Fill (stretch)")
    assert render(crop).getbbox() == (0, 0, 256, 256)

    polar = add("polar_transform", angle=90)
    unpolar = add("polar_transform", mode="Polar to Cartesian", angle=90)
    graph.connect(uv_source, polar, "in")
    graph.connect(polar, unpolar, "in")
    frame = render(unpolar)
    assert frame.getpixel((0, 0)) == (0, 0, 0, 0)
    near(unpolar, pixel(uv_source))
    for at in ((64, 128), (128, 32), (224, 128), (128, 224)):
        expected = render(uv_source).getpixel(at)
        assert all(abs(a-b) <= 1 for a, b in zip(frame.getpixel(at), expected))
    graph.set_parameter(polar, "angle", 0)
    near(polar, (93, 208, 0, 255))

    quad = add("quad_transform", filter="Nearest")
    graph.connect(uv_source, quad, "in")
    assert graph.node_png(quad) == graph.node_png(uv_source)
    graph.set_parameter(quad, "tl_x", 0.25)
    graph.set_parameter(quad, "tr_x", 0.75)
    frame = render(quad)
    assert frame.getpixel((8, 8)) == (0, 0, 0, 0)
    assert frame.getpixel((128, 80)) == (128, 133, 0, 255)
    trap = add("trapezoid_transform", top=0.5, filter="Nearest")
    graph.connect(uv_source, trap, "in")
    assert graph.node_png(trap) == graph.node_png(quad)
    graph.set_parameter(quad, "tl_x", 1)
    graph.set_parameter(quad, "background", [1, 0, 0, 0.5])
    near(quad, (255, 0, 0, 128))

    scatter = add("stamp_scatter", columns=2, rows=1, size=1.5, jitter=0,
                  size_variation=0, rotation_variation=0)
    graph.connect(rgb, scatter, "pattern_a")
    frame = render(scatter)
    assert frame.getpixel((0, 128)) == frame.getpixel((255, 128)) == (255, 64, 0, 191)
    assert frame.getpixel((64, 128)) == (255, 64, 0, 128)
    selection = add("scatter_mask", pattern="B")
    graph.connect(scatter, selection, "instances", "instances")
    near(selection, (0, 0, 0, 255))
    stamp_b = add("solid", color=[0, 0, 1, 0.25])
    graph.connect(stamp_b, scatter, "pattern_b")
    graph.set_parameter(scatter, "pattern_mix", 1)
    near(scatter, (0, 0, 255, 64))
    near(selection, (64, 64, 64, 255))
    graph.set_parameter(selection, "mode", "Binary")
    near(selection, (255, 255, 255, 255))
    graph.set_parameter(selection, "density", 0)
    near(selection, (0, 0, 0, 255))
    descriptor = add("invert", amount=0)
    graph.connect(scatter, descriptor, "in", "uv")
    assert render(descriptor).getpixel((64, 127)) == (128, 128, 255, 64)
    graph.connect(dark, scatter, "mask")
    assert render(scatter).getbbox() is None

    chroma = add("chrominance")
    graph.connect(rgb, chroma, "in")
    r, g, b, alpha = pixel(chroma)
    assert r == 255 and r > g > b and alpha == 128
    assert abs((0.2126*r + 0.7152*g + 0.0722*b) - 127.5) <= 1

    hdr_source = add("glsl", source=(
        "vec4 material(vec2 uv) { int i=int(uv.x*4);"
        "return i==0?vec4(-1,0,0,1):i==1?vec4(.5,.5,.5,1):"
        "i==2?vec4(2,0,0,1):vec4(-1,2,0,1); }"
    ))
    hdr = add("hdr_viewer")
    graph.connect(hdr_source, hdr, "in")
    frame = render(hdr)
    assert [frame.getpixel((x, 128)) for x in (32, 96, 160, 224)] == [
        (0, 217, 255, 255), (102, 102, 102, 255), (255, 107, 0, 255), (255, 0, 255, 255)]

    section = add("cross_section", position=0.25)
    graph.connect(uv_source, section, "in")
    frame = render(section)
    assert frame.getpixel((32, 192))[0] == 0 and frame.getpixel((224, 192))[0] == 255
    graph.set_parameter(section, "axis", "Vertical")
    graph.set_parameter(section, "style", "Line")
    frame = render(section)
    assert frame.getpixel((128, 150))[0] > 200 and frame.getpixel((128, 140))[0] == 0

    extension = add("extend_shape", mode="Forward", distance=0.25)
    graph.connect(uv_source, extension, "in")
    frame = render(extension)
    assert [frame.getpixel((x, 128))[0] for x in (64, 160, 224)] == [64, 128, 160]
    graph.set_parameter(extension, "mode", "Both directions")
    frame = render(extension)
    assert [frame.getpixel((x, 128))[0] for x in (64, 128, 224)] == [96, 128, 192]

    n_ramp = add("glsl", source="vec4 material(vec2 uv) { return vec4(0.5,uv.y,1,1); }")
    curved = add("curvature_smooth", radius=4, strength=8)
    graph.connect(n_ramp, curved, "normal")
    convex, concave = (add("invert", amount=0) for _ in range(2))
    graph.connect(curved, convex, "in", "convexity")
    graph.connect(curved, concave, "in", "concavity")
    near(curved, (159, 159, 159, 255))
    near(convex, (64, 64, 64, 255))
    near(concave, (0, 0, 0, 255))
    graph.set_parameter(curved, "format", "DirectX")
    near(curved, (96, 96, 96, 255))
    near(concave, (64, 64, 64, 255))

    slope = add("solid", color=[0.8, 0.5, 0.9, 1])
    facing = add("normal_facing")
    graph.connect(slope, facing, "normal")
    near(facing, (204, 204, 204, 255))
    rotation = add("normal_rotate", angle=90)
    graph.connect(slope, rotation, "normal")
    near(rotation, (128, 204, 229, 255))
    graph.set_parameter(rotation, "format", "DirectX")
    near(rotation, (128, 51, 229, 255))
    graph.connect(dark, rotation, "rotation_map")
    near(rotation, pixel(slope))

    transformed = add("normal_transform", angle=90, scale_x=2)
    graph.connect(slope, transformed, "in")
    near(transformed, (128, 172, 247, 255))
    graph.set_parameter(transformed, "x", 0.5)
    assert pixel(transformed) == (0, 0, 0, 0)

    physical = add("normal_world", depth=5, width=10, height=5)
    graph.connect(diagonal, physical, "height")
    near(physical, (100, 72, 239, 255))
    graph.set_parameter(physical, "sampling", "Sobel")
    near(physical, (100, 72, 239, 255))
    graph.set_parameter(physical, "format", "DirectX")
    near(physical, (100, 183, 239, 255))

    height_mix = add("height_normal_blend")
    graph.connect(diagonal, height_mix, "height")
    near(height_mix, (75, 75, 232, 255))
    graph.connect(slope, height_mix, "normal")
    assert pixel(height_mix) != pixel(slope)
    graph.set_parameter(height_mix, "strength", 0)
    near(height_mix, pixel(slope))

    wave_normals = add("glsl", source=(
        "vec4 material(vec2 uv){float t=6.283185307;"
        "vec2 d=vec2(-.15*t*sin(uv.x*t),.2*t*cos(uv.y*2*t));"
        "return vec4(.5+.5*normalize(vec3(-d,1)),1);}"
    ))
    reconstruction = add("normal_to_height")
    graph.connect(slope, reconstruction, "normal")
    near(reconstruction, (128, 128, 128, 255))
    graph.connect(wave_normals, reconstruction, "normal")
    frame = render(reconstruction)
    for (x, y) in ((0, 0), (255, 255), (128, 96), (12, 182), (101, 205)):
        u, v = (x+0.5)/256, (255.5-y)/256
        expected = round(255*(0.5+0.15*cos(tau*u)+0.10*sin(2*tau*v)))
        assert abs(frame.getpixel((x, y))[0]-expected) <= 1
    graph.set_parameter(reconstruction, "format", "DirectX")
    x, y = 0, 96
    u, v = (x+0.5)/256, (255.5-y)/256
    expected = round(255*(0.5+0.15*cos(tau*u)-0.10*sin(2*tau*v)))
    assert abs(render(reconstruction).getpixel((x, y))[0]-expected) <= 1
    graph.set_parameter(reconstruction, "normalize", "Normalize to 0-1")
    assert render(reconstruction).getextrema()[0] == (0, 255)
    graph.set_parameter(reconstruction, "strength", 0)
    near(reconstruction, (128, 128, 128, 255))

    seeds = add("glsl", source=(
        "vec4 material(vec2 uv){int x=int(uv.x*256);"
        "return vec4(x==127?.95:.05,.25,1,float(x==127||x==129));}"
    ))
    spread = add("diffusion", iterations=1, distance=0.01, mode="UV")
    graph.connect(seeds, spread, "in")
    frame = render(spread)
    r, g, b, a = frame.getpixel((128, 128))
    assert 127 <= r <= 128 and (g, b, a) == (64, 0, 255)
    assert frame.getpixel((125, 128)) == (0, 0, 0, 0)
    graph.set_parameter(spread, "mode", "Periodic UV")
    r, g, b, a = render(spread).getpixel((128, 128))
    assert (r <= 1 or r >= 254) and (g, b, a) == (64, 0, 255)
    graph.connect(dark, spread, "intensity")
    frame = render(spread)
    assert frame.getpixel((128, 128)) == (0, 0, 0, 0)
    assert frame.getpixel((127, 128)) == (242, 64, 0, 255)

    reaction_seed = add("glsl", source=(
        "vec4 material(vec2 uv) { return vec4(vec3(float(uv.x<1.0/256)),1); }"
    ))
    reaction = add("reaction_diffusion", iterations=0, radius=1)
    graph.connect(reaction_seed, reaction, "in")
    frame = render(reaction)
    assert frame.getpixel((0, 128)) == (128, 128, 128, 255)
    assert frame.getpixel((255, 128)) == (0, 0, 0, 255)
    graph.set_parameter(reaction, "iterations", 1)
    frame = render(reaction)
    assert frame.getpixel((1, 128)) == frame.getpixel((255, 128)) == (16, 16, 16, 255)
    assert frame.getpixel((128, 128)) == (0, 0, 0, 255)

    tone = add("solid", color=[0.25, 0.25, 0.25, 0.5])
    levels = add("levels", input_black=0.125, input_white=0.625, gamma=2,
                 output_black=0.2, output_white=0.8)
    tonal_range = add("histogram_range", position=0.5, range=0.4)
    scan = add("histogram_scan", contrast=1)
    select = add("histogram_select", position=0.4375, range=0.5, contrast=0.5)
    shift = add("histogram_shift", position=1)
    for node in (levels, tonal_range, scan, select, shift):
        graph.connect(tone, node, "in")
    near(levels, (128, 128, 128, 128))
    near(tonal_range, (102, 102, 102, 128))
    near(scan, (0, 0, 0, 128))
    position_map = add("solid", color=[0.8, 0.8, 0.8, 1])
    contrast_map = add("solid", color=[1, 1, 1, 1])
    graph.set_parameter(scan, "contrast", 0)
    graph.connect(position_map, scan, "position_map")
    near(scan, (217, 217, 217, 128))
    graph.connect(contrast_map, scan, "contrast_map")
    near(scan, (255, 255, 255, 128))
    graph.set_parameter(scan, "invert", True)
    near(scan, (0, 0, 0, 128))
    near(select, (128, 128, 128, 128))
    graph.set_parameter(select, "contrast", 1)
    near(select, (255, 255, 255, 128))
    near(shift, (64, 64, 64, 128))
    graph.set_parameter(shift, "position", 0.875)
    near(shift, (32, 32, 32, 128))

    warm = add("solid", color=[0.8, 0.2, 0.2, 0.5])
    hsl = add("hsl", hue=120)
    recolor = add("replace_color")
    for node in (hsl, recolor):
        graph.connect(warm, node, "in")
        near(node, (51, 204, 51, 128))
    graph.set_parameter(hsl, "saturation", 0)
    graph.set_parameter(hsl, "lightness", 0.125)
    near(hsl, (159, 159, 159, 128))
    graph.set_parameter(recolor, "target", [0.5, 0.5, 0.5])
    near(recolor, pixel(warm))

    high = add("highpass", radius=18)
    graph.connect(step, high, "in")
    frame = render(high)
    assert frame.getpixel((32, 64)) == (128, 128, 128, 128)
    assert frame.getpixel((127, 64))[0] < 85 and frame.getpixel((128, 64))[0] > 170
    graph.set_parameter(high, "radius", 0)
    near(high, (128, 128, 128, 128))
    graph.connect(tone, high, "in")
    graph.set_parameter(high, "mode", "Cancel lighting")
    near(high, (128, 128, 128, 128))

    normal_ramp = add("glsl", source="vec4 material(vec2 uv){return vec4(0.5,0.25+0.5*uv.y,1,1);}")
    curve = add("curvature", radius=8)
    near(curve, (128, 128, 128, 255))
    graph.connect(normal_ramp, curve, "normal")
    near(curve, (143, 143, 143, 255))
    graph.set_parameter(curve, "kernel", "Sobel")
    near(curve, (143, 143, 143, 255))
    graph.set_parameter(curve, "format", "DirectX")
    near(curve, (112, 112, 112, 255))

    ramp = add("glsl", source="vec4 material(vec2 uv){return vec4(vec3(uv.x),1);}")
    emboss = add("emboss", depth=16, angle=0)
    graph.connect(warm, emboss, "in")
    near(emboss, pixel(warm))
    graph.connect(step, emboss, "height")
    shaded = render(emboss).getpixel((127, 64))
    assert shaded[0] < pixel(warm)[0] and shaded[3] == 128, shaded

    slope = add("slope_blur", distance=16)
    graph.connect(ramp, slope, "in")
    near(slope, pixel(ramp))
    graph.connect(ramp, slope, "slope")
    assert 69 <= pixel(slope)[0] <= 74
    graph.set_parameter(slope, "mode", "Min")
    assert 62 <= pixel(slope)[0] <= 66
    graph.set_parameter(slope, "mode", "Max")
    near(slope, pixel(ramp))

    variable = add("nonuniform_blur", radius=16)
    graph.connect(step, variable, "in")
    assert graph.node_png(variable) == graph.node_png(step)
    graph.connect(contrast_map, variable, "blur_map")
    softened = render(variable).getpixel((127, 64))
    assert 100 < softened[0] < 165 and softened[3] == 128, softened

    warp = add("directional_warp", strength=0.25, angle_span=180)
    graph.connect(ramp, warp, "in")
    near(warp, (144, 144, 144, 255))
    half_angle = add("solid", color=[0.5, 0.5, 0.5, 1])
    graph.connect(half_angle, warp, "angle_map")
    near(warp, pixel(ramp))
    graph.set_parameter(warp, "angle_span", 0)
    graph.set_parameter(warp, "trail", 0.5)
    graph.set_parameter(warp, "trail_mode", "Max")
    near(warp, (176, 176, 176, 255))

    signal = add("glsl", source=(
        "vec4 material(vec2 uv){ivec2 p=ivec2(uv*256);"
        "if(p==ivec2(31,163))return vec4(vec3(0.25),1);"
        "if(p==ivec2(202,13))return vec4(vec3(0.75),0.5);"
        "if(p.x<2)return vec4(1,1,1,0);return vec4(vec3(0.5),1);}"
    ))
    auto = add("auto_levels")
    extrema = add("min_max")
    manual = add("levels")
    for node in (auto, extrema, manual):
        graph.connect(signal, node, "in")
    graph.connect(extrema, manual, "black_map", "min")
    graph.connect(extrema, manual, "white_map", "max")
    near(extrema, (64, 64, 64, 255))
    assert graph.node_png(manual) == graph.node_png(auto)
    adjusted = render(auto)
    assert adjusted.getpixel((31, 92)) == (0, 0, 0, 255)
    assert adjusted.getpixel((202, 242)) == (255, 255, 255, 128)
    assert adjusted.getpixel((0, 80)) == (255, 255, 255, 0)
    near(auto, (128, 128, 128, 255))
    graph.connect(warm, auto, "in")
    near(auto, pixel(warm))

    box = add("glsl", source=(
        "vec4 material(vec2 uv){vec2 p=step(abs(uv-0.5),vec2(0.25));"
        "return vec4(vec3(p.x*p.y),1);}"
    ))
    shadow = add("shadow_mask", distance=32, angle=0, softness=0)
    graph.connect(box, shadow, "in")
    shifted = render(shadow)
    assert shifted.getpixel((95, 128)) == (0, 0, 0, 255)
    assert shifted.getpixel((96, 128)) == (255, 255, 255, 255)
    assert shifted.getpixel((223, 128))[0] == 255
    assert shifted.getpixel((224, 128))[0] == 0
    graph.set_parameter(shadow, "softness", 12)
    soft = render(shadow)
    assert 135 <= soft.getpixel((90, 128))[0] <= 150
    assert soft.getpixel((83, 128))[0] == 0
    graph.set_parameter(shadow, "angle", 90)
    up = render(shadow)
    assert up.getpixel((128, 40))[0] == 255
    assert up.getpixel((128, 178))[0] == 0
    full = add("solid", color=[1, 1, 1, 0.4])
    graph.connect(full, shadow, "in")
    assert render(shadow).getextrema() == ((0, 0), (0, 0), (0, 0), (255, 255))
    graph.set_parameter(shadow, "threshold", 0.3)
    clipped = render(shadow)
    assert clipped.getpixel((128, 128))[0] == 255
    assert clipped.getpixel((128, 250))[0] == 0
    distance = add("mask_distance", radius=8)
    bevel = add("bevel", width=8, profile="Linear")
    normal_out = add("invert", amount=0)
    graph.connect(box, distance, "in")
    graph.connect(box, bevel, "in")
    graph.connect(bevel, normal_out, "in", "normal")
    edt = render(distance)
    for x, expected in ((40, 0), (63, 120), (64, 135), (71, 247), (80, 255)):
        assert abs(edt.getpixel((x, 128))[0]-expected) <= 1, (x, edt.getpixel((x, 128)))
    assert abs(render(bevel).getpixel((67, 128))[0]-112) <= 1
    nx, ny, nz, alpha = render(normal_out).getpixel((67, 128))
    assert 82 <= nx <= 84 and 127 <= ny <= 128 and nz >= 246 and alpha == 255
    graph.set_parameter(bevel, "format", "DirectX")
    assert render(normal_out).getpixel((128, 67))[1] < 128
    graph.set_parameter(bevel, "width", -8)
    assert abs(render(bevel).getpixel((60, 128))[0]-143) <= 1

    tile = add("tile_pattern", columns=2, rows=2, size=0.7)
    unsplit = render(tile)
    assert unsplit.getpixel((64, 64)) == (255, 255, 255, 255)
    assert unsplit.getpixel((128, 128)) == (0, 0, 0, 255)
    graph.set_parameter(tile, "split", 1)
    assert render(tile).tobytes() != unsplit.tobytes()
    graph.set_parameter(tile, "split", 0)
    graph.set_parameter(tile, "pattern", "Image")
    graph.connect(warm, tile, "pattern")
    near(tile, (102, 26, 26, 255))
    graph.set_parameter(tile, "skip", 1)
    near(tile, (0, 0, 0, 255))

    gaussian = add("gaussian_pattern", sigma_x=0.125, sigma_y=0.25)
    bell = render(gaussian)
    assert bell.getpixel((128, 128))[0] == 255
    assert 155 <= bell.getpixel((159, 128))[0] <= 160
    assert 155 <= bell.getpixel((128, 64))[0] <= 160
    graph.set_parameter(gaussian, "columns", 2)
    assert render(gaussian).getpixel((64, 128)) == render(gaussian).getpixel((192, 128))

    scratches = add("scratches", density=0)
    assert render(scratches).getextrema()[0] == (0, 0)
    graph.set_parameter(scratches, "density", 1)
    scratched = graph.node_png(scratches)
    assert decoded(scratched).getextrema()[0][1] >= 220
    graph.set_parameter(scratches, "seed", 17)
    assert graph.node_png(scratches) != scratched
    graph.set_parameter(scratches, "seed", 0)
    assert graph.node_png(scratches) == scratched

    starburst = add("starburst", branches=9, variation=0, radius=0.44)
    rays = render(starburst)
    assert rays.getpixel((128, 128))[0] >= 210
    assert rays.getpixel((186, 128))[0] > 100 and rays.getpixel((228, 228))[0] == 0
    graph.set_parameter(starburst, "angle", 20)
    assert render(starburst).getpixel((186, 128))[0] < 15

    polygon = add("polygon_slices", sides=4, radius=0.42)
    poly = render(polygon)
    assert poly.getpixel((128, 128))[0] == 255 and poly.getpixel((218, 128))[0] == 0
    graph.set_parameter(polygon, "angle", 45)
    assert pixel(polygon, (218, 128))[0] == 255
    graph.set_parameter(polygon, "angle", 0)
    graph.set_parameter(polygon, "explode", 0.6)
    assert pixel(polygon, (128, 128))[0] == 0 and pixel(polygon, (175, 128))[0] == 255
    graph.set_parameter(polygon, "slice_size", 0)
    assert render(polygon).getextrema()[0] == (0, 0)
    graph.set_parameter(polygon, "slice_size", 1)
    graph.set_parameter(polygon, "explode", 0)
    graph.set_parameter(polygon, "tiles", 2)
    graph.set_parameter(polygon, "profile", "Raised")
    raised = render(polygon)
    assert raised.crop((0, 0, 128, 128)).tobytes() == raised.crop((128, 128, 256, 256)).tobytes()
    assert raised.getpixel((64, 64))[0] > 245
    assert 50 < raised.getpixel((88, 64))[0] < 125
    graph.set_parameter(polygon, "curve", 0.5)
    assert pixel(polygon, (88, 64))[0] < raised.getpixel((88, 64))[0]
    graph.set_parameter(polygon, "profile", "Recessed")
    assert pixel(polygon, (64, 64))[0] < 20 and pixel(polygon, (88, 64))[0] > 220

    mapper = add("shape_mapper", segments=4, radius=0.34, width=0.09)
    graph.connect(warm, mapper, "in")
    circle = render(mapper)
    assert circle.getpixel((128, 128)) == (0, 0, 0, 0)
    assert circle.getpixel((189, 67)) == pixel(warm)
    graph.set_parameter(mapper, "shape", "Polygon")
    assert render(mapper).getpixel((189, 67)) == (0, 0, 0, 0)

    crystal = add("crystal_noise", scale=8, seed=2)
    facets = render(crystal)
    assert facets.getextrema()[0][0] < 5 and facets.getextrema()[0][1] > 130
    graph.set_parameter(crystal, "mode", "Creases")
    creases = render(crystal)
    assert creases.getextrema()[0] == (0, 255) and creases.tobytes() != facets.tobytes()

    reflected = add("axial_gradient", profile="Reflected", start_x=0.25, start_y=0.5,
                    end_x=0.75, end_y=0.5)
    frame = render(reflected)
    assert frame.getpixel((20, 128))[0] == frame.getpixel((230, 128))[0] == 0
    assert frame.getpixel((127, 128))[0] == frame.getpixel((128, 128))[0] >= 252
    graph.set_parameter(reflected, "start_x", 0)
    graph.set_parameter(reflected, "end_x", 1)
    graph.set_parameter(reflected, "repeats", 2)
    graph.set_parameter(reflected, "peak", 0.25)
    triangle = render(reflected)
    assert triangle.crop((0, 0, 128, 256)).tobytes() == triangle.crop((128, 0, 256, 256)).tobytes()
    assert triangle.getpixel((32, 128))[0] > 250 and triangle.getpixel((64, 128))[0] < 176
    graph.set_parameter(reflected, "profile", "Rounded")
    rounded = render(reflected)
    assert rounded.getpixel((64, 128))[0] > triangle.getpixel((64, 128))[0] + 40
    graph.set_parameter(reflected, "end_x", 0)
    assert render(reflected).getextrema()[0] == (0, 0)

    waveform = add("waveform", source="Cosine", samples=8, frequency=1,
                   minimum=0, maximum=0.8, fill=0.75)
    bars = render(waveform)
    assert bars.getpixel((16, 45))[0] == 255
    assert bars.getpixel((112, 45))[0] == bars.getpixel((31, 128))[0] == 0
    graph.set_parameter(waveform, "phase", 1)
    assert render(waveform).tobytes() == bars.tobytes()
    graph.set_parameter(waveform, "phase", 0.5)
    assert pixel(waveform, (16, 45))[0] == 0 and pixel(waveform, (112, 45))[0] == 255
    graph.set_parameter(waveform, "stamp", "Diamond")
    assert pixel(waveform, (121, 45))[0] == 0 and pixel(waveform, (112, 45))[0] > 200
    graph.set_parameter(waveform, "source", "Signal map")
    assert render(waveform).getextrema()[0] == (0, 0)
    signal = add("glsl", source="vec4 material(vec2 uv){return vec4(vec3(step(0.5,uv.x)),1);}")
    graph.connect(signal, waveform, "signal")
    graph.set_parameter(waveform, "phase", 0)
    graph.set_parameter(waveform, "stamp", "Bar")
    graph.set_parameter(waveform, "alignment", "Bottom")
    assert pixel(waveform, (16, 220))[0] == 0
    assert pixel(waveform, (176, 220))[0] == 255 and pixel(waveform, (176, 30))[0] == 0

    blue = add("blue_noise", seed=19)
    blue_image = render(blue).getchannel("R")
    graph.set_parameter(blue, "strength", 0)
    white_image = render(blue).getchannel("R")

    def variance(channel):
        values = list(channel.getdata())
        mean = sum(values) / len(values)
        return sum((value - mean) ** 2 for value in values) / len(values)

    blue_energy = variance(blue_image)
    white_energy = variance(white_image)
    assert 0.8 < blue_energy / white_energy < 1.2
    assert (variance(blue_image.resize((32, 32), Image.Resampling.BOX)) / blue_energy
            < 0.35 * variance(white_image.resize((32, 32), Image.Resampling.BOX)) / white_energy)
    graph.set_parameter(blue, "strength", 1)
    graph.set_parameter(blue, "seed", 20)
    assert render(blue).getchannel("R").tobytes() != blue_image.tobytes()
    graph.set_parameter(blue, "seed", 19)
    assert render(blue).getchannel("R").tobytes() == blue_image.tobytes()

    caustics = add("caustics", ior=1, gain=0.4, height_scale=0.13, distance=0.23, radius=1)
    assert render(caustics).getextrema() == ((0, 0), (0, 0), (0, 0), (255, 255))
    flat_height = add("solid", color=[0.5, 0.5, 0.5, 1])
    graph.connect(flat_height, caustics, "height")
    assert render(caustics).getextrema()[0] == (102, 102)
    graph.set_parameter(caustics, "radius", 3)
    assert render(caustics).crop((4, 4, 252, 252)).getextrema()[0] == (102, 102)
    lens = add("glsl", source=(
        "vec4 material(vec2 uv){float h=0.5+0.24*cos(18.849556*uv.x)"
        "+0.24*cos(18.849556*uv.y); return vec4(vec3(h),1);}"
    ))
    graph.connect(lens, caustics, "height")
    assert render(caustics).crop((4, 4, 252, 252)).getextrema()[0] == (102, 102)
    graph.set_parameter(caustics, "ior", 1.45)
    focused = render(caustics).crop((16, 16, 240, 240))
    assert focused.getextrema()[0][0] < 35 and focused.getextrema()[0][1] >= 245
    attenuated = add("exposure", stops=-2)
    graph.connect(caustics, attenuated, "in")
    assert render(attenuated).getextrema()[0][1] > 64
    graph.connect(flat_height, caustics, "height")
    graph.set_parameter(caustics, "source", "Point")
    assert render(caustics).crop((16, 16, 240, 240)).getextrema()[0][1] < 95

    positions = add("glsl", source=(
        "vec4 material(vec2 uv){return vec4(uv,0.25,uv.x<0.1 ? 0.0 : 0.5);}"
    ))
    volume_ramp = add("volume_gradient", start=[0, 0, 0], end=[0, 0, 1], slice=0.75)
    near(volume_ramp, (191, 191, 191, 255))
    graph.connect(positions, volume_ramp, "position")
    near(volume_ramp, (64, 64, 64, 128))
    assert render(volume_ramp).getpixel((12, 128)) == (0, 0, 0, 0)

    volume_mask = add("volume_mask", shape="Box", radius_x=0.3, radius_y=0.1, feather=0)
    assert render(volume_mask).getpixel((169, 128))[0] == 255
    assert render(volume_mask).getpixel((128, 169))[0] == 0
    graph.set_parameter(volume_mask, "rotation_z", 90)
    assert render(volume_mask).getpixel((169, 128))[0] == 0
    assert render(volume_mask).getpixel((128, 169))[0] == 255
    graph.set_parameter(volume_mask, "slice", -0.25)
    assert render(volume_mask).getextrema()[0] == (0, 0)

    volume_cells = add("volume_cells", scale=1, jitter=0)
    near(volume_cells, (67, 67, 67, 255))
    graph.set_parameter(volume_cells, "metric", "Manhattan")
    near(volume_cells, (95, 95, 95, 255))
    graph.set_parameter(volume_cells, "style", "Second")
    assert pixel(volume_cells)[0] > 190
    second = pixel(volume_cells)[0]
    graph.set_parameter(volume_cells, "style", "Product")
    assert abs(pixel(volume_cells)[0] - round(95 * second / 255)) <= 1
    graph.set_parameter(volume_cells, "style", "Ratio")
    ratio = pixel(volume_cells)[0]
    assert abs(ratio - round(95 * 255 / second)) <= 2
    graph.set_parameter(volume_cells, "invert", True)
    near(volume_cells, (255 - ratio, 255 - ratio, 255 - ratio, 255))
    graph.set_parameter(volume_cells, "octaves", 3)
    assert abs(pixel(volume_cells)[0] - (255 - ratio)) > 5
    graph.connect(positions, volume_cells, "position")
    assert render(volume_cells).getpixel((12, 128)) == (0, 0, 0, 0)
    assert pixel(volume_cells)[3] == 128

    cells = add("cellular_pattern", scale=4, jitter=0, wall=0.075)
    hard = render(cells)
    assert hard.getpixel((63, 32))[0] == 0
    assert hard.getpixel((55, 32))[0] == 255
    assert hard.crop((0, 0, 64, 64)).tobytes() == hard.crop((192, 192, 256, 256)).tobytes()
    graph.set_parameter(cells, "wall", 0.2)
    assert render(cells).getpixel((55, 32))[0] == 0
    graph.set_parameter(cells, "style", "Soft walls")
    graph.set_parameter(cells, "softness", 0.25)
    soft = render(cells)
    assert any(0 < value < 255 for value in soft.getchannel("R").getdata())
    graph.set_parameter(cells, "invert", True)
    assert all(abs(a + b - 255) <= 1 for a, b in zip(
        soft.getchannel("R").getdata(), render(cells).getchannel("R").getdata()
    ))
    graph.set_parameter(cells, "invert", False)
    graph.set_parameter(cells, "style", "Flat cells")
    flat = render(cells)
    assert flat.getpixel((0, 0)) == flat.getpixel((63, 63))
    graph.set_parameter(cells, "color_seed", 17)
    assert render(cells).tobytes() != flat.tobytes()
    graph.connect(positions, cells, "in")
    sampled = render(cells)
    assert sampled.getpixel((0, 64)) == sampled.getpixel((63, 127))
    assert all(abs(a - b) <= 1 for a, b in zip(
        sampled.getpixel((0, 64)), (32, 159, 64, 128),
    ))

    aliased = add("glsl", source=(
        "vec4 material(vec2 uv){return uv.x+0.6*uv.y<0.8 "
        "? vec4(1,0,0,1) : vec4(0,1,0,0);}"
    ))
    aa = add("fxaa")
    graph.connect(aliased, aa, "in")
    smoothed = render(aa)
    transition = [(r, g, b) for r, g, b, a in smoothed.getdata() if 0 < a < 255]
    assert len(transition) > 100 and set(transition) == {(255, 0, 0)}
    assert smoothed.getpixel((20, 128)) == pixel(aliased, (20, 128))
    assert smoothed.getpixel((232, 128)) == pixel(aliased, (232, 128))
    graph.set_parameter(aa, "amount", 0)
    assert render(aa).tobytes() == render(aliased).tobytes()
    graph.set_parameter(aa, "amount", 1)
    graph.set_parameter(aa, "threshold", 1)
    assert render(aa).tobytes() == render(aliased).tobytes()
    graph.set_parameter(aa, "threshold", 0.08)
    graph.set_parameter(aliased, "source",
                        "vec4 material(vec2 uv){return vec4(vec3(step(0.5,uv.x)),1);}")
    assert render(aa).tobytes() == render(aliased).tobytes()

    curvature_input = add("glsl", source=(
        "vec4 material(vec2 uv){float v=uv.x<0.25 ? 0.0 : uv.x<0.5 ? 0.5 : 1.0; "
        "return vec4(vec3(v),uv.y>0.9 ? 0.0 : 1.0);}"
    ))
    curvature_mask = add("curvature_mask", convex_threshold=1, concave=0.5)
    near(curvature_mask, (0, 0, 0, 255))
    graph.connect(curvature_input, curvature_mask, "curvature")
    near(curvature_mask, (128, 128, 128, 255), (32, 128))
    near(curvature_mask, (0, 0, 0, 255), (96, 128))
    near(curvature_mask, (255, 255, 255, 255), (192, 128))
    assert sum(pixel(curvature_mask, (192, y))[0] for y in (0, 255)) == 255
    graph.set_parameter(curvature_mask, "breakup", 1)
    broken_up = render(curvature_mask).crop((150, 50, 240, 190))
    assert broken_up.getextrema()[0][1] - broken_up.getextrema()[0][0] > 60
    graph.set_parameter(curvature_mask, "seed", 42)
    assert render(curvature_mask).crop((150, 50, 240, 190)).tobytes() != broken_up.tobytes()
    quarter = add("glsl", source="vec4 material(vec2 uv){return vec4(vec3(0.5),0.5);}")
    graph.connect(quarter, curvature_mask, "variation")
    near(curvature_mask, (64, 64, 64, 255), (192, 128))
    graph.connect(quarter, curvature_mask, "mask")
    near(curvature_mask, (16, 16, 16, 255), (192, 128))

    baked_ao = add("glsl", source=(
        "vec4 material(vec2 uv){return vec4(vec3(uv.x<0.25 ? 0.0 : 0.5),1);}"
    ))
    baked_normal = add("glsl", source=(
        "vec4 material(vec2 uv){return vec4(0.5,uv.x<0.5 ? 1.0 : 0.0,0.5,1);}"
    ))
    deposition = add("deposition_mask", occlusion=1, breakup=0)
    graph.connect(baked_ao, deposition, "ao")
    near(deposition, (0, 0, 0, 255))
    graph.connect(curvature_input, deposition, "curvature")
    near(deposition, (255, 255, 255, 255), (32, 128))
    near(deposition, (128, 128, 128, 255), (96, 128))
    near(deposition, (0, 0, 0, 255), (192, 128))
    graph.set_parameter(deposition, "profile", "Upward dust")
    near(deposition, (0, 0, 0, 255))
    graph.connect(baked_normal, deposition, "normal")
    near(deposition, (255, 255, 255, 255), (32, 128))
    near(deposition, (128, 128, 128, 255), (96, 128))
    near(deposition, (0, 0, 0, 255), (192, 128))
    graph.set_parameter(deposition, "occlusion", 0)
    near(deposition, (255, 255, 255, 255), (96, 128))
    graph.set_parameter(deposition, "breakup", 1)
    graph.connect(quarter, deposition, "variation")
    near(deposition, (64, 64, 64, 255), (96, 128))
    graph.connect(quarter, deposition, "mask")
    near(deposition, (16, 16, 16, 255), (96, 128))

    volume_noise = add("volume_noise", scale=6, octaves=1, seed=17)
    perlin = graph.node_png(volume_noise)
    graph.set_parameter(volume_noise, "gain", 0)
    graph.set_parameter(volume_noise, "octaves", 4)
    assert graph.node_png(volume_noise) == perlin
    graph.set_parameter(volume_noise, "slice", 0.7)
    assert graph.node_png(volume_noise) != perlin
    graph.connect(positions, volume_noise, "position")
    graph.set_parameter(volume_noise, "basis", "Simplex")
    simplex = render(volume_noise)
    assert simplex.getpixel((12, 128)) == (0, 0, 0, 0)
    assert simplex.getextrema()[0][1] >= 185 and pixel(volume_noise)[3] == 128
    graph.set_parameter(volume_noise, "basis", "Ridged")
    assert render(volume_noise).tobytes() != simplex.tobytes()

    outline = add("shape_effect", radius=4, opacity=1, effect_color=[1, 0, 0])
    graph.connect(box, outline, "in")
    drawn = render(outline)
    assert drawn.getpixel((60, 128)) == (255, 0, 0, 255)
    assert drawn.getpixel((58, 128))[3] == 0
    assert drawn.getpixel((64, 128)) == (255, 255, 255, 255)
    graph.set_parameter(outline, "mode", "Glow")
    graph.set_parameter(outline, "radius", 8)
    graph.set_parameter(outline, "spread", 0)
    assert 125 <= render(outline).getpixel((60, 128))[3] <= 160
    graph.set_parameter(outline, "mode", "Drop Shadow")
    graph.set_parameter(outline, "offset_x", 16)
    graph.set_parameter(outline, "offset_y", 0)
    assert render(outline).getpixel((201, 128)) == (255, 0, 0, 255)

    radial_blur = add("radial_blur", angle=120, samples=1)
    graph.connect(step, radial_blur, "in")
    assert graph.node_png(radial_blur) == graph.node_png(step)
    graph.set_parameter(radial_blur, "samples", 33)
    spinning = render(radial_blur)
    assert 100 <= spinning.getpixel((126, 38))[0] <= 150
    graph.set_parameter(radial_blur, "mode", "Zoom")
    assert render(radial_blur).tobytes() != spinning.tobytes()

    anisotropic = add("anisotropic_blur", radius=20, anisotropy=1, angle=90)
    graph.connect(step, anisotropic, "in")
    assert graph.node_png(anisotropic) == graph.node_png(step)
    graph.set_parameter(anisotropic, "angle", 0)
    assert 100 < render(anisotropic).getpixel((127, 64))[0] < 160

    multidirectional = add("multi_directional_warp", strength=0.125, axes="Four")
    graph.connect(ramp, multidirectional, "in")
    near(multidirectional, pixel(ramp))
    graph.set_parameter(multidirectional, "mode", "Min")
    near(multidirectional, (48, 48, 48, 255))

    bottom = add("solid", color=[0.25, 0.25, 0.25, 1])
    top = add("solid", color=[0.75, 0.75, 0.75, 1])
    height_blend = add("height_blend", opacity=0.5)
    blend_mask = add("invert", amount=0)
    graph.connect(top, height_blend, "top")
    graph.connect(bottom, height_blend, "bottom")
    graph.connect(height_blend, blend_mask, "in", "mask")
    near(height_blend, (128, 128, 128, 255))
    near(blend_mask, (128, 128, 128, 255))
    graph.set_parameter(height_blend, "offset", -0.75)
    near(height_blend, (64, 64, 64, 255))
    near(blend_mask, (0, 0, 0, 255))

    gradient_map = add("gradient_map", low=[1, 0, 0], middle=[0, 1, 0])
    graph.connect(tone, gradient_map, "in")
    near(gradient_map, (128, 128, 0, 128))
    graph.connect(warm, gradient_map, "ramp")
    near(gradient_map, pixel(warm))

    winding = add("glsl", source=(
        "vec4 material(vec2 uv){ivec2 p=ivec2(uv*256);"
        "int y=p.y-8; int side=(y/8)%2==0?245:8;"
        "bool line=y>=0&&y<=152&&y%8==0&&p.x>=8&&p.x<=245;"
        "bool turn=y>=0&&y<152&&p.x==side;"
        "bool dot=p==ivec2(225,220)||p==ivec2(226,221);"
        "return vec4(vec3(float(line||turn||dot)),1);}"
    ))
    labels = add("flood_fill")
    graph.connect(winding, labels, "in")
    regions = render(labels)
    for y in range(256):
        py = 255-y
        for x in range(256):
            delta = py-8
            if ((0 <= delta <= 152 and delta % 8 == 0 and 8 <= x <= 245)
                    or (0 <= delta < 152 and x == (245 if delta//8 % 2 == 0 else 8))):
                expected = (8, 8, 0, 255)
            elif (x, py) in {(225, 220), (226, 221)}:
                expected = (x, py, 0, 255)
            else:
                expected = (0, 0, 0, 0)
            assert regions.getpixel((x, y)) == expected, (x, y, regions.getpixel((x, y)), expected)
    graph.set_parameter(labels, "connectivity", "Edges and corners")
    assert render(labels).getpixel((226, 255-221)) == (225, 220, 0, 255)
    indices = add("region_index")
    graph.connect(labels, indices, "labels")
    frame = render(indices)
    assert frame.getpixel((8, 255-8)) == (0, 0, 0, 255)
    assert frame.getpixel((226, 255-221)) == (128, 128, 128, 255)
    assert frame.getpixel((227, 255-221)) == (0, 0, 0, 0)

    dots = add("glsl", source=(
        "vec4 material(vec2 uv){ivec2 p=ivec2(uv*256);"
        "return vec4(vec3(float(p.x%2==0&&p.y%2==0)),1);}"
    ))
    graph.connect(dots, labels, "in")
    graph.set_parameter(indices, "mode", "Packed RG")
    frame = render(indices)
    for rank in (255, 256, 2049, 16383):
        assert frame.getpixel((2*(rank%128), 255-2*(rank//128))) == (rank%256, rank//256, 0, 255)

    graph.connect(box, labels, "in")
    coordinates = add("region_coordinates")
    graph.connect(labels, coordinates, "labels")
    near(coordinates, (33, 222, 0, 255))
    graph.set_parameter(coordinates, "mode", "Max size")
    near(coordinates, (128, 128, 128, 255))
    graph.set_parameter(coordinates, "mode", "Center")
    near(coordinates, (128, 128, 0, 255))
    graph.set_parameter(coordinates, "mode", "Gradient")
    graph.set_parameter(coordinates, "angle", 90)
    near(coordinates, (222, 222, 222, 255))

    colors = add("region_color", mode="Color", variation=0)
    graph.connect(labels, colors, "labels")
    graph.connect(warm, colors, "reference")
    near(colors, (*pixel(warm)[:3], 255))
    graph.set_parameter(colors, "variation", 0.3)
    color = pixel(colors)
    graph.set_parameter(colors, "seed", 7)
    assert pixel(colors) != color
    assert render(colors).getpixel((127, 127)) == pixel(colors)

    mapped = add("region_mapper", scale=0.4)
    graph.connect(labels, mapped, "labels")
    graph.connect(warm, mapped, "pattern")
    assert render(mapped).getpixel((128, 128)) == pixel(warm)
    assert render(mapped).getpixel((68, 128)) == (0, 0, 0, 0)

    swatch = add("solid", color=[0.125, 0.5, 0.875, 0.5])
    clamp = add("clamp", minimum=0.75, maximum=0.25)
    power = add("pow", exponent=2)
    quantize = add("quantize", levels=3)
    encode = add("color_space", direction="Linear to sRGB")
    premultiply = add("alpha_association")
    for node in (clamp, power, quantize, encode, premultiply):
        graph.connect(swatch, node, "in")
    near(clamp, (64, 128, 191, 128))
    near(power, (4, 64, 195, 128))
    near(quantize, (0, 128, 255, 128))
    near(encode, (99, 188, 240, 128))
    near(premultiply, (16, 64, 112, 128))
    decode = add("color_space")
    unpremultiply = add("alpha_association", direction="Premultiplied to straight")
    graph.connect(encode, decode, "in")
    graph.connect(premultiply, unpremultiply, "in")
    near(decode, pixel(swatch))
    near(unpremultiply, pixel(swatch))
    graph.set_parameter(swatch, "color", [1, 0.5, 0.25, 0])
    assert pixel(unpremultiply) == (0, 0, 0, 0)

    base = add("solid", color=[0.25, 0.5, 0.75, 1])
    top = add("solid", color=[0.5, 0.25, 0.75, 1])
    contrast = add("contrast_luminosity", contrast=2, luminosity=0.1)
    graph.connect(base, contrast, "in")
    near(contrast, (26, 153, 255, 255))

    switch = add("switch", source="B")
    graph.connect(base, switch, "a")
    assert pixel(switch) == (0, 0, 0, 0)
    graph.connect(top, switch, "b")
    assert pixel(switch) == pixel(top)
    graph.set_parameter(switch, "source", "A")
    assert pixel(switch) == pixel(base)

    alpha = add("alpha_merge")
    graph.connect(base, alpha, "in")
    assert pixel(alpha) == pixel(base)
    mask = add("solid", color=[0.5, 0.5, 0.5, 0.5])
    graph.connect(mask, alpha, "alpha")
    near(alpha, (64, 128, 191, 64))

    normal = add("normal_adjust")
    encoded = add("solid", color=[0.5, 0.5, 0.5, 0.5])
    graph.connect(encoded, normal, "in")
    near(normal, (128, 128, 255, 128))
    graph.connect(base, normal, "in")
    graph.set_parameter(normal, "operation", "Invert X and Y")
    near(normal, (191, 128, 191, 255))

    ramp = add("linear_gradient")
    mirror = add("mirror")
    swirl = add("swirl", radius=0.42, angle=180)
    graph.connect(ramp, mirror, "in")
    graph.connect(ramp, swirl, "in")
    original = render(ramp)
    mirrored = render(mirror)
    assert mirrored.getpixel((64, 128)) == mirrored.getpixel((191, 128)) == original.getpixel((64, 128))
    uv_sample = add("glsl", source="vec4 material(vec2 uv) { return vec4(uv, 0.0, uv.x); }")
    symmetry = add("symmetry")
    graph.connect(uv_sample, symmetry, "in")
    source = render(uv_sample)
    for geometry, source_pixel in {
        "Vertical": (32, 191),
        "Horizontal": (223, 191),
        "Vertical reversed": (32, 64),
        "Rising diagonal": (223, 191),
        "Falling diagonal": (191, 223),
        "Corner": (32, 191),
        "Diagonal corner": (191, 223),
        "Octant": (32, 191),
    }.items():
        graph.set_parameter(symmetry, "geometry", geometry)
        assert render(symmetry).getpixel((223, 191)) == source.getpixel(source_pixel), geometry
    assert render(symmetry).getpixel((191, 223)) == source.getpixel((32, 191))
    graph.set_parameter(symmetry, "geometry", "Vertical")
    graph.set_parameter(symmetry, "side", "Opposite")
    sym = render(symmetry)
    assert sym.getpixel((32, 191)) == sym.getpixel((223, 191))
    graph.set_parameter(symmetry, "transfer", "Multiply")
    graph.set_parameter(symmetry, "amount", 0.5)
    near(symmetry, (30, 40, 0, 32), xy=(32, 191))
    graph.set_parameter(symmetry, "amount", 0)
    assert graph.node_png(symmetry) == graph.node_png(uv_sample)

    tile_safe = add("tile_safe_transform")
    graph.connect(uv_sample, tile_safe, "in")
    assert graph.node_png(tile_safe) == graph.node_png(uv_sample)
    graph.set_parameter(tile_safe, "x", 0.49 / 256)
    assert graph.node_png(tile_safe) == graph.node_png(uv_sample)
    graph.set_parameter(tile_safe, "x", 0.51 / 256)
    assert render(tile_safe).getpixel((0, 128)) == source.getpixel((255, 128))
    graph.set_parameter(tile_safe, "x", 0)
    graph.set_parameter(tile_safe, "angle", "90")
    assert render(tile_safe).getpixel((32, 64)) == source.getpixel((191, 32))
    graph.set_parameter(tile_safe, "tiles", 2)
    repeat = render(tile_safe)
    assert repeat.getpixel((32, 64)) == repeat.getpixel((160, 192))

    rotation = add("mapped_rotation", filter="Nearest")
    graph.connect(uv_sample, rotation, "in")
    turn_map = add("solid", color=[0.25, 0.25, 0.25, 1])
    graph.connect(turn_map, rotation, "rotation")
    assert render(rotation).getpixel((32, 64)) == source.getpixel((64, 223))
    graph.set_parameter(rotation, "boundary", "Background")
    graph.set_parameter(rotation, "background", [1, 0, 1, 1])
    pivot = add("solid", color=[0, 0, 0, 1])
    graph.connect(pivot, rotation, "pivot")
    near(rotation, (255, 0, 255, 255))
    graph.set_parameter(turn_map, "color", [0.25, 0.25, 0.25, 0])
    assert graph.node_png(rotation) == graph.node_png(uv_sample)

    clone_source = add("glsl", source=(
        "vec4 material(vec2 uv) { return uv.x < .5 ? vec4(0,0,1,0.5) : vec4(1,0,0,1); }"
    ))
    clone = add("clone_image", x=0.5, y=0)
    graph.connect(clone_source, clone, "in")
    assert render(clone).getpixel((192, 128)) == (128, 0, 128, 255)
    assert render(clone).getpixel((64, 128)) == (0, 0, 255, 128)
    clone_mask = add("solid", color=[0, 0, 0, 1])
    graph.connect(clone_mask, clone, "mask")
    assert graph.node_png(clone) == graph.node_png(clone_source)

    position = add("glsl", source="vec4 material(vec2 uv) { return vec4(uv,0.5,1); }")
    world_normal = add("solid", color=[1, 0.5, 1, 1])
    x_image = add("solid", color=[1, 0, 0, 1])
    z_image = add("solid", color=[0, 0, 1, 0.5])
    triplanar = add("triplanar")
    for port, node in {"position": position, "normal": world_normal, "x": x_image, "z": z_image}.items():
        graph.connect(node, triplanar, port)
    near(triplanar, (170, 0, 85, 191))
    graph.set_parameter(triplanar, "axis", "Y")
    near(triplanar, (255, 0, 0, 255))
    graph.set_parameter(triplanar, "axis", "Z")
    near(triplanar, (0, 0, 255, 128))
    graph.connect(uv_sample, triplanar, "z")
    graph.set_parameter(triplanar, "tiling", 1)
    probe = (64, 191)
    assert render(triplanar).getpixel(probe) == render(uv_sample).getpixel(probe)
    graph.set_parameter(world_normal, "color", [0.5, 0.5, 0, 1])
    assert render(triplanar).getpixel(probe) == render(uv_sample).getpixel((191, 191))

    decal = add("planar_projection", width=0.5, height=0.5)
    for port, node in {"position": position, "normal": world_normal, "decal": z_image}.items():
        graph.connect(node, decal, port)
    near(decal, (0, 0, 0, 0))
    graph.set_parameter(decal, "axis", "-Z")
    near(decal, (0, 0, 255, 128))
    assert render(decal).getpixel((0, 0)) == (0, 0, 0, 0)
    graph.set_parameter(decal, "center", [0.5, 0.5, 0.9])
    graph.set_parameter(decal, "depth", 0.25)
    near(decal, (0, 0, 0, 0))
    graph.set_parameter(decal, "origin", "Sample position map")
    near(decal, (0, 0, 255, 128))

    ids = add("glsl", source=(
        "vec4 material(vec2 uv) { return uv.x<0.5 ? vec4(1,0,0,1) : vec4(0,1,0,0.5); }"
    ))
    selector = add("material_selector", tolerance=0)
    graph.connect(ids, selector, "id_map")
    selected = render(selector)
    assert selected.getpixel((127, 128)) == (255, 255, 255, 255)
    assert selected.getpixel((128, 128)) == (0, 0, 0, 255)
    graph.set_parameter(selector, "count", 2)
    near(selector, (128, 128, 128, 255), xy=(192, 128))
    graph.set_parameter(selector, "id_b", [0, 0.95, 0])
    graph.set_parameter(selector, "fade", 0.1)
    near(selector, (64, 64, 64, 255), xy=(192, 128))

    falloff = add("position_falloff", width=0, strength=0.25)
    graph.connect(position, falloff, "position")
    position_mask = render(falloff)
    assert position_mask.getpixel((128, 64)) == (0, 0, 0, 255)
    assert position_mask.getpixel((128, 191)) == (255, 255, 255, 255)
    variation = add("solid", color=[1, 1, 1, 1])
    graph.connect(variation, falloff, "variation")
    assert render(falloff).getpixel((128, 180)) == (0, 0, 0, 255)
    graph.set_parameter(falloff, "direction", "White above")
    graph.connect(gray_base, falloff, "mask")
    near(falloff, (128, 128, 128, 255))
    graph.set_parameter(falloff, "amount", 0.4)
    near(falloff, (51, 51, 51, 255))
    graph.set_parameter(falloff, "direction", "White below")
    near(falloff, (51, 51, 51, 255), (128, 240))
    near(falloff, (0, 0, 0, 255))

    light = add("normal_light", azimuth=0, elevation=0, focus=2, level=0.8)
    graph.connect(world_normal, light, "normal")
    near(light, (0, 0, 0, 255))
    graph.set_parameter(world_normal, "color", [1, 0.5, 1, 1])
    near(light, (102, 102, 102, 255))
    graph.set_parameter(world_normal, "color", [0.5, 0.5, 1, 1])
    near(light, (204, 204, 204, 255))

    material_a = add("material_channels", base_color=[1, 0, 0, 1], height=0.75,
                     specular_roughness=0.25)
    material_b = add("material_channels", base_color=[0, 0, 1, 1], height=0.25,
                     specular_roughness=0.75)
    blend_material = add("material_blend")
    probe = add("invert", amount=0)
    for suffix in ("base_color", "specular_roughness", "height", "normal"):
        graph.connect(material_a, blend_material, f"a_{suffix}", suffix)
        graph.connect(material_b, blend_material, f"b_{suffix}", suffix)
    graph.connect(gray_base, blend_material, "mask")
    near(blend_material, (128, 0, 128, 255))
    graph.connect(blend_material, probe, "in", "specular_roughness")
    near(probe, (128, 128, 128, 255))
    tilted = add("solid", color=[1, 0.5, 0.5, 1])
    graph.connect(tilted, material_b, "normal")
    graph.connect(blend_material, probe, "in", "normal")
    near(probe, (218, 128, 218, 255))
    graph.set_parameter(blend_material, "mode", "Height")
    near(blend_material, (255, 0, 0, 255))
    graph.set_parameter(blend_material, "bias", 0.5)
    near(blend_material, (128, 0, 128, 255))
    graph.connect(blend_material, probe, "in", "mask")
    near(probe, (128, 128, 128, 255))
    graph.set_parameter(blend_material, "mode", "B only")
    near(blend_material, (0, 0, 255, 255))
    near(probe, (255, 255, 255, 255))
    graph.connect(blend_material, probe, "in", "ao")
    near(probe, (255, 255, 255, 255))

    material_transform = add("material_transform", angle=90, boundary="Repeat")
    graph.connect(uv_sample, material_transform, "base_color")
    graph.connect(tilted, material_transform, "normal")
    graph.connect(uv_sample, material_transform, "height")
    near(material_transform, source.getpixel((175, 80)))
    graph.connect(material_transform, probe, "in", "normal")
    near(probe, (128, 255, 128, 255))
    graph.connect(material_transform, probe, "in", "height")
    near(probe, pixel(material_transform))
    graph.connect(material_transform, probe, "in", "geometry_opacity")
    near(probe, (255, 255, 255, 255))
    graph.set_parameter(material_transform, "x", 0.5)
    assert pixel(material_transform)[3] > 0
    graph.set_parameter(material_transform, "boundary", "Transparent")
    near(material_transform, (0, 0, 0, 0))

    crop = add("crop_maps", x=0.25, y=0.75, width=0.5, height=0.25,
               background=[0.1, 0.2, 0.4, 0.5])
    graph.connect(uv_sample, crop, "a")
    graph.connect(uv_sample, crop, "h")
    near(crop, (40, 203, 0, 40))
    graph.connect(crop, probe, "in", "h")
    near(probe, pixel(crop))
    graph.connect(crop, probe, "in", "b")
    near(probe, (26, 51, 102, 128))
    graph.set_parameter(crop, "normal_slot", "B")
    near(probe, (128, 128, 255, 128))
    graph.connect(tilted, crop, "b")
    graph.set_parameter(crop, "angle", 90)
    near(probe, (128, 0, 128, 255))
    graph.set_parameter(crop, "format", "DirectX")
    near(probe, (128, 255, 128, 255))
    graph.set_parameter(crop, "x", 0)
    near(crop, (26, 51, 102, 128))
    near(probe, (128, 128, 255, 128))

    conversion = add("spec_gloss", base_color=[0.8, 0.4, 0.2, 0.5], metalness=0.5,
                     roughness=0.25, dielectric_f0=0.04)
    near(conversion, (102, 51, 26, 128))
    graph.connect(conversion, probe, "in", "specular")
    near(probe, (107, 56, 31, 128))
    graph.connect(conversion, probe, "in", "glossiness")
    near(probe, (191, 191, 191, 128))
    graph.connect(conversion, probe, "in", "spec_gloss")
    near(probe, (107, 56, 31, 191))
    graph.connect(gray_base, conversion, "roughness")
    graph.connect(quarter, conversion, "dielectric_f0")
    near(probe, (166, 115, 89, 128))
    graph.set_parameter(conversion, "metalness", 1)
    near(conversion, (0, 0, 0, 128))
    near(probe, (204, 102, 51, 128))
    graph.set_parameter(conversion, "metalness", 0)
    near(conversion, (204, 102, 51, 128))
    near(probe, (128, 128, 128, 128))

    metal = add("metal_reflectance")
    near(metal, (255, 183, 86, 255))
    graph.set_parameter(metal, "metal", "Silver")
    near(metal, (244, 242, 233, 255))
    graph.set_parameter(metal, "metal", "Iron")
    near(metal, (134, 130, 125, 255))

    f0 = add("dielectric_f0")
    near(f0, (10, 10, 10, 255))
    graph.set_parameter(f0, "preset", "Water")
    near(f0, (5, 5, 5, 255))
    graph.connect(gray_base, f0, "ior_map")
    near(f0, (64, 64, 64, 255))
    graph.set_parameter(f0, "incident", 3)
    near(f0, (0, 0, 0, 255))

    check = add("albedo_check", dielectric_min=0.1, dielectric_max=0.4)
    graph.connect(gray_base, check, "base_color")
    near(check, (102, 102, 102, 255))
    graph.connect(check, probe, "in", "diagnostic")
    near(probe, (255, 0, 0, 255))
    graph.connect(gray_base, check, "base_metalness")
    near(check, (153, 153, 153, 255))
    near(probe, (0, 0, 255, 255))
    graph.connect(check, probe, "in", "invalid")
    near(probe, (255, 255, 255, 255))
    graph.set_parameter(check, "tolerance", 0.12)
    near(check, pixel(gray_base))
    near(probe, (0, 0, 0, 255))
    twisted = render(swirl)
    assert twisted.getpixel((0, 0)) == original.getpixel((0, 0))
    assert abs(twisted.getpixel((96, 128))[0] - original.getpixel((96, 128))[0]) > 30

    blend = add("blend")
    graph.connect(base, blend, "base")
    graph.connect(top, blend, "top")
    for mode, rgb in {
        "Color Burn": (0, 0, 170),
        "Color Dodge": (128, 170, 255),
        "Difference": (64, 64, 0),
        "Linear Burn": (0, 0, 128),
    }.items():
        graph.set_parameter(blend, "blend", mode)
        near(blend, (*rgb, 255))

    fractal = add("fractal_noise", scale=3, gain=0, seed=4)
    first = graph.node_png(fractal)
    graph.set_parameter(fractal, "octaves", 1)
    assert first == graph.node_png(fractal)
    frame = render(fractal)
    assert max(abs(frame.getpixel((0, y))[0] - frame.getpixel((255, y))[0]) for y in range(256)) <= 1
    graph.set_parameter(fractal, "seed", 9)
    assert first != graph.node_png(fractal)
    strips = add("anisotropic_noise", columns=8, rows=1, smoothness=0, seed=8)
    vertical = render(strips)
    assert len(set(vertical.crop((0, 0, 256, 1)).getdata())) == 8
    assert vertical.tobytes() == vertical.crop((0, 0, 256, 1)).resize((256, 256)).tobytes()
    graph.set_parameter(strips, "orientation", "Rotate 90 degrees")
    horizontal = render(strips)
    assert horizontal.getpixel((18, 48)) == vertical.getpixel((207, 18))
    graph.set_parameter(strips, "smoothness", 1)
    assert len(set(render(strips).getdata())) > 8

    directional = add("directional_noise", seed=8)
    variants = set()
    for profile in ("Soft", "Ridges", "Fibers", "Broken"):
        graph.set_parameter(directional, "profile", profile)
        picture = render(directional)
        assert len(set(picture.getdata())) > 20
        variants.add(picture.tobytes())
        graph.set_parameter(directional, "offset_x", 1)
        assert render(directional).tobytes() == picture.tobytes()
        graph.set_parameter(directional, "offset_x", 0.25)
        shifted = render(directional)
        assert all(abs(shifted.getpixel((x, 128))[0] - picture.getpixel(((x + 64) % 256, 128))[0]) <= 1
                   for x in range(256))
        graph.set_parameter(directional, "offset_x", 0)
    assert len(variants) == 4
    graph.set_parameter(directional, "angle", 115)
    assert render(directional).tobytes() not in variants
    graph.set_parameter(fractal, "profile", "Ridged")
    assert render(fractal).getextrema()[0][1] >= 240
    graph.set_parameter(fractal, "octaves", 4)
    graph.set_parameter(fractal, "gain", 0.6)
    graph.set_parameter(fractal, "profile", "Billowed Clouds")
    billows = render(fractal)
    graph.set_parameter(fractal, "profile", "Turbulent Clouds")
    turbulence = render(fractal)
    assert billows.tobytes() != turbulence.tobytes()
    graph.set_parameter(fractal, "offset_x", 1)
    assert render(fractal).tobytes() == turbulence.tobytes()
    graph.set_parameter(fractal, "disorder", 1.6)
    at_zero = render(fractal)
    graph.set_parameter(fractal, "phase", 1)
    assert render(fractal).tobytes() == at_zero.tobytes()
    graph.set_parameter(fractal, "phase", 0.25)
    at_quarter = render(fractal)
    assert at_quarter.tobytes() != at_zero.tobytes()
    graph.set_parameter(fractal, "anisotropy", 1)
    assert render(fractal).tobytes() != at_quarter.tobytes()

    plasma = add("plasma", seed=23, scale=3, warp=0)
    clear = render(plasma)
    assert clear.getextrema()[0] == (0, 255)
    graph.set_parameter(plasma, "phase", 1)
    assert render(plasma).tobytes() == clear.tobytes()
    graph.set_parameter(plasma, "phase", 0.2)
    translated = render(plasma)
    assert translated.tobytes() != clear.tobytes()
    graph.set_parameter(plasma, "warp", 1.2)
    warped = render(plasma).getchannel("R")
    assert warped.tobytes() != translated.getchannel("R").tobytes()
    graph.set_parameter(plasma, "width", 0.65)
    wider = render(plasma).getchannel("R")
    assert sum(wider.getdata()) < 0.75 * sum(warped.getdata())

    gaussian = add("gaussian_noise", deviation=0)
    assert render(gaussian).getextrema() == ((128, 128), (128, 128), (128, 128), (255, 255))
    graph.set_parameter(gaussian, "deviation", 0.3)
    lo, hi = render(gaussian).getextrema()[0]
    assert lo < 64 and hi > 191

    scatter = add("cell_scatter", scale=2, radius=0.2, jitter=0, variation=0)
    spots = render(scatter)
    assert spots.getpixel((63, 63)) == (255, 255, 255, 255)
    assert spots.getpixel((128, 128)) == (0, 0, 0, 255)

    stripes = add("stripes", frequency=4, duty=0.5)
    bands = render(stripes)
    assert bands.getpixel((128, 128)) == (255, 255, 255, 255)
    assert bands.getpixel((160, 128)) == (0, 0, 0, 255)
    graph.set_parameter(stripes, "duty", 1)
    assert render(stripes).getextrema()[0] == (255, 255)

    weave = add("weave")
    threads = render(weave)
    assert threads.getpixel((0, 0))[0] == 0
    assert threads.getpixel((10, 10))[0] > 230
    graph.set_parameter(weave, "columns", 5)
    graph.set_parameter(weave, "rows", 4)
    upright = render(weave)
    graph.set_parameter(weave, "diagonal", True)
    diagonal = render(weave)
    assert upright.tobytes() != diagonal.tobytes()
    for x, y in ((25, 20), (38, 53), (73, 45), (97, 96)):
        assert abs(diagonal.getpixel((x, y))[0] - diagonal.getpixel((x + 128, y + 128))[0]) <= 1
    graph.set_parameter(weave, "disorder", 0.8)
    distorted = render(weave)
    assert distorted.tobytes() != diagonal.tobytes()
    graph.set_parameter(weave, "seed", 21)
    assert render(weave).tobytes() != distorted.tobytes()
    graph.set_parameter(weave, "seed", 0)
    assert render(weave).tobytes() == distorted.tobytes()
    graph.set_parameter(weave, "disorder", 0)
    assert render(weave).tobytes() == diagonal.tobytes()

    triangles = add("triangle_grid", columns=4, rows=2)
    lattice = render(triangles)
    assert lattice.getpixel((0, 255))[0] == 255
    assert lattice.getpixel((40, 235))[0] == 0

    star = add("star")
    mask = render(star)
    assert mask.getpixel((128, 33)) == (255, 255, 255, 255)
    assert mask.getpixel((0, 0)) == (0, 0, 0, 255)

    axial = add("axial_gradient", start_x=0, start_y=0.5, end_x=1, end_y=0.5)
    assert abs(pixel(axial)[0] - 80) <= 1
    graph.set_parameter(axial, "end_x", 0)
    assert pixel(axial) == (0, 0, 0, 255)

    packed = add("solid", color=[0.75, 0.3, 0.1, 0.6])
    split = add("rgba_split")
    merged = add("rgba_merge")
    graph.connect(packed, split, "in")
    assert {spec["type"]: spec["outputs"] for spec in patachon.nodes()}["rgba_split"] == ["r", "g", "b", "a"]
    for port in "rgba":
        graph.connect(split, merged, port, port)
    near(merged, pixel(packed))
    near(split, (191, 191, 191, 255))
    alpha_split = add("alpha_split")
    check_alpha = add("switch")
    graph.connect(packed, alpha_split, "in")
    graph.connect(alpha_split, check_alpha, "a", "alpha")
    near(alpha_split, (191, 76, 26, 255))
    near(check_alpha, (153, 153, 153, 255))
    graph.set_parameter(packed, "color", [0.2, 0.5, 0.7, 0.25])
    near(merged, pixel(packed))
    near(check_alpha, (64, 64, 64, 255))
    graph.set_output(split, "b")
    assert json.loads(graph.save_json())["output"] == {"node": split, "port": "b"}

    mixer = add("channel_mixer", red=[0, 1, 0], green=[1, -1, 0], blue=[0, 0, 0.5])
    graph.connect(packed, mixer, "in")
    near(mixer, (128, 0, 89, 64))
    selector = add("multi_switch", source="D")
    graph.connect(packed, selector, "d")
    assert pixel(selector) == pixel(packed)

    detail = add("solid", color=[0.8, 0.5, 0.9, 1])
    normal_combo = add("normal_combine")
    graph.connect(detail, normal_combo, "detail")
    near(normal_combo, pixel(detail))
    graph.set_parameter(normal_combo, "strength", 0)
    near(normal_combo, (128, 128, 255, 255))
    graph.set_parameter(normal_combo, "strength", 1)
    graph.set_parameter(normal_combo, "mode", "Blend")
    graph.connect(add("solid", color=[0, 0, 0, 1]), normal_combo, "mask")
    near(normal_combo, (128, 128, 255, 255))


def geometric_tiles_regression():
    graph = patachon.Graph()

    def add(kind, **params):
        node = graph.add_node(kind)
        for key, value in params.items():
            graph.set_parameter(node, key, value)
        return node

    def draw(node):
        return decoded(graph.node_png(node)).getchannel("R")

    mesh = add("mesh_blocks", columns=2, rows=2, width=0.2, length=0.9, bevel=0)
    thin = draw(mesh)
    assert thin.getpixel((52, 223)) == thin.getpixel((96, 211)) == 255
    assert thin.getpixel((32, 211)) == thin.getpixel((116, 223)) == 0
    graph.set_parameter(mesh, "bevel", 0.08)
    assert draw(mesh).getpixel((32, 217)) < thin.getpixel((32, 217))
    graph.set_parameter(mesh, "width", 0.65)
    assert draw(mesh).getpixel((32, 211)) == 255
    graph.set_parameter(mesh, "diagonal", True)
    tilted = draw(mesh)
    assert tilted.tobytes() != thin.tobytes()
    assert tilted.crop((0, 0, 128, 128)).tobytes() == tilted.crop((128, 128, 256, 256)).tobytes()

    hexes = add("hex_cells", columns=4, row_pairs=2, gap=0.2, relief=0)
    domes = draw(hexes)
    assert domes.getpixel((64, 127)) == domes.getpixel((96, 63)) == 255
    assert domes.getpixel((64, 63)) == domes.getpixel((96, 127)) == 0
    graph.set_parameter(hexes, "profile", "Hexagons")
    facets = draw(hexes)
    assert facets.tobytes() != domes.tobytes()
    assert sum(facets.getdata()) > sum(domes.getdata())
    graph.set_parameter(hexes, "gap", 0)
    assert draw(hexes).getextrema() == (255, 255)
    graph.set_parameter(hexes, "relief", 1)
    assert draw(hexes).getextrema()[0] < 15

    arcs = add("arc_pavement", columns=2, rows=4, bricks=5, curvature=0, gap=0.22, variation=0)
    straight = draw(arcs)
    assert straight.getpixel((64, 191)) == 0 and straight.getpixel((64, 155)) == 255
    graph.set_parameter(arcs, "curvature", 0.8)
    curved = draw(arcs)
    assert curved.getpixel((64, 191)) == 255 and curved.getpixel((64, 155)) == 0
    assert curved.crop((0, 0, 128, 64)).tobytes() == curved.crop((128, 64, 256, 128)).tobytes()
    graph.set_parameter(arcs, "variation", 0.8)
    heights = draw(arcs)
    assert heights.getpixel((64, 191)) != heights.getpixel((192, 127))
    graph.set_parameter(arcs, "seed", 37)
    assert draw(arcs).tobytes() != heights.tobytes()


def fiber_strands_regression():
    graph = patachon.Graph()
    strands = graph.add_node("fiber_strands")
    graph.set_parameter(strands, "count", 8)
    graph.set_parameter(strands, "disorder", 0)

    def render():
        return decoded(graph.node_png(strands)).getchannel("R")

    straight = render()
    row = [straight.getpixel((x, 48)) for x in range(256)]
    assert sum(row[x] >= 240 and row[x-1] < 240 for x in range(256)) == 8
    assert straight.crop((0, 48, 256, 49)).tobytes() == straight.crop((0, 170, 256, 171)).tobytes()
    graph.set_parameter(strands, "direction", "Horizontal")
    horizontal = render()
    assert horizontal.crop((3, 0, 4, 256)).tobytes() == horizontal.crop((201, 0, 202, 256)).tobytes()
    assert horizontal.tobytes() != straight.tobytes()
    graph.set_parameter(strands, "direction", "Vertical")
    graph.set_parameter(strands, "disorder", 0.6)

    variants = set()
    for profile in ("Wavy", "Bristle", "Loose"):
        graph.set_parameter(strands, "profile", profile)
        frame = render()
        assert frame.getextrema()[0] < 20 and frame.getextrema()[1] > 155
        assert frame.crop((0, 48, 256, 49)).tobytes() != frame.crop((0, 170, 256, 171)).tobytes()
        pixels = frame.load()
        for axis in (0, 1):
            def jump(pos, next_pos):
                pairs = ((pixels[pos, i], pixels[next_pos, i]) if axis == 0
                         else (pixels[i, pos], pixels[i, next_pos]) for i in range(256))
                return sum(abs(a - b) for a, b in pairs)
            assert jump(255, 0) <= max(jump(i, i + 1) for i in range(255)) + 256
        variants.add(frame.tobytes())
    assert len(variants) == 3
    graph.set_parameter(strands, "seed", 41)
    assert render().tobytes() not in variants


def height_visibility_regression():
    graph = patachon.Graph()
    height = graph.add_node("glsl")
    visibility = graph.add_node("height_visibility")
    normal = graph.add_node("glsl")
    graph.set_parameter(normal, "source", "vec4 material(vec2 uv){return texture(input_a,uv);}")
    graph.connect(height, visibility, "in")
    graph.connect(visibility, normal, "in", "bent_normal")

    def render(node):
        return decoded(graph.node_png(node))

    graph.set_parameter(height, "source", "vec4 material(vec2 uv){return vec4(vec3(0.3),1);}")
    assert render(visibility).getextrema() == ((255, 255),) * 4
    flat = render(normal).getpixel((128, 128))
    assert all(abs(a - b) <= 1 for a, b in zip(flat, (128, 128, 255, 255)))
    graph.set_parameter(height, "source", (
        "vec4 material(vec2 uv){float h=step(.5,uv.y)*(1.0-step(.5625,uv.y));"
        "return vec4(vec3(h),1);}"
    ))
    ao = render(visibility)
    assert 64 < ao.getpixel((128, 142))[0] < 215
    assert ao.getpixel((128, 55))[0] == 255
    encoded = render(normal)
    below = encoded.getpixel((128, 142))
    above = encoded.getpixel((128, 96))
    assert abs(below[0] - 128) <= 1 and below[1] < 120 and below[2] > 235
    assert above[1] > 135
    graph.set_parameter(visibility, "format", "DirectX")
    dx = render(normal).getpixel((128, 142))
    assert abs(dx[1] + below[1] - 255) <= 1 and dx[2] == below[2]
    assert render(visibility).tobytes() == ao.tobytes()
    graph.set_parameter(visibility, "spread", 5)
    assert render(visibility).getpixel((128, 142))[0] == 255


def height_shadows_regression():
    graph = patachon.Graph()
    height = graph.add_node("glsl")
    graph.set_parameter(height, "source", (
        "vec4 material(vec2 uv){float h=step(.5,uv.x)*(1.0-step(.5625,uv.x));"
        "return vec4(vec3(h),1);}"
    ))
    shadows = graph.add_node("height_shadows")
    graph.connect(height, shadows, "in")
    graph.set_parameter(shadows, "azimuth", 0)
    graph.set_parameter(shadows, "elevation", 20)

    def render():
        return decoded(graph.node_png(shadows))

    right = render()
    assert right.getpixel((96, 128)) == (0, 0, 0, 255)
    assert right.getpixel((136, 128)) == (255, 255, 255, 255)
    assert right.getpixel((160, 128))[0] == 255
    graph.set_parameter(shadows, "azimuth", 180)
    left = render()
    assert left.getpixel((96, 128))[0] == 255
    assert left.getpixel((160, 128))[0] == 0
    graph.set_parameter(shadows, "distance", 8)
    assert render().getpixel((160, 128))[0] == 255
    graph.set_parameter(shadows, "distance", 64)
    graph.set_parameter(shadows, "azimuth", 0)
    graph.set_parameter(height, "source", (
        "vec4 material(vec2 uv){return vec4(vec3(1.0-step(.08,uv.x)),1);}"
    ))
    assert render().getpixel((246, 128))[0] == 255
    graph.set_parameter(shadows, "wrap", True)
    assert render().getpixel((246, 128))[0] == 0
    graph.set_parameter(shadows, "wrap", False)
    graph.set_parameter(shadows, "height_scale", 1)
    graph.set_parameter(shadows, "elevation", 30)
    graph.set_parameter(shadows, "softness", 10)
    graph.set_parameter(height, "source", (
        "vec4 material(vec2 uv){return vec4(vec3(0.57735*uv.x),1);}"
    ))
    assert 115 <= render().getpixel((128, 128))[0] <= 140


def mosaic_warp_regression():
    graph = patachon.Graph()
    source = graph.add_node("glsl")
    graph.set_parameter(source, "source", "vec4 material(vec2 uv){return vec4(uv.x,0,0,0.6);}")
    warp = graph.add_node("mosaic_warp")
    graph.set_parameter(warp, "radius", 16)
    graph.set_parameter(warp, "steps", 8)
    graph.connect(source, warp, "in")

    def draw(node=warp):
        return decoded(graph.node_png(node))

    original = draw(source)

    def shifted(frame, x, from_x):
        actual, expected = frame.getpixel((x, 128)), original.getpixel((from_x, 128))
        assert all(abs(a - b) <= 1 for a, b in zip(actual, expected)), (actual, expected)

    warped = draw()
    shifted(warped, 64, 80)
    shifted(warped, 250, 255)
    graph.set_parameter(warp, "strength", 0.5)
    shifted(draw(), 64, 72)
    graph.set_parameter(warp, "strength", 1)
    driver = graph.add_node("glsl")
    graph.set_parameter(driver, "source", (
        "vec4 material(vec2 uv){float h=1.0-abs(floor(uv.x*256.0)-96.0)/256.0;"
        "return vec4(vec3(h),1);}"
    ))
    graph.connect(driver, warp, "driver")
    faceted = draw()
    for x in (88, 94, 96, 98, 104):
        shifted(faceted, x, 96)
    graph.set_parameter(driver, "source", "vec4 material(vec2 uv){return vec4(1);}")
    assert draw().tobytes() == original.tobytes()
    graph.set_parameter(warp, "steps", 0)
    graph.set_parameter(driver, "source", "vec4 material(vec2 uv){return vec4(vec3(1.0-uv.x),1);}")
    assert draw().tobytes() == original.tobytes()


def lighting_cancel_regression():
    graph = patachon.Graph()
    source = graph.add_node("glsl")
    graph.set_parameter(source, "source", (
        "vec4 material(vec2 uv){float detail=0.08*(2.0*mod(floor(uv.x*256.0),2.0)-1.0);"
        "return vec4(vec3(0.36,0.26,0.21)+0.30*uv.x+detail,0.65);}"
    ))
    cancel = graph.add_node("lighting_cancel")
    graph.connect(source, cancel, "in")

    def render(node=cancel):
        return decoded(graph.node_png(node))

    def red(image, x):
        return image.getpixel((x, 128))[0]

    original = render(source)
    low = render()
    assert abs(red(low, 32) - red(low, 224)) <= 2
    assert red(low, 129) - red(low, 128) >= 37
    graph.set_parameter(cancel, "band", "High frequencies")
    high = render()
    assert red(high, 224) - red(high, 32) >= 55
    assert abs(red(high, 129) - red(high, 128)) <= 1
    for frame in (low, high):
        for x in (32, 128, 224):
            r, g, b, a = frame.getpixel((x, 128))
            assert abs(r - g - 25.5) <= 1 and abs(g - b - 12.75) <= 1
            assert a == original.getpixel((x, 128))[3]
    graph.set_parameter(cancel, "band", "Low frequencies")
    graph.set_parameter(cancel, "strength", 0)
    assert render().tobytes() == original.tobytes()
    graph.set_parameter(cancel, "strength", 1)
    graph.set_parameter(cancel, "radius", 0)
    assert render().tobytes() == original.tobytes()


def height_frequencies_regression():
    graph = patachon.Graph()
    height = graph.add_node("glsl")
    graph.set_parameter(height, "source", (
        "vec4 material(vec2 uv){float y=0.2+0.6*uv.y;"
        "float detail=0.1*(2.0*mod(floor(uv.x*256.0),2.0)-1.0);"
        "return vec4(vec3(y+detail),0.7);}"
    ))
    split = graph.add_node("height_frequencies")
    graph.connect(height, split, "in")
    fine = graph.add_node("glsl")
    graph.set_parameter(fine, "source", "vec4 material(vec2 uv){return texture(input_a,uv);}")
    graph.connect(split, fine, "in", "detail")
    merged = graph.add_node("glsl")
    graph.set_parameter(merged, "source", (
        "vec4 material(vec2 uv){vec4 c=texture(input_a,uv);"
        "return vec4(c.rgb+2.0*texture(input_b,uv).rgb-1.0,c.a);}"
    ))
    graph.connect(split, merged, "in", "coarse")
    graph.connect(split, merged, "b", "detail")

    def render(node):
        return decoded(graph.node_png(node))

    original = render(height)
    coarse = render(split)
    detail = render(fine)
    reconstructed = render(merged)
    for y in (40, 128, 215):
        assert abs(coarse.getpixel((128, y))[0] - coarse.getpixel((129, y))[0]) <= 1
        assert 113 <= detail.getpixel((128, y))[0] <= 117
        assert 139 <= detail.getpixel((129, y))[0] <= 142
        for x in (128, 129):
            assert abs(original.getpixel((x, y))[0] - reconstructed.getpixel((x, y))[0]) <= 1
            assert coarse.getpixel((x, y))[3] == detail.getpixel((x, y))[3] == original.getpixel((x, y))[3]
    graph.set_parameter(split, "radius", 0)
    assert max(abs(a - b) for a, b in zip(render(split).tobytes(), original.tobytes())) <= 1
    assert render(fine).getextrema()[:3] == ((128, 128),) * 3


def ao_cancellation_regression():
    graph = patachon.Graph()
    base = graph.add_node("solid")
    ao = graph.add_node("solid")
    correction = graph.add_node("ao_cancellation")
    graph.set_parameter(base, "color", [0.12, 0.08, 0.04, 0.7])
    graph.connect(base, correction, "base_color")

    def pixel(expected, node=correction):
        actual = decoded(graph.node_png(node)).getpixel((128, 128))
        assert all(abs(a - b) <= 1 for a, b in zip(actual, expected)), (actual, expected)

    pixel((31, 20, 10, 179))
    graph.connect(ao, correction, "ao")
    graph.set_parameter(ao, "color", [0.5, 0.5, 0.5, 1])
    pixel((61, 41, 20, 179))
    graph.set_parameter(correction, "saturation", -1)
    pixel((52, 42, 32, 179))
    graph.set_parameter(correction, "saturation", 0)
    graph.set_parameter(correction, "strength", 0.5)
    pixel((46, 31, 15, 179))
    graph.set_parameter(correction, "strength", 1)
    graph.set_parameter(ao, "color", [0, 0, 0, 1])
    pixel((122, 82, 41, 179))
    graph.set_parameter(ao, "color", [0, 0, 0, 0])
    pixel((31, 20, 10, 179))

    graph.set_parameter(base, "color", [0.7, 0.35, 0.1, 0.7])
    graph.set_parameter(ao, "color", [0.5, 0.5, 0.5, 1])
    exposure = graph.add_node("exposure")
    graph.set_parameter(exposure, "stops", -1)
    graph.connect(correction, exposure, "in")
    pixel((179, 89, 26, 179), exposure)


def hald_regression(work):
    graph = patachon.Graph()
    source = graph.add_node("solid")
    lut = graph.add_node("hald_clut")
    graph.connect(source, lut, "in")
    graph.set_parameter(source, "color", [0.2, 0.4, 0.7, 0.6])

    def pixel(expected):
        actual = decoded(graph.node_png(lut)).getpixel((128, 128))
        assert all(abs(a - b) <= 1 for a, b in zip(actual, expected)), (actual, expected)

    pixel((51, 102, 179, 153))
    for name, mapping, expected in (
        ("identity", lambda r, g, b: (r, g, b, 255), (51, 102, 179, 153)),
        ("permuted", lambda r, g, b: (b, 255-r, g, 85), (179, 204, 102, 153)),
    ):
        image = Image.new("RGBA", (8, 8))
        image.putdata([mapping(r, g, b) for b in range(0, 256, 85)
                       for g in range(0, 256, 85) for r in range(0, 256, 85)])
        path = work / f"hald-{name}.png"
        image.save(path)
        graph.set_parameter(lut, "path", str(path.resolve()))
        pixel(expected)
    graph.set_parameter(lut, "alpha_weight", True)
    pixel((94, 136, 153, 153))
    graph.set_parameter(lut, "alpha_weight", False)
    graph.set_parameter(lut, "color_space", "sRGB")
    pixel((179, 58, 102, 153))
    graph.set_parameter(lut, "color_space", "Linear")

    # At level 16, the red axis spans every byte and one blue slice fills 16 rows.
    path = work / "hald-level16.png"
    row = b"".join(bytes((r, g)) for g in range(256) for r in range(256))
    data = bytearray(4096 * 4096 * 3)
    data[::3] = row[::2] * 256
    data[1::3] = row[1::2] * 256
    data[2::3] = b"".join(bytes((b,)) * (256 * 256) for b in range(256))
    Image.frombytes("RGB", (4096, 4096), bytes(data)).save(path)
    graph.set_parameter(lut, "path", str(path.resolve()))
    pixel((51, 102, 179, 153))

    path = work / "hald-16bit.png"
    Image.frombytes("I;16", (8, 8), b"\x80\x00" * 64).save(path)
    graph.set_parameter(lut, "path", str(path.resolve()))
    exposure = graph.add_node("exposure")
    graph.set_parameter(exposure, "stops", 8)
    graph.connect(lut, exposure, "in")
    actual = decoded(graph.node_png(exposure)).getpixel((128, 128))
    assert all(abs(a - b) <= 1 for a, b in zip(actual, (128, 128, 128, 153))), actual

    invalid = work / "hald-invalid.png"
    Image.new("RGB", (9, 9)).save(invalid)
    for path, error in ((invalid, "square level"), (work / "absent.png", "absent.png")):
        graph.set_parameter(lut, "path", str(path.resolve()))
        graph.node_png(lut)
        assert error in str(graph.diagnostics()["render"])
    graph.set_parameter(lut, "path", "")
    pixel((51, 102, 179, 153))
    assert not graph.diagnostics()["render"]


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

    library_regression()
    hald_regression(work)
    ao_cancellation_regression()
    height_frequencies_regression()
    lighting_cancel_regression()
    mosaic_warp_regression()
    height_shadows_regression()
    height_visibility_regression()
    fiber_strands_regression()
    geometric_tiles_regression()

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
    export_regression(work)
    print(f"Rendered all {len(registry)} built-ins, connected graphs, and failure/recovery cases.")


def export_regression(work):
    """Exports two library graphs as C code and checks the header contract."""
    root = REFS.parents[1]
    out = work / "export"
    paths = [str(root / "library" / name) for name in ("Hiversaire_07.json", "leaf.json")]
    report = patachon.export_code(paths, str(out), 256)
    assert [t["define"] for t in report["textures"]] == ["HIVERSAIRE_07_TEXTURE0", "LEAF_TEXTURE0"]
    header = (out / "patachon.h").read_text()
    assert "#define HIVERSAIRE_07_TEXTURE0 0" in header and "#define LEAF_TEXTURE0 1" in header
    assert "#define PTC_OP_29 1" in header and "#define PTC_OP_9 0" in header
    assert "/*@" not in (out / "patachon.c").read_text()
    assert (out / "reference" / "LEAF_TEXTURE0.png").is_file()
    try:
        patachon.export_code([str(root / "missing.json")], str(out))
    except RuntimeError as err:
        assert "missing.json" in str(err)
    else:
        raise AssertionError("exporting a missing material must fail")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--update", action="store_true", help="Replace the checked-in references.")
    with TemporaryDirectory(dir=REFS.parents[1] / "target") as work:
        regression(Path(work), parser.parse_args().update)
