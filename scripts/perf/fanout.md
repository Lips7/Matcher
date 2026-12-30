# Separating rule count from posting fanout

Use d44aed04 as the control. It runs the bc8e2426 engine with an
expanded evidence suite. Both workers need the same suite revision
and pinned MATCHER_BENCH_DATA. Construct the fixtures without reading
query results.

- Start from the 26 two-positive, one-veto rules in links. In one-count,
  one-triple and one-guard change only the first positive of the second
  rule. The first two conditions require two and three occurrences
  respectively. The third requires both word boundaries. This measures
  the effect of a single exceptional condition. Its frequency depends
  on the corpus.
- In links-N repeat the 26 primary spellings. Vary both partners on
  each turn. The unmerged posting list grows. Identical conditions
  on a spelling within each scope still share one fact.
- In wide-N keep the same core and extend the vocabulary with distinct
  entries from the pinned 1,024-term dictionary. Each spelling appears
  in three rules. Moving from N to N+1 changes the wraparound partners,
  so compare engines on identical cells before attributing a change
  to admission. Check both sides of 64 and 128.

The first run on high fanout alone showed little difference between
64 and 65. The old compiler had already chosen separate plans at 64.
With three subscriptions per spelling, the control's Callgrind Ir
per single ID query changed as follows.

| Input | 64 | 65 |
|---|---:|---:|
| Banking message | 1,303 | 1,955 |
| Banking paragraph | 5,267 | 7,168 |
| Chinese command | 598 | 852 |
| Chinese paragraph | 3,702 | 4,906 |
| English long | 160,748 | 204,737 |
| Chinese long | 113,137 | 126,566 |

## Alternatives

The first experiment admitted a joined plan when the two separate
groups had no independent anchors and each spelling retained at most
two unguarded presence facts. With 65 and 128 rules on the small
vocabulary, a scan still chased chains of fact subscribers. English
paragraph single ID CPU increased by over 50% in both orders.

A second experiment precomputed eight 16-rule contributions per spelling.
A spelling with a high ordinal was replayed every time it appeared
because the completion cache only covered 64 spellings. On wide-128
long English, instructions rose from 205,772 to 217,507 and single CPU
rose 15 / 13%. Extending the completion cache to 512 ordinals reduced
this to 167,883 instructions. The score for the Chinese long wide-128
case went the other way, 112,094 to 129,406. Compare with native time
because the machines execute different scanner kernels under simulation.

A third experiment allowed word boundaries in a joined 64-rule plan.
Checking for edits before a byte scan increased Chinese command CPU by
35 / 54%. Reusing stable scalar labels and consulting raw and transformed
neighbors separately removed that second pass.

## Reproduction

Build both profiles separately with
`cargo build --locked --profile bench -p matcher_rs --bench profile`.
Use the same bench-data root. Keep build and input preparation outside
the query loop. For the development work counters run the procedure
from [counts.md](counts.md) on links, one-guard, links-64, links-128,
wide-64, wide-65 and wide-128. Run the following holdout commands with
the old worker first and again with the binaries reversed and a new
output prefix.

```bash
docs=(bank-short bank-medium zh-short zh-medium en-medium en-long zh-long)
ids=()
controls=()
for doc in "${docs[@]}"; do
  ids+=(evidence-holdout/"$doc"-{one-guard,links-64,links-65,links-128,links-256,wide-65,wide-128}/{match_ids_into,batch_match_ids})
  controls+=(evidence-holdout/"$doc"-{links,one-triple,wide-129,mixed}/{is_match,match_ids_into,find_all_into})
done
python3 scripts/perf/native_pair.py "$first" "$second" "$out-ids.tsv" \
  --pairs 4 --blocks 4 --ms 5 --cpu 2 "${ids[@]}"
python3 scripts/perf/native_pair.py "$first" "$second" "$out-control.tsv" \
  --pairs 4 --blocks 4 --ms 5 --cpu 3 "${controls[@]}"
```

All cells validate units and digest before timing. The six size
boundaries plus wide-256, four high sharing sizes and three single
condition changes were also checked on all eight sources in both
partitions (224 cells). CPU time and wall throughput are noisy on a
shared VM. The two binary orders share a core per panel. Combine ratios
with sqrt(forward / reverse) after converting percentages back to ratios.
Report medians across seven sources. For a second cost view, weight each
CPU ratio by units per pass times the geometric mean of the two reported
control CPU ns/unit values. This estimates the cost of one pass per
fixture and gives no source a production traffic assumption.

## Joined engine at c0a4d061

Cells show percent change in median CPU / weighted CPU / median
wall throughput. Lower CPU and higher throughput are better. These
are comparisons within each shape, not a composite score.

| Shape | Single IDs | Batch IDs |
|---|---|---|
| one-guard | -31.3 / -29.4 / +44.6 | -29.7 / -41.4 / +42.5 |
| links-64 | -46.7 / -45.0 / +91.9 | -61.4 / -44.9 / +160.1 |
| links-65 | -39.5 / -34.0 / +65.2 | -36.5 / -33.0 / +57.9 |
| links-128 | -40.2 / -34.5 / +71.2 | -35.7 / -31.7 / +56.2 |
| links-256 | -32.8 / -21.5 / +48.5 | -38.8 / -21.0 / +65.7 |
| wide-65 | -21.3 / -33.0 / +28.5 | -10.4 / -33.7 / +11.8 |
| wide-128 | -29.3 / -36.0 / +41.2 | -22.5 / -39.3 / +28.7 |

| Control | Boolean | Single IDs | All positions |
|---|---|---|---|
| links | +0.0 / -0.1 / +1.0 | +1.5 / +0.0 / -1.1 | +1.5 / +1.4 / -1.2 |
| one-triple | -0.0 / +0.2 / +0.0 | +1.2 / +1.1 / -1.2 | +1.7 / +1.5 / -1.8 |
| wide-129 | -0.2 / -0.7 / +0.1 | +1.3 / +1.1 / -1.2 | +0.7 / +0.1 / -1.8 |
| mixed | -0.9 / -0.4 / +1.1 | -0.9 / -0.6 / +1.0 | +1.7 / +2.1 / -1.5 |

The 256-rule case keeps sparse evaluation or ordinary nominations.
Its improvement comes from admitting a joint scan when repeated
subscriptions collapse to at most two facts per spelling and there
are no independent anchors. The 129-rule control keeps three postings
per spelling and has no new dense table.

On the Chinese paragraph controls the two-order screen sometimes
showed higher CPU. Single ID instruction deltas on Chinese commands /
paragraphs were +0.5 / +0.1% on links, +0.8 / +0.2% on mixed,
+0.5 / +0.1% on one-triple and +0.5 / +0.2% on wide-129. Small changes
in total native cost are uncertain. Do not assume a speedup on guards
that force projection or on counts above two.

The initial dense batch plan accumulated eight words per active row.
One short-message cell showed a repeatable loss even though simulated
work decreased. On bank-short-wide-65, batch instructions per document
changed from 1,460 to 1,283. Six pairs of four blocks at 10 ms on CPU 2
raised native CPU by 6.3 / 6.5% in development and 5.5 / 11.1% on holdout.
Computing all eight completion words before iterating IDs brought the
work down further to 1,201 but left a 6–7% CPU increase. Fewer simulated
instructions alone do not settle this decision.

## Reusing the ordered batch evidence buffer

Move the eight-word reduction out of the interleaved transition loop.
Reuse the buffer that the general batch matcher fills with accepting
states. Rows without hits need no proof, and a full buffer resumes at
the stored cursor. Each active row now needs just one local proof, so
the batch evaluator no longer fills a 4 KiB array of row accumulators.
The same completion test serves batch and single queries.

Using the same pass subtraction with batch_match_ids on development,
the revised costs in simulated instructions per document were as follows.

| Document | wide-65 before / after | wide-128 before / after |
|---|---:|---:|
| Banking message | 1,460 / 1,197 | 1,539 / 1,197 |
| Banking paragraph | 5,907 / 4,503 | 6,270 / 4,495 |
| English paragraph | 16,860 / 10,066 | 18,925 / 10,038 |

The last row used fewer instructions in the interleaved prototype.
Look at the native comparison with the original engine to judge the
end-to-end tradeoff. For the following holdout rerun use the same
seven sources with wide-65, wide-128 and links-128 only, five pairs,
four blocks at 7 ms. Forward order ran on CPU 3 and reverse on CPU 2.

| Shape | Single IDs | Batch IDs |
|---|---|---|
| wide-65 | -23.2 / -33.5 / +37.2 | -23.9 / -34.9 / +31.7 |
| wide-128 | -29.6 / -38.3 / +42.7 | -29.2 / -40.3 / +40.9 |
| links-128 | -40.6 / -35.7 / +73.5 | -48.1 / -35.4 / +99.6 |

Repeating the original six-pair 10 ms check on bank-short-wide-65
gave −17.4 / −16.5% development and −18.8 / −14.2% holdout. The short
message regression did not persist after moving the proof out of
the transition loop. A 24-end regression test fills the buffer with
inexact spellings, then checks a later exact spelling and a late veto
in separate rows alongside empty, transformed and long fallback rows.

The remaining single-condition cliff is one-triple. A useful next
comparison is to compile subscribers of higher thresholds separately,
contribute their bits only on crossing, and measure how ordinary
conditions pay for those counters when the counted term is absent.
Include positive and veto conditions and vary the counted spelling.
