use crate::query::batch;
use crate::{Match, Matcher, RuleId};

fn run<'a, T: Default>(texts: &[&'a str], fill: impl FnOnce(&[&'a str], &mut [T])) -> Vec<T> {
    let mut output: Vec<T> = std::iter::repeat_with(T::default)
        .take(texts.len())
        .collect();
    fill(texts, &mut output);
    output
}

// One rule yields at most one item per document. Keep existing buffers,
// and allocate exactly one slot on a hit when extending the batch.
fn single_rule<T>(texts: &[&str], rows: &mut Vec<Vec<T>>, find: impl Fn(&str) -> Option<T>) {
    rows.truncate(texts.len());
    for (row, &doc) in rows.iter_mut().zip(texts) {
        row.clear();
        if let Some(hit) = find(doc) {
            row.push(hit);
        }
    }
    rows.extend(
        texts[rows.len()..]
            .iter()
            .map(|text| find(text).map_or_else(Vec::new, |hit| vec![hit])),
    );
}

impl Matcher {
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
    /// vector.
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
        let mut rows = Vec::with_capacity(texts.len());
        self.batch_match_ids_into(texts, &mut rows);
        rows
    }

    /// Writes [`batch_match_ids`](Self::batch_match_ids) into caller-owned rows.
    ///
    /// Replaces all previous results, including misses. The outer vector is
    /// resized to `texts.len()`. Retained rows reuse their buffers. Shorter
    /// batches drop excess rows and their allocations.
    pub fn batch_match_ids_into(&self, texts: &[&str], rows: &mut Vec<Vec<RuleId>>) {
        if let Some(id) = self.compiled.sole_literal_id() {
            return single_rule(texts, rows, |text| {
                self.compiled.is_match(text).then_some(id)
            });
        }
        batch::collect::<_, false>(
            texts,
            &self.compiled,
            rows,
            |text, slot| self.match_ids_into(text, slot),
            |id, _, _| id,
        );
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
        batch::find(texts, &self.compiled)
    }

    /// Returns one earliest proof per satisfied rule for each document.
    ///
    /// Rows preserve input order. As in [`find_all`](Self::find_all), proofs
    /// within a row have unspecified order and refer to the original document.
    /// A miss produces an empty row.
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
        let mut rows = Vec::with_capacity(texts.len());
        self.batch_find_all_into(texts, &mut rows);
        rows
    }

    /// Writes [`batch_find_all`](Self::batch_find_all) into caller-owned rows.
    ///
    /// Replaces all previous results, including misses. The outer vector is
    /// resized to `texts.len()`. Retained rows reuse their buffers. Shorter
    /// batches drop excess rows and their allocations.
    pub fn batch_find_all_into(&self, texts: &[&str], rows: &mut Vec<Vec<Match>>) {
        if self.compiled.rule_count() == 1 {
            return single_rule(texts, rows, |text| self.compiled.find(text));
        }
        batch::collect::<_, true>(
            texts,
            &self.compiled,
            rows,
            |text, slot| self.find_all_into(text, slot),
            |id, start, end| Match { id, start, end },
        );
    }
}
