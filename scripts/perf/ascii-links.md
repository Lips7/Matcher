# Unordered IDs and repeated spellings

Use e01748e5 as the fixed baseline and edb357f9 as the master control.
Build the locked profile harness with the same stream benchmark adjustment
on both branches. Omit the unrelated stream reuse case missing on master.
Use the [paired procedure and fixture weights](query-rollup.md) in both
orders with three worker pairs, four blocks and 7 ms for the core panel.
Keep one corpus per pinned worker. Check result digests and units before
pooling. All percentage pairs below report CPU then wall time.
For instruction counts, subtract one pass from five passes under Callgrind
and divide by four times the document count. Use the holdout partition.

```bash
core=(evidence{,-holdout}/{bank-short,bank-medium,en-medium,zh-medium}-normalized-{links,links-128}/{is_match,find_any,match_ids_into,batch_match_ids})
widths=(evidence{,-holdout}/{bank-short,bank-medium,en-medium,zh-medium}-normalized-{links-8,links-16,links-32,links-64,links-96,links-256}/{is_match,match_ids_into})
```

## Single documents

Of 195 English paragraphs, 190 were between 128 and 383 bytes.
For links, master delivered directly on those 190 rows. The branch
buffered all 195. On links-128 both versions checked 8,403 occurrences
and sent 3,111 notifications. The extra work came from storing and
draining accepting states. The short block fit without overflow.

Use the existing minimum evidence window for unordered ID blocks.
Shorter eligible DFAs deliver from four lanes. Each end has one owner
even across a split, so counts still receive every occurrence.
Ordered evidence keeps its shorter six-lane option.

The isolated change reduced English links instructions per document
by 21.54% for is_match and 21.39% for match_ids_into. The corresponding
links-128 changes were −13.62% and −12.33%. All four ended within
2.1% of master. On the wider panel (5 ms), all 24 selectors per English
corpus used less CPU in both orders. Banking short, banking paragraphs
and English prose changed by −3.73/−3.76%, −10.36/−10.38% and
−13.51/−13.44% respectively. Chinese timing moved with code placement
even when the measured instruction count barely changed.

## Batch IDs

For a standalone, unguarded presence group the row consumer can reuse
the single-document spelling set. It spans the saved DFA states and the
continuation after the 24th accepting end. Each new row starts fresh.
In joined scopes a later exact spelling can qualify after an earlier
folded match, so they keep the original checks.

On English links-128 this took notifications from 8,260 to 3,111,
including five fallback rows. Instructions per document went from
14,050 to 11,066 (−21.24% versus direct delivery alone, −1.05%
versus master). Banking paragraphs saved 2.67% and short rows 0.82%.
The small local mask path bypasses this consumer.

## Combined screen relative to e01748e5

| Corpus | Single, three APIs across both widths |
| --- | ---: |
| Banking short | −3.31 / −3.08% |
| Banking paragraphs | −10.36 / −10.84% |
| English paragraphs | −14.59 / −14.46% |
| Chinese paragraphs | −0.40 / −0.37% |

English batch_match_ids changed by −16.74/−16.75% for links-128
and +3.02/+2.20% for the unchanged small mask plan. The two changes
together added 480 bytes of native text in this build. Neither adds
a dictionary table or a per-query buffer.

### Checkpoint 250ab9db and counterexamples

The first checkpoint moved *all* short ID scans to immediate delivery.
The wider batch screen used links-32/64/96/128/256 across four batch
APIs on both partitions. English paragraph IDs at 96, 128 and 256
rules improved by 14.55%, 12.51% and 14.24% CPU. At 128 rules the
difference against master was +0.91/+0.82%, with split orders.

Extending the comparison beyond links found a regression in
raw-only-bounded. Each rule has a lower and upper count plus a veto.
On banking paragraphs is_match cost +27.92/+28.19% and match_ids_into
+26.65/+27.14%. English paragraphs showed +9.17/+9.11% and
+9.34/+9.45%. Both orders agreed. For the 52 banking holdout rows
the old scanner buffered 51 rows. Moving 45 to four lanes put
DenseBlocks counter updates in the transition loop. Instructions rose
9.72% for is_match and 9.50% for IDs. Every row had evidence.

Separate presence from counting at the call site. The presence scan
can use the existing immediate delivery mode below one evidence window.
Counted proofs and anchors keep their prior scheduling. This uses no
language, data-dependent sample or new length cutoff.

A separate six-lane experiment stored a bit per longest output for
up to 64 spellings, expanding each fixed suffix chain once per block
and retaining the seen set between blocks. English links CPU fell
30.30% against e01748e5 but banking short rose 4.01% and banking
paragraphs saved only 5.92%. Compared to simple direct delivery,
banking instructions rose about 6% on short inputs and 10.5% on
paragraphs. Drop the additional scanner and suffix iterator.

### Presence-only dispatch

Relative to 250ab9db, banking paragraph bounded Boolean and IDs fell
19.25/19.12% and 20.25/20.14%. English paragraphs fell 7.75/7.76%
and 9.57/9.60%. For both corpora the bounded instruction difference
against e01748e5 was below 0.01%.

Relative to e01748e5, the 12 core single-document cases per corpus
changed by −3.87/−3.72% on banking short, −12.95/−12.97% on banking
paragraphs, −14.80/−14.80% on English paragraphs and −0.23/−0.27%
on Chinese paragraphs. All 36 English cases saved CPU in both orders.
English paragraph links saved 22.25/22.19% and links-128 saved
11.13/11.16%. Batch IDs saved 15.56/15.36% at 128 rules. The small
mask control rose 4.07/2.29%. The text section was 3,372,982 bytes,
352 bytes above the baseline in this build.
