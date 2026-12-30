# Early answers on a single literal view

Use 6c76edcc for the baseline and the [paired procedure](shared-alternatives.md)
on development and holdout. Measure three pairs of four blocks in each
binary order. Use 5 ms for single find and 4 ms otherwise. Aggregate
with native_report.swapped_runs and cost_mix(replay=False) for each API.
All pairs below report percentage change in CPU / wall time per input.
These are constructed dictionaries over pinned texts, with no assumed
business traffic distribution. Panels ran on separate vCPUs concurrently.
Wall times include scheduling delays.

The compiler already knows which dictionaries can use one original,
ASCII or scalar-label view for complete answers. Apply that proof to
the first three contracts too. Absence of ASCII spellings settles an
ASCII miss. An unavailable scanner delegates to general evaluation.
On a scalar requiring projection, a witness can keep an earlier success.
An unsettled leftmost result must compare projected ranges and public IDs.
For example, the spellings `fi` and `ffi` can tie on the source scalar `ﬃ`.

```bash
rows=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-{normalized-{direct,direct-256,shared-or-64,shared-or-256,disjoint-or-1024,or-25},raw-only-{or-4,or-25}}/{find,find_any,is_match})
mix=(evidence{,-holdout}/bank-short-{woven,expanded,alternating,mostly-ascii}/{is_match,find,find_any,batch_find,batch_is_match,batch_find_any})
guards=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{links,counted-edges,mixed-boundary}/{is_match,find_any,find})
full=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{disjoint-or-1024,shared-or-64,shared-or-256}/{match_ids_into,find_all_into})
```

| Input | find | find_any | is_match |
| --- | ---: | ---: | ---: |
| Chinese short | -9.2/-9.8 | -27.4/-30.3 | -13.5/-15.9 |
| Banking short | -22.6/-25.3 | -26.1/-29.9 | -18.7/-21.4 |
| Chinese medium | -2.4/-4.9 | -14.5/-16.7 | -8.5/-8.9 |
| English medium | -22.5/-25.4 | -29.1/-33.1 | -17.7/-19.5 |
| Rows combined | -15.1/-17.4 | -23.3/-26.5 | -14.3/-16.0 |
| Mixed rows | -18.9/-19.9 | -27.2/-28.1 | -21.1/-22.8 |
| Mixed batch | -19.4/-20.7 | -24.8/-26.9 | -25.0/-25.5 |
| Expression controls | -0.6/-0.9 | +0.7/0.0 | +0.5/+0.2 |

Complete ID and position controls moved -1.5/-1.4 and -1.2/-1.4.
Mostly ASCII batch find cost +2.4/-7.4. The mixed batch uses the
single-query path for fallback rows. The batch DFA is unchanged.

## Where to stop

An initial version used the exhaustive evidence cutoff (384 bytes).
It also checked the plan on every is_match call. Restrict that check
to the Views plan, share normalized pattern selection with general
witnesses and retain the original long-input strategies at 4096 bytes.
Compare these two builds on article fragments using the same command
with 4 ms blocks and a separate data root for each size.

```bash
slices=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-{normalized-direct,normalized-shared-or-256,normalized-disjoint-or-1024,raw-only-or-25}/{is_match,find_any,find})
```

Prepare each temporary MATCHER_BENCH_DATA root from target/bench-data.
Copy both language 1024-word lists. Within dev and holdout, split each
line of en-long.txt and zh-long.txt independently. While at least N
bytes remain, write the longest complete UTF-8 prefix of at most N bytes
as one line and advance by its byte length. Discard each final remainder.

| N | find | find_any | is_match |
| --- | ---: | ---: | ---: |
| 512 | -9.8/-11.4 | -8.3/-8.9 | -4.1/-4.2 |
| 2048 | -9.3/-11.4 | -5.6/-4.9 | -2.8/-1.7 |

Sparse Chinese is_match changed +0.2/+0.8 and -0.4/+0.8 respectively.
The main benefit is on earlier hits. Keep selective starts and the
block scanner available for full articles.

## Controls for leftmost matches

For the four row sources on holdout, use normalized-direct-256,
normalized-shared-or-256 and raw-only-or-25 with each single API.
Subtract one Callgrind pass from five and divide by four times the
row count. All 36 signatures agreed. Instructions fell 8.2–30.4% on
find, 11.1–40.7% on find_any and 4.5–24.0% on is_match.

The Chinese medium total combines improvements on raw and disjoint
rules with regressions on shared and direct normalized queries.
With 10 ms blocks in a separate rerun, normalized direct-256 find
cost +12.0/+3.4 despite instructions falling from 1100 to 1009.
Shared-256 cost +6.3/+6.3 and disjoint-1024 cost -7.8/-7.7.
Test invoking the aligned plan before entering general leftmost
evaluation, where the compiler otherwise reserves space for all views.

## Dispatch leftmost queries before the general scan

Only the packed matcher can have competing rules. The aligned plan
can return directly from find, before entering first_literal. Compare
to the same 6c76edcc baseline on the rows panel.

| Input | find CPU / wall |
| --- | ---: |
| Chinese short | -17.1/-18.4 |
| Banking short | -27.1/-27.6 |
| Chinese medium | -16.1/-16.6 |
| English medium | -26.7/-27.1 |
| Combined | -22.4/-23.0 |

Chinese medium normalized direct-256 now costs -9.9/-9.9 and shared-256
-14.3/-20.2. Against 42abead9 all twelve holdout find checks kept their
signatures and executed 3.0–7.0% fewer simulated instructions. Use the
same three dictionaries on both partitions as controls for find_any,
is_match, match_ids_into and find_all_into. English medium raw-only-or-25
IDs cost 4.9% more CPU. The change does not modify the ID collector.

## Testing the document cutoff

Baseline ea9b2d8b. Compare with the rows selectors above for witnesses
only (4 ms) and the following document selectors (5 ms). Keep the
same process counts and both partitions.

```bash
docs=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-{normalized-direct,normalized-direct-256,normalized-shared-or-256,normalized-disjoint-or-1024,raw-only-or-25}/{is_match,find_any})
```

For long aligned queries, try direct raw scanning or selective scalar
starts before general evaluation. Simply delegating on a projection
barrier duplicates the selective start search and the prefix scan.
Instead preserve the barrier offset, back up by the longest spelling
length minus one byte, round toward the previous scalar boundary and
project just that suffix. A long suffix still probes its initial 64
bytes before projecting the whole remainder. The word abcf crossing
the expansion in abcﬃ requires all three preceding bytes.

Against ea9b2d8b technical Chinese article CPU fell 11.0% for is_match
and 16.1% for find_any. Sparse Chinese changed +0.3% and -1.4%, English
-1.4% and -4.6%. Relative to 7fecb302 sparse CPU was still +10.0%
and +10.7%. On holdout sparse shared-256, simulated instructions were
0.5% and 0.7% below 7fecb302. Returning to the short panel against
ea9b2d8b, CPU rose 0.7% and 1.6% overall and 3.4% and 4.4% on Chinese
short. Defer this implementation. Test an independent document helper
that keeps tail projection outside the common short path.
