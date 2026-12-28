# Matcher kernel measurements

The parent of this archive is the tested source at `3cf5cc0`. The baseline is the previously published `5ace3b2`. The fixed-work harness first appeared in `84828ae`, which changes only benches and scripts. The baseline suite used the same measurement windows on the unchanged engine. Both revisions run with the locked dependencies, Rust 1.101.0 and Callgrind 3.24.0 on x86-64 Linux. The historical unpublished object `7426256` was unavailable for comparison.

## What changed

The compiler reuses parse buffers and stores accepted expression segments and rule text contiguously. It keeps common single items inline, stores occurrence thresholds and saturating counts at their parsed width, shares existing targets across equivalent views and allocates nomination links only on collisions.

A direct 16-bit mask per Unicode code point adds 2 MiB to the read-only tables. It eliminates speculative classification of supplementary characters and makes deletion checks exact. Compatible folds and source-range projection now share one pass. Only edited output needs further folding. Ordered callbacks from contiguous DFA scans consume groups of four states. Wide prefix probes use the high six bytes of a shifted word. The scalar tail and existing x86, AArch64 and WebAssembly SIMD dispatch remain available.

## Results

Percent changes are per-cell medians of candidate divided by baseline minus one. Negative numbers indicate less work. The primary metric is simulated instructions (Ir). Each query row has the same weight. These fixtures do not estimate traffic mix.

| Comparison | Cells | Median Ir | Over 5% less | Over 5% more |
| --- | ---: | ---: | ---: | ---: |
| Multi-view development panel | 100 | −25.37% | 93 | 0 |
| Multi-view new inputs on held splits | 60 | −23.51% | 53 | 0 |
| General corpus queries including batches | 252 | −2.64% | 87 | 0 |
| General corpus queries on held splits | 252 | −1.24% | 81 | 0 |
| All fixed-work development queries | 1,251 | −0.18% | 177 | 11 |
| All fixed-work builds | 118 | −2.77% | 38 | 1 |
| Mixed-rule builds | 4 | −26.57% | 4 | 0 |

The four-contract panel excludes `find_any` because it shares witness work with `is_match`. All 125 signatures were still checked, including a separate scalar reference. The order-reversed run gave the same rounded median. The new-input panel excludes meal and hotel, which are identical between runs. Its 60 cells cover five rule families, three sources and four contracts. MASSIVE requests, Banking77 messages and Kubernetes paragraphs saved 17.94%, 7.04% and 35.14% respectively. These held splits were used in earlier work on the baseline. They were set aside during this iteration.

The fixed-work suite includes every API of the five groups in `suite/summary.tsv`. The corpus is a subset of the development totals. Its serial queries saved 2.65% on development and 2.21% on held data. Its batch queries saved 2.63% and 0.89%. Much of the suite exercises unchanged literal paths. Eleven query rows rose by over 5%, concentrated in short-hit batches, covered-small and fanout fixtures. The largest increase was 8.52% for short-hit-512 batch existence, about 35 instructions per document. The normalize-group-expanded-early-900 build rose by 7.73%. Run `report.py --detail` inside `suite` to list every increase above 5%.

The separate native standard suite ran all 1,427 rows with identical signatures. It also exercises 48 literal-shape and 10 rotating or distinct dictionary rows outside the five fixed-work groups. The recorded times include concurrent compilation and emulated tests. Use the files for proof checks. In the isolated heap probe, building 32,768 mixed rules took 124 allocation or reallocation calls versus 155,797. Peak extra heap fell from 20,063,476 to 17,835,228 bytes. The allocator does not count static read-only tables. Pooling rule text copies strings even when supplied as owned values.

### Native cross-check

The original eleven-round panel comparison on one shared vCPU gave inconsistent elapsed medians of +3.59% and −12.48% in opposite orders. We retained both measurements. Six additional alternating ABBA and BAAB blocks on the same vCPU measured whole subprocess CPU time including setup and validation. Each process ran all five APIs, four rounds and 32 repetitions in each cell. CPU time fell in all six blocks, with a median change of −32.74%. Elapsed time rose in one block. These results are a directional cross-check only. Neither simulated instruction counts nor these subprocess samples establish production latency or physical ARM throughput.

## Rejected changes

Each patch in `experiments` applies independently to `7541140`. The candidate named `skip` was accepted in `184e974`. It saves a median 4.80% on the multi-view panel by storing the string cursor at edits and reusing the exact mask. Its changes on other suites are small. The other patches were discarded.

| Experiment | Decision evidence relative to 7541140 |
| --- | --- |
| serial | Removing ordered lanes saved 69 lines and 1.12% panel Ir. Seven paired blocks on five affected workloads showed CPU losses in 33 of 35 comparisons. Synthetic unfiltered misses consumed 36.7% more CPU. |
| dyn | Sharing the visitor reduced the executable code section by about 181 KB but added over 5% to ten short batch rows. |
| four | Immediate per-byte visits after unrolling increased two real normalized first-result cases by 7.6% and 10.0%. |
| maximum | Taking the maximum lane state increased 83 query rows by over 5%. |
| predict | Using the bitwise union as an upper bound saved 0.03% median panel Ir and added work to some large dictionaries. |

## Verification and reproduction

The release gate includes the full workspace and default, serde and minimal Rust configurations. It also includes the 205,738-case extended transformed reference, independent models of scan order, projections, joins, counts and vetoes, and binding contracts. The separate audit generated 1,500 dictionaries with 24 texts each. Both its 36,000 result lines and its rejection diagnostics were byte-identical between revisions. See `checks/audit.sha256`. The supplementary replay uses 47,000 generated dictionaries and 28 texts each, plus small exhaustive scanner and join models. The replay's expression oracle uses the production parser. Independent panel projection and the public transformed reference provide separate checks.

Run the following in a full checkout of the archive tag. The first four commands inspect the saved results. The remaining commands require the Rust toolchain and Valgrind. The last script writes new results in a temporary directory.

```sh
(cd validation/panel && python3 report.py)
(cd validation/suite && python3 report.py --detail && python3 aggregate.py)
(cd validation/experiments && python3 summary.py)
python3 validation/panel/reference.py validation/panel/final-held.tsv --holdout
bash validation/checks/replay.sh
bash validation/reproduce.sh
```

Run `python3 validation/panel/paired_cpu.py BASE_PANEL FINAL_PANEL` with the prepared data for the supplemental process measurements. The original process was pinned to vCPU 4. The fixed-work runner collects one warmed pass per query row and one construction per build row. Divide Ir by units for per-document or per-build values. The panel runner collects three passes over 256 documents in each cell. Use a fresh results directory for every invocation. Absolute counts can differ with toolchain, libraries and allocation history.

The workspace passed 396 tests. The extended case normally ignored in that run passed separately. AArch64 Linux musl under QEMU passed 392 tests. WASI under Node passed 196 tests each with SIMD128 enabled and disabled. The cross-target runs omitted the same extended case. Binding runs passed 97 Python, 26 Java, 42 Node and 42 Bun tests. The first JUnit run launched outside the module and could not resolve its relative fixture path. Running it in `matcher_java` with the same library passed all 26. Formatting, Clippy with warnings denied and the performance script tests passed. See `checks/tests.tsv` for individual runs.
