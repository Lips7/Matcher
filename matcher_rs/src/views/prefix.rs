//! Reuse the common ordered prefix of materialized views.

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
pub(crate) struct SharedPrefixes {
    first: ProcessType,
    common: [ProcessType; 8],
}

// Only stages before the first differing bit form an ordered prefix.
fn common_prefix(a: ProcessType, b: ProcessType) -> ProcessType {
    let different = (a ^ b).bits();
    if different == 0 {
        return a;
    }
    let first_difference = 1u8 << different.trailing_zeros();
    ProcessType::from_bits_retain(a.bits() & (first_difference - 1))
}

impl SharedPrefixes {
    pub(crate) fn new(pipelines: impl Iterator<Item = ProcessType>) -> Self {
        let mut seen = ProcessType::empty();
        let mut shared = ProcessType::empty();
        let mut common = [ProcessType::empty(); 8];
        for pipeline in pipelines {
            let Some(first) = pipeline.first_stage() else {
                continue;
            };
            let index = first.bits().trailing_zeros() as usize;
            common[index] = if seen.contains(first) {
                common_prefix(common[index], pipeline - ProcessType::NONE)
            } else {
                pipeline - ProcessType::NONE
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

    pub(crate) fn source_mask(self, text: &str) -> Option<u8> {
        (!self.is_empty() && text.len() <= 64).then(|| change_mask(text))
    }

    pub(crate) fn project(self, text: &str) -> Option<(ProcessType, Projected<'_>)> {
        // Short inputs benefit from the existing per-group pruning.
        if text.len() < 128 {
            return None;
        }
        let first = self.first.first_stage()?;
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
        if !self.shared.first.contains(first) {
            return pipeline.apply_with(self.source, buffer);
        }
        let common = self.shared.common[index as usize];
        // active_suffix can move a group into another first-stage bucket.
        // That bucket's common prefix is only usable when it is still an
        // ordered prefix of this group's remaining stages.
        let through_last = u8::MAX >> common.bits().leading_zeros();
        if pipeline.bits() & through_last != common.bits() {
            return pipeline.apply_with(self.source, buffer);
        }
        let prefix = self.stages[index as usize].get_or_insert_with(|| common.apply(self.source));
        (pipeline - common).canonical().apply_with(prefix, buffer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pipeline_pair_shares_only_its_ordered_prefix() {
        let pipeline = |bits| ProcessType::from_bits_retain(bits).canonical();
        for a in (0..=126).step_by(2).map(pipeline) {
            for b in (0..=126).step_by(2).map(pipeline) {
                let shared = SharedPrefixes::new([a, b].into_iter());
                for text in ["Ａ中", "臺灣～ ﬃ👩‍💻", "a-b", "㑯"] {
                    let mut views = SharedViews::new(text, shared);
                    let mut buffer = TextBuffer::default();
                    for p in [a, b, a] {
                        assert_eq!(views.apply(p, &mut buffer), p.apply(text), "{a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn shared_common_prefixes_respect_order_and_active_suffix() {
        use ProcessType as P;
        let v = P::VARIANT_NORM;
        let d = P::DELETE;
        let n = P::NORMALIZE;
        let r = P::ROMANIZE;
        let c = P::ROMANIZE_CHAR;
        let e = P::EMOJI_NORM;
        let pipelines = [
            v | n | r,
            v | n | c,
            v | d | n | e,
            d | n | r,
            d | n | c,
            n | r,
            n | c,
        ];
        let shared = SharedPrefixes::new(pipelines.into_iter());
        // Delete interrupts the common prefix of the variant bucket.
        assert_eq!(shared.common[v.bits().trailing_zeros() as usize], v);
        assert_eq!(shared.common[d.bits().trailing_zeros() as usize], d | n);
        assert_eq!(shared.common[n.bits().trailing_zeros() as usize], n);
        for text in ["臺灣Ａ ﬃ~😀", "Ａ", "a~b", "中文", "unchanged", "😀㑯Ａ"] {
            let mut views = SharedViews::new(text, shared);
            let mut buffer = TextBuffer::default();
            for p in pipelines.into_iter().chain(pipelines.into_iter().rev()) {
                assert_eq!(views.apply(p, &mut buffer), p.apply(text), "{p:?} {text}");
            }
        }
    }

    #[test]
    fn shared_two_stage_prefix_keeps_downstream_edits() {
        use ProcessType as P;
        let head = P::VARIANT_NORM | P::NORMALIZE;
        let pipelines = [
            head | P::ROMANIZE,
            head | P::ROMANIZE_CHAR,
            head | P::EMOJI_NORM,
        ];
        let shared = SharedPrefixes::new(pipelines.into_iter());
        assert_eq!(
            shared.common[P::VARIANT_NORM.bits().trailing_zeros() as usize],
            head
        );
        for text in ["臺灣Ａ😀", "臺灣", "Ａ", "😀", "unchanged"] {
            let mut views = SharedViews::new(text, shared);
            let mut buffer = TextBuffer::default();
            for p in pipelines.into_iter().chain(pipelines.into_iter().rev()) {
                assert_eq!(views.apply(p, &mut buffer), p.apply(text), "{p:?} {text}");
            }
        }
        // A changed leading stage must not discard later transformations.
        let text = "臺灣";
        let variant = P::VARIANT_NORM.apply(text);
        assert_ne!(variant, text);
        assert_ne!(P::ROMANIZE.apply(&variant), variant);
    }

    #[test]
    fn active_suffix_cannot_use_another_buckets_deeper_prefix() {
        use ProcessType as P;
        let n = P::NORMALIZE;
        let r = P::ROMANIZE;
        let c = P::ROMANIZE_CHAR;
        let v = P::VARIANT_NORM;
        let pipelines = [v | n | c, n | r, n | r | P::EMOJI_NORM];
        let shared = SharedPrefixes::new(pipelines.into_iter());
        assert_eq!(shared.common[n.bits().trailing_zeros() as usize], n | r);
        let mut views = SharedViews::new("Ａ中", shared);
        let mut buffer = TextBuffer::default();
        assert_eq!(
            views.apply(pipelines[1], &mut buffer),
            (n | r).apply("Ａ中")
        );
        assert_eq!(
            views.apply(pipelines[0], &mut buffer),
            (n | c).apply("Ａ中")
        );
    }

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
