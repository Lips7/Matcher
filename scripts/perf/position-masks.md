# Compute spans only for surviving rules

A single expression view already has a small rule mask for membership
queries. When every fact has one fixed spelling, its earliest occurrence
provides both its earliest start and earliest finish. The compiler
verifies the mapping after sharing facts. A shared spelling can serve
many rules. Alternatives, guards and multiplicity keep their existing
collectors. Each rule bit maps through the group's rule list, independently
of the spelling index used for spans.

For inputs shorter than the existing 4096-byte block, store 64 pairs
of 16-bit byte offsets on the stack. Merge each spelling once. Stop when
all spellings have arrived or every rule has been vetoed. For example,
two rules a&b and a&c on a repeated abc must not read the full document
after all three initial hits. An edit requiring projection discards the
temporary evidence, including provisional vetoes. The retry can repeat
work before a late expansion. No source spans have escaped at that point.

The API does not promise an enumeration order within find_all. Iterating
surviving rule bits may change that order. The first-result API still
compares start, end and rule ID. Tests cover repeated rules, a late
expansion of ㍿ that supplies a veto, an overlapping conjunction and the
64/65 spelling boundary.

## Measurement

Compare against 440d44e0 using the same profile driver. Use both
evidence partitions and cross bank-short, bank-medium, zh-short,
zh-medium, en-medium, zh-long and en-long with normalized-links,
normalized-requires, raw-only-requires and raw-only-mixed. The last
shape includes counting and acts as a control. Run find and find_all_into
in both executable orders, three process pairs, four blocks and four
milliseconds per block. Require identical result signatures.

For the four short and medium groups, run Callgrind on the holdout
find_all_into cases. Subtract the one-pass instruction count from
the five-pass count, then divide by four times the row count. All
16 output signatures agreed. These simulated instruction deltas do
not include native VBMI execution.

| Source | normalized-links | normalized-requires | raw-only-requires | raw-only-mixed |
| --- | ---: | ---: | ---: | ---: |
| bank-short | -23.5% | -45.3% | -33.8% | +1.2% |
| zh-short | -18.0% | -18.0% | -24.3% | +2.3% |
| en-medium | -27.0% | -41.1% | -39.0% | +0.1% |
| zh-medium | -15.6% | -15.3% | -30.2% | +0.7% |

The counted control pays about 18 extra instructions per row without
using the new collector. It remains on the shared range path.

Across 112 paired cells the cost-weighted native changes in CPU /
elapsed time were as follows (percent, negative is less time).

| Source | find | find_all_into |
| --- | ---: | ---: |
| bank-short | -21.6/-23.4 | -21.7/-19.8 |
| bank-medium | -23.9/-29.2 | -27.5/-30.0 |
| zh-short | -12.9/-13.4 | -17.0/-20.0 |
| zh-medium | -17.1/-18.9 | -18.3/-18.4 |
| en-medium | -35.4/-35.2 | -36.4/-37.6 |
| zh-long | -0.8/+0.1 | -1.6/-1.4 |
| en-long | +0.1/-0.4 | +1.6/+1.6 |

The raw-only-mixed control averaged +0.7% CPU for find_all_into and
less than 0.1% change for find. Long inputs normally bypass this plan.
The short and medium gains include this control and are specific to
the sampled dictionaries and rule mix.

## Position facts with word boundaries

Baseline a4766e33. When a spelling has both an unconditional and a
whole-word condition, its first occurrence can satisfy one while a later
occurrence satisfies both. For example on `xcat cat` the initial starts
for `cat` and `\bcat\b` are 1 and 5. Index spans by the fact that
accepted an occurrence. Keep rechecking the two neighbors. Reuse the
class computed by the guarded rule mask, including the normalized
neighbor check for scalar labels. Unguarded groups retain their
one-to-one spelling path.

Every segment has at least one posting before facts are shared. Equal
counts prove there is exactly one spelling per segment. Facts are
shared only between identical conditions. When offsets are preserved,
each fact therefore has constant width. Its minimum start also supplies
its earliest finish. Require every fact ID to fit the 64 stack slots,
even when there are fewer spellings. Continue to fall back on counts,
alternatives and projection barriers. No additional index is built.

Use both orders of the [paired procedure](shared-alternatives.md),
three worker pairs and four 4 ms blocks in each direction. Compute
CPU / wall deltas per API using cost_mix with replay disabled. Control
the ID APIs on the same guard shapes, and the position APIs on
unguarded links and counted expressions.

```bash
guarded=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-{raw-only,normalized}-{one-guard,boundary,mixed-boundary}/{find,find_all_into})
controls=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{links,counted-edges,mixed-edges}/{find,find_all_into} evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{one-guard,boundary,mixed-boundary}/{is_match,match_ids_into})
```

| Input | find CPU / wall | find_all_into CPU / wall |
| --- | ---: | ---: |
| Chinese short | -13.0/-15.3 | -18.4/-20.5 |
| Banking short | -14.5/-14.9 | -16.2/-17.8 |
| Chinese medium | -19.4/-20.4 | -21.3/-21.5 |
| English medium | -20.8/-21.0 | -20.0/-20.5 |
| Combined | -19.7/-20.1 | -19.9/-20.4 |

CPU cost fell in both orders for all 96 guarded selectors. Wall cost
fell in both orders for 95. The controls moved -1.1/-1.2 for find,
-0.7/-0.7 for find_all_into, -2.4/-0.4 for is_match and -2.1/-2.0
for match_ids_into. In particular, English medium normalized mixed
boundary IDs cost +2.8/+3.2. The guard checks for IDs share the
visitor but do not collect spans. Treat the control deltas separately.

A separate 9 ms rerun of the normalized ID controls on English medium
and banking short gave -1.6/-2.2 for English medium mixed boundary.
Treat the direction of this small ID difference as unresolved.

For holdout instruction checks use all four inputs, each normalized
guard shape and raw-only-boundary. Subtract one Callgrind pass from
five and divide by four times the row count. All 32 signatures agreed.
Instructions declined 4.5–24.0% for find and 3.3–24.7% for find_all_into.
