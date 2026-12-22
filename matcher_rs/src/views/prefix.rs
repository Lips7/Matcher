use std::borrow::Cow;

use super::{Projected, TextBuffer, Transform, mapping::change_mask};

const FLAG_SLOTS: usize = Transform::all().bits().ilog2() as usize + 1;

impl Transform {
    // Only skip stages preceding the first change. Its output may activate
    // later stages.
    pub(crate) fn active_suffix(self, mask: u16) -> Self {
        let active = self.ordered_bits() & Self::from_bits_retain(mask).ordered_bits();
        if active == 0 {
            return Self::NONE;
        }
        Self::from_ordered(self.ordered_bits() & (u16::MAX << active.trailing_zeros()))
    }

    pub(crate) fn first_stage(self) -> Option<Self> {
        let bits = self.ordered_bits();
        let first = Self::from_ordered(bits.isolate_lowest_one());
        // A protected stage cannot be projected as a standalone ordinary stage.
        (!first.is_empty()
            && !(self.protects_emoji() && first.intersects(Self::DELETE | Self::NORMALIZE)))
        .then_some(first)
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct SharedPrefixes {
    first: Transform,
    common: [Transform; FLAG_SLOTS],
}

// Only stages before the first differing bit form an ordered prefix.
fn common_prefix(a: Transform, b: Transform) -> Transform {
    let different = (a ^ b).ordered_bits();
    if different == 0 {
        return a;
    }
    let first_difference = 1u16 << different.trailing_zeros();
    Transform::from_ordered(a.ordered_bits() & (first_difference - 1))
}

impl SharedPrefixes {
    pub(crate) fn new(pipelines: impl Iterator<Item = Transform>) -> Self {
        let mut seen = Transform::empty();
        let mut shared = Transform::empty();
        let mut common = [Transform::empty(); FLAG_SLOTS];
        for pipeline in pipelines {
            let Some(first) = pipeline.first_stage() else {
                continue;
            };
            let pipeline = if pipeline.protects_emoji() {
                first
            } else {
                pipeline
            };
            let index = first.bits().trailing_zeros() as usize;
            common[index] = if seen.contains(first) {
                common_prefix(common[index], pipeline - Transform::NONE)
            } else {
                pipeline - Transform::NONE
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
        let first = self.first.first_stage()?;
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
        if pipeline.protects_emoji() {
            return pipeline.apply_with(self.source, buffer);
        }
        let first = pipeline.first_stage().expect("nonempty pipeline");
        let index = first.bits().trailing_zeros();
        if !self.shared.first.contains(first) {
            return pipeline.apply_with(self.source, buffer);
        }
        let common = self.shared.common[index as usize];
        // active_suffix can move a group into another first-stage bucket.
        // That bucket's common prefix is only usable when it is still an
        // ordered prefix of this group's remaining stages.
        let through_last = u16::MAX >> common.ordered_bits().leading_zeros();
        if pipeline.ordered_bits() & through_last != common.ordered_bits() {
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
        let pipeline = |bits| Transform::from_bits_retain(bits).canonical();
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
        use Transform as P;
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
        use Transform as P;
        let head = P::VARIANT_NORM | P::NORMALIZE;
        let pipelines = [
            head | P::ROMANIZE,
            head | P::ROMANIZE_CHAR,
            head | P::NUMBER,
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
        use Transform as P;
        let n = P::NORMALIZE;
        let r = P::ROMANIZE;
        let c = P::ROMANIZE_CHAR;
        let v = P::VARIANT_NORM;
        let pipelines = [v | n | c, n | r, n | r | c];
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
        let pipeline = Transform::VARIANT_NORM
            | Transform::DELETE
            | Transform::NORMALIZE
            | Transform::ROMANIZE;
        assert_eq!(
            pipeline.active_suffix(Transform::DELETE.bits()),
            Transform::DELETE | Transform::NORMALIZE | Transform::ROMANIZE
        );
        assert_eq!(pipeline.active_suffix(0), Transform::NONE);
        assert_eq!(Transform::NONE.active_suffix(u16::MAX), Transform::NONE);
    }

    #[test]
    fn source_mask_stops_after_64_bytes() {
        let shared = SharedPrefixes::new([Transform::DELETE, Transform::DELETE].into_iter());
        assert!(shared.source_mask(&"a".repeat(64)).is_some());
        assert!(shared.source_mask(&"a".repeat(65)).is_none());
        assert!(SharedPrefixes::default().source_mask("a").is_none());
    }

    #[test]
    fn shared_projections_preserve_source_ranges() {
        let text = "㑮臺灣~Ａﬃ中文😀天气! music ".repeat(8);
        for (first, tail) in [
            (
                Transform::VARIANT_NORM,
                Transform::DELETE | Transform::NORMALIZE | Transform::ROMANIZE,
            ),
            (
                Transform::DELETE,
                Transform::NORMALIZE | Transform::ROMANIZE,
            ),
            (Transform::NORMALIZE, Transform::ROMANIZE_CHAR),
            (Transform::ROMANIZE, Transform::ROMANIZE_CHAR),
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
        let pipelines: Vec<_> = (1..=Transform::all().bits())
            .map(Transform::from_bits_retain)
            .collect();
        let prefixes = SharedPrefixes::new(pipelines.iter().copied());
        let texts = [
            "中文繁體臺灣".to_owned(),
            "Hello Ａ臺灣 㑯!".to_owned(),
            "unchanged".to_owned(),
            "😀㑯Ａ".to_owned(),
            "а一Ée\u{301}™🔥㊗".to_owned(),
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
