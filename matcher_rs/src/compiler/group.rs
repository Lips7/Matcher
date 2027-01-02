use std::sync::Arc;

use super::{
    AnchorPlan, CompiledSegment, Dictionary, EvaluationPlan, Evidence, Group, GroupPlan, Items,
    RuleInput, RuleMasks, Subscriber,
};
use crate::{
    MatcherError,
    search::{Index, PrefixPlan},
    syntax::UNCONDITIONAL,
    views::{NORMALIZE_ASCII_FOLD_SAFE, Transform},
};

pub(super) enum GroupMode<'a> {
    Ordinary,
    // Rules share evidence across views. Equal subscriber sets can
    // also share one dictionary.
    Shared { pair: Option<Transform> },
    Identity(&'a [Group]),
    Remap,
}

// Stable posting order fixes the owner of a shared condition. Masks,
// anchors and evidence must all use the same pattern and segment numbers.
pub(super) struct Subscriptions<'a> {
    pub(super) segments: Vec<CompiledSegment>,
    postings: Vec<(&'a str, Subscriber)>,
    pub(super) distinct: usize,
    pub(super) max_fanout: usize,
    literal_only: bool,
    direct_count: usize,
}

impl<'a> Subscriptions<'a> {
    pub(super) fn buckets(&self) -> impl Iterator<Item = &[(&'a str, Subscriber)]> {
        self.postings.chunk_by(|a, b| a.0 == b.0)
    }

    pub(super) fn one_posting_per_segment(&self) -> bool {
        // Every segment contributes at least one posting.
        self.postings.len() == self.segments.len()
    }

    fn collect(rules: &[usize], source: &RuleInput<'a>) -> Self {
        let (parsed, rule_meta) = (source.parsed, source.rules);
        let literal_only = rules.iter().all(|&id| crate::syntax::is_direct(parsed[id]));
        let mut direct_count = 0;
        let count = if literal_only {
            rules.len()
        } else {
            rules.iter().map(|&id| parsed[id].len()).sum()
        };
        let mut segments = Vec::with_capacity(if literal_only { 0 } else { count });
        // Every segment contributes at least one posting.
        let mut postings = Vec::with_capacity(count);
        for (local_rule, &global) in rules.iter().enumerate() {
            let direct = literal_only || crate::syntax::is_direct(parsed[global]);
            direct_count += usize::from(direct);
            for (canonical_offset, segment) in parsed[global].iter().enumerate() {
                // Literal plans have exactly one positive segment per rule.
                // Their postings address the local rule directly.
                let index = if literal_only {
                    local_rule
                } else {
                    segments.len()
                };
                if !literal_only {
                    segments.push(CompiledSegment {
                        local_rule: super::LocalRuleIndex(local_rule),
                        edge: rule_meta[global].term_start + canonical_offset,
                        unique: false,
                        duplicate: false,
                        threshold: segment.threshold,
                        negative: segment.negative,
                    });
                }
                for alternative in segment.alternatives.iter() {
                    postings.push((
                        alternative.literal.as_ref(),
                        Subscriber::new(index, alternative.guard, direct),
                    ));
                }
            }
        }
        // Stable sorting preserves segment order within each literal.
        postings.sort_by_key(|&(literal, _)| literal);
        // A private alternative rules out an equal condition anywhere
        // else in this group, even if another alternative is very common.
        let mut distinct = 0;
        let mut max_fanout = 0;
        for chunk in postings.chunk_by(|a, b| a.0 == b.0) {
            max_fanout = max_fanout.max(chunk.len());
            if !literal_only && chunk.len() == 1 {
                segments[chunk[0].1.target()].unique = true;
            }
            distinct += 1;
        }
        Self {
            segments,
            postings,
            distinct,
            max_fanout,
            literal_only,
            direct_count,
        }
    }
}

impl Group {
    pub(super) fn build(
        pipeline: Transform,
        rules: Vec<usize>,
        source: &RuleInput<'_>,
        mode: GroupMode<'_>,
        layout: &mut super::facts::Layout,
    ) -> Result<(Self, Option<Self>), MatcherError> {
        let (parsed, rule_meta) = (source.parsed, source.rules);
        let subscriptions = Subscriptions::collect(&rules, source);
        let literal_only = subscriptions.literal_only;
        let covers_all_rules = rules.len() == source.rules.len();
        // The merged view contains every rule once. An existing dictionary
        // with the same subscribers may already own its index and targets.
        let reuse = match mode {
            GroupMode::Identity(groups) => groups
                .iter()
                .find(|g| g.rules.len() == rules.len() && !g.targets.is_empty() && !g.ascii_folded),
            _ => None,
        };
        // Only self-contained groups may settle their rules locally.
        let has_companion = matches!(mode, GroupMode::Shared { .. });
        let local = !has_companion && !literal_only;
        let direct = matches!(source.plan, EvaluationPlan::Direct);
        let general = matches!(source.plan, EvaluationPlan::General);
        let joint = matches!(source.plan, EvaluationPlan::JointFold(_));
        let scoped = joint && pipeline == Transform::NORMALIZE && crate::views::NORMALIZE_NONEMPTY;
        let mut masks = if local && (direct || general || scoped) {
            RuleMasks::build(&rules, rule_meta, &subscriptions, direct, scoped)
        } else {
            None
        };
        let mut anchors = if local && general {
            AnchorPlan::build(rules.len(), &subscriptions)
        } else {
            None
        };
        let one_posting_per_segment = subscriptions.one_posting_per_segment();
        let Subscriptions {
            mut segments,
            postings: by_literal,
            distinct,
            direct_count,
            ..
        } = subscriptions;
        // A local anchor plan settles counts, vetoes and positions itself.
        // Direct-hit shortcuts and joined views still read shared targets.
        let remap = matches!(mode, GroupMode::Remap);
        debug_assert!(!remap || (joint && pipeline == Transform::NORMALIZE));
        let direct_majority = !joint && !literal_only && direct_count > rules.len() / 2;
        let build_targets = !literal_only
            && reuse.is_none()
            && (anchors.is_none()
                || direct_majority
                || matches!(mode, GroupMode::Identity(_) | GroupMode::Remap));
        if build_targets || literal_only {
            layout.prepare();
        }
        let mut literals = Vec::with_capacity(distinct);
        // Only literal groups retain postings. Expression plans borrow the
        // sorted buckets directly, including duplicate subscriptions.
        let posting_count = by_literal.len();
        let mut subscribers = Vec::with_capacity(if literal_only { posting_count } else { 0 });
        // Keep one local rule word per spelling for short alternatives.
        // Ordinary postings resolve global indices once at build time.
        let masked_literals = literal_only
            && !has_companion
            && source.rules.len() > 1
            && rules.len() <= 64
            && distinct <= super::input::MAX_TABLE_POSTINGS
            && posting_count > rules.len()
            && matches!(pipeline, Transform::NONE | Transform::NORMALIZE)
            && matches!(source.plan, EvaluationPlan::Literals);
        let mut literal_masks = Vec::with_capacity(if masked_literals { distinct } else { 0 });
        let mut posting_offsets = Vec::new();
        if literal_only && distinct != posting_count {
            posting_offsets.reserve_exact(distinct + 1);
            posting_offsets.push(0);
        }
        let mut route_limits = super::dispatch::RouteLimits::default();
        let mut evidence = Vec::with_capacity(if build_targets { distinct } else { 0 });
        for chunk in by_literal.chunk_by(|a, b| a.0 == b.0) {
            if build_targets {
                let targets = layout.targets(chunk, &mut segments, &rules, source);
                if !remap {
                    route_limits.register(literals.len(), chunk.len(), &targets);
                }
                evidence.push(targets);
            }
            literals.push(chunk[0].0);
            if literal_only {
                if masked_literals {
                    literal_masks.push(
                        chunk
                            .iter()
                            .fold(0_u64, |mask, (_, sub)| mask | (1 << sub.target())),
                    );
                }
                subscribers.extend(chunk.iter().map(|&(_, sub)| {
                    let ordinal = rules[sub.target()];
                    super::LiteralSubscriber {
                        ordinal: u32::try_from(ordinal).expect("unique rule IDs"),
                        id: rule_meta[ordinal].id(),
                    }
                }));
            }
            if !posting_offsets.is_empty() {
                posting_offsets.push(subscribers.len());
            }
        }
        let distinct_conditions = segments.iter().filter(|s| !s.duplicate).count();
        // A literal-only group already proved every alternative unconditional.
        let unguarded = literal_only
            || by_literal
                .iter()
                .all(|(_, sub)| sub.guard() == UNCONDITIONAL);
        const GUARDED_FANOUT: usize = 8;
        let guarded_rules = (!joint
            && build_targets
            && literals.len() == 1
            && segments.len() == rules.len()
            && posting_count >= GUARDED_FANOUT
            && !unguarded
            && segments
                .iter()
                .all(|segment| segment.threshold == 1 && !segment.negative))
        .then(|| {
            let mut guards = vec![0; rules.len()];
            for &(_, subscriber) in &by_literal {
                guards[segments[subscriber.target()].local_rule.0] |= subscriber.guard();
            }
            guards
        });
        let uncounted = !literal_only && segments.iter().all(|s| s.threshold == 1);
        // A stable, entirely non-ASCII spelling cannot consume an ASCII
        // replacement. A guard can still observe its first or last scalar.
        // Check both edges in a standalone normalized view. A joint scan
        // already checks raw guards against the original source.
        let check_edges = !unguarded
            && !joint
            && !has_companion
            && pipeline == Transform::NORMALIZE
            && covers_all_rules;
        let normalization_barriers = pipeline.contains(Transform::NORMALIZE)
            && crate::views::NORMALIZE_NONEMPTY
            && (unguarded
                || check_edges
                || (joint
                    && pipeline == Transform::NORMALIZE
                    && evidence.iter().all(|row| {
                        row.iter().all(|target| {
                            target.guard == UNCONDITIONAL || target.scope == super::Scope::Raw
                        })
                    })))
            && literals.iter().all(|word| {
                !word.bytes().any(|b| b.is_ascii())
                    && !crate::views::may_change(word, Transform::NORMALIZE.bits())
            });
        // A stable key cannot contain an edited source scalar. If its
        // ASCII bytes are all letters or digits, a nonempty replacement
        // consisting only of ASCII separators cannot participate either.
        // ASCII case still needs folding and a guard could see a new edge.
        let separators_inert = scoped
            && !remap
            && unguarded
            && !normalization_barriers
            && NORMALIZE_ASCII_FOLD_SAFE
            && literals.iter().all(|word| {
                word.bytes()
                    .all(|b| !b.is_ascii() || b.is_ascii_alphanumeric())
                    && !crate::views::may_change(word, Transform::NORMALIZE.bits())
            });
        drop(by_literal);
        drop(segments);
        // The identity plan may have the same expression dictionary as
        // the ordinary view. Keep its local masks and anchors independent.
        let (dictionary, ascii_folded) = if let Some(group) = reuse {
            debug_assert!(pipeline == Transform::NONE && !group.ascii_folded && !literal_only);
            debug_assert!(group.rules.iter().map(|r| r.0).eq(rules.iter().copied()));
            (Arc::clone(&group.dictionary), false)
        } else {
            // Threshold-one alternatives take independent minima. For larger
            // thresholds, end order must hold across all alternatives.
            let independent = build_targets
                && matches!(mode, GroupMode::Ordinary)
                && anchors.is_none()
                && (joint || matches!(pipeline, Transform::NONE | Transform::NORMALIZE))
                && !matches!(source.plan, EvaluationPlan::SingleVeto(_))
                && rules.iter().all(|&id| {
                    parsed[id]
                        .iter()
                        .all(|s| s.threshold == 1 || s.alternatives.len() == 1)
                });
            let IndexedPatterns {
                index,
                ascii_folded,
                normalized,
                raw_words,
                targets: evidence,
            } = if remap {
                remap_keys(&literals, evidence, masks.as_mut())?
            } else {
                let (index, ascii_folded) = if independent
                    && let Some(index) = Index::independent_prefix(
                        &literals,
                        if joint {
                            PrefixPlan::Joint {
                                stable: normalization_barriers && pipeline == Transform::NORMALIZE,
                            }
                        } else {
                            PrefixPlan::Standalone {
                                batch: pipeline == Transform::NONE
                                    && !direct_majority
                                    && covers_all_rules,
                            }
                        },
                    ) {
                    (index, false)
                } else {
                    build_index(pipeline, &literals, &rules, source, literal_only)?
                };
                // A stable raw key survives normalization unchanged. Only
                // admit its exact source spelling during the direct scalar
                // walk, projecting the tail at any relevant substitution.
                let normalized = if scoped {
                    let shared = crate::search::Normalized::shared(&index, false);
                    if shared.is_none()
                        && !ascii_folded
                        && literals.iter().any(|word| !word.is_ascii())
                    {
                        crate::search::Normalized::build_stable(&literals)
                    } else {
                        shared
                    }
                } else if (matches!(source.plan, EvaluationPlan::Literals)
                    || (!joint && (masks.is_some() || independent) && covers_all_rules))
                    && literals.len() > 1
                    && pipeline == Transform::NORMALIZE
                    && !ascii_folded
                    && literals.iter().any(|word| !word.is_ascii())
                    && crate::views::NORMALIZE_NONEMPTY
                {
                    // In a single normalized view equal-width aliases preserve
                    // source spans. Counted rules also preserve occurrence order.
                    // Guarded hits read the normalized edges of adjacent scalars.
                    crate::search::Normalized::shared(&index, true)
                        .or_else(|| crate::search::Normalized::build(&literals))
                } else {
                    None
                };
                IndexedPatterns {
                    index,
                    ascii_folded,
                    normalized,
                    raw_words: Box::default(),
                    targets: evidence,
                }
            };
            if let Some(plan) = &mut masks {
                // A fixed spelling gives every accepted occurrence of
                // one fact the same width. A guard may delay its first
                // occurrence relative to other facts for that spelling.
                plan.direct_positions = !joint
                    && covers_all_rules
                    && uncounted
                    && evidence.len() == literals.len()
                    && evidence.len() <= 64
                    && if unguarded {
                        evidence
                            .iter()
                            .enumerate()
                            .all(|(p, row)| row.len() == 1 && row[0].fact == p)
                    } else {
                        one_posting_per_segment
                            && evidence
                                .iter()
                                .all(|row| row.iter().all(|target| target.fact < 64))
                    };
            }
            let dictionary = Arc::new(Dictionary {
                early_witness: rules.iter().any(|&i| !rule_meta[i].has_negative),
                rules: rules.into_iter().map(super::RuleIndex).collect(),
                targets: evidence,
                quads: if independent {
                    crate::search::Quads::build(&literals, ascii_folded)
                } else {
                    None
                },
                raw_words,
                folded_starts: if ascii_folded && literal_only && index.unfiltered_dfa().is_some() {
                    crate::search::FoldedStarts::build(&literals)
                } else {
                    None
                },
                starts: if normalized.is_some()
                    && matches!(source.plan, EvaluationPlan::Literals)
                    && !joint
                    && pipeline == Transform::NORMALIZE
                    && crate::views::NORMALIZE_NONEMPTY
                {
                    crate::search::Impact::starts(&literals)
                } else {
                    None
                },
                normalized,
                distinct_conditions,
                unguarded,
                uncounted,
                literal_count: literals.len(),
                posting_count,
                index,
                posting_offsets: posting_offsets.into_boxed_slice(),
                literal_masks: literal_masks.into_boxed_slice(),
                subscribers,
                route_limits,
                guarded_rules,
            });
            (dictionary, ascii_folded)
        };
        // Folded scanners may match without the exact literal bytes.
        if !ascii_folded && let Some(plan) = &mut anchors {
            plan.build_checks(&literals);
        }
        let tagged = if scoped && (ascii_folded || dictionary.raw_words.is_empty()) {
            masks.take().map(|masks| {
                let mut raw = 0;
                for (bit, id) in dictionary.rules.iter().enumerate() {
                    if rule_meta[id.0].transform == Transform::NONE {
                        raw |= 1u64 << bit;
                    }
                }
                Arc::new(super::masked::TaggedMasks { masks, raw })
            })
        } else {
            None
        };
        // Non-folded remapped groups need projected source checks.
        let masks = if joint { None } else { masks.map(Arc::new) };
        let anchors = anchors.map(Arc::new);
        let bind = |pipeline, dictionary: Arc<Dictionary>| {
            debug_assert!(
                !ascii_folded || (pipeline == Transform::NORMALIZE && NORMALIZE_ASCII_FOLD_SAFE)
            );
            let plan = if literal_only {
                let allow_source_prefix = !has_companion
                    && matches!(source.plan, EvaluationPlan::Literals)
                    && normalization_barriers;
                GroupPlan::for_literals(pipeline, &literals, &dictionary, allow_source_prefix)
            } else if let Some(tagged) = &tagged {
                GroupPlan::Tagged(Arc::clone(tagged))
            } else {
                GroupPlan::Expressions {
                    direct_majority,
                    masks: masks.clone(),
                    anchors: anchors.clone(),
                }
            };
            Self {
                pipeline,
                has_companion,
                ascii_folded,
                // A raw prefix can also prove a direct hit when every
                // scalar in the indexed words survives all stages.
                stable_terms: direct_majority
                    && (!ascii_folded || (unguarded && masks.is_some()))
                    && pipeline != Transform::NONE
                    && !pipeline.spaced()
                    && literals
                        .iter()
                        .all(|word| !crate::views::may_change(word, pipeline.bits())),
                // On the source, a folded hit proves its transformed spelling
                // only if the key itself survives normalization. Remapping
                // already rejects every unstable transformed subscriber.
                source_witness: joint
                    && ascii_folded
                    && dictionary.early_witness
                    && crate::views::NORMALIZE_NONEMPTY
                    && (remap
                        || literals
                            .iter()
                            .all(|word| !crate::views::may_change(word, pipeline.bits()))),
                prefer_byte_scan: literal_only
                    && pipeline == Transform::NORMALIZE
                    && dictionary.normalized.is_some()
                    && dictionary.index.prefer_byte_scan(&literals),
                requires_non_ascii: joint
                    && NORMALIZE_ASCII_FOLD_SAFE
                    && pipeline == Transform::NORMALIZE
                    && dictionary
                        .rules
                        .iter()
                        .all(|id| source.requires_non_ascii(id.0)),
                normalization_check: normalization_barriers.then(|| {
                    if check_edges {
                        crate::views::NON_ASCII_OR_EDGE_FOLD
                    } else {
                        pipeline.non_ascii_changes()
                    }
                }),
                separators_inert,
                emoji_inert: unguarded && crate::views::emoji_inert(pipeline, &literals),
                plan,
                dictionary,
            }
        };
        let paired = match mode {
            GroupMode::Shared { pair: Some(other) } => Some(bind(other, Arc::clone(&dictionary))),
            _ => None,
        };
        Ok((bind(pipeline, dictionary), paired))
    }
}

impl GroupPlan {
    // Companions can share a dictionary but use different scanners.
    fn for_literals(
        pipeline: Transform,
        literals: &[&str],
        dictionary: &Dictionary,
        allow_source_prefix: bool,
    ) -> Self {
        if let [word] = literals {
            let token = if pipeline == Transform::ROMANIZE {
                crate::views::RomanizedToken::build(word)
            } else {
                None
            };
            return Self::SingleLiteral(token);
        }
        if let Some(plan) = crate::views::Shift::build(pipeline, literals) {
            return Self::Shift(plan);
        }
        if (pipeline == Transform::DELETE
            || (pipeline == Transform::NORMALIZE && NORMALIZE_ASCII_FOLD_SAFE))
            && dictionary.index.dfa().is_some()
            && literals.iter().all(|word| word.is_ascii())
        {
            return Self::Stream;
        }
        // A selective start filter can already skip to a small suffix
        // and finish there without a document preflight.
        if allow_source_prefix
            && pipeline == Transform::NORMALIZE
            && dictionary
                .starts
                .as_ref()
                .is_none_or(|probe| probe.clustered)
            && let Some(Index::Prefix(prefix)) =
                Index::independent_prefix(literals, PrefixPlan::Literal)
        {
            return Self::SourcePrefix(Arc::from(prefix));
        }
        Self::Literals(if pipeline == Transform::ROMANIZE {
            crate::views::RomanizedTokens::build(literals)
        } else {
            None
        })
    }
}

fn build_index(
    pipeline: Transform,
    literals: &[&str],
    rules: &[usize],
    source: &RuleInput<'_>,
    literal_only: bool,
) -> Result<(Index, bool), MatcherError> {
    let probe = literal_only && literals.len() == 1 && pipeline != Transform::NONE;
    if pipeline == Transform::NORMALIZE
        && (matches!(source.plan, EvaluationPlan::JointFold(_))
            || rules
                .iter()
                .all(|&id| source.rules[id].transform == Transform::NORMALIZE))
    {
        normalized_index(literals, probe)
    } else {
        Ok((Index::build(literals, probe)?, false))
    }
}

fn normalized_index(literals: &[&str], probe: bool) -> Result<(Index, bool), MatcherError> {
    if NORMALIZE_ASCII_FOLD_SAFE && let Some(index) = Index::build_ascii_folded(literals)? {
        return Ok((index, true));
    }
    Ok((Index::build(literals, probe)?, false))
}

struct IndexedPatterns {
    index: Index,
    ascii_folded: bool,
    normalized: Option<Box<crate::search::Normalized>>,
    raw_words: Box<[Option<Box<str>>]>,
    targets: Vec<Items<Evidence>>,
}

// A remapped index assigns new pattern numbers. Keep the evidence, raw
// spellings and optional masks in that same order, even for equal keys.
fn remap_keys(
    literals: &[&str],
    mut evidence: Vec<Items<Evidence>>,
    masks: Option<&mut RuleMasks>,
) -> Result<IndexedPatterns, MatcherError> {
    debug_assert_eq!(literals.len(), evidence.len());
    // Keep every posting row under its original fact. Two raw
    // words with the same normalized key still need independent
    // verification, counts and guards.
    let mut rows = Vec::with_capacity(literals.len());
    for (&word, targets) in literals.iter().zip(evidence.drain(..)) {
        let key = Transform::NORMALIZE.apply(word);
        let raw = (key != word).then(|| Box::<str>::from(word));
        if raw.is_some() && targets.iter().any(|t| t.scope != super::Scope::Raw) {
            // Never fold the parser's output twice.
            return Err(MatcherError::AutomatonBuild {
                reason: "transformed keys are not stable".into(),
            });
        }
        rows.push((key, raw, targets, rows.len()));
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    // Normalization can merge otherwise independent spellings.
    // Bound the number of source checks per terminal as well.
    if rows
        .chunk_by(|a, b| a.0 == b.0)
        .any(|bucket| bucket.len() >= super::SHARED_FACT_FANOUT)
    {
        return Err(MatcherError::AutomatonBuild {
            reason: "too many spellings for one normalized key".into(),
        });
    }
    let keys: Vec<_> = rows.iter().map(|x| x.0.as_ref()).collect();
    let (index, folded) = if !keys[0].as_bytes()[0].is_ascii()
        && let Some(dfa) = Index::small_dense(&keys)
    {
        (dfa, false)
    } else {
        normalized_index(&keys, false)?
    };
    // Keys are sorted. Use the median initial so that adding
    // a few ASCII spellings keeps the scalar plan available.
    let normalized = if !folded && !keys[keys.len() / 2].as_bytes()[0].is_ascii() {
        crate::search::Normalized::build(&keys)
    } else {
        None
    };
    if let Some(masks) = masks {
        masks.reorder(rows.iter().map(|row| row.3));
    }
    let raw_words = rows
        .into_iter()
        .map(|(key, raw, targets, _)| {
            // Direct input labels do not leave a normalized
            // substring to compare with a stable raw spelling.
            let raw = raw.or_else(|| {
                (normalized.is_some() && targets.iter().any(|t| t.scope == super::Scope::Raw))
                    .then(|| Box::<str>::from(key.as_ref()))
            });
            evidence.push(targets);
            raw
        })
        .collect();
    Ok(IndexedPatterns {
        index,
        ascii_folded: folded,
        normalized,
        raw_words,
        targets: evidence,
    })
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/group.rs"]
mod tests;
