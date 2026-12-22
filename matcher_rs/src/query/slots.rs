// A sparse set. Only the active entries own values. Clearing the entries
// invalidates every old index because lookup also checks the stored ID.
#[derive(Default)]
pub(super) struct Slots<T> {
    index: Vec<usize>,
    entries: Vec<(usize, T)>,
}

impl<T: Default> Slots<T> {
    pub(super) fn clear(&mut self) {
        self.entries.clear();
    }

    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn slot(&self, id: usize) -> Option<usize> {
        let at = *self.index.get(id)?;
        (self.entries.get(at)?.0 == id).then_some(at)
    }

    pub(super) fn get(&self, id: usize) -> Option<&T> {
        self.slot(id).map(|at| &self.entries[at].1)
    }

    pub(super) fn entry_or_default(&mut self, id: usize) -> &mut T {
        let at = self.slot(id).unwrap_or_else(|| {
            if id >= self.index.len() {
                self.index.resize(id + 1, usize::MAX);
            }
            let at = self.entries.len();
            self.index[id] = at;
            self.entries.push((id, T::default()));
            at
        });
        &mut self.entries[at].1
    }

    pub(super) fn drain(&mut self) -> impl Iterator<Item = (usize, T)> + '_ {
        self.entries.drain(..)
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (usize, &T)> + '_ {
        self.entries.iter().map(|(id, value)| (*id, value))
    }
}

#[cfg(test)]
#[path = "../../tests/unit/query/slots.rs"]
mod tests;
