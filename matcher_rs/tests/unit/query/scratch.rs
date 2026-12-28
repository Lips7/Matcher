use super::{Bitmap, Gaps, Scratch};

#[test]
fn shared_counts_expire_on_view_epoch_wrap() {
    let mut scratch = Scratch::new();
    let epoch = scratch.begin_terms(1);
    assert!(!scratch.count(0, 2));
    assert!(scratch.count(0, 2));
    assert!(!scratch.count(0, 2));
    assert!(scratch.count(1024, 1));
    scratch.view_epoch = u32::MAX;
    assert_eq!(scratch.begin_terms(0), epoch);
    assert!(!scratch.count(0, 2));
    assert!(scratch.count(1024, 1));
}

#[test]
fn growing_bitmap_preserves_prior_words_and_expires_absent_words() {
    let mut bits = Bitmap::default();
    for _ in 0..3 {
        bits.begin(0);
        assert!(!bits.contains(2047));
        for id in [0, 2, 31, 2047, 32, 65] {
            assert!(bits.mark_growing(id));
            assert!(!bits.mark_growing(id));
        }
        for id in [0, 2, 31, 2047, 32, 65] {
            assert!(bits.contains(id));
        }
        assert!(!bits.contains(2048));
        bits.generation = u32::MAX;
    }
}

#[test]
fn deletion_cuts_exclude_both_endpoints_and_follow_ordered_ends() {
    let mut gaps = Gaps::default();
    let cuts = [0, 1, 31, 63, 64, 65, 126, 192, 192, 320];
    for cut in cuts {
        gaps.insert(cut);
    }
    {
        let mut test = gaps.gap_test();
        for end in 1..450 {
            for start in (0..end).rev() {
                assert_eq!(
                    test(&(start..end)),
                    cuts.iter().any(|&at| start < at && at < end),
                    "{start}..{end}"
                );
            }
        }
    }
    gaps.clear();
    assert!(!gaps.gap_test()(&(0..1000)));
    gaps.insert(1 << 20);
    gaps.clear();
    assert_eq!(gaps.0.capacity(), 0);
}

#[test]
fn first_joined_proof_preserves_vetoes_expansions_and_ties() {
    use crate::{Matcher, Transform as T};
    let raw = T::NORMALIZE;
    let both = raw | T::DELETE;
    let matcher = Matcher::builder()
        .add_expression(1, raw, "ffi")
        .add_expression(2, both, "f")
        .add_expression(3, raw, "bc")
        .add_expression(4, both, "abcd")
        .add_expression(5, raw, "m")
        .add_expression(6, both, "tail")
        .add_expression(7, both, "tail&more")
        .add_expression(8, raw, "bc~late")
        .add_expression(9, both, "bc")
        .add_expression(10, both, "pq&q")
        .add_expression(11, raw, "pq")
        .build()
        .unwrap();
    let mut scratch = Scratch::new();
    for n in [0, 64, 384, 4096] {
        for (text, id, word) in [
            ("雪，tail more bc late", 6, "tail"),
            ("bc tail more late", 3, "bc"),
            ("pq", 10, "pq"),
            ("abcD tail more", 4, "abcD"),
            ("ab-cD tail", 4, "ab-cD"),
            ("b-c bc", 9, "b-c"),
            ("™ bc", 5, "™"),
            ("ﬃ bc", 1, "ﬃ"),
        ] {
            let doc = format!("{}{}{}", "x".repeat(n), text, "x".repeat(n));
            let hit = matcher.compiled.first(&doc, &mut scratch).unwrap();
            assert_eq!((hit.id, &doc[hit.range()]), (id, word));
            if text.starts_with('雪') {
                assert_eq!(scratch.ranges.iter().count(), 1);
            }
            assert_eq!(
                Some(hit),
                matcher
                    .find_all(&doc)
                    .into_iter()
                    .min_by_key(|m| (m.start, m.end, m.id))
            );
        }
    }
}
