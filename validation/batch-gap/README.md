# Batch headroom on one frozen profile

Run in /workspace/scratch/ongoing/twelfth/batch-gap when resources are available. The dry checks read archived metadata and simulate the report with invented clocks only. Only the run command starts workers. The same executable profile-on-views11 is used on both sides.

```sh
cd /workspace/scratch/ongoing/twelfth/batch-gap
python3 -B plan.py
python3 -B kit.py check
python3 -B selftest.py
python3 -B kit.py run --cpus 0,1,2,3,4 --pairs 2 --blocks 4 --ms 3 --out runs
python3 -B kit.py report --out runs
```

Use a single available CPU in --cpus for serial work. One process pair is active per CPU. Repeating the identical command resumes from validated, complete fixture TSVs. Use a different output directory for different settings. Changes to scripts, worker, plan, original panel inputs or the archived reference signatures fail the run checks. Every fixture keeps the same CPU for its four owned comparisons, two reuse comparisons and corresponding controls. The reporter can use saved TSVs without access to live data or a worker.

## Frozen plan

- 17 dictionaries each supply matched short and medium documents. Six long controls reuse one selected dictionary per family. There are 40 fixtures, 160 rows-to-batch comparisons, 80 batch-to-reuse comparisons and 240 corresponding A/A controls. This totals 480 paired cells including controls. Every pass processes all fixture rows. The default schedule yields 15,360 timing rows.
- The sources are eleventh/probe, exposure and reading. The candidate pool uses the complete four-method mixed panels for case variety, natural head and tail ranks, additional-language ranked rules, ordinary rules, western mixed and books. Natural ranks span the 128 and 2,048 endpoints. The two extra-language ranks are pooled. For each of the 17 structural strata select the lowest SHA-256 of rule bytes. For the six long controls apply the same rule to each family's winners. No language identifier, result, unit count or clock enters selection. This is a compact diagnostic and does not estimate traffic frequencies or ensure every language appears.
- plan.tsv SHA-256 is 07eeee486c724b7311537d496a32317f16fddd93ecb7961e26f473c09d3dffc5. cells.tsv lists each control and trial selector. inputs.sha256 pins the worker, helpers, source panels, candidate rule bytes and selected documents. plan.py recomputes the snapshot and checks equality. The --freeze option writes only to an empty destination.
- The worker's fixture proof covers the dictionary, input and sorted semantic outputs. Archived units and the same proof must agree across all four APIs and both sides of each original comparison. The job requires every sample and control to return those exact values. It also checks full pairs, per-pair pass counts, CPU affinity labels, positive clocks, ABBA/BAAB order and complete sets of selectors. Native workers validate actual chunks, including the partial final chunk, against individual results outside timing.

## Interpretation

The owned comparison uses @rows,batch:SIZE and @rows,rows:SIZE. Both sides construct, consume and drop an owned vector per chunk. The rows side collects public single-document results. The batch side uses the corresponding public batch API. This avoids comparing batch output ownership to single-document caller-supplied buffers. Reuse compares @batch,reuse:SIZE against @batch,batch:SIZE only for batch_match_ids and batch_find_all. Here reuse intentionally preserves caller-owned row buffers across chunks and passes. A short final chunk can truncate those buffers, so a reuse advantage includes any subsequent regrowth.

The chunk size is min(24, documents), a prior scheduler sensitivity size. The old guarded batch study in ../../batch/packaged/README.md found different outcomes at eight and 24. Chunks still need at least eight nonempty rows under 384 bytes to enter the expression proof scheduler. The size-only opportunity is 70 of 81 short chunks, 35 of 59 medium chunks and zero of six long controls. Row counts by width are 1,713, 1,091 and 113. Of the 27 partial final chunks, 24 have fewer than eight rows. Dictionary type, independent SIMD probes, changed projections and other dispatch checks further limit activation. General batch_is_match can already use a single scratch borrow around individual queries. Preserve direct-majority and first-position shortcuts when interpreting apparent gains on other contracts.

runs/details.tsv records per-cell changes, absolute baseline and paired candidate costs, controls, flags and wall/CPU factors. runs/summary.tsv separates modes, widths, primary families and methods. Primary pools short plus medium only. A positive change means higher cost. Clocks are costs in nanoseconds per document, not throughput.

- Each ABBA or BAAB block yields a log ratio of the two side totals on each clock. Take a median of blocks per process pair, then a median across pairs per cell. median_pct takes a median across cells on the log scale. A/A uses the corresponding control modes. Its noise threshold is the mode-wide 90th percentile absolute log drift separately for CPU and wall. A direction flag requires every pair to cross both thresholds. This is descriptive.
- Absolute baselines average the two visits per side within a block, then use the same pair hierarchy and divide by documents. Candidate costs multiply those baselines by the paired ratio. unit weights each fixture and included API equally. docs weights by actual document counts, equivalent to one complete pass per cell. Reported weighted changes are ratios of summed costs. Worker CPU includes pipe handling while wall time is measured inside the Rust loop.
- screened_pct is a positive opportunity relative to the current owned batch cost. For owned comparison cells with a repeatable slowdown, it describes the fraction saved if those cells used rows instead. For reuse it counts repeatable reductions from caller-owned buffers. These are selected on the same data and optimistic. Do not combine the two modes or treat them as a dispatch policy. Validate any general rule on independent panels and fresh process pairs. A single chunk size cannot establish the optimal threshold.

No timing or build was launched while preparing this kit.
