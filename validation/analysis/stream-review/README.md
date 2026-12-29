# Stream11 and adaptive11 review

**Recommendation** Retain the existing sparse collector for long sparse groups. Evaluate the adaptive11 prefix policy before considering a general switch. Use the sibling helper patch in this folder to avoid two large live buffers. I reject unconditional stream11 and the first-collision replay alternative. All CPU numbers below are from saved runs against ends10. No worker, Rust build or timing was launched for this review.

## Why the difference is credible

Old scan_lanes advances six independent cursors, with one aggregate branch per step. A step with zero accepting lanes writes no records. Occupied steps inspect the six states, check ownership and append eight-byte records. Dense stream11 writes four bytes per transition and reads four bytes per owned byte regardless of acceptance. It avoids the aggregate branch, sparse delivery checks and overflow. Its 4,096-state log also repeats overlap work more often than the old 8,192-byte collector. Repeated regressions in mask11, which also changes the no-hit loop but retains sparse records, implicate the loss of the cheap no-hit path. The evidence does not isolate memory traffic from instruction scheduling, branches, warm-up or layout.

The comparison uses two complete single-query methods, find_all_into and match_ids_into. CPU is a fixture-balanced geometric mean of per-process log-ratio medians. A flag requires every pair to exceed the panel A/A 90th-percentile absolute drift on both clocks. This is descriptive. Wall clock variance is substantial and wall magnitudes are unsafe as effect estimates. Early and batch contracts are listed separately in saved.txt. Batch includes all four batch APIs.

| Family on long documents | Owned lexical ends / bytes | stream11 CPU | mask11 CPU | Adaptive first-prefix switch | Dense byte share |
|---|---:|---:|---:|---:|---:|
| Greek and Russian tail128 | 676 / 203,631 | +28.61% | +25.35% | 0 / 48 | 0% |
| Greek and Russian head128 | 12,553 / 203,631 | +1.47% | +11.01% | 24 / 48 | 45.55% |
| Greek and Russian head512 | 16,417 / 203,631 | −4.83% | +6.53% | 43 / 48 | 81.51% |
| Korean tail512 | 359 / 87,666 | +27.25% | +33.25% | 0 / 21 | 0% |
| Korean tail2048 | 1,112 / 87,666 | +6.34% | +20.41% | 0 / 21 | 0% |
| Korean head2048 | 5,190 / 87,666 | −2.08% | +6.03% | 12 / 21 | 52.02% |
| Localized rules | 8,547 / 459,552 | +20.85% | +31.95% | 0 / 110 | 0% |
| Exceptions | 15,193 / 459,552 | +11.73% | +22.95% | 3 / 110 | 2.46% |
| Choices | 22,107 / 459,552 | +3.48% | +18.01% | 19 / 110 | 15.58% |
| Case24 | 95,653 / 959,056 | −11.95% | +11.94% | 193 / 229 | 76.40% |
| Case128 | 142,807 / 959,056 | −18.30% | +1.25% | 213 / 229 | 84.35% |
| Case512 | 179,752 / 959,056 | −17.06% | −1.03% | 227 / 229 | 90.04% |

All four Greek/Russian tail128 complete cells increased by 21.14%–34.01% CPU. Three flag on both clocks with stream11, three with mask11. Bounds11, views11 and labels11 range from −1.51% to +0.26% on this group. Their Korean tail512 range is +1.89% to +4.41%. Greek/Russian tail128 batch averages +18.94% with no both-clock flags. Korean tail512 batch averages +16.36% with one flag on batch_find. All twelve localized complete cells increased by 9.74%–28.00% CPU. This extends the failure beyond a script or dictionary family.

## Activation

- Group compilation in compiler/group.rs can try Index::small_dense before ordinary planner selection on remapped non-ASCII starts. The 1 MiB budget uses padded alphabet width. Both tail128 groups fit, with 346,368 byte Russian and 401,664 byte Greek estimates. Their DFA prefilters see two highly frequent UTF-8 lead bytes each. The four 64-byte probes can be full of plausible starts without real matches. All 48 long projected rows pass the 4,096-byte gate. The Russian and Greek tail dictionaries occupy respectively 180 of 17,373 and 490 of 17,573 old columns with owned reports. This is a count of occupied owned columns. Warm-up can trigger additional branches.
- Of 18 CJK dictionary shapes, 15 have no applicable direct byte-DFA route. The remaining three are Korean tail512, tail2048 and head2048, which contain ASCII-initial normalized keys and fit the ordinary 10 MiB budget. The natural CJK complete panel averages +1.62%. The 90 complete cells on excluded CJK shapes average +0.80% without any increase flags. Japanese short head128 find at +7.92% has no plausible direct exposure. Natural-other complete averages −1.60%, hiding the two long sparse outliers.
- On VBMI the 18 software groups with a Quads plan and no modeled fallback average +0.43% across 36 complete cells without flags. The five control64 dictionaries disable Quads, yet four have eligible DFA rows. Their ten complete cells average +2.53% without flags. Three mix128 Quads handoffs remain. JNI rows 0 and 2 resume at 318 and 474, leaving 17,436 and 32,457 bytes with 1,052 and 2,410 distinct accepting ends. PyO3 row 14 resumes at 426 with 3,895 bytes and 185 ends. Their 384-byte prefixes contain 36, 30 and 33 ends, so adaptive11 still selects all three. JNI find_all_into at +13.56% CPU is plausible exposure. IDs at −2.65% and all four batch cells within 1% make a general software slowdown hard to establish. Other ISAs can choose different Quads plans.
- Static admission assumes a complete joined group walk. Group::independent_evidence may choose Quads first. A Quads handoff resumes at a scalar boundary in Index::evidence. PlainBlocks::visit and non-progressive visit_ids can reach the new scanner. Progressive IDs, direct witnesses, literal collectors and scalar plans retain their prior behavior. A first-position or batch plan can delegate to a complete scan. Flags on those contracts alone do not establish execution.
- The lexical model counts unique projected ends before output chains, raw checks, guard tests, retirement and counter updates. It estimates conditional work, not runtime invocation counts. Short remapped inputs below 384 source bytes can finish inside scan_normalized or hand over a smaller suffix. A fallback plan, an early exit or alternate projection can also reduce exposure. Candidate probes, independent sparse plans and prior ASCII-folded classification come from the staged fixture definitions and previously saved active.tsv. For controls held.py rules out an additional three-byte rare filter by exhausting all triples. The long Greek/Russian and Korean sparse rows have no such small-dictionary ambiguity.

## Decision rule and falsification

Adaptive11 preserves the old 384-byte ordered first block for complete groups with at least two such blocks. It switches on an average of at least one **owned** accepting state per 16-byte drain mask. This criterion derives from the work unit of the proposed drain. It remains a heuristic, not a measured break-even point. Sparse continuations test again after full 8 KiB blocks. A failed block has published no callbacks and can resume from its beginning. A delivered block resumes at its end. Direct smaller complete groups use the dense scanner. The model compares this rule unchanged and does not retune thresholds.

Across 687 long case-variety rows the prefix switches 633 times, covering 83.60% of bytes and 88.27% of lexical ends after the cut. Conditional medium case coverage is 99.30% of bytes across 2,175 eligible rows. Medium Korean tail512 and head2048 satisfy byte admission on up to 75 rows each. Only 32 of 75 rows exceed the earlier scalar cutoff. The other 43 contain no modeled scalar projection cut and should finish in the scalar path if its trie builds. All 69 sparse long rows clear this earlier cutoff. See scalar.txt. They deserve checks even if the long sparse losses disappear. A prefix burst in a sparse document can still select the wrong mode. A quiet prefix followed by dense content can leave a sparse collector working until the next block or overflow. Among actual dense documents Italian long case24 find_all_into rose 14.42%, so acceptance density alone cannot guarantee a win.

I also simulated discarding an unpublished block and restarting densely on its first six-lane step with two owned accepts. That repeats 29.01% and 35.18% of old transition columns on Greek and Korean tail2048 and 25.49% on localized rules. Medium Korean head2048 repeats 46.40%. I reject this restart design. Prefix delivery bounds repeated work to the ordinary history overlap without adding a separate pilot scan.

See stack.md for the integrated stack and SIMD review. See replay.md to reproduce the tables offline.

