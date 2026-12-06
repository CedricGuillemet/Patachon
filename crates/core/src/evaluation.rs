use super::*;

pub type Address = Vec<Id>;
type Sockets = BTreeMap<Port, Address>;

#[derive(Debug, PartialEq)]
pub struct Pass {
    pub key: Address,
    pub kind: String,
    pub output: &'static str,
    pub params: Params,
    pub inputs: BTreeMap<String, Address>,
}

#[derive(Default)]
pub struct Evaluation {
    pub passes: Vec<Pass>,
    pub previews: BTreeMap<Address, Address>,
    pub output: Option<Address>,
}

impl Evaluation {
    pub fn compile(doc: &Material) -> Result<Self, String> {
        let mut plan = Self::default();
        let outputs = plan.walk(
            &doc.graph,
            &doc.definitions,
            &[],
            Sockets::new(),
            &mut Vec::new(),
        )?;
        plan.output = doc
            .output
            .as_ref()
            .and_then(|p| resolve(&outputs, &doc.graph, &doc.definitions, p))
            .cloned();
        plan.schedule_branches();
        Ok(plan)
    }

    fn schedule_branches(&mut self) {
        let indices: BTreeMap<_, _> = self
            .passes
            .iter()
            .enumerate()
            .map(|(index, pass)| (pass.key.clone(), index))
            .collect();
        let consumed: BTreeSet<_> = self
            .passes
            .iter()
            .flat_map(|pass| pass.inputs.values())
            .collect();
        let roots = self
            .output
            .iter()
            .filter_map(|key| indices.get(key).copied())
            .chain(
                self.passes
                    .iter()
                    .enumerate()
                    .filter(|(_, pass)| !consumed.contains(&pass.key))
                    .map(|(index, _)| index),
            )
            .chain(0..self.passes.len());
        let mut visited = BTreeSet::new();
        let mut order = Vec::new();
        for root in roots {
            let mut stack = vec![(root, false)];
            while let Some((index, finish)) = stack.pop() {
                if finish {
                    order.push(index);
                } else if visited.insert(index) {
                    stack.push((index, true));
                    for key in self.passes[index].inputs.values().rev() {
                        if let Some(&input) = indices.get(key) {
                            stack.push((input, false));
                        }
                    }
                }
            }
        }
        let mut passes: Vec<_> = std::mem::take(&mut self.passes)
            .into_iter()
            .map(Some)
            .collect();
        self.passes = order
            .into_iter()
            .map(|index| passes[index].take().unwrap())
            .collect();
    }

    pub fn texture_releases(&self, retained: &BTreeSet<Address>) -> Vec<Vec<Address>> {
        let mut users = BTreeMap::<&Address, usize>::new();
        for key in self.passes.iter().flat_map(|pass| pass.inputs.values()) {
            *users.entry(key).or_default() += 1;
        }
        self.passes
            .iter()
            .map(|pass| {
                let mut released = Vec::new();
                for key in pass.inputs.values() {
                    let count = users.get_mut(key).unwrap();
                    *count -= 1;
                    if *count == 0 && !retained.contains(key) {
                        released.push(key.clone());
                    }
                }
                if !users.contains_key(&pass.key) && !retained.contains(&pass.key) {
                    released.push(pass.key.clone());
                }
                released
            })
            .collect()
    }

    fn walk(
        &mut self,
        graph: &Graph,
        defs: &[Definition],
        path: &[Id],
        injected: Sockets,
        stack: &mut Vec<Revision>,
    ) -> Result<Sockets, String> {
        let mut outputs = Sockets::new();
        let mut ids = Vec::new();
        order(graph, &mut BTreeSet::new(), &mut ids)?;
        for id in ids {
            let node = &graph.nodes[&id];
            let mut key = path.to_vec();
            key.push(id);
            let mut inputs: BTreeMap<_, _> = node
                .inputs
                .iter()
                .filter_map(|(name, p)| {
                    resolve(&outputs, graph, defs, p).map(|source| (name.clone(), source.clone()))
                })
                .collect();
            inputs.extend(
                injected
                    .iter()
                    .filter(|(p, _)| p.node == id)
                    .map(|(p, source)| (p.port.clone(), source.clone())),
            );
            if let Some(body) = node.composite(defs) {
                let revision = node.instance.as_ref().filter(|_| node.kind == "published");
                if let Some(rev) = revision {
                    if stack.contains(rev) {
                        return Err(format!("Recursive published node: {rev:?}"));
                    }
                    stack.push(rev.clone());
                }
                let mapped = body
                    .inputs
                    .iter()
                    .filter_map(|(name, ports)| inputs.get(name).map(|src| (ports, src)))
                    .flat_map(|(ports, src)| ports.iter().map(move |p| (p.clone(), src.clone())))
                    .collect();
                let inner = self.walk(&body.graph, defs, &key, mapped, stack)?;
                if revision.is_some() {
                    stack.pop();
                }
                for (name, port) in &body.outputs {
                    if let Some(source) = resolve(&inner, &body.graph, defs, port) {
                        outputs.insert(Port::new(id, name), source.clone());
                        self.previews
                            .entry(key.clone())
                            .or_insert_with(|| source.clone());
                    }
                }
            } else {
                let ports = spec(&node.kind).map_or(&["out"][..], NodeSpec::outputs);
                for (index, &output) in ports.iter().enumerate() {
                    let mut pass_key = key.clone();
                    if index > 0 {
                        // Extra ports extend a leaf address; built-ins have no child graph.
                        pass_key.push(index as Id);
                    }
                    self.passes.push(Pass {
                        key: pass_key.clone(),
                        kind: node.kind.clone(),
                        output,
                        params: node.params.clone(),
                        inputs: if index + 1 == ports.len() {
                            std::mem::take(&mut inputs)
                        } else {
                            inputs.clone()
                        },
                    });
                    outputs.insert(Port::new(id, output), pass_key);
                }
                self.previews.insert(key.clone(), key);
            }
        }
        Ok(outputs)
    }
}

fn resolve<'a>(
    outputs: &'a Sockets,
    graph: &Graph,
    defs: &[Definition],
    port: &Port,
) -> Option<&'a Address> {
    outputs.get(port).or_else(|| {
        let node = graph.nodes.get(&port.node)?;
        (spec(&node.kind).is_none() && node.composite(defs).is_none())
            .then(|| outputs.get(&Port::new(port.node, "out")))
            .flatten()
    })
}

#[derive(Default)]
pub struct DirtyTracker {
    previous: BTreeMap<Address, Signature>,
}

#[derive(PartialEq)]
struct Signature {
    kind: String,
    output: &'static str,
    params: Params,
    inputs: BTreeMap<String, Address>,
}

impl DirtyTracker {
    pub fn update(&mut self, plan: &Evaluation) -> BTreeSet<Address> {
        let mut next = BTreeMap::new();
        let mut dirty = BTreeSet::new();
        for pass in &plan.passes {
            let signature = Signature {
                kind: pass.kind.clone(),
                output: pass.output,
                params: pass.params.clone(),
                inputs: pass.inputs.clone(),
            };
            if self.previous.get(&pass.key) != Some(&signature)
                || pass.inputs.values().any(|key| dirty.contains(key))
            {
                dirty.insert(pass.key.clone());
            }
            next.insert(pass.key.clone(), signature);
        }
        self.previous = next;
        dirty
    }
}
