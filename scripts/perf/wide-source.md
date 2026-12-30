# Wider dictionaries on the original text

The [query comparison](query-rollup.md) identified a regression on
disjoint-1024 in Chinese paragraphs. In the held-out set, instructions
for IDs and positions had actually fallen 4.7% and 0.2% since 7fecb302.
Test reducing the work further across different subscription layouts.

A literal dictionary can already search the original text when its
spellings are stable and no normalization edit can supply a relevant
scalar. The old auxiliary prefix table required a vector filter on
continuation bytes. That filter has a smaller vocabulary limit than
the prefix table. Reuse the ordinary prefix table's hash buckets and
full byte verification even when the filter is unavailable. Keep the
existing eligibility checks for independent starts, bucket collisions,
word widths, shared suffixes, selective scalar starts and input length.
The ordinary matcher remains the fallback.

Require a supported impact probe before allocating the extra index.
Budget the main arrays and copied spellings using the existing 2 MiB
auxiliary scanner limit. At the largest admitted power of two (8192),
32 tag bytes, 16 four-byte heads, two four-byte offsets and up to 64
copied bytes per entry total at most 1.3125 MiB. There is additional
fixed and filter overhead. Smaller dictionaries below 128 spellings
retain their continuation filter requirement.

## Reproduction

Compare with ea9b2d8b using [paired runs](shared-alternatives.md) in
both orders with three process pairs, four blocks and 4 ms per block.
Use native_report.py with --reverse and --baseline. Percentages express
the change in CPU / elapsed time per row. The first two groups measure
complete results. The third includes single find as a control.

```bash
rows=(evidence{,-holdout}/{zh-short,zh-medium}-normalized-{direct-256,shared-or-256,disjoint-or-256,shared-or-1024,disjoint-or-1024,scattered-or-1024,shuffled-or-1024}/{match_ids_into,find_all_into})
articles=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-{shared-or-1024,disjoint-or-1024,scattered-or-1024}/{match_ids_into,find_all_into})
controls=(evidence{,-holdout}/{zh-medium,bank-short,en-medium}-normalized-{direct,shared-or-256,disjoint-or-1024}/{batch_match_ids,batch_find_all,find})
edits=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-{shared-or-1024,disjoint-or-1024}/{match_ids_into,find_all_into})
```

## Projection test

In two separate copies of the data root, prepend or append a single
`便` (U+F965) to every line of both zh-long.txt files before the line
terminator. Its normalized form `便` participates in the expanded
vocabulary. Use the edits selectors. This is a replay control, with
no assumed frequency in natural text.

With deferred impact checks on every alternative dictionary, IDs could
scan the entire source before discovering that the projected text
also had to be searched. With a terminal edit, shared-1024 ID CPU
rose 51.3% on technical documents and 32.6% on sparse documents.
An initial edit also triggered the extra scan. Check edit relevance
up front for large dictionaries. Preserve deferred checking for local
subscription masks, where an early prefix may already prove every ID.

## Results with the budget and preflight

| Input | ID CPU / wall | Position CPU / wall |
| --- | ---: | ---: |
| Chinese short 1024 | -4.9/-4.8 | -2.2/-2.5 |
| Chinese medium 1024 | -24.5/-24.3 | -24.5/-24.1 |
| Chinese medium 256 | +0.8/+0.7 | +0.2/+0.3 |
| Technical 1024 | -37.3/-37.6 | -33.5/-33.4 |
| Sparse 1024 | -43.0/-44.5 | -40.6/-41.6 |
| Technical initial edit | -3.2/-2.8 | +3.0/+5.6 |
| Technical terminal edit | +1.1/0.0 | +6.4/+3.6 |
| Sparse initial edit | -1.9/-4.0 | +2.9/+2.6 |
| Sparse terminal edit | -1.8/-1.5 | +4.9/+4.7 |

The terminal edit still costs an impact check before the ordinary
position scan. On Chinese medium disjoint-1024 the batch ID and
position deltas were -26.2/-26.4 and -26.1/-26.1. Single find,
which bypasses this table on short rows, moved +11.6/+9.6 on the
same selector. Do not infer an improvement for leftmost queries.

For an independent check against 7fecb302 use both partitions, 5 ms
blocks, zh-short, zh-medium, zh-long and zh-sparse with normalized
shared-or-256, disjoint-or-1024, shared-or-1024 and scattered-or-1024
on both complete APIs. Chinese medium disjoint-1024 IDs and positions
now cost -16.4/-16.2 and -16.1/-14.9. Chinese short IDs still cost
+3.9/+5.6 there. The 128-byte lower bound excludes those short rows.

Callgrind can select a different SIMD backend. In the initial budgeted
build before the preflight change, held-out Chinese medium disjoint-256
ID and position instructions rose 16.8% and 13.2% even with small
native CPU deltas. A 32-row continuation filter supports at most 64
spellings, while the 64-row backend supports 512. Keep the smaller
dictionary as a control on narrower machines.

With preflight, holdout disjoint-1024 and shared-1024 on zh-medium,
zh-long and zh-sparse kept all 12 signatures. Subtracting one pass
from five, instructions fell 20.9–32.6% for IDs and 24.2–37.9% for
positions.
