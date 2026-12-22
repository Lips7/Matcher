use std::ops::{ControlFlow, Range};

use daachorse::{DoubleArrayAhoCorasick, DoubleArrayAhoCorasickBuilder};

pub(super) type Bytewise = super::DoubleArray<DoubleArrayAhoCorasick<u32>>;

impl Bytewise {
    pub(super) fn build(literals: &[&str]) -> Option<Self> {
        // Diverse dictionary starts make the prefilter less selective.
        let index = DoubleArrayAhoCorasickBuilder::new()
            .use_prefilter(false)
            .build(literals.iter().copied())
            .ok()?;
        Some(Self::new(index, literals, ()))
    }

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        self.index.heap_bytes()
    }

    #[inline]
    pub(super) fn is_match(&self, text: &str) -> bool {
        self.index.find_iter(text).next().is_some()
    }

    #[inline]
    pub(super) fn first_pattern(&self, text: &str) -> Option<usize> {
        self.index
            .find_iter(text)
            .next()
            .map(|hit| hit.value() as usize)
    }

    #[inline]
    pub(super) fn occurrences<B>(
        &self,
        text: &str,
        mut on_hit: impl FnMut(usize, Range<usize>) -> ControlFlow<B>,
    ) -> ControlFlow<B> {
        for hit in self.index.find_overlapping_iter(text) {
            on_hit(hit.value() as usize, hit.start()..hit.end())?;
        }
        ControlFlow::Continue(())
    }
}

#[cfg(test)]
#[path = "../../tests/unit/search/bytewise.rs"]
mod tests;
