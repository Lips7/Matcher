#[derive(Default)]
pub(crate) struct LiteralBits {
    pub(super) rules: Vec<u64>,
    pub(super) facts: Vec<u64>,
}

// Sparse queries use an inline set before acquiring a reusable bitmap.
pub(crate) struct Seen<'a> {
    len: usize,
    inline: [usize; 8],
    used: usize,
    bitmap: &'a mut Vec<u64>,
}

impl<'a> Seen<'a> {
    pub(crate) fn new(len: usize, bitmap: &'a mut Vec<u64>) -> Self {
        Self {
            len,
            inline: [0; 8],
            used: 0,
            bitmap,
        }
    }

    // Promotion clears the bitmap before it is reused.
    pub(crate) fn reset(&mut self) {
        self.used = 0;
    }

    pub(crate) fn insert(&mut self, id: usize) -> bool {
        if self.used > self.inline.len() {
            return mark(self.bitmap, id);
        }
        if self.inline[..self.used].contains(&id) {
            return false;
        }
        if let Some(next) = self.inline.get_mut(self.used) {
            *next = id;
            self.used += 1;
            return true;
        }
        self.promote();
        mark(self.bitmap, id)
    }

    #[cold]
    #[inline(never)]
    fn promote(&mut self) {
        self.bitmap.clear();
        self.bitmap.resize(self.len.div_ceil(64), 0);
        for id in self.inline {
            mark(self.bitmap, id);
        }
        self.used += 1;
    }
}

#[inline]
fn mark(bits: &mut [u64], id: usize) -> bool {
    let word = &mut bits[id / 64];
    let bit = 1 << (id % 64);
    let fresh = *word & bit == 0;
    *word |= bit;
    fresh
}
