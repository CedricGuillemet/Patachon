use dear_imgui_rs::{DrawListMut, Key, MouseButton, TextureId, Ui, WindowFlags};
use patachon_core::{Composite, Definition, Graph, Id, Node, Port};
use std::collections::{BTreeMap, BTreeSet};

type Point = [f32; 2];
type Color = [u8; 4];
const LINK: Color = [94, 195, 233, 255];
const WHITE: Color = [255; 4];
const ACCENT: Color = [80, 207, 183, 255];

fn rgba(color: Color) -> u32 {
    u32::from_le_bytes(color)
}

#[derive(Debug)]
pub enum Action {
    BeginMove,
    Move(BTreeSet<Id>, Point),
    EndMove,
    Connect { input: Port, output: Port },
    Disconnect(Port),
    Delete(BTreeSet<Id>),
    Inspect(Id),
}

enum Gesture {
    None,
    Pan,
    Move,
    Select { start: Point, base: BTreeSet<Id> },
    Link { port: Port, output: bool },
}

pub struct GraphEditor {
    pub selected: BTreeSet<Id>,
    pub insert_position: Point,
    pan: Point,
    zoom: f32,
    gesture: Gesture,
}

pub struct Canvas<'a> {
    pub graph: &'a Graph,
    pub definitions: &'a [Definition],
    pub boundary: Option<&'a Composite>,
    pub previews: &'a BTreeMap<Id, TextureId>,
    pub output: Option<&'a Port>,
    pub editable: bool,
}

#[derive(Default)]
pub struct Interaction {
    pub actions: Vec<Action>,
    pub search: bool,
}

impl Default for GraphEditor {
    fn default() -> Self {
        Self {
            selected: BTreeSet::new(),
            insert_position: [36.0, 38.0],
            pan: [18.0, 14.0],
            zoom: 1.0,
            gesture: Gesture::None,
        }
    }
}

struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    fn from_corners(a: Point, b: Point) -> Self {
        Self {
            min: [a[0].min(b[0]), a[1].min(b[1])],
            max: [a[0].max(b[0]), a[1].max(b[1])],
        }
    }
    fn contains(&self, p: Point) -> bool {
        (0..2).all(|i| self.min[i] <= p[i] && p[i] <= self.max[i])
    }
    fn overlaps(&self, other: &Self) -> bool {
        (0..2).all(|i| self.min[i] <= other.max[i] && other.min[i] <= self.max[i])
    }
}

struct Card<'a> {
    node: &'a Node,
    rect: Bounds,
    ins: Vec<(String, Point, bool)>,
    outs: Vec<(String, Point)>,
}

fn plus(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}
fn minus(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn scale(p: Point, z: f32) -> Point {
    [p[0] * z, p[1] * z]
}

impl GraphEditor {
    pub fn draw(&mut self, ui: &Ui, canvas: Canvas<'_>) -> Interaction {
        let mut result = Interaction::default();
        self.selected
            .retain(|id| canvas.graph.nodes.contains_key(id));
        ui.child_window("Canvas")
            .flags(WindowFlags::NO_SCROLLBAR | WindowFlags::NO_SCROLL_WITH_MOUSE)
            .build(ui, || {
                let min = ui.cursor_screen_pos();
                let avail = ui.content_region_avail();
                if avail[0] < 2.0 || avail[1] < 2.0 {
                    return;
                }
                let rect = Bounds {
                    min,
                    max: plus(min, avail),
                };
                let mouse = ui.mouse_pos();
                let hovered = ui.is_window_hovered() && rect.contains(mouse);
                let state = ui.io();
                let delta = state.mouse_delta();
                if hovered && state.mouse_wheel() != 0.0 && matches!(self.gesture, Gesture::None) {
                    let point = scale(minus(mouse, plus(min, self.pan)), 1.0 / self.zoom);
                    self.zoom = (self.zoom * 1.14f32.powf(state.mouse_wheel())).clamp(0.35, 2.4);
                    self.pan = minus(minus(mouse, min), scale(point, self.zoom));
                }
                if hovered
                    && ui.is_mouse_clicked(MouseButton::Middle)
                    && matches!(self.gesture, Gesture::None)
                {
                    self.gesture = Gesture::Pan;
                }
                if matches!(self.gesture, Gesture::Pan) {
                    if ui.is_mouse_down(MouseButton::Middle) {
                        self.pan = plus(self.pan, delta);
                    } else {
                        self.gesture = Gesture::None;
                    }
                }
                let origin = plus(min, self.pan);
                let cards: Vec<_> = canvas
                    .graph
                    .nodes
                    .values()
                    .map(|n| card(n, origin, self.zoom, &canvas))
                    .collect();
                let covered = cards.iter().rev().find(|c| c.rect.contains(mouse));
                let hit_range = (8.0 * self.zoom).clamp(5.0, 12.0);
                let near = |p| {
                    let d = minus(mouse, p);
                    d[0].hypot(d[1]) <= hit_range
                };
                let pin = cards.iter().rev().find_map(|c| {
                    if covered.is_some_and(|top| top.node.id != c.node.id) {
                        return None;
                    }
                    c.outs
                        .iter()
                        .find(|(_, p)| near(*p))
                        .map(|(name, _)| (Port::new(c.node.id, name), true))
                        .or_else(|| {
                            c.ins
                                .iter()
                                .find(|(_, p, reserved)| !reserved && near(*p))
                                .map(|(name, _, _)| (Port::new(c.node.id, name), false))
                        })
                });
                if hovered
                    && ui.is_mouse_clicked(MouseButton::Left)
                    && matches!(self.gesture, Gesture::None)
                {
                    ui.set_window_focus(None);
                    if let Some((port, output)) = pin.clone().filter(|_| canvas.editable) {
                        self.gesture = Gesture::Link { port, output };
                    } else if let Some(c) = covered {
                        let id = c.node.id;
                        if state.key_ctrl() || state.key_shift() {
                            if !self.selected.insert(id) {
                                self.selected.remove(&id);
                            }
                        } else if !self.selected.contains(&id) {
                            self.selected = BTreeSet::from([id]);
                        }
                        if ui.is_mouse_double_clicked(MouseButton::Left)
                            && c.node.composite(canvas.definitions).is_some()
                        {
                            result.actions.push(Action::Inspect(id));
                        } else if canvas.editable && self.selected.contains(&id) {
                            result.actions.push(Action::BeginMove);
                            self.gesture = Gesture::Move;
                        }
                    } else {
                        if !state.key_shift() {
                            self.selected.clear();
                        }
                        self.gesture = Gesture::Select {
                            start: mouse,
                            base: self.selected.clone(),
                        };
                    }
                }
                if let Gesture::Select { start, base } = &self.gesture
                    && (ui.is_mouse_down(MouseButton::Left)
                        || ui.is_mouse_released(MouseButton::Left))
                {
                    let area = Bounds::from_corners(*start, mouse);
                    self.selected.clone_from(base);
                    self.selected.extend(
                        cards
                            .iter()
                            .filter(|c| area.overlaps(&c.rect))
                            .map(|c| c.node.id),
                    );
                }
                if matches!(self.gesture, Gesture::Move)
                    && ui.is_mouse_down(MouseButton::Left)
                    && delta != [0.0; 2]
                    && !result
                        .actions
                        .iter()
                        .any(|a| matches!(a, Action::BeginMove))
                {
                    result.actions.push(Action::Move(
                        self.selected.clone(),
                        scale(delta, 1.0 / self.zoom),
                    ));
                }
                if !ui.is_mouse_down(MouseButton::Left) {
                    match std::mem::replace(&mut self.gesture, Gesture::None) {
                        Gesture::Move => result.actions.push(Action::EndMove),
                        Gesture::Link { port, output }
                            if hovered && ui.is_mouse_released(MouseButton::Left) =>
                        {
                            if let Some((other, side)) = &pin
                                && *side != output
                            {
                                let (input, output) = if output {
                                    (other.clone(), port)
                                } else {
                                    (port, other.clone())
                                };
                                result.actions.push(Action::Connect { input, output });
                            }
                        }
                        pan @ Gesture::Pan => self.gesture = pan,
                        _ => {}
                    }
                }
                if canvas.editable
                    && hovered
                    && ui.is_mouse_clicked(MouseButton::Right)
                    && matches!(self.gesture, Gesture::None)
                {
                    if let Some((input, false)) = pin
                        .clone()
                        .filter(|(p, _)| canvas.graph.nodes[&p.node].inputs.contains_key(&p.port))
                    {
                        result.actions.push(Action::Disconnect(input));
                    } else {
                        result.search = true;
                    }
                }
                if canvas.editable
                    && (hovered || ui.is_window_focused())
                    && !state.want_text_input()
                    && matches!(self.gesture, Gesture::None)
                {
                    if ui.is_key_pressed_with_repeat(Key::Tab, false) {
                        result.search = true;
                    }
                    if ui.is_key_pressed_with_repeat(Key::Delete, false)
                        && !self.selected.is_empty()
                    {
                        result.actions.push(Action::Delete(self.selected.clone()));
                    }
                }
                if result.search {
                    let anchor = if hovered {
                        mouse
                    } else {
                        plus(min, scale(avail, 0.5))
                    };
                    self.insert_position = scale(minus(anchor, origin), 1.0 / self.zoom);
                }
                let draw = ui.get_window_draw_list();
                {
                    let _clip = draw.push_clip_rect(rect.min, rect.max, true);
                    grid(&draw, &rect, origin, self.zoom);
                    let ports: BTreeMap<_, _> = cards
                        .iter()
                        .flat_map(|c| {
                            c.outs
                                .iter()
                                .map(|(name, p)| (Port::new(c.node.id, name), *p))
                        })
                        .collect();
                    for c in &cards {
                        for (name, p, _) in &c.ins {
                            if let Some(src) = c.node.inputs.get(name)
                                && let Some(source) = ports
                                    .get(src)
                                    .or_else(|| ports.get(&Port::new(src.node, "out")))
                            {
                                link(&draw, *source, *p, self.zoom);
                            }
                        }
                    }
                    for c in &cards {
                        if c.rect.overlaps(&rect) {
                            draw_card(
                                &draw,
                                c,
                                self.zoom,
                                &canvas,
                                self.selected.contains(&c.node.id),
                                pin.as_ref(),
                            );
                        }
                    }
                    match &self.gesture {
                        Gesture::Link { port, output } => {
                            let p = if *output {
                                ports.get(port).copied()
                            } else {
                                cards.iter().find(|c| c.node.id == port.node).and_then(|c| {
                                    c.ins
                                        .iter()
                                        .find(|(n, _, _)| *n == port.port)
                                        .map(|(_, p, _)| *p)
                                })
                            };
                            if let Some(p) = p {
                                if *output {
                                    link(&draw, p, mouse, self.zoom);
                                } else {
                                    link(&draw, mouse, p, self.zoom);
                                }
                            }
                        }
                        Gesture::Select { start, .. } => {
                            let area = Bounds::from_corners(*start, mouse);
                            draw.add_rect(area.min, area.max, rgba([80, 207, 183, 48]))
                                .filled(true)
                                .build();
                            draw.add_rect(area.min, area.max, rgba(ACCENT)).build();
                        }
                        _ => {}
                    }
                }
            });
        result
    }
}

fn card<'a>(node: &'a Node, origin: Point, zoom: f32, canvas: &Canvas<'a>) -> Card<'a> {
    let reserved: BTreeSet<_> = canvas
        .boundary
        .into_iter()
        .flat_map(|b| b.inputs.values().flatten())
        .filter(|p| p.node == node.id)
        .map(|p| p.port.clone())
        .collect();
    let ins =
        node.input_names_with_reserved(canvas.definitions, reserved.iter().map(String::as_str));
    let outs = node.output_names(canvas.definitions);
    let left = plus(origin, scale(node.position, zoom));
    let width = 168.0 * zoom;
    let height = (44.0 + (ins.len().max(outs.len()).max(6) * 18) as f32) * zoom;
    let rect = Bounds {
        min: left,
        max: plus(left, [width, height]),
    };
    let y = |i| left[1] + (42.0 + i as f32 * 18.0) * zoom;
    let ins = ins
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let locked = reserved.contains(&name);
            (name, [left[0], y(i)], locked)
        })
        .collect();
    let outs = outs
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, [rect.max[0], y(i)]))
        .collect();
    Card {
        node,
        rect,
        ins,
        outs,
    }
}

fn draw_card(
    draw: &DrawListMut<'_>,
    c: &Card<'_>,
    z: f32,
    canvas: &Canvas<'_>,
    selected: bool,
    hovered: Option<&(Port, bool)>,
) {
    let Bounds { min, max } = c.rect;
    let off = |x, y| plus(min, [x * z, y * z]);
    let active = canvas.output.is_some_and(|p| p.node == c.node.id);
    let header = if active {
        [33, 99, 83, 255]
    } else if c.node.composite(canvas.definitions).is_some() {
        [76, 59, 104, 255]
    } else {
        [46, 61, 82, 255]
    };
    draw.add_rect(
        plus(min, [3.0, 4.0]),
        plus(max, [3.0, 4.0]),
        rgba([5, 8, 13, 144]),
    )
    .rounding(7.0 * z)
    .filled(true)
    .build();
    draw.add_rect(min, max, rgba([27, 35, 47, 255]))
        .rounding(7.0 * z)
        .filled(true)
        .build();
    draw.add_rect(min, off(168.0, 27.0), rgba(header))
        .rounding(7.0 * z)
        .filled(true)
        .build();
    draw.add_rect(
        min,
        max,
        rgba(if selected || active {
            ACCENT
        } else {
            [64, 81, 102, 255]
        }),
    )
    .rounding(7.0 * z)
    .thickness(if selected { 2.0 } else { 1.0 })
    .build();
    if z >= 0.55 {
        let _clip = draw.push_clip_rect(off(5.0, 2.0), off(163.0, 26.0), true);
        draw.add_text(off(8.0, 6.0), rgba(WHITE), c.node.title(canvas.definitions));
    }
    let x = if c.ins.is_empty() { 38.0 } else { 60.0 };
    let size = if c.ins.is_empty() { 92.0 } else { 81.0 };
    for row in 0..8 {
        for col in 0..8 {
            let unit = size / 8.0;
            let x = x + col as f32 * unit;
            let y = 44.0 + row as f32 * unit;
            draw.add_rect(
                off(x, y),
                off(x + unit, y + unit),
                rgba(if (row + col) % 2 == 0 {
                    [46, 55, 67, 255]
                } else {
                    [68, 79, 91, 255]
                }),
            )
            .filled(true)
            .build();
        }
    }
    if let Some(&tex) = canvas.previews.get(&c.node.id) {
        draw.add_image(
            tex,
            off(x, 44.0),
            off(x + size, 44.0 + size),
            [0.0, 1.0],
            [1.0, 0.0],
            rgba(WHITE),
        );
    }
    for (name, p, reserved) in &c.ins {
        let linked = c.node.inputs.contains_key(name) || *reserved;
        paint_pin(
            draw,
            *p,
            z,
            hovered.is_some_and(|(pin, out)| !*out && pin.node == c.node.id && pin.port == *name),
            linked,
            *reserved,
        );
        if z >= 0.8 {
            let _clip = draw.push_clip_rect(off(6.0, 30.0), off(59.0, (max[1] - min[1]) / z), true);
            draw.add_text(plus(*p, [8.0 * z, -6.0]), rgba([189, 204, 217, 255]), name);
        }
    }
    for (name, p) in &c.outs {
        let is_output = canvas
            .output
            .is_some_and(|port| port.node == c.node.id && port.port == *name);
        paint_pin(
            draw,
            *p,
            z,
            hovered.is_some_and(|(pin, out)| *out && pin.node == c.node.id && pin.port == *name),
            true,
            is_output,
        );
        if z >= 0.8 && name != "out" {
            let _clip = draw.push_clip_rect(off(104.0, 28.0), max, true);
            draw.add_text(
                plus(*p, [-48.0 * z, -7.0]),
                rgba([221, 231, 242, 255]),
                name,
            );
        }
    }
}

fn paint_pin(draw: &DrawListMut<'_>, p: Point, z: f32, hot: bool, connected: bool, boundary: bool) {
    let r = (5.0 * z).clamp(3.0, 10.0);
    draw.add_circle(p, r + 1.5, rgba([16, 24, 33, 255]))
        .filled(true)
        .build();
    draw.add_circle(
        p,
        r,
        rgba(if hot {
            WHITE
        } else if boundary {
            ACCENT
        } else if connected {
            LINK
        } else {
            [104, 126, 150, 255]
        }),
    )
    .filled(true)
    .build();
}

fn link(draw: &DrawListMut<'_>, a: Point, b: Point, z: f32) {
    let d = ((b[0] - a[0]).abs() * 0.5).clamp(35.0 * z, 165.0 * z);
    draw.add_bezier_curve(a, plus(a, [d, 0.0]), plus(b, [-d, 0.0]), b, rgba(LINK))
        .thickness((2.3 * z).max(1.0))
        .build();
}

fn grid(draw: &DrawListMut<'_>, area: &Bounds, origin: Point, z: f32) {
    draw.add_rect(area.min, area.max, rgba([17, 23, 32, 255]))
        .filled(true)
        .build();
    for (step, color) in [
        (24.0 * z, [31, 42, 55, 255]),
        (120.0 * z, [43, 56, 70, 255]),
    ] {
        if step < 12.0 {
            continue;
        }
        for axis in 0..2 {
            let mut value = area.min[axis] + (origin[axis] - area.min[axis]).rem_euclid(step);
            while value < area.max[axis] {
                let (mut a, mut b) = (area.min, area.max);
                a[axis] = value;
                b[axis] = value;
                draw.add_line(a, b, rgba(color)).build();
                value += step;
            }
        }
    }
}
