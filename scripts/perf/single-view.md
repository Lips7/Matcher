# Single-view mixed dictionaries

Build each revision with a separate empty `CARGO_TARGET_DIR`. Older
archive timestamps can otherwise cause Cargo to accept an engine from
a different checkout even when the benchmark itself is relinked. Check
the JSON compiler artifact for `matcher_rs` as well as both binary
digests. We discarded a comparison with a reused library.

Use 1b793e83 plus the benchmark-only diff in
`matcher_rs/benches/suite/evidence.rs` as the original reference. The
[earlier panel](independent-counts.md) admitted one guarded rule and
required every rule to have a veto. For ID queries on eight guarded
short and medium cells, 590d6dd3 reduced simulated instructions per
document by 20.0–41.4%. On four normalized-links controls the change
was +0.1% to +1.1%. Use the five-minus-one pass procedure in
[source-proof.md](source-proof.md).

## Method

Use both binary orders with three process pairs per order, four blocks
and 5 ms on the same CPU. Verify the reference executable digest and
result signatures with native_report.py. The cells below exercise
different rule shapes using the same words. Report both CPU and wall
cost-weighted ratios. Give short messages their own group since long
documents dominate total time. Candidate compilation and some of the
paired runs shared a virtual host. Check suspicious timing changes
against independent instruction counts.

```bash
guards=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium,zh-long,en-long}-{raw-only,normalized}-{one-guard,boundary,mixed-boundary}/{is_match,match_ids_into})
counts=(evidence-holdout/{zh-short,bank-short,zh-medium,en-medium,zh-long,en-long}-{raw-only,normalized}-{mixed,mixed-range}/{is_match,match_ids_into,batch_match_ids})
```

## Boundary conditions

The extra boundary cases either guard every rule or mix guarded
positives and vetoes with ordinary conjunctions and direct terms.
Recheck neighbors at each occurrence. A query that needs one witness
may stop at any rule without a veto. Returning the entire provisional
mask at that point would let a lower ID win even if later vetoed.

Against the original reference, 144 cells produced the following
cost-weighted percentage changes in CPU / wall time.

| Rules | is_match | match_ids_into |
| --- | --- | --- |
| One guard | -24.5 / -25.9 | -27.6 / -29.4 |
| All guarded, normalized | -38.7 / -39.3 | -37.2 / -41.4 |
| All guarded, raw | -45.1 / -47.5 | -46.5 / -48.7 |
| Mixed guards | -5.0 / -5.3 | -20.3 / -22.0 |

The mixed Boolean case saved 21.2% CPU on short messages, 16.4% on
paragraphs and 3.4% on long articles. A prompt witness needs little
work on either engine.

These are results for the shared-update prototype. Building and
dropping the matcher across 24 cells (development short and medium
corpora, both views and the three guard shapes) cost +6.6% CPU /
+8.1% wall. Against 590d6dd3 alone, the original one-guard holdout
regressed 5.1% CPU for Boolean and 5.5% for IDs. Recheck the feasibility
of moving witness selection outside the loop.

## Counts with early witnesses

The mixed fixture has direct rules, vetoes, conjunctions and a second
occurrence condition. Mixed-range includes bounded and third occurrence
conditions. A first prototype used the standalone packed table for
complete ID queries and preserved the Boolean early exit. Against the
existing evaluator across both partitions of mixed (72 cells), CPU /
wall cost changed -28.1% / -28.8% for single IDs, -28.2% / -28.9%
for batch IDs and +0.2% / -0.2% for Boolean queries.

Short raw Chinese messages regressed 16.8% and 20.2% CPU in the two
held-out orders. Simulated instructions rose from 861 to 924, with a
similar change on development (883 to 942). Keep these separate from
normalized messages and from the much larger paragraph improvements.
