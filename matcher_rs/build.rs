use std::{collections::BTreeMap, env, fs, path::PathBuf};

const PAGE: usize = 256;
const UNICODE_PAGES: usize = 0x110000 / PAGE;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let data = PathBuf::from("process_map");
    println!("cargo:rerun-if-changed=process_map");

    for (name, sources, prefix) in [
        ("variant", &["VARIANT_NORM.txt"][..], false),
        ("normalize", &["NORM.txt", "NUM-NORM.txt"][..], false),
        ("romanize", &["ROMANIZE.txt"][..], true),
        ("romanize_char", &["ROMANIZE.txt"][..], false),
        ("emoji", &["EMOJI_NORM.txt"][..], true),
        ("delete", &["TEXT-DELETE.txt"][..], false),
    ] {
        let mut pairs = BTreeMap::<char, String>::new();
        for source in sources {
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
                let value = if prefix && !replacement.is_empty() {
                    format!(" {replacement}")
                } else {
                    replacement.to_owned()
                };
                pairs.insert(ch, value);
            }
        }

        if name == "normalize" {
            let ascii_lowercase_only =
                pairs
                    .iter()
                    .filter(|(ch, _)| ch.is_ascii())
                    .all(|(ch, value)| {
                        ch.is_ascii_uppercase() && value == &ch.to_ascii_lowercase().to_string()
                    })
                    && ('A'..='Z')
                        .all(|ch| pairs.get(&ch) == Some(&ch.to_ascii_lowercase().to_string()));
            fs::write(
                out.join("normalize_ascii_lowercase.rs"),
                format!(
                    "pub const NORMALIZE_ASCII_LOWERCASE_ONLY: bool = {ascii_lowercase_only};\n"
                ),
            )
            .unwrap();
        }

        let mut top = [0u16; UNICODE_PAGES];
        let mut pages = vec![0u16; PAGE];
        // Mapping zero is reserved for unchanged characters. Offset zero is
        // also a valid start for the first actual replacement.
        let mut offsets = vec![0u32];
        let mut values = String::new();
        for (ch, replacement) in pairs {
            let code = ch as usize;
            let page = &mut top[code / PAGE];
            if *page == 0 {
                *page = u16::try_from(pages.len() / PAGE).expect("Unicode pages fit u16");
                pages.resize(pages.len() + PAGE, 0);
            }
            pages[*page as usize * PAGE + code % PAGE] =
                u16::try_from(offsets.len()).expect("mapping IDs fit u16");
            values.push_str(&replacement);
            offsets.push(u32::try_from(values.len()).expect("transform strings fit u32"));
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
        fs::write(out.join(format!("{name}.values")), values).unwrap();
    }
}
