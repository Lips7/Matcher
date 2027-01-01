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

## Fixed baseline check at 9f83dc85

The [600-selector panels](query-rollup.md) checked signatures in both
orders. The batch panel includes links-128. Measure the small local
links mask separately with the core panel above.

| Panel | CPU / wall vs e01748e5 | Holdout CPU / wall |
| --- | ---: | ---: |
| Literal single | −0.64 / −0.61% | −0.82 / −0.84% |
| Expression single | −2.54 / −2.63% | −2.21 / −2.38% |
| Batch | −2.10 / −2.29% | −2.58 / −2.88% |
| Long single | −0.37 / −0.34% | −0.32 / −0.26% |

The 120 count controls stayed within 0.5% per corpus. Relative to
e01748e5, raw-only-bounded banking is_match was +0.46/+0.40% and
IDs +0.70/+0.68%. English paragraphs were −2.64/−2.83% and
+3.16/+2.53% respectively. The old direct find timing regression
did not recur. The instruction counts and unrelated code placement
make small changes on the unchanged controls weak evidence.

Against master the core single queries were +0.03/+0.06% for banking
short, −1.04/−1.40% for banking paragraphs, −3.71/−3.69% for
English paragraphs and −45.12/−45.18% for Chinese paragraphs.
English paragraph batch IDs at 128 rules were +0.65/+0.59% with
split orders. At 26 rules they were +35.26/+35.41% while banking
short saved 24.62/24.72%. Master falls back to individual queries
for this shape. The batch loop instead visits each matching end
through a callback and updates the proof stored for that row.

### Countercheck on spelling sets

Reusing the literal short set would let the first 64 ordinals share a
word and keep the existing sparse set above that. This increased English
paragraph links-128 Boolean and ID CPU by 34.68% and 29.51% relative
to 9f83dc85. For a separate control, keep the initial 26 spellings,
append synthetic numbered words and repeatedly select eight ordinals
from 69 through 89. Also replace every third word with a low ordinal.
All 48 single-document cases regressed in both orders. The high-only
control used 9–10% more CPU and the mixture used 5–6% more. Keep the
same spelling set for the entire dictionary.

## Small local batch masks

The single-query result need not predict the best batch strategy.
The batch DFA already interleaves four documents. For a local mask
that needs only presence, keep one word per row in the 64-row tile.
Set a bit for the longest matching spelling at each accepting state.
Expand the suffix chain of each distinct head after the scan. This
includes inherited heads on nonterminal prefixes. A seen suffix ends
the walk because all its own suffixes have been delivered. Reuse the
ordinary suffix iterator. The extra stack storage is 512 bytes per tile.
No extra transition table or public buffer is required.

Compare batch_match_ids across normalized-links with 8, 16, 26, 32
and 64 rules on both partitions of the four core corpora. Also check
joined links, one-count, misses and repeated hits. Three alternatives
isolated the cost of local mask delivery.

* Separating local and folded callbacks at tile entry saved 5.64% CPU
  on banking short, 4.43% on banking paragraphs and 15.69% on English
  paragraphs against 9f83dc85. It retained the per-accept callback
  and grew native text by 4,400 bytes.
* Giving rows back to the individual scanner when they support four
  independent lanes saved 23.01% on English paragraphs but raised
  banking short CPU 8.21% and raised miss CPU 11–15%.
* Recording heads in isolation against e01748e5 saved 12.68/12.69%
  on banking short, 12.90/12.73% on banking paragraphs and
  35.90/35.96% on English paragraphs. For 26 rules, holdout
  instructions fell 15.57%, 13.70% and 36.17% respectively.
  No-hit banking and prose paragraphs saved about 3% CPU.
  Dense controls saved 46.62% and 57.93%. The separate callback
  change was unnecessary.

This loses early retirement when the first part of a row already
settles every rule. Put all 26 terms first in a 352-byte row and pad
with x. Reverse the term order in the second partition. With a 180-byte
banking prefix, links saved 2.88/3.07%. With a 99-byte prose prefix
it cost 6.02/5.76% more. Ordinary requires rows saved 13.71%, 15.32%
and 35.55% CPU across the three English corpora.

Combine head collection with 9f83dc85 and initialize the row words
inside the scanner. English batch links across five widths saved
39.57/39.60% against 9f83dc85. For 26 rules, English batch IDs saved
22.41/22.69% against master. On Chinese paragraphs the natural build
cost about 11% more against 9f83dc85 with only +0.011% instructions.
Repeat the [layout controls](query-rollup.md) with matching
Rows next_report entries at offsets 48, 0, 16 and 32 modulo 64 and
identical loop bytes. Against e01748e5 the four-layout geometric
means for 26-rule batch IDs were +0.29/+0.37% on Chinese paragraphs,
−42.75/−42.82% on English paragraphs and −18.05/−18.19% on banking
short. No source padding is part of the change.

A shorter vocabulary made the retirement tradeoff clear. With the
first eight words in the first 50 banking bytes or 28 prose bytes,
then x up to 352 bytes, batch IDs cost 96% and 117% more CPU than
9f83dc85. Repeating the first word instead raised the cost by 170%
and 233%. This motivated a check for a complete set of heads and
a second test delivering new spellings immediately.

## Other single-document controls

For mixed-edges the Boolean path can still stop at a direct rule.
Bypassing the ordinary counter for a threshold of one saved less
than 1% of Boolean instructions across the four corpora. More hits
reached notification. The 120-case screen moved −0.12%, −0.13%,
+0.97% and −0.15% CPU by corpus. Drop the extra check.

For long rows compare direct four-lane delivery on unfiltered full
scans with the six-lane buffers of 250ab9db. Keep progressive anchors
and filtered sampling unchanged. English long links is_match and
match_ids_into saved 56.76/56.78% and 57.49/57.51%. The 128-rule
timings were much closer and less stable. Placing all 26 terms at
the start allowed an early veto of every rule and saved over 90% CPU.
Repeating only eight terms, omitting one term or delaying it until the
end still saved 52–54% Boolean CPU. Dense outputs also benefit from
avoiding storage and replay. Equal-length misses, four sparse hits
and replacing the prose vocabulary with banking terms saved 7.32%,
8.37% and 5.23% respectively. Keep counters separate as in 9f83dc85.

## Retirement and scope of the final changes

Compare two fixes to delayed batch delivery. Checking for a complete
word of heads after setting each bit lets a lane refill even when the
rest of its row is dense. Against 9f83dc85 the eight-term repeated-tail
control went from 1,592 to 1,181 instructions per banking row and from
1,430 to 995 per prose row. In the five-width panel, CPU and wall fell
11.68/11.70%, 13.66/13.64% and 33.98/34.24% respectively for banking
short, banking paragraphs and English paragraphs. This is the selected
retirement check.

The other fix merged a spelling on its first visit and checked the
whole proof immediately. This preserves early retirement on a shared veto
or an alternative. It saved only 3.85%, 0.16% and 11.87% instructions
at 26 rules against 9f83dc85. It also cost 15.20%, 18.02% and 42.03%
more CPU across widths than delaying the merge without retirement.
A shared veto can still force more reading in the chosen implementation.
This applies only to the eligible short local batch ID path. Counts,
boundaries, positions and joint raw and folded proofs stay separate.

For long single documents only change the local mask schedule when
every rule has a veto and the DFA is unfiltered. Filtered DFAs cannot
split into four lanes and need the existing dense candidate sampler.
The larger presence-only plan has no equivalent all-veto mask and keeps
its previous long scan.

### One spelling can veto every rule

Test 512 identical rows against bank~stop, ank~stop and nk~stop.
Use both raw and NORMALIZE, lengths 64 and 352 bytes, stop at the
start, at the end or absent, and fill with repeated bank or x.
The normalized plan at e342fd00 kept reading even after the first
stop. For 352-byte rows the leading veto raised CPU by 904% with
the dense tail and 570% with the empty tail against 9f83dc85. The
raw plan stayed within 3%. A late veto or no veto saved about 70%
on the dense normalized rows, but that benefit does not justify
giving up the immediate decision.

Make eligibility a compile-time decision. Each spelling already
has a veto mask. If one equals the valid rule bits, that spelling
alone can settle the row. Keep immediate delivery in this case.
The check visits at most 64 mask entries during construction and
adds no work per hit. Leading veto instructions per row fell from
5,012 and 3,488 to 474 in both cases, against 471 at 9f83dc85.
Multiple spellings can still collectively settle the proof before
all heads arrive. No union table or extra per-hit decision is used.

## Delivery at a5201dcd

The final code includes the compile-time shared veto decision. On the
core panel against e01748e5, 62 of 64 selectors saved CPU in both orders.
One cost more and one split. The averages below include is_match,
find_any, match_ids_into and batch_match_ids on both widths and both
partitions. They are specific to these fixtures.

| Corpus | CPU / wall vs e01748e5 | CPU / wall vs edb357f9 |
| --- | ---: | ---: |
| Banking short | −4.37 / −4.38% | −7.95 / −7.80% |
| Banking paragraphs | −12.21 / −12.22% | −5.75 / −5.39% |
| English paragraphs | −15.58 / −15.61% | −1.85 / −1.97% |
| Chinese paragraphs | −5.88 / −5.72% | −48.22 / −48.25% |

English paragraphs versus e01748e5 broke down as follows.

| Width | is_match | match_ids_into | batch_match_ids |
| --- | ---: | ---: | ---: |
| 26 | −23.35 / −24.07% | −21.07 / −21.27% | −35.06 / −34.97% |
| 128 | −11.04 / −10.55% | −4.58 / −4.42% | −13.96 / −14.27% |

Against 9f83dc85, long English 26-rule is_match saved 56.62/56.63%
and IDs saved 56.30/56.33%. An independent order-paired run at 7 ms
instead of 6 ms saved 57.71/57.67% and 56.52/56.45%. Instructions
fell 60.4%. Equal-length misses, sparse hits and the banking vocabulary
on prose saved 5–8% CPU with slightly more instructions. On the same
baseline, the eight-term prefix tests saved 35–42% CPU including
dense tails. On the 120 count, raw and guarded controls, CPU ranged
from −4.06% to −0.62% by corpus.

The standard panels use three worker pairs per order and four 4 ms
blocks per pair. Pin one panel per vCPU. The long panel includes
links-128 and excludes the smaller all-veto case above.

| Panel | CPU / wall vs e01748e5 | Holdout CPU / wall | CPU lower / higher / split |
| --- | ---: | ---: | ---: |
| Literal single | −0.46 / −0.41% | −0.47 / −0.35% | 74 / 34 / 52 |
| Expression single | −4.32 / −4.34% | −3.97 / −3.96% | 114 / 13 / 33 |
| Batch | −3.10 / −3.20% | −2.56 / −2.81% | 107 / 13 / 40 |
| Long single | −0.28 / −0.30% | −0.25 / −0.26% | 44 / 29 / 47 |

The common benchmark build uses 3,377,894 bytes of native text and
4,277,537 bytes of read-only data, up 5,264 and 32 bytes from e01748e5.
The master control uses 1,734,118 and 3,154,457 bytes. Functional
verification used the original harness, 662 native tests, 205,738
extended differential cases, and 116 tests each under AArch64 musl
QEMU and Node WASI. Formatting and all-target, all-feature Clippy
with warnings denied passed.

### Master comparison

These numbers include all earlier work on perf/matcher. Do not
attribute them to the changes since e01748e5.

| Panel | CPU / wall vs edb357f9 | Holdout CPU / wall |
| --- | ---: | ---: |
| Literal single | −45.58 / −45.68% | −45.56 / −45.68% |
| Expression single | −43.35 / −43.39% | −42.97 / −43.03% |
| Batch | −43.35 / −43.44% | −42.35 / −42.49% |
| Long single | −67.28 / −67.44% | −66.38 / −66.55% |

Across the 600 selectors, 556 used less CPU in both orders, 23 more
and 21 split. For wall time the counts were 558, 22 and 20. Against
e01748e5 the corresponding counts were 339, 89 and 172 for CPU and
338, 95 and 167 for wall time. The two runs used matching units,
signatures and selector sets. Direction counts include small differences.

One residual gap is long English links-128. Against master, find_any
cost +6.40/+6.55% and is_match +3.19/+3.21%. Boolean instructions
rose 13.71% before this round and stayed essentially flat since
e01748e5. Master allowed immediate witness delivery even when every
rule needed a final veto check. The wide plan now buffers a complete
scan. The four-lane countercheck cut instructions but split on CPU
for is_match (+0.03% pooled) and saved 3.06% on IDs. Keep the simple
full scan here. The immediate stop available to a local all-veto mask
does not extend to this plan.

### Placement checks on the delivered code

Against e01748e5, the natural binary showed +8.61%, +10.52% and
+6.88% CPU on English paragraph direct, shared and disjoint find,
and +10.93% on Chinese short disjoint IDs. At matched loop offsets
the four-layout geometric means were +1.58%, +1.76%, +1.43% and
+0.64%. Use both orders and 8 ms blocks. English paragraph links
batch IDs at 26 rules saved 38.39/39.17% across layouts. Chinese
paragraph links Boolean and batch IDs changed +0.35/+0.55% and
+0.43/−0.98%. The natural Chinese speedup is sensitive to placement.

In the 352-byte shared veto probe, matched test-only relinks with
0, 16, 32 and 48 bytes of padding and rotated CPUs gave dense-tail
CPU changes of +36.57%, −1.17%, −0.45% and −24.37% against 9f83dc85.
The geometric means were +0.40/+0.36% for dense tails and
+0.68/+0.72% for sparse tails. The batch entry had the same 2,014
instructions after relocation normalization. Its alignment changed.
Both versions execute about 114 DFA scan instructions per row for
64 and 352 bytes. The longer row adds 210 instructions in the caller,
which checks whether the ASCII view can be used. Early retirement is
working. No further query dispatch change follows from this timing.
