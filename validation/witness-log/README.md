# Independent literal witnesses

The starting revision is 5036736. Production patches only include matcher_rs/src and matcher_rs/tests. Each numbered patch applies directly to that revision. All profile binaries use the same external fixture extension from flow/kit/extended.patch. The shared profile-fencedext binary is 5036736. The shared profile-original binary is 0b44ee5, byte-identical to the rebuilt profile-flowhold0. Both use the same extension.

## Design

The scalar DFA has a dependent load per byte, so prior implementations raced independent lanes through long documents. A selective vector search can reject many bytes at once. The current vector path uses pair masks derived from the bytes of verified anchors, assigns buckets round robin, and checks the first few bytes independently with a DFA. On prose, false candidates and redundant checks can consume that advantage before a witness is found.

The compact mask experiment changes VBMI pair hashing to x − 2y. On this compiler, doubling a vector of bytes takes an add. Previously x − 3y required wide multiplication and extra permutes. A sixth pair links the first and fourth bytes, completing the six pairs of a four-byte anchor. The mask builder activates bit zero for ordinary anchors whenever there are no triples. A round assigns one word per available bucket. Among unused buckets pick a bit that is already set in two or more relevant cells when available, then one cell, otherwise any free bit. This keeps bucket sizes balanced and reduces mask density in a single pass. The old five pair tests and bucket assignment remain for non-VBMI targets. A mask only filters impossible candidates. Bucket selection cannot determine correctness as every hit requires exact verification.

Witness queries can terminate at the first verified anchor in any position. The independent verifier omits earliest-position ranking and successor checks. It charges at least one lookup per candidate, plus one check for each additional bucket entry. On a burst, the fallback retains the first unverified anchor and the complete preceding region from which it might be reached. A vector miss rules out every four-byte anchor, leaving only the final triple. The scalar tail is checked directly. The search delegation uses one vector eligibility test, then just the scalar search if the input cannot use vectors. Immediate hits can benefit from a short probe. Restricting the prefix DFA walk to a positive anchor at zero gives the common miss a single hash lookup instead of the full 16 dependent transitions.

## Experiments

| Variant | Change |
|---|---|
| 1 | Greedy masks minimize incremental product of column densities across eight buckets. |
| 2 | Also use VBMI x − 2y to reduce arithmetic. |
| 3 | Six pair tables for every vector backend. |
| 4 | Round-based bitwise reuse instead of per-word product minimization. |
| 5 | Dedicated witness verifier and shared exact entry comparison. |
| 6 | Five pair columns. Restore the original narrow table assignment. |
| 7 | Limit six columns and reuse to VBMI. Skip the 16-byte probe, exposing regressions for immediate witnesses. |
| 8 | Probe only when the first anchor passes the candidate mask. Add scalar-reference and every-lane tests. |
| 9 | Combine 8 with the short VBMI masked loads in partial-log/p5.patch. Both short and long documents now share the direct verifier. |
| 10 | Trial replacing the conditional DFA probe with direct verification of at most two first-anchor bucket entries. |
| 11 | Preserve the pre-existing 16-byte DFA probe on all long eligible texts and keep the new masks and direct verifier. |

masks.patch and verify.patch are the separate production changes in 8. combined.patch is 9. merge and merge.py reproduce its adaptation to masked loads after applying 8. The combined.test log covers all 80 search tests on the native host.

## Measurements

All builds and measurements use CPU 2 via taskset or native_pair.py. Source /workspace/scratch/tool-env and /workspace/scratch/business-results/env, then set CARGO_BUILD_JOBS=1. In the scripts, s is /workspace/scratch, b is the batchlab subdirectory, w is horizon/witness, l is horizon/witness-log. Run prep once in a new log directory, then gen.py, positions.py and choose.py to create the panels and external fixture links. testfast joins quick, bcost and synthetic. final joins targets, cost and synthetic. near joins quick and positions. For a numbered patch, start from a new checkout, apply the benchmark-only extension and the numbered production patch, then call batchlab/build horizon-wN gap-target profile. The cmd file contains run script arguments including labels and settings. Each worker checks signature and units.

The original corpus and the two six-language UD panels are from the validation archive. Reuse upstream license and attribution terms. Cases in targets use literals capable of the pair scan. Three lengths and frequent, midrank or infrequent words from each language give 54 fixtures, plus two original corpus and two varied cases. Each runs both is_match and find_any. Generated synthetic cases have 64 independent random documents per case, exactly zero or one verified matches per document, and include repeated misses at all but the last byte. The positions panel isolates zero, shifted prefix and mixed early witnesses on medium and long rows. These generated cases are controls and do not estimate production prevalence.

Exploratory results use four blocks of 3 ms per sample and one fresh pair unless otherwise recorded. An early build-cost diagnostic bcost2 overlapped compilation and should be discounted. Short screens are sensitive to CPU contention. Use the final matched schedules for comparisons. The final panel uses two independent process pairs, four blocks each and 4 ms samples. The report.py helper summarizes rounded development logs. summarize.py reads raw samples through scripts/perf/native_report.py for process-pair medians, same-panel A/A drift and equal fixture weights. The final-old comparison uses the matching subset of final-aa for the new reference's A/A drift. Prior branch results are descriptive.

## Frozen recommendation

Apply recommended.patch against 5036736. It is identical to direct.patch and 10.patch, and includes the p5 partial-vector scanner and updated tests. The search tests on this exact source are logged in 10.test. The primary workspace is untouched.

While version 9 reduced the number of prefix walks, version 10 avoids the separate DFA probe entirely for vectorized packed window searches. Before setting up a vector it can verify up to two entries in the first anchor bucket with the same exact comparison as the vector scan. All unresolved candidates are still covered. Inputs using a masked partial vector have already ruled out an initial scalar candidate as part of scanner selection. On a short scalar fallback, vector eligibility is not checked a second time.

The exploratory screen in 9.log, 10.log and 11.log includes the same first thirty cells. The six-language portion consists of 26 cells, with the long cases overrepresented. Version 10 cut their geometric mean is_match CPU cost versus 5036736 by 40.0%, compared with 38.4% for version 9 and 30.0% for version 11. The long midrank changes are −44.6% for 10 and −22.2% for 11. Across both original long English cases version 10 cut CPU cost 38.9% and version 11 cut it 30.7%. The two varied cases improved 21.3% for 10 and 9.3% for 11. These one-pair screens demonstrate a direction only.

The two-pair 48-cell positions panel is in comparison.report. Version 10 cuts CPU by 13.75% overall, improving 22 cells beyond both A/A drift thresholds and worsening 9. Version 11 cuts CPU by 10.37%, improving 17 and worsening 4. Version 10 costs 66.68% more CPU on the eight synthetic long-document cases with shifted witnesses in the first sixteen bytes. The same eight dictionary designs with starts distributed from 0 to 63 improve 47.52%. Exact zero-offset witnesses improve 30.31% across both lengths. Equal numbers of each placement are a stress test, with no assumed production weights. Version 10 offers the stronger representative results.

The larger 226-cell final-aa and final-ab runs, ab.report and old.report describe version 9 only. They verify the wider changes to buckets and validation shared by the two later alternatives. They must not be attributed to version 10.
