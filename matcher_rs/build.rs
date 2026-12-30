use std::{collections::BTreeMap, env, fs, path::PathBuf};

#[path = "src/views/flags.rs"]
mod flags;
use flags::Transform as T;

const PAGE: usize = 256;
const UNICODE_PAGES: usize = 0x110000 / PAGE;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let data = PathBuf::from("process_map");
    println!("cargo:rerun-if-changed=process_map");
    println!("cargo:rerun-if-changed=src/views/flags.rs");

    // Bit 0 classifies the original scalar. Bits 1 and 2 classify the
    // last and first scalar after normalization, respectively.
    let word = |c: char| u8::from(c == '_' || c.is_alphanumeric());
    let mut edges: Vec<_> = (0..=char::MAX as u32)
        .map(|i| char::from_u32(i).map_or(0, |ch| 7 * word(ch)))
        .collect();

    // Both romanization modes share a dictionary and differ only in spacing.
    let mut scalar_mask = vec![0u16; UNICODE_PAGES * PAGE];
    let mut covered = 0;
    for (name, source, flags) in [
        ("variant", "VARIANT.txt", T::VARIANT),
        ("delete", "DELETE.txt", T::DELETE),
        ("normalize", "NORMALIZE.txt", T::NORMALIZE),
        ("diacritic", "DIACRITIC.txt", T::DIACRITIC),
        ("confusable", "CONFUSABLE.txt", T::CONFUSABLE),
        ("digit", "DIGIT.txt", T::DIGIT),
        (
            "romanize",
            "ROMANIZE.txt",
            T::ROMANIZE | T::ROMANIZE_COMPACT,
        ),
        ("emoji", "EMOJI.txt", T::EMOJI),
    ] {
        covered |= flags.bits();
        let mut pairs = BTreeMap::<char, String>::new();
        let input = fs::read_to_string(data.join(source)).expect("read transform data");
        for line in input.lines().filter(|line| !line.is_empty()) {
            if name == "delete" {
                let hex = line.strip_prefix("U+").expect("delete codepoint");
                let codepoint = u32::from_str_radix(hex, 16).expect("hexadecimal codepoint");
                if let Some(ch) = char::from_u32(codepoint) {
                    pairs.insert(ch, String::new());
                }
                continue;
            }
            let (key, replacement) = line.split_once('\t').expect("tab-separated transform");
            let mut chars = key.chars();
            let ch = chars.next().expect("transform key");
            assert!(chars.next().is_none(), "non-scalar transform key");
            let value = if matches!(name, "romanize" | "emoji") && !replacement.is_empty() {
                format!(" {} ", replacement.trim())
            } else {
                replacement.to_owned()
            };
            assert!(
                pairs.insert(ch, value).is_none(),
                "duplicate key {ch:?} in {name}"
            );
        }

        if name == "emoji" {
            // Emoji and ligatures often share the same UTF-8 lead byte.
            let mut probes = Vec::new();
            for (&ch, value) in &pairs {
                if value.is_empty() {
                    if ch.len_utf8() < 3 {
                        probes.clear();
                        break;
                    }
                    probes.push(ch.encode_utf8(&mut [0; 4]).as_bytes()[2]);
                }
            }
            probes.sort_unstable();
            probes.dedup();
            fs::write(out.join("emoji.delete_probes.rs"), format!("&{probes:?}")).unwrap();
        }

        if name == "normalize" {
            // BTreeMap iteration assigns bits in scalar order, independent
            // of the order of rows in the input file.
            // Exact pairs need one private bit per admitted lead. An
            // additional lead stays on the general projection. For
            // supplementary keys the middle pair is a rejection filter
            // only, so its bits may be shared without missing an edit.
            let mut folds = [[0u8; 64]; 4];
            let mut used = 0usize;
            let mut supplement = 0usize;
            for (&ch, value) in &pairs {
                let mut bytes = [0; 4];
                ch.encode_utf8(&mut bytes);
                let [a, b, c, _] = bytes.map(|b| usize::from(b & 63));
                if ch.len_utf8() == 2
                    && value.len() == 2
                    && value.chars().count() == 1
                    && value.chars().next().unwrap() as u32 == ch as u32 + 32
                {
                    if folds[0][a] == 0 && used < 8 {
                        folds[0][a] = 1 << used;
                        used += 1;
                    }
                    folds[1][b] |= folds[0][a];
                }
                if ch.len_utf8() == 4 {
                    if folds[2][b] == 0 {
                        folds[2][b] = 1 << (supplement % 8);
                        supplement += 1;
                    }
                    folds[3][c] |= folds[2][b];
                }
            }
            fs::write(out.join("normalize_aligned.bin"), folds.as_flattened()).unwrap();

            let ascii_lowercase_only =
                pairs
                    .iter()
                    .filter(|(ch, _)| ch.is_ascii())
                    .all(|(ch, value)| {
                        ch.is_ascii_uppercase() && value == &ch.to_ascii_lowercase().to_string()
                    })
                    && ('A'..='Z')
                        .all(|ch| pairs.get(&ch) == Some(&ch.to_ascii_lowercase().to_string()));
            // Unmapped scalars cannot introduce ASCII uppercase bytes. This
            // permits ASCII-insensitive search on a fully normalized view.
            let no_ascii_uppercase = pairs
                .values()
                .all(|value| !value.bytes().any(|byte| byte.is_ascii_uppercase()));
            fs::write(
                out.join("normalize_ascii_lowercase.rs"),
                format!(
                    "pub const NORMALIZE_ASCII_LOWERCASE_ONLY: bool = {ascii_lowercase_only};\npub const NORMALIZE_NO_ASCII_UPPERCASE_OUTPUT: bool = {no_ascii_uppercase};\n"
                ),
            )
            .unwrap();
        }

        for (&ch, value) in &pairs {
            let mask = &mut scalar_mask[ch as usize];
            *mask |= flags.bits();
            if flags == T::NORMALIZE {
                let left = value.chars().next_back().unwrap_or(ch);
                let right = value.chars().next().unwrap_or(ch);
                edges[ch as usize] = word(ch) | (word(left) << 1) | (word(right) << 2);
                if !ch.is_ascii() {
                    *mask |= flags::NON_ASCII_NORMALIZE_KEY;
                    if value
                        .bytes()
                        .any(|b| !b.is_ascii() || b.is_ascii_alphanumeric())
                    {
                        *mask |= flags::NON_SEPARATOR_FOLD;
                    }
                }
                if !value.is_ascii() {
                    *mask |= flags::NON_ASCII_FOLD;
                }
                // One mask bit lets the prefix scanner test both conditions.
                if !value.is_ascii() || word(left) != word(ch) || word(right) != word(ch) {
                    *mask |= flags::NON_ASCII_OR_EDGE_FOLD;
                }
            }
        }
        let ascii_keys = pairs.keys().any(|ch| ch.is_ascii());
        fs::write(
            out.join(format!("{name}.ascii_keys.rs")),
            ascii_keys.to_string(),
        )
        .unwrap();

        let mut top = [0u16; UNICODE_PAGES];
        let mut pages = vec![0u16; PAGE];
        // Mapping zero is reserved for unchanged characters. Offset zero is
        // also a valid start for the first actual replacement.
        let mut offsets = vec![0u32];
        let mut values = String::new();
        let mut ids = BTreeMap::<&str, u16>::new();
        for (&ch, replacement) in &pairs {
            let code = ch as usize;
            let page = &mut top[code / PAGE];
            if *page == 0 {
                *page = u16::try_from(pages.len() / PAGE).expect("Unicode pages fit u16");
                pages.resize(pages.len() + PAGE, 0);
            }
            let id = *ids.entry(replacement.as_str()).or_insert_with(|| {
                let id = u16::try_from(offsets.len()).expect("mapping IDs fit u16");
                values.push_str(replacement);
                offsets.push(u32::try_from(values.len()).expect("transform strings fit u32"));
                id
            });
            pages[*page as usize * PAGE + code % PAGE] = id;
        }
        fs::write(
            out.join(format!("{name}.top")),
            top.into_iter()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
        )
        .unwrap();
        fs::write(
            out.join(format!("{name}.pages")),
            pages
                .into_iter()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
        )
        .unwrap();
        fs::write(
            out.join(format!("{name}.offsets")),
            offsets
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>(),
        )
        .unwrap();
        // Short replacements can read one whole 8-byte word, even at
        // the last offset. An empty pool still identifies deletion.
        if !values.is_empty() {
            values.push_str("\0\0\0\0\0\0\0");
        }
        fs::write(out.join(format!("{name}.values")), values).unwrap();
    }
    fs::write(out.join("word_edges.bin"), edges).unwrap();
    // For each transform, classify the UTF-8 lead byte and the top three
    // payload bits of its successor. ASCII keys ignore the following byte.
    let mut prefixes = [[0u8; 256]; u16::BITS as usize];
    for (code, &keys) in scalar_mask.iter().enumerate().filter(|&(_, m)| *m != 0) {
        let ch = char::from_u32(code as u32).unwrap();
        let mut bytes = [0; 4];
        ch.encode_utf8(&mut bytes);
        let class = if ch.is_ascii() {
            u8::MAX
        } else {
            1 << ((bytes[1] & 63) >> 3)
        };
        for (bit, table) in prefixes.iter_mut().enumerate() {
            if keys & (1 << bit) != 0 {
                table[bytes[0] as usize] |= class;
            }
        }
    }
    fs::write(out.join("transform_prefix.bin"), prefixes.as_flattened()).unwrap();
    fs::write(
        out.join("transform_scalar_mask.bin"),
        scalar_mask
            .into_iter()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    assert_eq!(covered, T::MASK);
}
