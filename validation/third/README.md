# SIMD literal windows for Unicode dictionaries

Baseline 843829b never built a window filter when no literal was entirely ASCII. The four-byte hash and exact verifier already admit every UTF-8 byte, including anchors that begin inside a scalar. For each entry there is one anchor at a constant offset. A verified occurrence reconstructs a whole literal at its true start, and fallback resumes at the UTF-8 boundary at or after the unchecked anchor minus the maximum anchor offset. This preserves earlier contenders because a literal's first byte cannot be a UTF-8 continuation. A dense false-positive burst in test.patch exercises that recovery.

* v1.patch moved the ASCII-word requirement to the scalar plan, preserving the existing vector backend, width, density, and bucket-work checks. A full ASCII prefix rejection in the selector could duplicate the same work in the old scanner. A fallback on a Japanese witness could leave slightly fewer than 4096 bytes, losing the six independent DFA lanes.
* v2.patch stands alone against 843829b. It leaves ASCII starts to the DFA when all terms start with non-ASCII bytes. A single shared UTF-8 lead can occupy two of the four anchor bytes. We limited those dictionaries to one term per SIMD table row, a cost heuristic. It only chooses the scanner. Existing dictionary checks reject other high-collision cases, including these Greek, Hebrew and Hindi common-word fixtures. The independent VBMI census in anchors.tsv reproduces eligibility for the 24 natural dictionary shapes.
* v2 also allows unfiltered Start::NonAscii DFAs through the same witness probe and six-lane code as Start::Any. Start::NonAscii drops only complete ASCII blocks that cannot contain a start. A miss in the 16-byte probe drops no further bytes. For n remaining bytes and p equal to the maximum pattern length minus one, stride s is floor(max(n−p,0)/6), each lane is n−5s bytes wide and the last ends at n. If s is zero each lane covers the entire input. Otherwise adjacent overlap n−6s is at least p. Every match lies wholly in a lane. Bytewise equality of a valid literal cannot manufacture a match at a continuation byte. The witness contract allows any matching ID. Filtered DFAs, common-prefix searches and General tables retain their previous path.
* batch.patch applies after v2. It tests whether an interleaved batch with a non-ASCII start constraint contains any long row opening with a non-ASCII byte before choosing the regular vector suffix policy. The full DFA path retains cheap ASCII rejection. v3.patch includes v2, test.patch and this change. batch-test.patch adds the extra regression test used for v3 library validation.

## Natural data

Run from the study directory with Python 3.12. fetch.py fetches Universal Dependencies r2.16 train and test splits for Greek GDT, Russian GSD, Arabic PADT, Hebrew HTB, Japanese GSD, Chinese GSDSimp, Korean GSD and Hindi HDTB. Check the downloads with `sha256sum --check fetch.log`. Raw inputs and derived text stay out of the archive.

Prepare the initial English and German flow fixtures using the earlier archive/matcher-validation validation/kit/prepare.py script with /workspace/scratch/flow as its output argument. If needed, adapt the local paths in prepare.py and mix.py. Run prepare.py then mix.py, then check `sha256sum --check inputs-derived.sha256` and rerun anchors.py. The generator counts UD training word forms with numeric token IDs, at least two characters, only letters or combining marks and at least one non-ASCII code point. It ranks by frequency with SHA-256 tie-breaking and selects 32 frequent forms, ranks 513–600 and 96 forms seen once. Three distinct dictionary sizes avoid reliance on a single admission boundary. Frequency and size vary together, so their individual effects cannot be separated here.

Queries use test text, skipping casefold duplicates of training or earlier test sentences. Short rows are 12–110 UTF-8 bytes. Medium and long rows append sentences through 300 and 4096 bytes. Rows can occur in more than one panel. data.tsv gives actual counts and lengths. These eight sets guided the selector and are development data. This is a study of raw literal matching for small dictionaries. No production weighting or cross-language inference is intended.

* real, real-batch and real-build use 72 fixtures and their 24 distinct dictionaries. The four single APIs are is_match, find, match_ids_into and find_all_into. Batch APIs return owned outputs. The construction worker includes destruction.
* mixed combines the non-ASCII words with English text, English words with Unicode text, paired dictionaries on alternating rows, and both scripts in one document. Its mixed subset specifically uses a non-ASCII dictionary with English prepended or appended on alternate documents. The dual and split subsets have English and non-ASCII terms. ordinary is the English and German raw-literal control. ascii uses non-ASCII dictionaries and English text with non-ASCII bytes removed.
* std-clean covers both built-in varied seeds for four 32-term literal alphabets. scripts uses the older synthetic dense-script panel (including a Latin control) from flow/dense-inputs. The older std-v2 run overlapped an unrelated download and was excluded. ascii-clean repeats ascii with longer calibration. The controls do not imply CPU frequency or load was stable during every block. Review both clocks and the per-block data.
* batch-plans.py derives targeted checks for short CJK rows, ASCII text, ordinary Latin-script cases and mixed text. They include a second witness API. Do not pool them with the main panels.

## Measurement

Scripts assume a local tree/ checkout of 843829b. Set PYTHONPATH to scripts/perf in that checkout when running reports elsewhere. The detached tree is at 843829b with the earlier flow/kit/extended.patch workload harness and a candidate patch. The build helper calls cargo build --locked --profile bench -p matcher_rs --bench profile using CARGO_BUILD_JOBS=1. Build and measurement commands were pinned to CPU 4 of an AMD EPYC 9V74 VM with AVX-512 VBMI. The baseline worker is /workspace/scratch/batchlab/profile-horizon-char-tail, the matching engine with that same harness. Paths in helpers reflect this machine. Use separate output directories or fresh labels when repeating.

Run ./run real aa and ./run real v2 followed by python3 -B report.py real v2. Change real to other panel labels as needed. Default settings use two process pairs, four ABBA/BAAB blocks each and 2 ms calibration. For mixed, ordinary, std-clean and ascii-clean append 3 4 2 to the run commands. A/A uses the original worker twice. TSV records retain proofs, unit counts and raw clocks. report.py imports the repository's native_report and checks the schedule, common CPU and proof agreement. It takes the median log ratio within each process pair and then across pairs. Fixtures have equal weight. Both clocks report cost. Lower and higher counts require both clocks in every process pair to exceed that clock’s absolute 90th percentile drift in the corresponding A/A run. These are repeatability diagnostics.

Each newly selected vector index also retains 8192 eight-byte rows, one sixteen-byte entry per pattern and the SIMD masks. That is about 66 KiB of extra immutable memory per accepted dictionary. It costs extra CPU at compilation, even on some dictionaries that ultimately fail a density check. Results describe repeated queries with a compiled matcher. The effect of the additional memory on a large fleet of competing matchers is unmeasured.

## Correctness

The stable Rust library suite passed 239 tests with v2 and test.patch, then 240 tests with v3 and batch-test.patch. Clippy passed both times with warnings denied. The targeted test also passed using rustc 1.91.0. oracle.rs compares the optimized v2 and v3 libraries with str::find over 70 dictionaries and 23,520 documents, covering small texts, UTF-8 starts and suffixes, dense repeats, 64/65-byte patterns, transitions near thresholds, 65,536-byte texts, and single and batch contracts. It checks membership for arbitrary witnesses and exact sorted IDs and source spans for exhaustive results.

## Pilot results

The table reports geometric mean changes in CPU cost. A/A checks use the same inputs and baseline worker twice. The eight languages shaped the decisions. They are not a blind confirmation. Single-query results are from the v2 build, and the v3 batch changes affect plan selection only. Code layout can still change when recompiling. Recheck the integrated engine separately.

| Panel | API cells | Engine | CPU | Elapsed | Lower | Higher |
|---|---:|---|---:|---:|---:|---:|
| real | 288 | v1 | −37.76% | −37.83% | 205 | 17 |
| real | 288 | v2 | −33.43% | −34.03% | 192 | 8 |
| real CJK subset | 108 | v2 | −52.07% | −52.67% | 106 | 0 |
| real-build | 24 | v2 | +64.50% | +66.05% | 0 | 20 |
| real-batch | 288 | v2 | −23.55% | −23.84% | 157 | 16 |
| real-batch | 288 | v3 | −23.03% | −23.65% | 143 | 10 |
| ordinary | 72 | v2 | −0.15% | +0.08% | 3 | 1 |
| mixed | 180 | v2 | −13.28% | −13.42% | 64 | 1 |
| ascii-clean | 32 | v2 | +2.74% | +4.37% | 1 | 5 |
| ascii-probe | 40 | v2 | +19.05% | +19.93% | 0 | 8 |
| ascii-probe | 40 | v3 | +1.77% | +1.84% | 0 | 1 |

A short English-only batch with a Chinese dictionary took about 6 ns per document for batch_is_match at baseline, 26 ns on v2 and 7 ns on v3. When every term begins with a non-ASCII byte the full lanes can reject ASCII documents cheaply. The capped prefix scan disabled this rejection. v3 preserves it while retaining most of the savings on the main batch tests. The short CJK batch cross-check across 45 API cells moved from −2.51% in v2 to −0.54% in v3. The mixed probes changed by −4.85% and −5.01% respectively. Common Chinese dictionary construction and destruction rose from 4.0 to 12.1 microseconds in the v2 pilot. Short find saves about 35 ns per query on that dictionary, suggesting about 230 repeated searches to pay for setup on this host.

## Independent comparison with span.patch

This section uses v2 as baseline on both the direct comparisons and the controls. span.patch is an alternative to v2 against 843829b. It rejects repeated lead bytes in every anchor and samples up to 64 bytes to classify ASCII prefixes. Run span.py after the other generators, then verify span-derived.sha256. scan-span runs the direct comparison against the separate worker indicated in workers.sha256.

* The two gates select the same 17 of 24 natural dictionaries after the existing bucket cost check. Compare span-gate.tsv with anchors.tsv. All 24 selected anchors of the smaller synthetic Hebrew dictionary repeated the same lead. Rejecting that vector filter costs 82.20% CPU across its 12 scriptspan comparisons against v2. Every one cleared the drift threshold on both clocks in both process pairs. The larger 88-term dictionary already took the same DFA fallback.
* A non-ASCII lead is sufficient to select an appropriate scanner early, but metadata and punctuation can precede Unicode text. Among the 127 short Chinese documents, 17 start with ASCII and have a non-ASCII character inside the first block. The same is true of 16 of 75 medium and 2 of 13 long documents. On 72 naturalspan cells over Chinese, Japanese, Korean and Russian, using is_match and find_all_into, span reduced CPU by 9.32% and elapsed time by 9.53%. The 25 reductions and zero increases beyond both control thresholds support looking past the first byte.
* prefix is a sensitivity test using the same medium and long documents with a rotating short or block-sized prefix. Its 64 cells changed by −35.98% CPU and −36.45% elapsed time against v2. It intentionally emphasizes initial whitespace, numbers and links. The gain cannot be extrapolated to all text. A longer sample can also repeat the classification on entirely ASCII rows. The direct comparison for these variants leaves the lead-size tradeoff and the sample policy as separate engineering decisions.

The measurements favor keeping the batch mitigation, looking beyond a leading ASCII byte on complete blocks, and retaining a size budget before declining a repeated-lead dictionary. The notes concern exploratory variants. Integrated tests and the parent report govern the final engine.
