"""Reproducible, non-empty example graphs for all built-in nodes."""
from pathlib import Path

from PIL import Image

import patachon

HEMISPHERE_POSITION = (
    "glsl", {"source": (
        "vec4 material(vec2 uv) { vec2 p=2.0*uv-1.0; float r=dot(p,p); "
        "if (r>=1.0) return vec4(0); "
        "return vec4(uv,0.5+0.5*sqrt(1.0-r),1); }"
    )}
)
# For this sphere, position also equals the outward normal encoded in [0,1].
HEMISPHERE_NORMAL = HEMISPHERE_POSITION


CORE_EXAMPLES = {
    "shape", "transform", "sine", "normalize", "ambient_occlusion", "perturb",
    "layers", "noise", "blur", "threshold", "solid", "multiply", "file", "glsl",
    "pbr", "interpolate",
}
LIBRARY_EXAMPLES = {
    **{kind: (None, {}) for kind in CORE_EXAMPLES},
    "mesh_blocks": (None, {"columns": 5, "rows": 5, "width": 0.36, "diagonal": True}),
    "hex_cells": (None, {"profile": "Hexagons", "columns": 7, "row_pairs": 4, "gap": 0.11}),
    "arc_pavement": (None, {"columns": 3, "rows": 8, "bricks": 6, "curvature": 0.83, "seed": 19}),
    "fiber_strands": (None, {"profile": "Wavy", "count": 17, "repeats": 3, "disorder": 0.6}),
    "ao_cancellation": (None, {"strength": 0.86, "max_gain": 4}),
    "mosaic_warp": (None, {"radius": 28, "steps": 12}),
    "height_visibility": (("brick", {"columns": 5, "rows": 6, "mortar": 0.15, "bevel": 0.2}), {
        "distance": 40, "steps": 32, "height_scale": 0.10,
    }),
    "height_shadows": (("glsl", {"source": (
        "vec4 material(vec2 uv){vec2 p=uv-vec2(.60,.60);"
        "float ridge=1.0-smoothstep(.025,.072,length(vec2(p.x*2.3,p.y*.39)));"
        "vec2 d=uv-vec2(.35,.40);float dome=max(0.0,1.0-length(d)*11.0);"
        "return vec4(vec3(max(ridge,.67*dome)),1);}"
    )}), {"azimuth": 35, "elevation": 18, "softness": 10, "height_scale": 0.17, "distance": 96}),
    "hald_clut": (("checker", {
        "color_a": [0.11, 0.44, 0.76, 1], "color_b": [0.83, 0.43, 0.13, 1],
    }), {"path": "assets/hald-cinema.png", "amount": 0.9}),
    "caustics": (("glsl", {"source": (
        "vec4 material(vec2 uv) { vec2 p=6.2831853*uv; "
        "float h=0.5+0.19*cos(3.0*p.x+0.55*sin(2.0*p.y))"
        "+0.16*cos(3.0*p.y+0.6*sin(2.0*p.x)); return vec4(vec3(h),1); }"
    )}), {"height_scale": 0.12, "distance": 0.22, "ior": 1.42, "gain": 0.34}),
    "waveform": (None, {
        "source": "Cosine", "samples": 32, "frequency": 2, "phase": 0.25,
        "roughness": 0.16, "stamp": "Ellipse", "maximum": 0.89, "seed": 32,
    }),
    "blue_noise": (None, {"seed": 19}),
    "polygon_slices": (None, {
        "sides": 7, "explode": 0.45, "slice_size": 0.86, "profile": "Raised", "gradient": 0.78,
    }),
    "cellular_pattern": (None, {
        "style": "Soft walls", "scale": 9, "seed": 13, "wall": 0.045, "softness": 0.12,
    }),
    "fxaa": (("glsl", {"source": (
        "vec4 material(vec2 uv) { vec2 p=(floor(uv*48.0)+0.5)/48.0-0.5; "
        "return vec4(0.3,0.7,0.95,length(p)<0.39 ? 1.0 : 0.0); }"
    )}), {}),
    "crop_maps": (("checker", {
        "columns": 7, "rows": 7, "color_a": [0.06, 0.26, 0.76, 1],
        "color_b": [0.95, 0.57, 0.13, 1],
    }), {"x": 0.32, "y": 0.56, "angle": 27, "width": 0.58, "height": 0.82}),
    "blackbody": (None, {"kelvin": 3200}),
    "white_balance": (("checker", {
        "color_a": [0.52, 0.5, 0.45, 1], "color_b": [0.2, 0.36, 0.62, 1],
    }), {"source": 3200, "target": 6504, "tint": 0.1}),
    "exposure": (("linear_gradient", {"angle": 32}), {"stops": -1.25}),
    "anisotropic_noise": (None, {"columns": 26, "rows": 3, "seed": 9}),
    "directional_noise": (None, {
        "profile": "Fibers", "angle": 34, "spread": 7, "length": 1.25, "width": 0.22, "seed": 65,
    }),
    "checker": (None, {
        "columns": 8, "rows": 8,
        "color_a": [0.032, 0.075, 0.21, 1], "color_b": [0.93, 0.62, 0.23, 1],
    }),
    "brick": (None, {"columns": 5, "rows": 10, "mortar": 0.13, "bevel": 0.11}),
    "linear_gradient": (None, {"angle": 35, "width": 0.9, "offset": -0.08}),
    "radial_gradient": (None, {"mode": "Circular", "angle": -35, "falloff": 1.35}),
    "invert": (("checker", {
        "columns": 4, "rows": 4,
        "color_a": [0.13, 0.54, 0.77, 1], "color_b": [0.7, 0.24, 0.05, 0.7],
    }), {"amount": 0.92}),
    "grayscale": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(floor(uv.x * 4.0) / 3.0, "
        "floor(uv.y * 4.0) / 3.0, 0.5, 1.0); }"
    )}), {}),
    "color_mask": (("checker", {
        "columns": 5, "rows": 5, "color_a": [1, 0, 0, 1], "color_b": [0.05, 0.25, 0.75, 1]
    }), {"distance": "OKLab"}),
    "normal_sobel": (("brick", {"bevel": 0.21, "mortar": 0.18}), {"strength": 0.65}),
    "normal_facing": (None, {}),
    "material_channels": (("checker", {
        "columns": 6, "rows": 6, "color_a": [0.18, 0.38, 0.2, 1],
        "color_b": [0.32, 0.58, 0.24, 1],
    }), {"specular_roughness": 0.65}),
    "material_blend": (None, {"mode": "Height", "width": 0.18}),
    "material_transform": (("checker", {
        "columns": 5, "rows": 5, "color_a": [0.2, 0.37, 0.08, 1],
        "color_b": [0.85, 0.7, 0.31, 1],
    }), {"angle": 24, "scale_x": 0.62, "scale_y": 0.78, "boundary": "Repeat"}),
    "dielectric_f0": (("linear_gradient", {"angle": 38}), {}),
    "metal_reflectance": (None, {"metal": "Gold"}),
    "spec_gloss": (("checker", {
        "color_a": [0.88, 0.48, 0.23, 1], "color_b": [0.12, 0.47, 0.64, 1],
    }), {"dielectric_f0": 0.07}),
    "albedo_check": (("checker", {
        "columns": 5, "rows": 5, "color_a": [0.008, 0.01, 0.004, 1],
        "color_b": [0.89, 0.92, 0.97, 1],
    }), {"dielectric_min": 0.15, "dielectric_max": 0.7}),
    "material_selector": (("glsl", {"source": (
        "vec4 material(vec2 uv) { vec2 t=fract(uv*2.0); "
        "if (length(t-0.5)<0.23) return vec4(0,0,1,1); "
        "return uv.x<0.5 ? vec4(1,0,0,1) : vec4(0,1,0,1); }"
    )}), {"count": 2}),
    "position_falloff": (HEMISPHERE_POSITION, {"level": 0.62, "strength": 0.2}),
    "curvature_mask": (None, {"breakup": 0.85, "concave": 0.5, "scale": 21, "seed": 57}),
    "deposition_mask": (None, {
        "profile": "Upward dust", "threshold": 0.065, "breakup": 0.7, "scale": 36, "seed": 17,
    }),
    "normal_light": (HEMISPHERE_NORMAL, {"azimuth": -45, "elevation": 25, "focus": 3}),
    "normal_rotate": (None, {"angle": 60}),
    "normal_transform": (None, {"angle": 22, "scale_x": 0.75, "scale_y": 1.14}),
    "normal_world": (("brick", {"mortar": 0.16, "bevel": 0.16}), {
        "depth": 0.35, "width": 28, "height": 16, "sampling": "Sobel",
    }),
    "height_normal_blend": (None, {"strength": 0.035}),
    "normal_to_height": (("glsl", {"source": (
        "vec4 material(vec2 uv){vec2 t=6.2831853*uv;"
        "vec2 d=vec2(1.6*cos(2*t.x)*cos(t.y),-.8*sin(2*t.x)*sin(t.y));"
        "return vec4(.5+.5*normalize(vec3(-d,1)),1);}"
    )}), {"normalize": "Normalize to 0-1"}),
    "edge_detect": (("shape", {
        "shape": "Heart", "width": 0.79, "height": 0.78, "softness": 0.04,
    }), {"radius": 5, "strength": 2.2}),
    "sharpen": (("brick", {"bevel": 0.14, "mortar": 0.15}), {"radius": 6, "amount": 2.4}),
    "clamp": (("linear_gradient", {"angle": 20}), {"minimum": 0.24, "maximum": 0.74}),
    "pow": (("linear_gradient", {"angle": 32}), {"exponent": 2.4}),
    "quantize": (("radial_gradient", {"radius": 0.75}), {"levels": 6}),
    "color_space": (("linear_gradient", {"angle": 22}), {"direction": "Linear to sRGB"}),
    "alpha_association": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(0.95, 0.55, 0.24, uv.x); }"
    )}), {"direction": "Straight to premultiplied"}),
    "contrast_luminosity": (("linear_gradient", {"angle": 30}), {"contrast": 1.65, "luminosity": -0.08}),
    "switch": (None, {"source": "B"}),
    "alpha_merge": (("checker", {"color_a": [0.03, 0.3, 0.8, 1], "color_b": [1, 0.4, 0.06, 1]}), {}),
    "normal_adjust": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(vec2(0.3) + uv * 0.4, 0.65, 1); }"
    )}), {"operation": "Normalize"}),
    "mirror": (("shape", {"shape": "Heart", "width": 0.46, "height": 0.54, "x": 0.28}), {}),
    "symmetry": (("shape", {
        "shape": "Heart", "width": 0.27, "height": 0.28, "x": 0.15, "y": 0.30,
    }), {"geometry": "Octant"}),
    "tile_safe_transform": (("shape", {
        "shape": "Heart", "width": 0.6, "height": 0.65,
    }), {"tiles": 3, "angle": "90", "x": 0.13, "y": 0.09}),
    "mapped_rotation": (("checker", {
        "columns": 9, "rows": 9, "color_a": [0.1, 0.21, 0.53, 1],
        "color_b": [0.85, 0.64, 0.2, 1],
    }), {"turns": 0.75}),
    "clone_image": (("glsl", {"source": (
        "vec4 material(vec2 uv) { float r=length((uv-vec2(.32,.35))*vec2(1.0,1.3)); "
        "return vec4(mix(vec3(.05,.28,.74),vec3(.94,.46,.1),uv.x),"
        "1.0-smoothstep(.19,.2,r)); }"
    )}), {"x": 0.32, "y": 0.23, "opacity": 0.72}),
    "triplanar": (HEMISPHERE_POSITION, {"tiling": 2.5, "sharpness": 8}),
    "planar_projection": (HEMISPHERE_POSITION, {
        "origin": "Sample position map", "u": 0.6, "width": 0.78, "height": 0.72,
        "angle": 27, "facing": 0.36,
    }),
    "swirl": (("checker", {"columns": 8, "rows": 8}), {"radius": 0.49, "angle": 235}),
    "vector_warp": (("checker", {"columns": 8, "rows": 8}), {"amount": 0.22}),
    "skew": (("checker", {"columns": 6, "rows": 6}), {"amount": 0.65}),
    "auto_crop": (("shape", {
        "shape": "Heart", "width": 0.37, "height": 0.61, "x": 0.29, "y": 0.61,
    }), {"threshold": 0.1}),
    "polar_transform": (("checker", {"columns": 16, "rows": 5}), {"mode": "Polar to Cartesian"}),
    "quad_transform": (("checker", {"columns": 6, "rows": 6}), {
        "bl_x": 0.05, "bl_y": 0.13, "br_x": 0.89, "br_y": 0.04,
        "tr_x": 0.95, "tr_y": 0.76, "tl_x": 0.27, "tl_y": 0.93,
    }),
    "trapezoid_transform": (("checker", {"columns": 8, "rows": 8}), {"top": 0.42, "bottom": 0.94}),
    "stamp_scatter": (None, {"columns": 7, "rows": 7, "seed": 45, "size": 1.28}),
    "scatter_mask": (None, {"pattern": "B", "mode": "Binary", "density": 0.8}),
    "chrominance": (("glsl", {"source": (
        "vec4 material(vec2 uv){return vec4(uv.x,.3+.4*uv.y,1-uv.x,1);}"
    )}), {}),
    "hdr_viewer": (("glsl", {"source": (
        "vec4 material(vec2 uv){return vec4(4*uv.x-1.5,uv.y,.4,1);}"
    )}), {}),
    "cross_section": (("noise", {"noise": "Perlin", "scale": 5}), {"style": "Line", "thickness": 3}),
    "diffusion": (None, {"distance": 0.46}),
    "reaction_diffusion": (("cell_scatter", {
        "profile": "Disk", "scale": 8, "radius": 0.18, "seed": 11,
    }), {"iterations": 112, "radius": 1.6, "feed": 0.033, "kill": 0.059}),
    "extend_shape": (("shape", {
        "shape": "Disk", "width": 0.42, "height": 0.42,
    }), {"angle": 30, "distance": 0.44}),
    "curvature_smooth": (None, {"radius": 4, "strength": 8}),
    "blend": (None, {"blend": "Color"}),
    "fractal_noise": (None, {
        "profile": "Billowed Clouds", "seed": 21, "scale": 6, "gain": 0.64,
        "disorder": 1.25, "phase": 0.23, "anisotropy": 0.72, "angle": 35,
    }),
    "plasma": (None, {"scale": 9, "seed": 23, "warp": 1.15, "width": 0.31, "phase": 0.31}),
    "gaussian_noise": (None, {"seed": 11, "scale": 13, "deviation": 0.28}),
    "cell_scatter": (None, {"profile": "Gaussian", "seed": 35, "scale": 10, "radius": 0.57, "variation": 0.6}),
    "stripes": (None, {"frequency": 12, "angle": 35, "duty": 0.3, "phase": 0.15}),
    "weave": (None, {"columns": 9, "rows": 7, "width": 0.84, "relief": 0.88,
                     "diagonal": True, "disorder": 0.74, "seed": 27}),
    "triangle_grid": (None, {"columns": 7, "rows": 5, "line_width": 0.06}),
    "star": (None, {"points": 7, "radius": 0.45, "inner_ratio": 0.52, "angle": 90}),
    "axial_gradient": (None, {
        "profile": "Rounded", "start_x": 0.0, "start_y": 0.5, "end_x": 1.0, "end_y": 0.5,
        "repeats": 3, "peak": 0.35,
    }),
    "rgba_split": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(uv, 1-uv.x, 0.25 + uv.y * 0.75); }"
    )}), {}),
    "alpha_split": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(0.25, uv, uv.x * uv.y); }"
    )}), {}),
    "rgba_merge": (None, {}),
    "channel_mixer": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(uv, 1-uv.x, 1); }"
    )}), {"red": [0, 0, 1], "green": [0.5, -0.25, 0.5], "blue": [0, 1, 0]}),
    "multi_switch": (None, {"source": "C"}),
    "normal_combine": (None, {"strength": 0.75}),
    "levels": (("linear_gradient", {"angle": 35}), {
        "input_black": 0.18, "input_white": 0.85, "gamma": 2.1, "output_black": 0.06,
    }),
    "hsl": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(uv, 0.28, 1); }"
    )}), {"hue": 80, "saturation": 1.5, "lightness": 0.08}),
    "histogram_range": (("radial_gradient", {"radius": 0.63}), {"position": 0.65, "range": 0.4}),
    "histogram_scan": (("radial_gradient", {"radius": 0.72}), {"contrast": 0.91}),
    "histogram_select": (("radial_gradient", {"radius": 0.65}), {
        "position": 0.55, "range": 0.35, "contrast": 0.84,
    }),
    "histogram_shift": (("linear_gradient", {"angle": 23}), {"position": 0.48}),
    "replace_color": (("checker", {
        "color_a": [0.9, 0.06, 0.1, 1], "color_b": [0.55, 0.08, 0.16, 1],
    }), {"source": [1, 0, 0], "target": [0, 0.55, 1]}),
    "replace_color_range": (("checker", {
        "color_a": [1, 0.03, 0.03, 1], "color_b": [0.06, 0.71, 0.14, 1],
    }), {"target": [0.06, 0.42, 0.94]}),
    "color_match": (("checker", {
        "columns": 6, "rows": 6, "color_a": [0.65, 0.27, 0.11, 1],
        "color_b": [0.24, 0.09, 0.04, 1],
    }), {"target": [0.16, 0.44, 0.82]}),
    "lighting_cancel": (("glsl", {"source": (
        "vec4 material(vec2 uv){float shadow=0.25*uv.x+0.14*sin(uv.y*150.0);"
        "vec3 albedo=mix(vec3(.58,.34,.26),vec3(.28,.48,.56),smoothstep(.32,.68,uv.y));"
        "return vec4(albedo+shadow,1.0);}"
    )}), {"radius": 32, "strength": 0.95, "target": 0.51}),
    "height_frequencies": (("glsl", {"source": (
        "vec4 material(vec2 uv){float slope=0.25+0.50*uv.x;"
        "float grain=0.18*sin(uv.x*226.0)*sin(uv.y*163.0);"
        "return vec4(vec3(slope+grain),1.0);}"
    )}), {"radius": 16}),
    "highpass": (("brick", {"bevel": 0.18, "mortar": 0.12}), {"radius": 18, "strength": 1.5}),
    "curvature": (None, {"kernel": "Sobel", "radius": 3, "strength": 4}),
    "emboss": (("solid", {"color": [0.47, 0.24, 0.08, 1]}), {
        "radius": 2, "depth": 13, "angle": 140, "elevation": 25, "gloss": 0.45,
    }),
    "slope_blur": (("brick", {"bevel": 0.12}), {"distance": 36, "samples": 16, "mode": "Max"}),
    "nonuniform_blur": (("checker", {"columns": 11, "rows": 11}), {
        "radius": 32, "angle": 25, "anisotropy": 0.58, "samples": 8,
    }),
    "directional_warp": (("weave", {"columns": 9, "rows": 9}), {
        "strength": 0.17, "angle_span": 180, "trail": 0.35, "fade": 0.75,
    }),
    "auto_levels": (("histogram_range", {"position": 0.42, "range": 0.25}), {}),
    "min_max": (("glsl", {"source": (
        "vec4 material(vec2 uv) { return vec4(vec3(mix(0.27, 0.83, uv.x)), 1); }"
    )}), {}),
    "mask_distance": (("shape", {"shape": "Heart", "width": 0.53, "height": 0.51}), {"radius": 40}),
    "bevel": (("shape", {"shape": "Heart", "width": 0.67, "height": 0.65}), {"width": 18}),
    "tile_pattern": (("shape", {"shape": "Heart", "width": 0.89, "height": 0.87}), {
        "pattern": "Image", "columns": 6, "rows": 5, "seed": 37, "jitter": 0.19,
        "rotation": 45, "split": 0.56, "skip": 0.06,
    }),
    "scratches": (None, {"scale": 13, "seed": 71, "angle": 35, "curve": 0.12, "width": 0.05}),
    "gaussian_pattern": (None, {"columns": 4, "rows": 3, "sigma_x": 0.15, "sigma_y": 0.22}),
    "starburst": (None, {"branches": 27, "seed": 15, "jitter": 0.5, "variation": 0.75}),
    "shape_mapper": (None, {"shape": "Polygon", "segments": 6, "count": 18, "radius": 0.4, "width": 0.15}),
    "crystal_noise": (None, {"scale": 11, "seed": 61, "jitter": 0.86, "mode": "Creases"}),
    "volume_noise": (HEMISPHERE_POSITION, {"basis": "Simplex", "seed": 35, "scale": 7, "octaves": 3}),
    "volume_cells": (HEMISPHERE_POSITION, {"style": "Border", "seed": 11, "scale": 7, "octaves": 2}),
    "volume_gradient": (HEMISPHERE_POSITION, {"start": [0, 0, 0.5], "end": [0, 0, 1]}),
    "volume_mask": (HEMISPHERE_POSITION, {
        "shape": "Cylinder", "center": [0.5, 0.55, 0.83], "radius_x": 0.33,
        "radius_y": 0.15, "rotation_x": 25, "rotation_z": 35, "feather": 0.26,
    }),
    "shadow_mask": (("shape", {"shape": "NGon", "sides": 6, "width": 0.48, "height": 0.48}), {
        "distance": 34, "angle": -38, "softness": 17,
    }),
    "shape_effect": (("shape", {"shape": "Heart", "width": 0.63, "height": 0.55}), {
        "mode": "Drop Shadow", "radius": 24, "offset_x": 12, "offset_y": -15, "opacity": 0.85,
        "effect_color": [0.08, 0.03, 0.21], "fill_color": [1, 0.25, 0.08],
    }),
    "radial_blur": (("checker", {"columns": 6, "rows": 6}), {"angle": 50, "samples": 36}),
    "anisotropic_blur": (("checker", {"columns": 9, "rows": 9}), {
        "radius": 29, "angle": 30, "anisotropy": 0.88,
    }),
    "multi_directional_warp": (("weave", {"columns": 10, "rows": 10}), {
        "strength": 0.11, "angle": 18, "axes": "Four", "mode": "Max",
    }),
    "height_blend": (None, {"softness": 0.22, "offset": 0.13}),
    "gradient_map": (("radial_gradient", {"radius": 0.68}), {"space": "OKLab", "midpoint": 0.59}),
    "flood_fill": (("tile_pattern", {"pattern": "Disk", "columns": 5, "rows": 4, "size": 0.65}), {}),
    "region_color": (None, {"mode": "Color", "seed": 71}),
    "region_index": (None, {}),
    "region_coordinates": (None, {"mode": "Gradient", "angle": 20, "variation": 160}),
    "region_mapper": (None, {"scale": 0.9, "variation": 36, "seed": 19}),
}


def primary_output(kind):
    return next(spec["outputs"][0] for spec in patachon.nodes() if spec["type"] == kind)


def library_example(kind, add, connect, set_params=None):
    if kind in CORE_EXAMPLES:
        return core_example(kind, add, connect, "assets/file-example.png", set_params)
    upstream, params = LIBRARY_EXAMPLES[kind]
    if kind == "mosaic_warp":
        driver = add("fractal_noise", {"scale": 9, "seed": 71, "octaves": 2}, [0, 305])
        color = add("glsl", {"source": (
            "vec4 material(vec2 uv){return vec4(mix(vec3(.16,.07,.37),"
            "vec3(.93,.65,.15),uv.x)*(.55+.45*sin(uv.y*7.0)*sin(uv.y*7.0)),1);}"
        )}, [0, 20])
        target = add(kind, params, [300, 20])
        connect(driver, target, "driver")
        connect(color, target, "in")
        return target
    if kind == "ao_cancellation":
        ao = add("glsl", {"source": (
            "vec4 material(vec2 uv){float ao=0.28+0.72*smoothstep(0.04,0.42,abs(uv.x-0.5));"
            "return vec4(vec3(ao),1.0);}"
        )}, [0, 315])
        source = add("glsl", {"source": (
            "vec4 material(vec2 uv){float grain=0.82+0.18*sin(uv.x*56.0)*sin(uv.y*72.0);"
            "vec3 albedo=mix(vec3(.49,.14,.05),vec3(.08,.32,.52),smoothstep(.42,.58,uv.y));"
            "return vec4(albedo*grain*texture(input_a,uv).r,1.0);}"
        )}, [235, 20])
        target = add(kind, params, [470, 20])
        connect(ao, source, "in")
        connect(ao, target, "ao")
        connect(source, target, "base_color")
        return target
    if kind == "material_blend":
        a = add("material_channels", {"base_color": [0.38, 0.18, 0.07, 1], "height": 0.46,
                                      "specular_roughness": 0.74}, [236, 20])
        b = add("material_channels", {"base_color": [0.12, 0.37, 0.71, 1],
                                      "specular_roughness": 0.26}, [236, 360])
        height = add("fractal_noise", {"scale": 5, "seed": 20, "gain": 0.62}, [0, 360])
        connect(height, b, "height")
        target = add(kind, params, [540, 20])
        for port in ("base_color", "height", "specular_roughness"):
            connect(a, target, f"a_{port}", port)
            connect(b, target, f"b_{port}", port)
        return target
    if kind == "diffusion":
        color = add("glsl", {"source": (
            "vec4 material(vec2 uv){return vec4(mix(vec3(.84,.11,.27),"
            "vec3(.11,.55,.86),step(.5,uv.x)),1);}"
        )}, [0, 20])
        mask = add("glsl", {"source": (
            "vec4 material(vec2 uv){float d=min(length(uv-vec2(.29,.36)),"
            "length(uv-vec2(.71,.64)));return vec4(vec3(float(d<.09)),1);}"
        )}, [0, 230])
        target = add(kind, params, [238, 20])
        connect(color, target, "in")
        connect(mask, target, "mask")
        return target
    if kind in {"normal_facing", "normal_rotate", "normal_transform", "height_normal_blend"}:
        height = add("brick", {"bevel": 0.21}, [0, 20])
        normals = add("normal_world", {"depth": 0.42, "width": 28, "height": 22}, [236, 20])
        target = add(kind, params, [472, 20])
        connect(height, normals, "height")
        connect(normals, target, "in" if kind == "normal_transform" else "normal")
        if kind == "height_normal_blend":
            detail = add("fractal_noise", {"profile": "Clouds", "scale": 16}, [236, 232])
            connect(detail, target, "height")
        return target
    if kind in {"stamp_scatter", "scatter_mask"}:
        a = add("glsl", {"source": (
            "vec4 material(vec2 uv){vec2 t=uv-.5; float r=length(vec2(t.x,1.4*t.y));"
            "return vec4(0.96,0.46+0.5*uv.x,0.18,1-smoothstep(.4,.45,r));}"
        )}, [0, 20])
        b = add("glsl", {"source": (
            "vec4 material(vec2 uv){vec2 t=abs(uv-.5); float d=t.x+t.y;"
            "return vec4(.06,.65+uv.y*.25,.8,1-smoothstep(.36,.43,d));}"
        )}, [0, 230])
        scatter = add("stamp_scatter", LIBRARY_EXAMPLES["stamp_scatter"][1], [236, 20])
        connect(a, scatter, "pattern_a")
        connect(b, scatter, "pattern_b")
        if kind == "stamp_scatter":
            return scatter
        target = add(kind, params, [472, 20])
        connect(scatter, target, "instances", "instances")
        return target
    if kind == "vector_warp":
        source = add(*upstream, [0, 20])
        vectors = add("glsl", {"source": (
            "vec4 material(vec2 uv) { return vec4(0.5+0.45*sin(12.56637*uv.y),"
            "0.5+0.45*cos(12.56637*uv.x),0,1); }"
        )}, [0, 240])
        target = add(kind, params, [238, 20])
        connect(source, target, "in")
        connect(vectors, target, "vector")
        return target
    if kind in {"region_color", "region_coordinates", "region_index", "region_mapper"}:
        tiles = add("tile_pattern", {"columns": 6, "rows": 6, "split": 0.5, "size": 0.74}, [0, 20])
        labels = add("flood_fill", {}, [236, 20])
        target = add(kind, params, [472, 20])
        connect(tiles, labels, "in")
        connect(labels, target, "labels")
        if kind == "region_mapper":
            image = add("shape", {"shape": "Heart", "width": 0.9, "height": 0.85}, [236, 235])
            connect(image, target, "pattern")
        return target
    if kind == "auto_levels":
        gradient = add("radial_gradient", {"radius": 0.65}, [0, 20])
        compress = add(*upstream, [236, 20])
        target = add(kind, params, [472, 20])
        connect(gradient, compress, "in")
        connect(compress, target, "in")
        return target
    if kind == "rgba_merge":
        source = add("glsl", {"source": (
            "vec4 material(vec2 uv) { return vec4(uv, 1-uv.x, 0.2 + 0.8*uv.y); }"
        )}, [0, 20])
        split = add("rgba_split", {}, [236, 20])
        target = add(kind, params, [472, 20])
        connect(source, split, "in")
        for port in ("r", "g", "b", "a"):
            connect(split, target, port, port)
        return target
    if kind in {"curvature", "curvature_smooth", "curvature_mask"}:
        height = add("brick", {"bevel": 0.24}, [0, 20])
        normal = add("normalize", {"strength": 8.0}, [236, 20])
        connect(height, normal, "in")
        if kind == "curvature_mask":
            curvature = add("curvature_smooth", {"radius": 3, "strength": 12}, [472, 20])
            connect(normal, curvature, "normal")
            target = add(kind, params, [708, 20])
            connect(curvature, target, "curvature", "curvature")
        else:
            target = add(kind, params, [472, 20])
            connect(normal, target, "normal")
        return target
    upstream_port = {"tile_pattern": "pattern", "normal_world": "height", "normal_to_height": "normal",
                     "volume_noise": "position", "volume_cells": "position",
                     "volume_gradient": "position", "volume_mask": "position",
                     "triplanar": "position", "planar_projection": "position",
                     "material_selector": "id_map", "position_falloff": "position",
                     "normal_light": "normal", "material_channels": "base_color",
                     "material_transform": "base_color", "dielectric_f0": "ior_map",
                     "albedo_check": "base_color", "crop_maps": "a",
                     "spec_gloss": "base_color", "caustics": "height"}.get(kind, "in")
    inputs = [(upstream_port, *upstream)] if upstream else []
    if kind == "spec_gloss":
        inputs.extend([
            ("metalness", "shape", {"shape": "Disk", "width": 0.82, "height": 0.82}),
            ("roughness", "linear_gradient", {"angle": 61}),
        ])
    elif kind == "crop_maps":
        inputs.append(("b", "brick", {"columns": 7, "rows": 7, "mortar": 0.13}))
    elif kind == "deposition_mask":
        inputs.extend([
            ("normal", *HEMISPHERE_NORMAL),
            ("ao", "glsl", {"source": (
                "vec4 material(vec2 uv) { vec2 d=uv-0.5; "
                "float recess=1.0-smoothstep(0.025,0.11,abs(d.x+0.18*sin(14.0*d.y))); "
                "return vec4(vec3(0.92-0.86*recess),1); }"
            )}),
        ])
    elif kind == "switch":
        inputs.extend([("a", "noise", {"noise": "Perlin"}), ("b", "brick", {})])
    elif kind == "mapped_rotation":
        inputs.append(("rotation", "radial_gradient", {"radius": 0.71}))
    elif kind == "position_falloff":
        inputs.append(("variation", "fractal_noise", {"scale": 9, "seed": 87}))
    elif kind == "triplanar":
        inputs.extend([
            ("normal", *HEMISPHERE_NORMAL),
            ("x", "checker", {"columns": 4, "rows": 4, "color_a": [0.05, 0.27, 0.84, 1]}),
            ("z", "checker", {"columns": 4, "rows": 4, "color_a": [0.82, 0.31, 0.06, 1]}),
        ])
    elif kind == "planar_projection":
        inputs.extend([
            ("normal", *HEMISPHERE_NORMAL),
            ("decal", "glsl", {"source": (
                "vec4 material(vec2 uv) { float r=length(uv-0.5); "
                "vec3 hue=mix(vec3(.95,.3,.06),vec3(.1,.6,.94),uv.y); "
                "return vec4(hue,1.0-smoothstep(.34,.36,r)); }"
            )}),
        ])
    elif kind == "alpha_merge":
        inputs.append(("alpha", "radial_gradient", {"radius": 0.6}))
    elif kind == "blend":
        inputs.extend([
            ("base", "checker", {"columns": 6, "rows": 6, "color_a": [0.4, 0.05, 0.12, 1]}),
            ("top", "checker", {"columns": 4, "rows": 4,
                               "color_a": [0.08, 0.45, 0.87, 1],
                               "color_b": [0.92, 0.31, 0.04, 1]}),
        ])
    elif kind == "multi_switch":
        inputs.extend([("a", "noise", {}), ("c", "weave", {"columns": 4, "rows": 4})])
    elif kind == "normal_combine":
        inputs.extend([
            ("base", "glsl", {"source": (
                "vec4 material(vec2 uv) { vec3 n=normalize(vec3(uv.x-0.5,0.0,0.7)); "
                "return vec4(0.5+0.5*n,1); }"
            )}),
            ("detail", "glsl", {"source": (
                "vec4 material(vec2 uv) { vec3 n=normalize(vec3(0.0,sin(uv.y*50)*0.4,1.0)); "
                "return vec4(0.5+0.5*n,1); }"
            )}),
        ])
    elif kind == "histogram_scan":
        inputs.append(("position_map", "linear_gradient", {"angle": 30}))
    elif kind == "emboss":
        inputs.append(("height", "brick", {"bevel": 0.18}))
    elif kind == "slope_blur":
        inputs.append(("slope", "fractal_noise", {"profile": "Clouds", "scale": 6, "seed": 17}))
    elif kind == "nonuniform_blur":
        inputs.append(("blur_map", "linear_gradient", {"angle": 25}))
    elif kind == "directional_warp":
        inputs.extend([
            ("intensity_map", "radial_gradient", {"radius": 0.64}),
            ("angle_map", "fractal_noise", {"profile": "Clouds", "scale": 3, "seed": 11}),
        ])
    elif kind == "multi_directional_warp":
        inputs.append(("intensity_map", "fractal_noise", {"profile": "Clouds", "scale": 5}))
    elif kind == "height_blend":
        inputs.extend([
            ("bottom", "brick", {"mortar": 0.13, "bevel": 0.12}),
            ("top", "radial_gradient", {"radius": 0.68}),
        ])
    elif kind == "shape_mapper":
        inputs.append(("in", "shape", {"shape": "Heart", "width": 0.93, "height": 0.9}))
    sources = [(port, add(source, settings, [0, 20 + 215 * i]))
               for i, (port, source, settings) in enumerate(inputs)]
    target = add(kind, params, [236 if sources else 0, 20])
    for port, source in sources:
        connect(source, target, port)
    return target


def image_fixture(directory: Path) -> Path:
    path = directory / "file-example.png"
    image = Image.new("RGBA", (32, 32))
    image.putdata([
        (32 + 6 * x, 30 + 6 * y, 225 if ((x // 8) ^ (y // 8)) & 1 else 72, 255)
        for y in range(32) for x in range(32)
    ])
    image.save(path)
    return path


def core_example(kind, create, link, fixture, set_params):
    settings = {
        "file": {"path": str(fixture)},
        "normalize": {"strength": 0.18},
        "ambient_occlusion": {"strength": 1.65},
        "glsl": {"source": "vec4 material(vec2 uv) { return vec4(uv, texture(input_a, uv).r, 1.0); }"},
        "transform": {"x": 0.13, "y": -0.07, "angle": 27, "scale_x": 0.68, "scale_y": 0.81},
        "pbr": {"base_color": [0.2, 0.41, 0.69], "base_metalness": 0.3, "coat_weight": 0.3},
        "interpolate": {"space": "Oklab"},
        "blend": {"blend": "Screen", "opacity": 0.78},
    }.get(kind, {})
    target = create(kind, settings, [510, 20])
    if kind in {"blur", "threshold", "layers", "blend", "multiply", "interpolate", "pbr", "glsl", "transform", "normalize", "ambient_occlusion", "perturb"}:
        def add(kind, left, top, **params):
            return create(kind, params, [left, top])

        def connect(source, slot):
            link(source, target, slot)

        if kind in {"blur", "threshold"}:
            connect(add("noise", 0, 20, scale=12.0, noise="Perlin"), "in")
        elif kind == "normalize":
            connect(add("sine", 0, 20, frequency=3.0, orientation=45), "in")
        elif kind == "ambient_occlusion":
            connect(add("noise", 0, 20, noise="Worley Edge", scale=8.0), "in")
        elif kind == "perturb":
            connect(add("shape", 0, 20, shape="Disk"), "in")
            connect(add("sine", 0, 245, frequency=3.0, orientation=90), "u")
            connect(add("sine", 0, 470, frequency=2.0), "v")
        elif kind == "glsl":
            connect(add("noise", 0, 20, scale=7.0), "in")
        elif kind == "transform":
            connect(add("shape", 0, 20, shape="Heart", width=0.76, height=0.83), "in")
        elif kind == "pbr":
            pass
        else:
            a = add("solid", 0, 20, color=[0.1, 0.25, 0.72, 1])
            if kind == "interpolate":
                b = add("solid", 0, 245, color=[0.95, 0.22, 0.14, 1])
                mask = add("noise", 0, 470, noise="Worley Edge")
                connect(a, "a")
                connect(b, "b")
                connect(mask, "mask")
            else:
                shape = add("shape", 0, 245)
                b = add("glsl", 238, 245, source=(
                    "vec4 material(vec2 uv) { return vec4(0.85, 0.32, 0.12, "
                    "0.85 * texture(input_a, uv).r); }"
                ))
                link(shape, b, "in")
                if kind == "layers":
                    connect(a, "layer_1")
                    connect(b, "layer_2")
                    disk = add("shape", 0, 470, shape="Disk", width=0.32, height=0.32, x=0.65, y=0.65)
                    overlay = add("glsl", 238, 470, source=(
                        "vec4 material(vec2 uv) { return vec4(0.85, 0.93, 1.0, texture(input_a, uv).r); }"
                    ))
                    link(disk, overlay, "in")
                    connect(overlay, "layer_3")
                    set_params(target, {"opacity_2": 0.72})
                else:
                    connect(a, "base")
                    connect(b, "top")
    return target


def example(kind: str, fixture: Path):
    graph = patachon.Graph()

    def add(kind, params, position):
        node = graph.add_node(kind, *position)
        for key, value in params.items():
            if kind == "hald_clut" and key == "path":
                value = str(Path(__file__).resolve().parents[1] / "docs" / "examples" / value)
            graph.set_parameter(node, key, value)
        return node

    if kind in CORE_EXAMPLES or kind == "blend":
        def set_params(node, params):
            for key, value in params.items():
                graph.set_parameter(node, key, value)
        target = core_example(kind, add, graph.connect, str(fixture.resolve()), set_params)
    else:
        target = library_example(kind, add, graph.connect)
    graph.set_output(target, primary_output(kind))
    return graph, target
