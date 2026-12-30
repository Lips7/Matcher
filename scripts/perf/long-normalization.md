# What can a normalized query skip on long input?

Baseline fb029b1a. Use the pinned documents and the [paired timing and
instruction procedure](progress.md). Use the same dictionary on technical
articles (zh-long) and a second vocabulary on those articles (zh-sparse).
Each cost pair below gives percent change in CPU / elapsed per document
at equal frequency. Negative means less time. The three experiments
use independent builds against the same baseline.

## Remove the block limit for all scalar label scans

Remove the length condition in Normalized::preferred and retain the
ASCII prefix test. Use the following 72 cells.

```bash
cells=(evidence-holdout/{zh-long,zh-sparse,en-long}-normalized-{direct,links,all-range,counted-edges,boundary,mixed}/{is_match,match_ids_into,find,find_all_into})
```

| Source | is_match | match_ids_into | find | find_all_into |
| --- | --- | --- | --- | --- |
| zh-long | -35.3/-34.5 | -31.1/-31.2 | +10.8/+10.8 | +6.0/+5.9 |
| zh-sparse | -42.0/-42.1 | -33.0/-32.6 | -7.5/-7.6 | -3.8/-4.0 |
| en-long | +0.6/+1.4 | +3.2/+3.5 | +2.1/+2.0 | -0.5/-0.5 |

Reject blanket removal. For zh-long normalized-all-range, match_ids_into
dropped from 129033 to 111843 simulated instructions, yet the forward
timing showed 12% higher CPU cost. Keep the block scanner available
for complete results. Test the two independent reasons for avoiding
a full transformation separately.

## Prove the edge class survives a substitution

On a single normalized view, every word must consist of stable non-ASCII
scalars. Every replacement must be nonempty. An ASCII-only replacement
cannot consume or join a word. A guard immediately to its left can observe
its first character, and a guard to its right can observe its last.
Precompute the union of non-ASCII output and either change of word class
in one free bit of the existing scalar mask. Reuse the input check for
all APIs. A fullwidth underscore can become a word character. An expansion
like ⒈ has different classes at its two edges. Both require the fallback.

```bash
cells=(evidence-holdout/{zh-long,zh-sparse,en-long,zh-medium,zh-short,bank-short}-normalized-{counted-edges,boundary,mixed-boundary,links}/{is_match,match_ids_into,find,find_all_into})
```

Callgrind match_ids_into instructions per document, five passes minus
one. All twelve signatures agreed.

| Source | counted-edges | boundary | mixed-boundary |
| --- | --- | --- | --- |
| zh-long | 246335 → 142544 | 247389 → 143564 | 239412 → 135460 |
| zh-sparse | 216305 → 112327 | 216117 → 112133 | 215745 → 111743 |
| en-long | 227844 → 227843 | 166769 → 166771 | 217897 → 217898 |
| zh-medium | 4235 → 4235 | 3955 → 3955 | 3823 → 3824 |

In the isolated 96-cell comparison the three guarded shapes together
cost 55.4/57.3% less on zh-long and 57.5/58.2% less on zh-sparse.
The unguarded links control changed +0.4/+0.7% and -0.6/-0.3%.
Including links gives the following per-source results.

| Source | is_match | match_ids_into | find | find_all_into |
| --- | --- | --- | --- | --- |
| zh-long | -51.4/-56.4 | -43.9/-44.1 | -51.9/-55.2 | -50.3/-49.4 |
| zh-sparse | -44.7/-46.2 | -47.4/-48.1 | -54.8/-54.5 | -54.6/-55.2 |
| en-long | -0.7/-3.5 | -3.4/-5.0 | -3.7/+0.0 | -1.8/-2.7 |
| zh-short | -0.9/+1.1 | -2.1/-2.2 | -2.5/-4.7 | +3.7/+1.9 |
| bank-short | +1.2/+1.1 | +0.1/+0.9 | -2.5/-2.0 | +0.3/-0.2 |
| zh-medium | -5.3/-5.8 | -3.7/-0.4 | -7.9/-10.9 | -6.2/-4.5 |

Keep joint scans separate. A dictionary-level proof that no word
changes may still be insufficient to prove a transformed boundary.

## Literal witnesses and earliest results

Test the length relaxation only on normalized literal queries that
can finish at a witness or a settled leftmost match. Keep the ASCII
prefix check, projection fallback and length guard for complete scans.
A suffix hit still waits for any earlier active prefix that could win.

```bash
cells=(evidence{,-holdout}/{zh-long,zh-sparse,en-long,zh-medium,zh-short,bank-short}-normalized-direct/{is_match,find,match_ids_into,find_all_into})
```

Across development and holdout, zh-long is_match and find cost
89.9/91.9% and 88.4/90.3% less, respectively. For zh-sparse these
figures were 58.2/59.6% and 72.8/79.0%. In the same order the English
long results changed -0.2/-9.3% and +0.2/+12.7%. The isolated binary
also had a +11.0/+10.4% zh-short is_match and a +9.4/+9.2% zh-medium
find result. Both inputs retain the same label eligibility.

Holdout Callgrind results for the baseline, isolated and combined
versions. All twelve signatures agreed. The early answer may be a
witness in the first few characters. These numbers do not predict
how much of another collection will have to be scanned.

| Source | is_match | find |
| --- | --- | --- |
| zh-long | 9524 → 896 → 896 | 9843 → 972 → 975 |
| zh-sparse | 47593 → 12281 → 12280 | 68207 → 12356 → 12356 |
| en-long | 592 → 588 → 588 | 4904 → 4899 → 4901 |
| zh-medium | 1055 → 1052 → 1051 | 1130 → 1126 → 1126 |
| zh-short | 474 → 470 → 470 | 523 → 518 → 518 |
| bank-short | 724 → 720 → 720 | 1039 → 1035 → 1035 |

## Combined check

```bash
singles=(evidence-holdout/{zh-long,zh-sparse,en-long,zh-medium,zh-short,bank-short}-normalized-{direct,links,all-range,counted-edges,boundary,mixed}/{is_match,match_ids_into,find,find_all_into})
batches=(evidence-holdout/{zh-long,zh-sparse,en-long,zh-medium,zh-short,bank-short}-normalized-{direct,counted-edges,boundary,links}/{batch_find_all,batch_match_ids})
repeat=(evidence{,-holdout}/{zh-short,zh-medium,bank-short,en-medium}-normalized-direct/{is_match,find})
```

All 144 single and 48 batch cells agreed in both orders. Tests and
compilation overlapped the timing runs. The two zh-long vocabulary
sets use the same eight held-out articles.

| Source | is_match | match_ids_into | find | find_all_into | batch_match_ids | batch_find_all |
| --- | --- | --- | --- | --- | --- | --- |
| zh-long | -30.1/-29.8 | -22.4/-23.2 | -31.8/-37.1 | -32.8/-33.0 | -32.5/-35.5 | -40.4/-40.6 |
| zh-sparse | -36.9/-38.9 | -29.7/-29.9 | -42.7/-44.3 | -36.0/-37.5 | -36.3/-37.0 | -43.1/-45.4 |
| en-long | +2.5/+4.0 | +1.2/+3.1 | +1.6/+0.8 | +0.9/-4.3 | +0.6/+0.5 | +1.8/+1.8 |
| zh-short | +1.7/+1.5 | -1.0/-0.1 | -0.8/+0.4 | -0.4/-0.3 | +0.6/-2.2 | +0.2/-3.0 |
| zh-medium | +0.1/+3.0 | +1.7/-2.4 | -2.2/-4.5 | -2.6/-1.0 | +0.1/-1.5 | -2.6/-1.7 |
| bank-short | +0.8/+0.9 | +0.1/-0.1 | +0.3/+0.1 | +1.4/+0.9 | -0.2/+1.2 | -2.3/-7.2 |

Repeat only direct with five pairs and 12 ms blocks. The zh-short,
zh-medium, bank-short and en-medium is_match CPU / elapsed changes
were +7.5/+8.1%, +10.1/+9.4%, +1.1/+0.8% and +10.9/+7.8%.
The corresponding find results were -2.4/-3.9%, +0.2/-3.1%,
-0.7/-0.4% and +1.1/+0.5%. Short-query timings are sensitive to the
build. Retain this comparison alongside the instruction counts.

## Check misses independently

The two normal direct dictionaries have a witness on every long
Chinese article in both partitions. A later first occurrence still
allows early exit. Divide the original command vocabulary into every
disjoint adjacent pair, preserving order and all 26 words. Use the
same benchmark code in both workers, holding the edge-class change
constant and varying only the literal query policy. All documents
and dictionaries count, including those with no hits.

```bash
pairs=(evidence{,-holdout}/zh-sparse-normalized-direct-pair-{00..12}/{is_match,find})
```

A literal substring census on the original documents has 83/104
misses in development and 79/104 in holdout. In the timed normalized
queries all 52 signatures agreed. For is_match and find respectively
the development CPU / elapsed changes were -0.1/-0.1% and +4.0/+3.7%,
holdout -17.7/-17.8% and -18.1/-18.1%, pooled -10.5/-10.5% and
-9.3/-9.5%. Holdout simulated instructions per is_match averaged
85539 → 75153 across the 13 pairs.

Averages hide selective byte filters. Pair 06 (消息 and 搜索) had
zero development hits and one holdout hit in the census. Both words
start with the same byte. On these documents the byte occurs much
less frequently than the starts of pair 01. For 06 the combined
is_match and find CPU costs rose 27.0% and 25.7%. Holdout is_match
instructions rose 66657 → 79170. For 01 CPU fell 26.8% and 31.8%.
Pairs 00, 09 and 12 also lost time on both APIs. Keep these cases as
controls for future work on when to switch from direct scalar search
to a selective byte filter. A late edit that forces projection can
also cause a second traversal.

With the same rebuilt workers, repeat the normal direct selection
on both partitions for zh-short, zh-medium, bank-short, en-medium,
zh-long and zh-sparse, four pairs of four blocks at 10 ms. is_match
CPU changed -3.9%, -12.1%, -0.2%, -1.4%, -91.1% and -63.6%.
For find the changes were -10.6%, -15.7%, -2.2%, -3.6%, -89.6%
and -77.6%. The short and medium timing signs changed across builds.
Treat those differences as unresolved. The long early hits improved
across builds and in simulated work. After measurement the benchmark
iterator switched from chunks_exact to as_chunks for Clippy, with
the same fixed 26 inputs and pair order.
