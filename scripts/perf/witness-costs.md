# When a complete proof can answer an existence query

Start with the engine at 97537645 and compare dc3e9885. A positive
match may stop an existence query immediately only if no later veto
can invalidate it. When every rule has a veto, the existing dense ID
proof already encodes eligibility in eight words. A ready field yields
a global rule index. No ready field concludes absence. An unsupported
edit must discard the partial row and run the usual fallback.

A full joint scan is sometimes unnecessary. The raw group may have
its own mask, and one success there settles the entire query. For
the first experiment, try the packed proof whenever available after
the existing tagged shortcut. For the second, retain the old path
above WITNESS_PREFIX if an independent raw group has no counts.
The third uses the actual presence of a raw mask. Counts alone cannot
predict mask availability, particularly when scopes differ in size.

## Panel

Use [swapped runs](separators.md) and the pinned documents, three
fresh worker pairs in each order, four blocks at 5 ms per sample.
The profile binaries are built with identical features. Select

```bash
cells=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,bank-medium,en-medium,zh-long,en-long}-{one-triple,one-upper,all-range,wide-65,range-33,range-129,bounded,links-65}/is_match)
```

Use the same flags and CPU for both orders of a comparison. For the
length breakdown, group the cells returned by native_report.swapped_runs
by partition and length and use cost_mix with replay=False. Each short
or long row contains 16 cells, each medium row 24. This panel overweights
vetoes and repeated vocabularies. It tests a mechanism, without trying
to forecast a traffic mix.

| Partition and length | Always packed CPU | Raw counts gate CPU | Raw mask gate CPU / wall |
| --- | ---: | ---: | ---: |
| Development short | −7.2% | −7.7% | −8.8% / −11.3% |
| Holdout short | −9.5% | −4.4% | −8.3% / −8.8% |
| Development medium | −23.9% | −16.6% | −15.3% / −14.1% |
| Holdout medium | −22.0% | −14.6% | −15.7% / −15.9% |
| Development long | −37.0% | −26.5% | −24.2% / −23.4% |
| Holdout long | −36.7% | −26.3% | −29.2% / −32.6% |

The larger pooled reduction with unconditional packing hides 49% and
53% CPU increases on English long wide-65. A raw mask can prove a
witness on every document in both partitions there. Development
Callgrind instructions per document rise from 142921 to 180787.
The raw mask gate brings them back to 142936. Meanwhile en-long
all-range drops from 503782 to 180835. All three binaries have
matching signatures across 15 instruction controls. Use one-triple,
all-range and wide-65 on both short sets, zh-medium, en-medium and
en-long, subtracting one pass from five.

Two open costs motivate further experiments. In zh-short all-range
the gate raises instructions from 929 to 972 and CPU by 7–8%.
In zh-medium one-triple preserving the raw path misses the reduction
from 7290 to 4150. Test scalar label scans where separate evaluation
would traverse the input twice. Also test deferring the joint proof
until an independent raw mask actually fails.

## Splitting by available evidence

Subsequent comparisons use the same baseline and panel. Extending
the packed scan to the existing scalar probe budget lowered medium
CPU by 20.4% and 20.3%. With a raw mask and scalar labels, selecting
the packed scan from two witness prefixes up to the byte-block cutoff
lowered medium CPU by 21.4% and 22.6%. The scanner can consume scalar
labels directly there. Smaller inputs already fit a single window.
Preserving that original window on all scalar groups changed zh-short
all-range from 972 to 942 instructions and zh-medium one-triple from
7302 to 4145, relative to dc3e9885.

For byte scans the presence of a fast raw mask does not predict its
result. Try the existing joint packed proof after a failed raw mask
when the normalized group lacks its own mask. Long CPU fell by 34.4%
and 33.5%. Alternatively compile a second dense table from the
normalized group's own targets and scan its projected view, masking
off raw slots at the end. This variant also used the scalar window
change. A third variant walked the projected group's postings and
delivered into the existing sparse fact masks. These latter two
experiments used different overall panels. Compare only their common
selectors.

| Holdout one-triple and one-upper CPU | Delayed joint | Second table | Sparse facts |
| --- | ---: | ---: | ---: |
| zh-medium | −16.9% | −53.1% | −52.7% |
| bank-medium | −2.3% | −7.6% | −5.8% |
| en-medium | −7.4% | −16.5% | −4.0% |
| zh-long | −0.8% | −2.1% | −1.2% |
| en-long | −24.9% | −24.0% | −0.3% |

The medium scalar difference includes window selection. The second
table duplicates a 64-byte row per spelling, plus counters. To isolate
the remaining tradeoff, keep the same scalar policy, vary just the
second scan and include original hits, late vetoes, full-width edits
and both exact and folded occurrences of the same key.

## Decision

Keep a single table. Across the 40 common cells the delayed joint
scan reduced development and holdout CPU by about 37% each. The
additional table reduced them by 39% and 37%, with the scalar policy
also varying. The chosen plan combines the scalar window policy with
the delayed joint scan on bytes. Only try a packed proof in one phase.
Keep the independent normalized mask if both sides have local masks.

Against 97537645, the full 112-cell rerun gave these changes in CPU
and elapsed cost per document. The English long range-129 holdout
control, outside the packed rule limit, rose about 5% CPU in this run.

| Length | Development | Holdout |
| --- | ---: | ---: |
| Short | −9.2% / −8.3% | −8.9% / −9.0% |
| Medium | −22.4% / −23.5% | −23.3% / −24.8% |
| Long | −33.5% / −34.3% | −30.8% / −31.5% |

The holdout range-129 control used 197372 and 197391 simulated
instructions per document respectively, with the same result
signature. This gives no evidence of a comparable increase in work.
On a clean holdout run of the six short, medium and long sources above
(drop bank-medium), test mixed, links, one-count, raw-triple, links-128
and wide-129. Single IDs changed by +0.8% CPU and +1.4% elapsed, and
Boolean queries by −11.9% and −11.9%. A separate batch_is_match panel
on those sources with one-triple, all-range, wide-65 and range-129
lowered CPU by 7.4%, 30.9% and 32.3% for short, medium and long inputs.
All controls used the two executable orders on a single CPU.
