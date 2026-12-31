# End-to-end query comparison

Compare 7fecb302 to ea9b2d8b directly. Use the [paired procedure](shared-alternatives.md)
on both corpus partitions with three worker pairs per order and four
4 ms blocks. Each panel stays on a single vCPU for both orders. Panels
run concurrently. Verify both binary fingerprints and the original
baseline with native_report.py.

```bash
literal=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-{normalized-direct,normalized-shared-or-256,normalized-disjoint-or-1024,raw-only-or-25}/{is_match,find_any,find,match_ids_into,find_all_into})
expr=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{links-128,mixed-edges,boundary,links}/{is_match,find_any,find,match_ids_into,find_all_into})
batch=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,shared-or-256,links-128,boundary}/{batch_is_match,batch_find_any,batch_find,batch_match_ids,batch_find_all})
long=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-normalized-{direct,shared-or-256,links-128,boundary}/{is_match,find_any,find,match_ids_into,find_all_into})
python3 scripts/perf/native_report.py forward.tsv --reverse reverse.tsv --baseline "$base"
```

Use cost_mix with replay disabled on the pooled samples of each panel.
Each fixture gets one row, averaging APIs within a fixture. CPU and
wall deltas use the same baseline CPU weights. These panels exercise
different result contracts and dictionary shapes. No production traffic
weights are assumed. The order counts use the two independent order
medians for each selector after orienting them to the same baseline.
Each selector counts once regardless of cost. Any tie or sign change
stays unresolved. A shared direction alone cannot establish significance.

| Panel | CPU | Wall | CPU lower both orders | Higher both | Split or tied |
| --- | ---: | ---: | ---: | ---: | ---: |
| Literal single | -5.6% | -6.0% | 121 | 20 | 19 |
| Expression single | -5.4% | -5.5% | 84 | 32 | 44 |
| Batch | -1.8% | -1.8% | 99 | 21 | 40 |
| Long single | -2.3% | -2.3% | 40 | 37 | 43 |

| CPU by contract | Literal | Expression | Batch | Long |
| --- | ---: | ---: | ---: | ---: |
| is_match | -12.8% | -2.5% | -2.7% | +0.8% |
| find_any | -24.0% | -3.0% | -3.4% | 0.0% |
| find | -19.0% | -8.2% | -2.0% | -1.2% |
| IDs | +0.2% | -1.8% | -0.4% | -6.8% |
| All positions | -2.3% | -8.4% | -1.9% | -0.8% |

## Regressions to investigate

* Chinese medium normalized disjoint-1024 IDs and positions rose
  about 21% and 13% CPU across the two partitions. Chinese short IDs
  rose about 9%. Check the single-subscriber collector independently
  of the [long-input fanout changes](literal-subscribers.md).
* Chinese sparse normalized shared-256 is_match and find_any rose
  14.4% and 11.3% CPU in a separate 9 ms rerun. Holdout Callgrind
  counts moved +0.31% and +0.21%. On technical documents using that
  vocabulary size, CPU rose 6.8% and 5.2% with instruction increases
  of 4.2% and 2.1%. Check the long witness path separately from
  [short aligned answers](aligned-answers.md).
* Chinese medium normalized direct batch_find rose about 8% CPU
  across the partitions. The corresponding batch API overall fell 2%.

## Follow-up on batch_find

Compare 7fecb302 to 823f269b with the same procedure at 9 ms.

```bash
first=(evidence{,-holdout}/{zh-medium,en-medium,zh-short,bank-short}-normalized-{direct,shared-or-256}/{batch_find,find})
```

Chinese medium direct uses the single-row find fallback for every row.
The normalized dictionary has no folded ASCII batch DFA here. CPU rose
2.9% batch and 2.7% single. Wall rose 3.3% and 2.8%. On holdout,
single find went from 1119 to 996 simulated instructions per row.
The shared-256 control moved +0.2% batch and -5.3% single CPU.
English medium direct fell 16.1% batch and 24.7% single. Test the
single-query start filter before changing batch dispatch.

## Full comparison through adef1fc2

Repeat the four panels above with the same 7fecb302 baseline and
adef1fc2 as the candidate. All values below are direct comparisons.
Each sign count includes both partitions as separate selectors.

| Panel | CPU | Wall | CPU lower both orders | Higher both | Split or tied |
| --- | ---: | ---: | ---: | ---: | ---: |
| Literal single | -8.2% | -8.9% | 127 | 10 | 23 |
| Expression single | -4.8% | -5.0% | 77 | 45 | 38 |
| Batch | -2.1% | -3.0% | 100 | 29 | 31 |
| Long single | -2.8% | -3.1% | 55 | 17 | 48 |

| CPU by contract | Literal | Expression | Batch | Long |
| --- | ---: | ---: | ---: | ---: |
| is_match | -14.7% | -2.7% | -3.5% | -0.2% |
| find_any | -24.9% | -2.5% | -4.7% | -0.7% |
| find | -20.8% | -7.2% | -0.6% | +0.3% |
| IDs | -4.7% | -1.0% | -1.0% | -8.5% |
| All positions | -3.8% | -8.0% | -2.3% | -0.7% |

The Chinese medium disjoint-1024 ID and position regressions reversed
to -19.1% and -18.8% CPU. Chinese medium direct batch_find changed
to -9.8%. Two other groups now warrant their own checks. The small
normalized links dictionary on Chinese medium rose 12.9% for is_match,
10.3% for find_any and 11.4% for IDs. English medium batch_find_any
rose 15.3% on direct and 12.7% on shared-256. Use the same paired
procedure with 10 ms blocks for the follow-up.

```bash
repeat=(evidence{,-holdout}/{zh-medium,zh-short}-normalized-{links,links-128}/{is_match,find_any,match_ids_into} evidence{,-holdout}/{en-medium,bank-short}-normalized-{direct,shared-or-256}/{batch_find_any,batch_is_match,batch_match_ids})
```

The longer rerun kept the direction. Chinese medium links CPU rose
10.9% for is_match, 9.4% for find_any and 9.6% for IDs. On links-128
the same changes were +0.5%, +0.1% and -0.8%. Holdout Callgrind
instructions for links moved +0.51%, 0.00% and +0.01% respectively.
English medium batch_find_any rose 12.9% direct and 12.3% shared-256,
even though simulated instruction counts fell 2.3% and 2.4%. The
corresponding batch_is_match timings fell 3.2% and 2.8%. These results
leave the source of the timing regressions open. The counts alone
cannot distinguish instruction costs, memory stalls or layout effects.

## Full comparison with resumable scalar scanning

With the [resumable scalar loop](scan-sharing.md), run the four
panels once more directly against 7fecb302. The extra spelling
answer array and the dynamic batch callback are absent.

| Panel | CPU | Wall | CPU lower both orders | Higher both | Split or tied |
| --- | ---: | ---: | ---: | ---: | ---: |
| Literal single | -7.5% | -8.6% | 119 | 13 | 28 |
| Expression single | -5.6% | -6.2% | 85 | 36 | 39 |
| Batch | -1.8% | -1.9% | 110 | 29 | 21 |
| Long single | -2.8% | -3.1% | 73 | 16 | 31 |

Chinese medium links CPU was still higher by 4.0% on is_match,
3.8% on find_any and 2.9% on IDs. English medium batch_find_any
fell 2.9% direct and 5.4% shared-256. The English folded dictionary
does not use the scalar loop, so the reversal is consistent with
placement sensitivity. The earlier regression remains relevant to
future builds. Literal find_any improved 26.0% CPU with all 32
selectors faster in both orders.

## Folded witnesses and mask starts

Use the original four panels and procedure above. Compare the combined
witness and mask changes in 6e19f815 with 33508f17. Also compare
to the same source with only the short folded witness change removed
(restore matcher_rs/src/query/literals/witness.rs and
matcher_rs/tests/unit/query/witness.rs
from a0896d88). Use the ordinary, unpadded executables. The
second comparison isolates the folded witness, with the same offsets
modulo 64 for three hot scan loops.

| Panel | CPU / wall vs 33508f17 | CPU lower / higher / split | CPU / wall vs filter alone with paired witnesses |
| --- | ---: | ---: | ---: |
| Literal single | +0.25% / +0.30% | 56 / 70 / 34 | -0.93% / -0.90% |
| Expression single | +2.11% / +2.23% | 19 / 93 / 48 | +0.35% / +0.32% |
| Batch | +0.85% / +0.77% | 24 / 100 / 36 | +0.15% / +0.15% |
| Long single | +0.63% / +0.76% | 26 / 45 / 49 | -0.08% / -0.05% |

English medium literal is_match and find_any fell 24.75% and 30.04%
CPU against 33508f17. Chinese medium expressions rose 9.27% CPU.
The latter group uses the scalar transition loop. See the
[placement controls](aligned-answers.md#combining-the-witness-and-mask-changes)
before attributing this cost to verification of candidate starts.

Holdout instruction counts in the combined build support the
folded witness savings. English medium direct, shared-256 and
disjoint-1024 is_match fell 41.56–41.61% and find_any fell
34.41–35.01%. Banking short fell 11.58–13.26% and 7.31–8.38%
respectively, including direct-16. Both sources stayed within
0.04% on find. Chinese medium links-8 is_match and IDs fell
24.02% and 24.21%. For 16 to 64 terms counts rose 0.32–0.35%
and short rows rose 0.65–0.73%.

### Four matched layouts

Relink each worker as in [the paired witness experiment](scan-sharing.md#placement-check-for-the-paired-witness).
Match baseline padding of 0, 16, 32 and 48 bytes to 32, 48, 0 and 16
bytes in the candidate. These pairs match the offsets modulo 64 of
all three inner loops. Check that the same byte ranges are identical
on all eight workers. Use three pairs of four 6 ms blocks per order
and one vCPU per matched pair. Run both corpus partitions.

```bash
english=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{direct,direct-16,shared-or-256}/{is_match,find_any,find})
chinese=(evidence{,-holdout}/{zh-short,zh-medium}-normalized-{direct,links-8,links,links-64}/{is_match,find_any,match_ids_into})
```

Compute cost ratios for each shape and layout, then take the geometric
mean across layouts. English medium direct changed -16.96% / -16.99%,
shared-256 -17.11% / -17.15%, and direct-16 -0.27% / -0.10%.
The latter is a bypass control. CPU changes on the banking shapes
ranged from -2.46% to -2.13%. Chinese medium links-8 changed
-24.75% / -24.77%. Direct, links and links-64 changed +0.62% / +0.60%,
+0.48% / +0.50% and +0.55% / +0.53%. Chinese short direct rose
0.97% / 0.96% and the three short links shapes rose 1.91–2.49% CPU.
The matched comparison leaves smaller short-input costs to investigate
alongside the large placement differences of unpadded builds.

### Adding per-lane membership

Repeat against 33508f17 with 3e020d28. The batch ID and position
contracts changed -2.65% / -2.64% and -1.04% / -1.06% respectively,
but batch_is_match and batch_find_any rose 2.17% / 2.20% and
2.83% / 2.92%. Chinese medium expression CPU rose 9.86% with
37 of 40 selectors slower in both orders.

| Panel | CPU | Wall | CPU lower / higher / split |
| --- | ---: | ---: | ---: |
| Literal single | +0.23% | +0.66% | 60 / 63 / 37 |
| Expression single | +1.97% | +2.01% | 20 / 90 / 50 |
| Batch | -0.33% | -0.31% | 29 / 97 / 34 |
| Long single | +0.85% | +0.82% | 35 / 45 / 40 |

### Retaining the witnesses and lane membership without mask starts

Remove the normalized expression mask prefilter from 3e020d28.
Keep both folded and paired witnesses and the batch membership word.
The start probe saved work on sparse fragments and small dictionaries,
but added work on common short queries. Do not infer the effect of
removing the probe from timing alone. The scalar loop also moved
from offset 48 to 32 modulo 64. Simulated instruction changes for
Chinese links at widths 8 through 64 were within 0.012% of 33508f17
on the checked short, medium and 512-byte inputs.

Repeat the original unpadded four panels against 33508f17.

| Panel | CPU | Wall | CPU lower / higher / split |
| --- | ---: | ---: | ---: |
| Literal single | +0.11% | +0.20% | 51 / 65 / 44 |
| Expression single | +0.60% | +0.58% | 26 / 59 / 75 |
| Batch | -1.15% | -1.15% | 38 / 68 / 54 |
| Long single | +1.15% | +1.15% | 31 / 44 / 45 |

The literal mix hides different costs by API. Single is_match and
find_any fell 3.81% and 8.02% CPU, while find, IDs and positions rose
0.44%, 1.08% and 0.98%. Chinese medium expression CPU rose 0.67%.
English long find rose 4.68% with all eight selectors slower in both
orders. Keep it as a regression control. These panels do not include
the paired article dictionaries.

Repeat the following controls with both orders, three worker pairs
and four 8 ms blocks on both corpus partitions.

```bash
folded=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{direct,direct-16,shared-or-256,disjoint-or-1024}/{is_match,find_any,find})
paired=(evidence{,-holdout}/zh-long-{paired-bank,paired-prose}/{is_match,find_any})
other=(evidence{,-holdout}/{zh-short,zh-medium}-normalized-{links-8,links,links-64,direct,shared-or-256}/{is_match,find_any,match_ids_into} evidence{,-holdout}/en-medium-normalized-links/{is_match,find_any})
```

The two paired article dictionaries improved 14.55% CPU and 14.64%
wall, with development and holdout CPU down 13.55% and 15.43%.
For the two eligible witness APIs the four banking dictionaries
improved 3.30% / 3.32%. The three eligible prose dictionaries improved
32.07% / 32.10% (32.53% and 31.55% CPU by partition). All twelve
prose selectors improved in both orders. The bypassed direct-16
prose witnesses rose 1.26% / 1.14%.

Callgrind on holdout shows an extra six to seven instructions per
Chinese witness on the original scalar route. For direct, shared-256
and disjoint-1024 is_match the increases were 1.15–1.49% on short
rows and 0.55–0.74% on medium rows. This is a real dispatch cost.
For English long find all four shapes changed by at most 0.05% in
simulated instructions. The timing difference needs a separate check.

For this build the native all-features suite passed 658 tests.
The separate extended comparison passed 205,738 cases across five
contracts. Formatting and all-target all-feature Clippy with warnings
denied passed. The focused batch, literal, witness, masked expression
and scalar trie suites passed 112 tests each under QEMU AArch64 musl
and Node WASI. The native timings above are from x86-64 only.

### Layout controls for 92236daa

Repeat both orders with three pairs and four 10 ms blocks. Compare
the same candidate against 33508f17 and a diagnostic build of that
baseline padded by 16 bytes to match the three hot loop offsets
modulo 64. Keep the production binaries unpadded. Both partitions
use normalized dictionaries. Chinese is_match covers direct, shared
OR 256 and disjoint OR 1024. English long find and batch_find_any
cover direct, shared OR 256, links 128 and boundary. The wide batch
collectors cover direct 256 on banking and English medium.

| API and input | Natural CPU / wall | Matched CPU / wall |
| --- | ---: | ---: |
| Chinese short is_match | +2.97% / +2.47% | +1.77% / +2.33% |
| Chinese medium is_match | +3.33% / +3.67% | +0.11% / -0.15% |
| English long find | +2.37% / +2.55% | +0.08% / +0.53% |
| Short and medium batch_find_any | +3.64% / +3.56% | -0.73% / -0.81% |
| Wide batch IDs and positions | +1.79% / +1.26% | +2.44% / +2.39% |

Layout accounts for much of the medium and long variation. Two
residual costs warrant attention. Short Chinese witnesses still
do extra dispatch work. The wide collectors also show increased
holdout instructions for IDs and positions, respectively 1.083%
and 0.646% on English medium and 0.238% and 0.111% on banking
medium. Chinese short and medium batch_find_any gained three to
four instructions on direct and shared dictionaries. Matched offsets
alone cannot isolate all effects of code generation.

### Batch retries, veto masks and delayed stream lookup

Combine the [folded retry](aligned-answers.md#batch-witnesses-after-a-source-miss)
and [combined masks](scan-sharing.md#selecting-the-combined-index-directly)
on top of 8de07153. Retain the dedicated Boolean batch.exists loop,
borrow scratch once for general fallback rows and retrieve the
stream DFA only on an actual edit in both single and batch queries.
The earlier batch retry experiment used batch.first for both
answers. On English medium direct-16 that change increased Boolean
instructions by 0.63% against 92236daa and grew the full scan from
3,950 to 4,354 bytes. With batch.exists, those instructions were
within 0.03% of 92236daa.

Against 8de07153, the two batch APIs on English medium direct-16
saved 12.88% CPU / 12.79% wall. Direct, shared OR 256 and disjoint
OR 1024 saved 49.50% / 49.51%. Banking short saved 10.35% / 10.40%
and 11.67% / 12.02% respectively. The links and one-count shapes
saved 33.46% / 33.11% on banking short, 21.05% / 21.25% on banking
medium and 5.08% / 5.08% on prose medium.

Reject this combination. On Chinese short and medium, single is_match
took 15.22% and 19.00% more CPU. Single find_any took 13.16% and
17.88% more. The two batch witness APIs on direct, shared OR 256
and disjoint OR 1024 took 11.76% and 13.53% more CPU. Short and
medium direct is_match used 0.99% and 0.56% fewer instructions on
holdout. The scalar loop moved from offset 16 to 48 modulo 64.

Repeat the four matched layouts above against 33508f17, confirming
identical bytes in all three inner loops. Use both partitions, both
orders, three pairs of four 7 ms blocks, with is_match, find_any,
batch_is_match, batch_find_any and batch_match_ids. Take the geometric
mean across the four layouts for each source and dictionary.

| Chinese input | Short CPU / wall | Medium CPU / wall |
| --- | ---: | ---: |
| Direct | +0.62% / +0.63% | +0.27% / +0.25% |
| Shared OR 256 | +0.93% / +1.01% | +0.11% / +0.07% |
| Links | +0.10% / +0.15% | +0.39% / +0.41% |
| Links 64 | +0.05% / +0.09% | -0.10% / -0.18% |

The controls explain most of the natural regression but do not remove
it from the benchmark users would build. Drop the separate stream
plan check and use the existing stream lookup for both callers.

### Combined batch witnesses

Use 8de07153 as the adjacent baseline and 33508f17 as the fixed
baseline. Retain the original stream_index check. Share folded_miss
between the source witness and the batch fallback. Choose eligibility
once per batch. Only retry short, nonempty rows without an answer,
keeping enough input before the first edit for a crossing match.
Convert both a resumed subscriber and a proved expression to the
requested answer from its global rule slot. Keep the direct Boolean
scan and the original subscriber lookup for aligned source hits.

The expression path checks for a combined index with no early
witness before probing row lengths. It shares final masks with ID
collection and borrows scratch once for all other rows. Only the
two witness APIs may bypass projection on a surviving source hit.
Leftmost positions, replacement, ID collection and exhaustive
positions retain their own ordering and completeness requirements.

The candidate and both baselines have the same natural offsets
modulo 64 at the three monitored inner loops (16, 48, 32). The
linked profile worker's text section is 3,382,534 bytes, up 5,904
from 8de07153 and 25,728 from 33508f17.

#### Holdout work per row

Subtract one Callgrind pass from five and divide by four times
the row count. Take the geometric mean of candidate-to-baseline
ratios, giving equal weight to direct, shared OR 256 and disjoint
OR 1024 and the two witness APIs. Count the batch equivalents
separately. These simulated instructions are independent of the
native timing weights.

| Input | Single vs adjacent | Batch vs adjacent | Single vs fixed | Batch vs fixed |
| --- | ---: | ---: | ---: | ---: |
| Banking short | -0.62% | -10.39% | -11.16% | -10.38% |
| English medium | -1.37% | -42.98% | -39.14% | -43.42% |
| Chinese short | -0.34% | -0.20% | +0.67% | +0.79% |
| Chinese medium | -0.20% | -0.11% | +0.30% | +0.37% |

For links and one-count, the two batch witnesses together used
22.33%, 14.62% and 5.10% fewer instructions against the fixed
baseline on banking short, banking medium and prose medium.
The nonparticipating normalized-links, mixed and raw-only-bounded
controls rose by at most 0.90% against the adjacent baseline.

#### Paired dictionaries

Use both orders with three pairs and four 10 ms blocks on both
partitions. Compare paired-bank and paired-prose on zh-long, en-long,
zh-short and bank-short using is_match and find_any against 33508f17.
CPU / wall fell 17.82% / 17.78% on Chinese long and 2.22% / 2.40%
on English long. All eight selectors on each long source improved
in both orders. Holdout instructions fell 30.26–30.99% on Chinese
long and 1.59–17.70% on English long. Chinese short cost 1.44% /
0.68% more and banking short 0.97% / 0.89% more, with simulated
instructions down 0.06–0.19%. Neither short control runs the
paired document loop.

#### Adjacent native checks

Repeat the natural four-dictionary literal panel from the folded
retry trial. Include direct-16 as a separate control. Use three
pairs of four blocks per order at 7 ms for singles and 8 ms for
batches. Singles include find, is_match and find_any. The batch
columns include batch_is_match and batch_find_any.

| Input | Four dictionaries, single CPU / wall | Three dictionaries, batch CPU / wall | Direct-16 batch CPU / wall |
| --- | ---: | ---: | ---: |
| Chinese short | -2.12% / -1.94% | +0.53% / +0.60% | +0.42% / +0.31% |
| Chinese medium | -1.43% / -1.32% | -1.34% / -1.29% | +0.14% / +0.17% |
| Banking short | -1.11% / -1.02% | -11.01% / -11.07% | -8.52% / -8.53% |
| English medium | -0.04% / -0.08% | -48.21% / -48.20% | -1.46% / -0.60% |

All 24 English selectors across the three main shapes improved in both
orders. The English medium direct-16 control mixes a 3.95% CPU rise on
batch_is_match with a 7.07% fall on batch_find_any. The earlier
double-digit Chinese witness penalties did not recur.

Use the [combined mask panel](scan-sharing.md#batch-witnesses-with-vetoes-on-every-rule)
at 6 ms. On links and one-count banking short and medium saved
33.61% / 33.70% and 21.22% / 21.05% with all 16 selectors faster
in both orders. English medium saved 2.37% / 2.40%, with five faster,
one slower and two split. Excluding these shapes and normalized-direct
from the English sources, witness controls changed +0.66%, -0.56%
and -0.38% CPU respectively. On Chinese medium all shapes except
normalized-direct changed +0.31% / +0.75%. On fullwidth banking
inputs the two target shapes cost 2.26% / 1.90% more on short rows
and 2.53% / 1.77% more on medium rows.

The native all-features suite passed 660 tests and the separate
extended comparison passed 205,738 cases. Formatting and all-target
all-feature Clippy with warnings denied passed. The focused suites
passed 114 tests each under QEMU AArch64 musl and Node WASI.
Performance numbers are native x86-64 only.

### Fixed baseline and release controls for 932f4efd

Use the same timing protocol as for the adjacent comparison, now
against 33508f17. Pool only is_match and find_any for singles and
their batch equivalents for batches. The three shapes in this table
are normalized direct, shared OR 256 and disjoint OR 1024. Keep
direct-16 separate because the English vocabulary uses a different
plan.

| Input | Single CPU / wall | Batch CPU / wall | Batch direct-16 CPU / wall |
| --- | ---: | ---: | ---: |
| Banking short | -5.53% / -5.35% | -10.87% / -10.84% | -8.62% / -8.88% |
| English medium | -34.33% / -34.29% | -41.22% / -41.47% | +10.42% / +10.39% |
| Chinese short | -0.15% / -0.16% | +0.88% / +1.03% | +0.64% / +0.61% |
| Chinese medium | +2.82% / +3.04% | +1.33% / +1.59% | +0.93% / +0.87% |

All 24 English batch selectors in the three-shape panel improved
in both orders. The same held for all twelve English medium singles
and eleven of twelve banking singles. On links and one-count the
two batch APIs saved 33.30% / 35.07% on banking short, 17.48% /
17.09% on banking medium and 5.25% / 4.18% on prose medium.
Holdout CPU alone fell 33.71%, 15.58% and 4.39%. With fullwidth
edits banking short changed +0.69% / +0.65% and banking medium
-0.54% / -0.44%.

Repeat the [membership panels](short-membership.md#choosing-the-collector-before-the-first-hit)
for ID and position collection. In the natural 60-selector panel
51 improved CPU in both orders against the fixed baseline, one
regressed and eight split. All 60 repeated selectors improved.

| English dictionaries | CPU / wall vs 8de07153 | CPU / wall vs 33508f17 |
| --- | ---: | ---: |
| Up to 64 rules | +1.22% / +1.15% | -12.22% / -12.27% |
| Repeated | +0.34% / +0.31% | -15.08% / -15.12% |
| 256 rules | +0.22% / +0.21% | -0.46% / -0.34% |
| 256 rules, repeated | -0.41% / -0.80% | +0.09% / +0.07% |

#### Full panels and regression checks

Repeat the 600 selectors at the top of this file using the same
worker protocol, both partitions and both orders. All signatures
agreed. Each cell below reports CPU / wall. The last column uses
only the held-out partition against the fixed baseline.

| Panel | vs 8de07153 | vs 33508f17 | Holdout vs 33508f17 |
| --- | ---: | ---: | ---: |
| Literal single | -0.52% / -0.50% | -1.00% / -0.94% | -1.44% / -1.10% |
| Expression single | -0.07% / -0.40% | -0.56% / -0.49% | -0.21% / -0.11% |
| Batch | -0.20% / -0.05% | -1.65% / -1.55% | -1.35% / -1.10% |
| Long single | +0.47% / +0.64% | -1.29% / -1.41% | -1.11% / -1.34% |

The full literal panel saved 6.21% / 6.34% for is_match and
7.38% / 7.49% for find_any against 33508f17. The broader panels
also include ordered and exhaustive results. No production traffic
mix is implied. Against 8de07153 the synthetic batch witness checks
at 7 ms changed -50.52% / -50.58% on first-word hits, +0.09% /
+0.11% on all ASCII misses, -31.07% / -31.14% on mixed prefixes,
-4.42% / -4.38% on fullwidth edits and -0.63% / -0.50% on late hits.

Check the largest regressions against 33508f17 with both partitions,
both orders and three pairs of four 10 ms blocks at four matched
placements. Add the same 0, 16, 32 or 48 bytes to both workers.
Verify identical inner loop bytes at the three monitored sites.
Keep production code unpadded.

| Control | Initial CPU | Four-layout geometric mean CPU / wall |
| --- | ---: | ---: |
| English medium direct-16 is_match | +15.86% | +0.18% / +0.21% |
| English medium direct-16 batch_is_match | +20.78% | +0.59% / +0.70% |
| English medium direct find_all_into | +11.19% | -0.02% / +0.03% |
| Chinese medium shared OR 256 batch_match_ids | +11.52% | +0.08% / +0.11% |
| Chinese medium disjoint OR 1024 find_any | +7.80% | +0.56% / +0.62% |

The direct-16 Boolean batch penalty reproduced at +20.14% CPU /
+20.46% wall in an independent unpadded repeat. Across the four
placements its CPU change ranged from -9.72% to +21.44%. Treat this
as a real risk for that binary. The sign change and small geometric
mean support placement sensitivity. Neither a dictionary-size
special case nor a fixed alignment offset is justified. The smaller
Chinese dispatch costs in the instruction panel remain.
