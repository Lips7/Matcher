use super::{Required, Step, Transform as P};

#[test]
fn compact_romanization_can_match_across_syllables() {
    let keys = [(P::ROMANIZE_COMPACT, &['g', 'g'][..])];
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
    // Entries in process_map include NORMALIZE: ﬃ -> ffi, ß -> ss, Ａ -> a;
    // VARIANT: 國 -> 国, 臺 -> 台; EMOJI: 👩 -> woman,
    // U+200D -> empty. DELETE includes '-' and space.
    assert_eq!(P::NORMALIZE.apply("ﬃßＡ"), "ffissa");
    assert_eq!(P::VARIANT.apply("國臺"), "国台");
    assert_eq!(P::EMOJI.apply("👩"), "woman");
    assert_eq!(P::DELETE.apply("a- b"), "ab");

    let keys: Vec<(P, Vec<char>)> = [
        (P::NORMALIZE, "ffi"), // Inside an expansion.
        (P::NORMALIZE, "iss"), // Across adjacent expansions.
        (P::NORMALIZE, "ssa"), // Expansion followed by fullwidth.
        (P::DELETE, "abc"),    // Across deleted punctuation.
        (P::VARIANT, "国台"),
        (P::EMOJI, "oma"), // Inside emoji expansion.
        (P::EMOJI, "man"), // Across a deleted joiner.
        (P::VARIANT | P::DELETE | P::NORMALIZE, "台a"),
        (P::VARIANT | P::ROMANIZE, "tai"),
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
        let Ok(pipeline) = P::checked(bits) else {
            continue;
        };
        // Mix masks in a single table. Keys are taken from actual
        // transformed outputs, including substrings spanning replacement
        // boundaries.
        let mut keys = Vec::<(P, Vec<char>)>::new();
        for (p, sample) in [
            (pipeline, "ﬃßＡ臺-國abc👩"),
            (P::DELETE, "a-b-c"),
            (P::EMOJI, "👩\u{200d}❤"),
            (P::VARIANT | P::NORMALIZE, "臺Ａ國"),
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
        if pipeline.has_contextual_stages() {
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
