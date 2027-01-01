use std::borrow::Cow;

use crate::{
    Matcher, Transform,
    compiler::{GeneralRules, RuleSpec},
};

fn compile(words: &[String]) -> GeneralRules {
    GeneralRules::fixture(
        words
            .iter()
            .enumerate()
            .map(|(id, word)| RuleSpec {
                kind: crate::RuleKind::Expression,
                transform: Transform::NONE,
                id: id as u32,
                text: Cow::Owned(word.clone()),
            })
            .collect(),
    )
}

fn words(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("p{i:02}&q{i:02}~v{i:02}")).collect()
}

#[test]
fn masked_limits_and_priorities() {
    let ordinary = compile(&words(3));
    assert!(ordinary.groups[0].local_masks().unwrap().collect_heads);
    let shared = compile(&["bank~stop", "ank~stop", "nk~stop"].map(str::to_owned));
    assert!(!shared.groups[0].local_masks().unwrap().collect_heads);
    assert!(compile(&words(4)).groups[0].local_masks().is_some());
    assert!(compile(&words(64)).groups[0].local_masks().is_some());
    assert!(compile(&words(65)).groups[0].local_masks().is_none());
    let direct = (0..4).map(|i| format!("p{i}&q{i}")).collect::<Vec<_>>();
    assert!(compile(&direct).direct_proofs());
    for n in [32, 63, 64, 65] {
        let shared = (0..n)
            .map(|i| format!("common&tag{i:02}~blocked"))
            .collect::<Vec<_>>();
        let compiled = compile(&shared);
        assert!(compiled.groups[0].local_anchors().is_some());
        assert_eq!(compiled.groups[0].local_masks().is_some(), n <= 64);
    }
    let mut invalid = words(4);
    for expr in ["a&b&c&d~x", "a{2,}~x", r"\ba\b&b~x"] {
        invalid[0] = expr.to_owned();
        assert!(
            compile(&invalid).groups[0].local_masks().is_none(),
            "{expr}"
        );
    }
}

fn satisfied(expr: &str, text: &str) -> bool {
    let mut parts = expr.split('~');
    let positives = parts.next().unwrap();
    let hit = |segment: &str| segment.split('|').any(|word| text.contains(word));
    positives.split('&').all(hit) && !parts.any(hit)
}

#[test]
fn masked_matches_oracle() {
    let rules = [
        "a|ab&a|bc~bad",
        "ab&bc&c~stop~bad",
        "a&b~ab",
        "b|bc&c",
        "ab&c~stop",
        "abc&bc~bad",
    ];
    let compiled = compile(&rules.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert!(compiled.groups[0].local_masks().is_some());
    let matcher = rules
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, s)| {
            b.add_expression(i as u32, Transform::NONE, *s)
        })
        .build()
        .unwrap();
    for text in [
        "",
        "x",
        "a",
        "ab",
        "abc",
        "abc bad",
        "abc stop",
        "abc bad stop",
        "a b c",
        "bc",
        "ab ab ab",
        "zabcx",
        "bad abc",
    ] {
        let expected: Vec<_> = rules
            .iter()
            .enumerate()
            .filter(|(_, rule)| satisfied(rule, text))
            .map(|(id, _)| id as u32)
            .collect();
        let all = matcher.match_ids(text);
        let mut actual: Vec<_> = all.to_vec();
        actual.sort_unstable();
        assert_eq!(actual, expected, "{text}");
        assert_eq!(matcher.is_match(text), !expected.is_empty());
        assert_eq!(matcher.find_any(text).is_some(), !expected.is_empty());
        if let Some(first) = matcher.find(text) {
            assert!(all.contains(&first.id));
            assert!(text.get(first.start..first.end).is_some());
        } else {
            assert!(expected.is_empty());
        }
        let mut output = Vec::new();
        matcher.match_ids_into(text, &mut output);
        matcher.match_ids_into(text, &mut output);
        assert_eq!(output.len(), expected.len());
    }
}

#[test]
fn masked_high_bit_and_veto() {
    let rules = words(64);
    assert!(compile(&rules).groups[0].local_masks().is_some());
    let matcher = rules
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, s)| {
            b.add_expression(i as u32, Transform::NONE, s)
        })
        .build()
        .unwrap();
    let ids = |text| {
        let mut ids: Vec<_> = matcher.match_ids(text);
        ids.sort_unstable();
        ids
    };
    assert_eq!(ids("p63 q63"), [63]);
    assert!(ids("p63 q63 v63").is_empty());
    assert_eq!(ids("p00 q00 p63 q63 v00"), [63]);
    let dense = "p63 q63 ".repeat(2048);
    assert_eq!(ids(&dense), [63]);
    let late = format!("{dense}v63");
    assert!(!matcher.is_match(&late));
    assert_eq!(matcher.find_any(&late), None);
    assert!(ids(&late).is_empty());
}

#[test]
fn masked_veto_saturation_at_rule_count_boundaries() {
    for n in [4, 64] {
        let rules = words(n);
        assert!(compile(&rules).groups[0].local_masks().is_some());
        let matcher = rules
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (id, rule)| {
                b.add_expression(id as u32, Transform::NONE, rule)
            })
            .build()
            .unwrap();
        let mut text = String::new();
        for id in 0..n {
            text.push_str(&format!("p{id:02} q{id:02} "));
        }
        for id in 0..n - 1 {
            text.push_str(&format!("v{id:02} "));
        }
        assert_eq!(matcher.match_ids(&text).to_vec(), [n as u32 - 1]);
        assert!(matcher.is_match(&text));
        text.push_str(&format!("v{:02}", n - 1));
        assert!(matcher.match_ids(&text).is_empty());
        assert!(!matcher.is_match(&text));
        assert_eq!(matcher.find_any(&text), None);
        let veto_first = format!("{text} p00 q00");
        assert!(matcher.match_ids(&veto_first).is_empty());
    }
}

#[test]
fn masked_saturation_preserves_other_rules_and_groups() {
    let rules = ["p00&q00~v00", "p01&q01~v01", "p02&q02~v02", "p03&q03"];
    assert!(
        compile(&rules.map(str::to_owned)).groups[0]
            .local_masks()
            .is_some()
    );
    let builder = || {
        rules
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (id, rule)| {
                b.add_expression(id as u32, Transform::NONE, *rule)
            })
    };
    let single = builder().build().unwrap();
    let text = "p00 q00 p01 q01 p02 q02 p03 q03 v00 v01 v02";
    assert_eq!(single.match_ids(text).to_vec(), [3]);
    assert!(single.is_match(text));

    let multi = words(4)
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (id, rule)| {
            b.add_expression(id as u32, Transform::NONE, rule.as_str())
        })
        .add_literal(10, Transform::NORMALIZE, "extra")
        .build()
        .unwrap();
    assert!(
        multi
            .general()
            .groups
            .iter()
            .any(|g| g.local_masks().is_some())
    );
    let text = "p00 q00 p01 q01 p02 q02 p03 q03 v00 v01 v02 v03 ＥＸＴＲＡ";
    assert_eq!(multi.match_ids(text).to_vec(), [10]);
    assert!(multi.is_match(text));
}

#[test]
fn small_rule_masks_preserve_vetoes_and_transformed_groups() {
    let one = Matcher::builder()
        .add_expression(0, Transform::NONE, "p&q~v~w")
        .build()
        .unwrap();
    assert!(one.general().groups[0].local_masks().is_some());
    assert_eq!(one.match_ids("p q").to_vec(), [0]);
    assert!(one.match_ids("p q v").is_empty() && one.match_ids("p q w").is_empty());

    let matcher = words(3)
        .iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (id, rule)| {
            b.add_expression(id as u32, Transform::NONE, rule)
        })
        .add_literal(10, Transform::NORMALIZE, "extra")
        .build()
        .unwrap();
    let groups = &matcher.general().groups;
    assert!(
        groups
            .iter()
            .any(|g| g.pipeline == Transform::NONE && g.local_masks().is_some())
    );
    assert!(
        groups
            .iter()
            .any(|g| g.pipeline == Transform::NORMALIZE && g.local_masks().is_none())
    );
    let mut ids = matcher
        .match_ids("p00 q00 p01 q01 p02 q02 v00 ＥＸＴＲＡ")
        .to_vec();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 10]);
}

#[test]
fn tagged_ids_check_raw_positives_and_vetoes_after_remap() {
    let m = Matcher::builder()
        .add_expression(3, Transform::NONE, "card&PIN~stop")
        .add_expression(8, Transform::NORMALIZE, "card&pin~deny")
        .add_expression(19, Transform::NONE, "pin&pay~PIN")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.local_masks().is_none());
    assert!(group.ascii_folded && !group.raw_words.is_empty());
    for (text, expected) in [
        ("card PIN stop DENY", &[][..]),
        ("CARD PIN", &[8][..]),
        ("CARD card pin PIN STOP", &[3, 8]),
        ("card PIN stop", &[8]),
        ("card pin pay DENY", &[19]),
        ("card pin pay PIN deny", &[3]),
    ] {
        assert!(group.tagged_ids(text).is_some());
        for pad in [0, 4096] {
            let text = format!("{}{text}", " ".repeat(pad));
            let mut ids = m.match_ids(&text);
            ids.sort_unstable();
            assert_eq!(ids, expected, "{text:?}");
            let witness = m.find_any(&text);
            assert_eq!(witness.is_some(), !expected.is_empty());
            if let Some(id) = witness {
                assert!(expected.contains(&id));
            }
        }
    }
    assert_eq!(group.tagged_ids("card ＰＩＮ"), None);
    assert_eq!(m.match_ids("card ＰＩＮ"), [8]);
}

#[test]
fn tagged_ids_retry_on_relevant_scalar_changes() {
    let m = Matcher::builder()
        .add_expression(3, Transform::NONE, "σ猫~雨")
        .add_expression(8, Transform::NORMALIZE, "σ猫~雪")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert_eq!(group.tagged_ids("σ猫 雨"), Some(2));
    assert_eq!(group.tagged_ids("σ猫 雪"), Some(1));
    assert_eq!(group.tagged_ids("Σ猫"), None);
    assert_eq!(m.match_ids("Σ猫"), [8]);
    assert!(m.match_ids("Σ猫 雪").is_empty());
    assert_eq!(m.find_any("σ猫 雨"), Some(8));
    assert_eq!(m.find_any("σ猫 雪"), Some(3));
    assert_eq!(m.find_any("Σ猫"), Some(8));
    assert_eq!(m.find_any("Σ猫 雪"), None);
}

#[test]
fn tagged_ids_accept_guards_but_exclude_higher_counts() {
    for (rule, want) in [(r"\bPIN\b~stop", Some(2)), ("PIN{3,}~stop", None)] {
        let m = Matcher::builder()
            .add_expression(1, Transform::NONE, rule)
            .add_expression(2, Transform::NORMALIZE, "card&pin~deny")
            .build()
            .unwrap();
        let group = m.general().combined_index().unwrap();
        assert_eq!(group.tagged_ids("xPIN card"), want);
        assert_eq!(m.match_ids("xPIN card"), [2]);
    }
}

#[test]
fn tagged_ids_allow_alternatives_in_a_shared_index() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "cat|dog~rain")
        .add_expression(2, Transform::NORMALIZE, "cat|dog~snow")
        .build()
        .unwrap();
    let group = m.general().joint_fold().unwrap();
    assert!(group.local_masks().is_none());
    for (text, want) in [
        ("CAT", 2),
        ("dog RAIN", 3),
        ("dog rain", 2),
        ("cat SNOW", 1),
        ("cat rain snow", 0),
    ] {
        assert_eq!(group.tagged_ids(text), Some(want));
        let mut ids = m.match_ids(text);
        ids.sort_unstable();
        assert_eq!(
            ids,
            (1..=2)
                .filter(|i| (want & (1 << (i - 1))) != 0)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn tagged_ids_do_not_alias_spellings_outside_the_delivery_word() {
    let mut builder = Matcher::builder();
    for n in 0..40 {
        let transform = if n % 2 == 0 {
            Transform::NONE
        } else {
            Transform::NORMALIZE
        };
        let prefix = if n == 0 { "a00|b00|" } else { "" };
        builder = builder.add_expression(n, transform, format!("{prefix}x{n:02}~z{n:02}"));
    }
    let m = builder.build().unwrap();
    let group = m
        .general()
        .combined_index()
        .or_else(|| m.general().joint_fold())
        .unwrap();
    assert!(group.ascii_folded && group.literal_count() > 64);
    // x00 and z24 are 64 ordinals apart. Neither may retire the other.
    for text in ["x00 x24 Z24 z24", "z24 x24 X00 x00", "x24 z24 x00 x00"] {
        assert_eq!(group.tagged_ids(text), Some(1));
        assert_eq!(m.match_ids(text), [0]);
        let start = text.find("x00").unwrap();
        let expected = crate::Match {
            id: 0,
            start,
            end: start + 3,
        };
        assert_eq!(m.find_all(text), [expected]);
        assert_eq!(m.batch_find_all(&[text; 9]), vec![vec![expected]; 9]);
        assert_eq!(m.find_any(text), Some(0));
    }
}

#[test]
fn stable_position_labels_keep_prefix_and_crossing_terms_on_projection() {
    let m = Matcher::builder()
        .add_expression(3, Transform::NONE, "前&猫ss犬~stop")
        .add_expression(8, Transform::NORMALIZE, "前&猫ss犬~stop")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.normalized.is_some() && !group.ascii_folded);
    // Keep the first requirement outside the overlap. The second one
    // crosses a width-changing edit and later occurs in exact form.
    let folded = format!("前{}猫ẞ犬", "🙂".repeat(9));
    let raw = format!("{folded} 猫ss犬");
    let a = crate::Match {
        id: 8,
        start: 0,
        end: folded.len(),
    };
    let b = crate::Match {
        id: 3,
        start: 0,
        end: raw.len(),
    };
    assert_eq!(m.find_all(&folded), [a]);
    assert_eq!(m.find(&raw), Some(a));
    let mut both = m.find_all(&raw);
    both.sort_by_key(|h| h.id);
    assert_eq!(both, [b, a]);
    assert_eq!(m.find_all(&format!("{raw} STOP")), [b]);
    assert!(m.find_all(&format!("{raw} stop")).is_empty());
}

#[test]
fn stable_labels_keep_scope_boundaries_and_counts_across_edits() {
    let m = Matcher::builder()
        .add_expression(5, Transform::NONE, "犬&列車~雪")
        .add_expression(1, Transform::NONE, r"\b猫\b~雨")
        .add_expression(2, Transform::NORMALIZE, r"\b猫\b~雪")
        .add_expression(3, Transform::NORMALIZE, "犬{2,}~雪")
        .add_expression(4, Transform::NORMALIZE, "会社|列車~雪")
        .build()
        .unwrap();
    let group = m.general().joint_fold().unwrap();
    assert!(group.normalized.is_some() && !group.ascii_folded);
    assert_eq!(group.tagged_ids("猫 犬犬"), Some(7));
    // ™ expands to word characters. Only the raw boundaries survive.
    for text in ["™猫", "猫™", "™猫™"] {
        assert_eq!(group.tagged_ids(text), Some(1));
        assert_eq!(m.match_ids(text), [1]);
    }
    assert_eq!(group.tagged_ids("™猫™ 猫"), Some(3));
    assert_eq!(group.tagged_ids("犬㍿"), None);
    assert_eq!(
        m.find_all("™猫™"),
        [crate::Match {
            id: 1,
            start: 3,
            end: 6
        }]
    );
    // The projected suffix overlaps the first dog. Count it exactly once.
    for padding in [0, 377, 378, 400] {
        let text = format!("{}犬㍿", " ".repeat(padding));
        assert_eq!(m.match_ids(&text), [4]);
        assert_eq!(
            m.find_all(&text),
            [crate::Match {
                id: 4,
                start: padding + 3,
                end: padding + 6
            }]
        );
        let mut both = m.find_all(&format!("{text}犬"));
        both.sort_by_key(|h| h.id);
        assert_eq!(both.iter().map(|h| h.id).collect::<Vec<_>>(), [3, 4]);
        assert_eq!((both[0].start, both[0].end), (padding, padding + 9));
    }
}

#[test]
fn joined_masks_check_late_raw_hits_and_vetoes_across_lanes() {
    let mut b = Matcher::builder()
        .add_expression(1, Transform::NONE, "catalog&cat~Stop")
        .add_expression(2, Transform::NORMALIZE, "catalog&cat~deny");
    for (i, ch) in ('a'..='z').enumerate() {
        b = b.add_expression(
            i as u32 + 3,
            if i % 2 == 0 {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            },
            format!("{ch}foo&{ch}bar~{ch}never"),
        );
    }
    let m = b.build().unwrap();
    let group = m
        .general()
        .combined_index()
        .or_else(|| m.general().joint_fold())
        .unwrap();
    assert!(group.ascii_folded && group.index.dfa().is_some());
    // A busy prefix contains folded-only hits. A raw spelling
    // straddles the probe boundary and its veto arrives much later.
    let prefix = "CATALOG ".repeat(47);
    let text = format!("{prefix}.....catalog{}", ".".repeat(8192));
    assert!(group.index.plain_blocks(&text).is_some());
    assert!(group.independent_starts(&text).is_none());
    assert_eq!(group.tagged_ids(&text), Some(3));
    assert_eq!(group.tagged_ids(&format!("{text} Stop")), Some(2));
    // Only the overlap into the trailing window sees this exact
    // occurrence. Each end probe alone proves just the folded rule.
    let window = "CATALOG ".repeat(48);
    let text = format!("{window}{}catalog{}", ".".repeat(4096), &window[4..]);
    assert_eq!(group.tagged_ids(&text), Some(3));
    // Keep the tail length fixed so each raw occurrence straddles
    // exactly one of the five seams in the dense six-lane scan.
    for lane in 1..6 {
        // The longest spelling has seven bytes. The two overlap
        // regions leave the middle scan with exactly 1,024 bytes of
        // stride after accounting for the six-byte lane overlap.
        let mut text = format!("{window}{}{window}", ".".repeat(6 * 1024 - 6));
        let at = 384 + lane * 1024 - 3;
        text.replace_range(at..at + 7, "catalog");
        for (suffix, want) in [("STOP", 3), ("Stop", 2), ("deny", 1)] {
            text.replace_range(text.len() - 4.., suffix);
            assert_eq!(group.tagged_ids(&text), Some(want));
        }
    }
    for len in [381, 384, 512, 8192, 16381] {
        for lane in 1..6 {
            let at = len * lane / 6 - 3;
            let mut text = format!(
                "CATALOG{}catalog{}",
                ".".repeat(at - 7),
                ".".repeat(len - at - 7)
            );
            for (suffix, want) in [(" STOP", 3), (" deny", 1), (" Stop", 0)] {
                text.push_str(suffix);
                assert_eq!(group.tagged_ids(&text), Some(want));
                assert_eq!(m.is_match(&text), want != 0);
                let mut ids = m.match_ids(&text);
                ids.sort_unstable();
                assert_eq!(
                    ids,
                    (1..=2)
                        .filter(|i| want & (1 << (i - 1)) != 0)
                        .collect::<Vec<_>>()
                );
            }
        }
    }
}

#[test]
fn scalar_witness_keeps_counts_and_late_vetoes_across_window_sizes() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "猫&犬~雨")
        .add_expression(2, Transform::NORMALIZE, "猫{2,}&会社~雪")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.normalized.is_some() && group.raw_words.is_empty());
    assert_eq!(group.tagged_ids("猫"), Some(0));
    assert_eq!(group.tagged_ids("猫会社猫"), Some(2));
    assert_eq!(group.tagged_ids("猫会社猫雪"), Some(0));
    for size in [24, 127, 128, 255, 256, 257, 383, 384, 385, 4095, 4096, 4097] {
        for (head, tail, expected) in [
            ("猫㍿", "猫", Some(2)),
            ("猫", "㍿猫", Some(2)),
            ("猫", "㍿猫雪", None),
            ("猫㍿", "", None),
            ("猫㍿猫", "雪", None),
            ("猫犬", "雪", Some(1)),
            ("猫犬㍿猫", "雨雪", None),
        ] {
            let text = format!("{head}{}{tail}", " ".repeat(size - head.len() - tail.len()));
            assert_eq!(m.find_any(&text), expected);
            assert_eq!(m.is_match(&text), expected.is_some());
            assert_eq!(m.batch_is_match(&[&text, ""]), [expected.is_some(), false]);
        }
    }
}

#[test]
fn scalar_witness_can_finish_in_either_scope() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "猫&犬")
        .add_expression(2, Transform::NORMALIZE, "猫&会社")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.early_witness && group.normalized.is_some() && group.raw_words.is_empty());
    for (head, expected) in [("猫㍿", Some(2)), ("猫犬", Some(1)), ("猫", None)] {
        let text = format!("{head}{}", " ".repeat(255 - head.len()));
        assert_eq!(m.find_any(&text), expected);
        assert_eq!(m.is_match(&text), expected.is_some());
    }
}

#[test]
fn tagged_source_proof_respects_normalized_vetoes_and_ascii_barriers() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, "天~会社")
        .add_expression(2, Transform::NONE, "天~雨")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.normalization_check.is_some());
    for size in [4095, 4096, 4097] {
        for (tail, expected) in [
            ("Ａ™天", vec![1, 2]),
            ("天㍿", vec![2]),
            ("天丽", vec![1, 2]),
            ("🈗", vec![1]),
            ("天㍿雨", vec![]),
            ("天雨", vec![1]),
        ] {
            let text = format!("{}{tail}", "A".repeat(size - tail.len()));
            if tail == "Ａ™天" {
                assert_eq!(group.tagged_ids(&text), Some(3));
            }
            if size >= crate::search::MIN_BLOCK_BYTES && tail == "天㍿" {
                assert_eq!(group.tagged_ids(&text), None);
                assert_eq!(group.tagged_proof(&text, true), Some(2));
            }
            let mut actual = m.match_ids(&text);
            actual.sort_unstable();
            assert_eq!(actual, expected);
            assert_eq!(m.is_match(&text), !expected.is_empty());
            assert_eq!(
                m.batch_is_match(&[&text, ""]),
                [!expected.is_empty(), false]
            );
            if expected.len() <= 1 {
                assert_eq!(m.find_any(&text), expected.first().copied());
            }
        }
    }
    let mixed = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, "a猫~雨")
        .add_expression(2, Transform::NONE, "a猫~雪")
        .build()
        .unwrap();
    assert_eq!(mixed.match_ids(&format!("{}Ａ猫", " ".repeat(4096))), [1]);
}

#[test]
fn counted_masks_use_distinct_scoped_occurrences_in_each_row() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "aa{2,}~x")
        .add_expression(2, Transform::NORMALIZE, "aa{2,}~y")
        .add_expression(3, Transform::NONE, "PIN{2,}&aa~stop")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    let mut rows = Vec::new();
    let mut expected = Vec::new();
    for pad in [0, 127, 254, 381, 382, 383, 384, 4094, 4095, 4096] {
        for (tail, want) in [
            ("aa", &[][..]),
            ("aaa", &[1, 2]),
            ("Aaa", &[2]),
            ("AAaa", &[2]),
            ("aa AA aa y", &[1]),
            ("aaa x", &[2]),
            ("aa pin PIN", &[]),
            ("aa PIN PIN", &[3]),
            ("aa PIN PIN stop", &[]),
        ] {
            let text = format!("{}{tail}", " ".repeat(pad));
            assert_eq!(
                group.tagged_ids(&text),
                Some(want.iter().fold(0, |bits, id| bits | (1 << (id - 1)))),
                "pad={pad} {tail}"
            );
            let mut ids = m.match_ids(&text);
            ids.sort_unstable();
            assert_eq!(ids, want);
            rows.push(text);
            expected.push(want);
        }
    }
    let docs = rows.iter().map(String::as_str).collect::<Vec<_>>();
    let mut ids = m.batch_match_ids(&docs);
    for row in &mut ids {
        row.sort_unstable();
    }
    assert_eq!(ids, expected);
    assert_eq!(group.tagged_ids("ａａａ"), None);
    assert_eq!(m.match_ids("ａａａ"), [2]);
}

#[test]
fn direct_source_witness_respects_the_owner_scope() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, "card&missing")
        .add_expression(2, Transform::NONE, "card")
        .add_expression(3, Transform::NONE, "PIN~stop")
        .build()
        .unwrap();
    assert_eq!(m.find_any("CARD"), None);
    assert_eq!(m.find_any("card"), Some(2));
    assert_eq!(m.find_any("CARD missing"), Some(1));
}

#[test]
fn counted_alternatives_keep_suffixes_and_deduplicate_folded_keys() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "a|ba{2,}&ba~x")
        .add_expression(2, Transform::NORMALIZE, "A|a{2,}~y")
        .build()
        .unwrap();
    let group = m.general().joint_fold().unwrap();
    for (text, bits) in [
        ("a", 0),
        ("ba", 1),
        ("bax", 0),
        ("baA", 3),
        ("AA", 2),
        ("baAy", 1),
    ] {
        let expected = m
            .find_all(text)
            .iter()
            .fold(0, |bits, hit| bits | (1 << (hit.id - 1)));
        assert_eq!(expected, bits, "{text}");
        assert_eq!(group.tagged_ids(text), Some(bits), "{text}");
    }
}

#[test]
fn shared_condition_keeps_the_first_nominees_veto() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "card~stop")
        .add_expression(2, Transform::NONE, "card")
        .add_expression(3, Transform::NORMALIZE, "card&missing")
        .add_expression(4, Transform::NONE, "PIN~x")
        .build()
        .unwrap();
    assert_eq!(m.find_any("card stop"), Some(2));
    assert_eq!(m.match_ids("card stop"), [2]);
}

#[test]
fn scalar_masks_count_each_end_once_even_at_window_cuts() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "猫猫{2,}~雨")
        .add_expression(2, Transform::NORMALIZE, "猫猫{2,}&犬~雪")
        .build()
        .unwrap();
    let group = m
        .general()
        .joint_fold()
        .or_else(|| m.general().combined_index())
        .unwrap();
    for pad in [
        0, 122, 252, 378, 379, 380, 381, 382, 383, 384, 4090, 4095, 4096,
    ] {
        for (tail, want) in [
            ("猫猫犬", 0),
            ("猫猫猫", 1),
            ("猫猫猫犬", 3),
            ("猫猫猫犬雨", 2),
            ("猫猫猫犬雪雨", 0),
        ] {
            let text = format!("{}{tail}", " ".repeat(pad));
            assert_eq!(group.tagged_ids(&text), Some(want), "{pad} {tail}");
        }
    }
    assert_eq!(m.match_ids("猫猫猫犬㍿雪"), [1]);
}

#[test]
fn counted_masks_do_not_replay_a_dense_block_seam() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "aa{2,}~x")
        .add_expression(2, Transform::NORMALIZE, "aa{2,}~y")
        .build()
        .unwrap();
    let group = m
        .general()
        .joint_fold()
        .or_else(|| m.general().combined_index())
        .unwrap();
    assert!(!group.ascii_folded);
    for (middle, bits) in [("aa", 0), ("aaa", 1)] {
        let text = format!("y{}{middle}{}", ".".repeat(8190), "y".repeat(8192));
        assert_eq!(group.tagged_ids(&text), Some(bits));
    }
}

#[test]
fn dense_blocks_keep_global_ids_and_exact_vetoes_at_word_boundaries() {
    for size in [64, 65, 79, 80, 81, 127, 128, 129] {
        let mut builder = Matcher::builder();
        for i in 0..size {
            let t = if i % 2 == 0 {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };
            builder = builder.add_expression(
                17 + 3 * i,
                t,
                format!("a{i:03}|b{i:03}|c{i:03}&d{i:03}~z{i:03}"),
            );
        }
        let m = builder.build().unwrap();
        let group = m.general().joint_fold().unwrap();
        assert!(group.ascii_folded);
        assert_eq!(
            m.general()
                .facts
                .masks
                .as_ref()
                .is_some_and(|b| b.dense.is_some()),
            (65..=128).contains(&size)
        );
        let mut text = String::new();
        let mut expected = Vec::new();
        for i in 0..size {
            use std::fmt::Write;
            write!(text, " A{i:03} D{i:03} a{i:03} d{i:03} Z{i:03}").unwrap();
            if i % 4 == 0 {
                write!(text, " z{i:03}").unwrap();
            } else if i % 2 == 0 {
                expected.push(17 + 3 * i);
            }
        }
        let mut ids = m.match_ids(&text);
        ids.sort_unstable();
        assert_eq!(ids, expected, "{size}");
        let last = size - 1;
        let text = format!("a{last:03} d{last:03}");
        assert_eq!(m.match_ids(&text), [17 + 3 * last]);
        assert!(m.match_ids(&format!("{text} z{last:03}")).is_empty());
        assert_eq!(m.match_ids("Ａ001 Ｄ001"), [20]);
        assert!(m.match_ids("A000 D000").is_empty());
    }
}

#[test]
fn dense_scalar_blocks_retry_edits_and_do_not_keep_partial_results() {
    let mut builder = Matcher::builder();
    for i in 0..96 {
        let term = char::from_u32(0x4e00 + i).unwrap();
        let t = if i % 2 == 0 {
            Transform::NONE
        } else {
            Transform::NORMALIZE
        };
        builder = builder.add_expression(i, t, format!("{term}|{term}猫&会社~雪"));
    }
    let m = builder.build().unwrap();
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    for pad in [0, 383, 4096] {
        let text = format!("{}一丁", " ".repeat(pad));
        assert_eq!(m.match_ids(&format!("{text}㍿")), [1]);
        assert_eq!(m.find_any(&format!("{text}㍿")), Some(1));
        assert!(!m.is_match(&format!("{text}会社㍿雪")));
        let mut ids = m.match_ids(&format!("{text}会社"));
        ids.sort_unstable();
        assert_eq!(ids, [0, 1]);
        assert!(m.match_ids(&format!("{text}会社雪")).is_empty());
    }
}

#[test]
fn guarded_masks_keep_later_edges_and_independent_raw_counts() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, r"\bPIN\b{2,}~\bstop\b")
        .add_expression(2, Transform::NORMALIZE, r"\bpin\b{2,}~\bdeny\b")
        .add_expression(3, Transform::NONE, r"cash~\bPIN\b")
        .add_expression(4, Transform::NORMALIZE, r"pin~\blost\b")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.ascii_folded && group.index.batch_dfa().is_some());
    let cases = [
        ("cash xPIN pin", 12),
        ("cash xPIN pin PIN", 10),
        ("xPINx PINx xPIN pin PIN", 10),
        ("PIN PIN LOST", 3),
        ("PIN PIN xstop stop DENY", 8),
        ("PIN PIN STOP", 11),
    ];
    let mut docs = Vec::new();
    let mut expected = Vec::new();
    for padding in [0, 32, 378, 8190] {
        for (text, bits) in cases {
            let doc = format!("{}{text}", " ".repeat(padding));
            assert_eq!(group.tagged_ids(&doc), Some(bits), "{doc}");
            docs.push(doc);
            expected.push(
                (1..=4)
                    .filter(|id| bits & (1 << (id - 1)) != 0)
                    .collect::<Vec<_>>(),
            );
        }
    }
    let mut ids = m.batch_match_ids(&docs.iter().map(String::as_str).collect::<Vec<_>>());
    for row in &mut ids {
        row.sort_unstable();
    }
    assert_eq!(ids, expected);
}

#[test]
fn scalar_guarded_vetoes_and_counts_check_each_neighbor_in_its_scope() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, r"犬~\b猫\b")
        .add_expression(2, Transform::NORMALIZE, r"犬~\b猫\b")
        .add_expression(3, Transform::NONE, r"\b猫\b{2,}~雨")
        .add_expression(4, Transform::NORMALIZE, r"\b猫\b{2,}~雨")
        .build()
        .unwrap();
    let group = m.general().joint_fold().unwrap();
    for (doc, bits) in [
        ("犬 ™猫™", 2),
        ("犬 ™猫™ 猫™", 6),
        ("犬 ™猫™ 猫", 4),
        ("犬 ™猫™ 猫 猫", 12),
        ("犬 ™猫™ 猫 猫 雨", 0),
    ] {
        assert_eq!(group.tagged_ids(doc), Some(bits));
        let oracle = m
            .find_all(doc)
            .iter()
            .fold(0, |bits, hit| bits | (1 << (hit.id - 1)));
        assert_eq!(oracle, bits);
    }
}

#[test]
fn merged_boundary_alternatives_count_a_span_once() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "cash&fee~stop")
        .add_expression(2, Transform::NORMALIZE, r"\bPIN|pin\b{2,}~deny")
        .build()
        .unwrap();
    let group = m
        .general()
        .combined_index()
        .or_else(|| m.general().joint_fold())
        .unwrap();
    for (text, want) in [(" PIN ", 0), (" PINx xpin ", 2), (" PINx xpin DENY", 0)] {
        assert_eq!(group.tagged_ids(text), Some(want), "{text}");
        assert_eq!(m.match_ids(text).len(), usize::from(want != 0));
    }
}

#[test]
fn shared_spellings_prove_each_scope_across_batches_and_edits() {
    for n in [32u32, 64, 65, 128, 129, 256] {
        let mut builder = Matcher::builder();
        for i in 0..n {
            let t = if i % 2 == 0 {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };
            builder = builder.add_expression(7 * i + 2, t, format!("card&word{}~stop", i % 8));
        }
        let m = builder.build().unwrap();
        let cases = [
            "",
            "card word0",
            "CARD WORD1",
            "card word2 STOP",
            "card word3 STOP",
            "card word4 ㍿",
            "ＣＡＲＤ word5",
            "card word6 stop",
            "ＣＡＲＤ WORD7",
        ];
        let docs = cases.into_iter().cycle().take(137).collect::<Vec<_>>();
        let mut rows = m.batch_match_ids(&docs);
        for (text, ids) in docs.into_iter().zip(&mut rows) {
            let mut expected = m
                .find_all(text)
                .into_iter()
                .map(|hit| hit.id)
                .collect::<Vec<_>>();
            expected.sort_unstable();
            ids.sort_unstable();
            assert_eq!(*ids, expected, "{text} {n}");
            let mut single = m.match_ids(text);
            single.sort_unstable();
            assert_eq!(single, expected);
            assert_eq!(m.is_match(text), !expected.is_empty());
        }
    }
}

#[test]
fn dense_batch_preserves_row_scopes_through_refills_and_fallback() {
    let mut builder = Matcher::builder();
    for i in 0..128u32 {
        let t = if i % 2 == 0 {
            Transform::NONE
        } else {
            Transform::NORMALIZE
        };
        builder = builder.add_expression(i, t, format!("a{i:03}&b{i:03}~c{i:03}~d{i:03}"));
    }
    let m = builder.build().unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.ascii_folded && group.index.batch_dfa().is_some());
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    let long = format!("{}a126 b126", " ".repeat(4096));
    // Fill the accepting-state buffer before the first exact spelling.
    let resumed = format!("{}a126 b126", "A126 ".repeat(24));
    let vetoed = format!("{resumed} c126");
    let cases = [
        ("a000 b000 A127 B127", &[0, 127][..]),
        ("A126 B126", &[]),
        ("a126 b126 D126", &[126]),
        ("a127 b127 D127", &[]),
        ("", &[]),
        ("Ａ127 Ｂ127", &[127]),
        ("A126 B126 a126 b126 c126", &[]),
        (&long, &[126]),
        (&resumed, &[126]),
        (&vetoed, &[]),
    ];
    let rows = cases
        .iter()
        .cycle()
        .take(163)
        .map(|pair| pair.0)
        .collect::<Vec<_>>();
    let mut ids = vec![vec![u32::MAX]; rows.len() + 1];
    m.batch_match_ids_into(&rows, &mut ids);
    assert_eq!(ids.len(), rows.len());
    for (row, (_, expected)) in ids.iter_mut().zip(cases.iter().cycle()) {
        row.sort_unstable();
        assert_eq!(row, expected);
    }
}

#[test]
fn dense_counts_preserve_raw_scope_and_late_vetoes() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "PIN{3,}~stop")
        .add_expression(2, Transform::NORMALIZE, "pin{1,2}&card~deny")
        .add_expression(3, Transform::NORMALIZE, "pin{3,}&card~void")
        .build()
        .unwrap();
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    let resumed = format!("{}PIN PIN PIN card", "pin ".repeat(24));
    let late = format!("{resumed} stop void");
    let cases = [
        ("pin PIN card", &[2][..]),
        ("PIN pin PIN card", &[3]),
        ("PIN PIN PIN card", &[1, 3]),
        ("PIN PIN PIN card STOP", &[1, 3]),
        ("ＰＩＮ PIN PIN card", &[3]),
        ("PIN PIN PIN card stop", &[3]),
        ("", &[]),
        (&resumed, &[1, 3]),
        (&late, &[]),
    ];
    let rows = cases
        .iter()
        .cycle()
        .take(127)
        .map(|p| p.0)
        .collect::<Vec<_>>();
    let mut batch = Vec::new();
    m.batch_match_ids_into(&rows, &mut batch);
    for (row, (doc, expected)) in batch.iter_mut().zip(cases.iter().cycle()) {
        row.sort_unstable();
        assert_eq!(row, expected, "{doc}");
        let mut ids = m.match_ids(doc);
        ids.sort_unstable();
        assert_eq!(&ids, expected, "{doc}");
        assert_eq!(m.is_match(doc), !expected.is_empty());
        if let Some(id) = m.find_any(doc) {
            assert!(expected.contains(&id));
        } else {
            assert!(expected.is_empty());
        }
    }
}

#[test]
fn dense_counts_handle_overlap_and_scalar_edits() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "猫|黑猫{3,}~雪")
        .add_expression(2, Transform::NORMALIZE, "猫{3}&会社")
        .build()
        .unwrap();
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    for pad in [0, 383, 4096, 8192] {
        let doc = format!("{}黑猫猫", " ".repeat(pad));
        assert_eq!(m.match_ids(&doc), [1]);
        for suffix in ["㍿", "会社"] {
            assert_eq!(m.match_ids(&format!("{doc}猫雪{suffix}")), [2]);
            assert_eq!(m.match_ids(&format!("{doc}猫猫{suffix}")), [1]);
        }
    }
}

#[test]
fn dense_counts_bound_distinct_facts() {
    for n in [63, 64, 65] {
        let mut builder = Matcher::builder();
        for i in 0..n {
            let t = if i % 2 == 0 {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };
            builder = builder.add_expression(i, t, format!("a{i:03}{{3,}}~v{i:03}"));
        }
        let m = builder.build().unwrap();
        assert_eq!(
            m.general()
                .facts
                .masks
                .as_ref()
                .is_some_and(|b| b.dense.is_some()),
            n <= 64
        );
        let last = n - 1;
        let doc = format!("a{last:03} ").repeat(3);
        assert_eq!(m.match_ids(&doc), [last]);
        assert!(m.match_ids(&format!("{doc} v{last:03}")).is_empty());
    }
}

#[test]
fn dense_counts_cross_both_limits_at_batch_refill() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "PIN{24}&card~void")
        .add_expression(2, Transform::NORMALIZE, "pin{24}&card~deny")
        .build()
        .unwrap();
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    let docs = (23..=25)
        .map(|n| format!("{}card", "PIN ".repeat(n)))
        .collect::<Vec<_>>();
    let texts = docs
        .iter()
        .cycle()
        .take(97)
        .map(String::as_str)
        .collect::<Vec<_>>();
    let mut ids = Vec::new();
    m.batch_match_ids_into(&texts, &mut ids);
    assert_eq!(ids.len(), texts.len());
    for (i, (row, text)) in ids.iter_mut().zip(texts).enumerate() {
        let expected = if i % 3 == 1 { &[1, 2][..] } else { &[] };
        row.sort_unstable();
        assert_eq!(row, expected);
        let mut single = m.match_ids(text);
        single.sort_unstable();
        assert_eq!(single, expected);
    }
}

#[test]
fn shared_terms_can_join_without_dense_counts() {
    for size in [33, 129] {
        let mut builder = Matcher::builder();
        for i in 0..size {
            let t = if i % 2 == 0 {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };
            builder = builder.add_expression(i, t, format!("p{i:03}{{2,4}}&x~q{i:03}"));
        }
        let m = builder.build().unwrap();
        assert!(m.general().combined_index().is_some());
        assert!(
            !m.general()
                .facts
                .masks
                .as_ref()
                .is_some_and(|b| b.dense.is_some())
        );
        for n in [1, 2, 4, 5] {
            let text = format!("X {}", "p000 P001 ".repeat(n));
            let expected = if (2..=4).contains(&n) { &[1][..] } else { &[] };
            assert_eq!(m.match_ids(&text), expected);
            assert_eq!(m.is_match(&text), !expected.is_empty());
            // Force a full block. More occurrences must still cross the
            // veto threshold, without moving the first complete interval.
            let long = format!("{text}{}", " ".repeat(8192));
            assert_eq!(m.match_ids(&long), expected);
            assert_eq!(m.find_all(&long), m.find_all(&text));
            assert_eq!(m.find(&long), m.find(&text));
        }
        let repeated = format!("x {}", "p001 ".repeat(1600));
        let last = format!("{repeated}p000 p000");
        assert_eq!(m.match_ids(&last), [0]);
        let hit = m.find(&last).unwrap();
        assert_eq!((hit.id, hit.start, hit.end), (0, 0, last.len()));
        assert_eq!(m.find_all(&last), [hit]);
        let veto = format!("{last} q000");
        assert!(m.match_ids(&veto).is_empty());
        assert!(m.find_all(&veto).is_empty());
    }
}

#[test]
fn dense_counts_keep_raw_subscribers_after_folded_saturation() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "pin{3,}~stop")
        .add_expression(2, Transform::NORMALIZE, "pin{1,2}&card~deny")
        .add_expression(3, Transform::NORMALIZE, "pin{3,}&card~void")
        .build()
        .unwrap();
    let group = m
        .general()
        .combined_index()
        .or_else(|| m.general().joint_fold())
        .unwrap();
    assert!(group.ascii_folded && group.index.batch_dfa().is_some());
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    let cases = [
        ("PIN PIN card", &[2][..]),
        ("PIN PIN PIN card", &[3]),
        ("PIN PIN PIN card pin pin", &[3]),
        ("PIN PIN PIN card pin pin pin", &[1, 3]),
        ("PIN PIN PIN card pin pin pin void", &[1]),
    ];
    let texts = cases
        .iter()
        .cycle()
        .take(125)
        .map(|p| p.0)
        .collect::<Vec<_>>();
    let mut batch = Vec::new();
    m.batch_match_ids_into(&texts, &mut batch);
    assert_eq!(batch.len(), texts.len());
    for (row, (doc, want)) in batch.iter_mut().zip(cases.iter().cycle()) {
        row.sort_unstable();
        let mut single = m.match_ids(doc);
        single.sort_unstable();
        assert_eq!(row, want);
        assert_eq!(&single, want);
    }
}

#[test]
fn settled_counts_leave_longer_alternatives_live() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "x|abxxxz{2,}~stop")
        .add_expression(2, Transform::NORMALIZE, "x{3,}")
        .build()
        .unwrap();
    assert!(!m.general().facts.pending.is_empty());
    let first = crate::Match {
        id: 1,
        start: 0,
        end: 6,
    };
    let second = crate::Match {
        id: 2,
        start: 2,
        end: 5,
    };
    for n in [900, 8192] {
        let text = format!("abxxxz{}", ".".repeat(n));
        assert_eq!(m.find(&text), Some(first));
        let mut all = m.find_all(&text);
        all.sort_by_key(|hit| hit.id);
        assert_eq!(all, [first, second]);
        let veto = format!("{text}stop");
        assert_eq!(m.find(&veto), Some(second));
        assert_eq!(m.find_all(&veto), [second]);
    }
}

#[test]
fn joined_ids_keep_counted_polarity_across_edited_views() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NONE, "s{2,}~OFF")
        .add_expression(2, Transform::NORMALIZE, "s{2,}~off")
        .add_expression(3, Transform::NONE, "aa|x&s{0,1}")
        .add_expression(4, Transform::NORMALIZE, "aa|x&s{0,1}")
        .build()
        .unwrap();
    assert!(m.general().combined_index().is_some());
    for n in [383, 384, 4095, 4096, 8192] {
        for (prefix, expected) in [
            ("ßx", &[2, 3][..]),
            ("ßxOFF", &[3]),
            ("ssxＯＦＦ", &[1]),
            ("ssxOFF", &[]),
        ] {
            let text = format!("{prefix}{}", " ".repeat(n - prefix.len()));
            let mut ids = m.match_ids(&text);
            ids.sort_unstable();
            assert_eq!(ids, expected, "{prefix} at {n}");
            for mut row in m.batch_match_ids(&[text.as_str(); 9]) {
                row.sort_unstable();
                assert_eq!(row, expected);
            }
        }
    }
}

#[test]
fn separator_edits_preserve_the_raw_case_and_late_vetoes() {
    for size in [33, 129] {
        let mut builder = Matcher::builder();
        for id in 0..size {
            let scope = if id % 2 == 0 {
                Transform::NONE
            } else {
                Transform::NORMALIZE
            };
            builder = builder.add_expression(id, scope, format!("p{id:03}{{2,4}}&猫~q{id:03}"));
        }
        let m = builder.build().unwrap();
        let group = m.general().combined_index().unwrap();
        assert!(group.separators_inert && !group.ascii_folded);
        assert!(
            m.general()
                .facts
                .masks
                .as_ref()
                .is_none_or(|b| b.dense.is_none())
        );
        for len in [383, 384, 4095, 4096, 8192] {
            for (head, tail, expected) in [
                ("猫，p000…p000，P001：P001", "", &[0, 1][..]),
                ("猫，P000…p000，p001：P001", "", &[1]),
                ("猫，p000…p000，P001：P001", "Q000 Q001", &[0]),
                ("猫，p000…p000，p001：P001", "q000 Ｑ001", &[]),
                ("猫，p000…p000，p001：Ｐ00①", "q000", &[1]),
                ("猫，p000…p000，P001：P001", "p001p001p001", &[0]),
                ("猫，p000…p0，00，p001：p0：01", "", &[]),
            ] {
                let text = format!("{head}{}{tail}", " ".repeat(len - head.len() - tail.len()));
                let mut ids = m.match_ids(&text);
                ids.sort_unstable();
                assert_eq!(ids, expected, "{head} {tail} {size} {len}");
                let mut ranges = m
                    .find_all(&text)
                    .iter()
                    .map(|hit| hit.id)
                    .collect::<Vec<_>>();
                ranges.sort_unstable();
                assert_eq!(ids, ranges);
            }
        }
    }
}

#[test]
fn folded_masks_skip_only_disjoint_nonempty_replacements() {
    for count in ["", "{3,}"] {
        let m = Matcher::builder()
            .add_expression(1, Transform::NONE, format!("rain{count}~sun"))
            .add_expression(2, Transform::NORMALIZE, format!("cloud{count}~dew"))
            .build()
            .unwrap();
        let group = m.general().combined_index().unwrap();
        assert!(group.separators_inert && group.ascii_folded);
        let body = "rain，CLOUD：".repeat(512);
        assert!(group.fold_preserves_spans(&body));
        assert!(!crate::views::only_ascii_case_changes(&body));
        if count.is_empty() {
            assert_eq!(group.tagged_ids(&body), Some(3));
        } else {
            let dense = m
                .general()
                .facts
                .masks
                .as_ref()
                .unwrap()
                .dense
                .as_ref()
                .unwrap();
            assert!(dense.scan(group, &body).is_some());
        }
        for (tail, admitted, expected) in [
            ("SUN…DEW", true, &[1][..]),
            ("sun…dew", true, &[]),
            ("ＳＵＮ…ｄｅｗ", false, &[1]),
            ("ß", false, &[1, 2]),
            ("①", false, &[1, 2]),
            ("Σ", false, &[1, 2]),
            ("ﬃ", false, &[1, 2]),
            ("𝕒", false, &[1, 2]),
        ] {
            let text = format!("{body}{tail}");
            assert_eq!(group.fold_preserves_spans(&text), admitted);
            let mut ids = m.match_ids(&text);
            ids.sort_unstable();
            assert_eq!(ids, expected, "{count} {tail}");
        }
    }
}

#[test]
fn separator_proof_rejects_guards_remapping_and_matching_punctuation() {
    for (raw, folded) in [
        ("rain~sun", "cloud~d,ew"),
        ("rain~sun", r"\bcloud~dew"),
        ("Rain~sun", "cloud~dew"),
    ] {
        let m = Matcher::builder()
            .add_expression(1, Transform::NONE, raw)
            .add_expression(2, Transform::NORMALIZE, folded)
            .build()
            .unwrap();
        let group = m
            .general()
            .combined_index()
            .or_else(|| m.general().joint_fold())
            .unwrap();
        assert!(!group.separators_inert);
        let text = format!("{}cloud d，ew", "，".repeat(1500));
        assert_eq!(m.match_ids(&text).is_empty(), folded == "cloud~d,ew");
    }
}

#[test]
fn separator_width_does_not_move_earlier_alternatives_or_repeat_prefix_counts() {
    for folded in [true, false] {
        let mut builder = Matcher::builder()
            .add_expression(1, Transform::NONE, "x|abxxxz{2,}~stop")
            .add_expression(2, Transform::NORMALIZE, "x{3,}");
        if folded {
            builder = builder.add_expression(3, Transform::NONE, "dew~rain");
        }
        let m = builder.build().unwrap();
        let group = m
            .general()
            .combined_index()
            .or_else(|| m.general().joint_fold())
            .unwrap();
        assert_eq!(group.ascii_folded, folded);
        assert!(group.separators_inert);
        let first = crate::Match {
            id: 1,
            start: 480,
            end: 486,
        };
        let second = crate::Match {
            id: 2,
            start: 482,
            end: 485,
        };
        for pad in [400, 4400] {
            let text = format!("{}abxxxz{}", "，…".repeat(80), ".".repeat(pad));
            assert_eq!(m.find(&text), Some(first));
            let mut hits = m.find_all(&text);
            hits.sort_by_key(|h| h.id);
            assert_eq!(hits, [first, second]);
            let veto = format!("{text}stop");
            assert_eq!(m.find(&veto), Some(second));
            assert_eq!(m.find_all(&veto), [second]);
        }
        // The first two hits precede a width-changing edit. Replaying
        // overlap must not count a third occurrence on the negative row.
        for (suffix, yes) in [("Ｘ", true), ("Ｙ", false)] {
            let text = format!(
                "{}，{}xx{suffix}{}stop",
                ".".repeat(500),
                ".".repeat(371),
                ".".repeat(600)
            );
            let hit = crate::Match {
                id: 2,
                start: 874,
                end: 879,
            };
            assert_eq!(m.is_match(&text), yes);
            assert_eq!(m.find_any(&text), yes.then_some(2));
            assert_eq!(m.find(&text), yes.then_some(hit));
            assert_eq!(
                m.batch_find(&[text.as_str(); 8]),
                vec![yes.then_some(hit); 8]
            );
        }
    }
}

#[test]
fn dense_witness_uses_global_slots_and_discards_partial_proofs() {
    let mut builder = Matcher::builder();
    for i in 0..128u32 {
        let transform = if i % 2 == 0 {
            Transform::NONE
        } else {
            Transform::NORMALIZE
        };
        builder = builder.add_expression(700 + i, transform, format!("a{i:03}&b{i:03}~c{i:03}"));
    }
    let m = builder.build().unwrap();
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    for i in [0, 16, 64, 127] {
        for pad in [0, 119, 120, 4096] {
            let hit = format!("{}a{i:03} b{i:03}", " ".repeat(pad));
            assert_eq!(m.find_any(&hit), Some(700 + i));
            assert_eq!(m.find_any(&format!("{hit} c{i:03}")), None);
            assert_eq!(m.is_match(&format!("{hit} ｃ{i:03}")), i % 2 == 0);
        }
    }
}

#[test]
fn counted_witness_after_independent_raw_veto() {
    let m = Matcher::builder()
        .add_expression(70, Transform::NONE, "permit&valid~blocked")
        .add_expression(93, Transform::NORMALIZE, "card{3,}&valid~deny")
        .add_expression(99, Transform::NORMALIZE, "refund&valid~cancel")
        .build()
        .unwrap();
    assert!(m.general().combined_index().is_some());
    assert!(m.general().groups[0].local_masks().is_some());
    assert!(m.general().groups[1].local_masks().is_none());
    assert!(m.general().facts.masks.as_ref().unwrap().dense.is_some());
    for pad in [0, 128, 255, 512, 4096] {
        let prefix = format!("permit valid {}card CARD ", " ".repeat(pad));
        let folded = prefix.replace("valid", "VALID");
        assert_eq!(m.find_any(&folded), None);
        assert_eq!(m.find_any(&format!("{folded}CaRd")), Some(93));
        for (suffix, expected) in [
            ("deny", Some(70)),
            ("blocked", None),
            ("CaRd blocked", Some(93)),
            ("blocked Ｃａｒｄ", Some(93)),
            ("blocked CaRd ＤＥＮＹ", None),
            ("blocked refund", Some(99)),
            ("blocked refund CANCEL", None),
        ] {
            let text = format!("{prefix}{suffix}");
            assert_eq!(m.find_any(&text), expected, "{suffix} at {pad}");
            assert_eq!(m.is_match(&text), expected.is_some());
            assert_eq!(m.match_ids(&text), expected.into_iter().collect::<Vec<_>>());
        }
    }
}

#[test]
fn guarded_view_revisits_shared_spellings_in_their_own_context() {
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let m = Matcher::builder()
            .add_expression(17, transform, r"\bcat\b&go~deny")
            .add_expression(23, transform, r"go~\bcat\b")
            .add_expression(31, transform, "cat&go~stop")
            .build()
            .unwrap();
        let group = &m.general().groups[0];
        assert!(group.local_masks().is_none());
        assert!(group.view_masks().is_some());
        let normalized = transform == Transform::NORMALIZE;
        let samples = [
            ("go scatter", &[23, 31][..]),
            ("go scatter cat", &[17, 31]),
            ("go scatter cat deny stop", &[]),
            ("go CAT", if normalized { &[17, 31][..] } else { &[23] }),
            ("go ｃａｔ", if normalized { &[17, 31][..] } else { &[23] }),
            ("go cat! stop", &[17]),
            ("go cat deny", &[31]),
            ("go", &[23]),
            ("", &[]),
        ];
        let rows = samples
            .iter()
            .cycle()
            .take(97)
            .map(|x| x.0)
            .collect::<Vec<_>>();
        let batch = m.batch_match_ids(&rows);
        for ((text, expected), mut ids) in samples.iter().cycle().zip(batch) {
            ids.sort_unstable();
            assert_eq!(&ids, expected, "{text}");
            let mut ids = m.match_ids(text);
            ids.sort_unstable();
            assert_eq!(&ids, expected, "{text}");
            assert_eq!(m.is_match(text), !expected.is_empty());
            let witness = m.find_any(text);
            assert_eq!(witness.is_some(), !expected.is_empty());
            if let Some(id) = witness {
                assert!(expected.contains(&id), "{text}");
            }
        }
    }
}

#[test]
fn guarded_view_checks_neighbors_after_expansion() {
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let m = Matcher::builder()
            .add_expression(1, transform, r"\b猫\b~烟")
            .add_expression(2, transform, r"犬~\b猫\b")
            .add_expression(3, transform, r"\b猫|猫\b~风")
            .build()
            .unwrap();
        let expanded: &[u32] = if transform == Transform::NONE {
            &[1, 3]
        } else {
            &[2]
        };
        for (text, expected) in [
            ("犬 ™猫™", expanded),
            ("犬 猫x x猫", &[2, 3]),
            ("犬 x猫x 猫", &[1, 3]),
        ] {
            let mut ids = m.match_ids(text);
            ids.sort_unstable();
            assert_eq!(ids, expected, "{text}");
        }
    }
}

#[test]
fn guarded_labels_agree_with_prepared_neighbor_classes() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, r"\bσ猫\b~雨")
        .add_expression(2, Transform::NORMALIZE, r"犬~\bσ猫\b")
        .add_expression(3, Transform::NORMALIZE, r"\bσ猫|σ猫\b~雪")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    let masks = group.view_masks().unwrap();
    // Σ folds to σ at the same width. ™ yields two word characters,
    // neither in this alphabet, but still changes an adjacent edge.
    for left in ["", "犬", "™", "，"] {
        for right in ["", "犬", "™", "，"] {
            for tail in ["", " 犬", " 犬 σ猫 雨 雪"] {
                let text = format!("{left}Σ猫{right}{tail}");
                let labels = group.normalized_index(&text).unwrap();
                let view = Transform::NORMALIZE.apply(&text);
                let expected = masks.scan_view(group, &view, false, None).unwrap();
                assert_eq!(
                    masks.scan_view(group, &text, false, Some(labels)),
                    Some(expected),
                    "{text}"
                );
                assert_eq!(m.is_match(&text), expected != 0, "{text}");
            }
        }
    }
}

#[test]
fn guarded_labels_retry_crossing_hits_and_late_vetoes() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, r"\b猫\b~\b株式会社\b")
        .add_expression(2, Transform::NORMALIZE, r"\b猫株~雪")
        .add_expression(3, Transform::NORMALIZE, r"\b犬\b&猫")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    let masks = group.view_masks().unwrap();
    // ㍿ supplies an entire veto or the end of a crossing positive.
    // Only the third rule can settle a witness before the edit.
    for (text, expected, early) in [
        ("猫 ㍿", None, false),
        ("猫㍿", Some(2), false),
        ("猫 ㍿ 犬", Some(3), false),
        ("猫 犬 ㍿", Some(3), true),
    ] {
        let labels = group.normalized_index(text);
        assert!(labels.is_some());
        assert_eq!(masks.scan_view(group, text, false, labels), None);
        assert_eq!(masks.scan_view(group, text, true, labels).is_some(), early);
        assert_eq!(m.find_any(text), expected);
        assert_eq!(m.match_ids(text), expected.as_slice());
        assert_eq!(m.find(text).map(|hit| hit.id), expected);
    }
}

#[test]
fn guarded_witness_cannot_return_a_provisional_lower_id() {
    for transform in [Transform::NONE, Transform::NORMALIZE] {
        let m = Matcher::builder()
            .add_expression(1, transform, r"\bcat\b~deny")
            .add_expression(9, transform, "go")
            .add_expression(11, transform, r"\bcat\b&go~stop")
            .build()
            .unwrap();
        assert!(m.general().groups[0].view_masks().is_some());
        for pad in [0, 64, 4096] {
            let text = format!("cat go {}deny stop", " ".repeat(pad));
            assert_eq!(m.find_any(&text), Some(9));
            assert_eq!(m.match_ids(&text), [9]);
        }
    }
}

#[test]
fn normalized_masks_preserve_late_hits_crossing_edits_and_vetoes() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, "猫&犬~会社")
        .add_expression(2, Transform::NORMALIZE, "猫株~雪")
        .add_expression(3, Transform::NORMALIZE, "会社&雪~犬")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    assert!(group.local_masks().is_some() && group.normalized.is_some());
    // ㍿ supplies the end of 猫株 and contains 会社 inside its expansion.
    for n in [0, 41, 42, 43, 85, 256] {
        let pad = "雨".repeat(n);
        for (tail, expected) in [
            ("", None),
            ("猫犬", Some(1)),
            ("猫犬㍿", None),
            ("㍿猫犬", None),
            ("猫㍿犬", Some(2)),
            ("㍿雪", Some(3)),
            ("猫㍿犬雪", None),
        ] {
            let text = format!("{pad}{tail}");
            assert_eq!(m.is_match(&text), expected.is_some(), "{text}");
            assert_eq!(m.find_any(&text), expected, "{text}");
            assert_eq!(m.match_ids(&text), expected.as_slice(), "{text}");
        }
    }
}

#[test]
fn normalized_masks_keep_left_context_for_guarded_hits() {
    let m = Matcher::builder()
        .add_expression(1, Transform::NORMALIZE, r"\b猫&犬~会社")
        .add_expression(2, Transform::NORMALIZE, "猫株~雪")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    assert!(group.view_masks().is_some());
    let pad = "雨".repeat(256);
    assert!(!m.is_match(&format!("{pad}猫犬")));
    assert_eq!(m.find_any(&format!("{pad} 猫犬")), Some(1));
}
