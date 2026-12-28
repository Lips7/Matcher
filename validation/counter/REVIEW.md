# Independent review of joint scans and early witnesses

**Keep the folded UTF-8 DFA, growing evidence windows and bounded waits. Leave both follow-up prototypes out.** I found no incorrect answers. I did find a repeated cost when a few common positives each trigger many rules with different vetoes.

## Correctness

* In 102a6cc the generated key bit includes non-ASCII scalars with ASCII output. Four distinct ASCII starts exclude a byte-exact shared prefix. Stream and Shift still require entirely ASCII terms. ASCII case preserves offsets and word status. Raw candidates reject uppercase bytes on borrowed views and compare exact source bytes on projected views.
* In 6da1dc6 incomplete windows defer hits ending in the final source scalar. The next suppresses earlier source ends, including expansion duplicates. Identity offsets cover equal-width single-scalar replacements. Otherwise four source bytes per matched byte suffice since normalization emits at least one byte per scalar. Four more bytes retain a left neighbor. A zero skip still progresses through geometric growth. Long patterns and deleting pipelines restart with cleared proofs and counts.
* In 570479f a wait slot records an unvetoed rule with one missing fact. The full ID check prevents false positives on collision. Proofs are monotone and the live mask resets with them. Displaced candidates retain their nominations. In these x86-64 builds readelf -sW shows query::SCRATCH grew from 424 to 944 bytes per thread. The wait table needs no heap allocation.
* 116b710 adds tests. See ../critical/REVIEW.md for the earlier vector audit. I tested native x86-64 only.

All four supplemental Rust tests passed against 6da1dc6 with ../results/last/many.patch. Production 570479f writes the same slot count as u32::BITS. The tests cover 77,184 normalization key and alignment combinations, 3,240 known boundary and count answers through width 65 including four-byte 𝕒→a, and 2,304 collision, veto and scratch reuse cases with known answers including batch witnesses. On another 6,610 documents the joint folded plan agreed with independently compiled raw and transformed scopes. Those scopes share the underlying matcher.

## Single-document is_match

The new panel uses five families of 256 guarded rules from ASCII training vocabulary, alternating raw and normalized scopes. Each has six languages and three lengths from the existing Universal Dependencies panels. The shared-trigger family pairs eight frequent words with 32 distinct exclusions each. Reversing their roles gives the shared-exclusion controls. The others use a rare second word, four required words or six required words. All 90 fixtures took the joint folded path. These are new rules on previously seen text.

| 90 cells, CPU change | Short | Medium | Long | All | Lower / higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| 102a6cc → 6da1dc6, growing windows | +0.16% | −22.18% | −20.99% | −14.92% | 43 / 2 |
| 6da1dc6 → many, bounded waits | +1.10% | +0.67% | −2.99% | −0.42% | 6 / 1 |
| 6da1dc6 → many plus runtime recheck flag | +1.61% | −2.71% | −7.18% | −2.83% | 18 / 0 |

Growing windows saved 58.40% CPU on long rare pairs and 30.46% on long four-term rules. **Long shared-trigger veto queries rose 12.97% CPU and 17.16% elapsed.** Every language was slower on CPU and two exceeded both drift thresholds. With triggers and vetoes reversed, long queries saved 3.64% CPU. Waiting alone helped long four-term rules by 9.22% and cost 0.95% on six-term rules overall. The one repeatable increase was a medium shared-exclusion query.

## Follow-up

Every growing cut calls matching_indices before discarding vetoable rules. The runtime trial skips these checks until a positive nominee has multiple missing facts or a wait slot is overwritten. The static version skips them when the compiler finds no positive-only conjunction. Both retain the complete final pass. I measured each directly against many, adding the established logic, mixed and ordinary fixtures for 216 cells.

| CPU change | Shared triggers, medium | Shared triggers, long | Short, all families | Other 198 cells | All 216 | Lower / higher |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Runtime | −16.51% | −17.49% | +2.51% | +0.76% | −0.30% | 24 / 21 |
| Static | −14.83% | −17.01% | +1.98% | +1.69% | +0.60% | 15 / 19 |

All twelve medium and long shared-trigger cases improved in both trials. That family accounts for the apparent overall runtime benefit. Fourteen of 72 short cases slowed beyond drift with the runtime flag and none improved. Code layout may explain some changes, especially in short cases where no recheck runs. Removing blocks with any elapsed/CPU ratio above 1.15 retained all cells with at least two blocks per pair. Overall CPU moved to −0.31% and +0.59% respectively. See sensitivity.py.

The runtime code is in conditional.patch against 6da1dc6 or revisit.patch incrementally against 570479f. The latter passed 236 tests including four extras. static.patch is incremental against many and passed all 234 tests including the same four extras.

## Remaining research

Local anchors bypass the general wait table. In ../history/logic.tsv every German long document has a positive conjunction and 22 of 23 can settle within 512 bytes. The old anchor path only finished singleton witnesses on nomination. Reopen early proof here, with veto, fanout and miss controls. Avoid any language-based decision. For further work, measure how often a shared veto can eliminate every remaining candidate without visiting all subscribers and how much full projection survives earliest-position queries with early hits. Reversing the older decisions on a full two-byte transition matrix, serializing ordered lanes, unconditional mixed raw probes or promoted bitmaps lacks a new cost argument. See ../history/REVIEW.md.

## Reproduction and limits

Use a disposable detached 6da1dc6 checkout in ../counter-tree and an empty /workspace/scratch/horizon/counter containing these scripts and patches. Apply /workspace/scratch/flow/kit/extended.patch equally to all benchmark builds. From the checkout run each script with taskset -c 4 bash ../counter/NAME in order bs, campaign, test, conditions, controlrun, applied, staticrun. Use the existing tool-env, one Cargo job, counter-target, two prepared UD panels and ../scope-log/ordinary. Keep data/, controls/ and binaries local. data.sha256 lists generated hashes.

Run taskset -c 4 python3 -B ../counter/summarize.py for grouped and per-cell summaries. old-cases.tsv stores 6da1dc6 as side zero and the 102a6cc scanner as side one. The script reverses those log ratios for chronology. Each run uses native_pair and native_report with two process pairs, four alternating blocks each, 3 ms targets and matching workload proofs. The summary averages paired median log ratios over equal-weight cells. Lower and higher require both clocks in each pair to exceed the same-executable 90th-percentile drift. CPU and elapsed drift were 4.35% and 6.75% on 90 cells, 4.23% and 4.59% on 216 cells. This is a descriptive screen on a shared VM. Other work ran on separate logical CPUs. No traffic mix or cross-platform latency is inferred.
