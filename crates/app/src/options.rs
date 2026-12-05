use dear_imgui_rs::{Style, StyleColor, Ui};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Colors {
    window: [f32; 4],
    popup: [f32; 4],
    title: [f32; 4],
    active_title: [f32; 4],
    text: [f32; 4],
    button: [f32; 4],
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

impl Colors {
    pub fn apply(&self, style: &mut Style) {
        use StyleColor::*;
        let mix =
            |a: [f32; 4], b: [f32; 4], t: f32| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        for (slot, color) in [
            (WindowBg, self.window),
            (
                ChildBg,
                [self.window[0], self.window[1], self.window[2], 0.0],
            ),
            (PopupBg, self.popup),
            (TitleBg, self.title),
            (TitleBgCollapsed, self.title),
            (TitleBgActive, self.active_title),
            (Text, self.text),
            (Button, self.button),
            (Tab, self.title),
            (TabHovered, mix(self.active_title, self.text, 0.18)),
            (TabSelected, self.active_title),
            (TabDimmed, mix(self.title, self.window, 0.22)),
            (TabDimmedSelected, mix(self.title, self.active_title, 0.5)),
            (TabSelectedOverline, mix(self.active_title, self.text, 0.38)),
            (
                TabDimmedSelectedOverline,
                mix(self.active_title, self.text, 0.15),
            ),
        ] {
            style.set_color(slot, color);
        }
    }

    pub fn draw(&mut self, ui: &Ui) {
        for (name, value) in [
            ("Window background", &mut self.window),
            ("Popup background", &mut self.popup),
            ("Inactive title and tabs", &mut self.title),
            ("Active title and tabs", &mut self.active_title),
            ("Text", &mut self.text),
            ("Buttons", &mut self.button),
        ] {
            ui.set_next_item_width((ui.content_region_avail()[0] - 176.0).max(100.0));
            ui.color_edit4(name, value);
        }
        if ui.button("Reset colors") {
            *self = Self::default();
        }
    }

    fn validate(&self) -> io::Result<()> {
        if [
            self.window,
            self.popup,
            self.title,
            self.active_title,
            self.text,
            self.button,
        ]
        .into_iter()
        .flatten()
        .any(|v| !(0.0..=1.0).contains(&v))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Color channels must be between 0 and 1",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub windows: Visibility,
    pub colors: Colors,
    pub preview_3d: Preview3d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preview3d {
    pub grid_color: [f32; 3],
    pub grid_fill_color: [f32; 3],
    pub grid_line_thickness: f32,
}

const GRID_THICKNESS: std::ops::RangeInclusive<f32> = 0.5..=5.0;

impl Default for Preview3d {
    fn default() -> Self {
        Self {
            grid_color: patachon_render::DEFAULT_GRID_COLOR,
            grid_fill_color: patachon_render::DEFAULT_GRID_FILL_COLOR,
            grid_line_thickness: patachon_render::DEFAULT_GRID_LINE_THICKNESS,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Category {
    #[default]
    Colors,
    Preview3d,
}

impl Options {
    pub fn draw(&mut self, ui: &Ui, category: &mut Category) {
        ui.child_window("Categories")
            .size([122.0, 214.0])
            .border(true)
            .build(ui, || {
                for (label, page) in [
                    ("Colors", Category::Colors),
                    ("3D Preview", Category::Preview3d),
                ] {
                    if ui
                        .selectable_config(label)
                        .selected(*category == page)
                        .build()
                    {
                        *category = page;
                    }
                }
            });
        ui.same_line();
        ui.child_window("Category options")
            .size([410.0, 214.0])
            .build(ui, || match category {
                Category::Colors => self.colors.draw(ui),
                Category::Preview3d => {
                    ui.color_edit3("Grid line color", &mut self.preview_3d.grid_color);
                    ui.color_edit3("Grid fill color", &mut self.preview_3d.grid_fill_color);
                    ui.slider_config(
                        "Line thickness",
                        *GRID_THICKNESS.start(),
                        *GRID_THICKNESS.end(),
                    )
                    .flags(dear_imgui_rs::SliderFlags::ALWAYS_CLAMP)
                    .display_format(
                        dear_imgui_rs::NumericFormat::new("%.2fx").expect("Valid thickness format"),
                    )
                    .build(&mut self.preview_3d.grid_line_thickness);
                    if ui.button("Reset grid settings") {
                        self.preview_3d = Preview3d::default();
                    }
                }
            });
    }

    fn validate(&self) -> io::Result<()> {
        self.colors.validate()?;
        if self
            .preview_3d
            .grid_color
            .iter()
            .chain(&self.preview_3d.grid_fill_color)
            .any(|v| !(0.0..=1.0).contains(v))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Grid color channels must be between 0 and 1",
            ));
        }
        if !GRID_THICKNESS.contains(&self.preview_3d.grid_line_thickness) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Grid line thickness must be between 0.5 and 5",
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
        } else {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| {
                    if cfg!(target_os = "macos") {
                        home.join("Library/Application Support/Patachon")
                    } else {
                        std::env::var_os("XDG_CONFIG_HOME")
                            .map_or_else(|| home.join(".config"), PathBuf::from)
                            .join("Patachon")
                    }
                })
                .ok_or_else(|| io::Error::other("HOME is not set"))?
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
        self.validate()?;
        let directory = path
            .parent()
            .ok_or_else(|| io::Error::other("Missing options directory"))?;
        fs::create_dir_all(directory)?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, serde_json::to_vec_pretty(self)?)?;
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(temp);
            return Err(error);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_reloads_window_visibility_style_and_grid_color() {
        let dir = std::env::temp_dir().join(format!("patachon-options-{}", std::process::id()));
        let path = dir.join("options.json");
        let mut options = Options::load(&path).unwrap();
        options.windows.palette = false;
        options.windows.script = true;
        options.colors.active_title = [0.1, 0.3, 0.4, 1.0];
        options.preview_3d.grid_color = [0.1, 0.3, 0.8];
        options.preview_3d.grid_fill_color = [0.2, 0.4, 0.6];
        options.preview_3d.grid_line_thickness = 3.0;
        options.save(&path).unwrap();
        options.windows.logger = false;
        options.save(&path).unwrap();
        assert!(Options::load(&path).unwrap() == options);
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn older_configs_default_new_grid_fields_and_reject_invalid_values() {
        let old: Options = serde_json::from_str(
            r#"{"windows":{"palette":false,"options":true},"preview_3d":{"grid_color":[0,0.2,0.3]}}"#,
        ).unwrap();
        assert_eq!(old.preview_3d.grid_color, [0.0, 0.2, 0.3]);
        let defaults = Preview3d::default();
        assert_eq!(old.preview_3d.grid_fill_color, defaults.grid_fill_color);
        assert_eq!(
            old.preview_3d.grid_line_thickness,
            defaults.grid_line_thickness
        );
        assert!(!old.windows.palette);
        for field in [
            r#""grid_color":[0,2,0]"#,
            r#""grid_fill_color":[0,-1,0]"#,
            r#""grid_line_thickness":6"#,
        ] {
            let invalid: Options =
                serde_json::from_str(&format!(r#"{{"preview_3d":{{{field}}}}}"#)).unwrap();
            assert_eq!(
                invalid.validate().unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }
}
