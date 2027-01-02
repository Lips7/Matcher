use super::{Bitmap, Gaps, Scratch};

#[test]
fn shared_counts_expire_on_view_epoch_wrap() {
    let mut scratch = Scratch::new();
    let epoch = scratch.begin_terms();
    assert!(!scratch.count(0, 2));
    assert!(scratch.count(0, 2));
    assert!(!scratch.count(0, 2));
    assert!(scratch.count(1024, 1));
    scratch.view_epoch = u32::MAX;
    assert_eq!(scratch.begin_terms(), epoch);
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
            let hit = matcher.general().first(&doc, &mut scratch).unwrap();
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

#[test]
fn joined_prefix_scans_keep_both_scopes_and_resolve_late_vetoes() {
    use crate::{Matcher, Transform as T};
    let raw = T::NORMALIZE;
    let both = raw | T::DELETE;
    let entries = [
        (13, raw, "ab~late"),
        (18, both, "ab~veto"),
        (27, raw, "ffib"),
        (36, both, "ib"),
        (47, both, "tm&ab"),
        (58, raw, "ab&bc"),
        (69, both, "ab&bc~late"),
        (70, raw, "ab~tm"),
        (81, both, "ab~tm"),
    ];
    let matcher = entries
        .into_iter()
        .fold(Matcher::builder(), |builder, (id, t, expr)| {
            builder.add_expression(id, t, expr)
        })
        .build()
        .unwrap();
    let individual = entries.map(|(id, t, expr)| {
        Matcher::builder()
            .add_expression(id, t, expr)
            .build()
            .unwrap()
    });
    assert!(matcher.general().joined_index("a-b").is_some());
    assert!(matcher.general().witness_index("a-b").is_none());
    assert!(matcher.general().witness_index("Ａ-b").is_some());
    // A witness can stop a compact scan with a cut inside the next
    // query's ordinary spelling. Reuse the very same scratch.
    let mut scratch = Scratch::new();
    assert_eq!(matcher.general().any("ﬃ---b", &mut scratch), Some(36));
    assert!(scratch.gaps.is_empty());
    let mut ids = Vec::new();
    matcher.general().all("ﬃb", &mut scratch, &mut ids);
    ids.sort_unstable();
    assert_eq!(ids, [27, 36]);

    for n in [0, 64, 124, 125, 126, 127, 128, 129, 384, 4096] {
        for sample in [
            "a-b ab",
            "a-b™",
            "™ ab",
            "a-bc v-e-t-o",
            "ﬃb",
            "ﬃ---b",
            "a-B----veto",
            "AB late veto ™",
            "a-b----",
            "ＡＢc",
            "a---------b-----------------c",
            "abccccccccccccccccccccccclateveto",
            "---",
        ] {
            let doc = format!("{}{}{}", "x".repeat(n), sample, "x".repeat(n));
            let expected: Vec<_> = individual.iter().filter_map(|m| m.find(&doc)).collect();
            let mut actual = matcher.find_all(&doc);
            actual.sort_by_key(|m| m.id);
            assert_eq!(actual, expected, "{n} {sample}");
            let mut ids = matcher.match_ids(&doc);
            ids.sort_unstable();
            assert!(
                ids.iter().copied().eq(expected.iter().map(|m| m.id)),
                "{n} {sample}"
            );
            assert_eq!(matcher.is_match(&doc), !ids.is_empty(), "{n} {sample}");
            let any = matcher.find_any(&doc);
            assert_eq!(any.is_some(), !ids.is_empty(), "{n} {sample}");
            assert!(any.is_none_or(|id| ids.contains(&id)), "{n} {sample}");
            assert_eq!(
                matcher.find(&doc),
                expected.into_iter().min_by_key(|m| (m.start, m.end, m.id)),
                "{n} {sample}"
            );
        }
    }
}

#[test]
fn literal_tiles_keep_the_first_hit_across_empty_views_and_scalar_expansions() {
    use crate::{Matcher, Transform as T, views::CACHE_BYTES};
    let both = T::NORMALIZE | T::DELETE;
    let matcher = Matcher::builder()
        .add_literal(5, both, "ffib")
        .add_literal(9, both, "ib")
        .add_literal(17, both, "猫a")
        .add_literal(41, both, "ab")
        .add_literal(50, both, "猫ab")
        .add_literal(99, both, "i")
        .build()
        .unwrap();
    for prefix in [CACHE_BYTES - 4, CACHE_BYTES - 3, CACHE_BYTES - 1] {
        let doc = format!(
            "{}ﬃ{}Ｂ猫Ａ{}b ffib",
            "x".repeat(prefix),
            "-".repeat(3 * CACHE_BYTES),
            "!".repeat(2 * CACHE_BYTES)
        );
        let b_end = doc.find('Ｂ').unwrap() + 'Ｂ'.len_utf8();
        let cat = doc.find('猫').unwrap();
        let ab_end = doc.find("b ").unwrap() + 1;
        let hits = matcher.find_all(&doc);
        let mut actual: Vec<_> = hits.iter().map(|m| (m.id, m.range())).collect();
        actual.sort_by_key(|&(id, _)| id);
        assert_eq!(
            actual,
            [
                (5, prefix..b_end),
                (9, prefix..b_end),
                (17, cat..cat + 6),
                (41, cat + 3..ab_end),
                (50, cat..ab_end),
                (99, prefix..prefix + 3),
            ]
        );
        assert_eq!(matcher.find(&doc).unwrap().id, 99);
    }
}

#[test]
fn largest_occurrence_threshold_saturates_without_wrapping() {
    let mut count = super::Count {
        epoch: 1,
        value: u32::MAX - 1,
    };
    assert_eq!(count.increment_until(1, u32::MAX), super::Progress::Reached);
    assert_eq!(count.increment_until(1, u32::MAX), super::Progress::Settled);
    assert!(count.reached(1, u32::MAX));
    assert_eq!(count.increment_until(2, u32::MAX), super::Progress::Pending);
    assert!(!count.reached(2, u32::MAX));
}

#[test]
fn last_fact_can_finish_a_witness_but_never_bypass_a_veto() {
    use crate::{Matcher, Transform as T};
    use std::ops::ControlFlow::{Break, Continue};

    let m = Matcher::builder()
        .add_expression(1, T::NONE, "sun&lake")
        .add_expression(2, T::NORMALIZE, "sun&lake~rain")
        .add_expression(3, T::NORMALIZE, "red&blue&green")
        .build()
        .unwrap();
    let c = m.general();
    let facts = |id| c.facts.conditions(&c.rules, id);
    let mut ids = super::Ids::default();
    let &[a, b] = facts(0) else { panic!() };
    for (first, last) in [(a, b), (b, a)] {
        ids.clear();
        assert_eq!(ids.notify(c, first, true), Continue(()));
        assert_eq!(ids.notify(c, first, true), Continue(()));
        assert_eq!(ids.notify(c, last, true), Break(0));
    }
    ids.clear();
    assert_eq!(ids.notify(c, a, true), Continue(()));
    ids.clear();
    assert_eq!(ids.notify(c, b, true), Continue(()));
    assert!(ids.matching_indices(c).next().is_none());

    ids.clear();
    for &fact in facts(1) {
        assert_eq!(ids.notify(c, fact, true), Continue(()));
    }
    assert!(ids.matching_indices(c).next().is_none());

    let &[a, b, d] = facts(2) else { panic!() };
    ids.clear();
    assert_eq!(ids.notify(c, d, true), Continue(()));
    assert_eq!(ids.notify(c, a, true), Continue(()));
    assert_eq!(ids.notify(c, b, true), Break(2));
}

#[test]
fn a_displaced_witness_survives_in_the_final_nominations() {
    use crate::{Matcher, Transform as T};
    let mut ids = super::Ids::default();
    let n = ids.waiting.len();
    let m = (0..=n)
        .fold(Matcher::builder(), |builder, i| {
            builder.add_expression(i as _, T::NONE, format!("left{i}&right{i}"))
        })
        .build()
        .unwrap();
    let c = m.general();
    let facts = |id| c.facts.conditions(&c.rules, id);
    let (i, j) = (0..n)
        .find_map(|i| {
            (i + 1..=n)
                .find(|&j| facts(i)[1] % n == facts(j)[1] % n)
                .map(|j| (i, j))
        })
        .unwrap();
    ids.clear();
    for fact in [facts(i)[0], facts(j)[0], facts(i)[1]] {
        assert!(ids.notify(c, fact, true).is_continue());
    }
    assert_eq!(ids.matching_indices(c).collect::<Vec<_>>(), [i]);
    assert_eq!(ids.notify(c, facts(j)[1], true).break_value(), Some(j));
}

#[test]
fn raw_expression_queries_reuse_scratch_across_proofs_and_vetoes() {
    use crate::{Matcher, Transform as T};
    let matcher = Matcher::builder()
        .add_expression(7, T::NONE, r"\bcat\b&dog~late")
        .add_expression(3, T::NONE, "dog{2,}")
        .add_expression(9, T::NONE, "dog|canine&cat")
        .build()
        .unwrap();
    assert!(matcher.general().raw_expression().is_some());
    for _ in 0..2 {
        for (text, expected) in [
            ("cat dog dog", vec![(3, 4, 11), (7, 0, 7), (9, 0, 7)]),
            ("cat", vec![]),
            ("catalog canine", vec![(9, 0, 14)]),
            ("cat dog late", vec![(9, 0, 7)]),
            ("dog dog", vec![(3, 0, 7)]),
        ] {
            let mut actual = matcher
                .find_all(text)
                .into_iter()
                .map(|h| (h.id, h.start, h.end))
                .collect::<Vec<_>>();
            actual.sort_unstable();
            assert_eq!(actual, expected, "{text}");
            assert_eq!(matcher.is_match(text), !expected.is_empty());
            assert_eq!(
                matcher.find(text).map(|h| (h.start, h.end, h.id)),
                expected
                    .iter()
                    .map(|&(id, start, end)| (start, end, id))
                    .min()
            );
            let mut ids = matcher.match_ids(text);
            ids.sort_unstable();
            assert!(
                ids.into_iter()
                    .eq(expected.into_iter().map(|(id, _, _)| id))
            );
        }
    }

    let rule = Matcher::builder()
        .add_expression(5, T::NONE, r"\bcat\b&dog~late")
        .build()
        .unwrap();
    let clear = format!("cat dog {}", "x".repeat(4096));
    let blocked = format!("{clear}late");
    assert_eq!(rule.general().deferred_veto(&clear), Some("late"));
    for text in [&blocked, &clear, &blocked] {
        let allowed = !text.ends_with("late");
        assert_eq!(rule.find_any(text), allowed.then_some(5));
        assert_eq!(rule.find(text).map(|h| h.range()), allowed.then_some(0..7));
        assert_eq!(rule.match_ids(text).len(), usize::from(allowed));
    }
}

#[test]
fn each_scope_retires_once_per_pattern_and_generation() {
    let mut bits = Bitmap::default();
    for _ in 0..2 {
        bits.begin(0);
        for id in [0, 15, 16, 31, 32, 1023, 1024] {
            assert_eq!(bits.mark_scopes(id, true), 2);
            assert_eq!(bits.mark_scopes(id, true), 0);
        }
        for id in [0, 15, 16, 31, 32, 1023, 1024] {
            assert_eq!(bits.mark_scopes(id, false), 1);
            assert_eq!(bits.mark_scopes(id, true), 0);
            assert_eq!(bits.mark_scopes(id, false), 0);
        }
        assert_eq!(bits.mark_scopes(14, false), 3);
        assert_eq!(bits.mark_scopes(14, true), 0);
    }
}

#[test]
fn shared_routes_count_subscriptions_before_merging_and_expire_with_terms() {
    use crate::{Matcher, Transform};

    let build = |n, last| {
        let mut builder = Matcher::builder();
        for id in 1..n {
            builder = builder.add_expression(id, Transform::NONE, "a{2,}");
        }
        builder
            .add_expression(n, Transform::NONE, last)
            .build()
            .unwrap()
    };
    for m in [build(7, "a{2,}"), build(8, r"\ba\b{2,}")] {
        assert!(m.general().groups[0].route_limits.is_empty());
    }
    let mixed = build(9, "a{9,}");
    assert_eq!(mixed.general().groups[0].route_limits.get(0), Some((0, 9)));
    let m = build(8, "a{2,}");
    let group = &m.general().groups[0];
    assert_eq!(group.targets[0].len(), 1);
    assert_eq!(group.route_limits.get(0), Some((0, 2)));

    let mut scratch = Scratch::new();
    for len in [64, 65] {
        assert!(scratch.begin_group(group, len));
        assert!(!scratch.saturated(group, 0));
        assert!(!scratch.saturated(group, 0));
        assert!(scratch.saturated(group, 0));
        assert!(!scratch.saturated(group, 1));
        scratch.view_epoch = u32::MAX;
    }
    assert!(!scratch.begin_group(group, 63));
    assert_eq!(scratch.view_epoch, 1);
    assert!(scratch.routes.is_empty());
}
