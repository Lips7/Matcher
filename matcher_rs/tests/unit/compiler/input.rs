use std::sync::Arc;

use super::{InputPlan, Transform as P};
use crate::Matcher;

#[test]
fn filter_requires_a_witness_in_any_eligible_view() {
    let mut matcher = Matcher::builder()
        .add_expression(1, P::ROMANIZE_COMPACT, "天气|日历")
        .add_expression(2, P::DELETE, "a-b&ab~cancel")
        .add_expression(3, P::NORMALIZE, "ffi{2,}~bad")
        .add_expression(4, P::VARIANT | P::DELETE | P::NORMALIZE, "臺灣&中國")
        .build()
        .unwrap();
    assert!(matches!(matcher.general().input, InputPlan::Filter(_)));
    assert!(
        matcher
            .general()
            .input_groups("xyz", None, false)
            .is_empty()
    );
    let texts = [
        "xyz",
        "天气",
        "tianqi",
        "a-b",
        "a-bcancel",
        "ﬃﬃ",
        "ﬃﬃbad",
        "臺-灣 中國",
        "🙂日历",
    ];
    let snapshot = |m: &Matcher, text: &str| {
        let mut words = m
            .match_ids(text)
            .into_iter()
            .map(|r| m.rule(r).unwrap().text.to_owned())
            .collect::<Vec<_>>();
        words.sort();
        let first = m
            .find(text)
            .map(|r| (r.start, r.end, m.rule(r.id).unwrap().text.to_owned()));
        (words, first, m.is_match(text))
    };
    let actual = texts.map(|s| snapshot(&matcher, s));
    matcher.general_mut().input = InputPlan::Separate;
    assert_eq!(actual, texts.map(|s| snapshot(&matcher, s)));
}

#[test]
fn ascii_views_preserve_companions_alternatives_and_ties() {
    let mut matcher = Matcher::builder()
        .add_expression(20, P::NONE, "ab")
        .add_expression(4, P::VARIANT, "ab")
        .add_expression(5, P::VARIANT, "國&ab")
        .add_expression(6, P::NORMALIZE | P::DIACRITIC, "國|ab~bad")
        .add_expression(7, P::NORMALIZE | P::DELETE, "a-b&ab~stop")
        .add_expression(8, P::DELETE | P::VARIANT, r"\bab\b{2,}")
        .add_expression(9, P::DIGIT, "壹")
        .add_expression(10, P::NORMALIZE | P::EMOJI, "ABC")
        .build()
        .unwrap();
    let ascii = matcher.general().input_groups("a-b AB", None, false);
    assert!(ascii.len() < matcher.general().groups.len());
    assert!(
        ascii
            .iter()
            .all(|g| g.pipeline.without(crate::views::ASCII_STAGES).is_empty())
    );
    assert_eq!(matcher.find("ab!").unwrap().id, 4);
    let snapshot = |m: &Matcher, s: &str| {
        let mut hits = m.find_all(s);
        hits.sort_by_key(|h| h.id);
        let mut ids = m.match_ids(s);
        ids.sort_unstable();
        assert!(ids.iter().copied().eq(hits.iter().map(|h| h.id)));
        assert_eq!(m.is_match(s), !ids.is_empty());
        assert_eq!(
            m.find(s),
            hits.iter().min_by_key(|h| (h.start, h.end, h.id)).copied()
        );
        match m.find_any(s) {
            Some(id) => assert!(ids.contains(&id)),
            None => assert!(ids.is_empty()),
        }
        hits
    };
    let inputs = [
        "ab!",
        "A-B ab",
        "a-b AB stop",
        "ab ab",
        "a-b",
        "ab BAD",
        "1 ABC",
        "國ab",
        "ＡＢ",
        "💡a-b",
        &"a-b AB ".repeat(600),
    ];
    let hits = inputs.map(|s| snapshot(&matcher, s));
    matcher.general_mut().input = InputPlan::Separate;
    assert_eq!(hits, inputs.map(|s| snapshot(&matcher, s)));
}

#[test]
fn ascii_can_rule_out_every_group() {
    let m = Matcher::builder()
        .add_literal(1, P::NORMALIZE, "猫")
        .add_literal(2, P::VARIANT, "國")
        .build()
        .unwrap();
    assert!(m.general().input_groups("ABC", None, false).is_empty());
    assert!(!m.is_match("ABC"));
    assert!(m.find("ABC").is_none());
    assert!(m.match_ids("ABC").is_empty());
    assert!(m.find_all("ABC").is_empty());
    assert_eq!(m.match_ids("ABC猫"), [1]);
}

#[test]
fn unicode_views_keep_active_stages_and_fall_back_on_generated_changes() {
    let m = Matcher::builder()
        .add_literal(1, P::NONE, "中国")
        .add_literal(2, P::NORMALIZE, "a")
        .add_literal(3, P::VARIANT | P::NORMALIZE, "见")
        .add_literal(4, P::ROMANIZE_COMPACT, "zhongguo")
        .add_literal(5, P::DIGIT, "1")
        .build()
        .unwrap();
    let groups = |text| m.general().input_groups(text, None, false).len();
    let text = "中国A一";
    assert!(groups(text) < m.general().groups.len());
    let long = text.repeat(512);
    let original = m.general().groups.len();
    assert_eq!(m.general().input_groups(&long, None, true).len(), original);
    assert!(groups(&long) < original);
    assert_eq!(m.find(&long), m.find(text));
    let mut ids = m.match_ids(text);
    ids.sort_unstable();
    assert_eq!(ids, [1, 2, 4, 5]);
    // Fullwidth punctuation and letters fold entirely to ASCII.
    let folded = "中国，Ａ！";
    assert!(groups(folded) < original);
    assert_eq!(
        m.find_all(folded)
            .into_iter()
            .find(|h| h.id == 2)
            .map(|h| &folded[h.start..h.end]),
        Some("Ａ")
    );
    for text in ["見", "⾒"] {
        assert_eq!(groups(text), m.general().groups.len());
        assert_eq!(m.match_ids(text), [3]);
    }
}

fn checked_positions(m: &Matcher, s: &str) -> Vec<crate::Match> {
    let mut hits = m.find_all(s);
    hits.sort_by_key(|h| h.id);
    let mut ids = m.match_ids(s);
    ids.sort_unstable();
    assert!(ids.iter().copied().eq(hits.iter().map(|h| h.id)));
    assert_eq!(m.is_match(s), !ids.is_empty());
    assert_eq!(
        m.find(s),
        hits.iter().min_by_key(|h| (h.start, h.end, h.id)).copied()
    );
    match m.find_any(s) {
        Some(id) => assert!(ids.contains(&id)),
        None => assert!(ids.is_empty()),
    }
    hits
}

#[test]
fn stable_raw_terms_only_prove_positive_witnesses() {
    let p = P::NORMALIZE | P::VARIANT;
    let m = Matcher::builder()
        .add_expression(1, p, "见")
        .add_expression(2, p, "速度")
        .add_expression(3, p, "服务~慢")
        .build()
        .unwrap();
    assert!(m.general().direct_majority().unwrap().stable_terms);
    for (doc, ids) in [
        ("服务慢".to_owned(), vec![]),
        ("服务慢⾒".to_owned(), vec![1]),
        ("速度⾒".to_owned(), vec![1, 2]),
        ("⾒速度".to_owned(), vec![1, 2]),
        (format!("{}速度", "ξ".repeat(63)), vec![2]),
        (format!("{}⾒", "ξ".repeat(80)), vec![1]),
    ] {
        let hits = checked_positions(&m, &doc);
        assert_eq!(hits.iter().map(|h| h.id).collect::<Vec<_>>(), ids);
    }
}

#[test]
fn raw_mask_proves_conjunctions_but_waits_for_generated_vetoes() {
    let p = P::NORMALIZE | P::VARIANT;
    let m = Matcher::builder()
        .add_expression(1, p, "甲&乙")
        .add_expression(2, p, "丙~见")
        .add_expression(3, p, "甲甲")
        .add_expression(4, p, "丁")
        .add_expression(5, p, "戊")
        .build()
        .unwrap();
    let g = m.general().direct_majority().unwrap();
    assert!(g.stable_terms && g.local_masks().is_some());
    for (s, ids) in [
        ("甲ß乙", vec![1]),
        ("丙", vec![2]),
        ("丙⾒", vec![]),
        ("丙甲⾒乙", vec![1]),
        ("⾒", vec![]),
        ("丙甲乙", vec![1, 2]),
    ] {
        let hits = checked_positions(&m, s);
        assert_eq!(hits.iter().map(|h| h.id).collect::<Vec<_>>(), ids);
    }
    let crossing = format!("丙{}⾒", "ξ".repeat(64));
    assert!(checked_positions(&m, &crossing).is_empty());
}

// Each expected proof names its first literal spelling in the source. This
// checks original byte offsets independently of the transformed projections.
fn check_proofs(m: &Matcher, text: &str, expected: &[(crate::RuleId, &str)]) {
    let expected = expected
        .iter()
        .map(|&(id, source)| {
            let start = text.find(source).unwrap();
            crate::Match {
                id,
                start,
                end: start + source.len(),
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(checked_positions(m, text), expected, "{text:?}");
}

#[test]
fn non_ascii_terms_keep_barriers_until_a_stage_really_removes_them() {
    let raw = P::NORMALIZE | P::VARIANT;
    let m = Matcher::builder()
        .add_expression(0, raw, "停车~见")
        .add_expression(u32::MAX, raw | P::DELETE, "停车~见")
        .build()
        .unwrap();
    for text in ["停Ａ车", "停ﬃ车", "停⾞ ⾒", "停-车 見"] {
        check_proofs(&m, text, &[]);
    }
    check_proofs(&m, "停-车", &[(u32::MAX, "停-车")]);
    check_proofs(&m, "停-車", &[(u32::MAX, "停-車")]);
    // The radical folds to 車 but is itself a symbol removed by DELETE.
    check_proofs(&m, "停-⾞", &[]);
    check_proofs(&m, "停⾞", &[(0, "停⾞"), (u32::MAX, "停⾞")]);
}

#[test]
fn later_stages_can_create_requirements_and_vetoes() {
    for (stage, source, term) in [
        (P::VARIANT, "⾒", "见"),
        (P::DIGIT, "⼀", "1"),
        (P::DIGIT | P::VARIANT, "⑴參", "13"),
        (P::DIACRITIC, "É", "e"),
        (P::CONFUSABLE, "а", "a"), // Cyrillic small a
        (P::ROMANIZE_COMPACT, "西安", "xian"),
        (P::EMOJI | P::DIACRITIC, "🪅", "pinata"),
    ] {
        let flags = P::NORMALIZE | P::DELETE | stage;
        let m = Matcher::builder()
            .add_expression(17, flags, format!("jk&{term}"))
            .add_expression(91, flags, format!("jk~{term}"))
            .build()
            .unwrap();
        check_proofs(&m, "Ｊ-k", &[(91, "Ｊ-k")]);
        let text = format!("{source} Ｊ-k");
        check_proofs(&m, &text, &[(17, &text)]);
    }
}

#[test]
fn deletion_with_other_folds_does_not_imply_normalization() {
    let m = Matcher::builder()
        .add_expression(3, P::DELETE | P::DIACRITIC, "ab~e")
        .build()
        .unwrap();
    check_proofs(&m, "猫a-b", &[(3, "a-b")]);
    for text in ["A-b", "猫A-b", "猫a-bé"] {
        check_proofs(&m, text, &[]);
    }
}

#[test]
fn deleted_expansions_supply_ordinary_proofs_and_late_vetoes() {
    for extra in [P::NONE, P::DIACRITIC, P::DIGIT | P::VARIANT] {
        let flags = P::NORMALIZE | P::DELETE | extra;
        let m = Matcher::builder()
            .add_expression(0, flags, "ab~tm")
            .add_expression(87, flags, "tm&ab")
            .add_expression(u32::MAX, flags, "tm")
            .build()
            .unwrap();
        check_proofs(&m, "Ａ-b", &[(0, "Ａ-b")]);
        check_proofs(&m, "Ａ™b", &[(87, "Ａ™b"), (u32::MAX, "™")]);
        let text = format!("Ａ-b{}™", "x".repeat(128));
        check_proofs(&m, &text, &[(87, &text), (u32::MAX, "™")]);
    }
}

#[test]
fn counts_use_one_view_for_the_minimum_and_either_for_overflow() {
    let flags = P::NORMALIZE | P::DELETE | P::DIACRITIC;
    let m = Matcher::builder()
        .add_expression(9, flags, "x&ab|tm{2,3}&z{0,1}")
        .build()
        .unwrap();
    // A™B contributes one tm before deletion and one ab after it.
    for text in [
        "x A™B",
        "x A™B A™B ™ ™",
        "x A™B A™B A-B A-B",
        "x A™B A-B zz",
    ] {
        check_proofs(&m, text, &[]);
    }
    // The ordinary view reaches two hits before the second B.
    check_proofs(&m, "x A™B A™B AB z", &[(9, "x A™B A™")]);
    for proof in ["x A™B ™", "x A™B A-B"] {
        check_proofs(&m, &format!("{proof} AB z"), &[(9, proof)]);
    }
}

#[test]
fn deletion_cannot_discard_punctuation_or_word_boundaries() {
    let flags = P::NORMALIZE | P::DELETE;
    for (term, source) in [("a-b", "Ａ-b"), (r"\bab\b", "Ａb")] {
        let m = Matcher::builder()
            .add_expression(1, flags, format!("zz&{term}"))
            .add_expression(2, flags, format!("zz~{term}"))
            .build()
            .unwrap();
        let text = format!("z-z {source}");
        check_proofs(&m, &text, &[(1, &text)]);
        check_proofs(&m, "z-z xab", &[(2, "z-z")]);
    }
}

#[test]
fn same_terms_in_different_scopes_keep_independent_ranges_and_vetoes() {
    let raw = P::NORMALIZE;
    let both = raw | P::DELETE;
    let m = Matcher::builder()
        .add_expression(u32::MAX, raw, "ab~cd")
        .add_expression(0, both, "ab~cd")
        .add_expression(65_537, raw, "ab&cd")
        .add_expression(1, both, "ab&cd")
        .build()
        .unwrap();
    for n in [0, 62, 63, 64, 126, 127, 128, 65_536] {
        let pad = "x".repeat(n);
        check_proofs(
            &m,
            &format!("{pad}A-B--AB"),
            &[(0, "A-B"), (u32::MAX, "AB")],
        );
        check_proofs(
            &m,
            &format!("{pad}A-B--AB--C-D"),
            &[(1, "A-B--AB--C-D"), (u32::MAX, "AB")],
        );
        check_proofs(&m, &format!("{pad}ABCD"), &[(1, "ABCD"), (65_537, "ABCD")]);
    }
}

#[test]
fn deleted_expansions_preserve_folds_on_both_sides_of_a_witness_prefix() {
    let flags = P::NORMALIZE | P::DELETE | P::VARIANT | P::DIACRITIC;
    let m = Matcher::builder()
        .add_expression(11, flags, "tm见e&ab")
        .add_expression(12, flags, "ab~tm见e")
        .build()
        .unwrap();
    for n in [0, 117, 121, 124, 128, 257] {
        let text = format!("a-b{}™見É", "x".repeat(n));
        check_proofs(&m, &text, &[(11, &text)]);
        let text = format!("{}™見Éa-b", "x".repeat(n));
        check_proofs(&m, &text, &[(11, "™見Éa-b")]);
    }
}

#[test]
fn shared_normalization_check_preserves_prefixes_and_ties() {
    let mut m = Matcher::builder()
        .add_literal(4, P::NORMALIZE, "見")
        .add_literal(3, P::NORMALIZE, "天气")
        .add_literal(2, P::NORMALIZE | P::DELETE, "天地")
        .add_literal(1, P::NORMALIZE, "天地")
        .build()
        .unwrap();
    let plain = "天-地 天气";
    let edited = "天-地 天气 ⾒";
    let long = "天-地 ⾒".repeat(600);
    assert_eq!(m.find("⾒").unwrap().id, 4);
    let groups = |s| m.general().input_groups(s, None, false);
    assert!(
        groups(plain)
            .iter()
            .all(|g| g.normalization_check == Some(0))
    );
    assert!(
        groups(edited)
            .iter()
            .all(|g| g.normalization_check.is_none())
    );
    // Both witnesses and complete ID sets can settle on the prefix.
    for early in [false, true] {
        assert!(std::ptr::eq(
            m.general().input_groups(&long, None, early),
            m.general().groups.as_ref()
        ));
    }

    let tie = format!("天地{}⾒", "天".repeat(400));
    let cases = [
        plain,
        edited,
        &long,
        &tie,
        "天地Ａ",
        "天⾒地",
        "天 气",
        "天",
    ];
    let snapshot = |m: &Matcher, s: &str| {
        let mut hits = m.find_all(s);
        hits.sort_by_key(|h| h.id);
        let mut ids = m.match_ids(s);
        ids.sort_unstable();
        (m.is_match(s), m.find(s), ids, hits)
    };
    let actual = cases.map(|s| snapshot(&m, s));
    m.general_mut().input = InputPlan::Separate;
    assert_eq!(actual, cases.map(|s| snapshot(&m, s)));
}

#[test]
fn joint_fold_keeps_raw_guards_counts_and_vetoes_on_the_source() {
    // Same spelling and different scopes. Fullwidth letters and ligatures
    // generate extra hits. The trademark sign also changes adjacent guards.
    let rules = [
        r"\bab\b",
        r"\bffi\b|fi",
        "ff|f{2,3}~v",
        "ab&ff~bad",
        "aa{2,}",
        "aa|aaa{2,4}",
        "s{2}",
        "ab~v",
        "秋&星~雨",
        "秋|星{2,}",
        "x~a",
    ];
    let matcher = |scopes: &[P]| {
        let mut b = Matcher::builder();
        for &scope in scopes {
            for (id, &expr) in rules.iter().enumerate() {
                b = b.add_expression(
                    2 * id as u32 + u32::from(scope == P::NORMALIZE),
                    scope,
                    expr,
                );
            }
        }
        b.build().unwrap()
    };
    let combined = matcher(&[P::NONE, P::NORMALIZE]);
    assert!(combined.general().joint_fold().is_some());
    let raw = matcher(&[P::NONE]);
    let folded = matcher(&[P::NORMALIZE]);
    let mut docs = vec![String::new()];
    for pad in [0, 123, 125, 126, 127, 128, 129, 255, 4096] {
        for term in [
            "abz",
            "ＡＢz",
            "™ab",
            "ab™",
            "abﬃ",
            "ﬃ ffi",
            "ﬀff",
            "ffＶ",
            "fﬀf",
            "ß",
            "aＡaa",
            "aaa",
            "ＡＢ ff BAD",
            "ab ff ＢＡＤ",
            "秋星雨",
            "星 秋",
            "a\u{301}b",
            "ßss",
            "xＡ",
            "ab",
            "AB",
            "abＶ",
        ] {
            docs.push(format!("{}{term}{}", " ".repeat(pad), " ".repeat(260)));
        }
    }
    let docs: Vec<_> = docs.iter().map(String::as_str).collect();
    let existence = combined.batch_is_match(&docs);
    let witnesses = combined.batch_find_any(&docs);
    let first = combined.batch_find(&docs);
    let mut ids = combined.batch_match_ids(&docs);
    let mut ranges = combined.batch_find_all(&docs);
    let (mut id_rows, mut range_rows) = (vec![], vec![]);
    combined.batch_match_ids_into(&docs, &mut id_rows);
    combined.batch_find_all_into(&docs, &mut range_rows);
    assert_eq!(ids, id_rows);
    assert_eq!(ranges, range_rows);
    for (i, &text) in docs.iter().enumerate() {
        let mut expected = raw.find_all(text);
        expected.extend(folded.find_all(text));
        expected.sort_by_key(|hit| hit.id);
        assert_eq!(checked_positions(&combined, text), expected, "{text:?}");
        assert_eq!(existence[i], !expected.is_empty());
        assert_eq!(first[i], combined.find(text));
        ranges[i].sort_by_key(|hit| hit.id);
        ids[i].sort_unstable();
        assert_eq!(ranges[i], expected);
        assert!(ids[i].iter().copied().eq(expected.iter().map(|hit| hit.id)));
        assert_eq!(witnesses[i].is_some(), existence[i]);
        assert!(witnesses[i].is_none_or(|id| ids[i].contains(&id)));
    }
}

#[test]
fn joint_fold_rejects_unstable_raw_alternatives_and_vetoes() {
    for term in [r"\bab\b|ＡＢ", r"\bab\b~ＢＡＤ", "a|B{2,}"] {
        let m = Matcher::builder()
            .add_expression(1, P::NONE, term)
            .add_expression(2, P::NORMALIZE, r"\bffi\b")
            .build()
            .unwrap();
        assert!(m.general().joint_fold().is_none());
    }
}

#[test]
fn remapped_keys_verify_raw_alternatives_and_vetoes() {
    let raw = [
        r"\bab\b|ＡＢ",
        r"\bab\b~ＢＡＤ",
        "a|B{2,}",
        r"\bß\b",
        "ß|ss{2,3}",
        "A|a|Ａ{2,}",
        "Ａ&ﬃ~ß",
        "ＡＡ|Ａ{2,}",
        r"\bЁлка\b",
        "Σ|ς|σ{2,}",
        "ﬃ|ffi~Ｂ",
        "Ｆ|F{2,}",
    ];
    let normalized = [
        r"\bffi\b",
        r"\bss\b",
        "ab~BAD",
        "ёлка{2,}",
        "σ|α{2,}",
        "a~b",
        "ss|s{2,3}",
        "aa|a{2,}",
    ];
    let build = |a, b| {
        let mut builder = Matcher::builder();
        if a {
            for (i, expr) in raw.into_iter().enumerate() {
                builder = builder.add_expression(i as u32 * 2, P::NONE, expr);
            }
        }
        if b {
            for (i, expr) in normalized.into_iter().enumerate() {
                builder = builder.add_expression(i as u32 * 2 + 1, P::NORMALIZE, expr);
            }
        }
        builder.build().unwrap()
    };
    let both = build(true, true);
    let exact = build(true, false);
    let folded = build(false, true);
    assert!(
        !both
            .general()
            .combined_index()
            .unwrap()
            .raw_words
            .is_empty()
    );
    for pad in [0, 63, 125, 127, 128, 255, 4096] {
        for tail in [
            "ＡＢ",
            "ab ＢＡＤ",
            "ab BAD",
            "aB",
            "ab",
            "ＡＡＡ",
            "ＡＡ A a",
            "ﬃ ß",
            "ffi ss",
            "ßß",
            "ßss",
            "ssß",
            "Ёлка ёлка",
            "Σςσ",
            "ﬃＢ",
            "™ＡＢ",
            "ＡＢ™",
            "ＦFﬃ",
            "Ａﬃ",
            "👋Σﬃß",
        ] {
            let text = format!("{}{tail}{}", " ".repeat(pad), " ".repeat(300));
            let mut expected = exact.find_all(&text);
            expected.extend(folded.find_all(&text));
            expected.sort_by_key(|h| h.id);
            assert_eq!(checked_positions(&both, &text), expected, "{text:?}");
            assert_eq!(both.batch_find(&[&text]), [both.find(&text)]);
            let mut all = both.batch_find_all(&[&text]).pop().unwrap();
            all.sort_by_key(|h| h.id);
            assert_eq!(all, expected);
        }
    }
}

#[test]
fn joint_fold_rejects_unstable_raw_terms_in_other_pipelines() {
    for pipeline in [P::VARIANT, P::NORMALIZE | P::VARIANT] {
        let m = Matcher::builder()
            .add_expression(1, P::NONE, r"\b見\b")
            .add_expression(2, pipeline, r"\b见\b")
            .build()
            .unwrap();
        assert!(m.general().joint_fold().is_none());
        assert!(m.general().combined_index().is_none());
    }
}

#[test]
fn remapped_ascii_hits_need_exact_bytes_even_without_counts() {
    for raw in ["Alpha|Ａlpha", r"\bAlpha\b|Ａlpha"] {
        let m = Matcher::builder()
            .add_expression(1, P::NONE, raw)
            .add_expression(2, P::NORMALIZE, "ALPHA|Bravo")
            .add_expression(3, P::NONE, "charlie~Delta")
            .add_expression(4, P::NORMALIZE, "echo~foxtrot")
            .build()
            .unwrap();
        let group = m.general().combined_index().unwrap();
        assert!(group.ascii_folded && group.uncounted);
        assert_eq!(group.presence_only(), raw == "Alpha|Ａlpha");
        assert!(m.general().joint_fold().is_none());
        for (text, ids) in [
            ("alpha", &[2][..]),
            ("ALPHA", &[2]),
            ("Alpha", &[1, 2]),
            ("Ａlpha", &[1, 2]),
            ("charlie Delta", &[]),
            ("charlie DELTA", &[3]),
            ("charlie delta", &[3]),
            ("Echo Foxtrot", &[]),
        ] {
            for padding in [0, 4096] {
                let text = format!("{text}{}", " ".repeat(padding));
                let hits = checked_positions(&m, &text);
                assert!(
                    hits.iter().map(|hit| hit.id).eq(ids.iter().copied()),
                    "{text:?}"
                );
            }
        }
    }
}

#[test]
fn joint_fold_preserves_counts_and_defers_guards_at_witness_cuts() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, r"\bab\b")
        .add_expression(2, P::NORMALIZE, r"\bcd\b")
        .add_expression(3, P::NORMALIZE, r"ef{2,}")
        .add_expression(4, P::NONE, "gh~z")
        .build()
        .unwrap();
    assert!(m.general().joint_fold().is_some());
    for (term, expected) in [
        ("abz", None),
        ("CDz", None),
        ("EF", None),
        ("gh", None),
        ("CD!", Some(2)),
        ("ab!", Some(1)),
        ("EFef", Some(3)),
    ] {
        let text = format!("{}{term}{}z", " ".repeat(126), " ".repeat(256));
        assert_eq!(m.find_any(&text), expected);
        assert_eq!(m.batch_is_match(&[&text]), [expected.is_some()]);
        assert_eq!(m.find(&text).map(|hit| hit.id), expected);
    }
}

#[test]
fn joint_fold_matches_independent_scalar_pipelines() {
    for (pipeline, key, generated) in [
        (P::DIACRITIC, "cafe", "cafe\u{301}"),
        (P::CONFUSABLE, "cat", "cаt"),
        (P::DIGIT, "12", "⑴②"),
        (P::VARIANT, "国", "國"),
        (P::NORMALIZE, "ss", "ß"),
        (P::NORMALIZE | P::DIACRITIC, "cafe", "ＣＡＦÉ"),
        (P::NORMALIZE | P::VARIANT | P::DIGIT, "见1", "⾒⑴"),
        (P::ROMANIZE_COMPACT, "xian", "西安"),
    ] {
        let transformed = pipeline.apply(generated);
        assert_eq!(transformed, key);
        assert_eq!(pipeline.apply(&transformed), key);
        let build = |scopes: &[P]| {
            let mut b = Matcher::builder();
            for &scope in scopes {
                let i = u32::from(scope == pipeline);
                b = b
                    .add_expression(i, scope, format!(r"\b{key}\b"))
                    .add_expression(i + 2, scope, format!("{key}{{2,}}~stop"));
                if scope == pipeline {
                    b = b.add_expression(i + 4, scope, format!(r"\b{generated}\b&ok"));
                }
            }
            b.build().unwrap()
        };
        // The generated spelling changes under the pipeline, so omit that
        // alternative on the raw side to keep it eligible for the joint index.
        let combined = build(&[P::NONE, pipeline]);
        assert!(combined.general().joint_fold().is_some(), "{pipeline:?}");
        let raw = build(&[P::NONE]);
        let folded = build(&[pipeline]);
        for text in [
            format!("{generated} {generated} ok"),
            format!("{key} {generated}"),
            format!("{key} {key} stop"),
            format!("{key}\u{301}a {key}\u{301}{key}"),
            format!("{} {generated} ok {key}", " ".repeat(126)),
        ] {
            let mut expected = raw.find_all(&text);
            expected.extend(folded.find_all(&text));
            expected.sort_by_key(|hit| hit.id);
            assert_eq!(
                checked_positions(&combined, &text),
                expected,
                "{pipeline:?}: {text}"
            );
        }
    }
}

#[test]
fn joint_fold_excludes_token_spacing_and_companion_views() {
    for flags in [P::ROMANIZE, P::EMOJI, P::NORMALIZE | P::DELETE] {
        let m = Matcher::builder()
            .add_expression(1, P::NONE, r"\bword\b")
            .add_expression(2, flags, r"\bword\b&ok")
            .build()
            .unwrap();
        assert!(m.general().joint_fold().is_none());
    }
}

#[test]
fn keep_separate_groups_for_direct_and_high_fanout_terms() {
    let direct = Matcher::builder()
        .add_expression(0, P::NONE, "foo|bar")
        .add_expression(1, P::NORMALIZE, r"\bfoo\b")
        .build()
        .unwrap();
    assert!(direct.general().joint_fold().is_none());
    assert!(direct.general().combined_index().is_some());

    for (many, other) in [(P::NONE, P::NORMALIZE), (P::NORMALIZE, P::NONE)] {
        let mut b = Matcher::builder().add_expression(0, other, r"\btest\b");
        for i in 1..=32 {
            b = b.add_expression(i, many, format!("a|word{i}~v"));
        }
        let m = b.build().unwrap();
        assert!(m.general().joint_fold().is_none());
        assert_eq!(m.match_ids(&"a".repeat(256)).len(), 32);
        assert_eq!(
            m.match_ids("Ａ").len(),
            if many == P::NONE { 0 } else { 32 }
        );
        assert_eq!(m.match_ids("a v test"), [0]);
        assert_eq!(m.find_all("a").len(), 32);
    }
}

#[test]
fn shared_fact_with_private_anchors_retains_the_local_plan() {
    let mut b = Matcher::builder().add_expression(0, P::NORMALIZE, r"\btest\b");
    for i in 1..=4 {
        b = b.add_expression(i, P::NONE, format!("word{i}&z"));
    }
    let m = b.build().unwrap();
    assert!(m.general().joint_fold().is_none());
    assert!(
        m.general()
            .groups
            .iter()
            .any(|group| group.local_anchors().is_some())
    );
    assert_eq!(m.match_ids("word1 word1 z"), [1]);
}

#[test]
fn joint_fold_allows_either_term_order_but_waits_for_vetoes() {
    let m = Matcher::builder()
        .add_expression(9, P::NONE, r"\bfoo\b&bar")
        .add_expression(21, P::NORMALIZE, r"\bbaz\b&qux")
        .add_expression(42, P::NORMALIZE, "one&two~stop")
        .build()
        .unwrap();
    assert!(m.general().joint_fold().is_some());
    for (prefix, expected) in [
        ("foo bar", Some(9)),
        ("bar foo", Some(9)),
        ("ＢＡＺ QUX", Some(21)),
        ("QUX ＢＡＺ", Some(21)),
        ("one two", None),
        ("two one", None),
        ("one two foo bar", Some(9)),
        ("one two ＢＡＺ QUX", Some(21)),
    ] {
        let text = format!("{prefix} {} STOP", " ".repeat(1024));
        assert_eq!(m.find_any(&text), expected);
        assert_eq!(m.is_match(&text), expected.is_some());
    }
}

#[test]
fn identical_guarded_conditions_share_the_folded_scan_without_crossing_scopes() {
    let matcher = |include: &[P]| {
        let mut builder = Matcher::builder();
        for i in 0..32 {
            let pipeline = if i % 2 == 0 { P::NONE } else { P::NORMALIZE };
            if include.contains(&pipeline) {
                let expression = match i % 8 {
                    0 | 1 => r"\bshared\b&value",
                    2 | 3 => r"\bshared\b~deny",
                    4 | 5 => r"\bshared\b{2,}&entry",
                    _ => r"\bshared\b&first~block",
                };
                builder = builder.add_expression(i, pipeline, expression);
            }
        }
        for (id, pipeline) in [(32, P::NONE), (33, P::NORMALIZE)] {
            if include.contains(&pipeline) {
                builder = builder.add_expression(id, pipeline, r"\bshared\b&dass");
            }
        }
        builder.build().unwrap()
    };
    let both = matcher(&[P::NONE, P::NORMALIZE]);
    let raw = matcher(&[P::NONE]);
    let folded = matcher(&[P::NORMALIZE]);
    assert!(both.general().joint_fold().unwrap().ascii_folded);
    // A non-ASCII key can expand entirely to ASCII.
    let expansion = checked_positions(&both, "shared daß");
    assert!(expansion.iter().any(|hit| hit.id == 33));
    assert!(!expansion.iter().any(|hit| hit.id == 32));
    for pad in [0, 121, 122, 123, 128, 4096] {
        for content in [
            "SHARED value",
            "shared VALUE",
            "shared deny",
            "shared daß",
            "shared dass",
            "SHARED DASS",
            "SHARED💡dass",
            "shared DASS",
            "shared DASS é",
            "💡 shared DASS",
            "SHARED daß",
            "shared ｖａｌｕｅ",
            "shared DENY",
            "Ｑshared ＳＨＡＲＥＤ ＶＡＬＵＥ",
            "shared FIRST ＢＬＯＣＫ",
            "shared SHARED entry",
            "SHARED shared entry",
            "shared shared ENTRY",
            "shared shared entry",
            "shared💡VALUE",
            "shared_ value",
            "éshared value",
            "開 SHARED value",
            "shared first deny",
        ] {
            let text = format!("{}{content}{}", " ".repeat(pad), " ".repeat(260));
            let mut expected = raw.find_all(&text);
            expected.extend(folded.find_all(&text));
            expected.sort_by_key(|hit| hit.id);
            assert_eq!(checked_positions(&both, &text), expected, "{pad} {content}");
        }
    }
}

#[test]
fn joint_witness_requires_a_complete_scan_when_every_rule_has_a_veto() {
    let build = |positive| {
        let mut builder = Matcher::builder()
            .add_expression(1, P::NONE, r"\bpermit\b{2,}~deny")
            .add_expression(2, P::NORMALIZE, r"\bdass\b~stop");
        if positive {
            builder = builder.add_expression(3, P::NONE, "ok&done");
        }
        builder.build().unwrap()
    };
    let veto = build(false);
    let mixed = build(true);
    assert!(!veto.general().joint_fold().unwrap().early_witness);
    assert!(mixed.general().joint_fold().unwrap().early_witness);
    for len in [0, 128, 384, 4096, 8192] {
        let prefix = format!("permit permit daß ok done {}", " ".repeat(len));
        let docs = ["deny ＳＴＯＰ", "deny", "STOP"].map(|tail| format!("{prefix}{tail}"));
        let inputs = docs.each_ref().map(String::as_str);
        assert_eq!(veto.batch_find_any(&inputs), [None, Some(2), Some(1)]);
        assert_eq!(veto.batch_is_match(&inputs), [false, true, true]);
        for (text, expected) in inputs.into_iter().zip([None, Some(2), Some(1)]) {
            assert_eq!(veto.find_any(text), expected);
            assert_eq!(veto.is_match(text), expected.is_some());
            assert_eq!(
                veto.match_ids(text),
                expected.into_iter().collect::<Vec<_>>()
            );
        }
        assert_eq!(mixed.find_any(inputs[0]), Some(3));
    }
}

#[test]
fn joint_witness_windows_count_crossing_hits_once_and_keep_guards() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, r"\bword\b{2,}&tail")
        .add_expression(2, P::NORMALIZE, r"\bdass\b{2,}&target")
        .add_expression(3, P::NORMALIZE, "s{3,}&peak")
        .add_expression(4, P::NORMALIZE, r"\bpermit\b~stop")
        .build()
        .unwrap();
    assert!(m.general().joint_fold().is_some());
    for pad in 111..132 {
        for (middle, end, expected) in [
            ("word", "tail", None),
            ("word", "tail word", Some(1)),
            ("word", "tail WORD", None),
            ("_word", "tail word", None),
            ("word_", "tail word", None),
            ("開word", "tail word", None),
            ("daß", "target", None),
            ("daß", "TARGET ＤＡＳＳ", Some(2)),
            ("ＤＡＳＳ", "TARGET daß", Some(2)),
            ("ＤＡＳＳx", "TARGET daß", None),
            ("ß", "peak", None),
            ("ß", "peak S", Some(3)),
            ("permit", "ＳＴＯＰ", None),
            ("permit", "", Some(4)),
        ] {
            let text = format!("{}{middle}{}{end}", " ".repeat(pad), " ".repeat(2048));
            assert_eq!(m.find_any(&text), expected, "{pad} {middle} {end}");
            assert_eq!(m.is_match(&text), expected.is_some());
            assert_eq!(m.match_ids(&text), expected.into_iter().collect::<Vec<_>>());
        }
    }
}

#[test]
fn normalized_first_prefix_respects_crossings_and_original_offsets() {
    let matcher = [
        "moon",
        "moonlight",
        "river",
        "dass",
        "éclair",
        "green",
        "trail",
        "straße",
    ]
    .into_iter()
    .enumerate()
    .fold(Matcher::builder(), |b, (i, s)| {
        b.add_literal(i as u32, P::NORMALIZE, s)
    })
    .build()
    .unwrap();
    assert!(matcher.general().groups[0].ascii_folded);
    for length in [4095, 4096, 4097, 16383, 16384] {
        for pad in [0, 52, 57, 60, 61, 62, 63, 64, 65, 127, 382] {
            for s in [
                "moonlight",
                "daß",
                "ＲＩＶＥＲ",
                "éclair",
                "🙂Straße",
                "absent",
            ] {
                let mut text = format!("{}{s} {}", ".".repeat(pad), "x".repeat(length));
                text.truncate(length - 8);
                text.push_str(" ＡZzzz");
                let hits = checked_positions(&matcher, &text);
                assert_eq!(hits.is_empty(), s == "absent");
            }
        }
    }
}

#[test]
fn counted_spellings_retire_without_hiding_other_proofs() {
    for remap in [false, true] {
        let build = |scopes: &[P]| {
            let mut builder = Matcher::builder();
            for &scope in scopes {
                for (id, rule) in [
                    "aa{2,}&end~late",
                    "pie|applepiepiex{2,}",
                    "cat{2}",
                    r"\bcat\b{3,}",
                    "s{2,}",
                    "s|ss{3}",
                ]
                .into_iter()
                .enumerate()
                {
                    builder = builder.add_expression(
                        2 * id as u32 + u32::from(scope == P::NORMALIZE),
                        scope,
                        rule,
                    );
                }
                if remap && scope == P::NONE {
                    builder = builder.add_expression(20, scope, "Cat{2,}");
                }
            }
            builder.build().unwrap()
        };
        let both = build(&[P::NONE, P::NORMALIZE]);
        let exact = build(&[P::NONE]);
        let folded = build(&[P::NORMALIZE]);
        let group = if remap {
            both.general().combined_index().unwrap()
        } else {
            both.general().joint_fold().unwrap()
        };
        assert_eq!(!group.raw_words.is_empty(), remap);
        assert!(!group.uncounted && group.quads.is_none() && group.index.dfa().is_some());
        for len in [383, 384, 4095, 4096, 8193] {
            for (head, tail) in [
                // The third overlapping hit cannot erase a late veto.
                ("aaaa", "end"),
                ("aaaa", "end LATE"),
                // Two short hits precede an alternative with an earlier start.
                ("applepiepiex", "pie"),
                // One expansion yields two equal source endpoints and a suffix.
                ("ß", ""),
                ("ß", "s"),
                ("ss", "SS"),
                // Shared thresholds, guard failures and raw aliases.
                ("cat cat", ""),
                ("scat scat", "cat CAT cat cat"),
                ("CAT cat Cat", "Cat cat"),
                // Sparse non-ASCII edits surround ASCII case changes.
                ("ßAAAA Cat", "ＡＥＮＤ LATE"),
                ("ﬃCAT cat Cat", "Cat cat 𝕒"),
            ] {
                let text = format!("{head}{}{tail}", " ".repeat(len - head.len() - tail.len()));
                let mut expected = exact.find_all(&text);
                expected.extend(folded.find_all(&text));
                expected.sort_by_key(|hit| hit.id);
                assert_eq!(
                    checked_positions(&both, &text),
                    expected,
                    "{len} {head} {tail}"
                );
            }
        }
    }
}

#[test]
fn folded_repetition_keeps_other_scopes_alternatives_and_counts_live() {
    let build = |scopes: &[P]| {
        let mut builder = Matcher::builder();
        for &scope in scopes {
            for (id, rule) in [
                "pie|applepiex&end",
                r"\bcat\b&end",
                "ss&end",
                "aa{2,}&end",
                "cat~late",
            ]
            .into_iter()
            .enumerate()
            {
                builder = builder.add_expression(
                    2 * id as u32 + u32::from(scope == P::NORMALIZE),
                    scope,
                    rule,
                );
            }
        }
        builder.build().unwrap()
    };
    let both = build(&[P::NONE, P::NORMALIZE]);
    let raw = build(&[P::NONE]);
    let folded = build(&[P::NORMALIZE]);
    assert!(both.general().joint_fold().is_some());
    // "pie" ends before "applepiex", but the longer alternative starts first.
    // The guarded spelling has to survive failed guards and folded-only hits.
    for initial in ["applepiex bobcatx", "APPLEPIEX CAT", "ß ＣＡＴ", "ss abc"] {
        for later in [
            "aaa",
            "cat ss aaa",
            "CAT cat aa aa",
            "ß cat late",
            "cat ".repeat(2000).as_str(),
        ] {
            let text = format!(
                "{initial} {} {later} end",
                " ".repeat(crate::search::MIN_BLOCK_BYTES)
            );
            let mut expected = raw.find_all(&text);
            expected.extend(folded.find_all(&text));
            expected.sort_by_key(|hit| hit.id);
            assert_eq!(checked_positions(&both, &text), expected);
            let mut batch = both.batch_find_all(&[&text]);
            batch[0].sort_by_key(|hit| hit.id);
            assert_eq!(batch[0], expected);
        }
    }
}

#[test]
fn unguarded_folded_witness_reuses_facts_and_rechecks_changed_spelling() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, "red|blue&alpha")
        .add_expression(2, P::NORMALIZE, "red|blue&omega")
        .add_expression(3, P::NORMALIZE, "plain|word~stop")
        .add_expression(4, P::NONE, "plain|word~deny")
        .add_expression(5, P::NORMALIZE, "dass|ffi&peak")
        .add_expression(6, P::NONE, "dass|ffi&raw")
        .build()
        .unwrap();
    let group = m.general().joint_fold().unwrap();
    assert!(group.ascii_folded && group.presence_only());
    for pad in [
        0, 64, 124, 241, 246, 248, 250, 252, 253, 254, 255, 256, 512, 4096,
    ] {
        for (start, middle, suffix, expected) in [
            ("red", "alpha", "", Some(1)),
            ("red", "ALPHA", "", None),
            ("RED", "alpha", "", None),
            ("red", "Ｏmega", "", Some(2)),
            ("Ｏmega", "blue", "", Some(2)),
            ("peak", "daß", "", Some(5)),
            ("peak", "ﬃ", "", Some(5)),
            ("raw", "daß", "", None),
            ("raw", "ﬃ", "", None),
            ("plain", "", "deny ＳＴＯＰ", None),
            ("PLAIN", "", "deny", Some(3)),
            ("plain", "", "stop DENY", Some(4)),
            ("plain", "ＳＴＯＰ", "deny", None),
        ] {
            let text = format!(
                "{start}{}{middle}{}{suffix}",
                " ".repeat(pad),
                " ".repeat(1024)
            );
            assert_eq!(
                m.find_any(&text),
                expected,
                "{pad} {start} {middle} {suffix}"
            );
            assert_eq!(m.is_match(&text), expected.is_some());
            assert_eq!(m.match_ids(&text), expected.into_iter().collect::<Vec<_>>());
            assert_eq!(m.find(&text).map(|hit| hit.id), expected);
        }
    }
}

#[test]
fn unguarded_folded_terms_cross_the_last_proven_prefix_byte() {
    for n in [1, 2, 31, 63, 64, 65] {
        let run = "x".repeat(n - 1);
        let expression = format!("red|blue&{run}a");
        let m = Matcher::builder()
            .add_expression(1, P::NONE, &expression)
            .add_expression(2, P::NORMALIZE, &expression)
            .add_expression(3, P::NONE, "write|take&go")
            .add_expression(4, P::NORMALIZE, "write|take&go")
            .build()
            .unwrap();
        // The width-65 dictionary uses the ordinary independent plans.
        if n <= 64 {
            let group = m.general().joint_fold().unwrap();
            assert!(group.ascii_folded && group.presence_only());
        }
        for end in 251..260 {
            let pad = " ".repeat(end - 3 - run.len());
            for (last, expected) in [("Ａ", &[2][..]), ("a", &[1, 2]), ("A", &[2]), ("Ｂ", &[])] {
                let text = format!("red{pad}{run}{last}{}", " ".repeat(768));
                let hits = checked_positions(&m, &text);
                assert!(hits.iter().map(|hit| hit.id).eq(expected.iter().copied()));
            }
        }
    }
}

#[test]
fn non_ascii_spelling_checks_both_normalized_neighbor_edges() {
    let one = Matcher::builder()
        .add_expression(1, P::NORMALIZE, r"\b見学\b~\b明日\b")
        .build()
        .unwrap();
    let counted = Matcher::builder()
        .add_expression(2, P::NORMALIZE, r"\b見学\b{2,}~\b明日\b")
        .build()
        .unwrap();
    let group = &one.general().groups[0];
    assert!(group.view_masks().is_some());
    assert!(counted.general().counted_index().is_some());
    // An ASCII replacement cannot participate in these spellings, but
    // the last and first normalized scalars may change different edges.
    for n in [0, 63, 127, 128, 4096] {
        let pad = " ".repeat(n);
        for (s, pipeline, expected) in [
            ("（見学），", P::NONE, Some("見学")),
            ("Ａ見学", P::NONE, None),
            ("見学ß", P::NONE, None),
            ("見学＿", P::NORMALIZE, None),
            ("™見学", P::NORMALIZE, None),
            ("⒈見学", P::NORMALIZE, Some("見学")),
            ("見学㏂", P::NORMALIZE, None),
            ("⾒学", P::NORMALIZE, Some("⾒学")),
            ("見学，明日", P::NONE, None),
            ("見学，明日＿", P::NORMALIZE, Some("見学")),
        ] {
            let text = format!("{pad}{s}");
            assert_eq!(group.search_pipeline(&text), pipeline, "{s}");
            check_proofs(&one, &text, expected.map(|w| (1, w)).as_slice());
        }
        for (s, expected) in [
            ("見学，見学", Some("見学，見学")),
            ("見学，見学＿", None),
            ("見学，⾒学", Some("見学，⾒学")),
            ("見学，見学，明日", None),
        ] {
            check_proofs(
                &counted,
                &format!("{pad}{s}"),
                expected.map(|w| (2, w)).as_slice(),
            );
        }
    }
}

#[test]
fn joined_non_ascii_terms_ignore_ascii_replacements_only_with_raw_guards() {
    let build = |scope| {
        Matcher::builder()
            .add_expression(1, P::NONE, r"\b見学\b~明日")
            .add_expression(2, P::NORMALIZE, "見学{2,}")
            .add_expression(3, scope, r"\b見学\b")
            .build()
            .unwrap()
    };
    let raw = build(P::NONE);
    let both = build(P::NORMALIZE);
    let group = raw.general().joint_fold().unwrap();
    assert_eq!(group.search_pipeline("見学™Ａ，"), P::NONE);
    assert_eq!(group.search_pipeline("⾒学"), P::NORMALIZE);
    assert!(
        both.general()
            .joint_fold()
            .unwrap()
            .normalization_check
            .is_none()
    );

    // The trademark sign becomes two word characters. An original
    // boundary before or after it need not survive normalization.
    for n in [0, 121, 122, 123, 124, 126, 127, 128, 129, 4096] {
        let pad = " ".repeat(n);
        for (s, expected, guarded) in [
            ("™見学", &[1, 3][..], &[1][..]),
            ("見学™", &[1, 3], &[1]),
            ("Ａ見学", &[], &[]),
            ("見学，見学 明日", &[2, 3], &[2, 3]),
            ("⾒学，⾒学", &[2], &[2, 3]),
            ("見学，⾒学", &[1, 2, 3], &[1, 2, 3]),
        ] {
            let text = format!("{pad}{s}{pad}");
            for (matcher, ids) in [(&raw, expected), (&both, guarded)] {
                let hits = checked_positions(matcher, &text);
                assert!(
                    hits.iter().map(|h| h.id).eq(ids.iter().copied()),
                    "{text:?}"
                );
                for hit in hits {
                    assert_eq!(hit.start, n + if s.starts_with('™') { 3 } else { 0 });
                    assert_eq!(
                        hit.end,
                        hit.start
                            + if hit.id == 2 {
                                "見学，見学".len()
                            } else {
                                "見学".len()
                            }
                    );
                }
            }
        }
    }
}

#[test]
fn joint_prefix_probes_keep_independent_occurrences_and_counted_order() {
    use crate::search::Index;

    let build = |counted: &str| {
        let mut builder = Matcher::builder()
            .add_expression(1, P::NONE, r"\b見学\b~明日")
            .add_expression(2, P::NORMALIZE, "見学{2,}")
            .add_expression(3, P::NORMALIZE, "東京大学|京大&見学")
            .add_expression(4, P::NONE, "東京大学|京大")
            .add_expression(5, P::NORMALIZE, counted);
        for i in 0..128 {
            let ch = char::from_u32(0x4e00 + i).unwrap();
            builder = builder.add_expression(100 + i, P::NONE, format!("{ch}山川"));
        }
        builder.build().unwrap()
    };
    let independent = build("東京大学{2,}");
    let alternatives = build("東京大学|京大{2,}");
    assert!(matches!(
        independent.general().joint_fold().unwrap().index,
        Index::Prefix(_)
    ));
    assert!(!matches!(
        alternatives.general().joint_fold().unwrap().index,
        Index::Prefix(_)
    ));

    for n in [1, 63, 64, 65, 127, 128, 129, 255, 256, 4096] {
        let ascii = "A".repeat(n);
        assert!(checked_positions(&independent, &ascii).is_empty());
        let text = format!("{ascii} ⾒学 ⾒学");
        let hits = checked_positions(&independent, &text);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, 2);
        assert_eq!(hits[0].range(), n + 1..text.len());
    }

    // The second 京大 ends before 東京大学 even though its start is later.
    // Counting in start order would produce the wrong second endpoint.
    let sample = checked_positions(&alternatives, "京大 東京大学");
    assert_eq!(
        sample.iter().find(|hit| hit.id == 5).unwrap().range(),
        0.."京大 東京大".len()
    );

    for n in [0, 115, 119, 120, 121, 126, 127, 128, 129, 4096] {
        let pad = " ".repeat(n);
        let text = format!("{pad}東京大学 見学，⾒学 東京大学{pad}");
        for (m, counted_end) in [
            (&independent, "東京大学 見学，⾒学 東京大学".len()),
            (&alternatives, "東京大学".len()),
        ] {
            let hits = checked_positions(m, &text);
            assert!(hits.iter().map(|h| h.id).eq([1, 2, 3, 4, 5]));
            let terms = [
                "東京大学 ".len().."東京大学 見学".len(),
                "東京大学 ".len().."東京大学 見学，⾒学".len(),
                0.."東京大学 見学".len(),
                0.."東京大学".len(),
                0..counted_end,
            ];
            for (hit, expected) in hits.iter().zip(terms) {
                assert_eq!(hit.range(), n + expected.start..n + expected.end);
            }
        }
    }
}

#[test]
fn raw_witness_waits_for_vetoes_even_after_count_and_boundary_hits() {
    let matcher = Matcher::builder()
        .add_expression(7, P::NONE, r"\bpermit\b{2,}~deny")
        .add_expression(9, P::NONE, "dawn|sun~stop")
        .build()
        .unwrap();
    let [group] = matcher.general().groups.as_slice() else {
        panic!()
    };
    assert!(!group.early_witness);
    for width in [128, 384, 4096, 8192] {
        let start = format!("permit sun {}permit ", " ".repeat(width));
        let docs = ["deny stop", "stop", "deny"].map(|s| format!("{start}{s}"));
        let inputs = docs.each_ref().map(String::as_str);
        assert_eq!(matcher.batch_find_any(&inputs), [None, Some(7), Some(9)]);
        for (&input, expected) in inputs.iter().zip([None, Some(7), Some(9)]) {
            assert_eq!(matcher.find_any(input), expected);
            assert_eq!(matcher.is_match(input), expected.is_some());
        }
    }
}

#[test]
fn folded_unit_thresholds_share_guard_classes_but_keep_raw_spelling() {
    let rules = [
        (P::NONE, r"\bcat\b~deny"),
        (P::NORMALIZE, r"\bcat\b~deny"),
        (P::NONE, r"blue&\bpear\b"),
        (P::NORMALIZE, r"blue&\bpear\b"),
        (P::NONE, "kiwi|cat&road"),
        (P::NORMALIZE, "kiwi|cat&road"),
    ];
    let build = || {
        rules
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (id, &(scope, rule))| {
                b.add_expression(id as u32, scope, rule)
            })
    };
    let joint = build().build().unwrap();
    let group = joint.general().joint_fold().unwrap();
    assert!(group.ascii_folded && group.uncounted && !group.presence_only());
    let counted = build()
        .add_expression(6, P::NORMALIZE, "lime{2,}")
        .build()
        .unwrap();
    assert!(!counted.general().joint_fold().unwrap().uncounted);
    assert!(counted.find("LIME").is_none());
    assert_eq!(counted.find("LIME lime").unwrap().id, 6);

    let separate: Vec<_> = rules
        .iter()
        .enumerate()
        .map(|(id, &(scope, rule))| {
            Matcher::builder()
                .add_expression(id as u32, scope, rule)
                .build()
                .unwrap()
        })
        .collect();
    for width in [0usize, 63, 127, 128, 255, 256, 511, 512, 513, 4095, 4096] {
        for sample in [
            "cat DENY",
            "CAT cat deny",
            "CAT road",
            "kiwi ROAD",
            "BLUE pear",
            "blue PEARs",
            "blue pear",
            "écat road",
            "cat_ cat",
            "cat™",
            "ＣＡＴ",
        ] {
            let text = format!("{}{sample}", " ".repeat(width.saturating_sub(sample.len())));
            let expected: Vec<_> = separate.iter().filter_map(|m| m.find(&text)).collect();
            assert_eq!(
                checked_positions(&joint, &text),
                expected,
                "{sample} {width}"
            );
        }
    }
}

#[test]
fn independent_prefixes_preserve_counts_and_ranges_across_expansions() {
    let mut builder = Matcher::builder()
        .add_expression(1, P::NONE, r"\b株式会社\b")
        .add_expression(2, P::NORMALIZE, "株式会社|㍿{2}")
        .add_expression(3, P::NORMALIZE, "株式&会社");
    for i in 0..128 {
        let ch = char::from_u32(0x4e00 + i).unwrap();
        builder = builder.add_expression(100 + i, P::NONE, format!("{ch}山川"));
    }
    let matcher = builder.build().unwrap();
    assert!(matches!(
        matcher.general().joint_fold().unwrap().index,
        crate::search::Index::Prefix(_)
    ));
    // Both halves of the expansion refer to the same original scalar.
    // The normalized alternatives also share a spelling and count once.
    for n in [0, 123, 125, 126, 127, 128, 4094, 4096] {
        let pad = " ".repeat(n);
        let one = format!("{pad}㍿");
        let two = format!("{one} 株式会社");
        let three = format!("{two} ㍿");
        let docs = [&one[..], &two, &three];
        for (i, text) in docs.iter().enumerate() {
            let hits = checked_positions(&matcher, text);
            let mut expected = vec![(3, n..one.len())];
            if i > 0 {
                expected.push((1, one.len() + 1..two.len()));
            }
            if i == 1 {
                expected.push((2, n..two.len()));
            }
            expected.sort_by_key(|item| item.0);
            assert!(hits.iter().map(|hit| (hit.id, hit.range())).eq(expected));
        }
        let mut rows = matcher.batch_match_ids(&docs);
        for ids in &mut rows {
            ids.sort_unstable();
        }
        assert_eq!(rows, [vec![3], vec![1, 2, 3], vec![1, 3]]);
    }
}

#[test]
fn many_raw_spellings_sharing_one_key_keep_separate_scans() {
    let words = ["abc", "abC", "aBc", "aBC", "Abc", "AbC", "ABc", "ABC"];
    for n in [words.len() - 1, words.len()] {
        let mut builder = Matcher::builder().add_expression(0, P::NORMALIZE, r"\babc\b");
        for (i, word) in words[..n].iter().enumerate() {
            builder = builder.add_expression(i as u32 + 1, P::NONE, format!(r"\b{word}\b"));
        }
        let m = builder.build().unwrap();
        assert_eq!(m.general().combined_index().is_none(), n == words.len());
        for (i, word) in words[..n].iter().enumerate() {
            let hits = checked_positions(&m, word);
            assert!(hits.iter().map(|hit| hit.id).eq([0, i as u32 + 1]));
        }
    }
}

#[test]
fn ascii_rejection_requires_a_mandatory_non_ascii_segment_in_every_rule() {
    let build = |extra| {
        Matcher::builder()
            .add_expression(1, P::NONE, "㍿~veto")
            .add_expression(2, P::NORMALIZE, "青|葉&green")
            .add_expression(3, P::NONE, extra)
            .build()
            .unwrap()
    };
    let required = build("山|川&go");
    assert!(
        required
            .general()
            .combined_index()
            .unwrap()
            .requires_non_ascii
    );
    let choice = build("山|ok&go");
    let veto = build("ok~山");
    for m in [&choice, &veto] {
        assert!(!m.general().combined_index().unwrap().requires_non_ascii);
    }
    for len in [127usize, 128, 129, 4096] {
        for (s, ids) in [
            ("ok go", &[][..]),
            ("㍿", &[1]),
            ("株式会社", &[]),
            ("㍿ veto", &[]),
            ("青 GREEN", &[2]),
            ("川 go", &[3]),
        ] {
            let text = format!("{s}{}", " ".repeat(len - s.len()));
            let hits = checked_positions(&required, &text);
            assert!(hits.iter().map(|hit| hit.id).eq(ids.iter().copied()));
        }
        let ascii = format!("ok go{}", " ".repeat(len - 5));
        for m in [&choice, &veto] {
            let hits = checked_positions(m, &ascii);
            assert!(hits.iter().map(|hit| hit.id).eq([3]));
        }
    }
}

#[test]
fn normalized_input_labels_preserve_source_guards_and_counts_across_edits() {
    let raw = [
        r"\bЖ\b",
        "Ж~Ё",
        "ж|Ж{2,}",
        "㍿|会社",
        "жж{2,}",
        "Ж&Ж~Я",
        "𝛂|α",
        "ABC~XYZ",
        r"\bЖ㍿Ж\b",
    ];
    let folded = [
        r"\bж\b",
        "ж{2}",
        "株式会社{2}",
        "жж{2}",
        "ж~я",
        "ж&社",
        "α{2}",
        "жα",
        r"\bж株",
        "abc{2}",
        r"\bж株式会社ж\b",
        "会|社{2}",
    ];
    let build = |a, b| {
        let mut builder = Matcher::builder();
        if a {
            for (i, expr) in raw.into_iter().enumerate() {
                builder = builder.add_expression(i as u32 * 2, P::NONE, expr);
            }
        }
        if b {
            for (i, expr) in folded.into_iter().enumerate() {
                builder = builder.add_expression(i as u32 * 2 + 1, P::NORMALIZE, expr);
            }
        }
        builder.build().unwrap()
    };
    let both = build(true, true);
    let exact = build(true, false);
    let projected = build(false, true);
    assert!(
        both.general()
            .combined_index()
            .unwrap()
            .normalized
            .is_some()
    );
    // U+2103 and U+013F expand to neighbors with asymmetric word edges.
    // The corporation sign contributes several dictionary characters.
    // An unmapped supplementary scalar just interrupts the current word.
    for pad in [0, 90, 124, 127, 128, 379, 384, 4096] {
        let prefix = " ".repeat(pad);
        let texts: Vec<_> = [
            "℃Ж",
            "Ж℃",
            "ĿЖ",
            "ЖĿ",
            "㍿㍿",
            "Ж 🐱",
            "Ж ж 🐱",
            "Ж ж 🐱 ж",
            "Ж™ЖЖЖ",
            "Ж ㍿ ж Я",
            "Ж ж ㍿ Ё",
            "Ж 𝐀",
            "Ж 𐐀 ж",
            "α Ж𝛂",
            "АЖ㍿ Ж㍿",
            "℃Ж㍿Ж",
            "ĿЖ㍿Ж",
            "㍿",
            "Ж㍿",
            "ABC 𝛂 α ABC XYZ",
            "abc ABC",
            "𝛂 α 𝛂",
            "Ж ㍿ ж ж",
            "Ж 🍒Жж㍿",
            "ЖжЖЖ",
            "猫猫猫",
            "",
            "ж",
        ]
        .map(|tail| format!("{prefix}{tail}"))
        .into();
        let inputs: Vec<_> = texts.iter().map(String::as_str).collect();
        let batch = both.batch_find_all(&inputs);
        for (text, mut row) in inputs.into_iter().zip(batch) {
            let mut expected = exact.find_all(text);
            expected.extend(projected.find_all(text));
            expected.sort_by_key(|h| h.id);
            assert_eq!(checked_positions(&both, text), expected, "{text:?}");
            row.sort_by_key(|h| h.id);
            assert_eq!(row, expected, "{text:?}");
        }
    }
}

#[test]
fn remapped_witness_preserves_counts_and_guards_on_both_sides_of_the_probe_limit() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, "Ж~Ё")
        .add_expression(2, P::NORMALIZE, "ж{2}")
        .add_expression(3, P::NORMALIZE, r"\b社\b&栽")
        .add_expression(4, P::NORMALIZE, "会|社{2}")
        .build()
        .unwrap();
    let group = m.general().combined_index().unwrap();
    assert!(group.normalized.is_some());
    assert!(group.index.max_pattern_len() <= crate::search::MAX_OVERLAP_PATTERN);
    for prefix in [0, 82, 126, 128, 380] {
        for gap in [122, 123, 124, 125, 126, 127, 128, 129, 247, 510] {
            let pre = " ".repeat(prefix);
            let mid = " ".repeat(gap);
            let last = " ".repeat(132);
            for (begin, end, expected) in [
                ("Ж ㍿", "Ё", &[4][..]),
                ("Ж ㍿", "Ё ж", &[2, 4]),
                ("Ж ㍿", "Ё жж ㍿", &[]),
                ("ж ㍿", "社 栽 ж", &[2, 3]),
                ("ж ㍿", "a社 栽 ж", &[2]),
                ("Ж ㍿", "㍿", &[1]),
            ] {
                let s = format!("{pre}{begin}{mid}{end}{last}");
                let hits = checked_positions(&m, &s);
                assert!(
                    hits.iter().map(|h| h.id).eq(expected.iter().copied()),
                    "{s:?} {hits:?}"
                );
            }
        }
    }
}

#[test]
fn alias_witness_counts_the_first_projected_scalar_once() {
    // With no unrelated positive rule, the only possible witness is
    // the exact overlapping count. A late veto must still win.
    let m = Matcher::builder()
        .add_expression(1, P::NONE, "Жжж|Ж~Ё")
        .add_expression(2, P::NORMALIZE, "αα{2}~ω|ψ")
        .build()
        .unwrap();
    assert!(m.general().combined_index().unwrap().normalized.is_some());
    for size in [127usize, 128, 129, 255, 256, 257, 383, 384, 511, 512, 513] {
        for (s, expected) in [
            ("αα𝛂", true),
            ("α𝛂", false),
            ("αα𝛂α", false),
            ("αα𝛂ω", false),
        ] {
            let text = format!("{}{}", " ".repeat(size - s.len()), s);
            assert_eq!(m.is_match(&text), expected, "{size}: {s}");
            assert_eq!(m.find_any(&text), expected.then_some(2));
        }
    }
}

#[test]
fn aligned_scalars_keep_raw_and_normalized_neighbors_independent() {
    // The radical is a non-word scalar, but its same-width replacement
    // 一 is a word scalar. A raw guard and a normalized guard must differ.
    for remap in [false, true] {
        let mut builder = Matcher::builder()
            .add_expression(1, P::NONE, r"\bё\b")
            .add_expression(2, P::NORMALIZE, r"\bё\b")
            .add_expression(3, P::NONE, r"\b𐐨\b")
            .add_expression(4, P::NORMALIZE, r"\b𐐨\b");
        if remap {
            builder = builder.add_expression(5, P::NONE, r"\bЁ\b");
        }
        let matcher = builder.build().unwrap();
        let group = if remap {
            matcher.general().combined_index().unwrap()
        } else {
            matcher.general().joint_fold().unwrap()
        };
        assert!(!group.ascii_folded);
        for pad in 128..192 {
            for (sample, expected) in [
                ("ё⼀", &[1][..]),
                ("⼀ё", &[1]),
                ("ё", &[1, 2]),
                ("Ё", if remap { &[2, 5][..] } else { &[2] }),
                ("𐐀", &[4]),
                ("𐐨", &[3, 4]),
                ("𐐀⼀", &[]),
                ("⼀𐐨", &[3]),
            ] {
                let source = format!("{}{sample} ЯZ", " ".repeat(pad));
                let hits = checked_positions(&matcher, &source);
                let ids: Vec<_> = hits.iter().map(|hit| hit.id).collect();
                assert_eq!(ids, expected, "{source:?}");
                for hit in hits {
                    let word = &source[hit.range()];
                    assert_eq!(word.chars().count(), 1);
                    assert!(sample.contains(word));
                }
            }
        }
    }
}

#[test]
fn stable_scalar_scan_preserves_both_scopes_across_projection() {
    let build = |raw, normalized| {
        let mut builder = Matcher::builder();
        if raw {
            for (id, term) in [r"\bж\b", "ж{2}", "жж{2,}~я", "α|社{2,}"]
                .into_iter()
                .enumerate()
            {
                builder = builder.add_expression(id as u32, P::NONE, term);
            }
            // Distinct BMP symbols select the scalar trie. Singletons
            // exclude the independent start-order prefix plan.
            for n in 0..128 {
                builder = builder.add_expression(
                    100 + n,
                    P::NONE,
                    char::from_u32(0x5000 + n).unwrap().to_string(),
                );
            }
        }
        if normalized {
            for (id, term) in [r"\bж\b", "ж{2}", "жж{2,}~я", "α|社{2,}", "ж社", "社{2,}"]
                .into_iter()
                .enumerate()
            {
                builder = builder.add_expression(10 + id as u32, P::NORMALIZE, term);
            }
        }
        builder.build().unwrap()
    };
    let both = build(true, true);
    let exact = build(true, false);
    let folded = build(false, true);
    let group = both.general().joint_fold().unwrap();
    assert!(group.raw_words.is_empty());
    assert!(matches!(
        group.normalized.as_deref(),
        Some(crate::search::Normalized::Stable(_))
    ));
    for pad in [0, 97, 127, 254, 4031, 4096] {
        for tail in [
            // Raw and transformed neighbors differ even on a direct hit.
            "⼀ж",
            "ж⼀",
            "Ŀж",
            "жĿ",
            "жßж",
            "ж🙂ж",
            // Aliases, expansions and mapped supplementary scalars.
            "Ж",
            "жЖ",
            "жжЖ",
            "жжЖЯ",
            "ж㍿",
            "社㍿",
            "α𝛂",
            "α㍿",
            // Neither a repeated prefix nor its suffix can count twice.
            "ж ㍿",
            "жж ㍿",
            "жжж㍿",
            "жжж㍿я",
            "жжж㍿Я",
            "жжж㍿社",
        ] {
            let text = format!("{}{tail}", " ".repeat(pad));
            let mut expected = exact.find_all(&text);
            expected.extend(folded.find_all(&text));
            expected.sort_by_key(|hit| hit.id);
            assert_eq!(checked_positions(&both, &text), expected, "{pad} {tail:?}");
        }
    }
    // Complete scans retain proved spellings across a projection. A
    // failed guard, pending count or later veto still needs evidence.
    let block = crate::search::MIN_BLOCK_BYTES;
    for width in [block - 1, block, block + 1, 2 * block] {
        let texts: Vec<_> = [
            "ж⼀ ж ж", // the normalized guard fails before succeeding
            "жжж Я",   // pending veto wins in one scope
            "жжжжж Ж", // overlapping counts and a retired doublet
            "ж ж Ж",   // upper bound crossed only after projection
            "社 ж㍿",  // shared count, projected suffix
            "社 ж㊓",  // ж社 starts before the projected scalar
            "α ж α𝛂",  // supplementary mapped alternative
            "жжж",     // no projection
            "",        // reset scratch after a dense row
            "ж ж",     // previously retired patterns are live again
        ]
        .map(|sample| format!("{sample}{}", " ".repeat(width - sample.len())))
        .into();
        let inputs: Vec<_> = texts.iter().map(String::as_str).collect();
        let batch = both.batch_find_all(&inputs);
        for (text, mut row) in inputs.into_iter().zip(batch) {
            let mut expected = exact.find_all(text);
            expected.extend(folded.find_all(text));
            expected.sort_by_key(|hit| hit.id);
            row.sort_by_key(|hit| hit.id);
            assert_eq!(row, expected, "{width}");
            assert_eq!(checked_positions(&both, text), expected, "{width}");
        }
    }
}

#[test]
fn stable_scalar_start_miss_still_checks_normalized_initials() {
    let mut builder = Matcher::builder()
        .add_expression(1, P::NONE, "α|β{2,}~γ")
        .add_expression(2, P::NORMALIZE, "α|β{2,}~γ");
    // The only source leads in the index are CE and E5. The mathematical
    // Greek letters start with F0 and can create a proof or veto.
    for n in 0..128 {
        builder = builder.add_expression(
            100 + n,
            P::NONE,
            char::from_u32(0x5000 + n).unwrap().to_string(),
        );
    }
    let matcher = builder.build().unwrap();
    let group = matcher.general().joint_fold().unwrap();
    assert!(matches!(
        group.normalized.as_deref(),
        Some(crate::search::Normalized::Stable(_))
    ));
    let check = group.normalization_check.unwrap();
    for (text, changes, want) in [
        ("𝛂𝛂", true, &[(2u32, 0usize, 8usize)][..]),
        ("🙂", false, &[]),
        ("𝛂", true, &[]),
        ("𝛂𝛃𝛄", true, &[]),
        ("ß", false, &[]),
        ("𝛂𝛃", true, &[(2, 0, 8)]),
    ] {
        assert_eq!(crate::views::may_change(text, check), changes);
        for pad in [0, crate::search::MIN_BLOCK_BYTES] {
            let source = format!("{}{text}", " ".repeat(pad));
            assert_eq!(group.index.scalar_start(&source), None);
            let hits = checked_positions(&matcher, &source);
            assert!(
                hits.iter()
                    .map(|h| (h.id, h.start, h.end))
                    .eq(want.iter().map(|&(id, a, b)| (id, a + pad, b + pad))),
                "{text} {hits:?}"
            );
        }
    }
    // A later original lead must not truncate an earlier mapped initial.
    assert_eq!(group.index.scalar_start("𝛂α"), Some(4));
    let hits = checked_positions(&matcher, "𝛂α");
    assert!(hits.iter().map(|h| (h.id, h.start, h.end)).eq([(2, 0, 6)]));
}

#[test]
fn folded_alternative_ties_are_resolved_on_the_source() {
    // The longer spelling starts first in the folded input. On the
    // source both start at the ligature, and its shorter end wins.
    for rule in ["ffix|i", "i|ffix", "ffix|f", "f|ffix", "ffix|fi", "fi|ffix"] {
        for raw in [false, true] {
            let mut builder = Matcher::builder().add_expression(1, P::NORMALIZE, rule);
            // Ensure the folded DFA is eligible even for alternatives
            // whose first bytes coincide. Exercise both single and joint plans.
            builder = builder.add_expression(3, P::NORMALIZE, "able&baker~charlie");
            if raw {
                builder = builder.add_expression(2, P::NONE, "missing&other");
            }
            let matcher = builder.build().unwrap();
            let group = if raw {
                matcher.general().joint_fold().unwrap()
            } else {
                &matcher.general().groups[0]
            };
            assert!(group.ascii_folded && group.index.dfa().is_some());
            for pad in [0, 63, 128, 380, 384, 4096] {
                let gap = " ".repeat(pad);
                let text = format!("{gap}ﬃx{gap}");
                assert_eq!(
                    checked_positions(&matcher, &text),
                    [crate::Match {
                        id: 1,
                        start: pad,
                        end: pad + "ﬃ".len()
                    }]
                );
            }
        }
    }
}

#[test]
fn stable_prefix_keeps_transformed_guards_and_raw_neighbors_separate() {
    let build = |guard| {
        let mut builder = Matcher::builder()
            .add_expression(1, P::NONE, r"\b東京\b")
            .add_expression(
                2,
                P::NORMALIZE,
                if guard { r"\b東京\b" } else { "東京{1,}" },
            )
            .add_expression(3, P::NORMALIZE, "丽山{2,}~株式");
        for n in 0..128 {
            let ch = char::from_u32(0x5000 + n).unwrap();
            builder = builder.add_expression(100 + n, P::NONE, format!("{ch}山川"));
        }
        builder.build().unwrap()
    };
    for guard in [false, true] {
        let matcher = build(guard);
        let group = matcher.general().joint_fold().unwrap();
        let crate::search::Index::Prefix(prefix) = &group.index else {
            panic!("expected a prefix dictionary")
        };
        if guard {
            assert!(prefix.impact.is_none());
        } else {
            #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
            if std::is_x86_feature_detected!("avx2") {
                assert!(prefix.impact.is_some());
            }
        }
        // The first witness window ends after 東. The unrelated earlier
        // expansion is a barrier, but the next window has to project a
        // relevant replacement. Keep the crossing hit in source bytes.
        if !guard {
            let doc = format!("{}㌢東京 丽山{}", " ".repeat(122), " ".repeat(160));
            let hits = checked_positions(&matcher, &doc);
            assert!(
                hits.iter()
                    .map(|h| (h.id, h.range()))
                    .eq([(1, 125..131), (2, 125..131)])
            );
        }
        for width in [127, 128, 129, 191, 4095, 4096] {
            for tail in ["⼀東京", "東京⼀"] {
                let doc = format!("{}{tail}", " ".repeat(width));
                let hits = checked_positions(&matcher, &doc);
                assert!(
                    hits.iter()
                        .map(|h| h.id)
                        .eq(if guard { vec![1] } else { vec![1, 2] })
                );
            }
            let doc = format!("{}丽山 丽山", " ".repeat(width));
            let hits = checked_positions(&matcher, &doc);
            assert_eq!(hits.len(), 1);
            assert_eq!((hits[0].id, hits[0].range()), (3, width..doc.len()));
            assert!(checked_positions(&matcher, &format!("{doc}㍿")).is_empty());
        }
    }
}

#[test]
fn complete_literal_scans_keep_aliases_live_until_the_raw_spelling_matches() {
    let m = Matcher::builder()
        .add_expression(1, P::NORMALIZE, "fi")
        .add_literal(3, P::NONE, "fi")
        .add_expression(5, P::NONE, "FFI")
        .add_literal(7, P::NONE, "ﬃ")
        .add_expression(9, P::NORMALIZE, "ﬃ")
        .add_expression(11, P::NONE, "ffi{1,}")
        .add_literal(13, P::NORMALIZE, "bar")
        .add_literal(15, P::NORMALIZE, "cat")
        .add_literal(u32::MAX, P::NONE, "dog")
        .build()
        .unwrap();
    assert!(m.general().folded_literals("fi").unwrap().ascii_folded);
    check_proofs(&m, "ﬃ", &[(1, "ﬃ"), (7, "ﬃ"), (9, "ﬃ")]);
    for n in [1, 43, 128, 4096] {
        let text = format!("{} FFI ffi", "ﬃ".repeat(n));
        check_proofs(
            &m,
            &text,
            &[
                (1, "ﬃ"),
                (3, "fi"),
                (5, "FFI"),
                (7, "ﬃ"),
                (9, "ﬃ"),
                (11, "ffi"),
            ],
        );
    }
    let text = "FFI ".repeat(9000);
    assert!(m.general().folded_literals(&text).is_none());
    check_proofs(&m, &text, &[(1, "FI"), (5, "FFI"), (9, "FFI")]);
}

#[test]
fn joint_literals_compare_exact_bytes_in_each_scope() {
    let mut m = Matcher::builder()
        .add_expression(1, P::NONE, "Α")
        .add_expression(2, P::NORMALIZE, "Α")
        .add_literal(3, P::NONE, "α")
        .add_literal(4, P::NORMALIZE, "θα")
        .add_literal(5, P::NONE, "θα")
        .add_literal(u32::MAX, P::NONE, "Ａ")
        .build()
        .unwrap();
    assert!(!m.general().folded_literals("θα").unwrap().ascii_folded);
    let text = format!("{}θα Α Ａ", "ΘΑ".repeat(1600));
    let docs = ["α", "Α", "ΘΑ", "Ａ", &text, "θα", "Θα", "θα α ΘΑ"];
    let expected = docs.map(|doc| checked_positions(&m, doc));
    let mut batch = m.batch_find_all(&docs);
    for hits in &mut batch {
        hits.sort_by_key(|hit| hit.id);
    }
    assert_eq!(batch, expected);
    m.general_mut().input = InputPlan::Separate;
    assert_eq!(expected, docs.map(|doc| checked_positions(&m, doc)));
}

#[test]
fn joint_literals_need_exactly_one_unguarded_spelling_per_rule() {
    for word in ["abc|def", r"\babc", "abc{2,}", "abc~def"] {
        let m = Matcher::builder()
            .add_expression(1, P::NONE, word)
            .add_expression(2, P::NONE, "abc")
            .add_expression(3, P::NORMALIZE, "x")
            .build()
            .unwrap();
        assert!(m.general().folded_literals("abc").is_none());
    }
}

#[test]
fn one_posting_per_rule_settles_aliases_across_expansions_and_tiles() {
    let m = Matcher::builder()
        .add_literal(1, P::NORMALIZE, "ß")
        .add_expression(3, P::NORMALIZE, "SS")
        .add_literal(5, P::NORMALIZE, "fi")
        .add_literal(7, P::NORMALIZE, "ffi")
        .add_literal(9, P::NORMALIZE, "Α")
        .add_expression(u32::MAX, P::NORMALIZE, "sffiα")
        .build()
        .unwrap();
    let [group] = m.general().groups.as_slice() else {
        panic!("expected one normalized view")
    };
    assert!(group.stream_index().is_none() && group.shift_plan().is_none());
    assert!(group.single_posting_literals());
    let expected = [
        (1, "ß"),
        (3, "ß"),
        (5, "ﬃ"),
        (7, "ﬃ"),
        (9, "Α"),
        (u32::MAX, "ßﬃΑ"),
    ];
    // The final spelling begins inside the first expansion and spans the tile cut.
    for n in [0, crate::views::CACHE_BYTES - "ß".len()] {
        let text = format!("{}ßﬃΑ ssffiα", ".".repeat(n));
        check_proofs(&m, &text, &expected);
    }
}

#[test]
fn one_posting_retains_each_shift_alias_once() {
    let m = Matcher::builder()
        .add_literal(2, P::NORMALIZE, "ß")
        .add_literal(3, P::NORMALIZE, "SS")
        .add_expression(4, P::NORMALIZE, "fi")
        .add_expression(5, P::NORMALIZE, "sffi")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    assert!(group.shift_plan().is_some() && group.single_posting_literals());
    check_proofs(
        &m,
        "ßﬃ ssffi ßﬃ",
        &[(2, "ß"), (3, "ß"), (4, "ﬃ"), (5, "ßﬃ")],
    );
}

#[test]
fn alternatives_and_companions_can_still_improve_a_literal_span() {
    let m = Matcher::builder()
        .add_expression(2, P::NORMALIZE, "xy|abc")
        .add_literal(3, P::NORMALIZE, "abc")
        .build()
        .unwrap();
    assert!(!m.general().groups[0].single_posting_literals());
    check_proofs(&m, "XY ABC", &[(2, "XY"), (3, "ABC")]);

    let both = P::NORMALIZE | P::DELETE;
    let m = Matcher::builder()
        .add_literal(4, both, "ab")
        .add_expression(5, both, "tm")
        .build()
        .unwrap();
    let text = "Ａ™b ab";
    let groups = m.general().input_groups(text, None, false);
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().all(|group| group.single_posting_literals()));
    // Ordinary finds ab later. Compact finds it earlier but never sees tm.
    check_proofs(&m, text, &[(4, "Ａ™b"), (5, "™")]);
}

#[test]
fn ascii_rejection_requires_every_compiled_alternative_to_need_unicode() {
    let build = |last: &str| {
        Matcher::builder()
            .add_literal(1, P::NORMALIZE, "a猫")
            .add_literal(2, P::NORMALIZE, "b犬")
            .add_literal(3, P::NORMALIZE, "c雪")
            .add_expression(4, P::NORMALIZE, last)
            .build()
            .unwrap()
    };
    let m = build("d山|x树");
    assert!(matches!(m.general().input, InputPlan::NeedsNonAscii));
    let ascii = "ABC".repeat(2048);
    assert!(checked_positions(&m, &ascii).is_empty());
    let hits = checked_positions(&m, &format!("{ascii}A猫"));
    assert_eq!((hits[0].id, hits[0].start), (1, ascii.len()));
    for spelling in ["猫|ok", "ＯＫ"] {
        let m = build(spelling);
        assert!(!matches!(m.general().input, InputPlan::NeedsNonAscii));
        assert_eq!(checked_positions(&m, "OK")[0].id, 4);
    }
}

#[test]
fn normalized_literal_positions_match_projection_across_edits_and_suffixes() {
    let mut m = Matcher::builder()
        .add_literal(1, P::NORMALIZE, "犬")
        .add_literal(2, P::NORMALIZE, "猫犬山")
        .add_literal(3, P::NORMALIZE, "σ猫")
        .add_literal(4, P::NORMALIZE, "σ猫犬")
        .add_literal(5, P::NORMALIZE, "会社")
        .add_literal(6, P::NORMALIZE, "犬株")
        .add_expression(7, P::NORMALIZE, "社猫|σ猫")
        .add_literal(8, P::NORMALIZE, "a猫")
        .add_literal(9, P::NORMALIZE, "猫犬株")
        .build()
        .unwrap();
    let docs = [
        "犬",
        "猫犬山",
        "猫犬",
        "Σ猫犬山",
        "㍿猫",
        "猫犬㍿猫犬",
        "犬犬㍿",
        "𝔄猫",
        "🦀",
        "猫𠀀犬",
        "猫犬Ａ猫",
        "猫犬㍿Σ猫",
        "Σ猫犬山a猫犬㍿Σ猫",
        "猫犬x㍿",
    ];
    let actual = docs.map(|s| checked_positions(&m, s));
    let group = &mut m.general_mut().groups[0];
    assert!(
        Arc::get_mut(&mut group.dictionary)
            .unwrap()
            .normalized
            .take()
            .is_some()
    );
    assert_eq!(actual, docs.map(|s| checked_positions(&m, s)));
}

#[test]
fn normalized_projection_retries_preserve_seen_patterns_and_companion_ranges() {
    let m = Matcher::builder()
        .add_literal(1, P::NORMALIZE, "犬")
        .add_literal(2, P::NORMALIZE, "犬株")
        .build()
        .unwrap();
    let spans = |m: &Matcher, text| {
        checked_positions(m, text)
            .into_iter()
            .map(|h| (h.id, h.start, h.end))
            .collect::<Vec<_>>()
    };
    assert_eq!(spans(&m, "犬犬㍿"), [(1, 0, 3), (2, 3, 9)]);
    let t = P::NORMALIZE | P::DELETE;
    let m = Matcher::builder()
        .add_literal(1, t, "猫犬")
        .add_literal(2, t, "tm")
        .build()
        .unwrap();
    assert_eq!(spans(&m, "猫™犬猫犬"), [(1, 0, 9), (2, 3, 6)]);
}

#[test]
fn compact_literals_keep_the_first_valid_hit_per_subscriber() {
    let n = P::NORMALIZE;
    let d = n | P::DELETE;
    let mut m = Matcher::builder()
        .add_literal(1, n, "银行")
        .add_literal(2, d, "银行")
        .add_literal(3, n, "card")
        .add_literal(4, d, "ＣＡＲＤ")
        .add_literal(5, n, "tm")
        .add_literal(6, d, "卡片")
        .add_literal(7, d, "Ｃard")
        .build()
        .unwrap();
    let long = "银-行 C-ARD ".repeat(86) + "银行 card";
    let docs = [
        "银-行银行",
        "C-ARDcard",
        "银行ＣＡＲＤ",
        "CARD",
        "no match",
        "卡™片tm",
        "银-行银行 C-ARD card tm 卡-片",
        &long,
        "银-行卡片ⓒard™",
        "c--a-rd c-a-r-d CARD™",
        "银行银行银行",
        "----",
    ];
    assert!(m.general().compact_literals(docs[0]).is_some());
    let actual = docs.map(|s| checked_positions(&m, s));
    let spans = |i: usize| {
        actual[i]
            .iter()
            .map(|h| (h.id, h.start, h.end))
            .collect::<Vec<_>>()
    };
    assert_eq!(spans(0), [(1, 7, 13), (2, 0, 7)]);
    assert_eq!(spans(1), [(3, 5, 9), (4, 0, 5), (7, 0, 5)]);
    assert_eq!(spans(5), [(5, 3, 6), (6, 0, 9)]);
    m.general_mut().input = InputPlan::Separate;
    assert_eq!(actual, docs.map(|s| checked_positions(&m, s)));

    for rule in ["c-ard", "card|ar"] {
        let m = Matcher::builder()
            .add_expression(1, n, rule)
            .add_literal(2, d, "card")
            .build()
            .unwrap();
        assert!(m.general().compact_literals("C-ARD").is_none());
    }
}

#[test]
fn complete_scans_keep_aliases_across_the_byte_lane_threshold() {
    // Exercise both a broad alphabet and an index with a lead filter.
    for keys in [
        ["σφ", "аб", "גד", "اب", "թա", "čž", "שב", "کف"],
        ["σφ", "αβ", "γη", "κλ", "μν", "οδ", "πρ", "τυ"],
    ] {
        let m = keys
            .into_iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (i, key)| {
                b.add_literal(i as u32, P::NORMALIZE, key)
            })
            .build()
            .unwrap();
        let group = &m.general().groups[0];
        assert!(group.prefer_byte_scan);
        for len in [
            crate::search::MIN_EVIDENCE_BYTES - 1,
            crate::search::MIN_EVIDENCE_BYTES,
            crate::search::MIN_EVIDENCE_BYTES + 1,
            1024,
        ] {
            for pair in ["σφ", "ΣΦ"] {
                let prefix = keys[2].to_owned() + &".".repeat(len - 8);
                let text = prefix + pair;
                let hits = checked_positions(&m, &text);
                assert_eq!(
                    hits.iter()
                        .map(|h| (h.id, h.start, h.end))
                        .collect::<Vec<_>>(),
                    [(0, len - 4, len), (2, 0, 4)]
                );
            }
        }
    }
}

#[test]
fn normalized_masks_keep_late_vetoes_and_replay_expansions() {
    for direct in [false, true] {
        let mut b = Matcher::builder()
            .add_expression(1, P::NORMALIZE, "σ猫&犬~会社")
            .add_expression(2, P::NORMALIZE, "犬株&社猫~雨")
            .add_expression(3, P::NORMALIZE, "猫~犬");
        if direct {
            for (i, k) in ["雪", "雲", "風", "星", "岸"].into_iter().enumerate() {
                b = b.add_literal(10 + i as u32, P::NORMALIZE, k);
            }
        }
        let mut m = b.build().unwrap();
        let late = "猫".repeat(115) + "Σ猫犬㍿";
        let crossing = "犬".repeat(45) + "犬㍿猫";
        let docs = [
            "Σ猫犬",
            "Σ猫犬㍿",
            "犬㍿猫",
            "犬㍿猫雨",
            "雪Σ猫犬㍿",
            "犬株社猫",
            &late,
            &crossing,
            "犬Σ猫犬Σ猫",
            "猫㍿犬株社猫",
            "猫犬",
            "猫",
            "a",
            "",
        ];
        let snapshot = |m: &Matcher| docs.map(|s| checked_positions(m, s));
        let actual = snapshot(&m);
        assert_eq!(actual[0].len(), 1);
        assert_eq!(actual[0][0].id, 1);
        assert!(actual[1].is_empty());
        assert_eq!(actual[2].len(), 1);
        assert_eq!(actual[2][0].id, 2);
        let group = &mut m.general_mut().groups[0];
        assert!(group.local_masks().is_some());
        assert!(
            Arc::get_mut(&mut group.dictionary)
                .unwrap()
                .normalized
                .take()
                .is_some()
        );
        assert_eq!(actual, snapshot(&m));
    }
}

#[test]
fn folded_masks_require_complete_evidence_for_absence_and_vetoes() {
    let mut builder = Matcher::builder()
        .add_expression(1, P::NORMALIZE, "cash&fee")
        .add_expression(2, P::NORMALIZE, "card~stop");
    for (i, term) in [
        "bank", "pay", "wire", "loan", "lost", "rate", "charge", "refund", "hold", "send",
        "credit", "fraud", "money", "debit", "atm", "limit", "verify", "time", "order", "transfer",
        "rent", "online", "delay", "bill",
    ]
    .iter()
    .enumerate()
    {
        builder = builder.add_literal(10 + i as u32, P::NORMALIZE, *term);
    }
    let m = builder.build().unwrap();
    let group = m.general().direct_majority().unwrap();
    assert!(group.ascii_folded && group.local_masks().is_some());
    let crossing = format!("{}BAＮK", ".".repeat(126));
    let late = format!("CARD{}ＳTOP", ".".repeat(160));
    for (text, expected) in [
        ("CASH FEE", Some(1)),
        ("ＣASH fee", Some(1)),
        ("card", Some(2)),
        ("CARD ＳTOP", None),
        ("CARD stop", None),
        ("ＢＡＮＫ", Some(10)),
        ("bAnK ＳＴＯＰ", Some(10)),
        (&crossing, Some(10)),
        (&late, None),
        ("CASH", None),
    ] {
        assert_eq!(m.find_any(text), expected, "{text}");
        assert_eq!(m.is_match(text), expected.is_some(), "{text}");
        assert_eq!(
            m.match_ids(text),
            expected.into_iter().collect::<Vec<_>>(),
            "{text}"
        );
    }
}

#[test]
fn normalized_anchor_masks_use_the_local_position_plan() {
    let m = ["猫~雨", "犬~雨", "牛~雨", "羊~雨"]
        .into_iter()
        .enumerate()
        .fold(Matcher::builder(), |b, (i, word)| {
            b.add_expression(i as u32, P::NORMALIZE, word)
        })
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    assert!(group.local_anchors().is_some());
    assert!(group.local_masks().is_some());
    assert!(group.targets.is_empty());
    assert_eq!(checked_positions(&m, "猫").len(), 1);
    assert!(checked_positions(&m, "猫雨").is_empty());
}

#[test]
fn scalar_first_proofs_keep_earlier_competitors_and_projected_ties() {
    let mut m = Matcher::builder()
        .add_expression(1, P::NORMALIZE, "猫&犬~雨")
        .add_expression(2, P::NORMALIZE, "北~风")
        .add_literal(3, P::NORMALIZE, "南北会")
        .add_literal(4, P::NORMALIZE, "北")
        .add_literal(5, P::NORMALIZE, "会社")
        .add_literal(6, P::NORMALIZE, "σ猫")
        .add_literal(7, P::NORMALIZE, "犬")
        .add_literal(8, P::NORMALIZE, "南北株式会社")
        .build()
        .unwrap();
    let docs = [
        ("南北会", Some(3)),
        ("北风", Some(4)),
        ("南北㍿", Some(8)),
        ("㍿北", Some(5)),
        ("猫犬", Some(1)),
        ("猫犬雨", Some(7)),
        ("Σ猫㍿", Some(6)),
        ("犬㍿雨", Some(7)),
        ("西", None),
        ("北", Some(2)),
    ];
    let group = m.general().direct_majority().unwrap();
    assert!(group.local_masks().is_some() && group.normalized.is_some());
    let snapshot = |m: &Matcher| {
        docs.map(|(s, id)| {
            assert_eq!(m.find(s).map(|hit| hit.id), id, "{s}");
            checked_positions(m, s)
        })
    };
    let hits = snapshot(&m);
    let group = &mut m.general_mut().groups[0];
    Arc::get_mut(&mut group.dictionary).unwrap().normalized = None;
    assert_eq!(snapshot(&m), hits);
}

#[test]
fn folded_postings_keep_raw_aliases_across_projection_replay() {
    let mut m = Matcher::builder()
        .add_literal(1, P::NONE, "Σ猫")
        .add_literal(2, P::NORMALIZE, "Σ猫")
        .add_literal(3, P::NONE, "σ猫")
        .add_literal(4, P::NORMALIZE, "会社")
        .add_literal(5, P::NONE, "会社")
        .add_literal(6, P::NORMALIZE, "犬株")
        .add_literal(7, P::NONE, "犬株")
        .add_literal(8, P::NORMALIZE, "社猫")
        .build()
        .unwrap();
    assert!(
        m.general()
            .folded_literals("Σ猫")
            .unwrap()
            .normalized
            .is_some()
    );
    let late = "Σ猫".repeat(40) + "犬㍿猫 σ猫 会社";
    let docs = [
        "Σ猫",
        "σ猫Σ猫",
        "犬㍿猫",
        "σ猫犬㍿猫Σ猫",
        "Σ猫犬㍿猫 σ猫 犬株 会社",
        &late,
    ];
    let expected = docs.map(|s| checked_positions(&m, s));
    assert_eq!(expected[0].iter().map(|m| m.id).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(
        expected[2].iter().map(|m| m.id).collect::<Vec<_>>(),
        [4, 6, 8]
    );
    m.general_mut().input = InputPlan::Separate;
    assert_eq!(expected, docs.map(|s| checked_positions(&m, s)));
}

#[test]
fn independent_literals_emit_each_alias_once_alongside_expressions() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, "rain&wind~sun")
        .add_literal(2, P::NORMALIZE, "Rain")
        .add_literal(3, P::NORMALIZE, "rain")
        .add_literal(4, P::NORMALIZE, "会社")
        .build()
        .unwrap();
    assert!(
        m.general()
            .groups
            .iter()
            .any(|group| group.local_literal_ids())
    );
    for (text, ids) in [
        ("Rain RAIN rain ㍿会社", &[2, 3, 4][..]),
        ("rain wind rain", &[1, 2, 3]),
        ("rain wind sun ㍿", &[2, 3, 4]),
        ("wind", &[]),
    ] {
        let hits = checked_positions(&m, text);
        assert!(hits.iter().map(|h| h.id).eq(ids.iter().copied()));
    }
}

#[test]
fn normalized_literal_witness_and_leftmost_cross_block_cuts() {
    let m = Matcher::builder()
        .add_literal(1, P::NORMALIZE, "見学")
        .add_literal(2, P::NORMALIZE, "会社")
        .add_literal(3, P::NORMALIZE, "大見学者")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    for n in [0, 63, 4094, 16384] {
        let pad = format!("。{}", " ".repeat(n));
        let tail = "。".repeat(1500);
        let text = format!("{pad}大見学者{tail}");
        assert!(group.normalized_index(&text).is_none());
        assert!(group.normalized_prefix_index(&text).is_some());
        assert!(m.is_match(&text));
        let hit = m.find(&text).unwrap();
        assert_eq!((hit.id, &text[hit.start..hit.end]), (3, "大見学者"));
        check_proofs(&m, &format!("{pad}㍿{tail}"), &[(2, "㍿")]);
        check_proofs(&m, &format!("{pad}⾒学{tail}"), &[(1, "⾒学")]);
        check_proofs(&m, &format!("{pad}{tail}"), &[]);
    }
}

#[test]
fn normalized_long_literals_keep_earlier_prefixes_and_crossing_edits() {
    let matcher = Matcher::builder()
        .add_literal(0, P::NORMALIZE, "猫株式会社")
        .add_literal(1, P::NORMALIZE, "会社")
        .add_literal(2, P::NORMALIZE, "猫見学")
        .add_literal(3, P::NORMALIZE, "丽")
        .add_literal(4, P::NORMALIZE, "犬")
        .build()
        .unwrap();
    let dense = "猫空".repeat(800);
    let sparse = "空甲".repeat(800);
    let group = &matcher.general().groups[0];
    if group.starts.is_some() {
        let (_, offset) = group.normalized_literal_start(&sparse).unwrap();
        assert_eq!(offset, sparse.len());
        let (_, offset) = group.normalized_literal_start(&dense).unwrap();
        assert!(offset > 0 && offset < dense.len());
    }
    // A late expansion should only replay the unresolved suffix. An
    // early candidate followed by a very long tail still needs tiles.
    let pad = "空".repeat(crate::views::CACHE_BYTES);
    let late = format!("{pad}犬猫㍿犬");
    if group.starts.is_some() {
        assert_eq!(group.normalized_literal_scan(&late).unwrap().1, pad.len());
        assert!(
            group
                .normalized_literal_scan(&format!("空犬{pad}"))
                .is_none()
        );
    }
    check_proofs(&matcher, &late, &[(0, "猫㍿"), (1, "㍿"), (4, "犬")]);
    for n in 0..64 {
        let prefix = if n % 2 == 0 { &sparse } else { &dense };
        let pad = format!("{prefix}{}", " ".repeat(n));
        for (suffix, expected) in [
            ("猫㍿", &[(0, "猫㍿"), (1, "㍿")][..]),
            ("猫⾒学", &[(2, "猫⾒学")][..]),
            ("丽", &[(3, "丽")][..]),
            ("犬", &[(4, "犬")][..]),
            ("会", &[][..]),
        ] {
            check_proofs(&matcher, &format!("{pad}{suffix}"), expected);
        }
    }
}

#[test]
fn short_alternative_after_long_overlap_improves_finish() {
    let text = "甲乙丙丁戊己庚辛壬癸子丑寅卯辰";
    // All three conditions first appear by 丁戊 in start order. The
    // longer 己庚…辰 must not hide the earlier completion via 庚辛.
    for extra in [
        "",
        "|山川|河流|风雨",
        "|山川|河流|风雨|云雾|春天|夏日|秋季|冬雪|北京|上海|深圳",
    ] {
        let matcher = Matcher::builder()
            .add_expression(
                0,
                P::NONE,
                format!("甲乙|己庚辛壬癸子丑寅卯辰{extra}&丙丁戊己庚辛壬癸子丑|庚辛&丁戊"),
            )
            .build()
            .unwrap();
        check_proofs(&matcher, text, &[(0, "甲乙丙丁戊己庚辛")]);
    }
}

#[test]
fn direct_position_masks_keep_shared_conditions_and_late_vetoes() {
    let m = Matcher::builder()
        .add_expression(90, P::NORMALIZE, "猫&犬~会社")
        .add_expression(2, P::NORMALIZE, "猫&山")
        .add_expression(99, P::NORMALIZE, "猫&山")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    let masks = group.local_masks().unwrap();
    assert!(masks.direct_positions);
    let mut spans = [(0, 0); 64];
    assert!(masks.positions(group, "猫犬山", &mut spans).is_some());
    assert!(masks.positions(group, "猫犬山㍿", &mut spans).is_none());
    check_proofs(&m, "猫犬山", &[(2, "猫犬山"), (90, "猫犬"), (99, "猫犬山")]);
    check_proofs(&m, "猫犬山㍿", &[(2, "猫犬山"), (99, "猫犬山")]);
    check_proofs(
        &m,
        &format!("猫犬山{}㍿", "水".repeat(1200)),
        &[(2, "猫犬山"), (99, "猫犬山")],
    );
}

#[test]
fn direct_position_masks_preserve_first_spans_at_capacity() {
    for size in [64, 65] {
        let mut b = Matcher::builder();
        for i in 1..size {
            b = b.add_expression(i, P::NONE, format!("common&x{i:02}"));
        }
        let m = b.build().unwrap();
        let g = &m.general().groups[0];
        assert_eq!(g.local_masks().unwrap().direct_positions, size == 64);
        check_proofs(&m, "x63 common x63", &[(63, "x63 common")]);
    }
    let m = Matcher::builder()
        .add_expression(3, P::NONE, "a&b")
        .add_expression(7, P::NONE, "a&c")
        .build()
        .unwrap();
    check_proofs(&m, &"abc".repeat(1300), &[(3, "ab"), (7, "abc")]);
}

#[test]
fn ascii_subset_keeps_original_subscribers_and_unicode_expansions() {
    let mut m = Matcher::builder()
        .add_literal(8, P::NORMALIZE, "猫")
        .add_literal(3, P::NORMALIZE, "ｃａｒｄ")
        .add_literal(31, P::NORMALIZE, "card")
        .add_literal(2, P::NORMALIZE, "bank")
        .add_literal(27, P::NORMALIZE, "fee")
        .add_literal(12, P::NORMALIZE, "money")
        .add_literal(10, P::NORMALIZE, "会社")
        .add_literal(7, P::NORMALIZE, "猫犬")
        .build()
        .unwrap();
    let texts = [
        "CARD",
        "bank fee MONEY",
        "x",
        "猫犬",
        "ＡＣＡＲＤ",
        "猫BANK㍿",
        "CARD 猫犬",
        "",
    ];
    let snapshot = |m: &Matcher| texts.map(|s| checked_positions(m, s));
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(m.general().ascii_literals().is_some());
        assert_eq!(
            m.general().input_groups("card", None, true)[0].rules.len(),
            5
        );
        assert_eq!(
            m.general().input_groups("card猫", None, true)[0]
                .rules
                .len(),
            8
        );
    }
    check_proofs(&m, "CARD", &[(3, "CARD"), (31, "CARD")]);
    let actual = snapshot(&m);
    m.general_mut().input = InputPlan::Separate;
    assert_eq!(actual, snapshot(&m));
}

#[test]
fn ascii_subset_counts_spellings_and_preserves_long_witnesses() {
    let m = Matcher::builder()
        .add_expression(7, P::NORMALIZE, "bank|cash|debit|fraud")
        .add_literal(2, P::NORMALIZE, "猫")
        .build()
        .unwrap();
    let long = format!("BANK{}", ".".repeat(crate::search::MIN_BLOCK_BYTES));
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(m.general().ascii_literals().is_some());
        assert_eq!(
            m.general().input_groups(&long, None, true)[0].rules.len(),
            2
        );
    }
    check_proofs(&m, &long, &[(7, "BANK")]);
    check_proofs(&m, "CASH bank", &[(7, "CASH")]);
    check_proofs(&m, "猫 FRAUD", &[(2, "猫"), (7, "FRAUD")]);
}

#[test]
fn nested_normalized_literal_before_deleted_gap_keeps_its_scope() {
    let mut b = Matcher::builder().add_literal(0, P::DELETE | P::NORMALIZE, "甲乙丙丁戊");
    for (i, word) in ["乙丙", "天气", "音乐", "明天", "查询", "附近", "导航"]
        .into_iter()
        .enumerate()
    {
        b = b.add_literal(i as u32 + 1, P::NORMALIZE, word);
    }
    let m = b.build().unwrap();
    check_proofs(&m, "甲乙丙丁-戊", &[(0, "甲乙丙丁-戊"), (1, "乙丙")]);
    check_proofs(&m, "甲乙-丙丁戊", &[(0, "甲乙-丙丁戊")]);
}

#[test]
fn stable_literal_probes_retry_expansions_and_preserve_aliases() {
    let mut b = Matcher::builder();
    // Include more initial and preimage leads than the eight independent filter bits.
    let words = "播放 音乐 明天 天气 查询 附近 导航 闹钟 日历 搜索 日历 日历表 现在 打开 一下 会议";
    for (i, word) in words.split_whitespace().enumerate() {
        b = b.add_literal(i as u32, P::NORMALIZE, word);
    }
    let m = b.build().unwrap();
    let group = &m.general().groups[0];
    #[cfg(target_arch = "x86_64")]
    assert_eq!(
        group.source_prefix().is_some(),
        std::is_x86_feature_detected!("avx2")
    );
    if let Some(prefix) = group.source_prefix() {
        let impact = prefix.impact.as_ref().unwrap();
        assert!(impact.clear(&"天".repeat(128)));
        assert!(!impact.clear(&format!("{}㏠历", "天".repeat(128))));
    }
    for n in 58..70 {
        let prefix = format!("空{}{}", ".".repeat(n - 7), "🐱");
        for winner in ["日历", "㏠历", "⽇历"] {
            let text = format!("{prefix}{winner}表{}日历", "空".repeat(2048));
            let full = format!("{winner}表");
            check_proofs(&m, &text, &[(8, winner), (10, winner), (11, &full)]);
        }
    }
    let text = format!("{}天气", "个甲乙丙".repeat(1000));
    check_proofs(&m, &text, &[(3, "天气")]);
    for n in [
        127,
        128,
        129,
        4095,
        4096,
        4097,
        crate::views::CACHE_BYTES + 1,
    ] {
        for (source, day) in [("日历表", "日历"), ("㏠历表", "㏠历"), ("⽇历表", "⽇历")]
        {
            let text = format!("{}{}搜索日历", "空".repeat(n / 3), source);
            check_proofs(&m, &text, &[(8, day), (9, "搜索"), (10, day), (11, source)]);
        }
        let text = format!("{}日历表", ".".repeat(n - 9));
        check_proofs(&m, &text, &[(8, "日历"), (10, "日历"), (11, "日历表")]);
    }
    // Every ID is available in the source, but normalization supplies
    // an earlier range than the literal source hit for both aliases.
    let text = format!("㏠历{}{}", "天".repeat(2000), words);
    let expected: Vec<_> = words
        .split_whitespace()
        .enumerate()
        .map(|(id, word)| (id as u32, if word == "日历" { "㏠历" } else { word }))
        .collect();
    check_proofs(&m, &text, &expected);
    check_proofs(&m, &"播放".repeat(2000), &[(0, "播放")]);
}

#[test]
fn source_alternatives_retry_only_missing_ids_and_keep_earliest_positions() {
    let m = Matcher::builder()
        .add_expression(0, P::NORMALIZE, "日历|播放|明天|查询|导航|现在|一下")
        .add_expression(1, P::NORMALIZE, "搜索|音乐|天气|附近|闹钟|打开|会议")
        .add_expression(2, P::NORMALIZE, "日历|日历表")
        .build()
        .unwrap();
    let group = &m.general().groups[0];
    assert!(!group.single_posting_literals());
    #[cfg(target_arch = "x86_64")]
    assert_eq!(
        group.source_prefix().is_some(),
        std::is_x86_feature_detected!("avx2")
    );
    for n in [80, 2000] {
        let pad = "空".repeat(n);
        // All IDs occur literally, but an earlier edit supplies two positions.
        check_proofs(
            &m,
            &format!("㏠历{pad}天气日历"),
            &[(0, "㏠历"), (1, "天气"), (2, "㏠历")],
        );
        // A retry must preserve the two raw IDs without delivering them twice.
        check_proofs(
            &m,
            &format!("日历{pad}搜索"),
            &[(0, "日历"), (1, "搜索"), (2, "日历")],
        );
        // Five source spellings arrive before an aligned alias
        // and an expansion complete the missing rules. The two calendar
        // alternatives start together, so the shorter source interval wins.
        check_proofs(
            &m,
            &format!("播放明天查询导航现在{pad}搜索㏠历表"),
            &[(0, "播放"), (1, "搜索"), (2, "㏠历")],
        );
        check_proofs(&m, &format!("日历{pad}"), &[(0, "日历"), (2, "日历")]);
    }

    // A shared spelling can retire its entire subscriber list on the
    // first pass while the last rule still needs normalization.
    let mut b = Matcher::builder();
    let mut expected = Vec::new();
    for id in 0..10 {
        b = b.add_expression(
            id,
            P::NORMALIZE,
            "日历|播放|明天|查询|导航|现在|一下|日历表",
        );
        expected.push((id, "日历"));
    }
    let m = b
        .add_expression(10, P::NORMALIZE, "搜索|音乐|天气|附近|闹钟|打开|会议")
        .build()
        .unwrap();
    expected.push((10, "搜索"));
    check_proofs(&m, &format!("日历{}搜索", "空".repeat(100)), &expected);
}

#[test]
fn short_literal_retries_preserve_prior_output_and_every_alias() {
    for size in [8, 64, 65, 256] {
        let mut b = Matcher::builder()
            .add_literal(7, P::NORMALIZE, "天气")
            .add_literal(11, P::NORMALIZE, "天气")
            .add_literal(17, P::NORMALIZE, "气")
            .add_literal(23, P::NORMALIZE, "日历");
        for id in 3..size {
            b = b.add_literal(id + 100, P::NORMALIZE, format!("词{id}"));
        }
        let m = b.build().unwrap();
        assert!(m.general().aligned_literal_plan());
        let limit = crate::search::MIN_EVIDENCE_BYTES;
        for len in [64, 127, 128, 129, limit - 1, limit, limit + 1] {
            let pad = ".".repeat(len - "天气天气㏠历".len());
            let text = format!("天气天气{pad}㏠历");
            let expected = [(7, "天气"), (11, "天气"), (17, "气"), (23, "㏠历")];
            check_proofs(&m, &text, &expected);
            let prior = crate::Match {
                id: 7,
                start: 29,
                end: 35,
            };
            let mut all = vec![prior];
            let mut ids = vec![7];
            m.compiled.append_find_all(&text, &mut all);
            m.compiled.append_match_ids(&text, &mut ids);
            assert_eq!(all[0], prior);
            assert_eq!(ids[0], 7);
            all[1..].sort_by_key(|hit| hit.id);
            ids[1..].sort_unstable();
            assert_eq!(&ids[1..], &[7, 11, 17, 23]);
            assert_eq!(&all[1..], checked_positions(&m, &text));
        }
        // Record multiple spellings before projection, then
        // query the same words again to check scratch generation reuse.
        let mut expected = vec![
            (7, "天气"),
            (11, "天气"),
            (17, "气"),
            (23, "㏠历"),
            (103, "词3"),
            (104, "词4"),
            (105, "词5"),
        ];
        if size > 31 {
            // The first digit in ㏠ → 1日 also completes 词31.
            expected.push((131, "词3㏠"));
        }
        for _ in 0..2 {
            check_proofs(&m, "词3词4词5天气词3㏠历", &expected);
        }
    }
}

#[test]
fn aligned_literal_rows_keep_late_unicode_and_ascii_subsets_separate() {
    let mut builder = Matcher::builder();
    for (i, word) in "card bank cash fee money 日历 天气 北京 商店 交易 货币 用户"
        .split_whitespace()
        .enumerate()
    {
        builder = builder.add_literal(i as u32, P::NORMALIZE, word);
    }
    let m = builder.build().unwrap();
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(m.general().ascii_literals().is_some());
        assert!(m.general().aligned_literal_plan());
    }
    for len in [63, 64, 65, 103, 127, 252, 359, 384] {
        let pad = " ".repeat(len);
        check_proofs(&m, &format!("CARD{pad}bank"), &[(0, "CARD"), (1, "bank")]);
        check_proofs(&m, &format!("CARD{pad}天气"), &[(0, "CARD"), (6, "天气")]);
        check_proofs(&m, &format!("CARD{pad}㏠历"), &[(0, "CARD"), (5, "㏠历")]);
        check_proofs(&m, &format!("{pad}ＢＡＮＫ"), &[(1, "ＢＡＮＫ")]);
    }
}

#[test]
fn aligned_literal_retry_spans_both_sides_of_one_expansion() {
    let m = Matcher::builder()
        .add_literal(0, P::NORMALIZE, "猫")
        .add_literal(1, P::NORMALIZE, "猫")
        .add_literal(2, P::NORMALIZE, "a1日")
        .add_literal(3, P::NORMALIZE, "日历")
        .build()
        .unwrap();
    assert!(m.general().aligned_literal_plan());
    check_proofs(
        &m,
        "猫猫a㏠历",
        &[(0, "猫"), (1, "猫"), (2, "a㏠"), (3, "㏠历")],
    );
}

#[test]
fn alternatives_can_improve_positions_after_every_id_is_proved() {
    let m = Matcher::builder()
        .add_expression(7, P::NORMALIZE, "乙丙|甲乙丙1日")
        .add_literal(8, P::NORMALIZE, "乙丙")
        .add_expression(9, P::NORMALIZE, "乙丙|明天")
        .build()
        .unwrap();
    assert!(m.general().aligned_literal_plan());
    assert!(!m.general().first_literal_positions());
    for _ in 0..2 {
        check_proofs(&m, "甲乙丙㏠", &[(7, "甲乙丙㏠"), (8, "乙丙"), (9, "乙丙")]);
        check_proofs(&m, "明天乙丙", &[(7, "乙丙"), (8, "乙丙"), (9, "明天")]);
    }
}

#[test]
fn alternatives_compare_original_intervals_and_isolate_rows() {
    let mut b = Matcher::builder();
    for i in 0..90 {
        b = b.add_expression(i, P::NORMALIZE, format!("天气{i}|猫"));
    }
    let m = b
        .add_expression(u32::MAX, P::NORMALIZE, "i|ffix|猫")
        .build()
        .unwrap();
    assert!(m.general().aligned_literal_plan());
    check_proofs(&m, "ﬃx", &[(u32::MAX, "ﬃ")]);
    let mut ids = vec![u32::MAX];
    let mut hits = m.find_all("猫");
    let prior = hits.clone();
    for text in ["FFIX", "ﬃx", "i", "i"] {
        m.compiled.append_match_ids(text, &mut ids);
        m.compiled.append_find_all(text, &mut hits);
        assert_eq!(&hits[..prior.len()], prior);
        assert_eq!(
            hits.last().unwrap().end,
            if text == "ﬃx" { 3 } else { text.len() }
        );
    }
    assert_eq!(hits.len(), prior.len() + 4);
    assert_eq!(ids, [u32::MAX; 5]);
}

#[test]
fn ascii_alternatives_use_global_rule_indices() {
    let mut b = Matcher::builder();
    for i in 0..90 {
        b = b.add_literal(i, P::NORMALIZE, format!("天气{i}"));
    }
    // The ASCII subset uses global ordinals above its own length.
    // The next row reuses its offsets with a different delivery order.
    for i in 102..106 {
        b = b.add_literal(i, P::NORMALIZE, "pie");
    }
    let m = b
        .add_expression(101, P::NORMALIZE, "pie|applepiex|cash|bank")
        .build()
        .unwrap();
    if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
        assert!(m.general().ascii_literals().is_some());
    }
    for (text, first) in [("APPLEPIEX", "APPLEPIEX"), ("CASH PIE", "CASH")] {
        check_proofs(
            &m,
            text,
            &[
                (101, first),
                (102, "PIE"),
                (103, "PIE"),
                (104, "PIE"),
                (105, "PIE"),
            ],
        );
    }
}

#[test]
fn rule_positions_settle_only_without_interior_alternatives() {
    let build = |expr: &str| {
        Matcher::builder()
            .add_expression(1, P::NORMALIZE, "")
            .add_expression(2, P::NORMALIZE, "b|extra")
            .add_expression(2, P::NORMALIZE, "ignored")
            .add_expression(3, P::NORMALIZE, expr)
            .add_expression(5, P::NORMALIZE, "cash|money|bank|fee")
            .add_expression(7, P::NORMALIZE, "b|pie")
            .build()
            .unwrap()
    };
    for (expr, text, expected) in [
        ("he|the", "THE", "THE"),
        ("a|ab", "AB", "A"),
        ("pie|applepie", "applepie", "applepie"),
        ("i|ffi", "ﬃ", "ﬃ"),
    ] {
        let m = build(expr);
        if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
            assert!(m.general().first_literal_positions(), "{expr}");
        }
        let hit = m.find_all(text).into_iter().find(|h| h.id == 3).unwrap();
        assert_eq!(&text[hit.start..hit.end], expected);
        checked_positions(&m, text);
    }
    for (expr, text, expected) in [
        ("b|ＡＢＣ", "cash abc", "abc"),
        ("a|xaxxa", "xaxxa", "xaxxa"),
        ("i|ffia", "ﬃa", "ﬃ"),
    ] {
        let m = build(expr);
        assert!(!m.general().first_literal_positions(), "{expr}");
        let hit = m.find_all(text).into_iter().find(|h| h.id == 3).unwrap();
        assert_eq!(&text[hit.start..hit.end], expected);
        checked_positions(&m, text);
    }
}

#[test]
fn short_literal_retries_keep_rule_and_spelling_boundaries_independent() {
    for size in [63_u32, 64, 65, 130, 320] {
        for reversed in [false, true] {
            let id = |i| if reversed { size - 1 - i } else { i };
            let mut b = Matcher::builder();
            for i in 0..size {
                b = b.add_expression(id(i), P::NORMALIZE, format!("词{i:03}|别{i:03}"));
            }
            let m = b.build().unwrap();
            let mut text = String::new();
            let mut expected = Vec::new();
            for i in [
                0, 1, 2, 3, 4, 62, 63, 64, 65, 66, 67, 68, 129, 255, 256, 257, 258, 259, 260,
            ] {
                if i < size {
                    let word = format!("词{i:03}");
                    text.push_str(&word);
                    expected.push((id(i), word));
                }
            }
            // Retry after a width-changing edit. Repeated spellings and
            // another spelling for an existing rule must not add IDs.
            text.push_str("别000词００５词000别062");
            expected.push((id(5), "词００５".to_owned()));
            expected.sort_by_key(|x| x.0);
            let expected: Vec<_> = expected.iter().map(|(i, s)| (*i, s.as_str())).collect();
            for _ in 0..2 {
                check_proofs(&m, &text, &expected);
            }
        }
    }
}

#[test]
fn short_literal_retries_keep_single_subscriber_suffixes_and_best_intervals() {
    for (expr, settled, best) in [("abc|ab", true, "ab"), ("abc|b", false, "abc")] {
        let mut builder = Matcher::builder();
        for id in 0..128 {
            builder = builder.add_expression(id, P::NORMALIZE, format!("词{id:03}|另{id:03}"));
        }
        // Even after the first rule settles, a suffix can prove another.
        // A strict interior alternative also needs a later interval update.
        let matcher = builder
            .add_expression(128, P::NORMALIZE, expr)
            .add_expression(129, P::NORMALIZE, "bc|xyz")
            .add_expression(130, P::NORMALIZE, if settled { "i|ffi" } else { "i|ffia" })
            .build()
            .unwrap();
        if crate::views::NORMALIZE_ASCII_FOLD_SAFE {
            assert_eq!(matcher.general().first_literal_positions(), settled);
        }
        for _ in 0..2 {
            check_proofs(
                &matcher,
                "词127abc另127abc词００１",
                &[(1, "词００１"), (127, "词127"), (128, best), (129, "bc")],
            );
            check_proofs(&matcher, "另１２７", &[(127, "另１２７")]);
            check_proofs(&matcher, "abcabc", &[(128, best), (129, "bc")]);
            check_proofs(&matcher, "ﬃa", &[(130, "ﬃ")]);
            check_proofs(
                &matcher,
                "Ａbc",
                &[(128, if settled { "Ａb" } else { "Ａbc" }), (129, "bc")],
            );
        }
    }
}

#[test]
fn direct_position_masks_bound_guarded_facts_even_with_shared_spellings() {
    for extra in [false, true] {
        let mut b = Matcher::builder();
        for i in 0..32 {
            b = b.add_expression(i, P::NONE, format!(r"\bword{i:02}\b~stop{i:02}"));
        }
        if extra {
            // The unguarded condition is a 65th fact on the same 64 spellings.
            b = b.add_expression(32, P::NONE, "word00~stop00");
        }
        let m = b.build().unwrap();
        let group = &m.general().groups[0];
        assert_eq!(group.literal_count(), 64);
        assert_eq!(group.view_masks().unwrap().direct_positions, !extra);
        check_proofs(&m, "word31 word00 stop00", &[(31, "word31")]);
        if extra {
            check_proofs(&m, "xword00", &[(32, "word00")]);
        } else {
            check_proofs(&m, "xword00", &[]);
        }
    }
}

#[test]
fn wide_literal_views_preserve_shared_rows_and_normalization_edits() {
    let mut b = Matcher::builder()
        .add_expression(1, P::NORMALIZE, "日历|播放")
        .add_expression(2, P::NORMALIZE, "日历|日历表")
        .add_expression(3, P::NORMALIZE, "音乐|天气")
        .add_expression(4, P::NORMALIZE, "狼群|银行");
    for i in 0..510 {
        let initial = char::from_u32(0x4e00 + i).unwrap();
        b = b.add_expression(100 + i, P::NORMALIZE, format!("{initial}岸|{initial}湖"));
    }
    let m = b.build().unwrap();
    let group = &m.general().groups[0];
    assert!(group.literal_count() > 1024);
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("avx2") {
        assert!(group.source_prefix().is_some());
    }
    for n in [12, 40, 110, 128, 4000] {
        let pad = "空".repeat(n);
        for winner in ["日历", "㏠历"] {
            let text = format!("{pad}{winner}表一岸音乐播放{pad}");
            check_proofs(
                &m,
                &text,
                &[(1, winner), (2, winner), (3, "音乐"), (100, "一岸")],
            );
        }
    }
}

#[test]
fn shared_alternatives_keep_partial_overlaps_and_distinct_thresholds() {
    let m = Matcher::builder()
        .add_expression(1, P::NONE, "a|b{2,}")
        .add_expression(2, P::NONE, "a|c{2,}")
        .add_expression(3, P::NONE, "a|b{3,}")
        .add_expression(4, P::NONE, "b|a{2,}")
        .add_expression(5, P::NONE, "c|a{2,}")
        .add_expression(6, P::NONE, "d{2,}")
        .add_expression(7, P::NONE, "d{2,}")
        .build()
        .unwrap();
    // Only a complete condition can share a counter. The d bucket
    // must bind both rules even though it emits only one target.
    let targets = &m.general().groups[0].targets;
    assert_eq!(
        targets.iter().map(|t| t.len()).collect::<Vec<_>>(),
        [3, 2, 1, 1]
    );
    check_proofs(&m, "dd", &[(6, "dd"), (7, "dd")]);
    check_proofs(&m, "bc", &[]);
    check_proofs(&m, "ac", &[(2, "ac"), (5, "ac")]);
    check_proofs(&m, "ab", &[(1, "ab"), (4, "ab")]);
    check_proofs(&m, "bbb", &[(1, "bb"), (3, "bbb"), (4, "bb")]);
}
