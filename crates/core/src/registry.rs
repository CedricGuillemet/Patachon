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

pub struct NodeSpec {
    pub kind: &'static str,
    pub title: &'static str,
    pub inputs: &'static [&'static str],
    pub fields: &'static [(&'static str, &'static str, Field)],
}

use Field::{Boolean, Choice as C, Color, Color3, Number as N, Text, Vector3};
pub const DEFAULT_GLSL: &str = "vec4 material(vec2 uv) {\n    return vec4(uv, 0.4, 1.0);\n}\n";
pub const BLENDS: &[&str] = &[
    "Normal", "Multiply", "Screen", "Add", "Overlay", "Subtract", "Min", "Max",
];
const LEGACY_NODES: &[NodeSpec] = &[
    NodeSpec {
        kind: "rectangle",
        title: "Rectangle (legacy)",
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
pub const NODES: &[NodeSpec] = &[
    NodeSpec {
        kind: "shape",
        title: "Shape",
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
        kind: "transform",
        title: "Transform",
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
        kind: "sine",
        title: "Sine",
        inputs: &[],
        fields: &[
            ("frequency", "Frequency", N(4.0, 0.01, 128.0)),
            ("orientation", "Orientation", N(0.0, -180.0, 180.0)),
        ],
    },
    NodeSpec {
        kind: "normalize",
        title: "Normalize",
        inputs: &["in"],
        fields: &[("strength", "Strength", N(1.0, 0.0, 16.0))],
    },
    NodeSpec {
        kind: "ambient_occlusion",
        title: "Ambient Occlusion",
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
        inputs: &["in", "u", "v"],
        fields: &[
            ("strength_u", "U strength", N(0.15, -2.0, 2.0)),
            ("strength_v", "V strength", N(0.15, -2.0, 2.0)),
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
        kind: "blend",
        title: "Blend",
        inputs: &["base", "top"],
        fields: &[
            ("blend", "Mode", C(0, BLENDS)),
            ("opacity", "Opacity", N(1.0, 0.0, 1.0)),
        ],
    },
    NodeSpec {
        kind: "file",
        title: "File",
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
        inputs: &["in", "b", "c"],
        fields: &[("source", "Fragment source", Text(DEFAULT_GLSL))],
    },
    NodeSpec {
        kind: "pbr",
        title: "OpenPBR Surface",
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
    pub fn help(&self) -> &'static str {
        match self.kind {
            "shape" => {
                "Generate an opaque black-and-white mask from an antialiased signed distance field."
            }
            "transform" => {
                "Translate, rotate, and scale an input about its UV center. Areas outside the input become transparent."
            }
            "sine" => "Generate an opaque sine wave remapped from -1..1 to 0..1.",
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
            "solid" => "Fill the texture with a constant linear RGBA color.",
            "multiply" => "Multiply RGB by a top texture, using its alpha as coverage.",
            "blend" => {
                "Composite a top image over a base image with a selectable RGB blend operation."
            }
            "interpolate" => {
                "Interpolate two colors in the selected color space. A connected mask overrides the factor."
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
            ("shape", "shape") => {
                "Signed distance shape to draw. Unequal dimensions stretch the shape."
            }
            ("shape", "sides") => "Number of sides for NGon, rounded to the nearest integer.",
            ("shape", "width") => "Total shape width in UV units.",
            ("shape", "height") => "Total shape height in UV units.",
            ("shape", "radius") => "Corner radius in UV units for Rectangle.",
            ("shape", "softness") => "Width of the edge transition in UV units.",
            ("transform", "x") => "Horizontal translation in UV units, positive to the right.",
            ("transform", "y") => "Vertical translation in UV units, positive upward.",
            ("transform", "angle") => "Counterclockwise rotation in degrees.",
            ("transform", "scale_x") => "Width multiplier before rotation.",
            ("transform", "scale_y") => "Height multiplier before rotation.",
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
