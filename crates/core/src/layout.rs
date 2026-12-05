use crate::{Composite, Definition, Graph, Node, Port};

pub const CARD_WIDTH: f32 = 168.0;
pub const PREVIEW_INSET: f32 = 6.0;
pub const PREVIEW_TOP: f32 = 30.0;
pub const PREVIEW_SIZE: f32 = CARD_WIDTH - 2.0 * PREVIEW_INSET;

pub fn card_size(node: &Node, defs: &[Definition], boundary: Option<&Composite>) -> [f32; 2] {
    let reserved = boundary
        .into_iter()
        .flat_map(|b| b.inputs.values().flatten())
        .filter(|port| port.node == node.id)
        .map(|p| p.port.as_str());
    let rows = node
        .input_names_with_reserved(defs, reserved)
        .len()
        .max(node.output_names(defs).len());
    [
        CARD_WIDTH,
        (PREVIEW_TOP + PREVIEW_SIZE + 6.0).max(44.0 + rows as f32 * 18.0),
    ]
}

pub fn bounds(
    graph: &Graph,
    defs: &[Definition],
    boundary: Option<&Composite>,
) -> Option<[f32; 4]> {
    graph
        .nodes
        .values()
        .map(|node| {
            let [w, h] = card_size(node, defs, boundary);
            let [x, y] = node.position;
            [x, y, x + w, y + h]
        })
        .chain(graph.rugs.values().map(|rug| {
            let [x, y] = rug.position;
            [x, y, x + rug.size[0], y + rug.size[1]]
        }))
        .reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })
}

pub fn curve(a: [f32; 2], b: [f32; 2], zoom: f32) -> [[f32; 2]; 4] {
    let d = ((b[0] - a[0]).abs() * 0.5).clamp(35.0 * zoom, 165.0 * zoom);
    [a, [a[0] + d, a[1]], [b[0] - d, b[1]], b]
}

pub fn bezier(points: [[f32; 2]; 4], t: f32) -> [f32; 2] {
    let s = 1.0 - t;
    let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    std::array::from_fn(|axis| points.iter().zip(w).map(|(p, w)| p[axis] * w).sum())
}

pub fn column_layout(
    graph: &Graph,
    defs: &[Definition],
    boundary: Option<&Composite>,
) -> Result<std::collections::BTreeMap<crate::Id, [f32; 2]>, String> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut pending = BTreeMap::new();
    let mut children = BTreeMap::<_, Vec<_>>::new();
    let mut ready = BTreeSet::new();
    for (&id, node) in &graph.nodes {
        let parents: BTreeSet<_> = node
            .inputs
            .values()
            .map(|port| port.node)
            .filter(|parent| graph.nodes.contains_key(parent))
            .collect();
        if parents.is_empty() {
            ready.insert(id);
        }
        pending.insert(id, parents.len());
        for parent in parents {
            children.entry(parent).or_default().push(id);
        }
    }
    let mut order = Vec::with_capacity(graph.nodes.len());
    let mut level = BTreeMap::<_, usize>::new();
    while let Some(id) = ready.pop_first() {
        order.push(id);
        let column = *level.get(&id).unwrap_or(&0);
        for &child in children.get(&id).into_iter().flatten() {
            let next = level.entry(child).or_default();
            *next = (*next).max(column + 1);
            if let Some(degree) = pending.get_mut(&child) {
                *degree -= 1;
                if *degree == 0 {
                    ready.insert(child);
                }
            }
        }
    }
    if order.len() != graph.nodes.len() {
        return Err("Cannot reorder a graph with cyclic connections".into());
    }
    // Shared sources must stay left of every consumer, so only the nearest can always be adjacent.
    for &id in order.iter().rev() {
        if let Some(next) = children
            .get(&id)
            .into_iter()
            .flatten()
            .map(|child| level[child])
            .min()
        {
            level.insert(id, next - 1);
        }
    }
    let mut positions = BTreeMap::new();
    let mut rows = BTreeMap::<_, f32>::new();
    for id in order {
        let column = level.get(&id).copied().unwrap_or(0);
        let y = rows.entry(column).or_default();
        positions.insert(id, [column as f32 * (CARD_WIDTH + 76.0), *y]);
        *y += card_size(&graph.nodes[&id], defs, boundary)[1] + 24.0;
    }
    Ok(positions)
}

impl Graph {
    pub fn rewire(
        &mut self,
        previous: Port,
        destination: Option<Port>,
        defs: &[Definition],
        boundary: Option<&std::collections::BTreeMap<String, Vec<Port>>>,
    ) -> Result<(), String> {
        let output = self
            .nodes
            .get(&previous.node)
            .and_then(|node| node.inputs.get(&previous.port))
            .cloned()
            .ok_or("Link no longer exists")?;
        if destination.as_ref() == Some(&previous) {
            return Ok(());
        }
        if let Some(destination) = destination {
            self.connect_with_boundary(destination, output, defs, boundary)?;
        }
        self.nodes
            .get_mut(&previous.node)
            .unwrap()
            .inputs
            .remove(&previous.port);
        Ok(())
    }

    pub fn splice(
        &mut self,
        node: crate::Id,
        dest: Port,
        defs: &[Definition],
        boundary: Option<&std::collections::BTreeMap<String, Vec<Port>>>,
    ) -> Result<(), String> {
        let original = self
            .nodes
            .get(&dest.node)
            .and_then(|n| n.inputs.get(&dest.port))
            .cloned()
            .ok_or("Link no longer exists")?;
        let added = self
            .nodes
            .get(&node)
            .ok_or("Inserted node no longer exists")?;
        let input = added
            .input_names(defs)
            .into_iter()
            .next()
            .ok_or("This node has no input and cannot be inserted on a link")?;
        let output = added
            .output_names(defs)
            .into_iter()
            .next()
            .ok_or("This node has no output and cannot be inserted on a link")?;
        let mut next = self.clone();
        next.connect_with_boundary(Port::new(node, input), original, defs, boundary)?;
        next.connect_with_boundary(dest, Port::new(node, output), defs, boundary)?;
        *self = next;
        Ok(())
    }
}
