use super::Rows;
use crate::{PositionedMatch, SimpleMatcher, SimpleResult};

/// A borrowed batch of non-null UTF-8 rows in a contiguous values buffer.
///
/// Offsets follow the Arrow UTF-8 layout. Check the validity bitmap before
/// passing rows here. Repeated offsets describe empty strings, never nulls.
///
/// ```
/// use matcher_rs::{ProcessType, SimpleMatcher, Utf8Batch};
/// let matcher = SimpleMatcher::builder()
///     .add_word(ProcessType::NONE, 7, "猫")
///     .build()?;
/// let batch = Utf8Batch::try_new("x猫y".as_bytes(), &[1, 4, 4, 5]).unwrap();
/// assert_eq!(batch.is_match(&matcher), [true, false, false]);
/// let (mut results, mut offsets) = (Vec::new(), Vec::new());
/// batch.process_into(&matcher, &mut results, &mut offsets);
/// assert_eq!(offsets, [0, 1, 1, 1]);
/// assert_eq!(results[0].word_id, 7);
/// # Ok::<(), matcher_rs::MatcherError>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Utf8Batch<'a> {
    text: &'a str,
    offsets: &'a [i32],
    base: usize,
}

impl<'a> Utf8Batch<'a> {
    /// Validate the referenced span once without copying. Offsets are absolute
    /// byte indices into `values` and may start above zero. Returns `None`
    /// for negative, decreasing or out-of-range offsets, invalid UTF-8
    /// within the span, or a boundary splitting a character.
    /// An empty offsets slice or one offset represents an empty batch.
    pub fn try_new(values: &'a [u8], offsets: &'a [i32]) -> Option<Self> {
        let base = usize::try_from(offsets.first().copied().unwrap_or(0)).ok()?;
        let end = usize::try_from(offsets.last().copied().unwrap_or(0)).ok()?;
        let text = std::str::from_utf8(values.get(base..end)?).ok()?;
        let mut previous = base;
        for &offset in offsets {
            let offset = usize::try_from(offset).ok()?;
            if offset < previous || offset > end || !text.is_char_boundary(offset - base) {
                return None;
            }
            previous = offset;
        }
        Some(Self {
            text,
            offsets,
            base,
        })
    }

    /// Number of rows.
    pub fn len(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    /// Whether this batch contains no rows.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<'a> Rows<'a> for Utf8Batch<'a> {
    fn rows(self) -> impl ExactSizeIterator<Item = &'a str> {
        self.offsets
            .windows(2)
            .map(move |w| &self.text[w[0] as usize - self.base..w[1] as usize - self.base])
    }
}

impl Utf8Batch<'_> {
    /// Test each row for any match, in order.
    pub fn is_match(&self, matcher: &SimpleMatcher) -> Vec<bool> {
        super::run(*self, |docs, out| matcher.batch_is_match_into(docs, out))
    }

    /// Find any matching rule per row.
    pub fn find_match<'m>(&self, matcher: &'m SimpleMatcher) -> Vec<Option<SimpleResult<'m>>> {
        super::run(*self, |docs, out| matcher.batch_find_match_into(docs, out))
    }

    /// Find the earliest proof per row, using row-relative byte offsets.
    pub fn find_first_match<'m>(
        &self,
        matcher: &'m SimpleMatcher,
    ) -> Vec<Option<PositionedMatch<'m>>> {
        self.rows().map(|s| matcher.find_first_match(s)).collect()
    }

    /// Collect every matching rule per row.
    pub fn process<'m>(&self, matcher: &'m SimpleMatcher) -> Vec<Vec<SimpleResult<'m>>> {
        super::run(*self, |docs, out| matcher.batch_process_into(docs, out))
    }

    /// Replace the output buffers with flat results and row offsets.
    /// Offsets have len()+1 elements and index into results.
    pub fn process_into<'m>(
        &self,
        matcher: &'m SimpleMatcher,
        results: &mut Vec<SimpleResult<'m>>,
        offsets: &mut Vec<usize>,
    ) {
        super::check(*self);
        results.clear();
        offsets.clear();
        offsets.reserve(self.len() + 1);
        offsets.push(0);
        if super::inter::exhaustive(*self, &matcher.compiled).is_some() {
            // Lanes finish out of order. Stage a bounded window and drain in
            // row order.
            const WINDOW: usize = 64;
            let mut slots: [Vec<_>; WINDOW] = std::array::from_fn(|_| Vec::new());
            for start in (0..self.len()).step_by(WINDOW) {
                let end = (start + WINDOW).min(self.len());
                let part = Self {
                    offsets: &self.offsets[start..=end],
                    ..*self
                };
                let rows = &mut slots[..end - start];
                matcher.batch_process_into(part, rows);
                for row in rows {
                    results.append(row);
                    offsets.push(results.len());
                }
            }
            return;
        }
        for row in self.rows() {
            matcher.process_into(row, results);
            offsets.push(results.len());
        }
    }
}
