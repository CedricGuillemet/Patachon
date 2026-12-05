use crate::Material;

#[derive(Default)]
pub struct History {
    past: Vec<Material>,
    future: Vec<Material>,
    pending: Option<Material>,
}

impl History {
    pub fn begin(&mut self, doc: &Material) {
        if self.pending.is_none() {
            self.pending = Some(doc.clone());
        }
    }

    pub fn commit(&mut self, doc: &Material) {
        if let Some(before) = self.pending.take()
            && before != *doc
        {
            if self.past.len() == 64 {
                self.past.remove(0);
            }
            self.past.push(before);
            self.future.clear();
        }
    }

    pub fn undo(&mut self, doc: &mut Material) -> bool {
        self.commit(doc);
        if let Some(before) = self.past.pop() {
            self.future.push(std::mem::replace(doc, before));
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self, doc: &mut Material) -> bool {
        self.commit(doc);
        if let Some(after) = self.future.pop() {
            self.past.push(std::mem::replace(doc, after));
            true
        } else {
            false
        }
    }
}
