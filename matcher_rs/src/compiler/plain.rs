//! Compilation for dictionaries of independent raw literals.

use std::borrow::Cow;

use super::{Compiled, EvaluationPlan, ExistencePlan, Group, RuleSpec, RuleStore};
use crate::{MatcherError, SimpleResult, search::Index, views::ProcessType};

/// Raw rules in index pattern order. Ends are byte offsets into one UTF-8
/// buffer.
pub(crate) struct PackedRules {
    text: String,
    entries: Vec<(u32, u32)>,
    exhaustive: Option<Box<Index>>,
}

impl PackedRules {
    fn text_bytes(specs: &[RuleSpec<'_>]) -> Option<u32> {
        specs.iter().try_fold(0u32, |total, spec| {
            total.checked_add(u32::try_from(spec.expression.len()).ok()?)
        })
    }

    fn new(specs: &[RuleSpec<'_>], bytes: u32, exhaustive: Option<Box<Index>>) -> Self {
        let mut text = String::with_capacity(bytes as usize);
        let mut entries = Vec::with_capacity(specs.len());
        for spec in specs {
            text.push_str(&spec.expression);
            entries.push((
                spec.id,
                u32::try_from(text.len()).expect("checked packed length"),
            ));
        }
        Self {
            text,
            entries,
            exhaustive,
        }
    }

    pub(crate) fn exhaustive_index<'a>(&'a self, primary: &'a Index) -> &'a Index {
        self.exhaustive.as_deref().unwrap_or(primary)
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(super) fn heap_bytes(&self) -> usize {
        self.text.capacity()
            + self.entries.capacity() * size_of::<(u32, u32)>()
            + self
                .exhaustive
                .as_ref()
                .map_or(0, |i| size_of::<Index>() + i.heap_bytes())
    }

    pub(crate) fn matching(&self, index: usize) -> SimpleResult<'_> {
        let (word_id, end) = self.entries[index];
        let start = if index == 0 {
            0
        } else {
            self.entries[index - 1].1 as usize
        };
        let end = end as usize;
        debug_assert!(self.text.get(start..end).is_some());
        // SAFETY: The immutable contiguous string is built by pushing complete
        // UTF-8 strings. Entries store cumulative byte lengths checked to fit
        // u32 before construction, so both offsets are UTF-8 boundaries.
        let word = unsafe { self.text.get_unchecked(start..end) };
        SimpleResult {
            word_id,
            word: Cow::Borrowed(word),
        }
    }
}

pub(super) fn try_build(specs: &mut [RuleSpec<'_>]) -> Result<Option<Compiled>, MatcherError> {
    if specs.len() < 2
        || specs.iter().any(|spec| {
            spec.process_type != ProcessType::NONE
                || spec.expression.is_empty()
                || spec.expression.contains(['&', '~', '|'])
                || spec.expression.starts_with(r"\b")
                || spec.expression.ends_with(r"\b")
        })
    {
        return Ok(None);
    }

    // Stable order preserves the last supplied rule for duplicate IDs if the
    // general compiler must handle them.
    specs.sort_by_key(|spec| spec.id);
    if specs.windows(2).any(|w| w[0].id == w[1].id) {
        return Ok(None);
    }
    // IDs are now unique, so sorting by literal cannot affect fallback's
    // last-write rule. Backend selection needs lexical order.
    specs.sort_unstable_by(|a, b| a.expression.cmp(&b.expression));
    if specs.windows(2).any(|w| w[0].expression == w[1].expression) {
        return Ok(None);
    }
    // Check offset capacity before allocating either automaton.
    let Some(bytes) = PackedRules::text_bytes(specs) else {
        return Ok(None);
    };
    let mut literals: Vec<_> = specs.iter().map(|s| s.expression.as_ref()).collect();
    let (mut index, seed) = Index::build_plain(&mut literals)?;
    index.prepare_first(&literals);
    let exhaustive = index.exhaustive_dfa(&literals);
    specs.swap(0, seed);
    let packed = PackedRules::new(specs, bytes, exhaustive);
    let group = Group {
        pipeline: ProcessType::NONE,
        ascii_folded: false,
        // Empty for direct plans: pattern IDs are global rule indices.
        rules: Vec::new(),
        segments: Vec::new(),
        index,
        literal_proof: false,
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
    use crate::SimpleMatcher;

    fn specs() -> Vec<RuleSpec<'static>> {
        (0..16_384u32)
            .rev()
            .map(|id| RuleSpec {
                process_type: ProcessType::NONE,
                id,
                expression: match id {
                    37 => "abcdef".into(),
                    2 => "bc".into(),
                    910 => "abc".into(),
                    _ => format!("word-{id:05}").into(),
                },
            })
            .collect()
    }

    #[test]
    fn packed_capacity_checks_the_total_before_index_construction() {
        let word = "a".repeat(1 << 20);
        let specs: Vec<_> = (0..4096)
            .map(|id| RuleSpec {
                process_type: ProcessType::NONE,
                id,
                expression: Cow::Borrowed(&word),
            })
            .collect();
        assert_eq!(PackedRules::text_bytes(&specs[..4095]), Some(4095 << 20));
        assert_eq!(PackedRules::text_bytes(&specs), None);
    }

    #[test]
    fn dfa_seed_preserves_original_ids_and_earliest_overlap() {
        let matcher = (0..256)
            .fold(SimpleMatcher::builder(), |b, id| {
                b.add_word(ProcessType::NONE, id, format!("ab{id}"))
            })
            .add_word(ProcessType::NONE, 300, "before-ab25-after")
            .add_word(ProcessType::NONE, 301, "aaa")
            .build()
            .unwrap();
        let text = "猫before-ab25-after aaa";
        let hit = matcher.find_first_match(text).unwrap();
        assert_eq!((hit.start, hit.end, hit.result.word_id), (3, 20, 300));
        let mut hits = matcher.process(text);
        hits.sort_by_key(|r| r.word_id);
        assert_eq!(
            hits.iter()
                .map(|r| (r.word_id, r.word.as_ref()))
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
            .fold(SimpleMatcher::builder(), |b, (i, word)| {
                b.add_word(ProcessType::NONE, 3 + 7 * i as u32, word)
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
        let batch = matcher.batch_process(&docs);
        for (text, results) in docs.into_iter().zip(batch) {
            let expected: Vec<_> = words
                .iter()
                .enumerate()
                .filter(|(_, word)| text.contains(word.as_str()))
                .map(|(i, _)| 3 + 7 * i as u32)
                .collect();
            for found in [results, matcher.process(text)] {
                let mut ids: Vec<_> = found.into_iter().map(|r| r.word_id).collect();
                ids.sort_unstable();
                assert_eq!(ids, expected);
            }
        }
        let first = matcher.find_first_match(&seam).unwrap();
        assert_eq!(
            (first.start, first.end, first.result.word_id),
            (8191, 8193, 3)
        );
    }

    #[test]
    fn direct_queries_agree_with_general_compilation() {
        let direct = Compiled::build(specs()).unwrap();
        assert!(direct.plain_rules().is_some());
        let mut general_specs = specs();
        general_specs.push(RuleSpec {
            process_type: ProcessType::NONE,
            id: 37,
            expression: "abcdef".into(),
        });
        let general = Compiled::build(general_specs).unwrap();
        assert!(general.plain_rules().is_none());
        let direct = SimpleMatcher {
            compiled: Arc::new(direct),
        };
        let general = SimpleMatcher {
            compiled: Arc::new(general),
        };
        for text in ["nothing", "zzabcdef word-04095", "bc abc", "😀word-00003"] {
            let ids = |matcher: &SimpleMatcher| {
                let mut ids = matcher
                    .process(text)
                    .into_iter()
                    .map(|r| r.word_id)
                    .collect::<Vec<_>>();
                ids.sort_unstable();
                ids
            };
            assert_eq!(ids(&direct), ids(&general));
            assert_eq!(direct.is_match(text), general.is_match(text));
            assert_eq!(
                direct.find_match(text).is_some(),
                general.find_match(text).is_some()
            );
            let first = |matcher: &SimpleMatcher| {
                matcher
                    .find_first_match(text)
                    .map(|h| (h.result.word_id, h.start, h.end))
            };
            assert_eq!(first(&direct), first(&general));
            let mut callbacks = Vec::new();
            direct.for_each_match(text, |hit| {
                callbacks.push(hit.word_id);
                false
            });
            callbacks.sort_unstable();
            assert_eq!(callbacks, ids(&general));
        }
        let docs = ["abc", "word-00003", "nothing"];
        assert_eq!(direct.batch_is_match(&docs), general.batch_is_match(&docs));
        let batch_ids = |matcher: &SimpleMatcher| {
            matcher
                .batch_process(&docs)
                .into_iter()
                .map(|hits| {
                    let mut ids = hits.into_iter().map(|hit| hit.word_id).collect::<Vec<_>>();
                    ids.sort_unstable();
                    ids
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(batch_ids(&direct), batch_ids(&general));
    }

    #[test]
    fn duplicates_and_syntax_fall_back_without_changing_last_write() {
        let mut duplicate = specs();
        duplicate.push(RuleSpec {
            process_type: ProcessType::NONE,
            id: 0,
            expression: "replacement".into(),
        });
        let compiled = Compiled::build(duplicate).unwrap();
        assert!(compiled.plain_rules().is_none());
        let matcher = SimpleMatcher {
            compiled: Arc::new(compiled),
        };
        assert!(
            matcher
                .process("word-00000")
                .iter()
                .all(|hit| hit.word_id != 0)
        );
        assert_eq!(matcher.process("replacement")[0].word_id, 0);

        for expression in ["abc|def", "abc&def", "abc~def", r"\babc", r"abc\b", ""] {
            let mut words = specs();
            words[0].expression = expression.into();
            assert!(try_build(&mut words).unwrap().is_none());
        }
        let mut same_literal = specs();
        same_literal[0].expression = same_literal[1].expression.clone();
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
            process_type: ProcessType::NONE,
            id,
            expression: Cow::Borrowed(word),
        })
        .collect();
        specs.sort_unstable_by(|a, b| a.expression.cmp(&b.expression));
        let packed = PackedRules::new(&specs, PackedRules::text_bytes(&specs).unwrap(), None);
        for (index, spec) in specs.iter().enumerate() {
            let hit = packed.matching(index);
            assert_eq!(hit.word_id, spec.id);
            assert_eq!(hit.word, spec.expression);
        }
    }

    #[test]
    fn small_raw_dictionaries_preserve_unicode_and_overlaps() {
        let specs = || {
            [(7, "東京駅"), (2, "京"), (4, "東京"), (9, "駅")]
                .into_iter()
                .map(|(id, word)| RuleSpec {
                    process_type: ProcessType::NONE,
                    id,
                    expression: Cow::Borrowed(word),
                })
                .collect::<Vec<_>>()
        };
        let compiled = Compiled::build(specs()).unwrap();
        assert!(compiled.plain_rules().is_some());
        let matcher = SimpleMatcher {
            compiled: Arc::new(compiled),
        };
        let mut ids: Vec<_> = matcher
            .process("😀東京駅東京")
            .into_iter()
            .map(|h| h.word_id)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, [2, 4, 7, 9]);
        let first = matcher.find_first_match("😀東京駅東京").unwrap();
        assert_eq!((first.result.word_id, first.start..first.end), (4, 4..10));

        let mut duplicates = specs();
        duplicates[1].expression = Cow::Borrowed("東京");
        let compiled = Compiled::build(duplicates).unwrap();
        assert!(compiled.plain_rules().is_none());
        let matcher = SimpleMatcher {
            compiled: Arc::new(compiled),
        };
        let mut ids: Vec<_> = matcher
            .process("東京")
            .into_iter()
            .map(|h| h.word_id)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, [2, 4]);
    }
}

#[cfg(test)]
mod packed_tests {
    use std::borrow::Cow;

    use crate::{ProcessType, SimpleMatcher};

    #[test]
    fn packed_ids_offsets_and_batches() {
        let mut builder = SimpleMatcher::builder();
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
            builder = builder.add_word(ProcessType::NONE, id, word);
        }
        let matcher = builder.build().unwrap();
        let text = "zzabcdef abcdef 😀é 词条099999";
        let mut hits = matcher.process(text);
        hits.sort_unstable_by_key(|h| h.word_id);
        assert_eq!(
            hits.iter().map(|h| h.word_id).collect::<Vec<_>>(),
            vec![0, 7_919, 15_838, 23_757, u32::MAX]
        );
        assert!(hits.iter().all(|h| matches!(h.word, Cow::Borrowed(_))));
        assert_eq!(hits.last().unwrap().word, "词条099999");
        let first = matcher.find_first_match(text).unwrap();
        assert_eq!(
            (first.result.word_id, first.start, first.end),
            (15_838, 2, 5)
        );
        let docs = [text, "missing", "😀é"];
        assert_eq!(matcher.batch_is_match(&docs), vec![true, false, true]);
        let mut ids = matcher
            .batch_process(&docs)
            .into_iter()
            .map(|hits| {
                let mut ids = hits.into_iter().map(|h| h.word_id).collect::<Vec<_>>();
                ids.sort_unstable();
                ids
            })
            .collect::<Vec<_>>();
        assert_eq!(ids.remove(0), vec![0, 7_919, 15_838, 23_757, u32::MAX]);
        assert_eq!(ids, vec![Vec::<u32>::new(), vec![23_757]]);
    }
}
