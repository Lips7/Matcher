# Matcher architecture review

I reviewed 5036736 through 103ed1b and saw no blocking correctness defect. Keep the tested scanner choices. I found no further broad change justified by the evidence. The new earliest-match experiment below used 3218111.

## Single documents

* Keep 62929c8. The ninth accepting column from a later lane previously triggered serial replay. The six-lane buffers preserve end order and emit nothing before overflow replay. Width and dictionary size limit speculative work. The retirement estimate remains approximate because one end can supply several suffixes. In large-log/repeat-lane3.report all twelve 4096-term medium language cells improved over three pairs, saving 44.56% CPU. Generated 2048-term cases improved, while the original mixed 2048 fixtures mostly use scalar windows. The uppercase and 64-word-list losses in retest.report are real costs. In frames.tsv the visitor uses 16,792 stack bytes and visit_plain uses 408. Heap measurements omit these frames and the 512 bytes of inline witness slots on 64-bit systems.
* The SIMD masks admit every true anchor, including triples with arbitrary fourth bytes. Exact checks, the final triple and rounding to the next UTF-8 boundary at fallback preserve coverage. Keep sixth-pair selection consistent across the scalar reference, builder and vector implementation. A future 64-lane backend would also need partial loads at 64–66 bytes. See critical/REVIEW.md for guard-page and oracle checks. Witness-log's v10 long-document stress results range from −47.52% CPU for injected starts across 64 bytes to +66.68% for shifted hits within the initial 16 bytes. The older universal probe lost on ordinary workloads.
* Shared scopes count retained evidence targets. The split witness path defers the final source scalar, preserves a neighboring character for guards and waits for vetoes. The direct-mapped waiter preserves nominations across collisions. The trial results/anchor/front.patch extends the positive-only proof on nomination at the cost of walking additional subscribers. The trial results/map/sparse.patch skips ASCII only for inert stages, checks a whole scalar even across a word boundary and resumes ordinary decoding on dense words.
* For earliest conjunctions a later term can complete a rule starting much earlier. In proof.py I counted a sufficient test on the plain two-term logic fixtures. A conjunction must start at the first positive occurrence, with all competing veto rules at that start disqualified by its completion. Allow one maximum term width for ties. Only 51 of 450 medium and 18 of 110 long documents met this test within 512 bytes. That offers little reason to add checks to every position callback.

## Batches

The prefix samples only select a scanner. The longer probe remains exclusive to exhaustive retrieval. In row-recheck/README.md the unconditional switch cost 29.38% CPU on twenty banking cells and the guard reduced this to 0.35%. Across 270 language cells the guard saved 8.92% natively and cost 0.02% on forced AVX2 on this same host. An English batch_find still cost 15.91% more on retest. Arbitrary row order can confound the two samples.

The original chunk study excluded dictionaries above 192 terms. I recomputed medium 4096-term comparisons from runs/{fresh,confirm}-wider-{aa,trial}.tsv for 32-row chunks with equal result lifetimes. Interleaving relative to rows changed CPU by −7.64% for batch_match_ids, +0.23% for batch_find_all, −0.13% for batch_find, −35.45% for batch_is_match and −32.46% for batch_find_any. No exhaustive cell repeatedly favored rows beyond both control thresholds.

## New first-match trials

**Reject both changes.** First-clean.patch probes 64 bytes before classifying the full input, after streaming and shift checks. The folded minimum falls from 4096 to 256 bytes. First-reuse.patch also retains progress after an inconclusive prefix when the entire input needs only ASCII folding. It leaves room for crossing starts. Non-ASCII edits keep the original fallback.

I measured single find separately on the six existing UD languages. Besides the 256 top words, two panels normalize the existing 128 midrank and infrequent terms on identical text. The conservative 64-byte proof could settle 409, 122 and zero of 450 medium documents respectively. The infrequent dictionaries missed 422. On 110 long documents the sufficient counts were 95, 32 and 2. Some ASCII dictionaries already stream.

| Panel | Cells | First-clean CPU | First-reuse CPU |
| --- | ---: | ---: | ---: |
| Single find, all three lengths | 54 | +3.70% | −1.98% |
| Medium top words | 6 | −19.83% | −21.07% |
| Medium midrank | 6 | +11.22% | +1.23% |
| Medium infrequent | 6 | +25.87% | +15.00% |
| Long top words | 6 | −0.89% | −11.46% |
| Built-in normalize and fold find controls | 39 | +3.60% | +2.57% |
| Batch find, medium and long | 36 | +5.21% | −1.87% |
| Built-in batch find controls | 31 | +3.27% | +1.87% |

First-reuse repeatedly improved eight and worsened nine of 54 single fixtures. On all six medium infrequent batch fixtures the cost repeatedly rose, by 18.69% overall. The early gain is too sensitive to vocabulary. Even unrelated controls moved.

## Measurement and reproduction

Use the same harness across revisions and retain binary provenance. Stale AVX2 builds were identified and corrected in row-recheck. Worker proofs cover inputs and sorted results, with arbitrary witness membership validated separately. Controls estimate drift. Related aliases, texts and dictionaries are correlated. Keep the reviewed panels separate from unseen validation and avoid assigning traffic weights.

The new trials used CPU 4, two process pairs, four alternating blocks per pair, 4 ms calibration and a common unchanged control per panel. The 3218111 baseline horizon-stagesparse and both variants used the external fixture extension. Cargo recorded fresh=false for the engine and profile across all three distinct binaries. The harness checked units and proofs. Rejected variants received no separate unit-test builds.

Run prepare.py against the archived UD recipes. Omit data/ from archives. From the scratch environment build with the horizon variant helper, 3218111, a fresh checkout name, CPU 4, opt-target and the indicated patch. See labels for run arguments. Use new output filenames for reruns. Recompute the saved results with `python3 -B report.py first-clean` and `python3 -B report.py first-reuse`. The script uses median block log ratios within each pair, then the median across pairs and equal-weight geometric means over cells. Both clocks must clear the corresponding 90th percentile drift in every pair for a repeatable direction.
