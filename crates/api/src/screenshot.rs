use crate::Result;
use font8x8::{BASIC_FONTS, UnicodeFonts};
use image::{Rgba, RgbaImage};
use patachon_core::{
    Material, PREVIEW_INSET, PREVIEW_SIZE, PREVIEW_TOP, Port, bezier, card_size, curve,
};
use std::collections::BTreeMap;

pub fn picture(
    doc: &Material,
    outputs: &BTreeMap<u32, RgbaImage>,
    clip: Option<[f32; 4]>,
    show_input_names: bool,
) -> Result<RgbaImage> {
    let b = clip.unwrap_or_else(|| {
        patachon_core::bounds(&doc.graph, &doc.definitions, None)
            .map_or([0.0, 0.0, 256.0, 156.0], |[x, y, r, b]| {
                [x - 20.0, y - 20.0, r + 20.0, b + 20.0]
            })
    });
    let w = (b[2] - b[0]).ceil();
    let h = (b[3] - b[1]).ceil();
    if !b.iter().all(|v| v.is_finite()) || w <= 0.0 || h <= 0.0 {
        return Err("Invalid screenshot bounds".into());
    }
    let scale = (4096.0_f32 / w.max(h)).min(1.0);
    let mut image = RgbaImage::from_pixel(
        (w * scale).ceil() as u32,
        (h * scale).ceil() as u32,
        Rgba([17, 23, 32, 255]),
    );
    let point = |[x, y]: [f32; 2]| {
        [
            ((x - b[0]) * scale).round() as i32,
            ((y - b[1]) * scale).round() as i32,
        ]
    };
    let step = (24.0 * scale).round().max(8.0) as usize;
    for x in (0..image.width()).step_by(step) {
        fill(
            &mut image,
            [x as i32, 0],
            [x as i32 + 1, h as i32],
            [31, 42, 55, 255],
        );
    }
    for y in (0..image.height()).step_by(step) {
        fill(
            &mut image,
            [0, y as i32],
            [w as i32, y as i32 + 1],
            [31, 42, 55, 255],
        );
    }
    for rug in doc.graph.rugs.values() {
        let [x, y] = rug.position;
        let [w, h] = rug.size;
        let a = point([x, y]);
        let z = point([x + w, y + h]);
        fill(&mut image, a, z, [78, 87, 99, 255]);
        fill(
            &mut image,
            [a[0] + 1, a[1] + 1],
            [z[0] - 1, z[1] - 1],
            [39, 43, 48, 255],
        );
        if scale >= 0.65 {
            let mut row = a[1] + 8;
            let column = a[0] + 8;
            let columns = ((z[0] - column - 8) / 8).max(0) as usize;
            'blocks: for block in patachon_core::rug_markdown::blocks(&rug.markdown) {
                for line in block.text.lines() {
                    if row + 8 > z[1] {
                        break 'blocks;
                    }
                    label(&mut image, [column, row], line, columns);
                    row += 11;
                }
                row += 4;
            }
        }
    }
    let mut ports = BTreeMap::new();
    for node in doc.graph.nodes.values() {
        for (i, key) in node.output_names(&doc.definitions).into_iter().enumerate() {
            ports.insert(
                Port::new(node.id, key),
                [
                    node.position[0] + patachon_core::CARD_WIDTH,
                    node.position[1] + 42.0 + i as f32 * 18.0,
                ],
            );
        }
    }
    for node in doc.graph.nodes.values() {
        for (i, key) in node.input_names(&doc.definitions).iter().enumerate() {
            if let Some(a) = node.inputs.get(key).and_then(|p| {
                ports
                    .get(p)
                    .or_else(|| ports.get(&Port::new(p.node, "out")))
            }) {
                let path = curve(
                    *a,
                    [node.position[0], node.position[1] + 42.0 + i as f32 * 18.0],
                    1.0,
                );
                let mut start = point(path[0]);
                for i in 1..=64 {
                    let end = point(bezier(path, i as f32 / 64.0));
                    line(&mut image, start, end);
                    start = end;
                }
            }
        }
    }
    for node in doc.graph.nodes.values() {
        let [x, y] = node.position;
        let [width, height] = card_size(node, &doc.definitions, None);
        let a = point([x, y]);
        let z = point([x + width, y + height]);
        fill(&mut image, a, z, [64, 81, 102, 255]);
        fill(
            &mut image,
            [a[0] + 1, a[1] + 1],
            [z[0] - 1, z[1] - 1],
            [27, 35, 47, 255],
        );
        let title_color = if doc.output.as_ref().is_some_and(|p| p.node == node.id) {
            [33, 99, 83, 255]
        } else {
            [46, 61, 82, 255]
        };
        fill(
            &mut image,
            [a[0] + 1, a[1] + 1],
            point([x + width - 1.0, y + 27.0]),
            title_color,
        );
        if scale >= 0.65 {
            label(
                &mut image,
                point([x + 7.0, y + 9.0]),
                node.title(&doc.definitions),
                19,
            );
        }
        let origin = point([x + PREVIEW_INSET, y + PREVIEW_TOP]);
        let side = (PREVIEW_SIZE * scale).round().max(1.0) as u32;
        let preview = outputs
            .get(&node.id)
            .map(|p| image::imageops::resize(p, side, side, image::imageops::FilterType::Triangle));
        for j in 0..side {
            for i in 0..side {
                let bg = if (i * 8 / side + j * 8 / side).is_multiple_of(2) {
                    46
                } else {
                    72
                };
                let p = preview.as_ref().map_or([0; 4], |im| im.get_pixel(i, j).0);
                let alpha = p[3] as u16;
                let rgb = std::array::from_fn::<_, 3, _>(|k| {
                    ((p[k] as u16 * alpha + bg * (255 - alpha)) / 255) as u8
                });
                put(
                    &mut image,
                    [origin[0] + i as i32, origin[1] + j as i32],
                    [rgb[0], rgb[1], rgb[2], 255],
                );
            }
        }
        for (is_output, names) in [
            (false, node.input_names(&doc.definitions)),
            (true, node.output_names(&doc.definitions)),
        ] {
            for (i, name) in names.iter().enumerate() {
                let center = point([
                    if is_output { x + width } else { x },
                    y + 42.0 + i as f32 * 18.0,
                ]);
                fill(
                    &mut image,
                    [center[0] - 3, center[1] - 3],
                    [center[0] + 4, center[1] + 4],
                    [94, 195, 233, 255],
                );
                if scale >= 0.8 && name != "out" && (is_output || show_input_names) {
                    label(
                        &mut image,
                        [center[0] + if is_output { -46 } else { 8 }, center[1] - 3],
                        name,
                        6,
                    );
                }
            }
        }
    }
    Ok(image)
}

fn put(im: &mut RgbaImage, p: [i32; 2], c: [u8; 4]) {
    if let Some(pixel) = im.get_pixel_mut_checked(p[0] as u32, p[1] as u32) {
        *pixel = Rgba(c);
    }
}
fn fill(im: &mut RgbaImage, a: [i32; 2], b: [i32; 2], c: [u8; 4]) {
    for y in a[1].max(0)..b[1].min(im.height() as i32) {
        for x in a[0].max(0)..b[0].min(im.width() as i32) {
            put(im, [x, y], c);
        }
    }
}
fn label(im: &mut RgbaImage, p: [i32; 2], s: &str, limit: usize) {
    for (i, c) in s.chars().take(limit).enumerate() {
        if let Some(g) = BASIC_FONTS.get(c).or_else(|| BASIC_FONTS.get('?')) {
            for (y, r) in g.into_iter().enumerate() {
                for x in 0..8 {
                    if r & (1 << x) != 0 {
                        put(
                            im,
                            [p[0] + i as i32 * 8 + x, p[1] + y as i32],
                            [230, 235, 240, 255],
                        );
                    }
                }
            }
        }
    }
}
fn line(im: &mut RgbaImage, a: [i32; 2], b: [i32; 2]) {
    // Clip sampling to the image even when a caller crops far away from a link.
    let [dx, dy] = [(b[0] as f64) - (a[0] as f64), (b[1] as f64) - (a[1] as f64)];
    let mut enter = 0.0_f64;
    let mut exit = 1.0_f64;
    for (s, d, max) in [(a[0], dx, im.width()), (a[1], dy, im.height())] {
        if d == 0.0 {
            if s < 0 || s >= max as i32 {
                return;
            }
        } else {
            let t0 = (0.0 - s as f64) / d;
            let t1 = (max as f64 - 1.0 - s as f64) / d;
            enter = enter.max(t0.min(t1));
            exit = exit.min(t0.max(t1));
        }
    }
    if enter > exit {
        return;
    }
    let steps = ((exit - enter) * dx.abs().max(dy.abs())).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = enter + (exit - enter) * i as f64 / steps as f64;
        put(
            im,
            [
                (a[0] as f64 + dx * t).round() as i32,
                (a[1] as f64 + dy * t).round() as i32,
            ],
            [94, 195, 233, 255],
        );
    }
}
