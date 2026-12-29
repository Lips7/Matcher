# Raw spellings changed by NORMALIZE

Mixed compound dictionaries can share a full scan even when some raw spellings change during normalization. Use the budget previously spent on the merged identity dictionary to index normalized keys. Each hit still checks the original spelling in its projected source interval. Keep both ordinary dictionaries for early witnesses.

## Decision

Favor this design for reused dictionaries. A merged-only plan has substantial full-scan gains but sacrifices cheap witnesses. The third-group plan retains the original early-return path and recovers almost all that full-scan gain. It costs extra compilation time and can increase retained memory for individual dictionaries. A service rebuilding dictionaries every few documents or spending most CPU in boolean queries should account for those costs.

All changes below are paired CPU time ratios. The cell mean is the geometric mean across case/API cells. Equal-call costs weight those ratios by the baseline CPU time per document. The first two rows compare the original merged-only prototype to e5f9782 and then to e5f9782 with lean.patch on both sides. Other rows use that same lean baseline. Build measures construction and drop. All sizes and lengths use the same four timed APIs. A minus sign means less time.

| Prototype and single-query cases | Cell mean | Equal-call | is_match mean | Build mean |
| --- | ---: | ---: | ---: | ---: |
| trial, Greek and Russian | −15.96% | −22.75% | +11.37% | −46.58% |
| merged, Greek and Russian | −17.97% | −18.15% | +8.62% | −39.55% |
| compact, Greek and Russian | −23.54% | −30.11% | +12.96% | −42.53% |
| third, Greek and Russian | −26.70% | −30.16% | −1.56% | +6.57% |
| third, Korean affected subset | −30.34% | −26.13% | +3.46% | +28.01% |
| third, exact case in de/en/el/ru | −14.35% | −17.81% | −0.05% | +10.02% |
| third, shuffled expressions in uk/bg/hy | −20.34% | −23.69% | −2.71% | +21.48% |
| third, reserved seven languages | −8.46% | −14.86% | −0.40% | −2.92% |

Within the reserved seven languages, the 168 cells with changing raw spellings improved by 13.16% on the geometric mean and 17.53% at equal call counts. Of these cells 97 exceeded the faster threshold and none exceeded the slower one. The 84 stable cells changed by +1.73% and +0.52% respectively. A separate control on short input with the other 33 original dictionaries gave +0.98% geometric mean and +0.67% at equal call counts across 132 cells.

Third also reduced batch CPU by 25.97% in Greek/Russian and 28.63% in the affected Korean subset. The two Greek/Russian complete position queries improved by 33.82% and 36.25% in single mode. One of 144 single cells increased consistently beyond A/A drift, Greek short head512 IDs at +10.02%. Two Korean short is_match cells increased by 11–14%. There is no assumption of a production API or language mix here.

All eleven flagged single cells were repeated separately with fresh A/A controls, three process pairs, six blocks and 6 ms targets. The four novel-family flags did not repeat. In particular the initial Dutch short 24 ID result of +59.43% became +0.40%. All seven natural flags repeated. Greek short head512 IDs took 12.71% more CPU, Korean short tail512 and tail2048 is_match took 9.86% and 10.31% more CPU. Four short Hindi and Arabic control cases increased by 4.11–8.58%. Measured over the second sample, the seven regressions cost an estimated 8–70 ns per call. Those stable groups also execute the shared scanner, so the added spelling check or instruction layout can affect them. The study does not isolate these effects. See results/retest.txt.

Across 12 Greek/Russian dictionaries, the extra mean build cost of 290 μs amortizes after approximately 68 equally distributed single calls, or 1174 short calls. The corresponding estimates for three Korean dictionaries are 605 and 5957, for de/en/el/ru 28 and 417, and for uk/bg/hy 58 and 1224. These estimates weight each case and API equally and assume dictionary reuse. A single Greek tail2048 build contributes most of the Greek/Russian premium. See results/trade.txt for individual sizes, weighted by baseline CPU times from the paired runs.

The allocator benchmark measures requested bytes in untimed dev builds. Retained heap summed over these groups changed by −17.11%, −2.09%, −21.58% and −4.59% respectively. The Greek and Russian head512 dictionaries used an extra 242 and 216 KiB each, up about 38% and 36%. A full remap adds a 16-byte optional spelling slot per row and copies changed spellings. Every dictionary gains a 16-byte slice header on this host. These are requested allocator bytes. Resident memory also depends on the allocator and OS.

## Designs and correctness

* trial.patch contains only product changes from e5f9782. trial-tested.patch adds internal differential tests. merged.patch combines the latter with lean.patch. Raw facts and guards stay in the original spelling buckets. Each row receives a normalized search key and the posting lists move with those keys during sorting. Equal resulting keys preserve distinct patterns, guards, counts and vetoes. Only pure NORMALIZE with a nonempty replacement per scalar and raw words bounded by MAX_OVERLAP_PATTERN is eligible. The current map has 6432 keys, with no empty outputs or outputs changed by a second application. The builder declines any unstable already-transformed key.
* A complete exact raw source spelling produces precisely the length of the normalized key. A hit beginning or ending inside an expansion would leave extra bytes in that projected source interval. Exact source equality excludes those partial hits. A transformed subscriber checks the transformed interval independently. Width-changing folds preserve source order. Candidate match order still uses the existing end-ordered evidence scanner.
* compact.patch is a combined diagnostic. It admits the existing dense DFA for all non-ASCII starts within a 1 MiB transition budget, restores eligible ASCII-folded indexes with the early unchecked shortcut disabled and halves the initial witness window. Greek/Russian 128-rule losses disappear on the non-boolean calls, while Greek long head512 is_match increases by 183%. The combined experiment cannot attribute each gain to one edit.
* third.patch restores the original witness groups and uses the third group only for scans requiring complete evidence. It also removes the optional routing array from remapped groups. All prototype patches are standalone diffs from e5f9782, including the lean changes where stated. The third-group prototype is the source of the third timings and memory data.
* port.patch is the integration candidate against 14e0561. The ordinary single joint plan still requires stable raw terms. This port specifically requires an unstable raw key for remapping and falls back to the old identity planner if the remapped index fails. It excludes remapped rows from independent prefix probes. Full scans of remapped groups enter scan_folded directly, bypassing folded_presence and uncounted_folded. The separate groups continue to handle is_match and find_any. This port was tested separately. Its timings can differ from the third prototype.
* The dedicated release oracle compares the mixed matcher to two independent single-scope matchers. It checks boolean, admissible arbitrary ID, minimum (start,end,id), every ID and every full proof in single and batch forms. It covers 261 mixed fixtures with 18,564 document/fixture pairs, including repeat documents across configurations. QA logs record these runs for merged, compact, third and port. The 14e0561 port passed 254 unit tests and Clippy with all features for the library and tests. Port tests additionally cover ASCII case aliases with and without guards, vetoes and exact source spelling across short and long inputs.

## Scope

The census is of generated mixed-expression families. The harness assigns alternating rows to raw and normalized scopes. In the original challenge, guards and vetoes appear in the raw half, choices and counts in the normalized half. A changing raw key occurs in 15 of 48 dictionaries, consisting of all Greek and Russian sizes and three Korean sizes. Seven other prior panels have no changing raw key among their 99 within-panel distinct dictionaries, with overlap possible between panels. The opportunity therefore depends on source spelling and the use of mixed expressions.

The novel generator retains exact case, deduplicates normalized keys and distributes each operator across both scopes. The timed de/en/el/ru family includes 9 changing and 3 stable dictionaries. The reserved es/fr/it/nl/pt/ro/sv family includes 14 changing and 7 stable dictionaries. The language generator shuffles expression types in both scopes for six additional changing dictionaries in Ukrainian, Bulgarian and Armenian. Training words and held-out texts come from the same UD preparations as the parent experiments. These are synthetic expressions over ordinary words and texts. Repeating documents under new rules, lengths or APIs does not create independent samples of production traffic.

## Rechecking results

From this directory run the following with Python 3.

    python3 -B analysis.py
    python3 -B sensitivity.py
    python3 -B trade.py
    python3 -B retest_report.py
    python3 -B check.py third natural-s

These commands reproduce results/analysis.txt, results/sensitivity.txt, results/trade.txt, results/retest.txt and results/natural-s-third.txt. The optional dense.py takes the parent experiment's runs directory. It compares the independently paired lead and rows experiments over these same subsets. The earlier dense scalar rows experiment added about 4.67% geometric mean time to the 108 non-boolean Greek/Russian cells relative to lead. The separate plain-literal full-table design does not apply to this mixed-expression experiment.

Except for the flagged repeat panel, paired runs use native_pair.py pinned to CPU 1, two independent process pairs, four alternating blocks each and 3 ms targets. For each block native_report.py takes the log ratio of the two sums per side, then the median over blocks per pair and the median across process pairs. A/A controls match the CPU, schedule, units and proof. Each panel reuses the same A/A run for variants with the same baseline. The faster/slower flags require both clocks in both process pairs to exceed the panel's 90th percentile absolute A/A drift. This descriptive screen is sensitive to noise. The weighted and replay columns use per-side baseline marginal medians and paired CPU ratios, weighted by one document or the complete pass. The sensitivity table varies the share of is_match while splitting remaining calls equally among the other three methods. The trade table divides mean build premium by mean per-call savings, rounding up where savings are positive.

To repeat the independent oracle against another local build, run run_mixed_oracle with the Cargo JSON log from its bench build. Supply alternate data root directories after that argument if the original scratch paths are unavailable. The script links the existing matcher_rs library and checks the fixtures in each root's external directory.

The shell launchers preserve the original workspace paths. The build executable was produced with the external benchmark harness in extended.patch and the listed standalone patch. results/labels records worker choice and sample settings. results/builds.txt gives source and binary identifiers. Inputs, compiled workers, caches and worktrees are omitted. The generators and SHA-256 manifests identify the external data. The plan files also describe unmeasured variants. Only runs with paired TSVs count as timing evidence.
