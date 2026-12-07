use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub const DEFAULT_GRID_COLOR: [f32; 3] = [0.26; 3];
pub const DEFAULT_GRID_FILL_COLOR: [f32; 3] = [0.475, 0.4675, 0.4575];
pub const DEFAULT_GRID_LINE_THICKNESS: f32 = 1.0;
pub const GRID_THICKNESS: std::ops::RangeInclusive<f32> = 0.5..=5.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Visibility {
    pub graph: bool,
    pub palette: bool,
    pub properties: bool,
    pub preview: bool,
    pub logger: bool,
    pub script: bool,
}

impl Default for Visibility {
    fn default() -> Self {
        Self {
            graph: true,
            palette: true,
            properties: true,
            preview: true,
            logger: true,
            script: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Colors {
    #[schemars(inner(range(min = 0, max = 1)))]
    pub window: [f32; 4],
    #[schemars(inner(range(min = 0, max = 1)))]
    pub popup: [f32; 4],
    #[schemars(inner(range(min = 0, max = 1)))]
    pub title: [f32; 4],
    #[schemars(inner(range(min = 0, max = 1)))]
    pub active_title: [f32; 4],
    #[schemars(inner(range(min = 0, max = 1)))]
    pub text: [f32; 4],
    #[schemars(inner(range(min = 0, max = 1)))]
    pub button: [f32; 4],
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            window: [0.06, 0.06, 0.06, 0.94],
            popup: [0.08, 0.08, 0.08, 0.94],
            title: [0.29, 0.16, 0.06, 1.0],
            active_title: [0.52, 0.29, 0.08, 1.0],
            text: [1.0, 1.0, 1.0, 1.0],
            button: [0.26, 0.59, 0.98, 0.40],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Preview3d {
    /// Built-in preview mesh; flat means the 2D preview. Imports are session-local.
    pub mesh: PreviewMesh,
    /// Show the grid on 3D meshes (the 2D preview never draws it).
    pub show_grid: bool,
    /// RGB line color.
    #[schemars(inner(range(min = 0, max = 1)))]
    pub grid_color: [f32; 3],
    /// RGB floor color.
    #[schemars(inner(range(min = 0, max = 1)))]
    pub grid_fill_color: [f32; 3],
    /// Grid line width multiplier.
    #[schemars(range(min = 0.5, max = 5))]
    pub grid_line_thickness: f32,
    /// Offset along the vertex normal: (height - 0.5) * height_scale.
    #[schemars(range(min = 0, max = 1))]
    pub height_scale: f32,
    pub light: DirectionalLight,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct DirectionalLight {
    pub enabled: bool,
    /// World-space direction from the surface towards the light.
    #[schemars(inner(range(min = -1, max = 1)))]
    pub direction: [f32; 3],
    #[schemars(inner(range(min = 0, max = 1)))]
    pub color: [f32; 3],
    #[schemars(range(min = 0, max = 4))]
    pub intensity: f32,
    pub shadows: bool,
    /// Shadow filter radius in depth-map texels.
    #[schemars(range(min = 0, max = 8))]
    pub softness: f32,
}

impl Default for DirectionalLight {
    fn default() -> Self {
        Self {
            enabled: true,
            direction: [0.5, 0.9, 0.65],
            color: [1.0; 3],
            intensity: 1.0,
            shadows: true,
            softness: 3.0,
        }
    }
}

impl Default for Preview3d {
    fn default() -> Self {
        Self {
            mesh: PreviewMesh::Box,
            show_grid: true,
            grid_color: DEFAULT_GRID_COLOR,
            grid_fill_color: DEFAULT_GRID_FILL_COLOR,
            grid_line_thickness: DEFAULT_GRID_LINE_THICKNESS,
            height_scale: 0.15,
            light: DirectionalLight::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PreviewMesh {
    #[default]
    Plane,
    Sphere,
    Box,
    Flat,
    Suzanne,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Options {
    /// Editor panel visibility.
    pub windows: Visibility,
    /// ImGui colors as [red, green, blue, alpha].
    pub colors: Colors,
    /// Built-in preview mesh and 3D grid settings.
    pub preview_3d: Preview3d,
    /// Enable the local MCP server. Turning it off disconnects clients after replying.
    pub mcp_enabled: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            windows: Visibility::default(),
            colors: Colors::default(),
            preview_3d: Preview3d::default(),
            mcp_enabled: true,
        }
    }
}

impl Options {
    pub fn patch_schema() -> serde_json::Map<String, Value> {
        let mut schema = schemars::schema_for!(Options).to_value();
        fn strict_objects(value: &mut Value) {
            if let Value::Object(object) = value {
                if object.get("type").and_then(Value::as_str) == Some("object") {
                    object.insert("additionalProperties".into(), false.into());
                }
                for child in object.values_mut() {
                    strict_objects(child);
                }
            }
        }
        strict_objects(&mut schema);
        schema.as_object_mut().map(std::mem::take).unwrap()
    }

    pub fn patched(&self, patch: Value) -> io::Result<Self> {
        fn merge(current: &mut Value, patch: Value, path: &str) -> io::Result<()> {
            if let Value::Object(fields) = current {
                let Value::Object(updates) = patch else {
                    return Err(invalid(format!("{path} must be an object")));
                };
                for (key, value) in updates {
                    let path = format!("{path}.{key}");
                    let field = fields
                        .get_mut(&key)
                        .ok_or_else(|| invalid(format!("Unknown option {path}")))?;
                    merge(field, value, &path)?;
                }
            } else {
                *current = patch;
            }
            Ok(())
        }
        let mut value = serde_json::to_value(self)?;
        merge(&mut value, patch, "options")?;
        let candidate: Self = serde_json::from_value(value)?;
        candidate.validate()?;
        Ok(candidate)
    }

    fn validate(&self) -> io::Result<()> {
        for (name, channels) in [
            ("colors.window", self.colors.window.as_slice()),
            ("colors.popup", &self.colors.popup),
            ("colors.title", &self.colors.title),
            ("colors.active_title", &self.colors.active_title),
            ("colors.text", &self.colors.text),
            ("colors.button", &self.colors.button),
            ("preview_3d.grid_color", &self.preview_3d.grid_color),
            ("preview_3d.light.color", &self.preview_3d.light.color),
            (
                "preview_3d.grid_fill_color",
                &self.preview_3d.grid_fill_color,
            ),
        ] {
            if channels.iter().any(|v| !(0.0..=1.0).contains(v)) {
                return Err(invalid(format!("{name} channels must be between 0 and 1")));
            }
        }
        if !GRID_THICKNESS.contains(&self.preview_3d.grid_line_thickness) {
            return Err(invalid(
                "preview_3d.grid_line_thickness must be between 0.5 and 5",
            ));
        }
        let preview = &self.preview_3d;
        for (name, value, range) in [
            ("height_scale", preview.height_scale, 0.0..=1.0),
            ("light.intensity", preview.light.intensity, 0.0..=4.0),
            ("light.softness", preview.light.softness, 0.0..=8.0),
        ] {
            if !range.contains(&value) {
                return Err(invalid(format!("preview_3d.{name} is out of range")));
            }
        }
        if preview
            .light
            .direction
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 1.0)
            || preview.light.direction.iter().map(|v| v * v).sum::<f32>() < 0.0001
        {
            return Err(invalid(
                "preview_3d.light.direction must be a nonzero vector with components between -1 and 1",
            ));
        }
        Ok(())
    }

    pub fn path() -> io::Result<PathBuf> {
        let directory = if let Some(path) = std::env::var_os("PATACHON_CONFIG_DIR") {
            PathBuf::from(path)
        } else if cfg!(windows) {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .map(|p| p.join("Patachon"))
                .ok_or_else(|| io::Error::other("APPDATA is not set"))?
        } else if cfg!(target_os = "macos") {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|p| p.join("Library/Application Support/Patachon"))
                .ok_or_else(|| io::Error::other("HOME is not set"))?
        } else {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
                .map(|p| p.join("Patachon"))
                .ok_or_else(|| io::Error::other("XDG_CONFIG_HOME and HOME are not set"))?
        };
        Ok(directory.join("options.json"))
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let data = match fs::read(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            other => other?,
        };
        let value: Self = serde_json::from_slice(&data)?;
        value.validate()?;
        Ok(value)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        self.validate()?;
        let data = serde_json::to_vec_pretty(self)?;
        if let Some(directory) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(directory)?;
        }
        let (temp, mut file) = loop {
            let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
            let temp = path.with_extension(format!("{}.{serial}.tmp", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&temp) {
                Ok(file) => break (temp, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        };
        let written = file.write_all(&data).and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = written.and_then(|()| fs::rename(&temp, path)) {
            let _ = fs::remove_file(temp);
            return Err(error);
        }
        Ok(())
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
