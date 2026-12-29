# ends10 vs joint9 audit (with AVX context)

## Scope and method

I reviewed completed `.done` pair outputs in `tenth/broad` and `tenth/avx`, plus their existing per-panel `summary.py` reports. No timing or build was run. `broad` compares ends10 with joint9. `avx` compares avxends10 with avxbase10, so it is useful as independent context but cannot isolate the ends10-vs-joint9 change. The TSVs beside this report retain the aggregate length/contract and family/panel figures and run inventory.

The broad aggregate does not show a general regression: single long averages -1.57% CPU / -1.94% wall, medium -3.22% / -3.98%, and short -3.87% / -6.33%. Batch length buckets are nearly flat, with long at -0.40% CPU / -0.03% wall. Directional `noise_up` counts in those broad buckets are 6/2/1 for long/medium/short single, and 3/0/0 for long/medium/short batch. Most strata therefore look neutral or improved, with broad results dominated by code-layout noise and large improvements in some panels (notably rules-eval).

There is a focused exception worth falsifying: the natural-other long-tail subset has positive CPU and wall deltas in both single and batch contracts. Single long is +3.98% / +5.49% across 30 fixtures; batch long is +3.99% / +6.52%, also 30 fixtures. The aggregate has 4 single and 3 batch confidence-up cells in the long bucket. This does not establish a general slowdown, but the same sign across both contracts and several tail cases makes it look like more than undirected layout noise in that narrow stratum. Natural-CJK, by comparison, is nearly flat (single -0.24% CPU / +0.20% wall; batch +0.30% / +0.24%) with no confidence-up cells.

## Falsification targets

Start with these existing natural-other cells reported as `up` by the paired summary:

- `external/he-long-tail512/find_all_into` (single): +44.57% CPU / +46.16% wall.
- `external/he-long-tail512/find` (single): +30.59% / +85.52%.
- `external/he-long-tail512/is_match` (single): +17.03% / +44.86%.
- `external/ar-long-tail512/batch_find` (batch): +22.92% / +82.24%.
- `external/ar-long-tail128/batch_find_all` (batch): +29.18% / +35.65%.

These are good replication/falsification targets because they span two languages and both contracts while staying in the long-tail family. The most diagnostic first pair is the Hebrew tail512 `find_all_into` and `find` cells, followed by the Arabic batch tail512 `batch_find`. The natural-other panel’s short and medium strata trend negative; avoid generalizing from the long-tail signal to all natural-other inputs.

Unseen is another small candidate signal: single +1.88% CPU / +1.32% wall, three confidence-up cells, including `external/hy-long-rank512n1024/is_match` (+13.89% / +34.91%) and `external/hy-long-rank0n192/is_match` (+16.66% / +119.61%). Its aggregate direction is weaker and has only three up cells; treat these as secondary falsification targets. Core-channels has two isolated up cells but nearly flat aggregate.

## AVX context and caveats

All 12 completed AVX panels are favorable versus avxbase10. Length summaries range from -2.43% CPU / -4.60% wall (short single) to -10.97% / -11.91% (long batch); there are no confidence-up cells in any panel/contract. This argues against a broad regression in the AVX-specific comparison, but is not a direct control for the broad ends10-vs-joint9 comparison.

I also attempted a single `summary.py` aggregation over all broad panels. It stopped on the script’s duplicate-cell assertion for `unseen` (`external/hy-short-rank512n1024/match_ids_into`), so the aggregate numbers here come from per-panel summaries and the audit aggregator; no timing data was changed. The failed run is a postprocessing limitation, not a benchmark failure.

## Artifacts

- `length-contract.tsv`: broad and AVX length-by-contract aggregates.
- `dataset-families.tsv`: grouped family aggregates.
- `panel-contract.tsv`: per-panel contract aggregates and comparison baseline labels.
- `run-inventory.txt`: completed panel inventory.
- `analyze.py`: read-only aggregation script used for these tables.
