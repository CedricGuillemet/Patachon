use dear_imgui_rs::{Style, StyleColor, Ui};
use patachon_core::options::{Colors, GRID_THICKNESS, Options as Model, Preview3d};
use std::ops::{Deref, DerefMut};

#[derive(Clone, Default, PartialEq)]
pub struct Options(pub Model);

impl Deref for Options {
    type Target = Model;
    fn deref(&self) -> &Model {
        &self.0
    }
}

impl DerefMut for Options {
    fn deref_mut(&mut self) -> &mut Model {
        &mut self.0
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Category {
    #[default]
    Colors,
    Preview3d,
}

pub fn apply_colors(colors: &Colors, style: &mut Style) {
    use StyleColor::*;
    let mix = |a: [f32; 4], b: [f32; 4], t: f32| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    for (slot, color) in [
        (WindowBg, colors.window),
        (
            ChildBg,
            [colors.window[0], colors.window[1], colors.window[2], 0.0],
        ),
        (PopupBg, colors.popup),
        (TitleBg, colors.title),
        (TitleBgCollapsed, colors.title),
        (TitleBgActive, colors.active_title),
        (Text, colors.text),
        (Button, colors.button),
        (Tab, colors.title),
        (TabHovered, mix(colors.active_title, colors.text, 0.18)),
        (TabSelected, colors.active_title),
        (TabDimmed, mix(colors.title, colors.window, 0.22)),
        (
            TabDimmedSelected,
            mix(colors.title, colors.active_title, 0.5),
        ),
        (
            TabSelectedOverline,
            mix(colors.active_title, colors.text, 0.38),
        ),
        (
            TabDimmedSelectedOverline,
            mix(colors.active_title, colors.text, 0.15),
        ),
    ] {
        style.set_color(slot, color);
    }
}

fn draw_colors(colors: &mut Colors, ui: &Ui) {
    for (name, value) in [
        ("Window background", &mut colors.window),
        ("Popup background", &mut colors.popup),
        ("Inactive title and tabs", &mut colors.title),
        ("Active title and tabs", &mut colors.active_title),
        ("Text", &mut colors.text),
        ("Buttons", &mut colors.button),
    ] {
        ui.set_next_item_width((ui.content_region_avail()[0] - 176.0).max(100.0));
        ui.color_edit4(name, value);
    }
    if ui.button("Reset colors") {
        *colors = Colors::default();
    }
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
                Category::Colors => draw_colors(&mut self.colors, ui),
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
                        self.preview_3d = Preview3d {
                            mesh: self.preview_3d.mesh,
                            show_grid: self.preview_3d.show_grid,
                            ..Preview3d::default()
                        };
                    }
                }
            });
    }
}
