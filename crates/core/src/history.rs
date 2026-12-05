use crate::Material;

pub struct History<C = ()> {
    past: Vec<(Material, Option<C>)>,
    future: Vec<(Material, Option<C>)>,
    pending: Option<Material>,
}

impl<C> Default for History<C> {
    fn default() -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            pending: None,
        }
    }
}

impl<C> History<C> {
    pub fn begin(&mut self, doc: &Material) {
        if self.pending.is_none() {
            self.pending = Some(doc.clone());
        }
    }

    pub fn commit(&mut self, doc: &Material) {
        if let Some(before) = self.pending.take()
            && before != *doc
        {
            self.push(before, None);
        }
    }

    fn push(&mut self, before: Material, context: Option<C>) {
        if self.past.len() == 64 {
            self.past.remove(0);
        }
        self.past.push((before, context));
        self.future.clear();
    }

    pub fn replace(&mut self, doc: &mut Material, replacement: Material, previous_context: C) {
        self.commit(doc);
        self.push(std::mem::replace(doc, replacement), Some(previous_context));
    }

    pub fn step(
        &mut self,
        doc: &mut Material,
        redo: bool,
        swap_context: impl FnOnce(C) -> C,
    ) -> bool {
        self.commit(doc);
        let (from, to) = if redo {
            (&mut self.future, &mut self.past)
        } else {
            (&mut self.past, &mut self.future)
        };
        if let Some((next, context)) = from.pop() {
            to.push((std::mem::replace(doc, next), context.map(swap_context)));
            true
        } else {
            false
        }
    }
}

impl History {
    pub fn undo(&mut self, doc: &mut Material) -> bool {
        self.step(doc, false, |()| ())
    }

    pub fn redo(&mut self, doc: &mut Material) -> bool {
        self.step(doc, true, |()| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_document_context_only_across_document_replacement() {
        let mut history = History::default();
        let mut doc = Material::default();
        let mut file = "first.json";
        history.begin(&doc);
        doc.graph.add("solid", [0.0, 0.0]);
        let first = doc.clone();
        history.replace(
            &mut doc,
            Material::default(),
            std::mem::replace(&mut file, "second.json"),
        );
        assert!(history.step(&mut doc, false, |previous| std::mem::replace(
            &mut file, previous
        )));
        assert_eq!((doc.clone(), file), (first, "first.json"));
        assert!(history.step(&mut doc, false, |_| panic!(
            "Ordinary edit replaced file context"
        )));
        assert!(doc.graph.nodes.is_empty());
        assert!(history.step(&mut doc, true, |_| panic!(
            "Ordinary edit replaced file context"
        )));
        assert!(history.step(&mut doc, true, |next| std::mem::replace(&mut file, next)));
        assert!(doc.graph.nodes.is_empty());
        assert_eq!(file, "second.json");
    }
}
