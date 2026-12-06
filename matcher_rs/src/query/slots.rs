//! Query state storage chosen before scanning a view.

#[cfg(feature = "_bench")]
use std::collections::HashMap;

pub(crate) trait Slots<T>: Default {
    fn begin(&mut self, len: usize);
    fn clear(&mut self);
    fn get(&self, index: usize) -> Option<&T>;
    fn at(&mut self, index: usize) -> &mut T;
}

pub(crate) trait Storage {
    type Slots<T: Default>: Slots<T>;

    // Limit scratch retained after an unusually dense sparse query.
    const RETAIN_LIMIT: usize = usize::MAX;
}

pub(crate) enum Dense {}

impl Storage for Dense {
    type Slots<T: Default> = Vec<T>;
}

impl<T: Default> Slots<T> for Vec<T> {
    fn begin(&mut self, len: usize) {
        if self.len() < len {
            self.resize_with(len, T::default);
        }
    }

    fn clear(&mut self) {
        Vec::clear(self);
    }

    #[inline]
    fn get(&self, index: usize) -> Option<&T> {
        Some(&self[index])
    }

    #[inline]
    fn at(&mut self, index: usize) -> &mut T {
        &mut self[index]
    }
}

#[cfg(feature = "_bench")]
pub(crate) enum Sparse {}

#[cfg(feature = "_bench")]
impl Storage for Sparse {
    type Slots<T: Default> = SparseSlots<T>;

    const RETAIN_LIMIT: usize = 4_096;
}

#[cfg(feature = "_bench")]
#[derive(Default)]
pub(crate) struct SparseSlots<T> {
    first: Option<(usize, T)>,
    rest: HashMap<usize, T>,
}

#[cfg(feature = "_bench")]
impl<T: Default> Slots<T> for SparseSlots<T> {
    fn begin(&mut self, _len: usize) {
        if self.rest.capacity() > Sparse::RETAIN_LIMIT {
            *self = Self::default();
        } else {
            self.clear();
        }
    }

    fn clear(&mut self) {
        self.first = None;
        self.rest.clear();
    }

    #[inline]
    fn get(&self, index: usize) -> Option<&T> {
        match &self.first {
            Some((first, value)) if *first == index => Some(value),
            Some(_) => self.rest.get(&index),
            None => None,
        }
    }

    #[inline]
    fn at(&mut self, index: usize) -> &mut T {
        let (first, value) = self.first.get_or_insert_with(|| (index, T::default()));
        if *first == index {
            value
        } else {
            self.rest.entry(index).or_default()
        }
    }
}
