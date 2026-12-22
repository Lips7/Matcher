mod prefix;
mod split;

use prefix::PrefixIndex;
use split::SplitIndex;

use super::{Compiled, EvaluationPlan, ExistencePlan, RuleSpec, RuleStore};
use crate::{MatcherError, RuleId, RuleKind, search::Index, views::Transform};

pub(crate) enum PlainIndex {
    Split(Box<SplitIndex>),
    Prefix(Box<PrefixIndex>),
    Search {
        index: Box<Index>,
        ascii: Option<Box<Index>>,
        early: Option<Box<crate::search::EarlyIndex>>,
    },
}

pub(crate) struct PackedRules {
    pub(crate) scan: PlainIndex,
    text: String,
    ids: Vec<RuleId>,
    pub(super) by_id: Box<[u32]>,
    literals: Vec<u64>,
    ends: Vec<u32>,
}

impl PackedRules {
    fn text_bytes(specs: &[RuleSpec<'_>]) -> Option<u32> {
        specs.iter().try_fold(0u32, |total, spec| {
            total.checked_add(u32::try_from(spec.text.len()).ok()?)
        })
    }

    fn new(specs: &mut [RuleSpec<'_>], bytes: u32) -> Result<Self, MatcherError> {
        let mut literals: Vec<_> = specs.iter().map(|s| s.text.as_ref()).collect();
        let scan = if let Some(prefix) = PrefixIndex::build(&literals) {
            PlainIndex::Prefix(prefix)
        } else if let Some(split) = SplitIndex::build(&literals) {
            PlainIndex::Split(split)
        } else {
            let (mut index, seed) = Index::build_plain(&mut literals)?;
            index.prepare_first(&literals);
            let ascii = index.ascii_lanes(&literals);
            let early = crate::search::EarlyIndex::build(&index, &literals, seed);
            specs.swap(0, seed);
            PlainIndex::Search {
                early,
                index: Box::new(index),
                ascii,
            }
        };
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
        Ok(Self {
            scan,
            by_id: by_id.into_boxed_slice(),
            text,
            ids,
            literals,
            ends,
        })
    }

    pub(crate) fn batch_dfa(&self) -> Option<crate::search::BatchDfa<'_>> {
        match &self.scan {
            PlainIndex::Prefix(_) => None,
            PlainIndex::Split(s) => s.joined.as_ref()?.batch_dfa(),
            PlainIndex::Search { index, .. } => index.batch_dfa(),
        }
    }

    pub(crate) fn is_match(&self, text: &str) -> bool {
        match &self.scan {
            PlainIndex::Split(s) => s.is_match(self, text),
            PlainIndex::Prefix(prefix) => prefix.first(self, text).is_some(),
            PlainIndex::Search { index, early, .. } => early
                .as_ref()
                .map_or_else(|| index.is_match(text), |i| i.any(index, text).is_some()),
        }
    }

    fn range(&self, id: usize) -> std::ops::Range<usize> {
        let start = if id == 0 { 0 } else { self.ends[id - 1] };
        start as usize..self.ends[id] as usize
    }

    pub(crate) fn len(&self) -> usize {
        self.ids.len()
    }

    #[cfg(feature = "diagnostics")]
    pub(super) fn heap_bytes(&self) -> usize {
        let scan = match &self.scan {
            PlainIndex::Split(s) => s.heap_bytes(),
            PlainIndex::Prefix(prefix) => prefix.heap_bytes(),
            PlainIndex::Search {
                index,
                ascii,
                early,
            } => {
                size_of::<Index>()
                    + early.as_ref().map_or(0, |i| i.heap_bytes())
                    + index.heap_bytes()
                    + ascii
                        .as_ref()
                        .map_or(0, |i| size_of::<Index>() + i.heap_bytes())
            }
        };
        scan + size_of_val(&*self.by_id)
            + self.text.capacity()
            + self.literals.capacity() * size_of::<u64>()
            + (self.ids.capacity() + self.ends.capacity()) * size_of::<u32>()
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
            text: &self.text[self.range(index)],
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
    let packed = PackedRules::new(specs, bytes)?;
    Ok(Some(Compiled {
        rules: RuleStore::Plain(packed),
        input: super::InputPlan::Separate,
        groups: Vec::new(),
        existence_plan: ExistencePlan::OriginalLiteral,
        has_shared_facts: false,
        evaluation_plan: EvaluationPlan::Literals,
        shared_prefixes: Default::default(),
    }))
}

#[cfg(test)]
#[path = "../../tests/unit/compiler/plain.rs"]
mod tests;
