# Eleventh book fixture audit

## Coverage and structure

- Verified all 27 `(language, length, rule count)` cases and exact `.rules`/`.docs` pairings: French, German and Spanish; short, medium and long; 24, 128 and 512 rules.
- Verified 216 selectors total, exactly 72 per language plan and eight API contracts per case. All expected proofs and rule digests are registered.
- Every case has 12 unique documents. Across 108 unique fragments, recorded byte intervals are disjoint within each source stream. Normalized-scope operands are stable under the pinned map; each dictionary splits scopes, guards and `&`/`~` forms evenly.

## Lengths and oracle match rates

- Median UTF-8 bytes per document: short 69, medium 399, long 4096. These are source fragments, not fixed-width padding.
- Across the 27 cases, the oracle found 322/324 document-case pairs nonempty (99.4%) and 10825/71712 possible rule-document slots positive (15.1%).
- `contract-summary.tsv` lists the per-contract return shape: boolean, first range, rule IDs, or ranges, plus single and batch variants. The underlying oracle nonempty-document rate is 322/324 for every API. Rule-ID/range APIs have 10,825 accepted rule/document results across 71,712 slots (15.1%); this is an oracle payload proxy, not a separately measured API return count or timing.
- `length-rule-summary.tsv` breaks those oracle rates out by prose length and dictionary size. `lengths-and-case-marks.tsv` reports aggregate counts of ASCII/non-ASCII scalars changed by the pinned map. It contains no text. `case-contract-metrics.tsv` provides per-case, per-contract rates and digests.

## Limits

- There is one work per language. Results may reflect each author’s style, translation/editorial history, and period vocabulary rather than a language-wide prose distribution.
- Training and document paragraphs are disjoint but come from the same work, so topic and vocabulary leakage remains. Rules are synthesized from training words instead of sampled from user-authored queries.
- Fragment selection uses deterministic byte targets and word boundaries. It represents excerpts, not full chapters or an independently sampled corpus; short fragments may miss rare accented case changes.
- Non-ASCII case-change scalars are sparse in the selected Spanish and French fragments (and absent from the short groups for both); the German samples have stronger coverage. A separate non-ASCII short-text source would test that corner more thoroughly.
- Query success is nearly saturated: 322 of 324 document-case pairs are nonempty. This helps exercise positive match paths but leaves little no-hit input for interpreting existence checks.
- `oracle_rule_hits` follows the held oracle’s rule/document result definition (one accepted result per rule/document). The audit checks expected behavior and layout only; it says nothing about speed, allocations or cache behavior.
- Each Gutenberg file carries the provider’s standard US-use notice and license. This audit does not make an independent copyright determination or extend that notice to other jurisdictions.

No raw book or generated rule text is included in this report.
