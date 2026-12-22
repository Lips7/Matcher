#[derive(Default)]
pub(crate) struct LiteralBits {
    pub(super) rules: Bitmap,
    pub(super) facts: Bitmap,
}

// Sparse queries use an inline set before acquiring a reusable bitmap.
pub(crate) struct Seen<'a> {
    len: usize,
    // IDs are indices below len, so usize::MAX is always a free slot.
    inline: [usize; 4],
    used: usize,
    bitmap: &'a mut Bitmap,
}

impl<'a> Seen<'a> {
    pub(crate) fn new(len: usize, bitmap: &'a mut Bitmap) -> Self {
        Self {
            len,
            inline: [usize::MAX; 4],
            used: 0,
            bitmap,
        }
    }

    // The next promotion advances the generation before consulting the bitmap.
    pub(crate) fn reset(&mut self) {
        self.inline.fill(usize::MAX);
        self.used = 0;
    }

    // Keep promotion and bitmap updates out of each monomorphized scan loop.
    #[inline(never)]
    pub(crate) fn insert(&mut self, id: usize) -> bool {
        if self.used > self.inline.len() {
            return self.bitmap.mark(id);
        }
        // Compare all four slots with a fixed-width membership check.
        if self.inline.contains(&id) {
            return false;
        }
        if let Some(next) = self.inline.get_mut(self.used) {
            *next = id;
            self.used += 1;
            return true;
        }
        self.promote();
        self.bitmap.mark(id)
    }

    #[cold]
    #[inline(never)]
    fn promote(&mut self) {
        observe!(BitmapPromotions);
        self.bitmap.begin(self.len);
        observe!(peak MaxBitmapWords,self.bitmap.words.capacity());
        for id in self.inline {
            self.bitmap.mark(id);
        }
        self.used += 1;
    }
}

// Each word is cleared on first use in its generation. Only promotion
// needs a new generation, so sparse results do not touch the bitmap.
#[derive(Default)]
pub(crate) struct Bitmap {
    generation: u32,
    // (generation, membership bits) for consecutive groups of 32 IDs.
    words: Vec<(u32, u32)>,
}

impl Bitmap {
    fn begin(&mut self, len: usize) {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.words.fill((0, 0));
            self.generation = 1;
        }
        let words = len.div_ceil(32);
        if self.words.len() < words {
            self.words.resize(words, (0, 0));
        }
    }

    #[inline]
    fn mark(&mut self, id: usize) -> bool {
        let slot = &mut self.words[id / 32];
        let mask = 1u32 << (id % 32);
        let old = if slot.0 == self.generation { slot.1 } else { 0 };
        *slot = (self.generation, old | mask);
        old & mask == 0
    }
}

#[cfg(test)]
mod tests {
    use super::{Bitmap, Seen};

    #[test]
    fn promotion_and_lane_reuse_preserve_distinct_ids() {
        let mut bitmap = Bitmap::default();
        let mut seen = Seen::new(100_000, &mut bitmap);
        for generation in 0..3 {
            for id in [0, 31, 32, 63] {
                assert!(seen.insert(id));
                assert!(!seen.insert(id));
            }
            assert_eq!(seen.bitmap.generation, generation);
            assert!(seen.insert(99_999));
            for id in [32, 0, 63, 99_999, 31] {
                assert!(!seen.insert(id));
            }
            assert!(seen.insert(33));
            seen.reset();
        }
    }

    #[test]
    fn generation_wrap_clears_words_outside_the_current_dictionary() {
        let mut bitmap = Bitmap::default();
        let fill = |bitmap: &mut Bitmap, len| {
            let mut seen = Seen::new(len, bitmap);
            for id in [0, 1, 2, 3, len - 1] {
                assert!(seen.insert(id));
            }
        };
        fill(&mut bitmap, 1024);
        bitmap.generation = u32::MAX;
        fill(&mut bitmap, 5);
        assert_eq!(bitmap.generation, 1);
        assert_eq!(bitmap.words[31], (0, 0));
        fill(&mut bitmap, 1024);
    }
}
