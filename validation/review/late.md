# Review of resume.patch, capacity.patch and buffer.patch on bb6183af

I reviewed the three diffs, their callers and the existing tests without building the code. I found no correctness or memory-safety blocker in any patch. The following arguments rely on the existing compiler restrictions. They also cover combining the patches.

## Resuming the projected scan

Keep the current guard functions. The prefix uses boundary::normalized_class for transformed checks and boundary::class on the source for raw checks. The projected suffix uses boundary::class on the appropriate local view. Adding source_base to a range before checking either local slice would be incorrect. Add it only when saving original positions, as in the diff.

The alias scan reports the first unprocessed scalar's leading byte. At the sentinel, end is one past a complete one-to-four-byte scalar. It is nonzero and at most text.len(), so text.floor_char_boundary(end - 1) recovers its leading byte. No output from that scalar has reached the callback. An earlier completed witness remains valid because a positive proof has no veto and the prefix guard can inspect the transformed neighbor across the cut.

Let W be the longest normalized key in bytes. Every matching prefix immediately before the cut consists exclusively of symbols with width-preserving, single-scalar transitions. An unknown or unrelated expansion interrupts this run. A contributing expansion, contraction or other unsupported edit would already have caused a cut. A hit with source end after the cut must consume at least one normalized byte there, because the joined NORMALIZE map never emits an empty string. Its pre-cut portion therefore needs at most W−1 bytes of source text. Keeping W+4 bytes rounded down to a scalar boundary includes all those characters and the entire preceding scalar, including a four-byte neighbor. Normalizing that neighbor in the projected suffix preserves its final transformed character. The raw guard sees the actual previous character. An unrelated expansion can be in the retained overlap, so the comparison must use the projected match's **source end** against cut − source_base. Testing the flattened view end would be incorrect.

The prefix owns every hit ending at or before cut. The suffix retains every hit ending after cut, including multiple distinct outputs within the first replacement that all map to the same source end. Both streams deliver nondecreasing original ends. A counted alternative crossing the join can update the earliest start while preserving the end that reaches its threshold. One term epoch covers both streams. The position map is cleared once and drained exactly once on completion, including completion entirely in the prefix. The full-block pattern bitmap starts empty after a partial prefix. Revisiting a threshold-one fact can only repeat or worsen a minimum, and counted patterns cannot retire. The remapped group cannot use Quads. Single-window remapped witnesses are bounded to 128 bytes, below the 256-byte growing-window threshold. A projected suffix therefore cannot carry source_base into another shifted witness window under the current dispatch. Consider documenting that invariant if witness eligibility later changes.

Source bounds also hold on a zero cut or a cut next to the end. The saturating subtraction and floor operation guarantee source_base ≤ cut. Every source interval produced by view.original lies within text[source_base..]. Both endpoint additions are bounded by text.len(). The prefix and suffix positions are now in the same coordinate system for conjunctions, exact counts, earliest positions and vetoes.

If this pilot lands, replace the bb6183af DESIGN.md sentence about discarded counts and ranges. Retained prefix evidence and suppression of already-owned ends are the defining change here.

### Focused cases for an actual shifted suffix

Use the existing mixed raw and NORMALIZE test fixture. Assert the alias index is present. Add 90 ASCII spaces before each tail to force a positive source_base and keep the entire input inside the witness window. The expected results below concern only the indicated rules. The shipped map expands ℃ to °c, Ŀ to l· and ㍿ to 株式会社.

* With the raw rule \bЖ㍿Ж\b and transformed rule \bж株式会社ж\b, the tail ℃Ж㍿Ж gives only the raw crossing hit at 93..100. The tail ĿЖ㍿Ж gives only the transformed crossing hit at 92..99. Both retain the pre-cut Ж and an asymmetric neighbor. The neighbor expansions contain no dictionary symbols in this fixture, so the corporation sign is the first contributing escape.
* With transformed ж{2}, the tail Ж ㍿ ж must prove 90..99. Appending another ж must reject the exact count. This detects duplicate prefix evidence and a lost source shift. With transformed 会|社{2}, a single ㍿ must count both occurrences and prove 90..93.
* Add raw \bЖ𝛂\b and transformed \bжα\b. The source scalar 𝛂 maps to α. A preceding unmapped supplementary letter such as U+20000 must fail both left guards. A preceding unmapped emoji should pass both. This checks a four-byte neighbor and the supplementary escape.
* Include a zero cut, a cut at the last scalar, an exact prefix ending on the cut, a later veto and a large remapped dictionary without a dense DFA that can still take the scalar path on a long document. Compare all single result APIs and batch positions against separate raw and transformed matchers.

## Increasing the long-view prefix plan's capacity

The new sparse predicate is a cost choice. Its bound uses at most two entries per backend row, or one quarter of the eight bucket bits per row before collisions. It cannot invalidate a true candidate. It also cannot guarantee sparse candidates on a text full of repeated words. The builder retains the full pair tests, exact final word checks, maximum chain length and eligibility restrictions. End order is needed within each counted spelling. The compiler excludes shared counters across distinct alternatives and deferred single vetoes. The ordinary positional proof horizon and the actual scanner use the same independent_starts predicate on the same view. A long full scan with the retirement bitmap can ignore later hits only after every subscriber of a spelling has reached its threshold-one proof. A fixed spelling's later hits cannot improve its source endpoints even when the view expands a source scalar.

After a dense switch the new DFA suffix is relative to the first unvisited candidate rounded upward to a UTF-8 boundary. No valid spelling can begin at a skipped continuation byte. The callback adds the offset back before dispatch, allowing boundary tests to use the entire original view. No extra neighbor needs to be copied in this handoff. Unlike the resume pilot this suffix has already been transformed. The cumulative verification budget can accrue credit from long clear prefixes. Consider an adversarial late burst when judging costs.

Use at least 16 independently eligible words on a supported SIMD backend and verify the selected plan. One counted word aaaa{4100} plus 15 distinct fillers, with 4,103 consecutive a bytes, accepts seven starts before the next candidate resumes on a 4,096-byte suffix. Exactly 4,100 overlapping hits prove 0..4103. One more a must veto the exact count. Also test a guarded word at a dense switch immediately following a word character, lengths 4095/4096/4097 and the backend's 2 × rows cutoff on either side. Verify the ordinary fallback when long text transforms to a short view and vice versa.

## Admitting medium evidence blocks

Only the group branch of Index::blocks changes. It reaches both non-early range scans and buffered or progressive ID scans. Immediate ID scans and direct early positional proofs remain outside this gate. Filtered DFAs still decline tiny retained suffixes. The gate measures the entire view, and a start skip can leave fewer than two widths per actual lane. Correctness is unchanged. A suffix shorter than 64 bytes already falls back to ordinary occurrences. Above that, layout's overlap applies regardless of lane width.

For N retained bytes and overlap O = W−1 the six-lane stride is floor((N−O)/6), with lane width F = N−5×stride. Lane zero owns ends 1..=F, and every later lane owns just its last stride ends. The first such end has at least W−1 earlier bytes available. The ownership intervals partition 1..=N in order. The iterator drains each lane in order, including suffix outputs. No newly admitted medium block can approach the 341-state lane capacity. N ≤ 383 and O ≤ 30 imply F ≤ 93, and a start skip only reduces N. A shorter input may still pay for the existing 16 KiB stack buffer. Sparse controls should cover that cost.

Existing group_ids_preserve_multiplicity_and_short_circuit_at_lane_seams compares counter multiplicity, ordered hits and early exit around the size transitions. Its explicitly constructed seams are for four lanes. For added coverage generate the same crossings using layout::<6> on 128, 129, 383 and 384 bytes, with the longest occurrence ending on the first owned byte in each later lane. Vary W at floor(N/12) and one more. Verify a nonzero start skip with a tiny matching suffix. Include a counted alternative spanning a seam, a trailing veto and dense overlapping suffix hits.

## Final review of 05d9a87e and direct measurements

**Retain the scalar alias plan with median-key eligibility, shifted resumption, capacity-based probes and medium evidence buffers.** I found no result or safety defect in the final commit. This conclusion combines source review with the saved paired runs. No new binary was built or timed.

The compiler sorts complete (key, raw spelling, targets) rows. The upper median of a nonempty sorted list starts outside ASCII exactly when at least half of these rows do. The statistic includes duplicate keys. It is used only for admission. Each trie output still carries the original row index, including duplicate terminals and inherited suffixes. Replacing labels from a saved copy prevents one alias from modifying another alias's lookup. The scalar and projected scanners therefore use the same posting rows for raw spellings, guards and independent thresholds. ASCII keys also prevent the optimization that would otherwise skip ASCII-only changes in a dictionary with only non-ASCII bytes. The pre-cut ownership, retained neighbor and original-offset arguments above remain valid. The final code asserts that the overlapping suffix cannot enter the growing witness loop. The new differential fixture includes shifted raw and normalized guards, duplicate spellings, two alternatives inside one expansion, ASCII terms and a supplementary source character that contributes a target.

The following figures use the fixture-balanced geometric CPU changes in main/results/*-final.txt against the common baseline. Gains vary by workload. These figures do not estimate a production traffic mix.

| Panel | Single queries | Batch |
| --- | ---: | ---: |
| Fresh mixed | −16.56% | −8.92% |
| Confirm mixed | −15.24% | −5.15% |
| Held-out mixed | −12.83% | +1.10% |
| Ordinary expressions | −7.74% | — |
| Extra languages | −12.45% | −12.18% |
| Natural, outside CJK | −9.35% | −9.03% |
| Natural CJK | −1.17% | −1.97% |
| Case variety | −6.65% | −6.33% |
| Held-out case variety | −1.46% | −1.32% |
| Unseen words | −0.66% | −1.01% |
| Real-text controls | +0.40% | +0.47% |
| Built-in controls | +0.25% | −0.04% |

The two direct medium buffer comparisons against ax-head improve CPU by 6.82% and 8.39% on the original and held-out case-variety panels across find, find_all_into and match_ids_into. The narrower CJK lanes comparison is +1.76%. Capacity-only comparisons against the common baseline improve all three Western mixed single panels. The final held-out batch aggregate remains slightly positive. Results from different builds against a common baseline do not isolate the marginal cost of resumption. Retaining completed evidence instead of rescanning the whole prefix has the clearest benefit when the first contributing edit occurs late.

I checked the seven natural and novel dictionary families whose initial distribution changes eligibility under the new median rule. They are natural ko tail512, head2048, tail2048, natural el tail2048, novel el case512 and novel ru case128 and case512. For each size I took the per-cell median paired log CPU change from check.changes, averaged it across those seven dictionaries and the three single complete-result APIs, then exponentiated. The final build changes short by −35.4%, medium by +1.8% and long by +1.5%. The earlier resume pilot gives +1.4%, +1.6% and +1.4% respectively. All seven short cases improve by 29.7–40.2% in the final build. This is an eligibility subset comparison. Other changes between binaries prevent attributing the entire difference to one condition.

The repeated sparse medium regressions warrant disclosure. Korean tail512 and tail2048 rise 31.9% and 18.4% across the three complete-result APIs, with similar batch regressions. Korean head2048 falls 12.0% on the same medium texts. The tail512 witness regression also appears in the earlier head and resume builds. A script-specific change would miss the common feature of sparse evidence. The synthetic mixed-compound-32 case regresses on multiple APIs across earlier and final builds. The isolated Japanese witness outlier in real-text controls does not reproduce in the earlier head trial. A useful future experiment would measure candidate density and actual skipped bytes before extending the scalar or parallel scan on longer inputs. These data do not support a broad reversal or a language-specific threshold.
