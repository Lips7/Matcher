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

## Resolving the regressions

Select the guarded witness visitor before scanning. It can stop only
on a final ID. The full visitor has no per-occurrence witness check.
The isolated 24-cell one-guard comparison against 590d6dd3 changed
Boolean CPU / wall by -0.6% / -0.5% and ID cost by -0.4% / -3.2%.

For counted dictionaries with vetoes, the existing general plan can
build one table even if some rules permit early witnesses. Keep those
Boolean queries on their short-circuit path. Complete ID queries have
no reason to reset scratch state or iterate a list of fact nominations
when the packed result is final. Emit only the populated 16-rule blocks.
Raw views can also skip pipeline selection and text-buffer recycling.

On held-out short raw Chinese messages with mixed rules, the rebuilt
reference took 849 simulated instructions per document. The first
packed version took 920. Reading only active result blocks took 899.
Combining active blocks with a raw bypass took 874. Combining active
blocks with a direct return before the general evaluator took 792.
These are separate comparisons of the same workload.

## Final comparison

The final workers were built from independent targets. Reference
1b793e83 with the same benchmark sources had SHA-256 prefix
`4b51f565120205a0`. The candidate had prefix `dc1e4537d4eb6758`.
Use the holdout partition with both views, six corpora and
mixed, mixed-range, one-guard and mixed-boundary. These results
include the initial standalone boundary change in 590d6dd3. Negative
numbers are reductions in CPU / wall cost, in percent.

| API | Short | Medium | Long | Total |
| --- | --- | --- | --- | --- |
| is_match | -12.3 / -12.1 | -18.4 / -18.6 | -22.6 / -23.2 | -22.1 / -22.6 |
| match_ids_into | -18.3 / -18.7 | -37.4 / -37.9 | -25.8 / -25.2 | -26.3 / -25.8 |
| batch_match_ids | -9.3 / -9.3 | -21.6 / -21.7 | -26.1 / -26.2 | -25.7 / -25.8 |

Short raw Chinese mixed IDs now cost 772 simulated instructions, with
CPU down 6.9% and 3.1% in the two orders. For mixed-range those numbers
were 774 instructions and reductions of 7.7% and 1.3%. The two short
Boolean groups across both views and languages rose 1.1% and 1.0%.
Their witnesses still use the ordinary path. The larger pooled Boolean
gain is mainly from boundary subscribers. Batch mixed-boundary IDs on
medium inputs were flat.

A separate 60-cell control against 590d6dd3 covered links,
normalized-links, wide-65, raw-only-one-triple and normalized-bounded.
Wide-65 ID CPU rose 6.5% on paragraphs and 0.6% overall. In six
paragraph ID controls with links, normalized-links and wide-65,
simulated instructions changed by less than 0.12%. The two wide-65
controls went from 3,580 to 3,580 and 9,794 to 9,794. These timing
differences are unresolved. Keep these cases as controls.

Next check whether guarded thresholds can share the same prepared
view and proof rows without slowing the ordinary unguarded visitor.
