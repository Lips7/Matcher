//! Fixed 2.0 execution plan: exact terminal views and one shared byte index.

use std::{borrow::Cow, cell::UnsafeCell, collections::HashSet};

use daachorse::{DoubleArrayAhoCorasick, DoubleArrayAhoCorasickBuilder, Match, MatchKind};

#[cfg(feature = "_fixed_plan")]
use super::{
    PositionedMatch,
    origin::TextView,
    positioned::{PositionSearch, PositionedHit},
};
use super::{
    error::MatcherError,
    pattern::{DIRECT_ENCODED_BIT, PatternEntry, PatternIndex, decode_direct},
    rule::RuleSet,
    search::check_word_boundary,
    state::{SIMPLE_MATCH_STATE, ScanContext, ScanGuard, ScanState, SimpleMatchState},
};
use crate::process::{
    ProcessType,
    step::{TransformFilter, TransformStep, get_transform_step},
};

#[thread_local]
static COMPANION_STATE: UnsafeCell<SimpleMatchState> = UnsafeCell::new(SimpleMatchState::new());

enum ScanText<'a> {
    Slice(&'a str),
    Stream(TransformFilter<'a>),
}

#[derive(Clone, Default)]
struct View {
    children: Vec<(ProcessType, usize)>,
    step: Option<&'static TransformStep>,
    primary_mask: u64,
    companion_mask: u64,
}

#[derive(Clone)]
pub(super) struct FixedPlan {
    views: Vec<View>,
    has_companions: bool,
    index: DoubleArrayAhoCorasick<u32>,
    patterns: PatternIndex,
}

impl FixedPlan {
    pub(super) fn compile(
        types: &HashSet<ProcessType>,
        indices: &[u8; 128],
        words: &[Cow<'_, str>],
        entries: Vec<Vec<PatternEntry>>,
        rules: &RuleSet,
    ) -> Result<Self, MatcherError> {
        let mut views = vec![View::default()];
        let mut has_companions = false;
        for &process_type in types {
            let mask = 1u64 << indices[process_type.bits() as usize];
            let primary = insert_view(&mut views, process_type);
            views[primary].primary_mask |= mask;
            if process_type.contains(ProcessType::Delete) {
                has_companions = true;
                let companion = insert_view(&mut views, process_type - ProcessType::Delete);
                views[companion].companion_mask |= mask;
            }
        }
        let patterns = PatternIndex::new(entries);
        let values = patterns.build_value_map(rules.rule_info());
        let index = DoubleArrayAhoCorasickBuilder::new()
            .match_kind(MatchKind::Standard)
            .build_with_values(words.iter().map(Cow::as_ref).zip(values))
            .map_err(MatcherError::automaton_build)?;
        Ok(Self {
            views,
            has_companions,
            index,
            patterns,
        })
    }

    pub(super) fn has_simple_literals(&self, rules: &RuleSet) -> bool {
        self.views.len() == 1
            && self.patterns.all_single_and(rules.rule_info())
            && !self.patterns.has_boundary()
    }

    #[inline(always)]
    pub(super) fn is_match(&self, text: &str) -> bool {
        self.index.find_iter(text).next().is_some()
    }

    pub(super) fn heap_bytes(&self) -> usize {
        self.index.heap_bytes()
            + self.patterns.heap_bytes()
            + self.views.capacity() * size_of::<View>()
            + self
                .views
                .iter()
                .map(|view| view.children.capacity() * size_of::<(ProcessType, usize)>())
                .sum::<usize>()
    }

    /// Reports matched rule indices and returns whether the visitor stopped.
    /// Early search can finish scanning as soon as a rule without NOT is
    /// proven.
    pub(super) fn visit_matches(
        &self,
        rules: &RuleSet,
        text: &str,
        exit_early: bool,
        mut visit: impl FnMut(usize) -> bool,
    ) -> bool {
        let _guard = ScanGuard::acquire();
        // SAFETY: both workspaces are thread-local and the guard excludes
        // reentrant queries until the workspaces and visitor are finished.
        let primary = unsafe { &mut *SIMPLE_MATCH_STATE.get() };
        primary.prepare(rules.len());
        let primary = primary.as_scan_state();
        let companion = self.has_companions.then(|| {
            // SAFETY: the same guard excludes reentrant access to this
            // workspace.
            let companion = unsafe { &mut *COMPANION_STATE.get() };
            companion.prepare(rules.len());
            companion.as_scan_state()
        });
        let mut state = ViewSearch { primary, companion };

        let mut witnessed = None;
        let stream_leaves =
            cfg!(feature = "_adaptive_plan") && exit_early && !self.patterns.has_boundary();
        self.walk_views(0, text, stream_leaves, &mut |view, text| {
            let hit = match text {
                ScanText::Slice(text) => state.scan(
                    rules,
                    &self.patterns,
                    view,
                    text.as_bytes(),
                    exit_early,
                    self.index.find_overlapping_iter(text),
                ),
                ScanText::Stream(iter) => state.scan(
                    rules,
                    &self.patterns,
                    view,
                    &[],
                    exit_early,
                    self.index.find_overlapping_iter_from_iter(iter),
                ),
            };
            witnessed = hit;
            hit.is_some()
        });

        if let Some(idx) = witnessed {
            return visit(idx);
        }
        state.visit_satisfied(visit)
    }

    #[cfg(feature = "_fixed_plan")]
    pub(super) fn find_first_match<'a>(
        &self,
        rules: &'a RuleSet,
        text: &str,
    ) -> Option<PositionedMatch<'a>> {
        let _guard = ScanGuard::acquire();
        let mut search = PositionSearch::default();
        self.walk_positioned(0, TextView::original(text), &mut |view, text| {
            for hit in self.index.find_overlapping_iter(text.text) {
                let (start, end) = (hit.start(), hit.end());
                let mut record = |pt: u8, boundary, kind, segment, rule| {
                    let bit = 1u64 << pt;
                    if (view.primary_mask | view.companion_mask) & bit != 0
                        && (boundary == 0
                            || check_word_boundary(text.text.as_bytes(), start, end, boundary))
                    {
                        search.record(
                            rules,
                            PositionedHit {
                                rule,
                                companion: view.companion_mask & bit != 0,
                                kind,
                                segment,
                                start,
                                end,
                            },
                            text,
                        );
                    }
                };
                let raw = hit.value();
                if raw & DIRECT_ENCODED_BIT != 0 {
                    let (pt, boundary, kind, segment, rule) = decode_direct(raw);
                    record(pt, boundary, kind, segment, rule);
                } else {
                    for entry in self.patterns.dispatch_indirect(raw) {
                        record(
                            entry.process_type_index,
                            entry.boundary,
                            entry.kind,
                            entry.offset as usize,
                            entry.rule_idx as usize,
                        );
                    }
                }
            }
        });
        search.finish(rules)
    }

    #[cfg(feature = "_fixed_plan")]
    fn walk_positioned(
        &self,
        node: usize,
        text: TextView<'_>,
        visit: &mut impl FnMut(&View, TextView<'_>),
    ) {
        if text.text.is_empty() {
            return;
        }
        let view = &self.views[node];
        if view.primary_mask | view.companion_mask != 0 {
            visit(view, text);
        }
        for &(_, child) in &view.children {
            let step = self.views[child].step.expect("non-root view has a step");
            let changed = text.apply(step);
            self.walk_positioned(
                child,
                changed.as_ref().map_or(text, |value| value.view()),
                visit,
            );
        }
    }

    fn walk_views(
        &self,
        node: usize,
        text: &str,
        stream_leaves: bool,
        visit: &mut impl FnMut(&View, ScanText<'_>) -> bool,
    ) -> bool {
        let view = &self.views[node];
        if text.is_empty() {
            return false;
        }
        if (view.primary_mask | view.companion_mask != 0) && visit(view, ScanText::Slice(text)) {
            return true;
        }
        if view.children.is_empty() {
            return false;
        }
        let mut ascii = None;
        for &(_, child) in &view.children {
            let step = self.views[child].step.expect("non-root view has a step");
            if stream_leaves
                && self.views[child].children.is_empty()
                && let Some(iter) = step.filter_bytes(text)
            {
                if visit(&self.views[child], ScanText::Stream(iter)) {
                    return true;
                }
                continue;
            }
            let density = if *ascii.get_or_insert_with(|| text.is_ascii()) {
                1.0
            } else {
                0.5
            };
            let changed = step.apply(text, density);
            let output = changed.as_ref().map_or(text, |(output, _)| output.as_str());
            if self.walk_views(child, output, stream_leaves, visit) {
                return true;
            }
        }
        false
    }
}

fn insert_view(views: &mut Vec<View>, process_type: ProcessType) -> usize {
    let mut node = 0;
    for step in (process_type - ProcessType::None).iter() {
        node = if let Some(&(_, child)) = views[node].children.iter().find(|(bit, _)| *bit == step)
        {
            child
        } else {
            let child = views.len();
            views.push(View {
                step: Some(get_transform_step(step)),
                ..View::default()
            });
            views[node].children.push((step, child));
            child
        };
    }
    node
}

struct ViewSearch<'a> {
    primary: ScanState<'a>,
    companion: Option<ScanState<'a>>,
}

impl<'a> ViewSearch<'a> {
    #[inline(always)]
    fn lane(&mut self, view: &View, process_type: u8) -> Option<&mut ScanState<'a>> {
        let bit = 1u64 << process_type;
        if view.primary_mask & bit != 0 {
            Some(&mut self.primary)
        } else if view.companion_mask & bit != 0 {
            self.companion.as_mut()
        } else {
            None
        }
    }

    #[inline(always)]
    fn scan(
        &mut self,
        rules: &RuleSet,
        patterns: &PatternIndex,
        view: &View,
        bytes: &[u8],
        exit_early: bool,
        hits: impl Iterator<Item = Match<u32>>,
    ) -> Option<usize> {
        let ctx = ScanContext {
            text_index: 0,
            process_type_mask: view.primary_mask | view.companion_mask,
            num_variants: 1,
            exit_early,
            char_density: 0.0,
        };
        for hit in hits {
            let raw = hit.value();
            if raw & DIRECT_ENCODED_BIT != 0 {
                let (pt, boundary, kind, offset, idx) = decode_direct(raw);
                if let Some(lane) = self.lane(view, pt)
                    && (boundary == 0
                        || check_word_boundary(bytes, hit.start(), hit.end(), boundary))
                    && rules.eval_direct_hit(idx, kind, offset, ctx, lane)
                {
                    return Some(idx);
                }
            } else {
                for entry in patterns.dispatch_indirect(raw) {
                    let idx = entry.rule_idx as usize;
                    if let Some(lane) = self.lane(view, entry.process_type_index)
                        && (entry.boundary == 0
                            || check_word_boundary(bytes, hit.start(), hit.end(), entry.boundary))
                        && rules.eval_hit(idx, entry.kind, entry.offset as usize, ctx, lane)
                    {
                        return Some(idx);
                    }
                }
            }
        }
        None
    }

    fn visit_satisfied(&self, mut visit: impl FnMut(usize) -> bool) -> bool {
        let primary = &self.primary;
        if let Some(companion) = &self.companion {
            primary.touched_indices().iter().copied().any(|idx| {
                primary.rule_is_satisfied(idx) && !companion.rule_is_vetoed(idx) && visit(idx)
            }) || companion.touched_indices().iter().copied().any(|idx| {
                companion.rule_is_satisfied(idx)
                    && !primary.rule_is_vetoed(idx)
                    && !primary.rule_is_satisfied(idx)
                    && visit(idx)
            })
        } else {
            primary
                .touched_indices()
                .iter()
                .copied()
                .any(|idx| primary.rule_is_satisfied(idx) && visit(idx))
        }
    }
}
