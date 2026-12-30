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
