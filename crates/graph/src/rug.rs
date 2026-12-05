use dear_imgui_rs::{DrawListMut, Ui};
use patachon_core::rug_markdown::blocks;

pub fn text(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    min: [f32; 2],
    max: [f32; 2],
    zoom: f32,
    source: &str,
) {
    if zoom < 0.35 {
        return;
    }
    let font = ui.current_font();
    let base = ui.current_font_size();
    let pad = 10.0 * zoom;
    let mut y = min[1] + pad;
    let width = (max[0] - min[0] - 2.0 * pad).max(1.0);
    let _clip = draw.push_clip_rect(min, max, true);
    for block in blocks(source) {
        let size = base * zoom * if block.heading { 1.35 } else { 1.0 };
        let color = if block.heading {
            0xFFF2DCA9u32
        } else if block.code {
            0xFFC1DDA4
        } else {
            0xFFE6DFDA
        };
        for paragraph in block.text.split('\n') {
            if block.code {
                draw.add_text_with_font(font, size, [min[0] + pad, y], color, paragraph, 0.0, None);
                y += size * 1.2;
                if y > max[1] {
                    return;
                }
                continue;
            }
            let mut line = String::new();
            for word in paragraph.split_whitespace() {
                let next = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && ui.calc_text_size(&next)[0] * size / base > width {
                    draw.add_text_with_font(font, size, [min[0] + pad, y], color, &line, 0.0, None);
                    y += size * 1.2;
                    if y > max[1] {
                        return;
                    }
                    line = word.into();
                } else {
                    line = next;
                }
            }
            draw.add_text_with_font(font, size, [min[0] + pad, y], color, line, 0.0, None);
            y += size * 1.2;
            if y > max[1] {
                return;
            }
        }
        y += size * 0.36;
    }
}
