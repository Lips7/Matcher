//! Sparse or direct storage for positional evidence in reusable query scratch.
use std::{collections::HashMap, iter::from_fn};

pub(super) struct Slots<T> {
    direct: bool,
    dense: Vec<Option<T>>,
    touched: Vec<usize>,
    sparse: HashMap<usize, T>,
}

impl<T> Default for Slots<T> {
    fn default() -> Self {
        Self {
            direct: true,
            dense: Vec::new(),
            touched: Vec::new(),
            sparse: HashMap::new(),
        }
    }
}

impl<T: Default> Slots<T> {
    pub(super) fn begin(&mut self, limit: usize) {
        for id in self.touched.drain(..) {
            self.dense[id] = None;
        }
        if !self.direct {
            self.sparse.clear();
        }
        self.direct = limit <= 4_096;
    }

    pub(super) fn is_empty(&self) -> bool {
        if self.direct {
            self.touched.is_empty()
        } else {
            self.sparse.is_empty()
        }
    }

    pub(super) fn get(&self, id: usize) -> Option<&T> {
        if self.direct {
            self.dense.get(id).and_then(Option::as_ref)
        } else {
            self.sparse.get(&id)
        }
    }

    pub(super) fn entry_or_default(&mut self, id: usize) -> &mut T {
        if self.direct {
            if id >= self.dense.len() {
                self.dense.resize_with(id + 1, || None);
            }
            let slot = &mut self.dense[id];
            if slot.is_none() {
                self.touched.push(id);
            }
            slot.get_or_insert_with(T::default)
        } else {
            self.sparse.entry(id).or_default()
        }
    }

    pub(super) fn drain(&mut self) -> impl Iterator<Item = (usize, T)> + '_ {
        let direct = self.direct;
        let dense = &mut self.dense;
        let touched = &mut self.touched;
        let mut sparse = (!direct).then(|| self.sparse.drain());
        from_fn(move || {
            if direct {
                touched
                    .pop()
                    .map(|id| (id, dense[id].take().expect("touched slot")))
            } else {
                sparse.as_mut().and_then(Iterator::next)
            }
        })
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (usize, &T)> + '_ {
        let direct = self.direct;
        let mut touched = self.touched.iter();
        let mut sparse = (!direct).then(|| self.sparse.iter());
        from_fn(move || {
            if direct {
                touched
                    .next()
                    .map(|&id| (id, self.dense[id].as_ref().expect("touched slot")))
            } else {
                sparse
                    .as_mut()
                    .and_then(Iterator::next)
                    .map(|(&id, value)| (id, value))
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Slots;

    #[test]
    fn transitions_reset_only_touched_values() {
        let mut slots = Slots::<usize>::default();
        slots.begin(4);
        assert!(slots.is_empty());
        *slots.entry_or_default(2) = 7;
        *slots.entry_or_default(2) += 1;
        *slots.entry_or_default(0) = 3;
        assert_eq!(slots.iter().count(), 2);
        assert!(slots.drain().next().is_some());
        slots.begin(5_000);
        assert!(slots.is_empty());
        *slots.entry_or_default(4_999) = 11;
        assert_eq!(slots.iter().collect::<Vec<_>>(), vec![(4_999, &11)]);
        slots.begin(3);
        assert!(slots.is_empty());
        *slots.entry_or_default(2) = 13;
        assert_eq!(slots.drain().collect::<Vec<_>>(), vec![(2, 13)]);
        slots.begin(0);
        assert!(slots.is_empty());
    }
}
