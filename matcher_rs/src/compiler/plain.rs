#[cfg(test)]
use std::borrow::Cow;

use super::{Compiled, EvaluationPlan, ExistencePlan, Group, GroupPlan, RuleSpec, RuleStore};
use crate::{MatcherError, RuleId, RuleKind, search::Index, views::Transform};

pub(crate) struct PackedRules {
    text: String,
    ids: Vec<RuleId>,
    pub(super) by_id: Box<[u32]>,
    literals: Vec<u64>,
    ends: Vec<u32>,
    exhaustive: Option<Box<Index>>,
}

impl PackedRules {
    fn text_bytes(specs: &[RuleSpec<'_>]) -> Option<u32> {
        specs.iter().try_fold(0u32, |total, spec| {
            total.checked_add(u32::try_from(spec.text.len()).ok()?)
        })
    }

    fn new(specs: &[RuleSpec<'_>], bytes: u32, exhaustive: Option<Box<Index>>) -> Self {
        let mut text = String::with_capacity(bytes as usize);
        let mut ids = Vec::with_capacity(specs.len());
        let mut literals = Vec::new();
        let mut ends = Vec::with_capacity(specs.len());
        for spec in specs {
            text.push_str(&spec.text);
            if spec.kind == RuleKind::Literal {
                let word = ids.len() / 64;
                literals.resize(word + 1, 0);
                literals[word] |= 1 << (ids.len() % 64);
            }
            ids.push(spec.id);
            ends.push(u32::try_from(text.len()).expect("checked packed length"));
        }
        // Packed pattern order differs from the public ID order.
        let mut by_id: Vec<_> = (0..ids.len()).map(|i| i as u32).collect();
        by_id.sort_unstable_by_key(|&i| ids[i as usize]);
        Self {
            by_id: by_id.into_boxed_slice(),
            text,
            ids,
            literals,
            ends,
            exhaustive,
        }
    }

    pub(crate) fn exhaustive_index<'a>(&'a self, primary: &'a Index) -> &'a Index {
        self.exhaustive.as_deref().unwrap_or(primary)
    }

    pub(crate) fn len(&self) -> usize {
        self.ids.len()
    }

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        size_of_val(&*self.by_id)
            + self.text.capacity()
            + self.literals.capacity() * size_of::<u64>()
            + (self.ids.capacity() + self.ends.capacity()) * size_of::<u32>()
            + self
                .exhaustive
                .as_ref()
                .map_or(0, |i| size_of::<Index>() + i.heap_bytes())
    }

    #[inline]
    pub(crate) fn id(&self, index: usize) -> RuleId {
        self.ids[index]
    }

    pub(super) fn index_of(&self, id: RuleId) -> Option<usize> {
        let at = self
            .by_id
            .binary_search_by_key(&id, |&i| self.id(i as usize))
            .ok()?;
        Some(self.by_id[at] as usize)
    }

    pub(super) fn rule(&self, index: usize) -> crate::Rule<'_> {
        let id = self.ids[index];
        let end = self.ends[index];
        let start = if index == 0 { 0 } else { self.ends[index - 1] };
        crate::Rule {
            id,
            transform: Transform::NONE,
            kind: if self
                .literals
                .get(index / 64)
                .is_some_and(|word| word & (1 << (index % 64)) != 0)
            {
                RuleKind::Literal
            } else {
                RuleKind::Expression
            },
            text: &self.text[start as usize..end as usize],
        }
    }
}

pub(super) fn try_build(specs: &mut [RuleSpec<'_>]) -> Result<Option<Compiled>, MatcherError> {
    if specs.len() < 2
        || specs.iter().any(|spec| {
            spec.transform != Transform::NONE
                || spec.text.is_empty()
                || (spec.kind == RuleKind::Expression && crate::syntax::has_syntax(&spec.text))
        })
    {
        return Ok(None);
    }

    let Some(bytes) = PackedRules::text_bytes(specs) else {
        return Ok(None);
    };
    specs.sort_unstable_by(|a, b| a.text.cmp(&b.text));
    if specs.windows(2).any(|w| w[0].text == w[1].text) {
        // The general compiler relies on ascending ID order for tie-breaking.
        specs.sort_unstable_by_key(|s| s.id);
        return Ok(None);
    }
    let mut literals: Vec<_> = specs.iter().map(|s| s.text.as_ref()).collect();
    let (mut index, seed) = Index::build_plain(&mut literals)?;
    index.prepare_first(&literals);
    let exhaustive = index.exhaustive_dfa(&literals);
    specs.swap(0, seed);
    let packed = PackedRules::new(specs, bytes, exhaustive);
    let group = Group {
        pipeline: Transform::NONE,
        ascii_folded: false,
        // Empty for direct plans: pattern IDs are global rule indices.
        rules: Vec::new(),
        segments: Vec::new(),
        index,
        plan: GroupPlan::Packed,
        dispatch: Vec::new(),
        subscribers: Vec::new(),
        fact_slots: Vec::new(),
        fact_limits: Vec::new(),
        guarded_rules: None,
    };
    Ok(Some(Compiled {
        rules: RuleStore::Plain(packed),
        input: super::InputPlan::Separate,
        groups: vec![group],
        existence_plan: ExistencePlan::OriginalLiteral,
        has_shared_facts: false,
        evaluation_plan: EvaluationPlan::Literals,
        shared_prefixes: Default::default(),
    }))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::Matcher;

    fn specs() -> Vec<RuleSpec<'static>> {
        (0..16_384u32)
            .rev()
            .map(|id| RuleSpec {
                kind: crate::RuleKind::Expression,
                transform: Transform::NONE,
                id,
                text: match id {
                    37 => "abcdef".into(),
                    2 => "bc".into(),
                    910 => "abc".into(),
                    _ => format!("word-{id:05}").into(),
                },
            })
            .collect()
    }

    #[test]
    fn id_lookup_preserves_sparse_ids_in_both_stores() {
        for general in [false, true] {
            let specs = [
                (u32::MAX, Transform::NONE, "z"),
                (7, Transform::NONE, "a"),
                (1, Transform::NONE, "m"),
                (42, Transform::NONE, "b"),
            ]
            .into_iter()
            .map(|(id, transform, expression)| RuleSpec {
                kind: crate::RuleKind::Expression,
                id,
                transform: if general && id == 7 {
                    Transform::NORMALIZE
                } else {
                    transform
                },
                text: expression.into(),
            })
            .collect();
            let compiled = Compiled::build(specs).unwrap();
            for (id, expression) in [(1, "m"), (7, "a"), (42, "b"), (u32::MAX, "z")] {
                assert_eq!(compiled.rule(id).unwrap().text, expression);
            }
            assert!(compiled.rule(2).is_none());
            assert_eq!(
                compiled.rules().map(|r| r.id).collect::<Vec<_>>(),
                [1, 7, 42, u32::MAX]
            );
        }
    }

    #[test]
    fn packed_capacity_checks_the_total_before_index_construction() {
        let word = "a".repeat(1 << 20);
        let specs: Vec<_> = (0..4096)
            .map(|id| RuleSpec {
                kind: crate::RuleKind::Expression,
                transform: Transform::NONE,
                id,
                text: Cow::Borrowed(&word),
            })
            .collect();
        assert_eq!(PackedRules::text_bytes(&specs[..4095]), Some(4095 << 20));
        assert_eq!(PackedRules::text_bytes(&specs), None);
    }

    #[test]
    fn dfa_seed_preserves_original_ids_and_earliest_overlap() {
        let matcher = (0..256)
            .fold(Matcher::builder(), |b, id| {
                b.add_expression(id, Transform::NONE, format!("ab{id}"))
            })
            .add_expression(300, Transform::NONE, "before-ab25-after")
            .add_expression(301, Transform::NONE, "aaa")
            .build()
            .unwrap();
        let text = "猫before-ab25-after aaa";
        let hit = matcher.find(text).unwrap();
        assert_eq!((hit.start, hit.end, hit.id), (3, 20, 300));
        let mut hits = matcher.match_ids(text);
        hits.sort_unstable();
        assert_eq!(
            hits.iter()
                .map(|r| (*r, matcher.rule(*r).unwrap().text))
                .collect::<Vec<_>>(),
            [
                (2, "ab2"),
                (25, "ab25"),
                (300, "before-ab25-after"),
                (301, "aaa")
            ]
        );
    }

    #[test]
    fn exhaustive_lanes_preserve_pattern_ids_and_overlaps() {
        let mut words = ["ab", "abc", "bc", "de", "fg", "hi", "中文", "文"]
            .map(str::to_owned)
            .to_vec();
        words.extend((0..2048).map(|i| {
            let c = char::from_u32(0x4e00 + i).unwrap();
            format!("{c}测试词条")
        }));
        let matcher = words
            .iter()
            .enumerate()
            .fold(Matcher::builder(), |b, (i, word)| {
                b.add_expression(3 + 7 * i as u32, Transform::NONE, word)
            })
            .build()
            .unwrap();
        let rules = matcher.compiled.plain_rules().unwrap();
        assert!(rules.exhaustive.is_some());
        let seam = format!("{}abc中文{}", "x".repeat(8191), "abc".repeat(3000));
        let docs = [
            "",
            "abc",
            "文",
            "中文",
            "de",
            "一测试词条",
            "hi",
            "miss",
            &seam,
        ];
        let batch = matcher.batch_match_ids(&docs);
        for (text, results) in docs.into_iter().zip(batch) {
            let expected: Vec<_> = words
                .iter()
                .enumerate()
                .filter(|(_, word)| text.contains(word.as_str()))
                .map(|(i, _)| 3 + 7 * i as u32)
                .collect();
            for found in [results, matcher.match_ids(text)] {
                let mut ids: Vec<_> = found.into_iter().collect();
                ids.sort_unstable();
                assert_eq!(ids, expected);
            }
        }
        let first = matcher.find(&seam).unwrap();
        assert_eq!((first.start, first.end, first.id), (8191, 8193, 3));
    }

    #[test]
    fn direct_queries_agree_with_general_compilation() {
        let direct = Compiled::build(specs()).unwrap();
        assert!(direct.plain_rules().is_some());
        let mut general_specs = specs();
        // Equivalent alternative forces the general compiler.
        general_specs.iter_mut().find(|s| s.id == 37).unwrap().text = "abcdef|abcdef".into();
        let general = Compiled::build(general_specs).unwrap();
        assert!(general.plain_rules().is_none());
        let direct = Matcher {
            compiled: Arc::new(direct),
        };
        let general = Matcher {
            compiled: Arc::new(general),
        };
        for text in ["nothing", "zzabcdef word-04095", "bc abc", "😀word-00003"] {
            let ids = |matcher: &Matcher| {
                let mut ids = matcher.match_ids(text);
                ids.sort_unstable();
                ids
            };
            assert_eq!(ids(&direct), ids(&general));
            assert_eq!(direct.is_match(text), general.is_match(text));
            assert_eq!(
                direct.find_any(text).is_some(),
                general.find_any(text).is_some()
            );
            let first = |matcher: &Matcher| matcher.find(text).map(|h| (h.id, h.start, h.end));
            assert_eq!(first(&direct), first(&general));
            let mut positions: Vec<_> = direct.find_all(text).into_iter().map(|h| h.id).collect();
            positions.sort_unstable();
            assert_eq!(positions, ids(&general));
        }
        let docs = ["abc", "word-00003", "nothing"];
        assert_eq!(direct.batch_is_match(&docs), general.batch_is_match(&docs));
        let batch_ids = |matcher: &Matcher| {
            matcher
                .batch_match_ids(&docs)
                .into_iter()
                .map(|hits| {
                    let mut ids = hits.into_iter().collect::<Vec<_>>();
                    ids.sort_unstable();
                    ids
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(batch_ids(&direct), batch_ids(&general));
    }

    #[test]
    fn duplicates_keep_first_while_syntax_and_shared_literals_use_general_compilation() {
        let mut duplicate = specs();
        duplicate.push(RuleSpec {
            kind: crate::RuleKind::Expression,
            transform: Transform::NONE,
            id: 0,
            text: "replacement".into(),
        });
        let compiled = Compiled::build(duplicate).unwrap();
        assert_ne!(compiled.rule(0).unwrap().text, "replacement");
        for expression in ["abc|def", "abc&def", "abc~def", r"\babc", r"abc\b", ""] {
            let mut words = specs();
            words[0].text = expression.into();
            assert!(try_build(&mut words).unwrap().is_none());
        }
        let mut same_literal = specs();
        same_literal[0].text = same_literal[1].text.clone();
        assert!(try_build(&mut same_literal).unwrap().is_none());
    }

    #[test]
    fn packed_words_preserve_every_utf8_boundary() {
        let mut specs: Vec<_> = [
            (91, "🙂"),
            (2, "é中"),
            (u32::MAX, "a\0b"),
            (7, "中"),
            (400, "é🙂"),
            (13, "\0"),
            (29, "中🙂"),
        ]
        .into_iter()
        .map(|(id, word)| RuleSpec {
            kind: crate::RuleKind::Expression,
            transform: Transform::NONE,
            id,
            text: Cow::Borrowed(word),
        })
        .collect();
        specs.sort_unstable_by(|a, b| a.text.cmp(&b.text));
        let packed = PackedRules::new(&specs, PackedRules::text_bytes(&specs).unwrap(), None);
        for (index, spec) in specs.iter().enumerate() {
            let hit = packed.id(index);
            assert_eq!(hit, spec.id);
            assert_eq!(packed.rule(index).text, spec.text);
        }
    }

    #[test]
    fn literal_kind_survives_packing() {
        let matcher = Matcher::builder()
            .add_literal(1, Transform::NONE, "a&b")
            .add_expression(2, Transform::NONE, "other")
            .build()
            .unwrap();
        assert!(matcher.compiled.plain_rules().is_some());
        assert_eq!(matcher.rule(1).unwrap().text, "a&b");
        assert_eq!(matcher.match_ids("a&b").to_vec(), vec![1]);
        assert!(!matcher.is_match("a"));

        let duplicate = Matcher::builder()
            .add_literal(1, Transform::NONE, "other")
            .add_expression(2, Transform::NONE, "other")
            .build()
            .unwrap();
        assert!(duplicate.compiled.plain_rules().is_none());
        let mut ids = duplicate.match_ids("other").to_vec();
        ids.sort_unstable();
        assert_eq!(ids, [1, 2]);
    }

    #[test]
    fn small_raw_dictionaries_preserve_unicode_and_overlaps() {
        let specs = || {
            [(7, "東京駅"), (2, "京"), (4, "東京"), (9, "駅")]
                .into_iter()
                .map(|(id, word)| RuleSpec {
                    kind: crate::RuleKind::Expression,
                    transform: Transform::NONE,
                    id,
                    text: Cow::Borrowed(word),
                })
                .collect::<Vec<_>>()
        };
        let compiled = Compiled::build(specs()).unwrap();
        assert!(compiled.plain_rules().is_some());
        let matcher = Matcher {
            compiled: Arc::new(compiled),
        };
        let mut ids: Vec<_> = matcher.match_ids("😀東京駅東京");
        ids.sort_unstable();
        assert_eq!(ids, [2, 4, 7, 9]);
        let first = matcher.find("😀東京駅東京").unwrap();
        assert_eq!((first.id, first.start..first.end), (4, 4..10));

        let mut duplicates = specs();
        duplicates[1].text = Cow::Borrowed("東京");
        let compiled = Compiled::build(duplicates).unwrap();
        assert!(compiled.plain_rules().is_none());
        let matcher = Matcher {
            compiled: Arc::new(compiled),
        };
        let mut ids: Vec<_> = matcher.match_ids("東京");
        ids.sort_unstable();
        assert_eq!(ids, [2, 4]);
    }
}

#[cfg(test)]
mod packed_tests {

    use crate::{Matcher, Transform};

    #[test]
    fn packed_ids_offsets_and_batches() {
        let mut builder = Matcher::builder();
        for i in (0..100_000u32).rev() {
            let id = if i == 99_999 {
                u32::MAX
            } else {
                i * 7_919 % 100_000
            };
            let word = match i {
                0 => "abcdef".to_owned(),
                1 => "bc".to_owned(),
                2 => "abc".to_owned(),
                3 => "😀é".to_owned(),
                _ => format!("词条{i:06}"),
            };
            builder = builder.add_expression(id, Transform::NONE, word);
        }
        let matcher = builder.build().unwrap();
        let text = "zzabcdef abcdef 😀é 词条099999";
        let mut hits = matcher.match_ids(text);
        hits.sort_unstable();
        assert_eq!(hits.to_vec(), vec![0, 7_919, 15_838, 23_757, u32::MAX]);

        assert_eq!(
            matcher.rule(*hits.last().unwrap()).unwrap().text,
            "词条099999"
        );
        let first = matcher.find(text).unwrap();
        assert_eq!((first.id, first.start, first.end), (15_838, 2, 5));
        let docs = [text, "missing", "😀é"];
        assert_eq!(matcher.batch_is_match(&docs), vec![true, false, true]);
        let mut ids = matcher
            .batch_match_ids(&docs)
            .into_iter()
            .map(|hits| {
                let mut ids = hits.into_iter().collect::<Vec<_>>();
                ids.sort_unstable();
                ids
            })
            .collect::<Vec<_>>();
        assert_eq!(ids.remove(0), vec![0, 7_919, 15_838, 23_757, u32::MAX]);
        assert_eq!(ids, vec![Vec::<u32>::new(), vec![23_757]]);
    }
}
