# Batch SIMD witness experiment

All source diffs apply independently to revision 0b44ee5. Benchmarks use CPU 2 and the locked bench profile with a single build job. Negative percentages favor the candidate. No other worker was intentionally assigned CPU 2, but other vCPUs were busy. Small differences in the short exploratory screens require repeat measurements.

## Reproduction

The baseline profile-flowv0 and profiles v1 to v8 include the archived validation/experiments/filter/benches-extra.patch for access to the synthetic filter suite. A matching copy is included as benches-extra.patch and only touches benchmarks. None of the vN.patch files include it. The script b saves each source diff and calls the shared build helper. All native samples are written with scripts/perf/native_pair.py, one worker per side on CPU 2 and alternating ABBA and BAAB blocks. Matching workload units and result proofs are required. The m script accepts variant number, panel file stem, milliseconds, baseline and candidate labels, worker pair count, block count and output stem. For example, m 6 std 4 flowv0 flowv6 2. The quick screen uses one worker pair, four blocks and 3 ms samples, including v0-quick as a same-binary noise check. The repeated std panel includes both witness APIs, English and Chinese corpus cases, generated varied inputs and batch shape controls. The sum.py helper summarizes rounded CPU ratios from the logs. The raw TSVs retain every trial.

## Design notes

The batch scan interleaves four DFA rows until no full group can be formed. At most three rows remain. An early-hit probe already walks those rows before spreading a single row across independent DFA lanes. A selective vector filter can rule out a substantial part of that remaining work. After one maximum pattern width, every live prefix begins within that probe. Resume from its last maximum-width-minus-one bytes. The nibble filter certifies uneventful starts directly. The pair filter certifies anchor positions, so subtract its maximum anchor offset to keep all untested starts. Both filters preserve the short untested vector tail. The DFA remains responsible for all hits. This approach cannot speed uniform simultaneous misses that never enter the drain.

| Variant | Approach |
|---|---|
| v1 | Try the vector filter before the existing drain probe. Every remaining early hit also paid for the filter. |
| v2 | Also filter four live rows after 32 joint transitions. The extra state in the hot loop slowed unfiltered and short workloads. |
| v3 | Move the filter behind a short drain probe. Pass an optional filter on the BatchDfa. |
| v4 | Extend v3 to full-group skips every 64 transitions. Penalties on short and unfiltered cells persisted. |
| v5 | Resolve the filter lazily after the original drain probe using a callback. This protects early hits better, but alters some long scans. |
| v6 | Defer filter selection until drain. Limit it to remaining lengths under MIN_BLOCK_BYTES and use a 16-byte minimum probe for those rows. |
| v7 | Test v6 with direct Boolean projection, avoiding a pattern lookup that still performed a bounds check on hits. |

## Candidate and tests

The review.patch file is the complete formatted v7 candidate including tests and comments, for use on 0b44ee5 without any benchmark changes. The vN.patch files capture the exploratory source edits before formatting and without new or adapted test calls. Build v7clean uses the formatted candidate without the benchmark patch, and profile-checked is its direct reference. CPU affinity and the benchmark data environment were set before compiling and before measurement.

The targeted command cargo test --locked -p matcher_rs --lib batch passed 13 tests including 6,100 generated checks of probe crossings, scalar tails, non-ASCII and false positives in the new test. See test7.log. The candidate uses only existing checked SIMD backends. It does not change the four-lane loop, build new indexes or allocate per row.

The standard v7 comparison used 2 pairs and 4 blocks at 3 ms. The 144-cell extra comparison used 2 pairs and 4 blocks at 4 ms. It crosses the archived filter-held English, mixed and random generators with 8, 32, and 128 terms, and natural, scattered, mostly-hit, early, dense, near, bursts and prelude workloads. Early and dense include immediate-hit rows. Mostly-hit and bursts concentrate the uneven drain workload. For both witness APIs the extra comparison shows a −13.47% geometric mean CPU change and −6.00% median, with 87 cells below −5% and 2 above +5%. Uniform early-hit median is −1.28%, dense median +1.69%, mostly-hit median −23.43%, scattered median −20.45%. The standard panel shows −6.17% geometric mean and −0.86% median, with 16 below −5% and 2 above +5%. These are targeted panels and should not be generalized to overall workload prevalence.

The quick, standard and extra v7 panels identified six cells above +5%. The outliers panel repeats those cells with 3 fresh worker pairs and 5 blocks of 8 ms each on flowv0 against flowv7, and separately flowv0 against itself. Prior screens retain their original votes.

The mk scripts are design scratch files. Use the saved patches to reproduce the actual sources. For tests on the final source, the review.patch file already includes all changes. The profile-flowv7clean binary is from that source without the archived benchmark patch. The v7clean-std and v7clean-rows panels use two fresh worker pairs, four blocks each and 4 ms samples. The rows panel compares baseline per-document methods with candidate batch calls for each selected chunk size. The primary panel compares both sides in batch mode and uses three pairs, four blocks each and 4 ms samples.

## Controlled retests

* On the v7clean-std panel (70 cells), the geometric mean CPU ratio fell 6.68% with a median of −1.12%. The two losses above 5% were Han cells. On the subsequent v7clean-primary repeat, both returned within ±2%. The primary study included 36 cells covering both witness contracts. Its worst result was +3.58%. Against the baseline's per-document queries, eight-row ASCII-32 CPU changes were −17.23% and −22.33% on varied, −11.57% and −19.08% on varied-holdout. The 24-row ASCII-32 batch still costs 53–68% more CPU than serial despite improving by 10–13% over previous batch. Han-32 eight-row cost stays about 60% below serial.
* The checked-aa panel is the same binary and std plan, using 3 ms instead of 4 ms samples. The CPU p90 drift factor was 1.0294. See clean-report.log for paired group statistics using scripts/perf/native_report.py. The outliers repeats show two persistent early-hit regressions at 96 and 192 bytes with 8 rows on batch_is_match, +16.63% (12.63 to 14.58 ns per row) and +5.72% (13.55 to 14.32 ns per row). See v7-outliers.log. All six outlier cells were also measured on the same flowv0 binary, with CPU p90 drift factor 1.0315.
* Variant 8 restores the original minimum drain size before switching to the short vector probe. The filter is fetched only on the first qualifying row in the drain. The archived synthetic benchmark patch is enabled on both sides. The v8-outliers, v8-quick and v8-std runs use four blocks with respectively 3 pairs at 7 ms, 2 pairs at 4 ms and 2 pairs at 3 ms. The standalone candidate with all tests is review8.patch.

## Recommendation

The four standard outliers returned within ±3.3% in the rechecks. Two dense, eight-row batch_find_any cases still showed small penalties. Separate four-pair, six-block 10 ms samples (v8-dense and v0-dense) showed +5.76% on English-32 and +3.05% on random-8, about 0.94 ns and 0.33 ns per document. Keep this tradeoff and the larger-batch serial gap in mind. See v8-summary.txt and v8-report.log for the main comparison and matching controls.

Use review8.patch for integration trials. All 13 targeted tests passed (test8.log). The v8-quick panel has −10.51% geometric mean CPU, −5.77% median and 23 of 43 wins above 5% with no losses that large. The older six outliers are within 5% on v8, including +0.31% at 96 bytes and +4.85% at 192 bytes. The v8-std panel has −5.96% geometric mean, −1.17% median, 17 wins and 4 losses over 5%. Four eight-row ASCII-32 cells improved by 53.12–57.30% over the old batch, and by 6.41–10.61% against per-document calls. The 24-row ASCII-32 workload remains 55–70% slower than serial. Han-32 retained its lead over per-document calls.

The v8-extra measurements cover all 144 synthetic cells, two fresh pairs, four blocks and 4 ms samples. The CPU geometric mean changed by −13.76%, the median by −6.74%, with 93 wins and 2 losses above 5%. Uniform early hits had median −0.62%, dense +1.79%, scattered −22.95%. This encompasses many dictionaries and length distributions. With no drain work, instruction layout can affect measured performance despite an unchanged scan loop. The v8-rows panel has the same sample settings as extra. The v0-std same-binary control has the same settings as v8-std. Cells above +5% in quick, std or extra are repeated in the rechecks panel with 3 pairs and 4 blocks of 7 ms, including a matching flowv0 vs flowv0 control. The raw comparison, control, and repeat outcomes are all retained. File executables.sha256 identifies the executables. Timing and workload equality do not substitute for the unit tests.
