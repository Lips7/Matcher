# Batch filter dispatch screens

All experiments use edb357f and the locked profile bench. A single profiling binary warms one scenario and responds to requests for an equal fixed number of passes. The tests call the existing API with owned outputs, including deallocation and a count reduction. The development and previously seen held suite use their original fixtures. These are exploratory Linux timings on EPYC 9V74 CPU 3 with other workers on other vCPUs. Retest on the merged executable and on an idle host before drawing performance conclusions.

## Reproduction

Start each build in a fresh checkout of edb357f. Enable MATCHER_BENCH_DATA with the original pinned data, then apply the files below. Build with cargo build --profile bench --locked -p matcher_rs --bench profile. The build script here uses Cargo JSON messages to save the executable under the chosen name. It also saves the source diff before any cleanup. Files ending in -standalone.patch omit the diagnostic log and include any test updates.

* For base, unconditional and probe apply benches.patch. The latter two add their respective source patches.
* For clean, diag, skip, balanced and isolated apply benches-extra.patch. Apply the chosen source patch, which includes the same one-time build diagnostic (env.patch). This optional check occurs only during construction outside the timed window. The clean build includes the diagnostic and no query change. The diag build uses the first probe. The synthetic shapes all call proof::validate before sampling. diag.info records the observed scanner and filter presence.
* Run python3 cells.py to regenerate each list of selectors. Use the original scripts/perf/native_pair.py with the matching pair, list and settings from screen. The table.py helper prints rounded paired CPU percentage changes followed by baseline CPU nanoseconds per row, with columns in the order existence, earliest range, IDs, all ranges. The section headed balanced-8 used CUSTOM_N=8 to select only the first eight documents of the varied suite, not the whole suite split into chunks.
* The raw TSV retains all pass counts, trial order, result proofs, worker CPU and Rust elapsed times. The warmup and fixtures are excluded. Controls share the same executable where indicated.

## Cases

A deterministic dictionary stream and a separate document stream select ASCII lowercase words of 4–9 bytes. The mixed dictionaries insert a UTF-8 scalar in a third of their words. The English fixtures instead choose words of at least four bytes from en-1024 and lowercase spans from en-long. The banking case uses common unstemmed dev terms. The held generator changes both random streams and uses the held documents. Existing varied cases retain their own original generators.

Uniform early, delayed, dense, repeated, near-match and false-alarm batches are measured separately. Scatter rotates early, late, middle and two ordinary documents. Skew uses a medium row every eighth document and 24-byte rows otherwise. The mostly case inserts hits at byte zero in fifteen of sixteen documents. Bursts puts all ordinary rows first, then dense repeated text. Cluster puts all ordinary rows first, then single early hits. Ragged puts a medium ordinary row every sixteenth document with short early hits otherwise. Prelude introduces a dense region after byte 96. Offset inserts a word at byte 80. Default batch size is 64.

## Trial names

* unc-shape and unc-length compare base and unconditional with 4 blocks at 6 ms. A new compile overlapped the final few unc-length rows. Use these only for initial scale.
* probe-shape compares base and probe with 4 blocks at 6 ms. masked-shapes compares clean and diag with the same settings.
* skip-shape and skip-masked compare clean and skip with 4 blocks at 4 ms.
* balanced-shape and balanced-masked compare clean and balanced with 4 blocks at 4 ms. balanced-8 uses 4 blocks at 5 ms.
* isolated-shape and isolated-masked compare clean and isolated with 4 blocks at 4 ms.
* capped-shape and capped-masked compare clean and capped. quarter-shape and quarter-masked compare clean and quarter. Each uses 4 blocks at 4 ms.
* independent-v5, risk-v5 and tiny-v5 compare clean and isolated with the local pairs.py script. The script launches two fresh worker pairs with reversed launch and first-block order. Each pair uses 4 blocks at 6 ms per sample. tiny-v6 compares clean and capped at 5 ms. independent-v7 and risk-v7 compare clean and quarter at 5 ms. The new generator seed and held English spans first ran on isolated. Later reuses of the independent list are validation, not an unseen holdout.

## Hidden controls

Run adversary.py, then the adverse script with the candidate binary name. Each named input directory supplies an alternate dictionary and a set of 64 documents of 768 ASCII bytes. For convenience the script uses the filter-held banking loader with MATCHER_BENCH_DATA set to that directory. This test has no banking messages. dev/bank.txt holds 32 distinct literals of length 5–9, and holdout/bank.txt holds the 64 generated rows. Script filenames and the printed labels identify each case. Each uses two fresh worker pairs with 4 blocks per pair at 5 ms.

The all-false control changes every final byte to #. The first and last two rows in ends cases are clean random text and the middle 60 rows have dense hits, one initial hit, or dense near misses. Common cases have 192 clean random bytes followed by dense hits or dense near misses. Long-common cases have 384 clean bytes. The extra shared.py and shared scripts replace those random prefixes with one byte-identical English prefix to test the same effect with a literal common prefix. The sparse-ends-and-middle case adds clean rows at both midpoints to otherwise dense text. Run python3 disclose.py isolated capped quarter for an overview.

## Prototypes

* unconditional uses per-row SIMD whenever one document has at least 64 bytes and a filter was compiled. It costs more than three times as much on some uniform early-hit cases.
* probe checks the first two eligible rows in the first eight and falls back on any clear sample. It fails when sparse rows occur before dense or early documents.
* skip retains interleaved DFA cursors and advances each new row past a candidate-free prefix. A short skip suppresses the optimization for the next seven qualifying documents. This experiment performed badly on heterogeneous lengths, including over 40% losses in varied ASCII existence on both seeds. Do not retain it.
* balanced examines complete vectors in the first 192 bytes of medium rows at each end of the batch. It retains four-way DFA scanning if either end shows too many candidates. This introduced broad regressions even on unchanged paths in batch_find_all. isolated makes the same decision in a separate out-of-line helper. This alleviated the broad code generation penalty, but it still misclassifies sparse endpoints and dense tails after a clear prefix.
* capped checks groups of eight at the front and back, both in forward order. It skips sampling below sixteen documents. This fixes most eight-row overhead and one of the endpoints controls, but the prefix is still too short to detect later false positives.
* quarter samples the central eight rows of each batch half, checking at most two medium rows per neighborhood. It scans their complete vectors until the first candidate or the final 64 bytes, preserving early-hit and false-positive-heavy batches on the interleaved DFA. A qualifying sample in each half selects the existing per-row scanner. The sample solely selects a scanner and does not certify a match or discard evidence. Sampling cannot protect against all possible row orders.

## V7 outcome

The combined source and unit-test change is v7.patch. The separate files are quarter-standalone.patch and quarter-tests.patch. These source files exclude the diagnostic. The four query batch unit tests passed in the noninstrumented source tree. Check quarter-test.log. The warm workers measure clean versus quarter. Neither binary includes a specialized benchmark path in the scanner.

The 100 previously seen validation cells in independent-v7 used 25 inputs times four primary batch APIs. Their geometric mean CPU ratio changed by −44.59% and their median by −44.61%. 52 cells won over 5% and none lost over 5%. This panel concentrates on filter-eligible dictionaries. On the 32 English rows the geometric mean saving was 8.72% and the median change was +0.13%. All four English wins over 5% were the same 8-term, 283-byte case. The rest of the large aggregate gains are on generated ASCII or mixed dictionaries. The 24-document varied ASCII-32 case used 43–55% less CPU across both seeds and four primary contracts. Do not generalize these proportions to production prevalence.

The 80 risk cells had a +0.88% geometric mean and +0.11% median CPU cost change. Three observed regressions over 5% retained their original votes. All 17 unique regressions over 5% selected across the quarter-shape, quarter-masked, independent-v7 and risk-v7 runs were rerun as tails-v7 with two fresh pairs, six blocks per pair, 12 ms samples. None still exceeded 5%. The largest remaining cost was +4.91% for the repeated 32-term ID case. The original small-sample results and the repeats are both retained. Run python3 evaluate.py independent-v7 risk-v7 tails-v7 small-v7 to review these figures.

In the adversary set all 44 non-clean cells stayed within ±5% and four clean cells won by 71–79%. In the byte-identical 192-byte common prefix control with subsequent false positives, the first range penalty went from +66.7% in isolated to +1.4% in quarter. With two sparse rows at both ends of an otherwise false-positive-heavy batch it went from +90.5% to +0.3%. See python3 disclose.py shared-isolated shared-quarter.

A separate small-batch stress run, small-v7, used 24 rules, 499-byte base documents, 8/16/24/32/128 documents and ordinary/early/dense distributions, for three batch contracts. Two worker pairs used four blocks each and 6 ms samples. The 16-, 24-, and 32-row early and dense batches were 6.4–20.2% slower in existence and lost every block. The early 16-row cost moved from 12.01 to 14.38 ns per row. The first range cost rose 6.11% on 16 early rows. No all-range row rose over 5%. This separate test did not contribute to tails-v7. We stopped tuning at this point. A conservative integration would limit the selector to exhaustive calls, where the underlying scan generally consumes the document, and check the merged executable on the same controls. This narrower integration was not tested here.
