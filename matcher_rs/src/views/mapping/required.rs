use std::collections::HashMap;

use super::Transform;

// One bit per key. For each source scalar, the two live masks represent
// matching prefixes of length one and two. A deletion carries both across.
// A replacement may complete a key internally, or from either live prefix.
#[derive(Clone, Copy, Default, Hash, PartialEq, Eq)]
struct Step {
    one: u32,
    two: u32,
    advance: u32,
    finish_one: u32,
    finish_two: u32,
    empty: u32,
    found: u32,
}

impl Step {
    // Concatenate the two replacement strings without constructing either.
    fn then(self, next: Self) -> Self {
        Self {
            one: next.one | (self.one & next.empty),
            two: next.two | (self.two & next.empty) | (self.one & next.advance),
            advance: (self.advance & next.empty) | (self.empty & next.advance),
            finish_one: self.finish_one
                | (self.empty & next.finish_one)
                | (self.advance & next.finish_two),
            finish_two: self.finish_two | (self.empty & next.finish_two),
            empty: self.empty & next.empty,
            found: self.found
                | next.found
                | (self.one & next.finish_one)
                | (self.two & next.finish_two),
        }
    }

    // Only keys whose pipeline includes this stage use its replacement.
    fn replace(&mut self, other: Self, mask: u32) {
        let pick = |old, new| (old & !mask) | (new & mask);
        self.one = pick(self.one, other.one);
        self.two = pick(self.two, other.two);
        self.advance = pick(self.advance, other.advance);
        self.finish_one = pick(self.finish_one, other.finish_one);
        self.finish_two = pick(self.finish_two, other.finish_two);
        self.empty = pick(self.empty, other.empty);
        self.found = pick(self.found, other.found);
    }
}

pub(crate) struct Required {
    codes: Box<[u16]>,
    steps: Box<[Step]>,
}

impl Required {
    pub(crate) fn build(keys: &[(Transform, &[char])]) -> Option<Self> {
        // This prefilter assumes a single mapping per flag. Skip pipelines
        // with extra edits or context-dependent mappings.
        if keys.iter().any(|(p, key)| {
            p.has_contextual_stages() || key.len() < 2 || key.iter().any(|&ch| ch as u32 > 0xffff)
        }) {
            return None;
        }
        let mut table = vec![Step::default(); 65536];
        for (i, &(_, key)) in keys.iter().enumerate() {
            let bit = 1u32.checked_shl(i as u32)?;
            let [a, b, rest @ ..] = key else { return None };
            table.get_mut(*a as usize)?.one |= bit;
            if let [c] = rest {
                table.get_mut(*b as usize)?.advance |= bit;
                table.get_mut(*c as usize)?.finish_two |= bit;
            } else {
                table.get_mut(*b as usize)?.finish_one |= bit;
            }
        }

        // Work backwards. Compute each interned replacement once using the
        // suffix table before updating any entry for this stage.
        for stage in super::super::pipeline::STAGES.iter().rev() {
            let stage = stage.mapping;
            let mut mask = 0;
            for (i, (pipeline, _)) in keys.iter().enumerate() {
                if pipeline.contains(stage.flag) {
                    mask |= 1 << i;
                }
            }
            if mask == 0 {
                continue;
            }
            let identity = Step {
                empty: u32::MAX,
                ..Step::default()
            };
            let mut actions = vec![Step::default()];
            for pair in stage.offsets.windows(2) {
                let range =
                    u32::from_le_bytes(pair[0]) as usize..u32::from_le_bytes(pair[1]) as usize;
                actions.push(stage.output(&stage.values[range]).chars().fold(
                    identity,
                    |acc, ch| {
                        let action = table.get(ch as usize).copied().unwrap_or(Step {
                            found: u32::MAX,
                            ..Step::default()
                        });
                        acc.then(action)
                    },
                ));
            }
            for (chunk, &page) in table.as_chunks_mut::<256>().0.iter_mut().zip(stage.top) {
                let start = usize::from(u16::from_le_bytes(page)) * 256;
                if start == 0 {
                    continue;
                }
                for (step, &id) in chunk.iter_mut().zip(&stage.pages[start..start + 256]) {
                    if id != [0; 2] {
                        step.replace(actions[usize::from(u16::from_le_bytes(id))], mask);
                    }
                }
            }
        }

        let mut ids = HashMap::new();
        let mut codes = vec![0u16; table.len()];
        let mut steps = vec![Step::default()];
        for (code, step) in codes.iter_mut().zip(table) {
            if step == Step::default() {
                continue;
            }
            let id = *ids.entry(step).or_insert_with(|| {
                steps.push(step);
                steps.len() - 1
            });
            *code = u16::try_from(id).ok()?;
        }
        Some(Self {
            codes: codes.into_boxed_slice(),
            steps: steps.into_boxed_slice(),
        })
    }

    pub(crate) fn possible(&self, text: &str) -> bool {
        let (mut one, mut two) = (0, 0);
        for ch in text.chars() {
            let Some(&id) = self.codes.get(ch as usize) else {
                return true;
            };
            let step = &self.steps[usize::from(id)];
            if step.found | (one & step.finish_one) | (two & step.finish_two) != 0 {
                return true;
            }
            two = step.two | (two & step.empty) | (one & step.advance);
            one = step.one | (one & step.empty);
        }
        false
    }

    #[cfg(feature = "diagnostics")]
    pub(crate) fn heap_bytes(&self) -> usize {
        size_of_val(&*self.codes) + size_of_val(&*self.steps) + size_of::<Self>()
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/views/mapping/required.rs"]
mod tests;
