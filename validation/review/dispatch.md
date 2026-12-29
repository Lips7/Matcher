# Dispatch review against bb6183af

I found no semantic blocker by inspection. I reviewed the four patches and saved pair files without compiling or running benchmarks. Percentages are geometric changes in CPU time using native_report on ../main/runs. Buffer and majority were directly paired with bb6183af. Capacity and resume used 17cd04b, so their comparisons with bb6183af are indirect. Recheck the integrated build because the routes compete for the same calls.

## Buffer

Keep. The six-lane path now handles 128–383 bytes when the longest pattern fits twice per lane. Across novel and novel-hold medium exhaustive calls, CPU fell 7.83% for 99 singles and 8.02% for 99 batch cells. The other medium controls ranged from −1.44% on rules to +1.76% on natural-cjk. No extra retained storage. More calls use the existing 16 KiB stack buffer. A lead skip can leave very few bytes, where the existing tiny-tail fallback preserves order. Early evidence and immediate ID delivery still bypass buffering.

Test a confirmed unfiltered DFA with longest pattern 11 at 131 and 132 bytes. Assert actual lane eligibility. At 132 bytes the six-lane stride is 20 and width is 32. End a longest match at 33, 53 and subsequent first owned ends, including suffix outputs. Compare ordered evidence, counts and early termination. Existing 128-byte tests plant seams for four lanes.

## Majority

Keep. The upper median admits at least half non-ASCII initial rows, including a tie. Duplicate normalized rows are counted. The prior unmodified dense-index selection and unfolded-index requirement remain intact. On the newly covered novel Russian case128 and case512 and Greek case512, short CPU fell 43.07% for 12 single cells and 41.39% for 12 batch cells. Western novel-hold singles changed −0.56% over 252 cells. Each newly admitted matcher retains at least 128 KiB of extra labels plus nodes, patterns, depths and stable raw spellings. The evidence covers a few ASCII outliers. Near-even mixtures and ASCII-heavy text remain open.

Test tied and one-row-over dictionaries. Assert actual plan selection, include a stable raw lowercase key alongside an uppercase alias, and verify ASCII-only text can satisfy its own rule.

## Capacity

Keep with a long dense control. The threshold counts spellings, a proxy for filter occupancy. It admits 32, 64 or 128 entries depending on the backend. The same plan is consulted when deciding whether the end-order proof horizon is safe. No new index storage. Relative to 17cd04b, long mixed-small results across fresh, confirm and hold moved from −3.95% to −24.37% for 36 singles and +6.00% to −20.45% for 27 batch cells. Larger mixed batches moved from +3.26% to +1.14%.

Direct all-positive groups lose early positional retirement. The cumulative verification budget after a long clear run can pay for many candidates with up to 16 entries each. Supplement the extended horizon test with an exact-count spelling straddling the handoff to ordered evidence, a guarded occurrence whose preceding word character is before the handoff, and a performance control with every condition settled at byte 64 followed by dense repeats.

## Resume

Useful for late contributing edits, with a broader tradeoff. All participating prefix symbols preserve width. A barrier can never lie inside a crossing hit. Keeping one maximum key plus four bytes recovers any crossing prefix and its left neighbor. Suppression by source end excludes already counted hits while retaining every output of the first expansion. Positions restore the suffix base. The short remapped witness limit rules out simultaneous growing windows.

In Armenian, 54 of 80 medium documents and all 14 long documents have a potential escape. Across six non-witness medium cells each, singles moved from +9.71% to −2.03% and batches from +12.15% to −1.81%. Overall language-s moved from −16.09% to −12.35% and natural-other from −9.02% to −7.86%. Consider isolating suffix replay if the extra checks and base offset arithmetic affect common scans.

Test a nonzero base with 80 spaces followed by Ж㍿. The normalized guarded expression \bж株 should report 80..85, while adding А immediately before Ж should fail that guard. Add a normalized ж{2} on Ж㍿ж and Ж㍿жж after the same padding to detect duplicated prefix counts or lost suffix vetoes. Compare independent reference matchers and batch results.

## Final review of 05d9a87e

Keep the capacity limit. The final code preserves the four patches' dispatch conditions and asserts that a remapped witness cannot enter the growing-window loop. The added tests cover full-block fallback and overlapping exact counts, six-lane seams, mixed initials, source guards crossing edits, and distinct outputs sharing one source scalar. I found no new semantic blocker by inspection.

These first final runs compare 05d9a87e with 17cd04b on the fresh, confirm and hold panels. Long documents span nine languages. The geometric columns summarize relative changes. Unit columns use native_report.cost_mix with one document per fixture, averaging APIs before summing costs. Flags count cells consistently faster or slower than the panel's A/A drift on both clocks.

| Long group | API cells | Geometric CPU | Geometric wall | Unit CPU | Unit wall | Faster / slower |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 rules, single | 36 | −17.61% | −17.84% | −9.82% | −10.16% | 24 / 0 |
| 32 rules, batch | 27 | −11.68% | −11.61% | −7.24% | −7.21% | 14 / 1 |
| 256 rules, single | 36 | +1.42% | +0.56% | +8.03% | +5.60% | 6 / 2 |
| 256 rules, batch | 27 | +3.45% | +3.56% | +3.40% | +3.48% | 0 / 3 |

The 30–59 distinct keys of the small groups fit the wide backend's 128-entry limit. The 206–311 keys of larger groups exceed it. Their long is_match CPU fell 12.19% geometrically while exhaustive single calls rose 6.42%. The unrestricted pilot raised larger-group batch CPU 10.92% with 14 slower flags. These pilots used separate pairs against the same baseline. They support the cutoff but do not isolate its exact effect.

Across both sizes, long single unit CPU rose 1.52% and wall fell 0.06%. Batch unit CPU fell 0.41%. Short and medium single unit CPU fell 16.58% and 13.55%. The change is worthwhile for shorter inputs and small dictionaries. Long throughput depends on workload mix. Recheck French batch_find and Portuguese long exhaustive calls. Portuguese find CPU changed +7% and +96% in the two pairs, and Romanian find had a 95.6 ms baseline wall sample. Retain those observations with a noise caveat. Larger long groups already use the regular index. A useful follow-up is to measure the cost of keeping suffix offset arithmetic out of ordinary projected scans.

The subsequent long-only repeat on CPU 3 confirms the split seen on CPU 4. Unit CPU fell 12.17% for small singles and 7.76% for small batches. It rose 4.13% for larger singles and 4.94% for larger batches. Across both sizes, the repeat found −2.18% unit CPU for singles and +0.45% for batches. Among the 54 larger non-witness cells, 39 have positive median CPU changes on both CPUs. Only Portuguese find_all_into and batch_find exceed both clocks' A/A drift in every pair on both CPUs. Among 63 small cells, 35 clear both drift thresholds in the faster direction twice, and none do so in the slower direction. This supports a repeatable size-dependent tradeoff even as the combined cost estimate changes sign.
