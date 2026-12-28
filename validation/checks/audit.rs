use matcher_rs::{Matcher, Transform as T};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io::Write,
};
fn main() {
    let mut r = 0xc0ff33u64;
    let mut rand = |n| {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((r >> 22) as usize) % n
    };
    let src = [
        "a", "A", "b", "c", "ab", "t", "m", "e", "见", "国", "tm", "etm", "tm见e", "tme", "一",
        "二", "xi", "hua", "e见", "国国", "𠀀", "𠁔", "𐐨", "fire", "1", "3", "i", "ss", "ff",
        "abc", "s", "x", "ö", "a\u{301}",
    ];
    let edits = [
        "a",
        "a",
        "b",
        "e",
        "Ａ",
        "Ｂ",
        "x",
        "X",
        "ｂ",
        "ﬃ",
        "Ⅰ",
        "a-b",
        "中文",
        "一",
        "二",
        "3",
        "A",
        "𐐀",
        "𠀀",
        "𠁔",
        "𐐨",
        "🔥",
        "É",
        "e\u{301}",
        "İ",
        "™",
        "見",
        "⾒",
        "國",
        "国",
        "🈚",
        "㍿",
        "©",
        "ℹ",
        "İ",
        "ß",
        "⑴",
        "參",
        "ⓐ",
        "➊",
        "♿",
        "🅱",
        "🅰",
        "Ｆ",
        "ԁ",
        "-",
        "™見É",
        "™a-b",
        "，",
        " ",
        "\u{301}",
        "\u{315}",
        "\u{200d}",
        "\u{fe0f}",
        "\u{1f3fb}",
        "ß",
        "с",
        "аб",
        "ſ",
    ];
    let mut allflags = Vec::new();
    for i in 0..512 {
        if let Ok(t) = T::checked(i) {
            allflags.push(t)
        }
    }
    let mut output = std::io::BufWriter::new(std::io::stdout().lock());
    let mut queries = 0;
    for dict in 0..1500usize {
        let mut b = Matcher::builder();
        let homogeneous = T::checked((rand(32) as u16) | 6).unwrap();
        let n = 3 + rand(45);
        for j in 0..n {
            let flags = match dict % 7 {
                0..=2 => homogeneous,
                3 => {
                    homogeneous
                        | if j % 2 == 0 {
                            T::ROMANIZE_COMPACT
                        } else {
                            T::NONE
                        }
                }
                4 => homogeneous & T::checked(if j % 2 == 0 { 0x1d } else { 0x1f }).unwrap(),
                5 => T::checked((rand(32) as u16) | 4).unwrap(),
                _ => allflags[rand(allflags.len())],
            };
            let x = src[rand(src.len())];
            let y = src[rand(src.len())];
            let z = src[rand(src.len())];
            let term = match rand(if dict % 7 == 0 { 5 } else { 11 }) {
                0 => format!("{x}~{y}"),
                1 => format!("{x}&{y}"),
                2 => format!("{x}&{y}~{z}"),
                3 => format!("{x}|{y}~{z}"),
                4 => x.to_owned(),
                5 => format!("{x}{{1,2}}"),
                6 => format!("{x}{{2,}}&{y}~{z}"),
                7 => format!(r"\b{x}|{y}\b&{z}"),
                8 => format!("{x}|{y}{{1,3}}~{z}"),
                9 => format!("{x}{{1,}}&{y}{{0,1}}"),
                _ => format!("{x}|{x}&{y}~{z}"),
            };
            b = b.add_expression(j as u32, flags, term);
        }
        b = b.add_expression(1234567, homogeneous, "a&ab");
        let m = b.build().unwrap();
        for i in 0..24 {
            let count = rand(20) + if i % 4 == 0 { 40 } else { 0 };
            let mut text = String::new();
            for _ in 0..count {
                text.push_str(edits[rand(edits.len())]);
            }
            if i % 3 == 0 {
                text.push_str("™見Éa-b");
            }
            if i == 11 {
                text = "a-b ".repeat(100);
            }
            if i == 12 {
                text = "x".repeat(126) + "TM⾒Éa-b™";
            }
            if i == 13 {
                text = " ".repeat(128) + "™⾒Éa-bx";
            }
            if i == 14 {
                text = "a".repeat(1001) + "b";
            }
            let mut hits = m
                .find_all(&text)
                .into_iter()
                .map(|h| (h.start, h.end, h.id))
                .collect::<Vec<_>>();
            hits.sort_unstable();
            let mut ids = m.match_ids(&text);
            ids.sort_unstable();
            let mut hitids: Vec<_> = hits.iter().map(|&(_, _, id)| id).collect();
            hitids.sort_unstable();
            let first = m.find(&text).map(|h| (h.start, h.end, h.id));
            if ids != hitids
                || first != hits.first().copied()
                || m.is_match(&text) != !ids.is_empty()
                || !m
                    .find_any(&text)
                    .map_or(ids.is_empty(), |id| ids.contains(&id))
            {
                eprintln!(
                    "INCONSISTENT {dict} {i} text={text:?} ids={ids:?} hits={hits:?} first={first:?} any={:?}",
                    m.find_any(&text)
                );
            }
            let mut digest = DefaultHasher::new();
            ids.hash(&mut digest);
            hits.hash(&mut digest);
            first.hash(&mut digest);
            writeln!(output, "{dict} {i} {}", digest.finish()).unwrap();
            queries += 1;
        }
    }
    eprintln!("done {queries}");
}
