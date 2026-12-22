use std::borrow::Cow;

use super::{Projected, TextBuffer, Transform, mapping::change_mask};

const FLAG_SLOTS: usize = Transform::MASK.ilog2() as usize + 1;

impl Transform {
    // Only skip stages preceding the first change. Its output may activate
    // later stages.
    pub(crate) fn active_suffix(self, mask: u16) -> Self {
        let mut suffix = self;
        for stage in self.enabled() {
            if stage.flag.bits() & mask != 0 {
                break;
            }
            suffix = suffix.without(stage.flag);
        }
        suffix
    }

    pub(crate) fn shareable_first_stage(self) -> Option<Self> {
        let first = self.enabled().next()?;
        // A dependent mapping cannot be shared with the ordinary stage.
        (!first.depends_on_context(self)).then_some(first.flag)
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct SharedPrefixes {
    first: Transform,
    common: [Transform; FLAG_SLOTS],
}

fn common_prefix(a: Transform, b: Transform) -> Transform {
    a.enabled()
        .zip(b.enabled())
        .take_while(|(a, b)| a.flag == b.flag)
        .fold(Transform::NONE, |prefix, (stage, _)| prefix | stage.flag)
}

impl SharedPrefixes {
    pub(crate) fn new(pipelines: impl Iterator<Item = Transform>) -> Self {
        let mut seen = Transform::NONE;
        let mut shared = Transform::NONE;
        let mut common = [Transform::NONE; FLAG_SLOTS];
        for pipeline in pipelines {
            let Some(first) = pipeline.shareable_first_stage() else {
                continue;
            };
            let pipeline = if pipeline.has_contextual_stages() {
                first
            } else {
                pipeline
            };
            let index = first.bits().trailing_zeros() as usize;
            common[index] = if seen.contains(first) {
                common_prefix(common[index], pipeline)
            } else {
                pipeline
            };
            shared |= seen & first;
            seen |= first;
        }
        Self {
            first: shared,
            common,
        }
    }

    pub(crate) fn is_empty(self) -> bool {
        self.first.is_empty()
    }

    pub(crate) fn source_mask(self, text: &str) -> Option<u16> {
        (!self.is_empty() && text.len() <= 64).then(|| change_mask(text))
    }

    pub(crate) fn project(self, text: &str) -> Option<(Transform, Projected<'_>)> {
        // Short inputs benefit from the existing per-group pruning.
        if text.len() < 128 {
            return None;
        }
        let first = self.first.enabled().next()?.flag;
        Some((first, first.projected(text)))
    }
}

pub(crate) struct SharedViews<'a> {
    source: &'a str,
    shared: SharedPrefixes,
    mask: u16,
    stages: [Option<Cow<'a, str>>; FLAG_SLOTS],
}

impl<'a> SharedViews<'a> {
    pub(crate) fn new(source: &'a str, shared: SharedPrefixes) -> Self {
        Self {
            source,
            shared,
            mask: shared.source_mask(source).unwrap_or(u16::MAX),
            stages: std::array::from_fn(|_| None),
        }
    }

    pub(crate) fn mask(&self) -> u16 {
        self.mask
    }

    pub(crate) fn apply(&mut self, pipeline: Transform, buffer: &mut TextBuffer) -> Cow<'_, str> {
        let pipeline = pipeline.active_suffix(self.mask);
        if pipeline == Transform::NONE {
            return Cow::Borrowed(self.source);
        }
        if pipeline.has_contextual_stages() {
            return pipeline.apply_with(self.source, buffer);
        }
        let first = pipeline.shareable_first_stage().expect("nonempty pipeline");
        let index = first.bits().trailing_zeros();
        if !self.shared.first.contains(first) {
            return pipeline.apply_with(self.source, buffer);
        }
        let common = self.shared.common[index as usize];
        // active_suffix can move a group into another first-stage bucket.
        // That bucket's common prefix is only usable when it is still an
        // ordered prefix of this group's remaining stages.
        if common_prefix(pipeline, common) != common {
            return pipeline.apply_with(self.source, buffer);
        }
        let prefix = self.stages[index as usize].get_or_insert_with(|| common.apply(self.source));
        pipeline.without(common).apply_with(prefix, buffer)
    }
}

#[cfg(test)]
#[path = "../../tests/unit/views/prefix.rs"]
mod tests;
