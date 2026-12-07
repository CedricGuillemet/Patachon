use dear_imgui_rs::{
    DrawListMut, Key, MouseButton, TextureId, Ui, WindowFlags, WindowHoveredFlags,
};
use patachon_core::{
    Composite, Definition, Graph, Id, Node, PREVIEW_INSET, PREVIEW_SIZE, PREVIEW_TOP, Port, bezier,
    card_size, curve,
};
use std::collections::{BTreeMap, BTreeSet};

type Point = [f32; 2];
type Color = [u8; 4];
const LINK: Color = [94, 195, 233, 255];
const WHITE: Color = [255; 4];
const ACCENT: Color = [80, 207, 183, 255];

const LAYER_VERTICES: usize = 40_000;
const LINK_SEGMENTS: usize = 48;
const LINK_VERTICES: usize = 4 * (LINK_SEGMENTS + 1) + 64;

enum Op {
    Grid,
    Rug(usize),
    Edge(usize),
    Card(usize),
    Overlay,
}

fn rgba(color: Color) -> u32 {
    u32::from_le_bytes(color)
}

#[derive(Debug)]
pub enum Action {
    BeginMove,
    Move(BTreeSet<Id>, Point),
    EndMove,
    Connect { input: Port, output: Port },
    Rewire { from: Port, to: Option<Port> },
    Disconnect(Port),
    Delete(BTreeSet<Id>),
    Inspect(Id),
    EditRug(Id),
    MoveRug { id: Id, delta: Point, resize: bool },
    DeleteRug(Id),
}

enum Gesture {
    None,
    Pan,
    Minimap(Minimap),
    Move,
    Rug {
        id: Id,
        resize: bool,
    },
    Select {
        start: Point,
        base: BTreeSet<Id>,
    },
    Link {
        port: Port,
        output: bool,
    },
    Rewire {
        input: Port,
        output: Port,
        dragged: bool,
    },
}

pub struct GraphEditor {
    pub selected: BTreeSet<Id>,
    selected_link: Option<Port>,
    selected_rug: Option<Id>,
    pub insert_position: Point,
    pan: Point,
    zoom: f32,
    gesture: Gesture,
    frame: Option<(f32, Point, f32)>,
    pub frame_requested: bool,
    last_avail: Point,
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
    pub drop: Option<(usize, Point, Option<Port>)>,
}

impl Default for GraphEditor {
    fn default() -> Self {
        Self {
            selected: BTreeSet::new(),
            selected_link: None,
            selected_rug: None,
            insert_position: [36.0, 38.0],
            pan: [18.0, 14.0],
            zoom: 1.0,
            gesture: Gesture::None,
            frame: None,
            frame_requested: false,
            last_avail: [0.0, 0.0],
        }
    }
}

#[derive(Clone, Copy)]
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
    pub fn animating(&self) -> bool {
        self.frame.is_some() || self.frame_requested
    }
    pub fn draw(&mut self, ui: &Ui, canvas: Canvas<'_>) -> Interaction {
        let mut result = Interaction::default();
        self.selected
            .retain(|id| canvas.graph.nodes.contains_key(id));
        self.selected_rug = self
            .selected_rug
            .filter(|id| canvas.graph.rugs.contains_key(id));
        self.selected_link = self.selected_link.take().filter(|p| {
            canvas
                .graph
                .nodes
                .get(&p.node)
                .is_some_and(|node| node.inputs.contains_key(&p.port))
        });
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
                let map = match self.gesture {
                    Gesture::Minimap(map) => Some(map),
                    _ => Minimap::new(&canvas, &rect, self.pan, self.zoom),
                };
                let in_map = map.as_ref().is_some_and(|map| map.rect.contains(mouse));
                let hovered = ui.is_window_hovered() && rect.contains(mouse) && !in_map;
                let state = ui.io();
                // Dock layout can resize the canvas during the first frames, so a requested
                // frame waits until the canvas size has stopped changing.
                let settled = std::mem::replace(&mut self.last_avail, avail) == avail;
                if ((settled && std::mem::take(&mut self.frame_requested))
                    || ((hovered || ui.is_window_focused())
                        && !state.want_text_input()
                        && ui.is_key_pressed_with_repeat(Key::F, false)))
                    && let Some([x, y, right, bottom]) =
                        patachon_core::bounds(canvas.graph, canvas.definitions, canvas.boundary)
                {
                    let zoom = ((avail[0] - 64.0).max(1.0) / (right - x))
                        .min((avail[1] - 64.0).max(1.0) / (bottom - y))
                        .clamp(0.025, 2.4);
                    let center = [(x + right) * 0.5, (y + bottom) * 0.5];
                    self.frame = Some((0.24, minus(scale(avail, 0.5), scale(center, zoom)), zoom));
                }
                if let Some((remaining, target, zoom)) = self.frame {
                    let dt = state.delta_time().clamp(0.001, 0.05);
                    let t = 1.0 - (1.0 - dt / remaining).max(0.0).powi(3);
                    self.pan = plus(self.pan, scale(minus(target, self.pan), t));
                    self.zoom += (zoom - self.zoom) * t;
                    self.frame = (remaining > dt).then_some((remaining - dt, target, zoom));
                }
                let delta = state.mouse_delta();
                if let Some(map) = map
                    && in_map
                    && ui.is_window_hovered()
                    && ui.is_mouse_clicked(MouseButton::Left)
                    && matches!(self.gesture, Gesture::None)
                {
                    self.gesture = Gesture::Minimap(map);
                }
                if let Gesture::Minimap(map) = self.gesture {
                    if ui.is_mouse_down(MouseButton::Left) {
                        self.pan = minus(scale(avail, 0.5), scale(map.world(mouse), self.zoom));
                    } else {
                        self.gesture = Gesture::None;
                    }
                }
                if hovered && state.mouse_wheel() != 0.0 && matches!(self.gesture, Gesture::None) {
                    let point = scale(minus(mouse, plus(min, self.pan)), 1.0 / self.zoom);
                    self.zoom = (self.zoom * 1.14f32.powf(state.mouse_wheel())).clamp(0.025, 2.4);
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
                let rugs: Vec<_> = canvas.graph.rugs.iter().map(|(&id, rug)| {
                    let min = plus(origin, scale(rug.position, self.zoom));
                    let max = plus(min, scale(rug.size, self.zoom));
                    (id, rug, Bounds { min, max })
                }).collect();
                let hit_rug = rugs.iter().rev().find(|(_, _, bounds)| bounds.contains(mouse));
                let ports: BTreeMap<_, _> = cards
                    .iter()
                    .flat_map(|c| {
                        c.outs
                            .iter()
                            .map(|(name, p)| (Port::new(c.node.id, name), *p))
                    })
                    .collect();
                let edges: Vec<_> = cards
                    .iter()
                    .flat_map(|c| {
                        let ports = &ports;
                        c.ins.iter().filter_map(move |(name, p, _)| {
                            let source = c.node.inputs.get(name)?;
                            let a = *ports
                                .get(source)
                                .or_else(|| ports.get(&Port::new(source.node, "out")))?;
                            Some((Port::new(c.node.id, name), a, *p))
                        })
                    })
                    .collect();
                let hit_link = covered.is_none().then(|| {
                    edges.iter().filter_map(|(dest, a, b)| {
                        let distance = edge_distance(mouse, curve(*a, *b, self.zoom));
                        (distance < 9.0).then_some((dest, distance))
                    }).min_by(|a,b| a.1.total_cmp(&b.1)).map(|(p,_)| p.clone())
                }).flatten();
                ui.invisible_button("##palette-drop", avail);
                let mut drop_link = None;
                if rect.contains(mouse)
                    && !in_map
                    && canvas.editable
                    && let Some(target) = ui.drag_drop_target()
                {
                    let dropped = target.accept_payload::<usize, _>(
                        "PATA_NODE",
                        dear_imgui_rs::DragDropTargetFlags::BEFORE_DELIVERY,
                    );
                    if let Some(Ok(payload)) = dropped {
                        drop_link.clone_from(&hit_link);
                        if payload.delivery {
                            let world = scale(minus(mouse, origin), 1.0 / self.zoom);
                            result.drop = Some((payload.data, world, drop_link.clone()));
                        }
                    }
                }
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
                    self.selected_rug = None;
                    if let Some((port, output)) = pin.clone().filter(|_| canvas.editable) {
                        self.selected_link = None;
                        self.gesture = match canvas.graph.nodes[&port.node].inputs.get(&port.port) {
                            Some(source) if !output => Gesture::Rewire {
                                input: port, output: source.clone(), dragged: false,
                            },
                            _ => Gesture::Link { port, output },
                        };
                    } else if let Some(c) = covered {
                        self.selected_link = None;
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
                    } else if let Some(link) = hit_link.clone() {
                        self.selected.clear();
                        self.selected_link = Some(link);
                    } else if let Some(&(id, _, bounds)) = hit_rug
                        && !state.key_shift() && !state.key_ctrl()
                    {
                        self.selected.clear();
                        self.selected_link = None;
                        self.selected_rug = Some(id);
                        if ui.is_mouse_double_clicked(MouseButton::Left) {
                            result.actions.push(Action::EditRug(id));
                        } else if canvas.editable {
                            let resize = minus(bounds.max, mouse).iter().all(|d| *d <= 16.0);
                            result.actions.push(Action::BeginMove);
                            self.gesture = Gesture::Rug { id, resize };
                        }
                    } else {
                        self.selected_link = None;
                        if !state.key_shift() {
                            self.selected.clear();
                        }
                        self.gesture = Gesture::Select {
                            start: mouse,
                            base: self.selected.clone(),
                        };
                    }
                }
                if let Gesture::Rug { id, resize } = self.gesture
                    && ui.is_mouse_down(MouseButton::Left)
                    && delta != [0.0; 2]
                    && !result.actions.iter().any(|a| matches!(a, Action::BeginMove))
                {
                    result.actions.push(Action::MoveRug { id, resize, delta: scale(delta, 1.0 / self.zoom) });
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
                if let Gesture::Rewire { dragged, .. } = &mut self.gesture {
                    *dragged |= ui.mouse_drag_delta(MouseButton::Left) != [0.0; 2];
                }
                if !ui.is_mouse_down(MouseButton::Left) {
                    let over_canvas = rect.contains(mouse)
                        && !in_map
                        && ui.is_window_hovered_with_flags(
                            WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM,
                        );
                    match std::mem::replace(&mut self.gesture, Gesture::None) {
                        Gesture::Move | Gesture::Rug { .. } => result.actions.push(Action::EndMove),
                        Gesture::Rewire { input, dragged: true, .. }
                            if ui.is_mouse_released(MouseButton::Left) =>
                        {
                            let to = pin.clone().filter(|(_, out)| over_canvas && !out).map(|(p, _)| p);
                            result.actions.push(Action::Rewire { from: input, to });
                        }
                        Gesture::Link { port, output }
                            if over_canvas && ui.is_mouse_released(MouseButton::Left) =>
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
                    } else if let Some(input) = hit_link.clone() {
                        self.selected.clear();
                        self.selected_link = Some(input);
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
                    if ui.is_key_pressed_with_repeat(Key::Delete, false) {
                        if let Some(link) = self.selected_link.take() {
                            result.actions.push(Action::Disconnect(link));
                        } else if !self.selected.is_empty() {
                            result.actions.push(Action::Delete(self.selected.clone()));
                        } else if let Some(id) = self.selected_rug.take() {
                            result.actions.push(Action::DeleteRug(id));
                        }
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
                // WebGL renders with 16-bit indices, so a single draw list must stay under
                // 65,536 vertices. Paint ops are split into overlay layers (child windows that
                // render after the canvas, in order) using conservative vertex estimates.
                let mut ops = vec![(Op::Grid, 4_000)];
                for (i, (_, rug, bounds)) in rugs.iter().enumerate() {
                    if bounds.overlaps(&rect) {
                        ops.push((Op::Rug(i), 400 + 4 * rug.markdown.len()));
                    }
                }
                for (i, (dest, a, b)) in edges.iter().enumerate() {
                    let hidden = matches!(&self.gesture, Gesture::Rewire { input, dragged: true, .. } if input == dest);
                    let [p0, p1, p2, p3] = curve(*a, *b, self.zoom);
                    let mut area = Bounds::from_corners(p0, p3);
                    for p in [p1, p2] {
                        area = Bounds::from_corners(
                            [area.min[0].min(p[0]), area.min[1].min(p[1])],
                            [area.max[0].max(p[0]), area.max[1].max(p[1])],
                        );
                    }
                    if !hidden && area.overlaps(&rect) {
                        ops.push((Op::Edge(i), LINK_VERTICES));
                    }
                }
                for (i, c) in cards.iter().enumerate() {
                    if c.rect.overlaps(&rect) {
                        let text: usize = c.node.title(canvas.definitions).len()
                            + c.ins.iter().map(|(n, _, _)| n.len()).sum::<usize>()
                            + c.outs.iter().map(|(n, _)| n.len()).sum::<usize>();
                        let pins = c.ins.len() + c.outs.len();
                        ops.push((Op::Card(i), 1_500 + 200 * pins + 4 * text));
                    }
                }
                ops.push((Op::Overlay, 3_000 + 8 * canvas.graph.nodes.len()));
                let mut layers: Vec<Vec<Op>> = vec![Vec::new()];
                let mut used = 0;
                for (op, cost) in ops {
                    if used + cost > LAYER_VERTICES && !layers.last().is_some_and(Vec::is_empty) {
                        layers.push(Vec::new());
                        used = 0;
                    }
                    used += cost;
                    layers.last_mut().unwrap().push(op);
                }
                let paint = |draw: &DrawListMut<'_>, op: &Op| match *op {
                    Op::Grid => grid(draw, &rect, origin, self.zoom),
                    Op::Rug(i) => {
                        let (id, rug, bounds) = rugs[i];
                        draw.add_rect(bounds.min, bounds.max, 0xFF302B27u32).rounding(5.0).filled(true).build();
                        let selected = self.selected_rug == Some(id);
                        let shade = if selected { rgba(ACCENT) } else { 0xFF63574Eu32 };
                        draw.add_rect(bounds.min, bounds.max, shade).rounding(5.0).build();
                        crate::rug::text(ui, draw, bounds.min, bounds.max, self.zoom, &rug.markdown);
                        if canvas.editable && self.zoom > 0.35 {
                            let [x, y] = bounds.max;
                            draw.add_line([x - 13.0, y - 3.0], [x - 3.0, y - 13.0], shade).build();
                            draw.add_line([x - 8.0, y - 3.0], [x - 3.0, y - 8.0], shade).build();
                        }
                    }
                    Op::Edge(i) => {
                        let (dest, a, b) = &edges[i];
                        link(draw, *a, *b, self.zoom, drop_link.as_ref() == Some(dest) || self.selected_link.as_ref() == Some(dest));
                    }
                    Op::Card(i) => {
                        let c = &cards[i];
                        draw_card(
                            draw,
                            c,
                            self.zoom,
                            &canvas,
                            self.selected.contains(&c.node.id),
                            pin.as_ref(),
                        );
                    }
                    Op::Overlay => {
                        match &self.gesture {
                            Gesture::Rewire { output, dragged: true, .. } => {
                                if let Some(&p) = ports.get(output) {
                                    link(draw, p, mouse, self.zoom, false);
                                }
                            }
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
                                        link(draw, p, mouse, self.zoom, false);
                                    } else {
                                        link(draw, mouse, p, self.zoom, false);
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
                        if let Some(map) = &map {
                            map.draw(draw, &canvas, self.pan, self.zoom, avail);
                        }
                    }
                };
                for (n, layer) in layers.iter().enumerate() {
                    let run = || {
                        let draw = ui.get_window_draw_list();
                        let _clip = draw.push_clip_rect(rect.min, rect.max, true);
                        for op in layer {
                            paint(&draw, op);
                        }
                    };
                    if n == 0 {
                        run();
                    } else {
                        ui.set_cursor_screen_pos(rect.min);
                        ui.child_window(format!("##layer{n}"))
                            .size(avail)
                            .flags(
                                WindowFlags::NO_INPUTS
                                    | WindowFlags::NO_BACKGROUND
                                    | WindowFlags::NO_DECORATION
                                    | WindowFlags::NO_NAV
                                    | WindowFlags::NO_SAVED_SETTINGS
                                    | WindowFlags::NO_SCROLL_WITH_MOUSE,
                            )
                            .build(ui, run);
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
    let [width, height] = scale(card_size(node, canvas.definitions, canvas.boundary), zoom);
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
    let x = PREVIEW_INSET;
    let size = PREVIEW_SIZE;
    draw.add_rect(
        off(x, PREVIEW_TOP),
        off(x + size, PREVIEW_TOP + size),
        rgba([46, 55, 67, 255]),
    )
    .filled(true)
    .build();
    let unit = size / 8.0;
    for row in 0..8 {
        for col in ((row + 1) % 2..8).step_by(2) {
            let x = x + col as f32 * unit;
            let y = PREVIEW_TOP + row as f32 * unit;
            draw.add_rect(off(x, y), off(x + unit, y + unit), rgba([68, 79, 91, 255]))
                .filled(true)
                .build();
        }
    }
    if let Some(&tex) = canvas.previews.get(&c.node.id) {
        draw.add_image(
            tex,
            off(x, PREVIEW_TOP),
            off(x + size, PREVIEW_TOP + size),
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

fn link(draw: &DrawListMut<'_>, a: Point, b: Point, z: f32, highlighted: bool) {
    let [a, c, d, b] = curve(a, b, z);
    let (color, width) = if highlighted {
        ([255, 202, 87, 255], (4.0 * z).max(2.0))
    } else {
        (LINK, (2.3 * z).max(1.0))
    };
    let length = [a, c, d, b].windows(2).map(|w| {
        let v = minus(w[1], w[0]);
        (v[0] * v[0] + v[1] * v[1]).sqrt()
    }).sum::<f32>();
    let segments = ((length / 10.0) as usize).clamp(8, LINK_SEGMENTS);
    draw.add_bezier_curve(a, c, d, b, rgba(color))
        .thickness(width)
        .num_segments(std::num::NonZeroUsize::new(segments).unwrap())
        .build();
}

fn edge_distance(point: Point, controls: [Point; 4]) -> f32 {
    let mut previous = controls[0];
    let mut best = f32::INFINITY;
    for i in 1..=24 {
        let next = bezier(controls, i as f32 / 24.0);
        let v = minus(next, previous);
        let d = minus(point, previous);
        let t =
            ((d[0] * v[0] + d[1] * v[1]) / (v[0] * v[0] + v[1] * v[1]).max(0.001)).clamp(0.0, 1.0);
        let d = minus(d, scale(v, t));
        best = best.min(d[0].hypot(d[1]));
        previous = next;
    }
    best
}

#[derive(Clone, Copy)]
struct Minimap {
    rect: Bounds,
    min: Point,
    drawn: Point,
    factor: f32,
}
impl Minimap {
    fn new(canvas: &Canvas<'_>, rect: &Bounds, pan: Point, zoom: f32) -> Option<Self> {
        if rect.max[0] - rect.min[0] < 235.0 || rect.max[1] - rect.min[1] < 160.0 {
            return None;
        }
        let [x, y, r, b] =
            patachon_core::bounds(canvas.graph, canvas.definitions, canvas.boundary)?;
        let start = scale(pan, -1.0 / zoom);
        let end = plus(start, scale(minus(rect.max, rect.min), 1.0 / zoom));
        let min = [x.min(start[0]) - 24.0, y.min(start[1]) - 24.0];
        let size = minus([r.max(end[0]) + 24.0, b.max(end[1]) + 24.0], min);
        let max = minus(rect.max, [11.0, 11.0]);
        let rect = Bounds {
            min: minus(max, [178.0, 110.0]),
            max,
        };
        let factor = (162.0 / size[0]).min(94.0 / size[1]);
        let drawn = plus(
            rect.min,
            scale(minus([178.0, 110.0], scale(size, factor)), 0.5),
        );
        Some(Self {
            rect,
            min,
            drawn,
            factor,
        })
    }
    fn world(&self, p: Point) -> Point {
        plus(self.min, scale(minus(p, self.drawn), 1.0 / self.factor))
    }
    fn map(&self, p: Point) -> Point {
        plus(self.drawn, scale(minus(p, self.min), self.factor))
    }
    fn draw(
        &self,
        draw: &DrawListMut<'_>,
        canvas: &Canvas<'_>,
        pan: Point,
        zoom: f32,
        avail: Point,
    ) {
        draw.add_rect(self.rect.min, self.rect.max, rgba([22, 32, 44, 245]))
            .filled(true)
            .rounding(4.0)
            .build();
        draw.add_rect(self.rect.min, self.rect.max, rgba([102, 125, 147, 255]))
            .rounding(4.0)
            .build();
        let _clip = draw.push_clip_rect(self.rect.min, self.rect.max, true);
        for node in canvas.graph.nodes.values() {
            let size = card_size(node, canvas.definitions, canvas.boundary);
            draw.add_rect(
                self.map(node.position),
                self.map(plus(node.position, size)),
                rgba([110, 142, 163, 255]),
            )
            .filled(true)
            .build();
        }
        let left = scale(pan, -1.0 / zoom);
        let right = plus(left, scale(avail, 1.0 / zoom));
        draw.add_rect(self.map(left), self.map(right), rgba(ACCENT))
            .thickness(1.5)
            .build();
    }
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
