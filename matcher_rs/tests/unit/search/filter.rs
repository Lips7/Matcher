use crate::{Matcher, Transform};

#[test]
fn small_dictionary_matches_each_start_and_fallback_tail() {
    let words = [
        "aaaab", "aaaabc", "aaaaaaac", "abc", "a🦀", "bcde", "cde", "xyz", "ab中文", "中文", "中a",
        "🦀😃", "é中", "字节", "éé", "zzzzz",
    ];
    for n in [4, 8, 9, 12, 16] {
        let m = words[..n]
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (i, w)| {
                b.add_literal((20 - i) as u32, Transform::NONE, *w)
            })
            .build()
            .unwrap();
        #[cfg(all(
            target_arch = "aarch64",
            target_feature = "neon",
            target_endian = "little"
        ))]
        if n >= 8 {
            assert!(matches!(
                m.compiled.plain_rules().unwrap().scan,
                crate::compiler::PlainIndex::Small(_)
            ));
        }
        for len in (0..=80).chain([127, 128, 129, 4095, 4096, 4097]) {
            for content in [
                "aaaabcde",
                "é中文xyz",
                "🦀😃aaaab",
                "cde🦀😃",
                "zzzzz中a",
                "",
            ] {
                let text = format!(
                    "{}{}{}{}",
                    ".".repeat(len),
                    content,
                    "a".repeat(128),
                    words[n - 1]
                );
                let mut expected: Vec<_> = words[..n]
                    .iter()
                    .enumerate()
                    .filter_map(|(i, w)| {
                        let start = text.find(*w)?;
                        Some((start, start + w.len(), (20 - i) as u32))
                    })
                    .collect();
                expected.sort_unstable();
                let mut got: Vec<_> = m
                    .find_all(&text)
                    .iter()
                    .map(|h| (h.start, h.end, h.id))
                    .collect();
                got.sort_unstable();
                assert_eq!(got, expected);
                assert_eq!(
                    m.find(&text).map(|h| (h.start, h.end, h.id)),
                    expected.first().copied()
                );
                let mut ids = m.match_ids(&text);
                ids.sort_unstable();
                let mut expected_ids: Vec<_> = expected.iter().map(|v| v.2).collect();
                expected_ids.sort_unstable();
                assert_eq!(ids, expected_ids);
                assert!(m.find_any(&text).is_some_and(|id| ids.contains(&id)));
            }
        }
    }
}
