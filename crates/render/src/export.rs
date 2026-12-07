//! Code export: records the GPU passes of material graphs and emits a tiny C runtime that
//! replays them with any current OpenGL 3.3 core context. The runtime is generic; the
//! generated `patachon.h` switches unused node shaders off through the C preprocessor and
//! names the indices of the generated textures.

use crate::Pipeline;
use glow::Texture as NativeTexture;
use patachon_core::{Evaluation, Material};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fmt::Write as _,
    path::{Path, PathBuf},
    rc::Rc,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Format {
    Byte,
    Half,
    Float,
}

impl Format {
    pub(crate) fn of(gl: u32) -> Self {
        match gl {
            glow::RGBA8 => Self::Byte,
            glow::RGBA32F => Self::Float,
            _ => Self::Half,
        }
    }
    fn code(self) -> u8 {
        match self {
            Self::Byte => 0,
            Self::Half => 1,
            Self::Float => 2,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct LogicalTexture {
    pub width: u32,
    pub height: u32,
    pub format: Format,
    /// RGBA8 pixels uploaded before replay (constants and image files); `None` for render targets.
    pub data: Option<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Draw {
        dest: usize,
        op: u8,
        mode: u8,
        mask: bool,
        p: [f32; 4],
        q: [f32; 4],
        sources: Vec<usize>,
    },
    Surface(Vec<[f32; 4]>),
    Channels(u8),
    Glsl {
        program: usize,
        dest: usize,
        inputs: [usize; 3],
    },
    Bounds {
        dest: usize,
        labels: usize,
    },
    Caustics {
        dest: usize,
        height: usize,
        point: bool,
        optical: [f32; 4],
        light: [f32; 4],
    },
    Clear {
        dest: usize,
        color: [f32; 4],
    },
}

impl Command {
    fn dest(&self) -> Option<usize> {
        match self {
            Self::Draw { dest, .. }
            | Self::Glsl { dest, .. }
            | Self::Bounds { dest, .. }
            | Self::Caustics { dest, .. }
            | Self::Clear { dest, .. } => Some(*dest),
            Self::Surface(_) | Self::Channels(_) => None,
        }
    }

    fn sources(&self) -> Vec<usize> {
        match self {
            Self::Draw { sources, .. } => sources.clone(),
            Self::Glsl { inputs, .. } => inputs.to_vec(),
            Self::Bounds { labels, .. } => vec![*labels],
            Self::Caustics { height, .. } => vec![*height],
            _ => Vec::new(),
        }
    }

    /// The flood-fill convergence probe discards unchanged pixels, so it does not fully
    /// overwrite its target.
    fn partial(&self) -> bool {
        matches!(self, Self::Draw { op: 52, mode: 2, .. })
    }

    fn remap(&self, textures: &[usize], programs: &[usize]) -> Self {
        let t = |id: &usize| textures[*id];
        match self {
            Self::Draw {
                dest,
                op,
                mode,
                mask,
                p,
                q,
                sources,
            } => Self::Draw {
                dest: t(dest),
                op: *op,
                mode: *mode,
                mask: *mask,
                p: *p,
                q: *q,
                sources: sources.iter().map(t).collect(),
            },
            Self::Glsl {
                program,
                dest,
                inputs,
            } => Self::Glsl {
                program: programs[*program],
                dest: t(dest),
                inputs: inputs.map(|id| textures[id]),
            },
            Self::Bounds { dest, labels } => Self::Bounds {
                dest: t(dest),
                labels: t(labels),
            },
            Self::Caustics {
                dest,
                height,
                point,
                optical,
                light,
            } => Self::Caustics {
                dest: t(dest),
                height: t(height),
                point: *point,
                optical: *optical,
                light: *light,
            },
            Self::Clear { dest, color } => Self::Clear {
                dest: t(dest),
                color: *color,
            },
            other => other.clone(),
        }
    }
}

/// GPU work of one graph evaluated from scratch.
pub struct Recording {
    pub size: u32,
    pub textures: Vec<LogicalTexture>,
    pub commands: Vec<Command>,
    pub programs: Vec<String>,
    /// Exported textures: the graph output first (empty name), then material maps.
    pub outputs: Vec<(String, usize)>,
    pub op_kinds: BTreeMap<u8, BTreeSet<String>>,
    /// Pipeline rendering of the graph output, top row first.
    pub reference: image::RgbaImage,
}

#[derive(Default)]
pub struct Recorder {
    ids: HashMap<NativeTexture, usize>,
    textures: Vec<LogicalTexture>,
    commands: Vec<Command>,
    programs: Vec<String>,
    units: [usize; 5],
    pub(crate) kind: String,
    op_kinds: BTreeMap<u8, BTreeSet<String>>,
    error: Option<String>,
}

impl Recorder {
    pub(crate) fn register(
        &mut self,
        name: NativeTexture,
        width: u32,
        height: u32,
        format: Format,
        data: Option<Vec<u8>>,
    ) {
        self.ids.insert(name, self.textures.len());
        self.textures.push(LogicalTexture {
            width,
            height,
            format,
            data,
        });
    }

    fn fail(&mut self, message: String) {
        self.error.get_or_insert(message);
    }

    fn id(&mut self, name: NativeTexture) -> usize {
        match self.ids.get(&name) {
            Some(&id) => id,
            None => {
                self.fail(format!("{}: reads an unrecorded texture", self.kind));
                0
            }
        }
    }

    fn target(&mut self, name: NativeTexture) -> usize {
        let id = self.id(name);
        if self.textures[id].data.is_some() {
            self.fail(format!("{}: writes to a constant texture", self.kind));
        }
        id
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &mut self,
        dest: NativeTexture,
        op: i32,
        mode: i32,
        mask: bool,
        p: [f32; 4],
        q: [f32; 4],
        sources: &[NativeTexture],
    ) {
        let dest = self.target(dest);
        let (Ok(op), Ok(mode)) = (u8::try_from(op), u8::try_from(mode)) else {
            self.fail(format!("{}: shader op {op} mode {mode} out of range", self.kind));
            return;
        };
        let mut ids: Vec<usize> = sources.iter().map(|&s| self.id(s)).collect();
        ids.truncate(5);
        for (unit, &id) in ids.iter().enumerate() {
            self.units[unit] = id;
        }
        if op == 10 {
            while ids.len() < 5 {
                ids.push(self.units[ids.len()]);
            }
        }
        self.op_kinds
            .entry(op)
            .or_default()
            .insert(self.kind.clone());
        self.commands.push(Command::Draw {
            dest,
            op,
            mode,
            mask,
            p,
            q,
            sources: ids,
        });
    }

    pub(crate) fn surface(&mut self, values: &[[f32; 4]]) {
        self.commands.push(Command::Surface(values.to_vec()));
    }

    pub(crate) fn bind(&mut self, unit: usize, texture: NativeTexture) {
        self.units[unit] = self.id(texture);
    }

    pub(crate) fn channels(&mut self, channels: i32) {
        self.commands.push(Command::Channels(channels as u8));
    }

    pub(crate) fn glsl(&mut self, source: &str, dest: NativeTexture, inputs: [NativeTexture; 3]) {
        let dest = self.target(dest);
        let inputs = inputs.map(|t| self.id(t));
        self.units[..3].copy_from_slice(&inputs);
        let program = match self.programs.iter().position(|p| p == source) {
            Some(index) => index,
            None => {
                self.programs.push(source.into());
                self.programs.len() - 1
            }
        };
        self.commands.push(Command::Glsl {
            program,
            dest,
            inputs,
        });
    }

    pub(crate) fn bounds(&mut self, dest: NativeTexture, labels: NativeTexture) {
        let dest = self.target(dest);
        let labels = self.id(labels);
        self.units[0] = labels;
        self.commands.push(Command::Bounds { dest, labels });
    }

    pub(crate) fn caustics(
        &mut self,
        dest: NativeTexture,
        height: NativeTexture,
        point: bool,
        optical: [f32; 4],
        light: [f32; 4],
    ) {
        let dest = self.target(dest);
        let height = self.id(height);
        self.units[0] = height;
        self.commands.push(Command::Caustics {
            dest,
            height,
            point,
            optical,
            light,
        });
    }

    pub(crate) fn clear(&mut self, dest: NativeTexture, color: [f32; 4]) {
        let dest = self.target(dest);
        self.commands.push(Command::Clear { dest, color });
    }

    pub(crate) fn finish(
        mut self,
        size: u32,
        outputs: Vec<(String, NativeTexture)>,
        reference: image::RgbaImage,
    ) -> Result<Recording, String> {
        let outputs = outputs
            .into_iter()
            .map(|(name, texture)| (name, self.id(texture)))
            .collect();
        if let Some(error) = self.error {
            return Err(error);
        }
        Ok(Recording {
            size,
            textures: self.textures,
            commands: self.commands,
            programs: self.programs,
            outputs,
            op_kinds: self.op_kinds,
            reference,
        })
    }
}

/// A texture of the exported array.
#[derive(Clone, Debug)]
pub struct ExportedTexture {
    pub define: String,
    pub graph: String,
    pub map: String,
    pub index: usize,
}

/// Command stream after dead-pass removal and texture slot assignment.
pub struct Compiled {
    pub bytes: Vec<u8>,
    pub programs: Vec<String>,
    pub textures: Vec<ExportedTexture>,
    pub ops: BTreeMap<u8, BTreeSet<String>>,
    pub bounds: bool,
    pub caustics: bool,
    pub slots: usize,
    pub commands: usize,
    pub dropped: usize,
    pub embedded_bytes: usize,
}

fn define_base(name: &str) -> String {
    let mut base: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();
    if base.is_empty() || base.starts_with(|c: char| c.is_ascii_digit()) {
        base.insert_str(0, "PTC_");
    }
    base
}

fn varint(out: &mut Vec<u8>, mut value: u32) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// Writes a presence bitmask per group of eight values followed by the non-zero values.
fn floats(out: &mut Vec<u8>, values: &[f32]) {
    for chunk in values.chunks(8) {
        let mask = chunk
            .iter()
            .enumerate()
            .filter(|(_, v)| v.to_bits() != 0)
            .fold(0u8, |mask, (i, _)| mask | 1 << i);
        out.push(mask);
        for v in chunk.iter().filter(|v| v.to_bits() != 0) {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
}

fn slot(index: usize) -> Result<u8, String> {
    u8::try_from(index).map_err(|_| "Export needs more than 255 texture slots".to_string())
}

pub fn compile(recordings: &[(String, Recording)]) -> Result<Compiled, String> {
    let mut textures: Vec<LogicalTexture> = Vec::new();
    let mut constants: HashMap<LogicalTexture, usize> = HashMap::new();
    let mut programs: Vec<String> = Vec::new();
    let mut commands = Vec::new();
    let mut outputs: Vec<(ExportedTexture, usize)> = Vec::new();
    let mut ops = BTreeMap::<u8, BTreeSet<String>>::new();
    let mut used_bases = BTreeSet::new();
    for (name, recording) in recordings {
        let map: Vec<usize> = recording
            .textures
            .iter()
            .map(|texture| {
                let mut add = || {
                    textures.push(texture.clone());
                    textures.len() - 1
                };
                if texture.data.is_some() {
                    *constants.entry(texture.clone()).or_insert_with(add)
                } else {
                    add()
                }
            })
            .collect();
        let program_map: Vec<usize> = recording
            .programs
            .iter()
            .map(|source| match programs.iter().position(|p| p == source) {
                Some(index) => index,
                None => {
                    programs.push(source.clone());
                    programs.len() - 1
                }
            })
            .collect();
        commands.extend(recording.commands.iter().map(|c| c.remap(&map, &program_map)));
        let mut base = define_base(name);
        let mut suffix = 2;
        while !used_bases.insert(base.clone()) {
            base = format!("{}_{suffix}", define_base(name));
            suffix += 1;
        }
        for (i, (map_name, id)) in recording.outputs.iter().enumerate() {
            outputs.push((
                ExportedTexture {
                    define: format!("{base}_TEXTURE{i}"),
                    graph: name.clone(),
                    map: map_name.clone(),
                    index: outputs.len(),
                },
                map[*id],
            ));
        }
        for (op, kinds) in &recording.op_kinds {
            ops.entry(*op).or_default().extend(kinds.iter().cloned());
        }
    }

    // Backward liveness: keep only the passes that contribute to an exported texture.
    let mut live: HashSet<usize> = outputs.iter().map(|(_, id)| *id).collect();
    let mut keep = vec![false; commands.len()];
    let (mut surface_used, mut channels_used) = (false, false);
    for (i, command) in commands.iter().enumerate().rev() {
        match command {
            Command::Surface(_) => {
                keep[i] = surface_used;
                surface_used = false;
            }
            Command::Channels(_) => {
                keep[i] = channels_used;
                channels_used = false;
            }
            _ => {
                let dest = command.dest().unwrap();
                if live.contains(&dest) {
                    keep[i] = true;
                    if !command.partial() {
                        live.remove(&dest);
                    }
                    live.extend(command.sources());
                    if matches!(command, Command::Draw { .. }) {
                        surface_used = true;
                        channels_used = true;
                    }
                }
            }
        }
    }
    let total = commands.len();
    let commands: Vec<Command> = commands
        .into_iter()
        .zip(keep)
        .filter_map(|(c, k)| k.then_some(c))
        .collect();
    let used_ops: BTreeSet<u8> = commands
        .iter()
        .filter_map(|c| match c {
            Command::Draw { op, .. } => Some(*op),
            _ => None,
        })
        .collect();
    ops.retain(|op, _| used_ops.contains(op));
    for op in &used_ops {
        ops.entry(*op).or_default();
    }

    // Texture lifetimes over the pruned stream, then greedy slot reuse per size and format.
    let mut first = vec![usize::MAX; textures.len()];
    let mut last = vec![0usize; textures.len()];
    for (i, command) in commands.iter().enumerate() {
        for id in command.sources().into_iter().chain(command.dest()) {
            first[id] = first[id].min(i);
            last[id] = last[id].max(i);
        }
    }
    for (_, id) in &outputs {
        first[*id] = first[*id].min(commands.len());
        last[*id] = usize::MAX;
    }
    let mut order: Vec<usize> = (0..textures.len())
        .filter(|&id| first[id] != usize::MAX)
        .collect();
    order.sort_by_key(|&id| first[id]);
    let mut slots: Vec<(LogicalTexture, usize)> = Vec::new();
    let mut assigned = vec![usize::MAX; textures.len()];
    for id in order {
        let texture = &textures[id];
        let reuse = (texture.data.is_none())
            .then(|| {
                slots.iter().position(|(t, busy)| {
                    t.data.is_none()
                        && t.width == texture.width
                        && t.height == texture.height
                        && t.format == texture.format
                        && *busy < first[id]
                })
            })
            .flatten();
        let busy = if texture.data.is_some() {
            usize::MAX
        } else {
            last[id]
        };
        assigned[id] = match reuse {
            Some(index) => {
                slots[index].1 = busy;
                index
            }
            None => {
                slots.push((texture.clone(), busy));
                slots.len() - 1
            }
        };
    }
    let s = |id: usize| slot(assigned[id]);

    let mut bytes = Vec::new();
    bytes.push(slot(slots.len())?);
    let mut embedded_bytes = 0;
    for (texture, _) in &slots {
        bytes.push(texture.format.code() | u8::from(texture.data.is_some()) << 2);
        varint(&mut bytes, texture.width);
        varint(&mut bytes, texture.height);
        if let Some(data) = &texture.data {
            bytes.extend_from_slice(data);
            embedded_bytes += data.len();
        }
    }
    bytes.push(slot(outputs.len())?);
    for (_, id) in &outputs {
        bytes.push(s(*id)?);
    }
    let (mut bounds, mut caustics) = (false, false);
    for command in &commands {
        match command {
            Command::Draw {
                dest,
                op,
                mode,
                mask,
                p,
                q,
                sources,
            } => {
                bytes.extend([0, *op, *mode, u8::from(*mask) | (sources.len() as u8) << 1]);
                bytes.push(s(*dest)?);
                for source in sources {
                    bytes.push(s(*source)?);
                }
                floats(&mut bytes, &[p.as_slice(), q.as_slice()].concat());
            }
            Command::Surface(values) => {
                bytes.extend([1, values.len() as u8]);
                floats(&mut bytes, values.as_flattened());
            }
            Command::Channels(channels) => bytes.extend([2, *channels]),
            Command::Glsl {
                program,
                dest,
                inputs,
            } => {
                bytes.extend([3, *program as u8, s(*dest)?]);
                for input in inputs {
                    bytes.push(s(*input)?);
                }
            }
            Command::Bounds { dest, labels } => {
                bounds = true;
                bytes.extend([4, s(*dest)?, s(*labels)?]);
            }
            Command::Caustics {
                dest,
                height,
                point,
                optical,
                light,
            } => {
                caustics = true;
                bytes.extend([5, s(*dest)?, s(*height)?, u8::from(*point)]);
                floats(&mut bytes, &[optical.as_slice(), light.as_slice()].concat());
            }
            Command::Clear { dest, color } => {
                bytes.extend([6, s(*dest)?]);
                floats(&mut bytes, color);
            }
        }
    }
    bytes.push(255);
    if programs.len() > 253 {
        return Err("Export uses more than 253 GLSL programs".into());
    }
    let used_programs: BTreeSet<usize> = commands
        .iter()
        .filter_map(|c| match c {
            Command::Glsl { program, .. } => Some(*program),
            _ => None,
        })
        .collect();
    if used_programs.len() != programs.len() {
        // Keep indices stable: unused programs become empty stubs that still compile.
        for (index, source) in programs.iter_mut().enumerate() {
            if !used_programs.contains(&index) {
                *source = "vec4 material(vec2 uv){return vec4(0);}".into();
            }
        }
    }
    Ok(Compiled {
        bytes,
        programs,
        textures: outputs.into_iter().map(|(t, _)| t).collect(),
        ops,
        bounds,
        caustics,
        slots: slots.len(),
        commands: commands.len(),
        dropped: total - commands.len(),
        embedded_bytes,
    })
}

// ---------------------------------------------------------------------------------------
// Shader post-processing

fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '/' && chars.peek() == Some(&'/') {
            for c in chars.by_ref() {
                if c == '\n' {
                    out.push('\n');
                    break;
                }
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut previous = ' ';
            for c in chars.by_ref() {
                if c == '\n' {
                    out.push('\n');
                }
                if previous == '*' && c == '/' {
                    break;
                }
                previous = c;
            }
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Removes comments and redundant whitespace; preprocessor lines stay on their own line.
pub fn minify(source: &str) -> String {
    let source = strip_comments(source);
    let mut out = String::new();
    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('#') {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&line.split_whitespace().collect::<Vec<_>>().join(" "));
            out.push('\n');
            continue;
        }
        let mut pending = true;
        for c in line.chars() {
            if c.is_whitespace() {
                pending = true;
                continue;
            }
            if pending
                && let Some(last) = out.chars().last()
                && ((is_word(last) && is_word(c))
                    || matches!((last, c), ('+', '+') | ('-', '-') | ('/', '/') | ('/', '*')))
            {
                out.push(' ');
            }
            pending = false;
            out.push(c);
        }
    }
    out
}

fn identifiers(text: &str) -> BTreeSet<&str> {
    text.split(|c: char| !is_word(c))
        .filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_'))
        .collect()
}

enum Item {
    Text(String),
    Function(String, String),
}

fn split_items(source: &str) -> Vec<Item> {
    let mut items = Vec::new();
    let mut current = String::new();
    let mut depth = 0i32;
    let mut lines = source.split_inclusive('\n');
    while let Some(line) = lines.next() {
        if depth == 0 && current.trim().is_empty() && line.trim_start().starts_with('#') {
            items.push(Item::Text(line.trim().to_string() + "\n"));
            current.clear();
            continue;
        }
        let _ = &mut lines;
        for c in line.chars() {
            current.push(c);
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let header = current.split('{').next().unwrap_or_default();
                        if header.contains('(') && !header.trim_start().starts_with("struct") {
                            let name = header
                                .split('(')
                                .next()
                                .and_then(|h| h.split(|c: char| !is_word(c)).rfind(|w| !w.is_empty()))
                                .unwrap_or_default()
                                .to_string();
                            items.push(Item::Function(name, std::mem::take(&mut current)));
                        }
                    }
                }
                ';' if depth == 0 => items.push(Item::Text(std::mem::take(&mut current))),
                _ => {}
            }
        }
    }
    if !current.trim().is_empty() {
        items.push(Item::Text(current));
    }
    items
}

fn balanced(text: &str, open: char, close: char) -> Result<usize, String> {
    let mut depth = 0;
    for (i, c) in text.char_indices() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Ok(i + 1);
            }
        }
    }
    Err(format!("Unbalanced '{open}' in shader"))
}

/// Parses `if (cond) {..} else if (cond) {..} else {..}`.
#[allow(clippy::type_complexity)]
fn parse_chain(body: &str) -> Result<(Vec<(String, String)>, Option<String>), String> {
    let mut rest = body.trim();
    let mut branches = Vec::new();
    loop {
        rest = rest
            .strip_prefix("if")
            .ok_or("Expected 'if' in shader main")?
            .trim_start();
        let end = balanced(rest, '(', ')')?;
        let condition = rest[1..end - 1].trim().to_string();
        rest = rest[end..].trim_start();
        let end = balanced(rest, '{', '}')?;
        branches.push((condition, rest[..end].to_string()));
        rest = rest[end..].trim_start();
        let Some(after) = rest.strip_prefix("else") else {
            break;
        };
        rest = after.trim_start();
        if rest.starts_with("if") && !rest[2..].starts_with(is_word) {
            continue;
        }
        let end = balanced(rest, '{', '}')?;
        let default = rest[..end].to_string();
        if !rest[end..].trim().is_empty() {
            return Err("Unexpected code after the shader op chain".into());
        }
        return Ok((branches, Some(default)));
    }
    if !rest.is_empty() {
        return Err("Unexpected code after the shader op chain".into());
    }
    Ok((branches, None))
}

fn condition_ops(condition: &str) -> Result<BTreeSet<u8>, String> {
    let compare = |term: &str, op: i64| -> Result<bool, String> {
        let term: String = term
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '(' && *c != ')')
            .collect();
        let rest = term
            .strip_prefix("op")
            .ok_or_else(|| format!("Unsupported shader condition '{condition}'"))?;
        let (operator, number) = ["==", "!=", ">=", "<=", ">", "<"]
            .iter()
            .find_map(|o| rest.strip_prefix(o).map(|n| (*o, n)))
            .ok_or_else(|| format!("Unsupported shader condition '{condition}'"))?;
        let n: i64 = number
            .parse()
            .map_err(|_| format!("Unsupported shader condition '{condition}'"))?;
        Ok(match operator {
            "==" => op == n,
            "!=" => op != n,
            ">=" => op >= n,
            "<=" => op <= n,
            ">" => op > n,
            _ => op < n,
        })
    };
    let mut ops = BTreeSet::new();
    for op in 0..=255u8 {
        let mut any = false;
        for alternative in condition.split("||") {
            let mut all = true;
            for term in alternative.split("&&") {
                all &= compare(term, op.into())?;
            }
            any |= all;
        }
        if any {
            ops.insert(op);
        }
    }
    Ok(ops)
}

/// `None` means always compiled; an empty set means never.
pub type Guard = Option<BTreeSet<u8>>;

/// Splits the node uber-shader into pieces guarded by the ops that need them.
pub fn guard_shader(source: &str) -> Result<Vec<(Guard, String)>, String> {
    let source = strip_comments(source);
    let items = split_items(&source);
    let names: BTreeSet<&str> = items
        .iter()
        .filter_map(|item| match item {
            Item::Function(name, _) if name != "main" => Some(name.as_str()),
            _ => None,
        })
        .collect();
    let mut calls: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for item in &items {
        if let Item::Function(name, text) = item
            && name != "main"
        {
            let entry = calls.entry(name.as_str()).or_default();
            entry.extend(identifiers(text).into_iter().filter(|i| names.contains(i) && i != name));
        }
    }
    let closure = |text: &str| {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut stack: Vec<&str> = identifiers(text)
            .into_iter()
            .filter_map(|i| names.get(i).copied())
            .collect();
        while let Some(name) = stack.pop() {
            if seen.insert(name) {
                stack.extend(calls.get(name).into_iter().flatten().copied());
            }
        }
        seen
    };
    let main = items
        .iter()
        .find_map(|item| match item {
            Item::Function(name, text) if name == "main" => Some(text.as_str()),
            _ => None,
        })
        .ok_or("Shader has no main")?;
    let open = main.find('{').ok_or("Shader main has no body")?;
    let body = &main[open + 1..main.rfind('}').ok_or("Shader main has no body")?];
    let (branches, default) = parse_chain(body)?;
    let mut always: BTreeSet<&str> = default.as_deref().map(closure).unwrap_or_default();
    // Functions referenced by global declarations are always kept.
    for item in &items {
        if let Item::Text(text) = item {
            always.extend(closure(text));
        }
    }
    let mut needs: BTreeMap<&str, BTreeSet<u8>> = BTreeMap::new();
    let mut guarded_branches = Vec::new();
    for (condition, block) in &branches {
        let ops = condition_ops(condition)?;
        for name in closure(&format!("{condition} {block}")) {
            needs.entry(name).or_default().extend(&ops);
        }
        guarded_branches.push((
            Some(ops),
            format!("else if({}){}", minify(condition), minify(block)),
        ));
    }
    let mut pieces = Vec::new();
    for item in &items {
        match item {
            Item::Text(text) => pieces.push((None, minify(text))),
            Item::Function(name, text) if name == "main" => {
                pieces.push((None, "void main(){if(false){}".into()));
                pieces.append(&mut guarded_branches);
                pieces.push((
                    None,
                    match &default {
                        Some(block) => format!("else{}}}", minify(block)),
                        None => "}".into(),
                    },
                ));
            }
            Item::Function(name, text) => {
                let guard = if always.contains(name.as_str()) {
                    None
                } else {
                    Some(needs.get(name.as_str()).cloned().unwrap_or_default())
                };
                pieces.push((guard, minify(text)));
            }
        }
    }
    pieces.retain(|(_, text)| !text.is_empty());
    Ok(pieces)
}

/// Applies the guards like the C preprocessor would for the given enabled ops.
pub fn assemble(pieces: &[(Guard, String)], ops: &BTreeSet<u8>) -> String {
    pieces
        .iter()
        .filter(|(guard, _)| guard.as_ref().is_none_or(|g| !g.is_disjoint(ops)))
        .map(|(_, text)| text.as_str())
        .collect()
}

fn c_string(text: &str) -> String {
    let mut out = String::new();
    for (i, chunk) in text.as_bytes().chunks(100).enumerate() {
        if i > 0 {
            out.push_str("\n    ");
        }
        out.push('"');
        for &b in chunk {
            match b {
                b'"' => out.push_str("\\\""),
                b'\\' => out.push_str("\\\\"),
                b'\n' => out.push_str("\\n"),
                b'?' => out.push_str("\\?"),
                32..=126 => out.push(b as char),
                _ => {
                    let _ = write!(out, "\\{b:03o}");
                }
            }
        }
        out.push('"');
    }
    if out.is_empty() {
        out.push_str("\"\"");
    }
    out
}

fn c_guard(guard: &BTreeSet<u8>) -> String {
    guard
        .iter()
        .map(|op| format!("PTC_OP_{op}"))
        .collect::<Vec<_>>()
        .join("||")
}

/// C array elements for the guarded uber-shader. Each element stays well below compiler
/// string-literal limits; `glShaderSource` concatenates them.
fn c_shader_elements(pieces: &[(Guard, String)]) -> String {
    let mut out = String::new();
    for (guard, text) in pieces {
        let element = text
            .as_bytes()
            .chunks(8000)
            .map(|chunk| format!("    {},\n", c_string(std::str::from_utf8(chunk).unwrap_or_default())))
            .collect::<String>();
        match guard {
            None => out.push_str(&element),
            Some(ops) if ops.is_empty() => {}
            Some(ops) => {
                let _ = write!(out, "#if {}\n{element}#endif\n", c_guard(ops));
            }
        }
    }
    out
}

const NODES_FRAG: &str = include_str!("nodes.frag");
const FULLSCREEN_VERT: &str = include_str!("fullscreen.vert");
const BOUNDS_VERT: &str = include_str!("region_bounds.vert");
const BOUNDS_FRAG: &str = include_str!("region_bounds.frag");
const CAUSTICS_VERT: &str = include_str!("caustics.vert");
const CAUSTICS_FRAG: &str = include_str!("caustics.frag");
const RUNTIME: &str = include_str!("export_runtime.c");
pub const GLSL_HEAD: &str = "#version 330 core\nin vec2 uv;out vec4 color;uniform sampler2D input_a,input_b,input_c;uniform vec2 resolution;\n";
pub const GLSL_TAIL: &str = "\nvoid main(){color=material(uv);}";

/// Result of an export written to disk.
pub struct ExportReport {
    pub files: Vec<PathBuf>,
    pub textures: Vec<ExportedTexture>,
    pub ops: BTreeMap<u8, BTreeSet<String>>,
    pub size: u32,
    pub data_bytes: usize,
    pub shader_bytes: usize,
    pub slots: usize,
    pub commands: usize,
    pub dropped: usize,
    pub warnings: Vec<String>,
}

impl ExportReport {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "files": self.files.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
            "textures": self.textures.iter().map(|t| serde_json::json!({
                "define": t.define, "graph": t.graph, "map": t.map, "index": t.index
            })).collect::<Vec<_>>(),
            "ops": self.ops.iter().map(|(op, kinds)| serde_json::json!({"op": op, "nodes": kinds})).collect::<Vec<_>>(),
            "size": self.size,
            "data_bytes": self.data_bytes,
            "shader_bytes": self.shader_bytes,
            "texture_slots": self.slots,
            "commands": self.commands,
            "dropped_commands": self.dropped,
            "warnings": self.warnings,
        })
    }

    pub fn summary(&self) -> String {
        format!(
            "Exported {} texture(s) at {}px: {} commands, {} slots, {} data bytes, {} shader bytes, {} node shader(s)",
            self.textures.len(),
            self.size,
            self.commands,
            self.slots,
            self.data_bytes,
            self.shader_bytes,
            self.ops.len()
        )
    }
}

fn hex_array(bytes: &[u8]) -> String {
    let mut out = String::new();
    for (i, chunk) in bytes.chunks(24).enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str("    ");
        for b in chunk {
            let _ = write!(out, "{b},");
        }
    }
    out
}

/// Loads material files, records them and writes `patachon.h`, `patachon.c`,
/// `patachon_data.h` and reference PNGs into `out_dir`.
pub fn export_files(
    gl: Rc<glow::Context>,
    paths: &[PathBuf],
    out_dir: &Path,
    size: u32,
) -> Result<ExportReport, String> {
    if paths.is_empty() {
        return Err("No material to export".into());
    }
    let mut pipeline = Pipeline::new(gl)?;
    pipeline.set_image_size(size)?;
    let mut recordings = Vec::new();
    let mut warnings = Vec::new();
    for path in paths {
        let path = std::path::absolute(path).map_err(|e| e.to_string())?;
        let json =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (material, loaded) =
            Material::from_json(&json).map_err(|e| format!("{}: {e}", path.display()))?;
        warnings.extend(loaded.into_iter().map(|w| format!("{}: {w}", path.display())));
        let plan = Evaluation::compile(&material).map_err(|e| format!("{}: {e}", path.display()))?;
        pipeline.reset_document();
        let base = path.parent().unwrap_or(Path::new("."));
        let recording = pipeline
            .record(&plan, base)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "material".into());
        recordings.push((name, recording));
    }
    export_recordings(&pipeline, &recordings, out_dir, warnings)
}

pub fn export_recordings(
    pipeline: &Pipeline,
    recordings: &[(String, Recording)],
    out_dir: &Path,
    mut warnings: Vec<String>,
) -> Result<ExportReport, String> {
    let size = recordings.first().map_or(0, |(_, r)| r.size);
    let compiled = compile(recordings)?;
    let pieces = guard_shader(NODES_FRAG)?;
    let enabled: BTreeSet<u8> = compiled.ops.keys().copied().collect();
    let shader = assemble(&pieces, &enabled);
    let vertex = minify(FULLSCREEN_VERT);
    pipeline
        .check_program(&vertex, &shader)
        .map_err(|e| format!("Reduced node shader does not compile: {e}"))?;
    let mut shader_bytes = vertex.len() + shader.len();
    let mut extra = String::new();
    for (feature, used, vs, fs) in [
        ("PTC_REGION_BOUNDS", compiled.bounds, BOUNDS_VERT, BOUNDS_FRAG),
        ("PTC_CAUSTICS", compiled.caustics, CAUSTICS_VERT, CAUSTICS_FRAG),
    ] {
        let (vs, fs) = (minify(vs), minify(fs));
        if used {
            pipeline
                .check_program(&vs, &fs)
                .map_err(|e| format!("Minified {feature} shader does not compile: {e}"))?;
            shader_bytes += vs.len() + fs.len();
        }
        let name = feature.trim_start_matches("PTC_").to_ascii_lowercase();
        let _ = write!(
            extra,
            "#if {feature}\nstatic const char *const ptc_{name}_vs = {};\nstatic const char *const ptc_{name}_fs = {};\n#endif\n",
            c_string(&vs),
            c_string(&fs)
        );
    }
    let mut glsl = String::new();
    for source in &compiled.programs {
        let source = minify(source);
        pipeline
            .check_program(&vertex, &format!("{GLSL_HEAD}{source}{GLSL_TAIL}"))
            .map_err(|e| format!("Minified GLSL node does not compile: {e}"))?;
        shader_bytes += source.len();
        let _ = writeln!(glsl, "    {},", c_string(&source));
    }
    if compiled.embedded_bytes > 4096 {
        warnings.push(format!(
            "{} bytes of image data are embedded for file or Hald nodes",
            compiled.embedded_bytes
        ));
    }

    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let sources = recordings
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let max_op = pieces
        .iter()
        .filter_map(|(guard, _)| guard.as_ref()?.iter().max().copied())
        .max()
        .unwrap_or(0);
    let mut header = format!(
        "/* Generated by Patachon from: {sources}. Do not edit. */\n#ifndef PATACHON_H\n#define PATACHON_H\n\n#define PTC_SIZE {size}\n#define PTC_TEXTURE_COUNT {}\n\n/* Indices into the texture array filled by patachon_generate(). */\n",
        compiled.textures.len()
    );
    for texture in &compiled.textures {
        let note = if texture.map.is_empty() {
            format!("{} output", texture.graph)
        } else {
            format!("{} {}", texture.graph, texture.map)
        };
        let _ = writeln!(header, "#define {} {} /* {note} */", texture.define, texture.index);
    }
    header.push_str("\n/* Node shaders compiled into the runtime (1) or stripped by the preprocessor (0). */\n");
    for op in 0..=max_op {
        match compiled.ops.get(&op) {
            Some(kinds) if !kinds.is_empty() => {
                let names = kinds.iter().cloned().collect::<Vec<_>>().join(", ");
                let _ = writeln!(header, "#define PTC_OP_{op} 1 /* {names} */");
            }
            Some(_) => {
                let _ = writeln!(header, "#define PTC_OP_{op} 1");
            }
            None => {
                let _ = writeln!(header, "#define PTC_OP_{op} 0");
            }
        }
    }
    let _ = write!(
        header,
        "#define PTC_REGION_BOUNDS {}\n#define PTC_CAUSTICS {}\n#define PTC_GLSL {}\n\n#ifdef __cplusplus\nextern \"C\" {{\n#endif\n/* Generates the textures with the current OpenGL 3.3 core context.\n   load: returns OpenGL function addresses, including OpenGL 1.1 entry points\n   (on Windows fall back to GetProcAddress(opengl32) when wglGetProcAddress fails).\n   textures: receives PTC_TEXTURE_COUNT texture names owned by the caller.\n   Returns 0 on success, -1 if a function is missing, -2 if a shader fails to build. */\nint patachon_generate(void *(*load)(const char *name), unsigned int *textures);\n#ifdef __cplusplus\n}}\n#endif\n#endif\n",
        u8::from(compiled.bounds),
        u8::from(compiled.caustics),
        compiled.programs.len()
    );
    let data = format!(
        "/* Generated by Patachon: recorded passes for {sources}. Do not edit. */\nstatic const unsigned char ptc_data[] = {{\n{}\n}};\n#if PTC_GLSL\nstatic const char *const ptc_glsl[] = {{\n{glsl}}};\n#endif\n",
        hex_array(&compiled.bytes)
    );
    let runtime = RUNTIME
        .replace("\r\n", "\n")
        .replace("/*@VERTEX@*/", &c_string(&vertex))
        .replace("/*@NODES@*/\n", &c_shader_elements(&pieces))
        .replace("/*@FEATURES@*/\n", &extra)
        .replace("/*@GLSL_HEAD@*/", &c_string(GLSL_HEAD))
        .replace("/*@GLSL_TAIL@*/", &c_string(GLSL_TAIL));
    if runtime.contains("/*@") {
        return Err("C runtime template has an unexpanded placeholder".into());
    }
    let mut files = Vec::new();
    for (name, text) in [
        ("patachon.h", header),
        ("patachon.c", runtime),
        ("patachon_data.h", data),
    ] {
        let path = out_dir.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        files.push(path);
    }
    let references = out_dir.join("reference");
    std::fs::create_dir_all(&references).map_err(|e| format!("{}: {e}", references.display()))?;
    for ((_, recording), texture) in recordings.iter().zip(
        compiled
            .textures
            .iter()
            .filter(|t| t.map.is_empty()),
    ) {
        let path = references.join(format!("{}.png", texture.define));
        recording
            .reference
            .save(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        files.push(path);
    }
    Ok(ExportReport {
        files,
        textures: compiled.textures,
        ops: compiled.ops,
        size,
        data_bytes: compiled.bytes.len(),
        shader_bytes,
        slots: compiled.slots,
        commands: compiled.commands,
        dropped: compiled.dropped,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minify_keeps_preprocessor_lines_and_operators_apart() {
        let source = "#version 330 core\n// note\nfloat f(float a) { /* x */ return a - -a + +1.0; }\n#define X 1\nint y = X;";
        assert_eq!(
            minify(source),
            "#version 330 core\nfloat f(float a){return a- -a+ +1.0;}\n#define X 1\nint y=X;"
        );
    }

    #[test]
    fn shader_guards_follow_branch_and_helper_calls() {
        let source = "#version 330 core\nuniform int op;\nout vec4 color;\nfloat leaf(){return 1.0;}\nfloat mid(){return leaf();}\nfloat shared(){return 2.0;}\nfloat unused(){return 3.0;}\nvoid main() {\n  if (op==1) { color=vec4(mid()); }\n  else if (op>=2 && op<=3) { color=vec4(shared()); }\n  else { color=vec4(shared()); }\n}\n";
        let pieces = guard_shader(source).unwrap();
        let find = |name: &str| {
            pieces
                .iter()
                .find(|(_, text)| text.starts_with(&format!("float {name}(")))
                .map(|(guard, _)| guard.clone())
                .unwrap()
        };
        assert_eq!(find("leaf"), Some(BTreeSet::from([1])));
        assert_eq!(find("mid"), Some(BTreeSet::from([1])));
        assert_eq!(find("shared"), None);
        assert_eq!(find("unused"), Some(BTreeSet::new()));
        let only_two = assemble(&pieces, &BTreeSet::from([2]));
        assert!(!only_two.contains("leaf") && !only_two.contains("op==1"));
        assert!(only_two.contains("else if(op>=2&&op<=3)"));
        assert!(only_two.ends_with("else{color=vec4(shared());}}"));
    }

    #[test]
    fn real_node_shader_splits_into_guarded_pieces() {
        let pieces = guard_shader(NODES_FRAG).unwrap();
        assert!(pieces[0].1.starts_with("#version 330 core\n"));
        let all: BTreeSet<u8> = (0..=255).collect();
        let full = assemble(&pieces, &all);
        let none = assemble(&pieces, &BTreeSet::new());
        assert!(none.len() * 4 < full.len());
        assert!(full.contains("else if(op==52)"));
    }

    fn texture(data: Option<Vec<u8>>) -> LogicalTexture {
        LogicalTexture {
            width: 4,
            height: 4,
            format: Format::Half,
            data,
        }
    }

    fn draw(dest: usize, op: u8, sources: Vec<usize>) -> Command {
        Command::Draw {
            dest,
            op,
            mode: 0,
            mask: false,
            p: [1.0, 0.0, 0.0, 0.0],
            q: [0.0; 4],
            sources,
        }
    }

    fn recording(commands: Vec<Command>, textures: usize, output: usize) -> Recording {
        let mut list = vec![LogicalTexture {
            width: 1,
            height: 1,
            format: Format::Half,
            data: Some(vec![0; 4]),
        }];
        list.extend((1..textures).map(|_| texture(None)));
        Recording {
            size: 4,
            textures: list,
            commands,
            programs: Vec::new(),
            outputs: vec![(String::new(), output)],
            op_kinds: BTreeMap::new(),
            reference: image::RgbaImage::new(1, 1),
        }
    }

    #[test]
    fn compile_drops_dead_passes_and_reuses_slots() {
        // 1 <- noise, 2 <- blur(1) (dead), 3 <- threshold(1), 4 <- blend(3), output 4.
        let commands = vec![
            draw(1, 5, vec![0, 0, 0]),
            draw(2, 6, vec![1, 0, 0]),
            Command::Surface(vec![[1.0; 4]]),
            draw(3, 3, vec![1, 0, 0]),
            draw(4, 4, vec![3, 0, 0]),
        ];
        let compiled = compile(&[("Leaf v2".into(), recording(commands, 5, 4))]).unwrap();
        assert_eq!(compiled.commands, 4);
        assert_eq!(compiled.dropped, 1);
        assert_eq!(compiled.ops.keys().copied().collect::<Vec<_>>(), vec![3, 4, 5]);
        // Constant + three render targets of which texture 4 can reuse texture 1's slot.
        assert_eq!(compiled.slots, 3);
        assert_eq!(compiled.textures[0].define, "LEAF_V2_TEXTURE0");
        assert_eq!(*compiled.bytes.last().unwrap(), 255);
    }

    #[test]
    fn constant_textures_are_shared_between_graphs() {
        let a = recording(vec![draw(1, 2, vec![0])], 2, 1);
        let b = recording(vec![draw(1, 2, vec![0])], 2, 1);
        let compiled = compile(&[("a".into(), a), ("a".into(), b)]).unwrap();
        assert_eq!(compiled.slots, 3);
        assert_eq!(compiled.textures[1].define, "A_2_TEXTURE0");
        assert_eq!(compiled.textures[1].index, 1);
    }

    #[test]
    fn floats_encode_only_non_zero_values() {
        let mut out = Vec::new();
        floats(&mut out, &[0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(out[0], 0b10);
        assert_eq!(&out[1..5], &2.0f32.to_le_bytes());
        assert_eq!(out[5], 1);
        assert_eq!(out.len(), 10);
    }
}
