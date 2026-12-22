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
        // This prefilter assumes a single mapping per flag. A protected emoji
        // pipeline uses different deletion and normalization mappings.
        if keys.iter().any(|(p, _)| p.protects_emoji()) {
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
        for stage in super::super::pipeline::STAGES.iter().copied().rev() {
            let mut mask = 0;
            for (i, (pipeline, _)) in keys.iter().enumerate() {
                if pipeline.bits() & stage.bit != 0 {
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
mod tests {
    use super::{Required, Step, Transform as P};

    #[test]
    fn compact_romanization_can_match_across_syllables() {
        let keys = [(P::ROMANIZE_CHAR, &['g', 'g'][..])];
        let filter = Required::build(&keys).unwrap();
        assert!(filter.possible("中国")); // zhong + guo
    }

    fn letter(c: char, keys: &[Vec<char>]) -> Step {
        let mut s = Step::default();
        for (i, key) in keys.iter().enumerate() {
            let bit = 1u32 << i;
            if key[0] == c {
                s.one |= bit;
            }
            if key.len() == 2 && key[1] == c {
                s.finish_one |= bit;
            }
            if key.len() == 3 {
                if key[1] == c {
                    s.advance |= bit;
                }
                if key[2] == c {
                    s.finish_two |= bit;
                }
            }
        }
        s
    }

    fn summarize(text: &[char], keys: &[Vec<char>]) -> Step {
        text.iter().fold(
            Step {
                empty: u32::MAX,
                ..Step::default()
            },
            |s, &c| s.then(letter(c, keys)),
        )
    }

    #[test]
    fn composition_matches_substrings_and_is_associative() {
        let keys: Vec<Vec<char>> = ["aa", "aba", "ba", "bbb", "abb", "bab"]
            .iter()
            .map(|s| s.chars().collect())
            .collect();
        let words: Vec<String> = keys.iter().map(|k| k.iter().collect()).collect();
        let alphabet = ['a', 'b', 'x'];
        for len in 0..=6 {
            for mut n in 0..3usize.pow(len) {
                let mut chars = Vec::new();
                for _ in 0..len {
                    chars.push(alphabet[n % 3]);
                    n /= 3;
                }
                let text: String = chars.iter().collect();
                let whole = summarize(&chars, &keys);
                let expected = words.iter().enumerate().fold(0u32, |bits, (i, key)| {
                    bits | if text.contains(key) { 1 << i } else { 0 }
                });
                assert_eq!(whole.found, expected, "{text:?}");
                for a in 0..=chars.len() {
                    for b in a..=chars.len() {
                        let x = summarize(&chars[..a], &keys);
                        let y = summarize(&chars[a..b], &keys);
                        let z = summarize(&chars[b..], &keys);
                        assert!(x.then(y).then(z) == whole, "left {text:?} {a} {b}");
                        assert!(x.then(y.then(z)) == whole, "right {text:?} {a} {b}");
                    }
                }
            }
        }
    }

    fn filter(keys: &[(P, Vec<char>)]) -> Option<Required> {
        let borrowed: Vec<_> = keys.iter().map(|(p, k)| (*p, k.as_slice())).collect();
        Required::build(&borrowed)
    }

    fn check(keys: &[(P, Vec<char>)], texts: &[String]) {
        let required = filter(keys).expect("BMP keys of length two or three");
        for text in texts {
            for (pipeline, key) in keys {
                // Transform::apply uses the real ordered mapping pipeline.
                let transformed = pipeline.apply(text);
                let needle: String = key.iter().collect();
                if transformed.contains(&needle) {
                    assert!(
                        required.possible(text),
                        "false negative: {pipeline:?} {needle:?} {text:?} -> {transformed:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn real_mapping_examples_and_cross_scalar_matches() {
        // Entries in process_map include NORM: ﬃ -> ffi, ß -> ss, Ａ -> a;
        // VARIANT_NORM: 國 -> 国, 臺 -> 台; EMOJI_NORM: 👩 -> woman,
        // U+200D -> empty. TEXT-DELETE includes '-' and space.
        assert_eq!(P::NORMALIZE.apply("ﬃßＡ"), "ffissa");
        assert_eq!(P::VARIANT_NORM.apply("國臺"), "国台");
        assert_eq!(P::EMOJI_NORM.apply("👩"), " woman");
        assert_eq!(P::DELETE.apply("a- b"), "ab");

        let keys: Vec<(P, Vec<char>)> = [
            (P::NORMALIZE, "ffi"), // Inside an expansion.
            (P::NORMALIZE, "iss"), // Across adjacent expansions.
            (P::NORMALIZE, "ssa"), // Expansion followed by fullwidth.
            (P::DELETE, "abc"),    // Across deleted punctuation.
            (P::VARIANT_NORM, "国台"),
            (P::EMOJI_NORM, "oma"), // Inside emoji expansion.
            (P::EMOJI_NORM, "man"), // Across a deleted joiner.
            (P::VARIANT_NORM_DELETE_NORMALIZE, "台a"),
            (P::VARIANT_NORM | P::ROMANIZE, "tai"),
        ]
        .into_iter()
        .map(|(p, s)| (p, s.chars().collect()))
        .collect();
        let texts = [
            "ﬃ",
            "ﬃß",
            "ßＡ",
            "a-b-c",
            "ab-c",
            "國臺",
            "👩",
            "ma\u{200d}n",
            "臺-Ａ",
            "臺",
            "🙂👩",
            "𠀀",
            "",
            "unrelated",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
        check(&keys, &texts);
    }

    #[test]
    fn all_stage_subsets_preserve_matches_for_generated_inputs() {
        let alphabet = [
            "a", "b", "c", "-", " ", "Ａ", "ﬃ", "ß", "國", "臺", "㑯", "👩", "\u{200d}", "❤",
            "\u{fe0f}", "🙂", "𠀀", "é", "Σ",
        ];
        let mut seed = 0x5eeda11u64;
        let mut texts: Vec<String> = [
            "a-b-c",
            "臺-Ａ",
            "ﬃßＡ",
            "👩\u{200d}❤",
            "國臺㑯",
            "abc",
            "🙂𠀀",
            "",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        for _ in 0..128 {
            let mut text = String::new();
            for _ in 0..12 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                text.push_str(alphabet[(seed >> 32) as usize % alphabet.len()]);
            }
            texts.push(text);
        }
        for bits in 0..512u16 {
            let pipeline = if bits == 0 {
                P::NONE
            } else {
                P::from_bits_retain(bits << 1)
            };
            // Mix masks in a single table. Keys are taken from actual
            // transformed outputs, including substrings spanning replacement
            // boundaries.
            let mut keys = Vec::<(P, Vec<char>)>::new();
            for (p, sample) in [
                (pipeline, "ﬃßＡ臺-國abc👩"),
                (P::DELETE, "a-b-c"),
                (P::EMOJI_NORM, "👩\u{200d}❤"),
                (P::VARIANT_NORM | P::NORMALIZE, "臺Ａ國"),
            ] {
                let output = p.apply(sample);
                let chars: Vec<_> = output.chars().filter(|&c| (c as usize) < 65536).collect();
                if chars.len() >= 2 {
                    keys.push((p, chars[..chars.len().min(3)].to_vec()));
                    if chars.len() >= 3 {
                        keys.push((p, chars[1..3].to_vec()));
                    }
                }
            }
            if pipeline.protects_emoji() {
                assert!(filter(&keys).is_none());
            } else {
                check(&keys, &texts);
            }
        }
    }

    #[test]
    fn conservative_astral_and_unsupported_keys() {
        let keys = vec![(P::NONE, "abc".chars().collect())];
        let required = filter(&keys).unwrap();
        assert!(!required.possible("xyz"));
        assert!(required.possible("abc"));
        assert!(required.possible("𠀀"));
        assert!(filter(&[(P::NONE, vec!['a'])]).is_none());
        assert!(filter(&[(P::NONE, vec!['a', '𠀀'])]).is_none());
        let too_many = vec![(P::NONE, vec!['a', 'b']); 33];
        assert!(filter(&too_many).is_none());
    }
}
