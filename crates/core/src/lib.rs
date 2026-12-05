pub mod live_edit;
pub mod options;
mod registry;
pub mod rug_markdown;
pub use registry::*;
mod layout;
pub use layout::*;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub type Id = u32;
pub type Params = BTreeMap<String, Value>;
type Extra = BTreeMap<String, Value>;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Port {
    pub node: Id,
    pub port: String,
}

impl Port {
    pub fn new(node: Id, port: impl Into<String>) -> Self {
        Self {
            node,
            port: port.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: Id,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default)]
    pub type_version: u32,
    #[serde(default)]
    pub params: Params,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub pinned: BTreeSet<String>,
    #[serde(default)]
    pub inputs: BTreeMap<String, Port>,
    #[serde(default)]
    pub position: [f32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Box<Composite>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<Revision>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Node {
    pub fn new(id: Id, kind: &str, position: [f32; 2]) -> Self {
        Self {
            id,
            pinned: BTreeSet::new(),
            kind: kind.into(),
            label: String::new(),
            type_version: 1,
            position,
            params: spec(kind).map_or_else(Params::new, |s| {
                s.fields
                    .iter()
                    .map(|(key, _, field)| ((*key).into(), field.default_value()))
                    .collect()
            }),
            inputs: BTreeMap::new(),
            group: None,
            instance: None,
            extra: Extra::new(),
        }
    }

    pub fn title<'a>(&'a self, defs: &'a [Definition]) -> &'a str {
        if !self.label.is_empty() {
            &self.label
        } else if let Some(group) = self.composite(defs) {
            &group.name
        } else {
            spec(&self.kind).map_or(self.kind.as_str(), |s| s.title)
        }
    }

    pub fn composite<'a>(&'a self, defs: &'a [Definition]) -> Option<&'a Composite> {
        match self.kind.as_str() {
            "group" => self.group.as_deref(),
            "published" => self
                .instance
                .as_ref()
                .and_then(|rev| defs.iter().find(|d| &d.revision == rev).map(|d| &d.body)),
            _ => None,
        }
    }

    pub fn input_names(&self, defs: &[Definition]) -> Vec<String> {
        self.input_names_with_reserved(defs, [])
    }

    pub fn input_names_with_reserved<'a>(
        &self,
        defs: &[Definition],
        reserved: impl IntoIterator<Item = &'a str>,
    ) -> Vec<String> {
        if let Some(group) = self.composite(defs) {
            return group.inputs.keys().cloned().collect();
        }
        if self.kind == "layers" {
            let reserved = self
                .inputs
                .keys()
                .filter_map(|s| layer_index(s))
                .chain(reserved.into_iter().filter_map(layer_index))
                .collect::<BTreeSet<_>>();
            let spare = reserved
                .last()
                .copied()
                .unwrap_or(0)
                .checked_add(1)
                .unwrap_or_else(|| (1..).find(|i| !reserved.contains(i)).unwrap());
            return reserved
                .into_iter()
                .chain([spare])
                .map(layer_port)
                .collect();
        }
        spec(&self.kind).map_or_else(
            || self.inputs.keys().cloned().collect(),
            |s| s.inputs.iter().map(|s| (*s).into()).collect(),
        )
    }

    pub fn output_names(&self, defs: &[Definition]) -> Vec<String> {
        self.composite(defs).map_or_else(
            || {
                spec(&self.kind)
                    .map_or(&["out"][..], NodeSpec::outputs)
                    .iter()
                    .map(|&name| name.to_owned())
                    .collect()
            },
            |c| c.outputs.keys().cloned().collect(),
        )
    }
}

pub fn layer_port(slot: u32) -> String {
    format!("layer_{slot}")
}

pub fn layer_index(key: &str) -> Option<u32> {
    let slot: u32 = key.strip_prefix("layer_")?.parse().ok()?;
    (slot > 0 && layer_port(slot) == key).then_some(slot)
}

pub fn layer_slots<'a>(inputs: impl IntoIterator<Item = &'a String>) -> Vec<u32> {
    let mut slots: Vec<_> = inputs
        .into_iter()
        .filter_map(|key| layer_index(key))
        .collect();
    slots.sort_unstable();
    slots
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Graph {
    #[serde(default)]
    pub nodes: BTreeMap<Id, Node>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rugs: BTreeMap<Id, Rug>,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rug {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub markdown: String,
}

impl Rug {
    pub const MIN_SIZE: [f32; 2] = [120.0, 72.0];
    pub const DEFAULT_SIZE: [f32; 2] = [420.0, 260.0];

    pub fn validate(&self) -> Result<(), String> {
        if self
            .position
            .iter()
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.0)
            || self
                .size
                .iter()
                .zip(Self::MIN_SIZE)
                .any(|(v, min)| !(min..=1_000_000.0).contains(v))
        {
            return Err("Note position or size is outside the canvas limits".into());
        }
        if self.markdown.contains('\0') || self.markdown.len() > 64 * 1024 {
            return Err("Note Markdown must be at most 64 KiB and contain no NUL bytes".into());
        }
        Ok(())
    }
}

impl Graph {
    pub fn add_rug(&mut self, rug: Rug) -> Result<Id, String> {
        rug.validate()?;
        let id = (1..).find(|id| !self.rugs.contains_key(id)).unwrap();
        self.rugs.insert(id, rug);
        Ok(id)
    }

    pub fn add(&mut self, kind: &str, position: [f32; 2]) -> Id {
        let id = (1..).find(|i| !self.nodes.contains_key(i)).unwrap();
        self.nodes.insert(id, Node::new(id, kind, position));
        id
    }

    pub fn remove(&mut self, ids: &BTreeSet<Id>) {
        self.nodes.retain(|id, n| {
            n.inputs.retain(|_, p| !ids.contains(&p.node));
            !ids.contains(id)
        });
    }

    pub fn connect(&mut self, dest: Port, source: Port, defs: &[Definition]) -> Result<(), String> {
        self.connect_with_boundary(dest, source, defs, None)
    }

    pub fn connect_with_boundary(
        &mut self,
        dest: Port,
        source: Port,
        defs: &[Definition],
        boundary: Option<&BTreeMap<String, Vec<Port>>>,
    ) -> Result<(), String> {
        let reserved: Vec<_> = boundary
            .into_iter()
            .flat_map(|b| b.values().flatten())
            .filter(|p| p.node == dest.node)
            .map(|p| p.port.as_str())
            .collect();
        if reserved.contains(&dest.port.as_str()) {
            return Err(format!(
                "Input {}:{} is bound to the group interface",
                dest.node, dest.port
            ));
        }
        if !self.nodes.get(&dest.node).is_some_and(|n| {
            n.input_names_with_reserved(defs, reserved)
                .contains(&dest.port)
        }) {
            return Err(format!("Missing input {}:{}", dest.node, dest.port));
        }
        if !self
            .nodes
            .get(&source.node)
            .is_some_and(|n| n.output_names(defs).contains(&source.port))
        {
            return Err(format!("Missing output {}:{}", source.node, source.port));
        }
        if self.downstream([dest.node]).contains(&source.node) {
            return Err("Connection would create a cycle".into());
        }
        self.nodes
            .get_mut(&dest.node)
            .unwrap()
            .inputs
            .insert(dest.port, source);
        Ok(())
    }

    pub fn downstream(&self, roots: impl IntoIterator<Item = Id>) -> BTreeSet<Id> {
        let mut dirty: BTreeSet<_> = roots.into_iter().collect();
        loop {
            let next: Vec<_> = self
                .nodes
                .iter()
                .filter_map(|(id, n)| {
                    (!dirty.contains(id) && n.inputs.values().any(|p| dirty.contains(&p.node)))
                        .then_some(*id)
                })
                .collect();
            if next.is_empty() {
                return dirty;
            }
            dirty.extend(next);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Revision {
    pub id: Id,
    pub revision: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Composite {
    pub name: String,
    pub graph: Graph,
    pub inputs: BTreeMap<String, Vec<Port>>,
    pub outputs: BTreeMap<String, Port>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Definition {
    pub revision: Revision,
    pub body: Composite,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub format: String,
    pub version: u32,
    pub graph: Graph,
    #[serde(default)]
    pub definitions: Vec<Definition>,
    #[serde(default)]
    pub output: Option<Port>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            format: "patachon.material".into(),
            version: 1,
            graph: Graph::default(),
            definitions: Vec::new(),
            output: None,
            extra: Extra::new(),
        }
    }
}

impl Material {
    pub fn from_json(json: &str) -> Result<(Self, Vec<String>), String> {
        let mut raw: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if raw["format"] != "patachon.material" {
            return Err("Not a Patachon material".into());
        }
        let mut warnings = Vec::new();
        match raw["version"].as_u64() {
            Some(0) => {
                raw["version"] = 1.into();
                if let Some(id) = raw["output"].as_u64() {
                    raw["output"] = serde_json::json!({"node": id, "port": "out"});
                }
                warnings.push("Migrated document version 0 to 1".into());
            }
            Some(1) => {}
            _ => return Err(format!("Unsupported material version: {}", raw["version"])),
        }
        let mut material: Self = serde_json::from_value(raw).map_err(|e| e.to_string())?;
        migrate(&mut material.graph, &mut warnings)?;
        for d in &mut material.definitions {
            migrate(&mut d.body.graph, &mut warnings)?;
        }
        for d in &material.definitions {
            if material
                .definitions
                .iter()
                .filter(|other| other.revision == d.revision)
                .count()
                != 1
            {
                return Err(format!("Duplicate published revision {:?}", d.revision));
            }
        }
        let mut keys = Vec::new();
        validate(
            &material.graph,
            &material.definitions,
            &mut keys,
            &mut warnings,
        )?;
        for d in &material.definitions {
            keys.push(d.revision.clone());
            validate_composite(&d.body, &material.definitions, &mut keys, &mut warnings)?;
            keys.pop();
        }
        if let Some(p) = &material.output
            && !valid_output(&material.graph, &material.definitions, p)
        {
            warnings.push(format!(
                "Material output refers to missing port {}:{}",
                p.node, p.port
            ));
        }
        Ok((material, warnings))
    }

    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }

    pub fn scope(&self, path: &[Id]) -> Option<(&Graph, Option<&Composite>)> {
        let mut graph = &self.graph;
        let mut group = None;
        for id in path {
            let body = graph.nodes.get(id)?.composite(&self.definitions)?;
            graph = &body.graph;
            group = Some(body);
        }
        Some((graph, group))
    }

    pub fn edit_scope(&mut self, path: &[Id]) -> Option<(&mut Graph, Option<Boundary<'_>>)> {
        fn descend<'a>(
            graph: &'a mut Graph,
            path: &[Id],
        ) -> Option<(&'a mut Graph, Option<Boundary<'a>>)> {
            let Some((id, rest)) = path.split_first() else {
                return Some((graph, None));
            };
            let body = graph.nodes.get_mut(id)?.group.as_deref_mut()?;
            if rest.is_empty() {
                Some((&mut body.graph, Some((&mut body.inputs, &mut body.outputs))))
            } else {
                descend(&mut body.graph, rest)
            }
        }
        descend(&mut self.graph, path)
    }

    pub fn publish(&mut self, path: &[Id], name: String) -> Result<Revision, String> {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return Err("Enter a name for the published node".into());
        }
        let (graph, group) = self.scope(path).ok_or("Missing graph")?;
        let body = if let Some(group) = group {
            Composite {
                name,
                ..group.clone()
            }
        } else {
            let output = self
                .output
                .clone()
                .filter(|p| valid_output(graph, &self.definitions, p))
                .ok_or("Set a valid material output before publishing")?;
            Composite {
                name,
                graph: graph.clone(),
                inputs: BTreeMap::new(),
                outputs: BTreeMap::from([("out".into(), output)]),
            }
        };
        let revision = next_revision(&self.definitions, &body.name)?;
        validate_composite(
            &body,
            &self.definitions,
            &mut vec![revision.clone()],
            &mut Vec::new(),
        )?;
        self.definitions.push(Definition {
            revision: revision.clone(),
            body,
        });
        Ok(revision)
    }

    pub fn import_definitions(&mut self, source: &Material) -> Result<usize, String> {
        let initial = self.definitions.len();
        let mut definitions = self.definitions.clone();
        let mut imported = BTreeMap::new();
        let mut active = BTreeSet::new();
        for definition in &source.definitions {
            import_revision(
                &definition.revision,
                &source.definitions,
                &mut definitions,
                &mut imported,
                &mut active,
            )?;
        }
        let count = definitions.len() - initial;
        self.definitions = definitions;
        Ok(count)
    }
}

fn next_revision(definitions: &[Definition], name: &str) -> Result<Revision, String> {
    Ok(
        if let Some(d) = definitions
            .iter()
            .filter(|d| d.body.name == name)
            .max_by_key(|d| d.revision.revision)
        {
            Revision {
                id: d.revision.id,
                revision: d
                    .revision
                    .revision
                    .checked_add(1)
                    .ok_or("Too many revisions")?,
            }
        } else {
            Revision {
                id: (1..)
                    .find(|id| definitions.iter().all(|d| d.revision.id != *id))
                    .unwrap(),
                revision: 1,
            }
        },
    )
}

fn import_revision(
    revision: &Revision,
    source: &[Definition],
    dest: &mut Vec<Definition>,
    imported: &mut BTreeMap<Revision, Revision>,
    active: &mut BTreeSet<Revision>,
) -> Result<Revision, String> {
    if let Some(mapped) = imported.get(revision) {
        return Ok(mapped.clone());
    }
    if !active.insert(revision.clone()) {
        return Err(format!("Recursive published node: {revision:?}"));
    }
    let mut body = source
        .iter()
        .find(|d| &d.revision == revision)
        .ok_or_else(|| format!("Cannot import missing published revision {revision:?}"))?
        .body
        .clone();
    fn remap(
        graph: &mut Graph,
        source: &[Definition],
        dest: &mut Vec<Definition>,
        imported: &mut BTreeMap<Revision, Revision>,
        active: &mut BTreeSet<Revision>,
    ) -> Result<(), String> {
        for node in graph.nodes.values_mut() {
            if node.kind == "published" {
                let revision = node
                    .instance
                    .as_ref()
                    .ok_or("Cannot import node without a pinned revision")?;
                node.instance = Some(import_revision(revision, source, dest, imported, active)?);
            } else if node.kind == "group"
                && let Some(group) = &mut node.group
            {
                remap(&mut group.graph, source, dest, imported, active)?;
            }
        }
        Ok(())
    }
    remap(&mut body.graph, source, dest, imported, active)?;
    let mapped = if let Some(existing) = dest.iter().find(|d| d.body == body) {
        existing.revision.clone()
    } else {
        let revision = next_revision(dest, &body.name)?;
        dest.push(Definition {
            revision: revision.clone(),
            body,
        });
        revision
    };
    active.remove(revision);
    imported.insert(revision.clone(), mapped.clone());
    Ok(mapped)
}

type Boundary<'a> = (
    &'a mut BTreeMap<String, Vec<Port>>,
    &'a mut BTreeMap<String, Port>,
);

fn migrate(graph: &mut Graph, warnings: &mut Vec<String>) -> Result<(), String> {
    for (id, rug) in &graph.rugs {
        rug.validate()
            .map_err(|error| format!("Note {id}: {error}"))?;
    }
    for (id, node) in &mut graph.nodes {
        let tag = format!("Node {id} ({})", node.kind);
        if node.id != *id {
            return Err(format!(
                "{tag}: stored id {} does not match graph key",
                node.id
            ));
        }
        if let Some(s) = spec(&node.kind) {
            if matches!(node.kind.as_str(), "rectangle" | "sphere") {
                warnings.push(format!("{tag}: legacy node retained to preserve rendering"));
            }
            if node.type_version == 0 {
                if node.kind == "threshold"
                    && let Some(old) = node.params.remove("cutoff")
                {
                    node.params.entry("level".into()).or_insert(old);
                }
                node.type_version = 1;
                warnings.push(format!("{tag}: migrated type version 0 to 1"));
            } else if node.type_version > 1 {
                warnings.push(format!(
                    "{tag}: newer type version {}; interpreting known parameters only",
                    node.type_version
                ));
            }
            for (key, _, field) in s.fields {
                match node.params.get(*key) {
                    Some(value) if field.accepts(value) => {}
                    Some(_) => warnings.push(format!(
                        "{tag}: invalid '{key}'; using default for evaluation, original retained"
                    )),
                    None => {
                        warnings.push(format!("{tag}: missing '{key}'; using default"));
                        node.params.insert((*key).into(), field.default_value());
                    }
                }
            }
            for key in node.params.keys() {
                if !s.fields.iter().any(|(name, _, _)| name == key)
                    && !(node.kind == "layers"
                        && key
                            .strip_prefix("opacity_")
                            .is_some_and(|s| s.parse::<u32>().is_ok()))
                {
                    warnings.push(format!("{tag}: unknown parameter '{key}' retained"));
                }
            }
        } else if !matches!(node.kind.as_str(), "group" | "published") {
            warnings.push(format!(
                "{tag}: unknown type; retained as an opaque placeholder"
            ));
        }
        if let Some(body) = &mut node.group {
            migrate(&mut body.graph, warnings)?;
        }
    }
    Ok(())
}

fn valid_output(graph: &Graph, defs: &[Definition], p: &Port) -> bool {
    graph.nodes.get(&p.node).is_some_and(|node| {
        node.output_names(defs).contains(&p.port)
            || (spec(&node.kind).is_none() && !matches!(node.kind.as_str(), "group" | "published"))
    })
}

fn validate_composite(
    body: &Composite,
    defs: &[Definition],
    keys: &mut Vec<Revision>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    for (key, p) in &body.outputs {
        if !valid_output(&body.graph, defs, p) {
            warnings.push(format!(
                "Composite '{}': output '{key}' refers to a missing port",
                body.name
            ));
        }
    }
    for (key, ports) in &body.inputs {
        for p in ports {
            if !body.graph.nodes.get(&p.node).is_some_and(|n| {
                (n.kind == "layers" && layer_index(&p.port).is_some())
                    || n.input_names(defs).contains(&p.port)
            }) {
                warnings.push(format!(
                    "Composite '{}': input '{key}' refers to missing port {}:{}",
                    body.name, p.node, p.port
                ));
            }
        }
    }
    validate(&body.graph, defs, keys, warnings)
}

fn validate(
    graph: &Graph,
    defs: &[Definition],
    keys: &mut Vec<Revision>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    let mut done = BTreeSet::new();
    order(graph, &mut done, &mut Vec::new())?;
    for node in graph.nodes.values() {
        for (name, source) in &node.inputs {
            if !valid_output(graph, defs, source) || !node.input_names(defs).contains(name) {
                warnings.push(format!(
                    "Node {} ({}): invalid connection '{name}' from {}:{}",
                    node.id, node.kind, source.node, source.port
                ));
            }
        }
        if node.kind == "published" {
            if let (Some(rev), Some(body)) = (&node.instance, node.composite(defs)) {
                if keys.contains(rev) {
                    return Err(format!("Recursive published node: {:?}", rev));
                }
                keys.push(rev.clone());
                validate_composite(body, defs, keys, warnings)?;
                keys.pop();
            } else {
                warnings.push(format!("Node {} (published): missing definition", node.id));
            }
        } else if node.kind == "group" {
            if let Some(body) = &node.group {
                validate_composite(body, defs, keys, warnings)?;
            } else {
                warnings.push(format!("Node {} (group): missing graph", node.id));
            }
        }
    }
    Ok(())
}

fn order(graph: &Graph, done: &mut BTreeSet<Id>, result: &mut Vec<Id>) -> Result<(), String> {
    fn visit(
        graph: &Graph,
        id: Id,
        done: &mut BTreeSet<Id>,
        active: &mut BTreeSet<Id>,
        result: &mut Vec<Id>,
    ) -> Result<(), String> {
        if done.contains(&id) {
            return Ok(());
        }
        if !active.insert(id) {
            return Err(format!("Graph cycle at node {id}"));
        }
        for p in graph.nodes[&id].inputs.values() {
            if graph.nodes.contains_key(&p.node) {
                visit(graph, p.node, done, active, result)?;
            }
        }
        active.remove(&id);
        done.insert(id);
        result.push(id);
        Ok(())
    }
    let mut active = BTreeSet::new();
    for &id in graph.nodes.keys() {
        visit(graph, id, done, &mut active, result)?;
    }
    Ok(())
}

mod groups;
pub use groups::*;
mod evaluation;
pub use evaluation::*;
mod history;
pub use history::*;
