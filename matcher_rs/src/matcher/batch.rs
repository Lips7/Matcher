use crate::query::batch;
use crate::{Match, Matcher, RuleId};

fn run<'a, T: Default>(texts: &[&'a str], fill: impl FnOnce(&[&'a str], &mut [T])) -> Vec<T> {
    let mut output: Vec<T> = std::iter::repeat_with(T::default)
        .take(texts.len())
        .collect();
    fill(texts, &mut output);
    output
}

fn reset_rows<T>(results: &mut Vec<T>, offsets: &mut Vec<usize>, rows: usize) {
    results.clear();
    offsets.clear();
    offsets.reserve(rows + 1);
    offsets.push(0);
}

impl Matcher {
    fn fill_batch_results(&self, texts: &[&str], output: &mut [Vec<RuleId>]) {
        batch::collect(
            texts,
            &self.compiled,
            output,
            |text| self.match_ids(text),
            |id, _, _| id,
        );
    }

    /// Checks each document independently and returns one boolean per input.
    ///
    /// Row `i` is equivalent to [`is_match`](Self::is_match) on `texts[i]`.
    /// A rule cannot join terms across rows. Empty documents yield `false`,
    /// and an empty batch yields an empty vector.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_expression(1, Transform::NONE, "tea&milk")
    ///     .build()
    ///     .unwrap();
    ///
    /// let texts = ["tea", "milk", "milk tea", ""];
    /// assert_eq!(matcher.batch_is_match(&texts), [false, false, true, false]);
    /// ```
    pub fn batch_is_match(&self, texts: &[&str]) -> Vec<bool> {
        run(texts, |docs, out| batch::exists(docs, &self.compiled, out))
    }

    /// Returns the satisfied rule IDs for each document in input order.
    ///
    /// Each row follows [`match_ids`](Self::match_ids). A matched ID appears
    /// once per row, in unspecified order. A miss keeps its place as an empty
    /// vector. For a flat result with reusable storage, see
    /// [`batch_match_ids_into`](Self::batch_match_ids_into).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NONE, "cat")
    ///     .add_literal(2, Transform::NONE, "dog")
    ///     .build()
    ///     .unwrap();
    ///
    /// let mut rows = matcher.batch_match_ids(&["dog cat cat", "", "dog"]);
    /// rows[0].sort_unstable();
    /// assert_eq!(rows, [vec![1, 2], vec![], vec![2]]);
    /// ```
    pub fn batch_match_ids(&self, texts: &[&str]) -> Vec<Vec<RuleId>> {
        run(texts, |docs, out| self.fill_batch_results(docs, out))
    }

    /// Writes [`batch_match_ids`](Self::batch_match_ids) into two reusable buffers.
    ///
    /// Both vectors are cleared first. `results` holds IDs grouped by document,
    /// with no guaranteed order within a row. `offsets` has `texts.len() + 1`
    /// entries, starting at zero and ending at `results.len()`. Row `i` occupies
    /// `&results[offsets[i]..offsets[i + 1]]`. Adjacent equal offsets mark a miss.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(4, Transform::NONE, "red")
    ///     .add_literal(8, Transform::NONE, "blue")
    ///     .build()
    ///     .unwrap();
    ///
    /// let (mut ids, mut offsets) = (Vec::new(), Vec::new());
    /// matcher.batch_match_ids_into(&["blue", "", "red red"], &mut ids, &mut offsets);
    /// assert_eq!(offsets, [0, 1, 1, 2]);
    /// assert_eq!(&ids[offsets[2]..offsets[3]], &[4]);
    ///
    /// matcher.batch_match_ids_into(&[], &mut ids, &mut offsets);
    /// assert!(ids.is_empty());
    /// assert_eq!(offsets, [0]);
    /// ```
    pub fn batch_match_ids_into(
        &self,
        texts: &[&str],
        results: &mut Vec<RuleId>,
        offsets: &mut Vec<usize>,
    ) {
        self.flat(
            texts,
            results,
            offsets,
            |docs, out| self.fill_batch_results(docs, out),
            |text, out| self.compiled.append_match_ids(text, out),
        )
    }

    fn flat<T>(
        &self,
        texts: &[&str],
        results: &mut Vec<T>,
        offsets: &mut Vec<usize>,
        fill: impl Fn(&[&str], &mut [Vec<T>]),
        append: impl Fn(&str, &mut Vec<T>),
    ) {
        reset_rows(results, offsets, texts.len());
        if batch::uses_lanes(texts, &self.compiled) {
            // DFA lanes finish out of order. Drain bounded windows in row
            // order.
            let mut slots: [Vec<_>; 64] = std::array::from_fn(|_| Vec::new());
            for chunk in texts.chunks(slots.len()) {
                let rows = &mut slots[..chunk.len()];
                fill(chunk, rows);
                for row in rows {
                    results.append(row);
                    offsets.push(results.len());
                }
            }
        } else {
            for text in texts {
                append(text, results);
                offsets.push(results.len());
            }
        }
    }

    /// Returns one matching ID or `None` for each document in input order.
    ///
    /// As with [`find_any`](Self::find_any), any satisfied ID is a valid answer.
    /// When a document matches multiple rules, the selected ID may differ
    /// from a separate single-document query. Use [`batch_find`](Self::batch_find)
    /// to select by source position.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NONE, "owl")
    ///     .add_literal(2, Transform::NONE, "fox")
    ///     .build()
    ///     .unwrap();
    ///
    /// let ids = matcher.batch_find_any(&["owl", "fox and owl", "hare"]);
    /// assert_eq!(ids[0], Some(1));
    /// assert!(matches!(ids[1], Some(1 | 2)));
    /// assert_eq!(ids[2], None);
    /// ```
    pub fn batch_find_any(&self, texts: &[&str]) -> Vec<Option<RuleId>> {
        run(texts, |docs, out| {
            batch::find_any(docs, &self.compiled, out)
        })
    }

    /// Returns the earliest proof or `None` for each document in input order.
    ///
    /// Each row uses the same ordering as [`find`](Self::find). The start and
    /// end are UTF-8 byte offsets relative to that row's original document.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NORMALIZE, "cat")
    ///     .build()
    ///     .unwrap();
    ///
    /// let texts = ["猫CAT", "dog", "cat cat"];
    /// let hits = matcher.batch_find(&texts);
    /// assert_eq!(&texts[0][hits[0].unwrap().range()], "CAT");
    /// assert_eq!(hits[1], None);
    /// assert_eq!(hits[2].unwrap().range(), 0..3);
    /// ```
    pub fn batch_find(&self, texts: &[&str]) -> Vec<Option<Match>> {
        texts.iter().map(|text| self.find(text)).collect()
    }

    /// Returns one earliest proof per satisfied rule for each document.
    ///
    /// Rows preserve input order. As in [`find_all`](Self::find_all), proofs
    /// within a row have unspecified order and refer to the original document.
    /// A miss produces an empty row. See [`batch_find_all_into`](Self::batch_find_all_into)
    /// to reuse a flat output buffer.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(1, Transform::NONE, "cat")
    ///     .add_literal(2, Transform::NONE, "dog")
    ///     .build()
    ///     .unwrap();
    ///
    /// let mut rows = matcher.batch_find_all(&["dog cat dog", "owl"]);
    /// rows[0].sort_unstable_by_key(|hit| hit.start);
    /// assert_eq!(rows[0].len(), 2);
    /// assert_eq!(rows[0][0].range(), 0..3);
    /// assert_eq!(rows[0][1].range(), 4..7);
    /// assert!(rows[1].is_empty());
    /// ```
    pub fn batch_find_all(&self, texts: &[&str]) -> Vec<Vec<Match>> {
        run(texts, |docs, out| self.fill_positions(docs, out))
    }

    /// Writes [`batch_find_all`](Self::batch_find_all) into two reusable buffers.
    ///
    /// Both vectors are cleared first. `offsets` counts [`Match`] entries in
    /// `results`. It starts at zero, ends at `results.len()`, and contains
    /// `texts.len() + 1` entries. An empty batch leaves `offsets` equal to `[0]`.
    ///
    /// Row `i` is `&results[offsets[i]..offsets[i + 1]]`. Within that row,
    /// proof order is unspecified and each [`Match::range`] indexes the original
    /// UTF-8 bytes of `texts[i]`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use matcher_rs::{Matcher, Transform};
    ///
    /// let matcher = Matcher::builder()
    ///     .add_literal(3, Transform::DELETE, "ab")
    ///     .build()
    ///     .unwrap();
    ///
    /// let texts = ["ab", "no match", "猫a-b"];
    /// let (mut hits, mut offsets) = (Vec::new(), Vec::new());
    /// matcher.batch_find_all_into(&texts, &mut hits, &mut offsets);
    /// assert_eq!(offsets, [0, 1, 1, 2]);
    ///
    /// let row = &hits[offsets[2]..offsets[3]];
    /// assert_eq!(row[0].range(), 3..6);
    /// assert_eq!(&texts[2][row[0].range()], "a-b");
    /// ```
    pub fn batch_find_all_into(
        &self,
        texts: &[&str],
        results: &mut Vec<Match>,
        offsets: &mut Vec<usize>,
    ) {
        self.flat(
            texts,
            results,
            offsets,
            |docs, out| self.fill_positions(docs, out),
            |text, out| self.compiled.append_find_all(text, out),
        )
    }

    fn fill_positions(&self, texts: &[&str], output: &mut [Vec<Match>]) {
        batch::collect(
            texts,
            &self.compiled,
            output,
            |text| self.find_all(text),
            |id, start, end| Match { id, start, end },
        );
    }
}
