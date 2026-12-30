use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static CHECKED: AtomicUsize = AtomicUsize::new(0);
static CUT: AtomicUsize = AtomicUsize::new(0);
static EMPTY: AtomicUsize = AtomicUsize::new(0);
fn main() {
    use crate::compiler::{Compiled, RuleSpec};
    let mut state = 0x17C4_402A_AA55_8151u64;
    let mut draw = |range: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state >> 32) as usize) % range
    };
    let patterns = [
        r"\ba\b", "ab", "b", "x{2,}", "c&d", "c~d", "a|b&c|d", "abc~e", "xy{2}", "e|xy&d~b", "ß",
        "ffi", "Α", "z|s~e", "e&t~a", "d{3,}&a", "o{2}", "ﬃ", "Ａ", "🦀",
    ];
    let tokens = [
        "aa", "b", "ABC", " ", "", "-", "d", "xy", "e", "x", "o", "a", "Ａ", "C", "Α", "ß", "ﬃ",
        "Ｚ", "æ", "🦀", "e\u{301}", "ǆ", "s", "ab", "t",
    ];
    let mut total = 0;
    let mut tables = 0;
    let mut hits = Vec::new();
    for size in [12, 31, 64, 128, 192] {
        for round in 0..12 {
            let mut list = Vec::new();
            for i in 0..size {
                let t = if (i + round) % 2 == 0 {
                    Transform::NONE
                } else {
                    Transform::NORMALIZE
                };
                let text = match i {
                    0 => "a&b".to_string(),
                    1 => "b~x".to_string(),
                    2 => "b".to_string(),
                    _ if i < 27 => patterns[draw(patterns.len())].to_string(),
                    _ => format!("w{i:03}"),
                };
                list.push(RuleSpec {
                    id: u32::MAX - ((i * 37 + round) % 997) as u32,
                    kind: RuleKind::Expression,
                    transform: t,
                    text: text.into(),
                });
            }
            let m = Compiled::build(list).unwrap();
            if !m.facts.pending.is_empty() {
                tables += 1;
            }
            for doc in 0..256 {
                let mut s = String::new();
                for i in 0..(1 + draw(15)) {
                    if i == 1 {
                        s.push_str(
                            &".".repeat(
                                [0, 5, 32, 64, 120, 256, 510, 720, 945, 1023, 1030][doc % 11],
                            ),
                        );
                    }
                    if draw(8) == 0 {
                        s += &format!("w{:03}", draw(size));
                    }
                    s += tokens[draw(tokens.len())];
                }
                hits.clear();
                m.append_find_all(&s, &mut hits);
                let expected = hits.iter().copied().min_by_key(|m| (m.start, m.end, m.id));
                assert_eq!(
                    m.find(&s),
                    expected,
                    "size={size}, round={round}, doc={doc}, text={s:?}"
                );
                total += 1;
            }
        }
    }
    println!(
        "{} queries, {} compiled tables, {} entries, {} cuts, {} empty masks",
        total,
        tables,
        CHECKED.load(Relaxed),
        CUT.load(Relaxed),
        EMPTY.load(Relaxed)
    );
    assert!(CUT.load(Relaxed) > 0);
}
