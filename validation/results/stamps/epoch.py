from pathlib import Path
p=Path('matcher_rs/src/query/scratch.rs')
s=p.read_text()
a=s.index('// Sparse queries')
b=s.index('// A sparse set.',a)
s=s[:a]+'''pub(crate) struct Seen<'a> {
    bitmap: &'a mut Bitmap,
}

impl<'a> Seen<'a> {
    pub(crate) fn new(_len: usize, bitmap: &'a mut Bitmap) -> Self {
        bitmap.begin(0);
        Self { bitmap }
    }

    pub(crate) fn restart(&mut self, first: usize) {
        self.bitmap.begin(0);
        self.bitmap.mark_growing(first);
    }

    #[inline(never)]
    pub(crate) fn insert(&mut self, id: usize) -> bool {
        self.bitmap.mark_growing(id)
    }
}

#[derive(Default)]
pub(crate) struct Bitmap {
    generation: u32,
    words: Vec<u32>,
}

impl Bitmap {
    pub(crate) fn begin(&mut self, _len: usize) {
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.words.fill(0);
            self.generation = 1;
        }
    }

    #[inline]
    pub(crate) fn contains(&self, id: usize) -> bool {
        self.words.get(id) == Some(&self.generation)
    }

    #[inline]
    pub(crate) fn mark_growing(&mut self, id: usize) -> bool {
        if self.words.len() <= id {
            self.grow(id);
        }
        std::mem::replace(&mut self.words[id], self.generation) != self.generation
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self, id: usize) {
        self.words.resize((id+1).next_power_of_two(), 0);
    }
}

'''+s[b:]
p.write_text(s)
