# Choosing a scanner for batches of plain literals

I recommend integrating **guard.patch** and checking the merged executable. It selects the existing per-row query only for a batch the current interleaved scanner would handle, with a vectorized pair window index and two clear sample prefixes. The unconditional change in ../results/batch/switch.patch exposed an opportunity but was expensive on early hits, including banking messages.

This study compares against 17e21c48e883761584c9c36912fc3374b35b1c1d. All trials run on one Linux EPYC 9V74 vCPU with other work on the host. Native means runtime selection of VBMI here. For the portability check, force-avx2.patch changes detection to select supported AVX2 on the same machine. The usual 16-row and 32-row AVX2 table selection still applies. These are two code paths on one CPU. Other CPUs and SIMD implementations need separate measurements.

## Query decision

The old exhaustive check asks whether a relatively long sample contains no candidate. Native per-row scans often win even with a few candidates, including on the other query types. The new check runs after the regular batch eligibility tests. It samples one row near each quarter of the batch and requires both rows to qualify for the existing single-row vector implementation. It checks up to 32 anchor starts per row. These probes only select a scanner. Each row still scans from the beginning. Tiny batches, empty or very short samples, immediate candidates and dictionaries without a pair index keep existing behavior. The original exhaustive shortcut remains active. Neither the small nibble filter nor scalar windows can activate this new check.

Repeated matches, changing output lengths, empty rows, a UTF-8 crossing and multiple valid witnesses appear in the new test. Native and forced AVX2 each passed all seven batch unit tests and one coverage diagnostic. A witness may be any matching rule. Exhaustive results are compared by ID. inspect-{native,avx2}.log retains the complete test output. The coverage diagnostic was absent from all timing binaries.

## Results

Numbers below are geometric mean percentage changes in worker CPU time. Negative values indicate lower cost. The five APIs and each fixture carry equal weight within each row. These are sensitivity studies, with no production frequency model.

| Panel | Cells | Native unconditional | Native guarded | AVX2 unconditional | AVX2 guarded |
|---|---:|---:|---:|---:|---:|
| German, Spanish, English | 135 | −21.89 | −10.67 | −3.31 | −0.05 |
| French, Italian, Dutch | 135 | −21.25 | −7.13 | −3.87 | +0.09 |
| Spanish and French at 8, 32, 64 rows | 180 | −39.66 | −20.24 | −29.59 | −4.66 |
| Banking, mixed scripts and English prose | 180 | −3.53 | −1.83 | −1.34 | −2.27 |
| Banking only, already included above | 20 | +29.38 | +0.35 | +20.76 | +0.89 |
| Generated stress cases | 170 | +2.02 | −8.28 | −0.26 | −4.65 |

The two language panels use the existing fresh-reeval and confirm-reeval plans. They include short, medium and long documents with 32 frequent, 128 midrank and 128 infrequent literals, from held sentences in six Universal Dependencies treebanks. Native medium rows improved by 26.53% and 14.94% under the guard. AVX2 cannot use a pair index for more than 96 terms. The additional Spanish and French experiments therefore include 24, 48 and 80 terms and run the full document stream at three different chunk sizes. These reuse the language data, with the three sizes tied to the frequency bands. They provide sensitivity checks rather than independent confirmation.

The office panel uses the existing business benchmark data. It takes terms from development documents and text from held documents. It includes lowercased banking requests, 40/128/512-character English spans with frequent terms, English with midrank and short terms, Chinese-only documents, and alternating Chinese and English. Each case tests 24, 48, 80 and 128 terms. The stress panel includes 21, 50 and 389-byte generated documents and two dictionary sizes. It checks early, dense and absent hits, late hits, skewed lengths, dense rows after a sparse prefix, near misses, repeated text and changes in row order. Cases with uniform early candidates can change cost slightly even when the guard keeps the prior scanner. The two fixed samples cannot guarantee a representative prediction for arbitrary row orders.

## Residual costs

Across all 800 cells per backend the equal-weight geometric mean change was −9.96% native and −2.56% with AVX2. The corresponding median changes were −1.26% and +0.05%. For the 270 six-language cells alone these means were −8.92% and +0.02%. The AVX2 path rarely qualified for the guarded additional switch on that panel. See summary.tsv for per-API values, and the quiet and same-cell columns for the scheduling sensitivity.

I repeated every guarded cell with more than 10% additional CPU in the first screen, keeping both sets of measurements. Four of 33 still exceeded 10% at 8 ms. The generated 32-term case with a clear prefix followed by repeated hits cost 19.92% more native CPU and 16.77% more AVX2 CPU for batch_match_ids. The native 80-term frequent English case with 512-character rows used 15.91% more CPU for batch_find, with median per-side costs of 41.85 and 48.66 ns. The native 128-term alternating dense/sparse stress case used 10.26% more CPU in batch_is_match. This last check lost six of eight blocks. These are remaining tradeoffs, including one on ordinary prose.

tails.tsv gives backend, panel, selector, original CPU change and number of losing blocks, followed by the new CPU and wall changes, losing blocks and median baseline and guarded nanoseconds per row. Tails retain the original plans and worker proof checks in ../runs/check-*-rr-tails-*.tsv. Choosing cells based on the first screen makes these targeted follow-ups unsuitable for estimating the overall effect.

## Evidence and controls

* panels.tsv summarizes each panel and subgroup. cells.tsv has CPU, wall, scheduling sensitivity, losing-block counts and median side costs in nanoseconds per document. The earlier corrected and broad runs use unconditional per-row dispatch. The select runs use guard.patch. All use two independent worker pairs, four alternating ABBA/BAAB blocks per pair with equal passes, on CPU 2 at nice 10. Native_pair validates proof and unit equality. The original six-language comparison used 3 ms calibration per sample for the unconditional build. The added panels and all guarded comparisons used 2 ms. We compute log ratios of the two side sums in each block, take the median per pair and median over pairs, then average across cells. Wins and losses in panels.tsv exceed 5% in magnitude.
* The quiet column discards an entire block if any elapsed time exceeds 1.15 times worker CPU, then requires two surviving blocks from each pair. This is a sensitivity check. The main figures retain all blocks. The small calibrations and shared host make individual cells noisy. No panel in this study is an untouched holdout.
* Trial files are controls only. Cargo reused a cached library when switching detached trees with one target directory. The first AVX2 binaries were byte-identical. The native trial had the baseline library under a separate bench build. CPU changes were +0.32% and −0.33% for the AVX2 control splits, +0.08% and +0.32% for the native controls. The corrected binaries force both library and bench to recompile. verify.py checks Cargo metadata, distinct binary digests, exact plans, worker schedules and common proofs. Its output is manifest.tsv.
* cases.tsv gives panel, fixture, dictionary size, document count, mean bytes, matched documents and documents with a match in the first 13 character positions. inspect-*.tsv gives fixture, terms, documents, total bytes, presence of a batch DFA, pair table width, rows with no vector candidate, candidate count, exhaustive scanner overruns, candidates before byte 8 and before byte 24. The first column is a label. covered-*.tsv gives fixture, document count and documents in chunks of 8, 32 or 64 accepted by the additional sample check if a batch DFA exists. These checks describe the selector by itself. A query may have already selected a different path.
* An early size panel attempted chunks of 128 for documents shorter in count than a chunk. The harness rejected the selector. The partial log is excluded. The replacement plan uses 8, 32 and 64 throughout. Experimental files in traces/ are retained for provenance only.

## Reproducing this workspace study

Use the pinned benchmark data paths from prepare.py, the workspace tool environment, rustc 1.101.0, and the archived source for 17e21c4. Apply /workspace/scratch/flow/kit/extended.patch for the external fixture loader in every benchmark checkout. The base tree has only that benchmark change. Add ../results/batch/switch.patch for the unconditional build or guard.patch for the guarded build. Add force-avx2.patch to both sides of the forced-width comparison. Preserve runtime feature checks. Use taskset -c 2 with nice 10, CARGO_BUILD_JOBS=1 and the locked bench profile. The build helper wraps /workspace/scratch/batchlab/build. Touch the library root and bench file before changing worktrees or use separate targets.

Run prepare.py with Python 3.12 to regenerate the three extra plans and the data/external fixtures. The generated input digests are in assets.sha256. The pair and run scripts use the workspace horizon launcher. Use fresh result names because native_pair opens files exclusively. The custom launcher adds the generated input directory for rr-* plans. The existing fresh/confirm plans use the original launcher. The native baseline used profile-horizon-plain, whose library and benchmark sources were checked against this revision plus the external loader. Each valid new binary and raw measurement path is listed by manifest.tsv. Raw paired samples and companion logs live in ../runs.

Run verify.py to regenerate panels.tsv and cells.tsv from these samples. Run summary.py for summary.tsv. Use tails.py without RECORD to read the follow-up comparisons. To reproduce the diagnostics, apply guard.patch to a clean checkout, append diagnose.rs to matcher_rs/tests/unit/search/window.rs, and run the tests helper for native and AVX2. No changes to the main working tree are required.
