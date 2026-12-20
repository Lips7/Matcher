//! Reuse the first stage of materialized views that share a pipeline prefix.

use std::borrow::Cow;

use super::{ProcessType, Projected, TextBuffer, mapping::change_mask};

impl ProcessType {
    // Only skip stages preceding the first change. Its output may activate
    // later stages.
    pub(crate) fn active_suffix(self, mask: u8) -> Self {
        let active = self.bits() & mask & !Self::NONE.bits();
        if active == 0 {
            return Self::NONE;
        }
        Self::from_bits_retain(self.bits() & (u8::MAX << active.trailing_zeros()))
    }

    pub(crate) fn first_stage(self) -> Option<Self> {
        (self - Self::NONE).iter().next()
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct SharedPrefixes(ProcessType);

impl SharedPrefixes {
    pub(crate) fn new(pipelines: impl Iterator<Item = ProcessType>) -> Self {
        let mut seen = ProcessType::empty();
        let mut shared = ProcessType::empty();
        for first in pipelines.filter_map(ProcessType::first_stage) {
            shared |= seen & first;
            seen |= first;
        }
        Self(shared)
    }

    pub(crate) fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn source_mask(self, text: &str) -> Option<u8> {
        (!self.is_empty() && text.len() <= 64).then(|| change_mask(text))
    }

    pub(crate) fn project(self, text: &str) -> Option<(ProcessType, Projected<'_>)> {
        // Short inputs benefit from the existing per-group pruning.
        if text.len() < 128 {
            return None;
        }
        let first = self.0.first_stage()?;
        Some((first, first.projected(text)))
    }
}

pub(crate) struct SharedViews<'a> {
    source: &'a str,
    shared: SharedPrefixes,
    mask: u8,
    stages: [Option<Cow<'a, str>>; u8::BITS as usize],
}

impl<'a> SharedViews<'a> {
    pub(crate) fn new(source: &'a str, shared: SharedPrefixes) -> Self {
        Self {
            source,
            shared,
            mask: shared.source_mask(source).unwrap_or(u8::MAX),
            stages: std::array::from_fn(|_| None),
        }
    }

    pub(crate) fn mask(&self) -> u8 {
        self.mask
    }

    pub(crate) fn apply(&mut self, pipeline: ProcessType, buffer: &mut TextBuffer) -> Cow<'_, str> {
        let pipeline = pipeline.active_suffix(self.mask);
        if pipeline == ProcessType::NONE {
            return Cow::Borrowed(self.source);
        }
        let index = pipeline.bits().trailing_zeros();
        let first = ProcessType::from_bits_retain(1 << index);
        if !self.shared.0.contains(first) {
            return pipeline.apply_with(self.source, buffer);
        }
        let prefix = self.stages[index as usize].get_or_insert_with(|| first.apply(self.source));
        (pipeline - first).canonical().apply_with(prefix, buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_suffix_skips_only_unaffected_leading_stages() {
        let pipeline = ProcessType::VARIANT_NORM
            | ProcessType::DELETE
            | ProcessType::NORMALIZE
            | ProcessType::ROMANIZE;
        assert_eq!(
            pipeline.active_suffix(ProcessType::DELETE.bits()),
            ProcessType::DELETE | ProcessType::NORMALIZE | ProcessType::ROMANIZE
        );
        assert_eq!(pipeline.active_suffix(0), ProcessType::NONE);
        assert_eq!(ProcessType::NONE.active_suffix(u8::MAX), ProcessType::NONE);
    }

    #[test]
    fn source_mask_stops_after_64_bytes() {
        let shared = SharedPrefixes::new([ProcessType::DELETE, ProcessType::DELETE].into_iter());
        assert!(shared.source_mask(&"a".repeat(64)).is_some());
        assert!(shared.source_mask(&"a".repeat(65)).is_none());
        assert!(SharedPrefixes::default().source_mask("a").is_none());
    }

    #[test]
    fn shared_projections_preserve_source_ranges() {
        let text = "㑮臺灣~Ａﬃ中文😀天气! music ".repeat(8);
        for (first, tail) in [
            (
                ProcessType::VARIANT_NORM,
                ProcessType::DELETE | ProcessType::NORMALIZE | ProcessType::ROMANIZE,
            ),
            (
                ProcessType::DELETE,
                ProcessType::NORMALIZE | ProcessType::ROMANIZE,
            ),
            (ProcessType::NORMALIZE, ProcessType::ROMANIZE_CHAR),
            (ProcessType::ROMANIZE, ProcessType::ROMANIZE_CHAR),
        ] {
            let pipelines = [first, first | tail];
            let shared = SharedPrefixes::new(pipelines.into_iter());
            assert!(shared.project(&"x".repeat(127)).is_none());
            let (stage, base) = shared.project(&text).unwrap();
            assert_eq!(stage, first);
            for pipeline in pipelines {
                let continued = base.then((pipeline - stage).canonical(), &mut Default::default());
                let actual = continued.as_ref().unwrap_or(&base);
                let expected = pipeline.projected(&text);
                assert_eq!(actual.text, expected.text, "{pipeline:?}");
                for start in 0..actual.text.len() {
                    for end in start + 1..=(start + 4).min(actual.text.len()) {
                        assert_eq!(
                            actual.original(start..end),
                            expected.original(start..end),
                            "{pipeline:?} {start}..{end}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn shared_views_match_direct_pipelines() {
        let pipelines: Vec<_> = (1..=127).map(ProcessType::from_bits_retain).collect();
        let prefixes = SharedPrefixes::new(pipelines.iter().copied());
        let texts = [
            "中文繁體臺灣".to_owned(),
            "Hello Ａ臺灣 㑯!".to_owned(),
            "unchanged".to_owned(),
            "😀㑯Ａ".to_owned(),
            "㑯".to_owned(),
            format!("{}臺", "x".repeat(60)),
            format!("{}臺", "x".repeat(61)),
            format!("{}臺", "x".repeat(62)),
        ];
        for text in texts {
            let mut shared = SharedViews::new(&text, prefixes);
            for pipeline in pipelines
                .iter()
                .copied()
                .chain(pipelines.iter().rev().copied())
            {
                assert_eq!(
                    shared.apply(pipeline, &mut TextBuffer::default()),
                    pipeline.apply(&text),
                    "{text:?} {pipeline:?}"
                );
            }
        }
    }
}
