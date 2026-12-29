//! Reverse positive uses for proving a first range from its earliest term.
use super::{Group, GroupPlan, InputPlan, RuleInput, facts::Layout};
use crate::{RuleId, syntax::UNCONDITIONAL, views::Transform};

#[derive(Clone, Copy)]
pub(crate) enum Check {
    Complete,
    Repeat,
    Required,
    Veto,
}

pub(crate) struct Owner {
    pub id: RuleId,
    pub check: Check,
    offset: u32,
    length: u8,
}

pub(crate) enum Start {
    Negative,
    Unresolved,
    Unique(Owner),
}

pub(crate) struct Starts {
    pub actions: Box<[Start]>,
    words: Box<[u8]>,
}

impl Starts {
    pub(crate) fn word(&self, owner: &Owner) -> &[u8] {
        let at = owner.offset as usize;
        &self.words[at..at + usize::from(owner.length)]
    }

    pub(super) fn compile(
        source: &RuleInput<'_>,
        layout: &Layout,
        groups: &[Group],
        input: &InputPlan,
    ) -> Option<Box<Self>> {
        // Use the same dictionaries as the full scan. Raw and normalized
        // scopes can also contribute independently to the same lower bound.
        let groups = match input {
            InputPlan::Combined(one) => std::slice::from_ref(&**one),
            _ => groups,
        };
        // Keep existing constant-work and direct-hit shortcuts.
        if let [one] = groups
            && (one.literal_count() == 1
                || matches!(
                    one.plan,
                    GroupPlan::Expressions {
                        direct_majority: true,
                        ..
                    }
                ))
        {
            return None;
        }
        if !crate::views::NORMALIZE_NONEMPTY
            || source.rules.len() < 2
            || source
                .rules
                .iter()
                .any(|r| !matches!(r.transform, Transform::NONE | Transform::NORMALIZE))
            || groups.iter().any(|g| {
                !matches!(g.pipeline, Transform::NONE | Transform::NORMALIZE)
                    || g.targets.is_empty()
                    || g.index.max_pattern_len() > crate::search::MAX_OVERLAP_PATTERN
            })
        {
            return None;
        }
        Self::build(source, layout)
    }

    fn build(source: &RuleInput<'_>, layout: &Layout) -> Option<Box<Self>> {
        // Intern secondary spellings by fact. Each scope keeps its exact bytes.
        let facts = layout.terms.iter().copied().max()?.checked_add(1)?;
        let mut offsets = vec![None; facts];
        let mut words = Vec::new();
        let mut uses: Vec<_> = (0..facts).map(|_| Start::Negative).collect();
        for (rule, &terms) in source.rules.iter().zip(source.parsed) {
            // A conjunction can begin with a term other than its nominator.
            // A count can begin before its threshold has been reached.
            for (i, s) in terms[..rule.positive].iter().enumerate() {
                let slot = &mut uses[layout.terms[rule.term_start + i]];
                if !matches!(slot, Start::Negative) {
                    *slot = Start::Unresolved;
                    continue;
                }
                let (check, word) = if terms.len() == 1 && s.threshold == 1 {
                    (Check::Complete, "")
                } else if terms.len() == 1
                    && s.threshold == 2
                    && let [a] = &*s.alternatives
                    && a.guard == UNCONDITIONAL
                {
                    (Check::Repeat, a.literal.as_ref())
                } else if terms.len() == 2
                    && s.threshold == 1
                    && terms[1 - i].threshold == 1
                    && let [other] = &*terms[1 - i].alternatives
                    && other.guard == UNCONDITIONAL
                {
                    (
                        if terms[1 - i].negative {
                            Check::Veto
                        } else {
                            Check::Required
                        },
                        other.literal.as_ref(),
                    )
                } else {
                    *slot = Start::Unresolved;
                    continue;
                };
                let offset = if word.is_empty() {
                    0
                } else {
                    let other = if terms.len() == 1 { 0 } else { 1 - i };
                    let fact = layout.terms[rule.term_start + other];
                    let next = u32::try_from(words.len()).ok()?;
                    *offsets[fact].get_or_insert_with(|| {
                        words.extend_from_slice(word.as_bytes());
                        next
                    })
                };
                *slot = Start::Unique(Owner {
                    id: rule.id(),
                    check,
                    offset,
                    length: u8::try_from(word.len()).ok()?,
                });
            }
        }
        // A shared or unresolved start blocks all later candidates.
        // Prefer the general scan when more than one in four positive
        // uses would prevent this four-rule shortcut.
        let unique = uses
            .iter()
            .filter(|x| matches!(x, Start::Unique(_)))
            .count();
        let positives = source.rules.iter().map(|r| r.positive).sum::<usize>();
        if positives - unique > positives / 4 {
            return None;
        }
        Some(Box::new(Self {
            actions: uses.into_boxed_slice(),
            words: words.into_boxed_slice(),
        }))
    }
}
