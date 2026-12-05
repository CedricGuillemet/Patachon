use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub enum Field {
    Number(f32, f32, f32),
    Choice(usize, &'static [&'static str]),
    Color([f32; 4]),
    Color3([f32; 3]),
    Vector3([f32; 3]),
    Text(&'static str),
    Boolean(bool),
}

impl Field {
    pub fn default_value(self) -> Value {
        match self {
            Self::Number(v, ..) => json!(v),
            Self::Choice(v, options) => json!(options[v]),
            Self::Color(v) => json!(v),
            Self::Color3(v) | Self::Vector3(v) => json!(v),
            Self::Text(v) => json!(v),
            Self::Boolean(v) => json!(v),
        }
    }

    pub fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Number(_, min, max) => value.as_f64().is_some_and(|v| {
                (f64::from(min)..=f64::from(max)).contains(&v) || (min..=max).contains(&(v as f32))
            }),
            Self::Choice(_, options) => value.as_str().is_some_and(|v| options.contains(&v)),
            Self::Text(_) => value.as_str().is_some_and(|s| !s.contains('\0')),
            Self::Boolean(_) => value.is_boolean(),
            Self::Vector3(_) => value.as_array().is_some_and(|v| {
                v.len() == 3
                    && v.iter()
                        .all(|c| c.as_f64().is_some_and(|c| (-1.0..=1.0).contains(&c)))
            }),
            Self::Color(_) | Self::Color3(_) => value.as_array().is_some_and(|v| {
                v.len()
                    == if matches!(self, Self::Color3(_)) {
                        3
                    } else {
                        4
                    }
                    && v.iter()
                        .all(|c| c.as_f64().is_some_and(|c| (0.0..=1.0).contains(&c)))
            }),
        }
    }
}

pub const MATERIAL_MAPS: &[&str] = &[
    "base_color",
    "base_metalness",
    "specular_roughness",
    "normal",
    "height",
    "ao",
    "geometry_opacity",
    "emission_color",
];

pub struct NodeSpec {
    pub kind: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub inputs: &'static [&'static str],
    pub fields: &'static [(&'static str, &'static str, Field)],
}

use Field::{Boolean, Choice as C, Color, Color3, Number as N, Text, Vector3};
pub const DEFAULT_GLSL: &str = "vec4 material(vec2 uv) {\n    return vec4(uv, 0.4, 1.0);\n}\n";
pub const BLENDS: &[&str] = &[
    "Normal",
    "Multiply",
    "Screen",
    "Add",
    "Overlay",
    "Subtract",
    "Min",
    "Max",
    "Color Burn",
    "Color Dodge",
    "Difference",
    "Linear Burn",
    "Color",
    "Luminosity",
    "Dissolve",
];
const LEGACY_NODES: &[NodeSpec] = &[
    NodeSpec {
        kind: "rectangle",
        title: "Rectangle (legacy)",
        category: "Legacy",
        inputs: &[],
        fields: &[
            ("width", "Width", N(0.65, 0.01, 1.0)),
            ("height", "Height", N(0.55, 0.01, 1.0)),
            ("x", "Center X", N(0.5, 0.0, 1.0)),
            ("y", "Center Y", N(0.5, 0.0, 1.0)),
            ("radius", "Corner radius", N(0.08, 0.0, 0.5)),
            ("softness", "Softness", N(0.005, 0.0, 0.2)),
            ("color", "Fill", Color([1.0; 4])),
        ],
    },
    NodeSpec {
        kind: "sphere",
        title: "Sphere (legacy)",
        category: "Legacy",
        inputs: &[],
        fields: &[
            ("radius", "Radius", N(0.36, 0.01, 0.75)),
            ("x", "Center X", N(0.5, 0.0, 1.0)),
            ("y", "Center Y", N(0.5, 0.0, 1.0)),
            ("height", "Height", N(1.0, 0.0, 2.0)),
            ("angle", "Light direction", N(125.0, 0.0, 360.0)),
            ("shading", "Shading", N(0.85, 0.0, 1.0)),
        ],
    },
];

pub const SHAPES: &[&str] = &["Disk", "Rectangle", "NGon", "Heart", "Diamond", "Capsule"];
pub const CROP_MAPS: &[&str] = &["a", "b", "c", "d", "e", "f", "g", "h"];
pub const QUAD_CORNERS: [(&str, &str); 4] = [
    ("bl_x", "bl_y"),
    ("br_x", "br_y"),
    ("tr_x", "tr_y"),
    ("tl_x", "tl_y"),
];
pub const NODES: &[NodeSpec] = &[
    NodeSpec {
        kind: "caustics",
        title: "Caustics",
        category: "Generators",
        inputs: &["height"],
        fields: &[
            ("height_scale", "Surface height scale", N(0.06, 0.0, 0.5)),
            ("distance", "Projection distance", N(0.12, 0.0, 0.5)),
            ("ior", "Surface IOR", N(1.333, 1.0, 2.0)),
            ("radius", "Spot radius (pixels)", N(2.0, 1.0, 8.0)),
            ("gain", "Incident intensity", N(0.45, 0.0, 4.0)),
            ("source", "Light source", C(0, &["Overhead", "Point"])),
            ("light_x", "Light X", N(0.5, -1.0, 2.0)),
            ("light_y", "Light Y", N(0.5, -1.0, 2.0)),
            ("light_z", "Light Z", N(1.5, 1.05, 4.0)),
        ],
    },
    NodeSpec {
        kind: "waveform",
        title: "Waveform",
        category: "Generators",
        inputs: &["signal"],
        fields: &[
            (
                "source",
                "Source",
                C(0, &["Value noise", "Cosine", "Signal map"]),
            ),
            ("samples", "Samples", N(48.0, 4.0, 128.0)),
            ("frequency", "Frequency", N(4.0, 1.0, 32.0)),
            ("phase", "Phase", N(0.0, 0.0, 1.0)),
            ("minimum", "Minimum height", N(0.06, 0.0, 1.0)),
            ("maximum", "Maximum height", N(0.82, 0.0, 1.0)),
            ("roughness", "Roughness", N(0.0, 0.0, 1.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("alignment", "Alignment", C(0, &["Centered", "Bottom"])),
            ("stamp", "Stamp", C(0, &["Bar", "Ellipse", "Diamond"])),
            ("fill", "Column width", N(0.85, 0.05, 1.0)),
        ],
    },
    NodeSpec {
        kind: "blue_noise",
        title: "Blue Noise",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("strength", "High-pass strength", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "cellular_pattern",
        title: "Cellular Pattern",
        category: "Generators",
        inputs: &["in"],
        fields: &[
            (
                "style",
                "Style",
                C(0, &["Hard walls", "Soft walls", "Flat cells"]),
            ),
            ("scale", "Cells per axis", N(8.0, 2.0, 64.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("jitter", "Jitter", N(0.7, 0.0, 1.0)),
            ("wall", "Wall half-width", N(0.075, 0.0, 0.3)),
            ("softness", "Wall softness", N(0.09, 0.0, 0.25)),
            ("color_seed", "Cell color seed", N(0.0, 0.0, 65535.0)),
            ("invert", "Invert", Boolean(false)),
        ],
    },
    NodeSpec {
        kind: "anisotropic_noise",
        title: "Anisotropic Noise",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("columns", "Columns", N(24.0, 1.0, 256.0)),
            ("rows", "Rows", N(4.0, 1.0, 256.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            (
                "orientation",
                "Orientation",
                C(0, &["Default", "Rotate 90 degrees"]),
            ),
            ("smoothness", "Transition width", N(0.75, 0.0, 1.0)),
            ("curve", "Transition curve", C(1, &["Linear", "Smooth"])),
            ("offset_x", "Offset U", N(0.0, -2.0, 2.0)),
            ("offset_y", "Offset V", N(0.0, -2.0, 2.0)),
        ],
    },
    NodeSpec {
        kind: "directional_noise",
        title: "Directional Noise",
        category: "Generators",
        inputs: &[],
        fields: &[
            (
                "profile",
                "Profile",
                C(0, &["Soft", "Ridges", "Fibers", "Broken"]),
            ),
            ("scale", "Grid scale", N(15.0, 2.0, 64.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("angle", "Angle", N(25.0, -180.0, 180.0)),
            ("spread", "Angle variation", N(7.0, 0.0, 180.0)),
            ("jitter", "Position jitter", N(0.7, 0.0, 1.0)),
            ("length", "Length", N(0.9, 0.2, 1.35)),
            ("width", "Width", N(0.2, 0.06, 0.8)),
            ("offset_x", "Offset U", N(0.0, -2.0, 2.0)),
            ("offset_y", "Offset V", N(0.0, -2.0, 2.0)),
        ],
    },
    NodeSpec {
        kind: "fractal_noise",
        title: "Fractal Noise",
        category: "Generators",
        inputs: &[],
        fields: &[
            (
                "profile",
                "Profile",
                C(
                    0,
                    &[
                        "Fractal Sum",
                        "Clouds",
                        "Ridged",
                        "Billowed Clouds",
                        "Turbulent Clouds",
                    ],
                ),
            ),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("scale", "Scale", N(5.0, 1.0, 128.0)),
            ("octaves", "Octaves", N(5.0, 1.0, 8.0)),
            ("gain", "Gain", N(0.55, 0.0, 1.0)),
            ("lacunarity", "Lacunarity", N(2.0, 1.0, 4.0)),
            ("offset_x", "Tile offset X", N(0.0, -2.0, 2.0)),
            ("offset_y", "Tile offset Y", N(0.0, -2.0, 2.0)),
            ("disorder", "Disorder travel", N(0.0, 0.0, 4.0)),
            ("phase", "Disorder phase", N(0.0, 0.0, 1.0)),
            ("anisotropy", "Disorder anisotropy", N(0.0, 0.0, 1.0)),
            ("angle", "Disorder direction", N(0.0, -180.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "plasma",
        title: "Plasma",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("scale", "Scale", N(8.0, 1.0, 128.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("warp", "Warp", N(0.7, 0.0, 2.0)),
            ("width", "Valley width", N(0.24, 0.02, 1.0)),
            ("phase", "Disorder phase", N(0.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "gaussian_noise",
        title: "Gaussian Noise",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("scale", "Scale", N(8.0, 1.0, 256.0)),
            ("deviation", "Deviation", N(0.23, 0.0, 0.5)),
        ],
    },
    NodeSpec {
        kind: "cell_scatter",
        title: "Cell Scatter",
        category: "Generators",
        inputs: &[],
        fields: &[
            (
                "profile",
                "Profile",
                C(0, &["Disk", "Diamond", "Square", "Gaussian"]),
            ),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("scale", "Scale", N(9.0, 2.0, 128.0)),
            ("radius", "Radius", N(0.34, 0.02, 0.95)),
            ("jitter", "Jitter", N(0.75, 0.0, 1.0)),
            ("variation", "Brightness variation", N(0.4, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "stripes",
        title: "Stripes",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("frequency", "Frequency", N(8.0, 1.0, 128.0)),
            ("angle", "Angle", N(0.0, -180.0, 180.0)),
            ("duty", "Duty cycle", N(0.5, 0.0, 1.0)),
            ("phase", "Phase", N(0.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "mesh_blocks",
        title: "Mesh Blocks",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("columns", "Column pairs", N(6.0, 1.0, 48.0)),
            ("rows", "Row pairs", N(6.0, 1.0, 48.0)),
            ("width", "Block width", N(0.3, 0.05, 1.0)),
            ("length", "Block length", N(0.9, 0.05, 1.0)),
            ("bevel", "Bevel width", N(0.11, 0.0, 0.5)),
            ("diagonal", "Rotate 45 degrees", Boolean(false)),
        ],
    },
    NodeSpec {
        kind: "hex_cells",
        title: "Hexagonal Cells",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("profile", "Profile", C(0, &["Domes", "Hexagons"])),
            ("columns", "Columns", N(8.0, 1.0, 48.0)),
            ("row_pairs", "Staggered row pairs", N(5.0, 1.0, 32.0)),
            ("gap", "Joint width", N(0.08, 0.0, 0.9)),
            ("relief", "Relief", N(0.8, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "arc_pavement",
        title: "Arc Pavement",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("columns", "Arch columns", N(3.0, 1.0, 16.0)),
            ("rows", "Courses", N(9.0, 1.0, 24.0)),
            ("bricks", "Bricks per arch", N(7.0, 2.0, 24.0)),
            ("curvature", "Arch rise", N(0.55, 0.0, 1.0)),
            ("gap", "Joint width", N(0.09, 0.0, 0.45)),
            ("variation", "Height variation", N(0.35, 0.0, 1.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
        ],
    },
    NodeSpec {
        kind: "fiber_strands",
        title: "Fiber Strands",
        category: "Generators",
        inputs: &[],
        fields: &[
            (
                "profile",
                "Profile",
                C(0, &["Straight", "Wavy", "Bristle", "Loose"]),
            ),
            ("direction", "Direction", C(0, &["Vertical", "Horizontal"])),
            ("count", "Strands", N(24.0, 2.0, 96.0)),
            ("repeats", "Along-strand repeats", N(3.0, 1.0, 12.0)),
            ("width", "Strand width", N(0.5, 0.1, 1.0)),
            ("disorder", "Disorder", N(0.35, 0.0, 1.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
        ],
    },
    NodeSpec {
        kind: "weave",
        title: "Weave",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("columns", "Column pairs", N(6.0, 1.0, 64.0)),
            ("rows", "Row pairs", N(6.0, 1.0, 64.0)),
            ("width", "Thread width", N(0.74, 0.1, 1.0)),
            ("relief", "Relief", N(0.7, 0.0, 1.0)),
            ("diagonal", "Rotate 45 degrees", Boolean(false)),
            ("disorder", "Disorder", N(0.0, 0.0, 1.0)),
            ("seed", "Disorder seed", N(0.0, 0.0, 65535.0)),
        ],
    },
    NodeSpec {
        kind: "triangle_grid",
        title: "Triangle Grid",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("columns", "Columns", N(8.0, 1.0, 128.0)),
            ("rows", "Row pairs", N(5.0, 1.0, 64.0)),
            ("line_width", "Line width", N(0.055, 0.002, 0.3)),
        ],
    },
    NodeSpec {
        kind: "star",
        title: "Star",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("points", "Points", N(5.0, 3.0, 32.0)),
            ("radius", "Radius", N(0.4, 0.01, 0.7)),
            ("inner_ratio", "Inner ratio", N(0.45, 0.05, 1.0)),
            ("angle", "Angle", N(90.0, -180.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "volume_noise",
        title: "3D Noise",
        category: "Generators",
        inputs: &["position"],
        fields: &[
            ("basis", "Basis", C(0, &["Perlin", "Simplex", "Ridged"])),
            ("scale", "Scale", N(5.0, 0.1, 64.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("octaves", "Octaves", N(3.0, 1.0, 8.0)),
            ("gain", "Gain", N(0.5, 0.0, 0.9)),
            ("lacunarity", "Lacunarity", N(2.0, 1.0, 4.0)),
            ("size", "Axis scale", Vector3([1.0; 3])),
            ("offset", "Offset", Vector3([0.0; 3])),
            ("slice", "Fallback Z", N(0.5, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "volume_cells",
        title: "3D Cellular Noise",
        category: "Generators",
        inputs: &["position"],
        fields: &[
            (
                "style",
                "Style",
                C(
                    0,
                    &[
                        "Nearest", "Second", "Gap", "Border", "Cell ID", "Product", "Ratio",
                    ],
                ),
            ),
            (
                "metric",
                "Metric",
                C(0, &["Euclidean", "Manhattan", "Chebyshev"]),
            ),
            ("scale", "Scale", N(6.0, 0.1, 64.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("octaves", "Octaves", N(1.0, 1.0, 5.0)),
            ("gain", "Gain", N(0.5, 0.0, 0.9)),
            ("lacunarity", "Lacunarity", N(2.0, 1.0, 4.0)),
            ("jitter", "Jitter", N(0.8, 0.0, 1.0)),
            ("border", "Border width", N(0.08, 0.005, 0.5)),
            ("invert", "Invert", Boolean(false)),
            ("size", "Axis scale", Vector3([1.0; 3])),
            ("offset", "Offset", Vector3([0.0; 3])),
            ("slice", "Fallback Z", N(0.5, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "volume_gradient",
        title: "3D Linear Gradient",
        category: "Generators",
        inputs: &["position"],
        fields: &[
            ("start", "Start XYZ", Vector3([0.0; 3])),
            ("end", "End XYZ", Vector3([1.0; 3])),
            ("contrast", "Contrast", N(0.0, 0.0, 1.0)),
            ("slice", "Fallback Z", N(0.5, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "volume_mask",
        title: "3D Volume Mask",
        category: "Generators",
        inputs: &["position"],
        fields: &[
            ("shape", "Shape", C(0, &["Sphere", "Box", "Cylinder"])),
            ("center", "Center XYZ", Vector3([0.5; 3])),
            ("radius_x", "Half size X", N(0.36, 0.01, 2.0)),
            ("radius_y", "Half size Y", N(0.36, 0.01, 2.0)),
            ("radius_z", "Half size Z", N(0.36, 0.01, 2.0)),
            ("rotation_x", "Rotation X", N(0.0, -180.0, 180.0)),
            ("rotation_y", "Rotation Y", N(0.0, -180.0, 180.0)),
            ("rotation_z", "Rotation Z", N(0.0, -180.0, 180.0)),
            ("feather", "Feather", N(0.05, 0.0, 1.0)),
            ("slice", "Fallback Z", N(0.5, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "stamp_scatter",
        title: "Stamp Scatter",
        category: "Generators",
        inputs: &["pattern_a", "pattern_b", "mask"],
        fields: &[
            ("columns", "Columns", N(9.0, 1.0, 64.0)),
            ("rows", "Rows", N(9.0, 1.0, 64.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("size", "Stamp size", N(0.84, 0.01, 1.5)),
            ("jitter", "Position jitter", N(0.73, 0.0, 1.0)),
            ("size_variation", "Size variation", N(0.35, 0.0, 1.0)),
            ("angle", "Rotation", N(0.0, -180.0, 180.0)),
            (
                "rotation_variation",
                "Rotation variation",
                N(140.0, 0.0, 180.0),
            ),
            ("density", "Density", N(1.0, 0.0, 1.0)),
            ("pattern_mix", "Chance of pattern B", N(0.5, 0.0, 1.0)),
            ("tint_variation", "Darkening variation", N(0.0, 0.0, 1.0)),
            (
                "coverage",
                "Pattern coverage",
                C(0, &["Alpha", "Luminance"]),
            ),
        ],
    },
    NodeSpec {
        kind: "scatter_mask",
        title: "Scatter Mask",
        category: "Filters",
        inputs: &["instances"],
        fields: &[
            ("pattern", "Pattern", C(0, &["All", "A", "B"])),
            ("density", "Keep probability", N(1.0, 0.0, 1.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("mode", "Coverage", C(0, &["Soft", "Binary"])),
        ],
    },
    NodeSpec {
        kind: "tile_pattern",
        title: "Tile Pattern",
        category: "Generators",
        inputs: &["pattern"],
        fields: &[
            ("pattern", "Stamp", C(0, &["Rectangle", "Disk", "Image"])),
            ("columns", "Columns", N(8.0, 1.0, 64.0)),
            ("rows", "Rows", N(8.0, 1.0, 64.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("size", "Size", N(0.8, 0.02, 1.0)),
            ("jitter", "Position jitter", N(0.0, 0.0, 0.9)),
            ("rotation", "Rotation jitter", N(0.0, 0.0, 180.0)),
            ("skip", "Skip chance", N(0.0, 0.0, 1.0)),
            ("split", "Split chance", N(0.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "scratches",
        title: "Scratches",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("scale", "Scale", N(12.0, 1.0, 128.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("length", "Length", N(0.9, 0.02, 1.45)),
            ("width", "Width", N(0.035, 0.002, 0.15)),
            ("angle", "Angle", N(35.0, -180.0, 180.0)),
            ("spread", "Angle variation", N(15.0, 0.0, 180.0)),
            ("curve", "Curvature", N(0.1, 0.0, 0.25)),
            ("density", "Density", N(0.8, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "gaussian_pattern",
        title: "Gaussian Pattern",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("columns", "Columns", N(1.0, 1.0, 32.0)),
            ("rows", "Rows", N(1.0, 1.0, 32.0)),
            ("sigma_x", "Width", N(0.18, 0.015, 0.4)),
            ("sigma_y", "Height", N(0.18, 0.015, 0.4)),
        ],
    },
    NodeSpec {
        kind: "polygon_slices",
        title: "Polygon Slices",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("profile", "Profile", C(0, &["Solid", "Raised", "Recessed"])),
            ("sides", "Sides", N(6.0, 3.0, 32.0)),
            ("radius", "Outer radius", N(0.42, 0.01, 0.49)),
            ("angle", "Rotation", N(0.0, -180.0, 180.0)),
            ("tiles", "Tiles per axis", N(1.0, 1.0, 16.0)),
            ("explode", "Slice separation", N(0.0, 0.0, 1.0)),
            ("slice_size", "Slice size", N(1.0, 0.0, 1.0)),
            ("curve", "Gradient curve", N(0.0, -1.0, 1.0)),
            ("gradient", "Gradient amount", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "starburst",
        title: "Starburst",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("branches", "Branches", N(15.0, 3.0, 128.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("radius", "Radius", N(0.47, 0.015, 0.7)),
            ("width", "Branch width", N(0.22, 0.01, 0.5)),
            ("angle", "Angle", N(0.0, -180.0, 180.0)),
            ("jitter", "Angle jitter", N(0.0, 0.0, 1.0)),
            ("variation", "Length variation", N(0.45, 0.0, 1.0)),
            ("tiling", "Tiling", N(1.0, 1.0, 16.0)),
        ],
    },
    NodeSpec {
        kind: "shape_mapper",
        title: "Shape Mapper",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("shape", "Path", C(0, &["Circle", "Polygon"])),
            ("segments", "Polygon sides", N(6.0, 3.0, 32.0)),
            ("count", "Repeat count", N(12.0, 1.0, 128.0)),
            ("radius", "Radius", N(0.34, 0.02, 0.7)),
            ("width", "Band width", N(0.11, 0.01, 0.65)),
            ("angle", "Angle", N(0.0, -180.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "crystal_noise",
        title: "Crystal Noise",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("mode", "Mode", C(0, &["Facets", "Creases"])),
            ("scale", "Scale", N(10.0, 1.0, 128.0)),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("jitter", "Jitter", N(0.65, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "axial_gradient",
        title: "Axial Gradient",
        category: "Generators",
        inputs: &[],
        fields: &[
            (
                "profile",
                "Profile",
                C(0, &["Linear", "Reflected", "Rounded"]),
            ),
            ("start_x", "Start X", N(0.2, 0.0, 1.0)),
            ("start_y", "Start Y", N(0.2, 0.0, 1.0)),
            ("end_x", "End X", N(0.8, 0.0, 1.0)),
            ("end_y", "End Y", N(0.8, 0.0, 1.0)),
            ("repeats", "Repetitions", N(1.0, 1.0, 32.0)),
            ("peak", "Peak position", N(0.5, 0.01, 0.99)),
        ],
    },
    NodeSpec {
        kind: "shape",
        title: "Shape",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("shape", "Shape", C(1, SHAPES)),
            ("width", "Width", N(0.65, 0.01, 1.0)),
            ("height", "Height", N(0.55, 0.01, 1.0)),
            ("x", "Center X", N(0.5, 0.0, 1.0)),
            ("y", "Center Y", N(0.5, 0.0, 1.0)),
            ("radius", "Corner radius", N(0.08, 0.0, 0.5)),
            ("softness", "Softness", N(0.005, 0.0, 0.2)),
            ("sides", "Polygon sides", N(6.0, 3.0, 32.0)),
        ],
    },
    NodeSpec {
        kind: "checker",
        title: "Checker",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("columns", "Columns", N(8.0, 1.0, 64.0)),
            ("rows", "Rows", N(8.0, 1.0, 64.0)),
            ("color_a", "Color A", Color([0.035, 0.035, 0.035, 1.0])),
            ("color_b", "Color B", Color([0.92, 0.92, 0.92, 1.0])),
        ],
    },
    NodeSpec {
        kind: "brick",
        title: "Brick",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("pattern", "Pattern", C(0, &["Staggered", "Stacked"])),
            ("columns", "Columns", N(4.0, 1.0, 64.0)),
            ("rows", "Rows", N(8.0, 1.0, 64.0)),
            ("mortar", "Mortar width", N(0.08, 0.0, 0.9)),
            ("bevel", "Bevel width", N(0.055, 0.0, 0.5)),
        ],
    },
    NodeSpec {
        kind: "linear_gradient",
        title: "Linear Gradient",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("angle", "Angle", N(0.0, -180.0, 180.0)),
            ("width", "Width", N(1.0, 0.01, 2.0)),
            ("offset", "Offset", N(0.0, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "radial_gradient",
        title: "Radial Gradient",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("mode", "Mode", C(0, &["Radial", "Circular"])),
            ("x", "Center X", N(0.5, 0.0, 1.0)),
            ("y", "Center Y", N(0.5, 0.0, 1.0)),
            ("radius", "Radius", N(0.5, 0.01, 2.0)),
            ("falloff", "Falloff", N(1.0, 0.1, 8.0)),
            ("angle", "Seam angle", N(0.0, -180.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "transform",
        title: "Transform",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("x", "Offset X", N(0.0, -0.5, 0.5)),
            ("y", "Offset Y", N(0.0, -0.5, 0.5)),
            ("angle", "Rotation", N(0.0, -180.0, 180.0)),
            ("scale_x", "Scale X", N(1.0, 0.05, 4.0)),
            ("scale_y", "Scale Y", N(1.0, 0.05, 4.0)),
        ],
    },
    NodeSpec {
        kind: "crop_maps",
        title: "Crop Maps",
        category: "Transforms",
        inputs: CROP_MAPS,
        fields: &[
            ("x", "Region center X", N(0.5, 0.0, 1.0)),
            ("y", "Region center Y", N(0.5, 0.0, 1.0)),
            ("width", "Region width", N(0.5, 0.01, 2.0)),
            ("height", "Region height", N(0.5, 0.01, 2.0)),
            ("angle", "Region rotation", N(0.0, -180.0, 180.0)),
            ("background", "Background", Color([0.0; 4])),
            (
                "normal_slot",
                "Normal map input",
                C(0, &["None", "A", "B", "C", "D", "E", "F", "G", "H"]),
            ),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "tile_safe_transform",
        title: "Tile-Safe Transform",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("tiles", "Tiles", N(1.0, 1.0, 16.0)),
            ("x", "Offset U", N(0.0, -1.0, 1.0)),
            ("y", "Offset V", N(0.0, -1.0, 1.0)),
            ("angle", "Rotation", C(0, &["0", "90", "180", "270"])),
            ("mirror", "Mirror", C(0, &["None", "X", "Y", "Both"])),
        ],
    },
    NodeSpec {
        kind: "mapped_rotation",
        title: "Mapped Rotation",
        category: "Transforms",
        inputs: &["in", "rotation", "pivot"],
        fields: &[
            ("turns", "Rotation turns", N(1.0, -4.0, 4.0)),
            ("angle", "Rotation offset", N(0.0, -180.0, 180.0)),
            ("x", "Pivot U", N(0.5, 0.0, 1.0)),
            ("y", "Pivot V", N(0.5, 0.0, 1.0)),
            ("boundary", "Boundary", C(0, &["Repeat", "Background"])),
            ("filter", "Filter", C(0, &["Bilinear", "Nearest"])),
            ("background", "Background", Field::Color([0.0; 4])),
        ],
    },
    NodeSpec {
        kind: "clone_image",
        title: "Clone Image",
        category: "Transforms",
        inputs: &["in", "mask"],
        fields: &[
            ("x", "Offset U", N(0.2, -1.0, 1.0)),
            ("y", "Offset V", N(0.2, -1.0, 1.0)),
            ("opacity", "Opacity", N(1.0, 0.0, 1.0)),
            ("blur", "Mask blur (texels)", N(0.0, 0.0, 12.0)),
        ],
    },
    NodeSpec {
        kind: "sine",
        title: "Sine",
        category: "Generators",
        inputs: &[],
        fields: &[
            ("frequency", "Frequency", N(4.0, 0.01, 128.0)),
            ("orientation", "Orientation", N(0.0, -180.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "normalize",
        title: "Normalize",
        category: "Material",
        inputs: &["in"],
        fields: &[("strength", "Strength", N(1.0, 0.0, 16.0))],
    },
    NodeSpec {
        kind: "height_visibility",
        title: "Height Visibility",
        category: "Material",
        inputs: &["in"],
        fields: &[
            ("distance", "Trace distance (pixels)", N(48.0, 0.0, 128.0)),
            ("steps", "Steps per direction", N(24.0, 1.0, 64.0)),
            ("directions", "Directions", N(16.0, 4.0, 32.0)),
            ("spread", "Cone half-angle", N(90.0, 5.0, 90.0)),
            ("height_scale", "Height scale", N(0.2, 0.0, 1.0)),
            ("bias", "Height bias", N(0.002, 0.0, 0.1)),
            ("wrap", "Tile the height map", Boolean(false)),
            ("format", "Bent normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "height_shadows",
        title: "Height Shadows",
        category: "Material",
        inputs: &["in"],
        fields: &[
            ("azimuth", "Light azimuth", N(35.0, -180.0, 180.0)),
            ("elevation", "Light elevation", N(30.0, 1.0, 89.0)),
            ("softness", "Light angular radius", N(0.0, 0.0, 35.0)),
            ("height_scale", "Height scale", N(0.2, 0.0, 1.0)),
            ("distance", "Trace distance (pixels)", N(64.0, 0.0, 256.0)),
            ("steps", "Steps per ray", N(64.0, 1.0, 96.0)),
            ("bias", "Height bias", N(0.002, 0.0, 0.1)),
            ("wrap", "Tile the height map", Boolean(false)),
        ],
    },
    NodeSpec {
        kind: "ao_cancellation",
        title: "AO Cancellation",
        category: "Material",
        inputs: &["base_color", "ao"],
        fields: &[
            ("strength", "Cancellation", N(1.0, 0.0, 1.0)),
            ("max_gain", "Maximum gain", N(4.0, 1.0, 16.0)),
            ("saturation", "Saturation compensation", N(0.0, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "ambient_occlusion",
        title: "Ambient Occlusion",
        category: "Material",
        inputs: &["in"],
        fields: &[
            ("radius", "Radius (texels)", N(24.0, 1.0, 96.0)),
            ("height_scale", "Height scale", N(0.12, 0.0, 1.0)),
            ("strength", "Strength", N(1.0, 0.0, 4.0)),
            ("bias", "Bias", N(0.005, 0.0, 0.25)),
        ],
    },
    NodeSpec {
        kind: "perturb",
        title: "Perturb",
        category: "Transforms",
        inputs: &["in", "u", "v"],
        fields: &[
            ("strength_u", "U strength", N(0.15, -2.0, 2.0)),
            ("strength_v", "V strength", N(0.15, -2.0, 2.0)),
        ],
    },
    NodeSpec {
        kind: "layers",
        title: "Layers",
        category: "Compositing",
        inputs: &[],
        fields: &[
            ("blend", "Blend", C(0, BLENDS)),
            ("seed", "Dissolve seed", N(0.0, 0.0, 65535.0)),
        ],
    },
    NodeSpec {
        kind: "noise",
        title: "Noise",
        category: "Generators",
        inputs: &[],
        fields: &[
            (
                "noise",
                "Type",
                C(
                    2,
                    &[
                        "Value",
                        "Perlin",
                        "Simplex",
                        "Worley F1",
                        "Worley F2",
                        "Worley Edge",
                        "White",
                    ],
                ),
            ),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("scale", "Scale", N(7.0, 0.25, 256.0)),
            ("octaves", "Octaves", N(4.0, 1.0, 8.0)),
        ],
    },
    NodeSpec {
        kind: "blur",
        title: "Blur",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("blur", "Type", C(1, &["Box", "Gaussian", "Directional"])),
            ("radius", "Radius (pixels)", N(6.0, 0.0, 32.0)),
            ("angle", "Direction", N(0.0, 0.0, 360.0)),
        ],
    },
    NodeSpec {
        kind: "threshold",
        title: "Threshold",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("level", "Level", N(0.5, 0.0, 1.0)),
            ("smoothness", "Smoothness", N(0.035, 0.0, 0.5)),
        ],
    },
    NodeSpec {
        kind: "invert",
        title: "Invert",
        category: "Filters",
        inputs: &["in"],
        fields: &[("amount", "Amount", N(1.0, 0.0, 1.0))],
    },
    NodeSpec {
        kind: "grayscale",
        title: "Grayscale",
        category: "Filters",
        inputs: &["in"],
        fields: &[(
            "mode",
            "Mode",
            C(0, &["Luma", "Desaturation", "Average", "Max", "Min"]),
        )],
    },
    NodeSpec {
        kind: "fxaa",
        title: "FXAA",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("amount", "Amount", N(1.0, 0.0, 1.0)),
            ("threshold", "Contrast threshold", N(0.08, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "edge_detect",
        title: "Edge Detect",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("radius", "Radius (texels)", N(1.0, 1.0, 16.0)),
            ("strength", "Strength", N(1.0, 0.0, 8.0)),
        ],
    },
    NodeSpec {
        kind: "sharpen",
        title: "Sharpen",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("radius", "Radius (texels)", N(1.0, 1.0, 16.0)),
            ("amount", "Amount", N(1.0, 0.0, 4.0)),
        ],
    },
    NodeSpec {
        kind: "clamp",
        title: "Clamp",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("minimum", "Minimum", N(0.0, 0.0, 1.0)),
            ("maximum", "Maximum", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "pow",
        title: "Power",
        category: "Filters",
        inputs: &["in"],
        fields: &[("exponent", "Exponent", N(1.0, 0.05, 16.0))],
    },
    NodeSpec {
        kind: "quantize",
        title: "Quantize",
        category: "Filters",
        inputs: &["in"],
        fields: &[("levels", "Levels", N(4.0, 2.0, 256.0))],
    },
    NodeSpec {
        kind: "color_space",
        title: "Color Space",
        category: "Filters",
        inputs: &["in"],
        fields: &[(
            "direction",
            "Direction",
            C(0, &["sRGB to linear", "Linear to sRGB"]),
        )],
    },
    NodeSpec {
        kind: "alpha_association",
        title: "Alpha Association",
        category: "Filters",
        inputs: &["in"],
        fields: &[(
            "direction",
            "Direction",
            C(
                0,
                &["Straight to premultiplied", "Premultiplied to straight"],
            ),
        )],
    },
    NodeSpec {
        kind: "rgba_split",
        title: "RGBA Split",
        category: "Compositing",
        inputs: &["in"],
        fields: &[],
    },
    NodeSpec {
        kind: "alpha_split",
        title: "Alpha Split",
        category: "Compositing",
        inputs: &["in"],
        fields: &[],
    },
    NodeSpec {
        kind: "rgba_merge",
        title: "RGBA Merge",
        category: "Compositing",
        inputs: &["r", "g", "b", "a"],
        fields: &[],
    },
    NodeSpec {
        kind: "channel_mixer",
        title: "Channel Mixer",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("red", "Red weights", Vector3([1.0, 0.0, 0.0])),
            ("green", "Green weights", Vector3([0.0, 1.0, 0.0])),
            ("blue", "Blue weights", Vector3([0.0, 0.0, 1.0])),
        ],
    },
    NodeSpec {
        kind: "multi_switch",
        title: "Multi Switch",
        category: "Compositing",
        inputs: &["a", "b", "c", "d"],
        fields: &[("source", "Source", C(0, &["A", "B", "C", "D"]))],
    },
    NodeSpec {
        kind: "normal_combine",
        title: "Normal Combine",
        category: "Material",
        inputs: &["base", "detail", "mask"],
        fields: &[
            ("mode", "Mode", C(0, &["Reoriented", "Blend"])),
            ("strength", "Strength", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "flood_fill",
        title: "Flood Fill",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("threshold", "Threshold", N(0.5, 0.0, 1.0)),
            (
                "connectivity",
                "Connectivity",
                C(0, &["Edges", "Edges and corners"]),
            ),
        ],
    },
    NodeSpec {
        kind: "region_color",
        title: "Region Color",
        category: "Filters",
        inputs: &["labels", "reference"],
        fields: &[
            ("mode", "Mode", C(0, &["Grayscale", "Color"])),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("bias", "Bias", N(0.5, 0.0, 1.0)),
            ("variation", "Variation", N(0.5, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "region_coordinates",
        title: "Region Coordinates",
        category: "Filters",
        inputs: &["labels"],
        fields: &[
            (
                "mode",
                "Mode",
                C(
                    0,
                    &[
                        "Local UV", "Width", "Height", "Max size", "Center", "Gradient",
                    ],
                ),
            ),
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("angle", "Gradient angle", N(0.0, -180.0, 180.0)),
            ("variation", "Angle variation", N(0.0, 0.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "region_index",
        title: "Region Index",
        category: "Filters",
        inputs: &["labels"],
        fields: &[("mode", "Encoding", C(0, &["Normalized", "Packed RG"]))],
    },
    NodeSpec {
        kind: "region_mapper",
        title: "Region Mapper",
        category: "Transforms",
        inputs: &["labels", "pattern"],
        fields: &[
            ("seed", "Seed", N(0.0, 0.0, 65535.0)),
            ("scale", "Pattern scale", N(1.0, 0.02, 4.0)),
            ("angle", "Angle", N(0.0, -180.0, 180.0)),
            ("variation", "Angle variation", N(0.0, 0.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "mosaic_warp",
        title: "Mosaic Warp",
        category: "Filters",
        inputs: &["in", "driver"],
        fields: &[
            ("radius", "Reach (pixels)", N(24.0, 0.0, 64.0)),
            ("steps", "Steps", N(8.0, 0.0, 16.0)),
            ("strength", "Strength", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "shadow_mask",
        title: "Shadow Mask",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("distance", "Distance (pixels)", N(24.0, 0.0, 128.0)),
            ("angle", "Direction", N(-45.0, -180.0, 180.0)),
            ("softness", "Softness (pixels)", N(8.0, 0.0, 64.0)),
            ("threshold", "Mask threshold", N(0.5, 0.01, 1.0)),
        ],
    },
    NodeSpec {
        kind: "shape_effect",
        title: "Shape Effect",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("mode", "Mode", C(0, &["Stroke", "Glow", "Drop Shadow"])),
            ("source", "Shape from", C(0, &["Luminance", "Alpha"])),
            ("threshold", "Threshold", N(0.5, 0.0, 1.0)),
            ("radius", "Radius", N(10.0, 0.25, 64.0)),
            ("inner", "Inner effect", Boolean(false)),
            ("spread", "Spread", N(0.12, 0.0, 1.0)),
            ("offset_x", "Shadow X", N(8.0, -128.0, 128.0)),
            ("offset_y", "Shadow Y", N(-8.0, -128.0, 128.0)),
            ("opacity", "Opacity", N(0.8, 0.0, 1.0)),
            ("effect_color", "Effect color", Color3([0.0, 0.0, 0.0])),
            ("fill_color", "Mask fill", Color3([1.0; 3])),
        ],
    },
    NodeSpec {
        kind: "radial_blur",
        title: "Radial Blur",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("mode", "Mode", C(0, &["Spin", "Zoom"])),
            ("center_x", "Center X", N(0.5, 0.0, 1.0)),
            ("center_y", "Center Y", N(0.5, 0.0, 1.0)),
            ("angle", "Spin angle", N(30.0, 0.0, 180.0)),
            ("zoom", "Zoom strength", N(0.4, 0.0, 1.0)),
            ("samples", "Samples", N(24.0, 1.0, 96.0)),
        ],
    },
    NodeSpec {
        kind: "anisotropic_blur",
        title: "Anisotropic Blur",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("radius", "Radius", N(14.0, 0.0, 64.0)),
            ("angle", "Angle", N(0.0, -180.0, 180.0)),
            ("anisotropy", "Anisotropy", N(0.8, 0.0, 1.0)),
            ("quality", "Quality", C(1, &["Fast", "Fine"])),
        ],
    },
    NodeSpec {
        kind: "multi_directional_warp",
        title: "Multi Directional Warp",
        category: "Transforms",
        inputs: &["in", "intensity_map"],
        fields: &[
            ("strength", "Displacement", N(0.06, 0.0, 0.5)),
            ("angle", "Base angle", N(0.0, -180.0, 180.0)),
            ("axes", "Axes", C(1, &["One", "Two", "Four"])),
            ("mode", "Mode", C(0, &["Average", "Min", "Max"])),
        ],
    },
    NodeSpec {
        kind: "height_blend",
        title: "Height Blend",
        category: "Material",
        inputs: &["bottom", "top", "mask"],
        fields: &[
            ("offset", "Top height offset", N(0.0, -1.0, 1.0)),
            ("softness", "Transition width", N(0.1, 0.0, 1.0)),
            ("opacity", "Top opacity", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "gradient_map",
        title: "Gradient Map",
        category: "Filters",
        inputs: &["in", "ramp"],
        fields: &[
            ("low", "Dark color", Color3([0.04, 0.06, 0.14])),
            ("middle", "Mid color", Color3([0.28, 0.38, 0.68])),
            ("high", "Bright color", Color3([1.0, 0.86, 0.62])),
            ("midpoint", "Midpoint", N(0.5, 0.01, 0.99)),
            ("space", "Interpolation", C(0, &["Linear RGB", "OKLab"])),
        ],
    },
    NodeSpec {
        kind: "lighting_cancel",
        title: "Lighting Cancellation",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            (
                "band",
                "Remove",
                C(0, &["Low frequencies", "High frequencies"]),
            ),
            ("radius", "Radius (pixels)", N(16.0, 0.0, 64.0)),
            ("strength", "Strength", N(1.0, 0.0, 1.0)),
            ("target", "Target luminance", N(0.5, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "height_frequencies",
        title: "Height Frequencies",
        category: "Filters",
        inputs: &["in"],
        fields: &[("radius", "Separation radius (pixels)", N(16.0, 0.0, 64.0))],
    },
    NodeSpec {
        kind: "highpass",
        title: "Highpass",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            (
                "mode",
                "Mode",
                C(0, &["RGB detail", "Luminance detail", "Cancel lighting"]),
            ),
            ("radius", "Radius", N(12.0, 0.0, 64.0)),
            ("strength", "Strength", N(1.0, 0.0, 4.0)),
        ],
    },
    NodeSpec {
        kind: "curvature",
        title: "Curvature",
        category: "Material",
        inputs: &["normal"],
        fields: &[
            ("kernel", "Kernel", C(0, &["Central", "Sobel"])),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
            ("radius", "Radius", N(1.0, 1.0, 16.0)),
            ("strength", "Strength", N(2.0, 0.0, 10.0)),
        ],
    },
    NodeSpec {
        kind: "emboss",
        title: "Emboss",
        category: "Filters",
        inputs: &["in", "height"],
        fields: &[
            ("radius", "Radius", N(1.0, 1.0, 16.0)),
            ("depth", "Relief depth", N(3.0, 0.0, 16.0)),
            ("angle", "Light azimuth", N(45.0, -180.0, 180.0)),
            ("elevation", "Light elevation", N(45.0, 5.0, 85.0)),
            ("gloss", "Gloss", N(0.0, 0.0, 1.0)),
            ("highlight", "Highlight tint", Color3([1.0, 1.0, 1.0])),
            ("shadow", "Shadow tint", Color3([0.1, 0.1, 0.1])),
        ],
    },
    NodeSpec {
        kind: "slope_blur",
        title: "Slope Blur",
        category: "Filters",
        inputs: &["in", "slope"],
        fields: &[
            ("mode", "Mode", C(0, &["Average", "Min", "Max"])),
            ("distance", "Distance", N(12.0, 0.0, 64.0)),
            ("samples", "Samples", N(12.0, 1.0, 32.0)),
        ],
    },
    NodeSpec {
        kind: "nonuniform_blur",
        title: "Non-Uniform Blur",
        category: "Filters",
        inputs: &["in", "blur_map"],
        fields: &[
            ("radius", "Max radius", N(14.0, 0.0, 64.0)),
            ("angle", "Angle", N(0.0, -180.0, 180.0)),
            ("anisotropy", "Anisotropy", N(0.0, 0.0, 1.0)),
            ("bias", "Sample bias", N(0.0, -1.0, 1.0)),
            ("samples", "Samples per blade", N(4.0, 1.0, 16.0)),
            ("blades", "Blades", N(7.0, 3.0, 9.0)),
        ],
    },
    NodeSpec {
        kind: "directional_warp",
        title: "Directional Warp",
        category: "Transforms",
        inputs: &["in", "intensity_map", "angle_map"],
        fields: &[
            ("strength", "Displacement", N(0.1, -0.5, 0.5)),
            ("angle", "Base angle", N(0.0, -180.0, 180.0)),
            ("angle_span", "Angle map span", N(360.0, 0.0, 360.0)),
            ("trail", "Trail length", N(0.0, 0.0, 1.0)),
            ("trail_mode", "Trail mode", C(0, &["Average", "Min", "Max"])),
            ("fade", "Trail fade", N(0.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "auto_levels",
        title: "Auto Levels",
        category: "Filters",
        inputs: &["in"],
        fields: &[],
    },
    NodeSpec {
        kind: "min_max",
        title: "Min Max",
        category: "Filters",
        inputs: &["in"],
        fields: &[],
    },
    NodeSpec {
        kind: "mask_distance",
        title: "Mask Distance",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("threshold", "Threshold", N(0.5, 0.0, 1.0)),
            ("radius", "Radius", N(24.0, 1.0, 128.0)),
        ],
    },
    NodeSpec {
        kind: "bevel",
        title: "Bevel",
        category: "Material",
        inputs: &["in", "curve"],
        fields: &[
            ("threshold", "Threshold", N(0.5, 0.0, 1.0)),
            ("width", "Width", N(12.0, -64.0, 64.0)),
            ("profile", "Profile", C(1, &["Linear", "Smooth"])),
            ("strength", "Normal strength", N(3.0, 0.0, 16.0)),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "levels",
        title: "Levels",
        category: "Filters",
        inputs: &["in", "black_map", "white_map"],
        fields: &[
            ("input_black", "Input black", N(0.0, 0.0, 1.0)),
            ("input_white", "Input white", N(1.0, 0.0, 1.0)),
            ("gamma", "Gamma", N(1.0, 0.1, 10.0)),
            ("output_black", "Output black", N(0.0, 0.0, 1.0)),
            ("output_white", "Output white", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "hsl",
        title: "Hue / Saturation / Lightness",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("hue", "Hue rotation", N(0.0, -180.0, 180.0)),
            ("saturation", "Saturation", N(1.0, 0.0, 2.0)),
            ("lightness", "Lightness offset", N(0.0, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "histogram_range",
        title: "Histogram Range",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("position", "Position", N(0.5, 0.0, 1.0)),
            ("range", "Range", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "histogram_scan",
        title: "Histogram Scan",
        category: "Filters",
        inputs: &["in", "position_map", "contrast_map"],
        fields: &[
            ("position", "Position", N(0.5, 0.0, 1.0)),
            ("contrast", "Contrast", N(0.5, 0.0, 1.0)),
            ("invert", "Invert", Boolean(false)),
        ],
    },
    NodeSpec {
        kind: "histogram_select",
        title: "Histogram Select",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("position", "Position", N(0.5, 0.0, 1.0)),
            ("range", "Range", N(0.5, 0.0, 1.0)),
            ("contrast", "Contrast", N(0.5, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "histogram_shift",
        title: "Histogram Shift",
        category: "Filters",
        inputs: &["in"],
        fields: &[("position", "Position", N(0.0, 0.0, 1.0))],
    },
    NodeSpec {
        kind: "chrominance",
        title: "Chrominance Extract",
        category: "Filters",
        inputs: &["in"],
        fields: &[],
    },
    NodeSpec {
        kind: "hdr_viewer",
        title: "HDR Range Viewer",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("low", "Minimum highlight", N(-1.0, -2.0, 0.0)),
            ("high", "Maximum highlight", N(2.0, 1.0, 3.0)),
        ],
    },
    NodeSpec {
        kind: "diffusion",
        title: "Diffusion",
        category: "Filters",
        inputs: &["in", "mask", "intensity"],
        fields: &[
            (
                "mode",
                "Data",
                C(0, &["Color", "Grayscale", "UV", "Periodic UV", "Normal"]),
            ),
            ("iterations", "Iterations", N(24.0, 0.0, 64.0)),
            ("distance", "Maximum distance", N(0.5, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "reaction_diffusion",
        title: "Reaction Diffusion",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("iterations", "Iterations", N(90.0, 0.0, 128.0)),
            ("radius", "Spread radius", N(1.25, 1.0, 4.0)),
            ("contrast", "Seed contrast", N(1.0, 0.25, 8.0)),
            ("feed", "Feed rate", N(0.036, 0.01, 0.09)),
            ("kill", "Removal rate", N(0.06, 0.025, 0.08)),
        ],
    },
    NodeSpec {
        kind: "cross_section",
        title: "Cross Section",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("axis", "Slice axis", C(0, &["Horizontal", "Vertical"])),
            ("position", "Slice position", N(0.5, 0.0, 1.0)),
            ("scale", "Height scale", N(1.0, 0.0, 8.0)),
            ("offset", "Height offset", N(0.0, -2.0, 2.0)),
            (
                "style",
                "Style",
                C(0, &["Solid", "Line", "Gradient", "Mirrored gradient"]),
            ),
            ("thickness", "Line width (texels)", N(2.0, 1.0, 12.0)),
            (
                "segments",
                "Polygon segments (0 = smooth)",
                N(0.0, 0.0, 64.0),
            ),
        ],
    },
    NodeSpec {
        kind: "extend_shape",
        title: "Extend Shape",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("mode", "Direction", C(0, &["Both directions", "Forward"])),
            ("angle", "Extension angle", N(0.0, -180.0, 180.0)),
            ("position", "Offset from center", N(0.0, -0.71, 0.71)),
            ("distance", "Extension length", N(0.3, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "color_mask",
        title: "Color to Mask",
        category: "Filters",
        inputs: &["in", "reference"],
        fields: &[
            ("color", "Reference color", Color3([1.0, 0.0, 0.0])),
            (
                "distance",
                "Distance",
                C(0, &["Linear RGB", "Luminance", "OKLab", "Normal angle"]),
            ),
            ("threshold", "Threshold", N(0.12, 0.0, 1.0)),
            ("fade", "Fade", N(0.05, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "replace_color_range",
        title: "Replace Color Range",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("source", "Source color", Color3([1.0, 0.0, 0.0])),
            ("target", "Target color", Color3([0.0, 1.0, 0.0])),
            ("tolerance", "Tolerance", N(0.10, 0.0, 1.0)),
            ("fade", "Fade", N(0.08, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "blackbody",
        title: "Blackbody",
        category: "Generators",
        inputs: &[],
        fields: &[("kelvin", "Temperature (K)", N(3500.0, 1667.0, 25000.0))],
    },
    NodeSpec {
        kind: "white_balance",
        title: "White Balance",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("source", "Source white (K)", N(6504.0, 1667.0, 25000.0)),
            ("target", "Target white (K)", N(6504.0, 1667.0, 25000.0)),
            ("tint", "Green / magenta tint", N(0.0, -1.0, 1.0)),
            ("space", "Color space", C(0, &["Linear", "sRGB"])),
        ],
    },
    NodeSpec {
        kind: "exposure",
        title: "Exposure",
        category: "Filters",
        inputs: &["in"],
        fields: &[("stops", "Exposure (EV)", N(1.0, -8.0, 8.0))],
    },
    NodeSpec {
        kind: "color_match",
        title: "Color Match",
        category: "Filters",
        inputs: &["in", "source_color", "target_color", "mask"],
        fields: &[
            (
                "source_mode",
                "Source reference",
                C(0, &["Average", "Swatch", "Texture"]),
            ),
            (
                "target_mode",
                "Target reference",
                C(0, &["Swatch", "Texture"]),
            ),
            ("source", "Source swatch", Color3([1.0, 0.0, 0.0])),
            ("target", "Target swatch", Color3([0.12, 0.55, 0.76])),
            ("strength", "Strength", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "replace_color",
        title: "Replace Color",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("source", "Source color", Color3([1.0, 0.0, 0.0])),
            ("target", "Target color", Color3([0.0, 1.0, 0.0])),
        ],
    },
    NodeSpec {
        kind: "contrast_luminosity",
        title: "Contrast / Luminosity",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("contrast", "Contrast", N(1.0, 0.0, 4.0)),
            ("luminosity", "Luminosity", N(0.0, -1.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "switch",
        title: "Switch",
        category: "Compositing",
        inputs: &["a", "b"],
        fields: &[("source", "Source", C(0, &["A", "B"]))],
    },
    NodeSpec {
        kind: "alpha_merge",
        title: "Alpha Merge",
        category: "Compositing",
        inputs: &["in", "alpha"],
        fields: &[],
    },
    NodeSpec {
        kind: "curvature_smooth",
        title: "Curvature Smooth",
        category: "Material",
        inputs: &["normal"],
        fields: &[
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
            ("radius", "Sample spacing (texels)", N(4.0, 1.0, 24.0)),
            ("strength", "Strength", N(3.0, 0.0, 16.0)),
        ],
    },
    NodeSpec {
        kind: "material_channels",
        title: "Material Channels",
        category: "Material",
        inputs: MATERIAL_MAPS,
        fields: &[
            (
                "base_color",
                "Base color",
                Field::Color([0.5, 0.5, 0.5, 1.0]),
            ),
            ("base_metalness", "Metalness", N(0.0, 0.0, 1.0)),
            ("specular_roughness", "Roughness", N(0.5, 0.0, 1.0)),
            ("height", "Height", N(0.5, 0.0, 1.0)),
            ("ao", "Ambient occlusion", N(1.0, 0.0, 1.0)),
            ("geometry_opacity", "Opacity", N(1.0, 0.0, 1.0)),
            ("emission_color", "Emission", Field::Color3([0.0; 3])),
        ],
    },
    NodeSpec {
        kind: "material_blend",
        title: "Material Blend",
        category: "Material",
        inputs: &[
            "mask",
            "a_base_color",
            "a_base_metalness",
            "a_specular_roughness",
            "a_normal",
            "a_height",
            "a_ao",
            "a_geometry_opacity",
            "a_emission_color",
            "b_base_color",
            "b_base_metalness",
            "b_specular_roughness",
            "b_normal",
            "b_height",
            "b_ao",
            "b_geometry_opacity",
            "b_emission_color",
        ],
        fields: &[
            (
                "mode",
                "Mode",
                C(0, &["Mask", "Height", "A only", "B only"]),
            ),
            ("amount", "Amount", N(1.0, 0.0, 1.0)),
            ("bias", "B height offset", N(0.0, -1.0, 1.0)),
            ("width", "Height transition", N(0.12, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "material_transform",
        title: "Material Transform",
        category: "Material",
        inputs: MATERIAL_MAPS,
        fields: &[
            ("x", "Offset X", N(0.0, -0.5, 0.5)),
            ("y", "Offset Y", N(0.0, -0.5, 0.5)),
            ("angle", "Rotation", N(0.0, -180.0, 180.0)),
            ("scale_x", "Scale X", N(1.0, 0.05, 4.0)),
            ("scale_y", "Scale Y", N(1.0, 0.05, 4.0)),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
            ("boundary", "Boundary", C(0, &["Transparent", "Repeat"])),
        ],
    },
    NodeSpec {
        kind: "metal_reflectance",
        title: "Metal Reflectance",
        category: "Material",
        inputs: &[],
        fields: &[(
            "metal",
            "Metal",
            C(
                0,
                &[
                    "Gold", "Silver", "Aluminum", "Iron", "Copper", "Titanium", "Platinum",
                ],
            ),
        )],
    },
    NodeSpec {
        kind: "spec_gloss",
        title: "Specular / Glossiness",
        category: "Material",
        inputs: &["base_color", "metalness", "roughness", "dielectric_f0"],
        fields: &[
            ("base_color", "Base color", Color([0.5, 0.5, 0.5, 1.0])),
            ("metalness", "Metalness", N(0.0, 0.0, 1.0)),
            ("roughness", "Roughness", N(0.5, 0.0, 1.0)),
            ("dielectric_f0", "Dielectric reflectance", N(0.04, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "dielectric_f0",
        title: "Dielectric F0",
        category: "Material",
        inputs: &["ior_map"],
        fields: &[
            (
                "preset",
                "Material",
                C(0, &["Custom", "Water", "Ice", "Glass", "Acrylic"]),
            ),
            ("ior", "Index of refraction", N(1.5, 1.0, 5.0)),
            ("incident", "Incident index", N(1.0, 1.0, 5.0)),
        ],
    },
    NodeSpec {
        kind: "albedo_check",
        title: "PBR Albedo Check",
        category: "Material",
        inputs: &["base_color", "base_metalness"],
        fields: &[
            ("dielectric_min", "Dielectric minimum", N(0.03, 0.0, 1.0)),
            ("dielectric_max", "Dielectric maximum", N(0.8, 0.0, 1.0)),
            ("metal_min", "Metal minimum", N(0.6, 0.0, 1.0)),
            ("tolerance", "Tolerance", N(0.0, 0.0, 0.5)),
            ("strength", "Correction", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "material_selector",
        title: "Material Selector",
        category: "Material",
        inputs: &["id_map"],
        fields: &[
            ("count", "Selected IDs", N(1.0, 1.0, 4.0)),
            ("id_a", "ID 1", Field::Color3([1.0, 0.0, 0.0])),
            ("id_b", "ID 2", Field::Color3([0.0, 1.0, 0.0])),
            ("id_c", "ID 3", Field::Color3([0.0, 0.0, 1.0])),
            ("id_d", "ID 4", Field::Color3([1.0, 1.0, 0.0])),
            ("tolerance", "Tolerance", N(0.01, 0.0, 1.0)),
            ("fade", "Feather distance", N(0.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "deposition_mask",
        title: "Dirt and Dust Mask",
        category: "Material",
        inputs: &["ao", "curvature", "normal", "variation", "mask"],
        fields: &[
            ("profile", "Profile", C(0, &["Crease dirt", "Upward dust"])),
            ("level", "Level", N(1.0, 0.0, 1.0)),
            ("threshold", "Threshold", N(0.0, 0.0, 1.0)),
            ("occlusion", "Occlusion influence", N(0.7, 0.0, 1.0)),
            ("shape", "Curvature or facing influence", N(1.0, 0.0, 1.0)),
            ("breakup", "Breakup", N(0.35, 0.0, 1.0)),
            ("scale", "Noise scale", N(24.0, 2.0, 128.0)),
            ("seed", "Noise seed", N(0.0, 0.0, 65535.0)),
        ],
    },
    NodeSpec {
        kind: "curvature_mask",
        title: "Curvature Mask",
        category: "Material",
        inputs: &["curvature", "variation", "mask"],
        fields: &[
            ("convex", "Convex intensity", N(1.0, 0.0, 1.0)),
            ("convex_threshold", "Convex threshold", N(0.16, 0.0, 1.0)),
            ("convex_softness", "Convex softness", N(0.15, 0.0, 1.0)),
            ("concave", "Concave intensity", N(0.0, 0.0, 1.0)),
            ("concave_threshold", "Concave threshold", N(0.16, 0.0, 1.0)),
            ("concave_softness", "Concave softness", N(0.15, 0.0, 1.0)),
            ("breakup", "Breakup", N(0.0, 0.0, 1.0)),
            ("scale", "Noise scale", N(16.0, 2.0, 128.0)),
            ("seed", "Noise seed", N(0.0, 0.0, 65535.0)),
        ],
    },
    NodeSpec {
        kind: "position_falloff",
        title: "Position Falloff",
        category: "Material",
        inputs: &["position", "variation", "mask"],
        fields: &[
            ("axis", "World axis", C(1, &["X", "Y", "Z"])),
            ("level", "Center level", N(0.5, 0.0, 1.0)),
            ("width", "Transition width", N(0.75, 0.0, 2.0)),
            ("strength", "Variation strength", N(0.18, 0.0, 1.0)),
            ("amount", "Mask amount", N(1.0, 0.0, 1.0)),
            (
                "direction",
                "Direction",
                C(0, &["White below", "White above"]),
            ),
        ],
    },
    NodeSpec {
        kind: "normal_light",
        title: "World Normal Light",
        category: "Material",
        inputs: &["normal"],
        fields: &[
            ("azimuth", "Azimuth", N(35.0, -180.0, 180.0)),
            ("elevation", "Elevation", N(45.0, -90.0, 90.0)),
            ("focus", "Highlight focus", N(2.0, 0.1, 32.0)),
            ("level", "Light level", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "normal_facing",
        title: "Facing Normal",
        category: "Material",
        inputs: &["normal"],
        fields: &[],
    },
    NodeSpec {
        kind: "normal_rotate",
        title: "Normal Vector Rotation",
        category: "Material",
        inputs: &["normal", "rotation_map"],
        fields: &[
            ("angle", "Rotation", N(90.0, -360.0, 360.0)),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "normal_transform",
        title: "Normal Transform",
        category: "Material",
        inputs: &["in"],
        fields: &[
            ("x", "Offset X", N(0.0, -0.5, 0.5)),
            ("y", "Offset Y", N(0.0, -0.5, 0.5)),
            ("angle", "Rotation", N(0.0, -180.0, 180.0)),
            ("scale_x", "Scale X", N(1.0, 0.05, 4.0)),
            ("scale_y", "Scale Y", N(1.0, 0.05, 4.0)),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "normal_world",
        title: "Height to Normal (World Units)",
        category: "Material",
        inputs: &["height"],
        fields: &[
            ("width", "Surface width (cm)", N(25.0, 0.01, 1000.0)),
            ("height", "Surface height (cm)", N(25.0, 0.01, 1000.0)),
            ("depth", "Relief depth (cm)", N(2.5, 0.0, 100.0)),
            ("sampling", "Sampling", C(0, &["Central", "Sobel"])),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "height_normal_blend",
        title: "Height Normal Blend",
        category: "Material",
        inputs: &["normal", "height"],
        fields: &[
            ("strength", "Normal intensity", N(1.0, 0.0, 16.0)),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "normal_to_height",
        title: "Normal to Height",
        category: "Material",
        inputs: &["normal"],
        fields: &[
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
            ("balance", "Relief balance", N(0.5, 0.0, 1.0)),
            ("strength", "Intensity", N(1.0, 0.0, 1.0)),
            (
                "normalize",
                "Height range",
                C(0, &["Preserve relative depth", "Normalize to 0-1"]),
            ),
        ],
    },
    NodeSpec {
        kind: "normal_sobel",
        title: "Normal Sobel",
        category: "Material",
        inputs: &["in"],
        fields: &[
            ("strength", "Intensity", N(2.0, 0.0, 3.0)),
            ("format", "Normal format", C(0, &["OpenGL", "DirectX"])),
        ],
    },
    NodeSpec {
        kind: "normal_adjust",
        title: "Normal Adjust",
        category: "Material",
        inputs: &["in"],
        fields: &[(
            "operation",
            "Operation",
            C(0, &["Normalize", "Invert X", "Invert Y", "Invert X and Y"]),
        )],
    },
    NodeSpec {
        kind: "mirror",
        title: "Mirror",
        category: "Transforms",
        inputs: &["in"],
        fields: &[(
            "source",
            "Keep side",
            C(0, &["Left", "Right", "Bottom", "Top"]),
        )],
    },
    NodeSpec {
        kind: "symmetry",
        title: "Symmetry",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            (
                "geometry",
                "Geometry",
                C(
                    0,
                    &[
                        "Vertical",
                        "Horizontal",
                        "Rising diagonal",
                        "Falling diagonal",
                        "Vertical reversed",
                        "Corner",
                        "Diagonal corner",
                        "Octant",
                    ],
                ),
            ),
            (
                "transfer",
                "Transfer",
                C(
                    0,
                    &[
                        "Copy",
                        "Add",
                        "Subtract",
                        "Multiply",
                        "Add / Subtract",
                        "Max",
                        "Min",
                    ],
                ),
            ),
            ("amount", "Amount", N(1.0, 0.0, 1.0)),
            ("side", "Source side", C(0, &["Default", "Opposite"])),
            (
                "corner_side",
                "Second source side",
                C(0, &["Default", "Opposite"]),
            ),
        ],
    },
    NodeSpec {
        kind: "triplanar",
        title: "Triplanar Projection",
        category: "Transforms",
        inputs: &["position", "normal", "x", "y", "z"],
        fields: &[
            ("axis", "Projection", C(0, &["All", "X", "Y", "Z"])),
            ("tiling", "Tiling", N(3.0, 0.01, 64.0)),
            ("sharpness", "Blend sharpness", N(4.0, 1.0, 32.0)),
            ("angle", "Rotation", N(0.0, -180.0, 180.0)),
            (
                "mirrored",
                "Negative faces",
                C(0, &["Flip U", "Keep orientation"]),
            ),
        ],
    },
    NodeSpec {
        kind: "planar_projection",
        title: "3D Planar Projection",
        category: "Transforms",
        inputs: &["position", "normal", "decal"],
        fields: &[
            (
                "axis",
                "Project onto",
                C(4, &["+X", "-X", "+Y", "-Y", "+Z", "-Z"]),
            ),
            ("origin", "Origin", C(0, &["XYZ", "Sample position map"])),
            ("center", "Center XYZ", Field::Vector3([0.5, 0.5, 0.5])),
            ("u", "Origin U", N(0.5, 0.0, 1.0)),
            ("v", "Origin V", N(0.5, 0.0, 1.0)),
            ("width", "Width", N(0.65, 0.001, 4.0)),
            ("height", "Height", N(0.65, 0.001, 4.0)),
            ("angle", "Rotation", N(0.0, -180.0, 180.0)),
            ("depth", "Half depth", N(0.5, 0.0, 4.0)),
            ("depth_fade", "Depth fade", N(0.1, 0.0, 4.0)),
            ("facing", "Minimum facing", N(0.1, -1.0, 1.0)),
            ("normal_fade", "Normal fade", N(0.15, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "vector_warp",
        title: "Vector Warp",
        category: "Transforms",
        inputs: &["in", "vector"],
        fields: &[
            ("amount", "Displacement", N(0.1, 0.0, 1.0)),
            ("format", "Vector format", C(0, &["OpenGL", "DirectX"])),
            ("boundary", "Boundary", C(0, &["Repeat", "Clamp"])),
        ],
    },
    NodeSpec {
        kind: "skew",
        title: "Skew",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("axis", "Axis", C(0, &["Horizontal", "Vertical"])),
            ("amount", "Amount", N(0.4, -1.0, 1.0)),
            (
                "align",
                "Align",
                C(0, &["Center", "Top left", "Bottom right"]),
            ),
            (
                "boundary",
                "Boundary",
                C(0, &["Transparent", "Repeat", "Clamp"]),
            ),
        ],
    },
    NodeSpec {
        kind: "auto_crop",
        title: "Auto Crop",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            (
                "mode",
                "Mode",
                C(1, &["Center", "Fit (keep ratio)", "Fill (stretch)"]),
            ),
            ("detect", "Detect using", C(0, &["Visible RGB", "Alpha"])),
            ("threshold", "Threshold", N(0.0, 0.0, 1.0)),
            (
                "filter",
                "Sample filter",
                C(0, &["Auto", "Nearest", "Bilinear"]),
            ),
        ],
    },
    NodeSpec {
        kind: "polar_transform",
        title: "Polar Transform",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            (
                "mode",
                "Direction",
                C(0, &["Cartesian to polar", "Polar to Cartesian"]),
            ),
            ("angle", "Seam angle", N(0.0, -180.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "quad_transform",
        title: "Quad Transform",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("bl_x", "Bottom left X", N(0.0, 0.0, 1.0)),
            ("bl_y", "Bottom left Y", N(0.0, 0.0, 1.0)),
            ("br_x", "Bottom right X", N(1.0, 0.0, 1.0)),
            ("br_y", "Bottom right Y", N(0.0, 0.0, 1.0)),
            ("tr_x", "Top right X", N(1.0, 0.0, 1.0)),
            ("tr_y", "Top right Y", N(1.0, 0.0, 1.0)),
            ("tl_x", "Top left X", N(0.0, 0.0, 1.0)),
            ("tl_y", "Top left Y", N(1.0, 0.0, 1.0)),
            ("filter", "Sampling", C(0, &["Bilinear", "Nearest"])),
            ("background", "Background", Color([0.0, 0.0, 0.0, 0.0])),
        ],
    },
    NodeSpec {
        kind: "trapezoid_transform",
        title: "Trapezoid Transform",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("top", "Top width", N(0.55, 0.01, 2.0)),
            ("bottom", "Bottom width", N(1.0, 0.01, 2.0)),
            ("filter", "Sampling", C(0, &["Bilinear", "Nearest"])),
            ("background", "Background", Color([0.0, 0.0, 0.0, 0.0])),
        ],
    },
    NodeSpec {
        kind: "swirl",
        title: "Swirl",
        category: "Transforms",
        inputs: &["in"],
        fields: &[
            ("x", "Center X", N(0.5, 0.0, 1.0)),
            ("y", "Center Y", N(0.5, 0.0, 1.0)),
            ("radius", "Radius", N(0.5, 0.01, 1.5)),
            ("angle", "Angle", N(180.0, -720.0, 720.0)),
        ],
    },
    NodeSpec {
        kind: "solid",
        title: "Solid Color",
        category: "Generators",
        inputs: &[],
        fields: &[("color", "Color", Color([0.12, 0.45, 0.82, 1.0]))],
    },
    NodeSpec {
        kind: "multiply",
        title: "Multiply",
        category: "Compositing",
        inputs: &["base", "top"],
        fields: &[],
    },
    NodeSpec {
        kind: "blend",
        title: "Blend",
        category: "Compositing",
        inputs: &["base", "top"],
        fields: &[
            ("blend", "Mode", C(0, BLENDS)),
            ("opacity", "Opacity", N(1.0, 0.0, 1.0)),
            ("seed", "Dissolve seed", N(0.0, 0.0, 65535.0)),
        ],
    },
    NodeSpec {
        kind: "hald_clut",
        title: "Hald CLUT",
        category: "Filters",
        inputs: &["in"],
        fields: &[
            ("path", "Hald PNG path", Text("")),
            ("color_space", "LUT color space", C(0, &["Linear", "sRGB"])),
            ("amount", "Intensity", N(1.0, 0.0, 1.0)),
            ("alpha_weight", "Use LUT alpha", Boolean(false)),
        ],
    },
    NodeSpec {
        kind: "file",
        title: "File",
        category: "Sources",
        inputs: &[],
        fields: &[
            ("path", "File path", Text("")),
            ("fit", "Sizing", C(0, &["Stretch", "Expand", "Fit"])),
            ("scroll_x", "Crop X", N(0.5, 0.0, 1.0)),
            ("scroll_y", "Crop Y", N(0.5, 0.0, 1.0)),
            ("color_space", "Color space", C(0, &["sRGB", "Linear"])),
        ],
    },
    NodeSpec {
        kind: "glsl",
        title: "GLSL",
        category: "Sources",
        inputs: &["in", "b", "c"],
        fields: &[("source", "Fragment source", Text(DEFAULT_GLSL))],
    },
    NodeSpec {
        kind: "pbr",
        title: "OpenPBR Surface",
        category: "Material",
        inputs: &[
            "base_color",
            "specular_roughness",
            "base_metalness",
            "geometry_opacity",
            "emission_color",
        ],
        fields: &[
            ("base_weight", "Base weight", N(1.0, 0.0, 1.0)),
            ("base_color", "Base color", Color3([0.8; 3])),
            (
                "base_diffuse_roughness",
                "Diffuse roughness",
                N(0.0, 0.0, 1.0),
            ),
            ("base_metalness", "Metalness", N(0.0, 0.0, 1.0)),
            ("specular_weight", "Specular weight", N(1.0, 0.0, 8.0)),
            ("specular_color", "Specular color", Color3([1.0; 3])),
            ("specular_roughness", "Specular roughness", N(0.3, 0.0, 1.0)),
            ("specular_ior", "Specular IOR", N(1.5, 1.0, 4.0)),
            (
                "specular_roughness_anisotropy",
                "Specular anisotropy",
                N(0.0, 0.0, 1.0),
            ),
            (
                "transmission_weight",
                "Transmission weight",
                N(0.0, 0.0, 1.0),
            ),
            ("transmission_color", "Transmission color", Color3([1.0; 3])),
            (
                "transmission_depth",
                "Transmission depth",
                N(0.0, 0.0, 100.0),
            ),
            (
                "transmission_scatter",
                "Transmission scatter",
                Color3([0.0; 3]),
            ),
            (
                "transmission_scatter_anisotropy",
                "Transmission anisotropy",
                N(0.0, -1.0, 1.0),
            ),
            (
                "transmission_dispersion_scale",
                "Dispersion scale",
                N(0.0, 0.0, 1.0),
            ),
            (
                "transmission_dispersion_abbe_number",
                "Abbe number",
                N(20.0, 1.0, 100.0),
            ),
            ("subsurface_weight", "Subsurface weight", N(0.0, 0.0, 1.0)),
            ("subsurface_color", "Subsurface color", Color3([0.8; 3])),
            ("subsurface_radius", "Subsurface radius", N(1.0, 0.0, 100.0)),
            (
                "subsurface_radius_scale",
                "Subsurface radius scale",
                Color3([1.0, 0.5, 0.25]),
            ),
            (
                "subsurface_scatter_anisotropy",
                "Subsurface anisotropy",
                N(0.0, -1.0, 1.0),
            ),
            ("coat_weight", "Coat weight", N(0.0, 0.0, 1.0)),
            ("coat_color", "Coat color", Color3([1.0; 3])),
            ("coat_roughness", "Coat roughness", N(0.0, 0.0, 1.0)),
            (
                "coat_roughness_anisotropy",
                "Coat anisotropy",
                N(0.0, 0.0, 1.0),
            ),
            ("coat_ior", "Coat IOR", N(1.6, 1.0, 4.0)),
            ("coat_darkening", "Coat darkening", N(1.0, 0.0, 1.0)),
            ("fuzz_weight", "Fuzz weight", N(0.0, 0.0, 1.0)),
            ("fuzz_color", "Fuzz color", Color3([1.0; 3])),
            ("fuzz_roughness", "Fuzz roughness", N(0.5, 0.0, 1.0)),
            ("thin_film_weight", "Thin-film weight", N(0.0, 0.0, 1.0)),
            (
                "thin_film_thickness",
                "Thin-film thickness",
                N(0.5, 0.0, 10.0),
            ),
            ("thin_film_ior", "Thin-film IOR", N(1.4, 1.0, 4.0)),
            (
                "emission_luminance",
                "Emission luminance",
                N(0.0, 0.0, 1000.0),
            ),
            ("emission_color", "Emission color", Color3([1.0; 3])),
            ("geometry_opacity", "Geometry opacity", N(1.0, 0.0, 1.0)),
            ("geometry_thin_walled", "Thin-walled", Boolean(false)),
            ("geometry_normal", "Normal", Vector3([0.0; 3])),
            ("geometry_coat_normal", "Coat normal", Vector3([0.0; 3])),
            ("geometry_tangent", "Tangent", Vector3([0.0; 3])),
            ("geometry_coat_tangent", "Coat tangent", Vector3([0.0; 3])),
        ],
    },
    NodeSpec {
        kind: "interpolate",
        title: "Interpolate",
        category: "Compositing",
        inputs: &["a", "b", "mask"],
        fields: &[
            (
                "space",
                "Color space",
                C(0, &["Linear RGB", "sRGB", "Oklab", "HSV"]),
            ),
            ("factor", "Factor", N(0.5, 0.0, 1.0)),
        ],
    },
];

pub fn spec(kind: &str) -> Option<&'static NodeSpec> {
    NODES.iter().chain(LEGACY_NODES).find(|s| s.kind == kind)
}

impl NodeSpec {
    pub fn outputs(&self) -> &'static [&'static str] {
        match self.kind {
            "material_channels" | "material_transform" => MATERIAL_MAPS,
            "crop_maps" => CROP_MAPS,
            "spec_gloss" => &["diffuse", "specular", "glossiness", "spec_gloss"],
            "albedo_check" => &["out", "diagnostic", "invalid"],
            "material_blend" => &[
                "base_color",
                "base_metalness",
                "specular_roughness",
                "normal",
                "height",
                "ao",
                "geometry_opacity",
                "emission_color",
                "mask",
            ],
            "rgba_split" => &["r", "g", "b", "a"],
            "alpha_split" => &["rgb", "alpha"],
            "min_max" => &["min", "max"],
            "bevel" => &["height", "normal"],
            "height_blend" => &["height", "mask"],
            "height_visibility" => &["ao", "bent_normal"],
            "height_frequencies" => &["coarse", "detail"],
            "stamp_scatter" => &["out", "instances", "uv"],
            "curvature_smooth" => &["curvature", "convexity", "concavity"],
            "color_match" => &["out", "mask"],
            _ => &["out"],
        }
    }

    pub fn help(&self) -> &'static str {
        match self.kind {
            "rgba_split" => {
                "Expose all four straight RGBA channels on independent opaque grayscale outputs. The node preview shows red."
            }
            "alpha_split" => {
                "Expose opaque RGB and a separate opaque grayscale alpha output. The node preview shows RGB."
            }
            "rgba_merge" => {
                "Pack four images into straight RGBA using each input's alpha-weighted linear luminance. Missing RGB is black; missing alpha is one."
            }
            "channel_mixer" => {
                "Remap linear RGB with three signed weight vectors. The alpha channel is unchanged."
            }
            "multi_switch" => {
                "Forward one of four inputs without blending. An unconnected selected input is transparent."
            }
            "normal_combine" => {
                "Layer tangent-space OpenGL normal maps with reoriented normal mapping, or blend decoded directions. Unconnected or transparent inputs are treated as neutral."
            }
            "flood_fill" => {
                "Label connected regions of a mask on the GPU. R and G encode a stable anchor coordinate; alpha marks the foreground. Wire the result directly to a Region node."
            }
            "region_color" => {
                "Assign each labeled region a stable color or grayscale value, optionally tinted from a reference texture at the region's anchor."
            }
            "region_coordinates" => {
                "Extract local UVs, bounding dimensions, centers, or a gradient from Flood Fill regions."
            }
            "region_index" => {
                "Assign consecutive zero-based indices to Flood Fill regions in bottom-left row order."
            }
            "region_mapper" => {
                "Project a copy of the pattern into every Flood Fill region's bounding rectangle."
            }
            "mosaic_warp" => {
                "Facet an image by sampling it uphill in a luminance driver. Nearby pixels can converge on the same ridge or peak. With no driver connected it uses the source image."
            }
            "shadow_mask" => {
                "Generate only the opaque grayscale shadow mask from an alpha-weighted luminance silhouette. The shifted shadow can have hard or soft edges and is clipped at the image boundary."
            }
            "shape_effect" => {
                "Render a colored stroke, soft glow, or offset shadow from luminance or alpha, and composite it with the source in straight RGBA."
            }
            "radial_blur" => {
                "Average the source along a circular arc or a radial zoom path around a configurable center."
            }
            "anisotropic_blur" => {
                "Apply a configurable directional blur with a smooth transition from a round kernel to a line."
            }
            "multi_directional_warp" => {
                "Sample the input in opposite directions along one or more axes. The intensity map controls the displacement."
            }
            "height_blend" => {
                "Blend competing height maps and expose the visible top weight as a reusable mask."
            }
            "gradient_map" => {
                "Use linear luminance to sample a horizontal ramp image or interpolate three editable color stops."
            }
            "lighting_cancel" => {
                "Reduce estimated lighting in linear RGB without directly blurring color. Low frequencies replace broad luminance with a target; high frequencies smooth local luminance. Both modes can also remove image detail in the selected band."
            }
            "height_frequencies" => {
                "Separate a normalized height map into a smooth Gaussian base and a fine residual, both as grayscale textures. Detail is centered on midgray; reconstruct height as coarse + 2 × detail − 1. Both outputs retain the input alpha."
            }
            "highpass" => {
                "Subtract a Gaussian low-frequency component in RGB or luminance. Cancel lighting retains chroma by applying only the luminance correction to RGB."
            }
            "curvature" => {
                "Estimate curvature from a tangent-space normal map. Flat areas are midgray; convex areas are lighter and concave areas are darker."
            }
            "emboss" => {
                "Add baked directional lighting and optional gloss to an image using a height map. Uses the color input's luminance as height when no map is connected."
            }
            "slope_blur" => {
                "Sample the source along the downhill slope of a height map. Average smears; Min erodes and Max expands bright regions."
            }
            "nonuniform_blur" => {
                "Blur the source with a radius driven by a map. Uses alpha-weighted sampling with adjustable directional bias and spread."
            }
            "directional_warp" => {
                "Resample along an image-controlled UV displacement. Optional trails follow the displacement field, and texture edges clamp."
            }
            "auto_levels" => {
                "Stretch covered luminance to black and white using the darkest and brightest visible pixels. A flat-range image passes through unchanged."
            }
            "min_max" => {
                "Find the darkest and brightest visible pixels across the entire image. Outputs are constant opaque grayscale textures; an empty image yields zero on both ports."
            }
            "mask_distance" => {
                "Estimate the signed distance to a thresholded mask's edge on the GPU. Midgray is the edge, positive distance is inside, and negative is outside."
            }
            "bevel" => {
                "Convert a thresholded mask into a beveled height map and a matching tangent-space normal map. A connected curve remaps the bevel profile."
            }
            "levels" => {
                "Remap each linear RGB channel through input endpoints, gamma, and output endpoints. Connected input endpoint maps override the corresponding controls. Preserves alpha."
            }
            "hsl" => {
                "Adjust hue, saturation, and lightness in the HSL representation of clamped linear RGB. Preserves alpha."
            }
            "histogram_range" => "Compress linear luminance into a movable grayscale interval.",
            "histogram_scan" => {
                "Grow or shrink a luminance mask with an adjustable transition. Connected maps replace the position and contrast controls per pixel."
            }
            "histogram_select" => "Select a band of luminance with adjustable edge softness.",
            "histogram_shift" => {
                "Wrap linear luminance around the unit interval without changing alpha."
            }
            "replace_color" => {
                "Rotate all pixel hues by the difference between two reference hues, preserving saturation, lightness, and alpha. Gray reference colors do not rotate hues."
            }
            "fractal_noise" => {
                "Generate tileable grayscale octave stacks with sum, cloud and ridge profiles. Offset the tile or drive the disorder phase to animate the octaves."
            }
            "caustics" => {
                "Refract light through a height field and accumulate the projected rays on a plane below it. Outputs linear grayscale with HDR headroom. Rays that miss the image are discarded."
            }
            "plasma" => {
                "Generate dark, curved valleys by folding a domain-warped Gaussian noise field. The result tiles and the disorder phase can animate it."
            }
            "anisotropic_noise" => {
                "Generate a seamless grayscale grid of seeded strips. Unequal row and column counts stretch the strips along one axis."
            }
            "waveform" => {
                "Draw a sampled waveform from value noise, a cosine or a grayscale signal texture. Each sample controls the height of one stamp."
            }
            "blue_noise" => {
                "Generate deterministic pixel-scale noise with suppressed low spatial frequencies. This is a high-pass field, not a ranked dither or sample-order texture."
            }
            "cellular_pattern" => {
                "Generate tileable 2D cells from a seeded Voronoi grid. Use hard or soft walls, or shade each cell with a random grayscale value or the source color sampled at its seed."
            }
            "directional_noise" => {
                "Generate seamless directional grayscale noise by layering oriented streaks on a seeded grid. Profiles are original Patachon variations."
            }
            "gaussian_noise" => {
                "Generate seamless smooth noise by interpolating normally distributed lattice values."
            }
            "cell_scatter" => {
                "Scatter one grayscale shape per cell on a seamless grid. Overlapping shapes combine by maximum height."
            }
            "stripes" => {
                "Generate evenly spaced antialiased stripes with adjustable direction, width, and phase."
            }
            "mesh_blocks" => {
                "Tile alternating horizontal and vertical rectangular blocks for mesh relief. Adjust block proportions or rotate the lattice diagonally without losing seamlessness."
            }
            "hex_cells" => {
                "Tile a staggered honeycomb lattice with spherical domes or sharp hexagonal cells. Outputs grayscale mask or height."
            }
            "arc_pavement" => {
                "Lay out repeating arched courses of cobblestones with joints and individually seeded heights. Outputs grayscale height; the brick footprint is built in."
            }
            "fiber_strands" => {
                "Generate seamless grayscale strands for fur, fabric, or rope height detail. Straight and Wavy are continuous strand profiles; Bristle fans out tapered tufts; Loose produces broken, uneven fibers."
            }
            "weave" => {
                "Generate a seamless height map of alternating over-under threads, with optional diagonal orientation and seeded stitch distortion."
            }
            "triangle_grid" => "Generate a seamless triangular lattice of antialiased lines.",
            "star" => {
                "Generate a centered antialiased star mask with alternating outer and inner tips."
            }
            "volume_noise" => {
                "Layer Perlin, simplex, or ridged noise in XYZ space. Position RGB provides XYZ; an unwired position uses a planar UV slice."
            }
            "volume_cells" => {
                "Evaluate 3D Voronoi and Worley cell distances using XYZ from Position RGB or a planar UV slice. Supports multiple octaves."
            }
            "volume_gradient" => {
                "Project XYZ onto a segment between two points. The RGB channels of Position are XYZ; without it, the node evaluates a planar UV slice."
            }
            "volume_mask" => {
                "Mask a rotated 3D primitive in the space described by Position RGB. Without Position, show a planar UV slice through the volume."
            }
            "stamp_scatter" => {
                "Scatter one or two stamp images on a seamless seeded grid and alpha-composite overlaps. The instances and uv outputs describe the topmost visible stamp at each pixel."
            }
            "scatter_mask" => {
                "Extract a pattern class from Stamp Scatter instances, optionally hiding whole instances at random."
            }
            "tile_pattern" => {
                "Stamp shapes or an image into a seamless grid with deterministic random placement, rotation, omissions, and tile splitting."
            }
            "scratches" => {
                "Scatter seeded scratches in a seamless field with optional directional spread and curvature."
            }
            "gaussian_pattern" => {
                "Repeat a smooth elliptical Gaussian bell, with independent width and height."
            }
            "polygon_slices" => {
                "Generate a regular polygon as a solid mask or gradient. Separate or shrink its triangular slices and tile the result."
            }
            "starburst" => {
                "Draw tapered rays from the center with seeded length and angle variation."
            }
            "shape_mapper" => {
                "Wrap a strip of repeated input texture around a circle or a regular polygon; pixels outside the strip are transparent."
            }
            "crystal_noise" => {
                "Generate angular cellular facets or sharp creases on a seamless lattice."
            }
            "axial_gradient" => {
                "Generate linear, triangular or rounded ramps between two points in UV space. Repeat the ramp and move the peak within each repeat."
            }
            "shape" => {
                "Generate an opaque black-and-white mask from an antialiased signed distance field."
            }
            "transform" => {
                "Translate, rotate, and scale an input about its UV center. Areas outside the input become transparent."
            }
            "crop_maps" => {
                "Resample a rectangular region into the full output. Use A alone for a single image or crop up to eight aligned maps at once. The selected normal map is reoriented and renormalized. Output size is unchanged."
            }
            "tile_safe_transform" => {
                "Repeat, rotate, reflect, and shift an image on the graph's texel grid. Integer repeats, quadrant rotations, and nearest sampling preserve periodic boundaries without interpolation."
            }
            "mapped_rotation" => {
                "Rotate source UVs per pixel using a signed rotation map and optional RG pivot map. UVs repeat seamlessly or use a background outside the image."
            }
            "clone_image" => {
                "Offset a copy of the source and composite it back over the original. The optional destination mask limits the copy; unconnected means fully enabled."
            }
            "sine" => "Generate an opaque sine wave remapped from -1..1 to 0..1.",
            "checker" => "Tile two alternating linear RGBA colors in an antialiased grid.",
            "brick" => "Generate an opaque grayscale brick height map with recessed mortar.",
            "linear_gradient" => "Generate an opaque grayscale ramp along a line.",
            "radial_gradient" => {
                "Generate an opaque grayscale ramp by distance from a center or by angle around it."
            }
            "invert" => "Mix an input with its linear RGB inverse, preserving alpha.",
            "grayscale" => {
                "Convert linear RGB using the selected grayscale algorithm, preserving alpha."
            }
            "color_mask" => {
                "Extract a grayscale selection around a reference swatch or reference texture. Input alpha modulates the mask."
            }
            "normal_sobel" => "Convert height to tangent-space normals with a 3x3 Sobel filter.",
            "replace_color_range" => {
                "Replace colors near a swatch with a feathered OKLab offset, retaining local color variation and alpha."
            }
            "color_match" => {
                "Shift image colors by the OKLab difference between source and target references. An optional mask limits the adjustment; the mask output reports its coverage."
            }
            "blackbody" => {
                "Generate a normalized linear RGB swatch from a Planckian-locus chromaticity approximation. Out-of-gamut negative components are clipped."
            }
            "white_balance" => {
                "Apply Bradford chromatic adaptation between two blackbody white points, with optional green or magenta tint. Preserves alpha; linear mode retains HDR headroom."
            }
            "height_visibility" => {
                "Estimate ambient visibility and a bent normal by integrating the unblocked directions above a height field. AO is white where fully visible. The bent normal points toward the average open direction about the UV plane; it is not a local slope normal."
            }
            "height_shadows" => {
                "Measure height-field occlusion toward a distant light and output an opaque grayscale visibility mask (white is lit). This estimates shadows within the 2D height map, not visibility on a 3D mesh."
            }
            "ao_cancellation" => {
                "Remove estimated ambient-occlusion shading from linear base color using a separate AO map (white means unoccluded). Gain is bounded in deep shadows; transparent or missing AO leaves the base color unchanged."
            }
            "exposure" => {
                "Multiply linear RGB by two raised to the exposure in stops. Keeps alpha and HDR values within the finite half-float graph range."
            }
            "normal_to_height" => {
                "Recover an approximate seamless height field from tangent-space normals. The periodic GPU solver cannot recover constant slope or absolute height, and ignores backward-facing vectors."
            }
            "normal_facing" => {
                "Measure how directly the normalized tangent-space direction faces +Z."
            }
            "material_channels" => {
                "Expose independent metallic/roughness material maps with uniform defaults. Each connected input overrides its corresponding output; the normal fallback is flat OpenGL tangent space."
            }
            "material_blend" => {
                "Blend two sets of metallic/roughness maps under one mask or height comparison, or switch all the maps together. Normals are mixed and renormalized; unconnected slots use Material Channels defaults."
            }
            "material_transform" => {
                "Apply one UV transform to every material map, including adjusting the tangent-space normal for rotation and scale. Unconnected channels use Material Channels defaults."
            }
            "metal_reflectance" => {
                "Return a linear RGB normal-incidence reflectance swatch for a selected metal. Use it for base color at full metalness, or for specular color in a specular/glossiness material."
            }
            "spec_gloss" => {
                "Convert linear metalness/roughness textures to diffuse, specular and glossiness outputs. The packed spec_gloss port stores specular in RGB and glossiness in alpha, not opacity."
            }
            "dielectric_f0" => {
                "Compute normal-incidence reflectance from the ratio of two non-absorbing indices of refraction. Material indices are illustrative and can vary by wavelength."
            }
            "albedo_check" => {
                "Check and optionally correct linear RGB against editable material heuristics. Diagnostic colors: blue too dark, red too bright, green in range. This is not a physical validity guarantee."
            }
            "material_selector" => {
                "Make a union mask for up to four colors in a material ID map. The graph texels are read without interpolation, but upstream resampling cannot be undone."
            }
            "deposition_mask" => {
                "Build a dirt mask from ambient occlusion and signed curvature, or a dust mask from ambient occlusion and +Y-facing world normals. White AO means unoccluded; neutral gray curvature is flat. Supply AO and the profile's geometry map."
            }
            "curvature_mask" => {
                "Select convex edges for wear or concave creases for dirt from a signed grayscale curvature map. Neutral gray is flat. Optionally break up the selection with tileable noise or a custom variation map."
            }
            "position_falloff" => {
                "Make a bottom-to-top mask from a baked XYZ position map, with optional variation and masking. Position alpha marks valid texels."
            }
            "normal_light" => {
                "Make a directional light mask from RGB world normals encoded in [0,1]. This is a dot-product mask, not a renderer; it does not cast shadows."
            }
            "normal_rotate" => {
                "Rotate normal vectors in tangent space without moving their texels."
            }
            "normal_transform" => {
                "Translate, rotate, and rescale a normal texture. Transform the vectors by the inverse transpose so relief slopes remain correct."
            }
            "normal_world" => {
                "Use physical surface dimensions and relief depth to derive the normals of a height field."
            }
            "height_normal_blend" => {
                "Convert the height input to detail normals and reorient them to the input normal map."
            }
            "fxaa" => {
                "Smooth stair-stepped edges using a contrast-sensitive directional filter. Processes linear color and alpha together to avoid fringes from transparent pixels."
            }
            "edge_detect" => {
                "Find edges in alpha-weighted luminance with a Sobel filter, preserving alpha."
            }
            "sharpen" => {
                "Increase local linear RGB contrast using alpha-weighted neighbors, preserving alpha."
            }
            "clamp" => "Limit each RGB channel to the specified range, preserving alpha.",
            "pow" => "Raise each nonnegative RGB channel to a power, preserving alpha.",
            "quantize" => {
                "Round each RGB channel to evenly spaced levels in [0, 1], preserving alpha."
            }
            "color_space" => {
                "Apply the sRGB transfer function or its inverse to RGB, preserving alpha. This does not change texture metadata."
            }
            "alpha_association" => {
                "Convert RGB between straight and premultiplied alpha. Downstream nodes still expect straight alpha unless you convert back."
            }
            "normalize" => {
                "Convert a grayscale height map to an OpenGL tangent-space normal map (+X right, +Y up, +Z out)."
            }
            "ambient_occlusion" => {
                "Estimate occlusion from a height map. Raised surroundings darken valleys; open areas remain white."
            }
            "perturb" => {
                "Sample an image with U and V displaced by separate grayscale inputs. Mid-gray means zero displacement."
            }
            "rectangle" => {
                "Generate a straight-alpha rectangular mask with optional rounded corners."
            }
            "sphere" => "Generate a circular mask with a shaded spherical height field.",
            "layers" => {
                "Composite ordered inputs back to front using one blend mode and independent layer opacities."
            }
            "noise" => {
                "Generate seeded procedural grayscale noise, optionally summed over octaves."
            }
            "blur" => {
                "Filter a texture in straight alpha using a box, Gaussian, or directional kernel."
            }
            "threshold" => "Convert input luminance into a hard or smoothly ramped mask.",
            "contrast_luminosity" => {
                "Scale linear RGB around middle gray, apply a brightness offset, and clamp to [0, 1]. Preserves alpha."
            }
            "switch" => {
                "Output exactly one of two inputs. An unconnected selected input is transparent."
            }
            "alpha_merge" => {
                "Keep straight RGB from the color input and replace its alpha with the mask input's linear luminance times coverage. Without a mask, keep the original alpha."
            }
            "normal_adjust" => {
                "Renormalize an RGB-encoded tangent-space normal or flip its X and/or Y direction. Preserves alpha."
            }
            "mirror" => {
                "Copy one half of the image into the other by reflecting about the UV midpoint."
            }
            "symmetry" => {
                "Fold the image across an axis, diagonal, corner, or octant. Transfer modes combine the reflected sample with the original on the folded side only."
            }
            "triplanar" => {
                "Project repeating textures from XYZ positions. Blend axis projections with RGB world normals encoded in [0,1]; Y and Z fall back to X. Position and normal alpha mark valid baked pixels."
            }
            "planar_projection" => {
                "Project a decal along a signed cardinal axis onto a baked XYZ position map. Encoded world-space normals and depth limit coverage; no mesh, baker, or hidden-surface test is used."
            }
            "vector_warp" => {
                "Sample the source at an offset from the vector map's signed RG channels. Clamp gives a non-tiling vector morph."
            }
            "skew" => "Shear the image about a horizontal or vertical alignment point.",
            "auto_crop" => {
                "Find visible content on the GPU and center, fit, or stretch its bounds into the square graph output."
            }
            "polar_transform" => {
                "Map the central disk to angle (U) and radius (V), or wrap polar coordinates back into a disk."
            }
            "quad_transform" => {
                "Project the image onto four editable convex corners. Degenerate, concave, or crossed corners show the background."
            }
            "trapezoid_transform" => {
                "Project the image onto a centered trapezoid with independent top and bottom width."
            }
            "chrominance" => {
                "Remove Rec. 709 luminance variation. The result has constant midgray luminance; out-of-gamut chroma is compressed without changing its direction."
            }
            "hdr_viewer" => {
                "Show negative source channels in cyan, channels above one in orange, and pixels with both in magenta. In-range pixels are grayscale."
            }
            "diffusion" => {
                "Spread masked values into uncovered pixels with a multiscale GPU diffusion. White mask pixels, or covered input alpha when unconnected, fix the source values; unreached pixels are transparent."
            }
            "reaction_diffusion" => {
                "Simulate a two-component Gray-Scott reaction-diffusion pattern from a grayscale seed image with periodic texture boundaries."
            }
            "cross_section" => {
                "Plot a horizontal or vertical heightmap slice as a line or filled profile."
            }
            "extend_shape" => {
                "Extrude one perpendicular slice of the image over a distance, moving the remainder of the image aside."
            }
            "curvature_smooth" => {
                "Measure normal-map curvature with a wider derivative kernel. Signed curvature has a midgray baseline, with separate convex and concave masks."
            }
            "swirl" => {
                "Twist the input in a circular region. The rotation decreases smoothly to zero at the radius."
            }
            "solid" => "Fill the texture with a constant linear RGBA color.",
            "multiply" => "Multiply RGB by a top texture, using its alpha as coverage.",
            "blend" => {
                "Composite a top image over a base image with a selectable RGB blend operation."
            }
            "interpolate" => {
                "Interpolate two colors in the selected color space. A connected mask overrides the factor."
            }
            "hald_clut" => {
                "Grade RGB using a lossless Hald PNG without resizing the lookup table. Supports square level 2 to 16 Hald images (8 to 4096 pixels per side) and preserves the input image's alpha."
            }
            "file" => {
                "Load PNG, JPEG, BMP, TGA, GIF (first frame), TIFF, or WebP as a linear RGBA texture. Relative paths resolve from the material file."
            }
            "glsl" => {
                "Evaluate a GLSL 330 vec4 material(vec2 uv) function. Samplers input_a, input_b, input_c and vec2 resolution are available."
            }
            "pbr" => {
                "Describe an OpenPBR Surface and output an approximate lit RGBA swatch. The editor preview shades connected maps on a UV-mapped sphere."
            }
            _ => unreachable!("missing node help"),
        }
    }

    pub fn parameter_help(&self, key: &str) -> &'static str {
        match (self.kind, key) {
            ("replace_color_range", "source") => {
                "Reference color for the selection, in linear RGB."
            }
            ("replace_color_range", "target") => "Color that replaces an exact match.",
            ("replace_color_range", "tolerance") => {
                "OKLab distance over which colors are fully replaced."
            }
            ("replace_color_range", "fade") => {
                "Additional distance over which replacement fades out."
            }
            ("color_match", "source_mode") => {
                "Use the coverage-weighted input average, the swatch, or a per-pixel reference texture."
            }
            ("color_match", "target_mode") => "Use the swatch or a per-pixel target texture.",
            ("color_match", "source" | "target") => {
                "Linear RGB reference swatch, also used if its texture is unconnected."
            }
            ("color_match", "strength") => {
                "Amount of the OKLab offset to apply, multiplied by the optional mask."
            }
            ("blackbody", "kelvin") => {
                "Color temperature in kelvin. Lower values are warmer; higher values are cooler."
            }
            ("white_balance", "source" | "target") => {
                "Blackbody white point in kelvin. Equal temperatures leave chromaticity unchanged."
            }
            ("white_balance", "tint") => {
                "Apply green gain in stops; negative values produce a magenta cast."
            }
            ("white_balance", "space") => {
                "Process linear RGB directly or decode, clamp to the display gamut, and re-encode sRGB."
            }
            ("height_visibility", "directions") => {
                "Number of uniformly spaced azimuths integrated around each pixel."
            }
            ("height_visibility", "spread") => {
                "Cone half-angle from straight up in degrees. Ninety covers the whole upper hemisphere."
            }
            ("height_visibility", "format") => {
                "DirectX flips the encoded green (Y) component. Does not affect AO."
            }
            ("height_shadows", "azimuth") => {
                "Direction from the surface toward the light, in degrees. Zero is right; positive turns upward."
            }
            ("height_shadows", "elevation") => "Angle above the surface plane in degrees.",
            ("height_shadows", "softness") => {
                "Angular radius of a soft light in degrees. Zero traces a single hard direction."
            }
            ("height_shadows" | "height_visibility", "height_scale") => {
                "Physical rise of a unit height across a UV tile."
            }
            ("height_shadows" | "height_visibility", "distance") => {
                "Maximum horizontal trace distance. Zero returns unoccluded visibility."
            }
            ("height_shadows" | "height_visibility", "steps") => {
                "Number of samples per trace; increase for long traces or thin blockers."
            }
            ("height_shadows" | "height_visibility", "bias") => {
                "Minimum height rise considered, to limit self-shadowing."
            }
            ("height_shadows" | "height_visibility", "wrap") => {
                "Continue tracing across tile boundaries rather than stopping at the image edge."
            }
            ("ao_cancellation", "strength") => {
                "Interpolate between the original color and the bounded inverse-AO correction."
            }
            ("ao_cancellation", "max_gain") => {
                "Cap the correction multiplier so dark or black AO cannot cause division by zero or extreme highlights."
            }
            ("ao_cancellation", "saturation") => {
                "Adjust chroma around linear luminance in proportion to the amount of AO cancelled. This does not recover clipped or fully black detail."
            }
            ("exposure", "stops") => {
                "One stop doubles linear intensity; minus one halves it. Zero is a passthrough."
            }
            ("blend" | "layers", "seed") => {
                "Controls the deterministic per-pixel pattern in Dissolve mode only."
            }
            ("flood_fill", "threshold") => {
                "Threshold for covered luminance. Zero coverage is always background."
            }
            ("flood_fill", "connectivity") => {
                "Whether diagonally touching pixels count as connected."
            }
            ("region_color" | "region_coordinates" | "region_mapper", "seed") => {
                "Integer seed for deterministic per-region variation."
            }
            ("region_color", "mode") => {
                "Use one randomized grayscale value or independently vary RGB."
            }
            ("region_color", "bias") => {
                "Base color without a reference. With a reference, values above or below 0.5 brighten or darken it."
            }
            ("region_color", "variation") => {
                "Maximum positive or negative offset applied per channel."
            }
            ("region_coordinates", "mode") => {
                "Choose local UV, normalized bounding size, center in red and green, or a grayscale gradient."
            }
            ("normal_to_height", "format") => {
                "DirectX stores the opposite sign in green relative to OpenGL."
            }
            ("normal_to_height", "strength") => {
                "Amplitude about midgray, applied after optional normalization."
            }
            ("normal_to_height", "balance") => {
                "At 0.5 preserve all recovered frequencies; below favors broad relief, above favors fine detail."
            }
            ("normal_to_height", "normalize") => {
                "Preserve relative depth around midgray, or stretch the reconstructed range to fill 0-1."
            }
            ("normal_rotate", "angle") => {
                "Counterclockwise angle; the optional rotation map modulates it by covered luminance."
            }
            (
                "normal_rotate" | "normal_transform" | "normal_world" | "height_normal_blend",
                "format",
            ) => "DirectX stores the opposite sign in green relative to OpenGL.",
            ("normal_transform", "x" | "y") => "Translation in UV units.",
            ("normal_transform", "angle") => {
                "Counterclockwise rotation of both the image and the normals."
            }
            ("normal_transform", "scale_x" | "scale_y") => {
                "Image scale; stretching an axis makes relief slopes shallower along it."
            }
            ("normal_world", "width" | "height") => {
                "Physical extent of the texture along that axis in centimeters."
            }
            ("normal_world", "depth") => "Centimeters between height values zero and one.",
            ("normal_world", "sampling") => {
                "Central uses four neighbors; Sobel adds diagonal taps to smooth the derivative."
            }
            ("height_normal_blend", "strength") => {
                "Scales the slope derived from the height input before reorientation."
            }
            ("hdr_viewer", "low") => {
                "Negative value at which the cyan highlight reaches full intensity."
            }
            ("hdr_viewer", "high") => {
                "HDR value at which the orange highlight reaches full intensity."
            }
            ("diffusion", "mode") => {
                "Work in RGB, luminance, RG coordinates, wrapped RG coordinates, or normalized tangent-space vectors."
            }
            ("diffusion", "iterations") => "Number of passes for propagation and smoothing.",
            ("diffusion", "distance") => {
                "Maximum path length in texture widths, scaled by the optional intensity map at each target."
            }
            ("reaction_diffusion", "iterations") => {
                "Number of simulation steps. Zero shows the initialized state."
            }
            ("reaction_diffusion", "radius") => {
                "Radius of the diffusion stencil, in output texels."
            }
            ("reaction_diffusion", "contrast") => {
                "Contrast applied to luminance around midgray before seeding."
            }
            ("reaction_diffusion", "feed") => "Rate at which the first component is replenished.",
            ("reaction_diffusion", "kill") => "Rate at which the second component is removed.",
            ("cross_section", "axis") => "Horizontal varies source X. Vertical varies source Y.",
            ("cross_section", "position") => "Fixed coordinate perpendicular to the slice.",
            ("cross_section", "scale") => "Multiplier applied to the source height.",
            ("cross_section", "offset") => "Added to the height after scaling.",
            ("cross_section", "style") => {
                "Draw a solid profile, line, vertical gradient, or gradient reflected around the middle."
            }
            ("cross_section", "thickness") => "Line width in output texels.",
            ("cross_section", "segments") => {
                "Interpolate between this many evenly spaced linear segments, or use the full profile at zero."
            }
            ("extend_shape", "position") => {
                "Signed offset of the source slice along the extension axis."
            }
            ("extend_shape", "distance") => "Total added length in UV units.",
            ("extend_shape", "angle") => {
                "Direction of extrusion, counterclockwise from positive X."
            }
            ("extend_shape", "mode") => {
                "Extrude on one side or split the length evenly across both sides."
            }
            ("curvature_smooth", "radius") => {
                "Spacing between taps in the five-by-five derivative kernel."
            }
            ("curvature_smooth", "strength") => "Scales the signed estimate before display.",
            ("curvature_smooth", "format") => {
                "Choose the convention of the source normal map. DirectX flips decoded Y."
            }
            ("stamp_scatter", "size") => "Stamp width in grid cells before size variation.",
            ("stamp_scatter", "jitter") => {
                "At full strength, move each stamp up to half a cell along each axis."
            }
            ("stamp_scatter", "size_variation") => "How much a random stamp can shrink.",
            ("stamp_scatter", "angle") => "Counterclockwise stamp rotation in degrees.",
            ("stamp_scatter", "rotation_variation") => {
                "Maximum random deviation from the base rotation in degrees."
            }
            ("stamp_scatter", "density") => {
                "Chance to place each stamp, multiplied by the optional mask at the cell center."
            }
            ("stamp_scatter", "pattern_mix") => {
                "Chance to use the second pattern when it is connected. An unconnected pattern A uses a disk."
            }
            ("stamp_scatter", "tint_variation") => "Maximum random darkening of each stamp.",
            ("stamp_scatter", "coverage") => {
                "Alpha preserves stamp RGB. Luminance turns brightness times alpha into a white stamp's coverage."
            }
            ("scatter_mask", "pattern") => "Restrict the output to the selected stamp pattern.",
            ("scatter_mask", "density") => "Chance of preserving an entire instance.",
            ("scatter_mask", "mode") => {
                "Soft uses the topmost stamp's original alpha. Binary makes any covered pixel white."
            }
            ("polar_transform", "mode") => {
                "Angle increases counterclockwise; normalized radius 1 touches the edge of the output disk."
            }
            ("polar_transform", "angle") => {
                "Counterclockwise direction for the angle seam, measured from the positive X axis."
            }
            ("quad_transform" | "trapezoid_transform", "filter") => {
                "Bilinear smooths resampling; Nearest preserves discrete labels."
            }
            ("quad_transform" | "trapezoid_transform", "background") => {
                "Fill color outside the projected image."
            }
            ("trapezoid_transform", "top" | "bottom") => {
                "Width of the edge relative to the output canvas."
            }
            ("quad_transform", "bl_x" | "br_x" | "tr_x" | "tl_x") => {
                "Horizontal corner position, increasing to the right."
            }
            ("quad_transform", "bl_y" | "br_y" | "tr_y" | "tl_y") => {
                "Vertical corner position, increasing up."
            }
            ("vector_warp", "amount") => {
                "UV displacement at full channel magnitude. Middle gray is neutral."
            }
            ("vector_warp", "format") => {
                "DirectX interprets green in the opposite direction from OpenGL."
            }
            ("vector_warp" | "skew", "boundary") => {
                "How source coordinates outside the texture are sampled."
            }
            ("skew", "axis") => "Horizontal moves each row; Vertical moves each column.",
            ("skew", "amount") => "Total signed displacement between opposite sides, in UV units.",
            ("skew", "align") => "The reference point stays fixed while the opposite sides shear.",
            ("auto_crop", "mode") => {
                "Center keeps the original size; Fit keeps proportions; Fill stretches each axis independently."
            }
            ("auto_crop", "detect") => {
                "Visible RGB measures the brightest straight channel times alpha. Alpha also includes opaque black."
            }
            ("auto_crop", "threshold") => {
                "Pixels at or below this value are excluded from the bounding box."
            }
            ("auto_crop", "filter") => {
                "Auto uses nearest when centering and bilinear when resizing."
            }
            ("region_index", "mode") => {
                "Normalized divides the index by the region count. Packed RG stores the low byte in red and the high byte in green."
            }
            ("grayscale", "mode") => {
                "Rec. 709 luminance, HSL lightness, arithmetic mean, or the brightest/darkest channel."
            }
            ("color_mask", "color") => {
                "Reference swatch used when the reference input is disconnected."
            }
            ("color_mask", "distance") => {
                "Compare normalized RGB distance, Rec. 709 luminance, OKLab distance, or the angle between encoded normals."
            }
            ("color_mask", "threshold") => "Maximum distance for full selection.",
            ("color_mask", "fade") => "Additional distance over which the selection fades to zero.",
            ("normal_sobel", "strength") => "Scales the Sobel height gradient before normalizing.",
            ("normal_sobel", "format") => "DirectX flips the green channel relative to OpenGL.",
            ("region_coordinates" | "region_mapper", "angle") => "Base direction in degrees.",
            ("region_coordinates" | "region_mapper", "variation") => {
                "Maximum seeded angle deviation per region in degrees."
            }
            ("region_mapper", "scale") => {
                "Pattern size relative to each region, centered in its bounds."
            }
            ("mosaic_warp", "radius") => "Maximum search distance from the original pixel.",
            ("mosaic_warp", "steps") => {
                "Number of uphill search steps, rounded to an integer. Zero disables the warp."
            }
            ("mosaic_warp", "strength") => {
                "Scale the displacement toward the selected location before sampling the source."
            }
            ("shadow_mask", "distance") => {
                "Move the shadow by this many pixels, rounded to whole-pixel offsets."
            }
            ("shadow_mask", "angle") => {
                "Direction of the shadow offset in degrees. Zero points right; positive turns upward."
            }
            ("shadow_mask", "softness") => {
                "Distance beyond the shifted silhouette over which the mask fades to black. Zero gives a hard edge."
            }
            ("shadow_mask", "threshold") => {
                "Minimum covered luminance counted as part of the silhouette."
            }
            ("shape_effect", "mode") => {
                "Choose a hard outline, softly fading glow, or translated glow behind the shape."
            }
            ("shape_effect", "source") => {
                "Use covered luminance as a mask to fill, or retain the input colors and use their alpha as the mask."
            }
            ("shape_effect", "threshold") => "Minimum mask value treated as inside the shape.",
            ("shape_effect", "radius") => "Stroke thickness or glow reach in pixels.",
            ("shape_effect", "inner") => {
                "Place Stroke or Glow on the interior edge. Drop Shadow is always behind the source."
            }
            ("shape_effect", "spread") => {
                "Fraction of Glow or Drop Shadow radius that stays at full opacity."
            }
            ("shape_effect", "offset_x" | "offset_y") => {
                "Drop Shadow offset on this axis in pixels; positive moves right or up."
            }
            ("shape_effect", "opacity") => "Opacity of the stroke, glow, or shadow.",
            ("shape_effect", "effect_color") => "Tint for the effect.",
            ("shape_effect", "fill_color") => {
                "Interior color when the input is interpreted as a luminance mask."
            }
            ("radial_blur", "mode") => {
                "Spin samples around the center. Zoom samples along the line from the center."
            }
            ("radial_blur", "center_x" | "center_y") => "UV coordinate of the blur center.",
            ("radial_blur", "angle") => "Total blur arc in degrees.",
            ("radial_blur", "zoom") => {
                "Fraction of the center-to-pixel distance sampled on either side."
            }
            ("radial_blur", "samples") => {
                "Number of taps, rounded to an integer. One tap leaves the source unchanged."
            }
            ("anisotropic_blur", "radius") => "Maximum sampling distance in pixels.",
            ("anisotropic_blur", "angle") => "Major-axis angle in degrees.",
            ("anisotropic_blur", "anisotropy") => {
                "Zero gives a circular blur; one collapses the kernel to a line."
            }
            ("anisotropic_blur", "quality") => "Fine uses more angular sectors and radial taps.",
            ("multi_directional_warp", "strength") => "Maximum displacement measured in UV units.",
            ("multi_directional_warp", "angle") => "Orientation of the first axis, in degrees.",
            ("multi_directional_warp", "axes") => {
                "Number of equally spaced axes spanning a half-turn."
            }
            ("multi_directional_warp", "mode") => {
                "Average all taps or keep the tap with the lowest or highest covered luminance."
            }
            ("height_blend", "offset") => "Bias the height comparison toward the top input.",
            ("height_blend", "softness") => {
                "Widen the smooth transition between competing heights."
            }
            ("height_blend", "opacity") => "Limit the contribution of the winning top input.",
            ("gradient_map", "low" | "middle" | "high") => {
                "Color at this stop when no ramp image is connected."
            }
            ("gradient_map", "midpoint") => {
                "Source luminance corresponding to the middle color stop."
            }
            ("gradient_map", "space") => {
                "Interpolate editable colors in linear RGB or perceptual OKLab."
            }
            ("volume_noise", "basis") => {
                "Select cubic lattice gradients, tetrahedral simplex gradients, or folded Perlin ridges."
            }
            ("volume_noise" | "volume_cells", "scale") => {
                "Base frequency in cells per position unit."
            }
            ("volume_noise" | "volume_cells", "seed") => "Integer seed for the lattice hash.",
            ("volume_noise" | "volume_cells", "octaves") => {
                "Number of frequency layers, rounded to an integer."
            }
            ("volume_noise" | "volume_cells", "gain") => {
                "Weight multiplier of each consecutive octave."
            }
            ("volume_noise" | "volume_cells", "lacunarity") => {
                "Frequency multiplier of each consecutive octave."
            }
            ("volume_noise" | "volume_cells", "size") => {
                "Signed coordinate multipliers applied independently to X, Y and Z."
            }
            ("volume_noise" | "volume_cells", "offset") => {
                "Shift the sampled XYZ coordinates before applying frequency."
            }
            ("volume_noise" | "volume_cells" | "volume_gradient" | "volume_mask", "slice") => {
                "Z coordinate of the UV slice when Position is not connected."
            }
            ("volume_cells", "style") => {
                "Show the nearest distance F1, second-nearest distance F2, gap F2 - F1, border, random cell ID, product F1 * F2, or ratio F1 / F2."
            }
            ("volume_cells", "metric") => {
                "Measure distance using straight-line, city-block, or maximum-axis distance."
            }
            ("volume_cells", "jitter") => {
                "Maximum displacement of Voronoi seeds within their lattice cells."
            }
            ("volume_cells", "border") => "Distance-gap threshold for the Border style.",
            ("volume_gradient", "start" | "end") => "XYZ endpoint of the black-to-white gradient.",
            ("volume_gradient", "contrast") => "Narrow the transition around its halfway point.",
            ("volume_mask", "shape") => "Sphere, box, or cylinder with its local axis along Z.",
            ("volume_mask", "center") => "XYZ center of the mask primitive.",
            ("volume_mask", "radius_x" | "radius_y" | "radius_z") => {
                "Half extent along this local axis."
            }
            ("volume_mask", "rotation_x" | "rotation_y" | "rotation_z") => {
                "Rotation about this axis in degrees, applied X then Y then Z."
            }
            ("volume_mask", "feather") => {
                "Inward fade as a fraction of the primitive's normalized radius."
            }
            ("tile_pattern", "pattern") => {
                "Stamp rectangles, disks, or the image connected to Pattern."
            }
            ("tile_pattern" | "gaussian_pattern", "columns" | "rows") => {
                "Number of horizontal or vertical repeats, rounded to an integer."
            }
            ("tile_pattern" | "scratches" | "starburst" | "crystal_noise", "seed") => {
                "Integer seed for deterministic variation."
            }
            ("tile_pattern", "size") => "Width and height relative to each tile cell.",
            ("tile_pattern", "jitter") => {
                "Maximum random shift as a fraction of the tile cell size."
            }
            ("tile_pattern", "rotation") => {
                "Maximum random rotation in either direction, in degrees."
            }
            ("tile_pattern", "skip") => "Probability of omitting a tile.",
            ("tile_pattern", "split") => {
                "Probability of bisecting a tile before placing two smaller stamps."
            }
            ("scratches" | "crystal_noise", "scale") => {
                "Number of seamless lattice cells along an axis, rounded to an integer."
            }
            ("scratches", "length") => "Maximum scratch length in lattice-cell units.",
            ("scratches", "width") => "Maximum thickness in lattice-cell units.",
            ("scratches" | "starburst" | "shape_mapper", "angle") => "Base orientation in degrees.",
            ("scratches", "spread") => "Maximum random angle deviation in degrees.",
            ("scratches", "curve") => "Maximum deviation of the scratch curve in cell units.",
            ("scratches", "density") => "Probability of placing a scratch in each cell.",
            ("gaussian_pattern", "sigma_x" | "sigma_y") => {
                "Gaussian standard deviation relative to the corresponding repeat cell dimension."
            }
            ("starburst", "branches") => "Number of rays per starburst, rounded to an integer.",
            ("starburst" | "shape_mapper", "radius") => "Outer radius in UV units.",
            ("starburst", "width") => {
                "Angular half-width as a fraction of the separation between rays."
            }
            ("starburst", "jitter") => "Randomize angular positions within each ray's sector.",
            ("starburst", "variation") => "Randomize ray lengths.",
            ("starburst", "tiling") => "Number of starburst repeats along each axis.",
            ("shape_mapper", "shape") => "Choose a circle or a regular polygon.",
            ("shape_mapper", "segments") => "Number of sides when the path is a polygon.",
            ("shape_mapper", "count") => "Number of input-image repetitions around the path.",
            ("shape_mapper", "width") => "Width of the mapped band measured in UV units.",
            ("crystal_noise", "mode") => {
                "Show distance to the closest angular facet, or emphasize the boundaries between facets."
            }
            ("crystal_noise", "jitter") => "Vary the feature positions inside each lattice cell.",
            ("axial_gradient", "profile") => {
                "Linear ends at white. Reflected has straight slopes to and from the peak; Rounded uses a curved profile."
            }
            ("axial_gradient", "repeats") => "Whole repetitions between the start and end points.",
            ("axial_gradient", "peak") => {
                "White peak position within each repeat of Reflected or Rounded."
            }
            ("mask_distance" | "bevel", "threshold") => {
                "Minimum alpha-weighted luminance classified as inside the mask."
            }
            ("mask_distance", "radius") => {
                "Distances at or beyond this pixel radius saturate at black or white."
            }
            ("bevel", "width") => {
                "Extent in pixels. Positive widths slope inward; negative widths slope outward."
            }
            ("bevel", "profile") => {
                "Use a linear ramp or ease both ends. A connected curve takes precedence, sampled left to right at its vertical midpoint."
            }
            ("bevel", "strength") => {
                "Scale the tilt of the normal map without changing the height map."
            }
            ("bevel", "format") => "DirectX inverts the normal output's green channel.",
            ("highpass", "mode") => {
                "Choose neutral-centered RGB or grayscale detail, or retain color while canceling low-frequency luminance."
            }
            ("lighting_cancel", "band") => {
                "Low frequencies flatten broad illumination; high frequencies suppress fine luminance detail while keeping broad shading."
            }
            ("lighting_cancel", "radius") => {
                "Gaussian support radius in pixels. A radius below half a pixel bypasses correction."
            }
            ("lighting_cancel", "strength") => "Fraction of the estimated lighting to cancel.",
            ("lighting_cancel", "target") => {
                "Replacement luminance for low-frequency shading. Unused in High frequencies mode."
            }
            ("height_frequencies", "radius") => {
                "Gaussian support radius in pixels. Zero preserves the input height on coarse and yields neutral midgray detail."
            }
            ("mesh_blocks", "columns" | "rows") => "Number of alternating block pairs per axis.",
            ("mesh_blocks", "width") => "Extent across a block, relative to its lattice cell.",
            ("mesh_blocks", "length") => "Extent along a block, relative to its lattice cell.",
            ("mesh_blocks", "bevel") => "Width of the inward height ramp at each block edge.",
            ("mesh_blocks", "diagonal") => {
                "Rotate the lattice 45 degrees with seamless tile boundaries."
            }
            ("hex_cells", "profile") => {
                "Round domes or contiguous hexagon footprints with sharp edges."
            }
            ("hex_cells", "columns") => "Number of centers in one horizontal row.",
            ("hex_cells", "row_pairs") => "Number of alternating row pairs in a tile.",
            ("hex_cells", "gap") => "Fraction of spacing left empty around each cell.",
            ("hex_cells", "relief") => "Blend flat cell tops into a dome or a hexagonal slope.",
            ("arc_pavement", "columns") => "Number of complete arches across the tile.",
            ("arc_pavement", "rows") => "Number of curved courses stacked vertically per tile.",
            ("arc_pavement", "bricks") => "Number of individual bricks along each arch.",
            ("arc_pavement", "curvature") => {
                "Peak rise relative to one course height. Zero lays straight courses."
            }
            ("arc_pavement", "gap") => "Width of the dark joints as a fraction of a brick.",
            ("arc_pavement", "variation") => "Strength of the per-brick height variation.",
            ("arc_pavement", "seed") => "Seed for repeatable, seamless brick heights.",
            ("fiber_strands", "profile") => {
                "Choose straight ridges, sinusoidally bent ridges, spreading tapered tufts, or sparse broken fibers."
            }
            ("fiber_strands", "direction") => "Swap the across-strand and along-strand axes.",
            ("fiber_strands", "count") => "Whole number of strands across one tile.",
            ("fiber_strands", "repeats") => "Whole number of repeats along the strand axis.",
            ("fiber_strands", "width") => "Maximum strand width as a fraction of strand spacing.",
            ("fiber_strands", "disorder") => {
                "Amount of seeded spacing, phase and brightness variation."
            }
            ("fiber_strands", "seed") => "Seed for the repeatable strand variation.",
            ("highpass", "radius") => "Gaussian support radius in pixels.",
            ("highpass", "strength") => {
                "Scale the extracted detail before adding it to the output."
            }
            ("curvature", "kernel") => {
                "Central uses four taps; Sobel smooths across each derivative axis."
            }
            ("curvature", "format") => {
                "DirectX flips the green component before evaluating curvature."
            }
            ("curvature" | "emboss", "radius") => {
                "Distance in pixels between the center and its neighboring samples."
            }
            ("curvature", "strength") => "Contrast of the signed curvature around midgray.",
            ("emboss", "depth") => "Scale the height differences that tilt the surface.",
            ("emboss", "angle") => "Light direction in degrees in the texture plane.",
            ("emboss", "elevation") => "Angle of the light above the texture plane, in degrees.",
            ("emboss", "gloss") => "Strength and spread of the specular highlight.",
            ("emboss", "highlight") => "Tint around directly lit slopes and specular highlights.",
            ("emboss", "shadow") => "Multiplier tint in the shadowed slopes.",
            ("slope_blur", "mode") => {
                "Choose an alpha-aware average or retain the sample with the lowest or highest covered luminance."
            }
            ("slope_blur", "distance") => "Maximum distance in pixels along the downhill path.",
            ("slope_blur", "samples") => "Number of gradient-following steps.",
            ("nonuniform_blur", "radius") => {
                "Pixel radius at white in the blur map; black leaves the source unchanged."
            }
            ("nonuniform_blur", "angle") => "Direction of anisotropy and sample bias, in degrees.",
            ("nonuniform_blur", "anisotropy") => "Compress the kernel perpendicular to the angle.",
            ("nonuniform_blur", "bias") => "Offset the sample kernel in the chosen direction.",
            ("nonuniform_blur", "samples") => {
                "Number of radial samples in each blade, rounded to an integer."
            }
            ("nonuniform_blur", "blades") => {
                "Number of angular sampling sectors, rounded to an integer."
            }
            ("directional_warp", "strength") => {
                "Maximum signed displacement in UV units; a wired intensity map scales it."
            }
            ("directional_warp", "angle") => "Base UV direction in degrees.",
            ("directional_warp", "angle_span") => {
                "Additional rotation in degrees at white in a wired angle map."
            }
            ("directional_warp", "trail") => {
                "Additional distance to travel along the local field, relative to the first displacement."
            }
            ("directional_warp", "trail_mode") => {
                "Average trail taps or keep the tap with the lowest or highest covered luminance."
            }
            ("directional_warp", "fade") => {
                "Reduce the contribution of trail samples farther along the path."
            }
            ("levels", "input_black") => "Input channel value mapped to the bottom of the curve.",
            ("levels", "input_white") => "Input channel value mapped to the top of the curve.",
            ("levels", "gamma") => {
                "Values above one lighten the midtones; values below one darken them."
            }
            ("levels", "output_black") => "Output channel value at the bottom of the curve.",
            ("levels", "output_white") => "Output channel value at the top of the curve.",
            ("hsl", "hue") => "Rotate hue in degrees.",
            ("hsl", "saturation") => "Scale saturation; zero removes chroma.",
            ("hsl", "lightness") => "Offset the HSL lightness before converting back to RGB.",
            ("histogram_range", "position") => {
                "Place the compressed interval between black and white."
            }
            ("histogram_range", "range") => {
                "Width of the output interval; one leaves the full range."
            }
            ("histogram_scan", "position") => {
                "Grow the white region; a wired position map overrides this value."
            }
            ("histogram_scan", "contrast") => {
                "Narrow the transition; a wired contrast map overrides this value."
            }
            ("histogram_scan", "invert") => "Invert the resulting grayscale mask.",
            ("histogram_select", "position") => "Center of the selected luminance band.",
            ("histogram_select", "range") => "Full width of the selected luminance band.",
            ("histogram_select", "contrast") => "Sharpen the boundaries of the selected band.",
            ("histogram_shift", "position") => {
                "Cyclic offset; a full rotation leaves the input luminance unchanged."
            }
            ("replace_color", "source") => "Reference hue to rotate from.",
            ("replace_color", "target") => "Reference hue to rotate toward.",
            ("channel_mixer", "red" | "green" | "blue") => {
                "Weights for input red, green and blue, in that order. The output channel is clamped to [0, 1]."
            }
            ("multi_switch", "source") => "Choose one of the four sockets to forward.",
            ("normal_combine", "mode") => {
                "Reoriented rotates detail into the base frame. Blend computes and renormalizes the weighted average."
            }
            ("normal_combine", "strength") => {
                "Detail strength, multiplied by the mask's covered luminance when one is connected."
            }
            ("fractal_noise", "profile") => {
                "Fractal Sum blends value noise. Clouds blends soft gradient noise. Ridged brightens zero crossings. Billowed Clouds folds Gaussian noise, and Turbulent Clouds folds gradient noise."
            }
            ("fractal_noise", "offset_x" | "offset_y") => {
                "Shift the sample position in UV units. Integer offsets repeat the same tile."
            }
            ("fractal_noise", "disorder") => {
                "Amount each octave travels, in lattice cells. Zero disables phase motion."
            }
            ("fractal_noise", "phase") => {
                "Position around the looping disorder path. Zero and one produce the same image."
            }
            ("fractal_noise", "anisotropy") => {
                "Suppress motion perpendicular to the disorder direction. One restricts motion to that axis."
            }
            ("fractal_noise", "angle") => {
                "Direction of the disorder motion in degrees from positive U."
            }
            ("caustics", "height_scale") => {
                "Convert normalized height into the same units as image width."
            }
            ("caustics", "distance") => {
                "Distance from zero height to the projection plane, in image-width units."
            }
            ("caustics", "ior") => {
                "Index of refraction from air into the surface. One causes no refraction."
            }
            ("caustics", "radius") => {
                "Integer radius of each projected spot; higher values soften the caustics."
            }
            ("caustics", "gain") => "Energy emitted per source texel. The output may exceed one.",
            ("caustics", "source") => {
                "Overhead emits parallel downward rays. Point emits rays from the given position."
            }
            ("caustics", "light_x" | "light_y" | "light_z") => {
                "Position of the point light in image-width units above the projection plane."
            }
            ("plasma", "scale") => "Integer number of Gaussian lattice cells per tile axis.",
            ("plasma", "warp") => {
                "Strength of the continuous domain bend, in Gaussian lattice cells."
            }
            ("plasma", "width") => "Width of the dark valleys around the field's zero crossings.",
            ("plasma", "phase") => {
                "Loop the Gaussian field through a circular displacement. Zero and one match."
            }
            ("fractal_noise" | "gaussian_noise" | "cell_scatter" | "plasma", "seed") => {
                "Deterministic lattice seed, rounded to an integer."
            }
            ("anisotropic_noise" | "directional_noise", "seed") => {
                "Integer seed for the repeating grid."
            }
            ("waveform", "source") => {
                "Choose procedural noise, cosine, or luminance sampled along the signal input's middle row."
            }
            ("waveform", "samples") => "Integer number of stamped columns.",
            ("waveform", "frequency") => {
                "Integer number of cycles or noise cells across the image; ignored for Signal map."
            }
            ("waveform", "phase") => {
                "Shift the signal horizontally; one repeats the same waveform."
            }
            ("waveform", "minimum" | "maximum") => {
                "Height range in UV units; swapped automatically if reversed."
            }
            ("waveform", "roughness") => "Mix in an independent random height per column.",
            ("waveform", "alignment") => {
                "Center stamps vertically or start them at the bottom of the image."
            }
            ("waveform", "stamp") => "Silhouette drawn in each column.",
            ("waveform", "fill") => "Fraction of each column occupied by its stamp.",
            ("waveform" | "blue_noise", "seed") => "Integer seed for the deterministic noise.",
            ("blue_noise", "strength") => {
                "Subtract the low-frequency neighborhood average. Zero is ordinary white noise."
            }
            ("cellular_pattern", "style") => {
                "Use binary walls, walls with variable feathering, or one flat value per cell."
            }
            ("cellular_pattern", "scale") => "Integer number of seed cells per axis.",
            ("cellular_pattern", "seed") => "Seed for the cell layout.",
            ("cellular_pattern", "jitter") => "Amount of displacement from regular grid centers.",
            ("cellular_pattern", "wall") => {
                "Distance from the cell bisector to the edge of the dark wall, in cell units."
            }
            ("cellular_pattern", "softness") => {
                "Maximum feather width for Soft walls, adjusted per cell."
            }
            ("cellular_pattern", "color_seed") => {
                "Seed offset for flat random values without moving the cell centers."
            }
            ("cellular_pattern" | "volume_cells", "invert") => {
                "Replace RGB by one minus RGB after computing the pattern, keeping alpha."
            }
            ("anisotropic_noise" | "directional_noise", "offset_x" | "offset_y") => {
                "Shift the sampling position in UV units. An offset of one repeats the same tile."
            }
            ("anisotropic_noise", "columns" | "rows") => {
                "Integer strip grid size along the corresponding axis before rotation."
            }
            ("anisotropic_noise", "orientation") => {
                "Rotate the generated strip tile counterclockwise in 90-degree increments."
            }
            ("anisotropic_noise", "smoothness") => {
                "Fraction of each strip spent fading between neighboring values. Zero yields hard boundaries."
            }
            ("anisotropic_noise", "curve") => {
                "Use a linear fade or a cubic smoothstep with flat endpoints."
            }
            ("directional_noise", "profile") => {
                "Select soft strokes, a sharper ridge, paired fine fibers, or strokes broken by longitudinal modulation."
            }
            ("directional_noise", "scale") => {
                "Number of cells along each tile axis, rounded to an integer."
            }
            ("directional_noise", "angle") => {
                "Long axis of the strokes, counterclockwise from U in degrees."
            }
            ("directional_noise", "spread") => {
                "Maximum independent angle deviation for each stroke, in degrees."
            }
            ("directional_noise", "jitter") => {
                "Displace stroke centers independently within their cells."
            }
            ("directional_noise", "length" | "width") => {
                "Half-extent of the stroke along or across its long axis, in cell units."
            }
            ("fractal_noise" | "gaussian_noise" | "cell_scatter", "scale") => {
                "Number of lattice cells across the tile, rounded to an integer."
            }
            ("fractal_noise", "octaves") => "Number of frequency bands, rounded to an integer.",
            ("fractal_noise", "gain") => {
                "Amplitude multiplier per successive band. Zero keeps only the first band."
            }
            ("fractal_noise", "lacunarity") => {
                "Frequency multiplier per band, rounded to an integer so each band tiles."
            }
            ("gaussian_noise", "deviation") => {
                "Standard deviation of lattice samples before interpolation. Zero produces middle gray."
            }
            ("cell_scatter", "profile") => {
                "Cross-section of each scattered shape. Gaussian fades continuously to black at its radius."
            }
            ("cell_scatter", "radius") => "Radius of each shape in lattice-cell units.",
            ("cell_scatter", "jitter") => {
                "How far a center can drift from the middle of its cell. Zero keeps all centers on the grid."
            }
            ("cell_scatter", "variation") => {
                "Maximum seeded reduction in a shape's peak brightness."
            }
            ("stripes", "frequency") => {
                "Number of repeats over one UV unit, rounded to the nearest integer."
            }
            ("stripes", "angle") => {
                "Direction across the bands, in degrees counterclockwise from positive U."
            }
            ("stripes", "duty") => "Fraction of each repeat that is white.",
            ("stripes", "phase") => "Shift along the repeat as a fraction of a cycle.",
            ("weave", "columns" | "rows") => {
                "Number of thread pairs along this axis, rounded to an integer."
            }
            ("weave", "width") => "Fraction of each thread slot occupied by the thread.",
            ("weave", "relief") => "Amount of rounded cross-section and crossing height variation.",
            ("weave", "diagonal") => {
                "Rotate the lattice 45 degrees while preserving tileability. This increases thread density along each image axis."
            }
            ("weave", "disorder") => {
                "Amount of smooth, seeded distortion of the stitch lattice. Zero gives a regular weave."
            }
            ("weave", "seed") => "Choose a repeatable distortion pattern when Disorder is nonzero.",
            ("triangle_grid", "columns" | "rows") => {
                "Number of cells or row pairs along this axis, rounded to an integer."
            }
            ("triangle_grid", "line_width") => {
                "Half-width of lattice lines as a fraction of one lattice unit."
            }
            ("star", "points") => "Number of outer tips, rounded to an integer.",
            ("star", "radius") => "Distance in UV units from the center to each outer tip.",
            ("star", "inner_ratio") => "Inner radius divided by outer radius.",
            ("star", "angle") => {
                "Direction of the first tip in degrees counterclockwise from positive U."
            }
            ("polygon_slices", "profile") => {
                "Solid is flat white. Raised lightens toward each slice tip; Recessed reverses that gradient."
            }
            ("polygon_slices", "sides") => "Integer number of sides and triangle slices.",
            ("polygon_slices", "radius") => {
                "Maximum radius about the tile center, including separation."
            }
            ("polygon_slices", "angle") => "Counterclockwise rotation in degrees.",
            ("polygon_slices", "tiles") => "Whole tiles repeated along each axis.",
            ("polygon_slices", "explode") => {
                "Move the slices outward while keeping them within the outer radius."
            }
            ("polygon_slices", "slice_size") => "Scale each triangle around its centroid.",
            ("polygon_slices", "curve") => {
                "Controls the steepness of the gradient without changing the silhouette."
            }
            ("polygon_slices", "gradient") => {
                "Mix the selected ramp with solid white; ignored in Solid."
            }
            ("axial_gradient", "start_x" | "start_y") => "UV coordinate of the black endpoint.",
            ("axial_gradient", "end_x" | "end_y") => {
                "UV coordinate of the last endpoint. Equal endpoints produce black."
            }
            ("contrast_luminosity", "contrast") => {
                "Scale around 0.5. One leaves contrast unchanged; zero flattens it."
            }
            ("contrast_luminosity", "luminosity") => "RGB offset to apply after changing contrast.",
            ("switch", "source") => "Choose the input to forward to the output.",
            ("normal_adjust", "operation") => {
                "Decode, adjust, then encode a tangent-space vector. Normalize maps near-zero vectors to +Z; flips leave the other components unchanged."
            }
            ("mirror", "source") => {
                "Choose which half remains unchanged; the opposite half is reflected from it."
            }
            ("material_transform", "format") => {
                "Tangent-space normal Y convention. Does not affect the other material maps."
            }
            ("material_transform", "boundary") => {
                "Fill with transparent black outside or repeat every map on both axes."
            }
            ("dielectric_f0", "preset") => {
                "Use a representative IOR or the custom IOR. A connected IOR map overrides both."
            }
            ("dielectric_f0", "ior") => {
                "Custom transmitted index. A connected map scales grayscale [0,1] to IOR [1,5]."
            }
            ("dielectric_f0", "incident") => {
                "Index of the medium the light originates in. Air is approximately one."
            }
            ("albedo_check", "dielectric_min" | "dielectric_max") => {
                "Accepted linear luminance for nonmetallic texels; the two bounds are sorted."
            }
            ("albedo_check", "metal_min") => {
                "Minimum peak linear RGB reflectance for metallic texels. The upper bound is one."
            }
            ("albedo_check", "tolerance") => "Ignore this distance outside the selected ranges.",
            ("albedo_check", "strength") => {
                "Correction strength. Does not change the diagnostic or invalid outputs."
            }
            ("material_blend", "mode") => {
                "Use the mask (white when unconnected), compare heights, or forward only A or B."
            }
            ("material_blend", "amount") => {
                "Maximum contribution from B in Mask and Height modes. The mask output exposes this common weight before per-map alpha."
            }
            ("material_blend", "bias") => {
                "Add this offset to the B height for the comparison without changing its output value."
            }
            ("material_blend", "width") => {
                "Half-width of the smooth height transition. Zero makes a hard comparison."
            }
            ("material_channels", "base_color" | "emission_color") => {
                "Linear RGB fallback used when the corresponding map is unconnected."
            }
            ("material_channels", _) => {
                "Grayscale fallback used when the corresponding map is unconnected."
            }
            ("material_selector", "count") => {
                "Number of enabled swatches, from the first one onward."
            }
            ("material_selector", "id_a" | "id_b" | "id_c" | "id_d") => {
                "ID color in the position-independent color encoding of the ID map."
            }
            ("material_selector", "tolerance") => {
                "Maximum RGB channel difference that still matches fully."
            }
            ("material_selector", "fade") => {
                "Additional RGB distance over which to fade a near match to zero."
            }
            ("metal_reflectance", "metal") => {
                "Choose an approximate pure-metal reflectance swatch based on the Filament metallic samples."
            }
            ("spec_gloss", "base_color" | "metalness" | "roughness" | "dielectric_f0") => {
                "Uniform fallback when the corresponding input map is disconnected."
            }
            ("position_falloff", "axis") => "Select the position-map component used as height.",
            ("position_falloff", "level") => "Position-map value at the middle of the transition.",
            ("position_falloff", "width") => {
                "Width in position-map units; zero makes a hard cutoff."
            }
            ("position_falloff", "strength") => {
                "Scale a signed displacement from the variation input's midpoint."
            }
            ("position_falloff", "direction") => "Choose which side of the transition is white.",
            ("position_falloff", "amount") => "Maximum strength of the height mask.",
            ("curvature_mask", "convex") => "Maximum mask strength above neutral gray.",
            ("curvature_mask", "concave") => "Maximum mask strength below neutral gray.",
            ("curvature_mask", "convex_threshold" | "concave_threshold") => {
                "Minimum curvature magnitude on this side, on a scale where neutral gray is zero."
            }
            ("curvature_mask", "convex_softness" | "concave_softness") => {
                "Width of the transition after the threshold, in normalized curvature units."
            }
            ("curvature_mask", "breakup") => {
                "How strongly the custom variation input or internal noise reduces the selected mask."
            }
            ("curvature_mask" | "deposition_mask", "scale") => {
                "Number of internal noise cells per tile edge."
            }
            ("curvature_mask" | "deposition_mask", "seed") => {
                "Integer seed for the internal noise."
            }
            ("deposition_mask", "profile") => {
                "Use signed curvature for dirt or an encoded world-space normal for dust."
            }
            ("deposition_mask", "level") => "Maximum strength of the output mask.",
            ("deposition_mask", "threshold") => {
                "Discard weaker deposition and rescale the remaining mask."
            }
            ("deposition_mask", "occlusion") => {
                "How strongly the mask favors dark ambient occlusion."
            }
            ("deposition_mask", "shape") => {
                "Strength of concave accumulation and convex rejection for dirt, or upward orientation for dust."
            }
            ("deposition_mask", "breakup") => {
                "How strongly the optional variation map or internal noise reduces deposition."
            }
            ("normal_light", "azimuth") => {
                "Direction in the XZ plane; zero faces +Z, 90 degrees faces +X."
            }
            ("normal_light", "elevation") => "Angle above the XZ plane; 90 degrees faces +Y.",
            ("normal_light", "focus") => "Exponent for the positive light/normal dot product.",
            ("normal_light", "level") => "Maximum brightness of the light mask.",
            ("crop_maps", "x" | "y") => "Center of the selected region in source UV coordinates.",
            ("crop_maps", "width" | "height") => {
                "Extent of the selected region in source UV units before rotation."
            }
            ("crop_maps", "angle") => {
                "Counterclockwise rotation of the selected region in the source image."
            }
            ("crop_maps", "background") => {
                "Color used outside the source and for disconnected color maps. The selected normal output instead uses a flat normal with matching alpha."
            }
            ("crop_maps", "normal_slot") => {
                "Reorient and renormalize this tangent-space normal map; all other maps are sampled as-is."
            }
            ("crop_maps", "format") => {
                "Choose the Y convention of the selected normal input and output."
            }
            ("tile_safe_transform", "tiles") => {
                "Number of repeats on both axes, rounded to an integer."
            }
            ("tile_safe_transform" | "clone_image", "x" | "y") => {
                "Move the result right or up in UV units. Tile-Safe Transform rounds the shift to whole graph texels."
            }
            ("tile_safe_transform", "angle") => "Counterclockwise rotation of the tile in degrees.",
            ("tile_safe_transform", "mirror") => {
                "Reverse source coordinates on the selected axes, before display rotation."
            }
            ("mapped_rotation", "turns") => {
                "Clockwise turns per unit of signed linear luminance in the rotation map, weighted by its alpha."
            }
            ("mapped_rotation", "angle") => {
                "Additional clockwise rotation, in degrees, applied even when no map is connected."
            }
            ("mapped_rotation", "x" | "y") => {
                "Fallback pivot when no pivot map is connected or its sample is transparent."
            }
            ("mapped_rotation", "boundary") => {
                "Wrap on both axes or use the background when rotated UVs fall outside the image."
            }
            ("mapped_rotation", "filter") => {
                "Use nearest texels or bilinear sampling, including across repeated edges."
            }
            ("mapped_rotation", "background") => {
                "RGBA outside the source domain when Background is selected."
            }
            ("clone_image", "opacity") => {
                "Scale the clone alpha before compositing it over the original."
            }
            ("clone_image", "blur") => {
                "Radius of the nine-tap softening filter on the destination mask."
            }
            ("symmetry", "geometry") => {
                "Vertical keeps the left half, Horizontal the bottom half. Diagonals keep the side below the line. Vertical reversed also flips V on the folded side."
            }
            ("symmetry", "transfer") => {
                "Mix in reflected RGBA with Copy. Other modes combine straight RGB and keep original alpha. Add / Subtract adds twice the reflected RGB minus one; arithmetic is not clamped."
            }
            ("symmetry", "amount") => {
                "Interpolate from the untouched image to the chosen transfer."
            }
            ("symmetry", "side") => "Reverse the source half for the first fold.",
            ("symmetry", "corner_side") => {
                "Reverse the source half for the second fold in Corner, Diagonal corner, or Octant."
            }
            ("triplanar", "axis") => "Use normal-weighted projections or force one axis.",
            ("triplanar", "tiling") => "Repeat count per position-map unit.",
            ("triplanar", "sharpness") => {
                "Raise normal weights to this power before normalizing them. Higher values narrow transitions."
            }
            ("triplanar" | "planar_projection", "angle") => {
                "Counterclockwise texture rotation in degrees."
            }
            ("triplanar", "mirrored") => {
                "Flip projected U on negative-facing sides or retain the same orientation on both sides."
            }
            ("planar_projection", "axis") => "World direction that faces the projector.",
            ("planar_projection", "origin") => {
                "Use the center coordinates or read the projector origin from the position map at the specified UV."
            }
            ("planar_projection", "center") => {
                "XYZ coordinates in the same units as the baked position map."
            }
            ("planar_projection", "u" | "v") => {
                "Position-map coordinate (U right, V up) used in Sample position map mode."
            }
            ("planar_projection", "width" | "height") => {
                "Size of the projected rectangle in position-map units."
            }
            ("planar_projection", "depth") => {
                "Maximum distance from the projection plane on either side."
            }
            ("planar_projection", "depth_fade") => {
                "Distance before the depth boundary over which alpha fades."
            }
            ("planar_projection", "facing") => {
                "Minimum dot product between the world normal and the projector facing direction."
            }
            ("planar_projection", "normal_fade") => {
                "Dot-product interval above the minimum over which alpha fades in."
            }
            ("swirl", "radius") => "Distance in UV units beyond which the image is unchanged.",
            ("swirl", "angle") => {
                "Counterclockwise rotation in degrees at the center; negative angles twist clockwise."
            }
            ("shape", "shape") => {
                "Signed distance shape to draw. Unequal dimensions stretch the shape."
            }
            ("shape", "sides") => "Number of sides for NGon, rounded to the nearest integer.",
            ("shape", "width") => "Total shape width in UV units.",
            ("shape", "height") => "Total shape height in UV units.",
            ("shape", "radius") => "Corner radius in UV units for Rectangle.",
            ("shape", "softness") => "Width of the edge transition in UV units.",
            ("checker" | "brick", "columns") => {
                "Horizontal cell count, rounded to the nearest integer."
            }
            ("checker" | "brick", "rows") => "Vertical cell count, rounded to the nearest integer.",
            ("checker", "color_a") => "Linear RGBA color of the first cell at the lower left.",
            ("checker", "color_b") => "Linear RGBA color of its neighbors.",
            ("brick", "pattern") => {
                "Staggered shifts alternate rows by half a brick; Stacked aligns their joints. Use an even row count for vertically seamless Staggered tiling."
            }
            ("brick", "mortar") => "Gap width as a fraction of each cell dimension.",
            ("brick", "bevel") => "Inward height transition as a fraction of a cell dimension.",
            ("linear_gradient", "angle") => {
                "Direction toward white, in degrees counterclockwise from positive U."
            }
            ("linear_gradient", "width") => "Distance in UV units from black to white.",
            ("linear_gradient", "offset") => {
                "Displace the ramp midpoint along its direction, in UV units."
            }
            ("radial_gradient", "mode") => {
                "Radial varies with distance; Circular sweeps black to white counterclockwise."
            }
            ("radial_gradient", "radius") => {
                "Distance from the center to black in UV units (Radial only)."
            }
            ("radial_gradient", "falloff") => {
                "Ramp exponent; larger values concentrate brightness near the bright end."
            }
            ("radial_gradient", "angle") => {
                "Circular seam direction in degrees counterclockwise from positive U."
            }
            ("invert", "amount") => "Fraction of the inverse to mix in; zero keeps the input.",
            ("edge_detect" | "sharpen", "radius") => {
                "Distance to neighboring samples in texture pixels."
            }
            ("edge_detect", "strength") => "Multiplier applied to the Sobel gradient magnitude.",
            ("fxaa", "amount") => {
                "Mix between the original and the smoothed edge; zero keeps the input exactly."
            }
            ("fxaa", "threshold") => {
                "Minimum neighborhood contrast in premultiplied luminance or alpha required to smooth an edge."
            }
            ("sharpen", "amount") => {
                "Multiplier for the local contrast correction; zero keeps the input."
            }
            ("clamp", "minimum" | "maximum") => {
                "One endpoint of the range; endpoints are sorted before use."
            }
            ("pow", "exponent") => {
                "Values above one darken midtones; positive exponents below one brighten them."
            }
            ("quantize", "levels") => {
                "Number of distinct values per RGB channel, rounded to the nearest integer."
            }
            ("color_space", "direction") => {
                "Decode sRGB-encoded values for filtering, or encode linear RGB for output."
            }
            ("alpha_association", "direction") => {
                "Multiply RGB by alpha or divide it out. A zero-alpha pixel becomes transparent black when divided."
            }
            ("transform" | "material_transform", "x") => {
                "Horizontal translation in UV units, positive to the right."
            }
            ("transform" | "material_transform", "y") => {
                "Vertical translation in UV units, positive upward."
            }
            ("transform" | "material_transform", "angle") => {
                "Counterclockwise rotation in degrees."
            }
            ("transform" | "material_transform", "scale_x") => "Width multiplier before rotation.",
            ("transform" | "material_transform", "scale_y") => "Height multiplier before rotation.",
            (_, "x") => "Horizontal center in normalized UV coordinates.",
            (_, "y") => "Vertical center in normalized UV coordinates, measured from the bottom.",
            ("rectangle", "width") => "Total rectangle width in UV units.",
            ("rectangle", "height") => "Total rectangle height in UV units.",
            ("rectangle", "radius") => {
                "Rounded-corner radius in UV units, limited by half the shorter side."
            }
            ("rectangle", "softness") => "Width of the edge transition in UV units.",
            ("rectangle", "color") => "Linear fill color and opacity inside the mask.",
            ("sphere", "radius") => "Sphere radius in UV units.",
            ("sphere", "height") => {
                "Vertical scale of the height field used to calculate lighting."
            }
            ("sphere", "angle") => "Azimuth of the light in degrees.",
            ("sphere", "shading") => "Mix between the height field and directional lighting.",
            ("noise", "noise") => {
                "Noise family. Worley modes measure distances to nearby cell features."
            }
            ("noise", "seed") => "Integer seed selecting a reproducible noise pattern.",
            ("noise", "scale") => "Base frequency: higher values create smaller details.",
            ("noise", "octaves") => {
                "Number of frequency bands, except for single-band white noise."
            }
            ("blur", "blur") => "Choose a box average, Gaussian falloff, or directional average.",
            ("blur", "radius") => "Maximum sampling distance in texture pixels.",
            ("blur", "angle") => "Direction of the directional kernel in degrees.",
            ("threshold", "level") => "Input luminance at the midpoint of the threshold.",
            ("threshold", "smoothness") => "Half the transition width around the threshold.",
            ("solid", "color") => "Constant linear RGB components and straight opacity.",
            (_, "blend") => "RGB operation applied where the base and top images overlap.",
            (_, "opacity") => "Coverage multiplier applied to the top input.",
            ("interpolate", "space") => {
                "Color space in which interpolation is performed; alpha is always linear."
            }
            ("interpolate", "factor") => {
                "Amount of B, from zero (A) to one (B), when no mask is connected."
            }
            ("file", "path") => "Absolute path or location relative to the saved graph.",
            ("hald_clut", "path") => {
                "Hald PNG path relative to the saved graph, or an absolute path. Empty keeps the input unchanged."
            }
            ("hald_clut", "color_space") => {
                "Match the LUT's RGB encoding. sRGB encodes the lookup coordinates and decodes the interpolated result; alpha remains linear."
            }
            ("hald_clut", "amount") => "Mix between the input and graded linear RGB.",
            ("hald_clut", "alpha_weight") => {
                "Multiply the intensity by the interpolated alpha from the LUT."
            }
            ("file", "fit") => {
                "Stretch fills the square, Expand preserves ratio and crops, Fit adds opaque black bars."
            }
            ("file", "scroll_x") => "Horizontal crop position in Expand mode.",
            ("file", "scroll_y") => "Vertical crop position in Expand mode.",
            ("file", "color_space") => {
                "sRGB decodes the source to working linear RGB; Linear keeps source values as-is."
            }
            ("sine", "frequency") => "Cycles over one UV unit along the wave direction.",
            ("sine", "orientation") => {
                "Wave direction in degrees, counterclockwise from positive U."
            }
            ("normalize", "strength") => "Scales the height gradient before encoding the normal.",
            ("ambient_occlusion", "radius") => {
                "Maximum search distance at the working texture resolution."
            }
            ("ambient_occlusion", "height_scale") => {
                "Physical height of white relative to one UV unit."
            }
            ("ambient_occlusion", "strength") => "Multiplier for the calculated occlusion.",
            ("ambient_occlusion", "bias") => {
                "Ignore this small height difference before testing for occlusion."
            }
            ("perturb", "strength_u") => {
                "Signed horizontal displacement in UV units at maximum input."
            }
            ("perturb", "strength_v") => {
                "Signed vertical displacement in UV units at maximum input."
            }
            ("glsl", "source") => {
                "GLSL function source without a version directive. Invalid live edits retain the last compiling program."
            }
            ("pbr", _) => pbr_help(key),
            _ => "Coverage multiplier for this input layer.",
        }
    }
}

fn pbr_help(key: &str) -> &'static str {
    match key {
        "base_weight" => "Strength of the underlying diffuse or metallic substrate.",
        "base_color" => "Linear reflectance or metallic tint of the substrate.",
        "base_diffuse_roughness" => "Angular roughness of the diffuse reflection.",
        "base_metalness" => "Fraction of the base treated as a conductor.",
        "specular_weight" => "Multiplier on the primary dielectric reflection.",
        "specular_color" => "Tint of the primary dielectric reflection.",
        "specular_roughness" => "Perceptual roughness of the primary highlight.",
        "specular_ior" => "Index of refraction at the base dielectric interface.",
        "specular_roughness_anisotropy" => "Directional variation of the primary roughness.",
        "transmission_weight" => "Fraction of the dielectric base that transmits light.",
        "transmission_color" => "Tint of light transmitted through the material.",
        "transmission_depth" => "Distance over which transmission color is attained.",
        "transmission_scatter" => "Volume scattering coefficient by channel.",
        "transmission_scatter_anisotropy" => "Directionality of scattering in transmission.",
        "transmission_dispersion_scale" => "Strength of wavelength-dependent refraction.",
        "transmission_dispersion_abbe_number" => {
            "Abbe number controlling the material's optical dispersion."
        }
        "subsurface_weight" => "Fraction of diffuse lighting due to subsurface scattering.",
        "subsurface_color" => "Linear scattering reflectance.",
        "subsurface_radius" => "Mean scattering distance.",
        "subsurface_radius_scale" => "Per-channel multiplier on scattering distance.",
        "subsurface_scatter_anisotropy" => "Directionality of subsurface scattering.",
        "coat_weight" => "Coverage of the secondary clear coat.",
        "coat_color" => "Tint of the coating medium.",
        "coat_roughness" => "Perceptual roughness of the coat highlight.",
        "coat_roughness_anisotropy" => "Directional variation of coat roughness.",
        "coat_ior" => "Index of refraction of the coat dielectric.",
        "coat_darkening" => "Strength of substrate darkening by the coating.",
        "fuzz_weight" => "Strength of grazing-angle fiber reflection.",
        "fuzz_color" => "Linear tint of grazing-angle fuzz.",
        "fuzz_roughness" => "Spread of the grazing-angle fuzz response.",
        "thin_film_weight" => "Coverage of the iridescent dielectric film.",
        "thin_film_thickness" => "Optical film thickness in micrometers.",
        "thin_film_ior" => "Index of refraction of the film.",
        "emission_luminance" => "Scale of emitted light.",
        "emission_color" => "Linear color of emitted light.",
        "geometry_opacity" => "Surface coverage (straight alpha).",
        "geometry_thin_walled" => "Treat transmission as a thin sheet rather than a solid volume.",
        "geometry_normal" => {
            "Base shading normal in view space. A zero vector uses the swatch surface normal."
        }
        "geometry_coat_normal" => {
            "Coat shading normal in view space. A zero vector uses the swatch surface normal."
        }
        "geometry_tangent" => {
            "Direction of base specular anisotropy in view space. A zero vector uses the swatch tangent."
        }
        "geometry_coat_tangent" => {
            "Direction of coat anisotropy in view space. A zero vector uses the swatch tangent."
        }
        _ => unreachable!("missing OpenPBR help"),
    }
}
