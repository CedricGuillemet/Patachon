use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub enum Field {
    Number(f32, f32, f32),
    Choice(usize, &'static [&'static str]),
    Color([f32; 4]),
}

impl Field {
    pub fn default_value(self) -> Value {
        match self {
            Self::Number(v, ..) => json!(v),
            Self::Choice(v, options) => json!(options[v]),
            Self::Color(v) => json!(v),
        }
    }

    pub fn accepts(self, value: &Value) -> bool {
        match self {
            Self::Number(_, min, max) => value.as_f64().is_some_and(|v| {
                (f64::from(min)..=f64::from(max)).contains(&v) || (min..=max).contains(&(v as f32))
            }),
            Self::Choice(_, options) => value.as_str().is_some_and(|v| options.contains(&v)),
            Self::Color(_) => value.as_array().is_some_and(|v| {
                v.len() == 4
                    && v.iter()
                        .all(|c| c.as_f64().is_some_and(|c| (0.0..=1.0).contains(&c)))
            }),
        }
    }
}

pub struct NodeSpec {
    pub kind: &'static str,
    pub title: &'static str,
    pub inputs: &'static [&'static str],
    pub fields: &'static [(&'static str, &'static str, Field)],
}

use Field::{Choice as C, Color, Number as N};
pub const BLENDS: &[&str] = &[
    "Normal", "Multiply", "Screen", "Add", "Overlay", "Subtract", "Min", "Max",
];
pub const NODES: &[NodeSpec] = &[
    NodeSpec {
        kind: "rectangle",
        title: "Rectangle",
        inputs: &[],
        fields: &[
            ("width", "Width", N(0.65, 0.01, 1.0)),
            ("height", "Height", N(0.55, 0.01, 1.0)),
            ("x", "Center X", N(0.5, 0.0, 1.0)),
            ("y", "Center Y", N(0.5, 0.0, 1.0)),
            ("radius", "Corner radius", N(0.08, 0.0, 0.5)),
            ("softness", "Softness", N(0.005, 0.0, 0.2)),
        ],
    },
    NodeSpec {
        kind: "sphere",
        title: "Sphere",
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
    NodeSpec {
        kind: "layers",
        title: "Layers",
        inputs: &[],
        fields: &[("blend", "Blend", C(0, BLENDS))],
    },
    NodeSpec {
        kind: "noise",
        title: "Noise",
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
        inputs: &["in"],
        fields: &[
            ("level", "Level", N(0.5, 0.0, 1.0)),
            ("smoothness", "Smoothness", N(0.035, 0.0, 0.5)),
        ],
    },
    NodeSpec {
        kind: "solid",
        title: "Solid Color",
        inputs: &[],
        fields: &[("color", "Color", Color([0.12, 0.45, 0.82, 1.0]))],
    },
    NodeSpec {
        kind: "multiply",
        title: "Multiply",
        inputs: &["base", "top"],
        fields: &[],
    },
    NodeSpec {
        kind: "interpolate",
        title: "Interpolate",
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
    NODES.iter().find(|s| s.kind == kind)
}
