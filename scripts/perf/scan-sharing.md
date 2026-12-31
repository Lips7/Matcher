# Sharing the scan across query contracts

Use adef1fc2 as baseline for the following candidates. Use the
[paired procedure](shared-alternatives.md) with three pairs of four
6 ms blocks per order and both partitions. Keep the three panels
on separate vCPUs. Compute pooled changes per contract using
native_report.cost_mix with replay disabled. The linked symbol sizes
come from nm -CS on the same profile workers. They measure compiled
code, not execution frequency or instruction cache misses.

## Retiring a batch lane

```bash
ascii=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{direct,direct-64,direct-256,shared-or-256,disjoint-or-1024,or-25}/{batch_is_match,batch_find_any})
other=(evidence{,-holdout}/{zh-short,zh-medium}-{normalized-direct,normalized-shared-or-256,raw-only-or-25}/{batch_is_match,batch_find_any} evidence{,-holdout}/bank-short-{woven,expanded,alternating,mostly-ascii}/{batch_is_match,batch_find_any})
ctrl=(evidence{,-holdout}/{bank-short,en-medium,zh-medium}-normalized-{direct,shared-or-256}/{is_match,find_any,batch_find,batch_match_ids})
```

The two aligned witness APIs run similar loops. Try one non-inlined
BatchDfa method with a dynamic callback taking the row and the longest
pattern ID. Invoke it once on retirement of each matching row. The
scanner keeps static dispatch for every ordinary DFA transition.

The scan symbol count fell from 36 to 35 and summed bytes fell from
88,577 to 82,619. However, this exposes the longest pattern on every
hit even to Boolean callers. All 24 ASCII-panel Boolean selectors cost
more CPU in both orders. Pooled CPU / wall rose 15.1% / 14.9% for
batch_is_match and 1.6% / 1.1% for batch_find_any. English medium
direct batch_find_any improved 7.2% CPU while banking short direct
rose 8.8%. On the other panel CPU rose 3.9% and 2.6% respectively.
Holdout English medium direct and shared-256 simulated instructions
rose 7.3–9.3% across the two APIs. Retain static result delivery.

## Resuming the scalar DFA

A dense scalar transition consumes one normalized label and produces
either no report, an accepting state or a projection barrier. The
transition does not depend on the caller's return type. Run one
non-generic inner loop for each label mode. Keep the character iterator
and resume row in the caller. At acceptance, the consumer visits all
required outputs before resuming. A projection returns the width of
the scalar just consumed, so the caller can recover its starting byte.
There is no per-scalar indirect callback and no array of saved hits.

```bash
expr=(evidence{,-holdout}/{zh-medium,zh-short}-normalized-{links,links-128,boundary,mixed-edges}/{find,find_any,is_match,find_all_into,match_ids_into})
lit=(evidence{,-holdout}/{zh-medium,zh-short}-normalized-{direct,shared-or-256,disjoint-or-1024}/{find,find_any,is_match,find_all_into,match_ids_into})
docs=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-{direct,shared-or-256,links}/{find,find_any,is_match,find_all_into,match_ids_into})
eng=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{direct,links}/{find,find_any,is_match,batch_find_any,batch_is_match})
slices=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-{direct,links,shared-or-256}/{is_match,find,match_ids_into,find_all_into})
busy=(evidence{,-holdout}/{zh-medium,zh-short}-normalized-{direct,shared-or-256,links,boundary}/{find,find_any,is_match,match_ids_into,find_all_into})
```

The first four panels use 6 ms blocks. For slices use 5 ms and the
[article splitting procedure](expression-labels.md) at 128, 512 and
2048 bytes. For busy use 7 ms and filter the pinned zh-short.txt to
messages containing any of the 26 original COMMANDS substrings before
grouping. Preserve order, duplicates and the dictionary files. This
keeps 91 development and 78 holdout messages. The filter puts more
pressure on the extra call per accepting state.

The profile worker has 128 Rows::walk copies before this change and
two Rows::next_report bodies after. The size -A .text section goes
from 3,395,430 to 3,360,230 bytes. This is a code size measurement
on the profile executable. The Rust library can have different callers.

| Panel | CPU | Wall | Lower CPU both orders | Higher both | Split or tied |
| --- | ---: | ---: | ---: | ---: | ---: |
| Expressions | -5.1% | -5.2% | 59 | 5 | 16 |
| Literals | +0.3% | 0.0% | 30 | 21 | 9 |
| Documents | -0.4% | -0.4% | 29 | 14 | 17 |
| English controls | -0.6% | -0.3% | 17 | 15 | 8 |
| Busy | -0.7% | -0.7% | 40 | 24 | 16 |
| 128 bytes | -6.0% | -5.9% | 34 | 6 | 8 |
| 512 bytes | -6.6% | -6.6% | 24 | 12 | 12 |
| 2048 bytes | -8.3% | -8.3% | 28 | 3 | 17 |

On expressions all five contracts improved in the pooled sample.
The largest effect is in find and find_all_into, down 7.4% and
6.5% CPU. Chinese medium links find fell 16.6% and its IDs fell 5.3%.
On the busy panel all five Chinese medium boundary queries rose
0.8–3.6%. Holdout Callgrind instructions for Chinese short and medium,
links and direct, changed between -0.9% and +1.8% on find, is_match
and match_ids_into. A smaller executable does not by itself show
a reduction in executed instructions.

Chinese medium shared-256 all positions rose 8.4% CPU and sparse
shared-256 find rose 7.7%. English medium direct is_match rose
5.8% despite bypassing the scalar scanner. Repeat at 12 ms with
both orders and the same process counts.

```bash
repeat=(evidence{,-holdout}/{zh-short,zh-medium,zh-sparse,en-medium}-normalized-{direct,shared-or-256}/{is_match,find,match_ids_into,find_all_into})
```

The 12 ms rerun reduced the shared-256 Chinese medium all-position
increase to 1.8% CPU. Sparse shared-256 find was still up 4.6%.
English medium direct is_match remained 5.8% higher. Chinese short
direct improved 8.6% on is_match and 9.3% on IDs, but find cost
2.9% more. Wall times varied more under concurrent jobs. Keep
these controls in future comparisons.

## Caching one public answer per spelling

In a separate trial, copy the first subscriber ID into a flat array
at construction and use it for aligned find and find_any, including
their batch versions. The array costs four bytes per distinct literal
per literal dictionary, plus its slice descriptor. Run the three batch
panels above and this 5 ms single-query panel.

```bash
single=(evidence{,-holdout}/{zh-short,zh-medium,bank-short,en-medium}-normalized-{direct,shared-or-256,disjoint-or-1024}/{find,find_any,is_match})
```

ASCII batch_find_any fell 7.3% CPU and 6.7% wall, with improvements in
both orders on all 24 selectors. But batch_is_match increased 9.1%
CPU and 9.0% wall, with 23 selectors slower in both orders. The other
batch panel rose 2.2% CPU. Single CPU rose 0.9% overall and 2.8% on
find_any. In isolation, the extra answer array does not justify
the change. Separate the Boolean contract from subscriber delivery
before trying a different layout.

Holdout instructions on banking short and English medium for direct
and shared-256 fell 1.5–4.2% on batch_find_any, find and find_any.
The reduction did not consistently translate into lower CPU costs.

## Reusing the Boolean batch loop

Compare against 96eb9ea7. Retain the common row classification, tile
selection and fallback code. Supply a statically dispatched tile
consumer for each witness API. BatchDfa::exists can retire a lane on
an accepting state without looking up a pattern or a public rule ID.
The ID consumer still uses BatchDfa::first. Run the ascii, other and
ctrl panels at the top of this file.

The ASCII Boolean CPU cost fell 4.3% and wall fell 3.6%, with all
24 selectors faster in both orders. ASCII batch_find_any moved
-0.6% CPU. Holdout instructions fell 1.6–4.1% on banking short and
English medium Boolean batches with normalized direct and shared-256.
Batch ID witness counts changed by less than 0.1%. The scan count
fell from 36 to 35 and size -A .text fell 5,360 bytes.

The other panel rose 10.2% CPU. Even Chinese medium normalized direct
single is_match rose 29.0% without entering batch code. Inspect the
scalar transition loop using the [layout procedure](../../DESIGN.md#checking-placement-sensitivity).
The loop in this particular build is between the RIP-relative address
load in the prologue and the out-of-line bounds checks. Check the
instruction boundaries again before applying these offsets elsewhere.

```bash
symbol='Rows>::next_report::<true>'
python3 scripts/perf/native_layout.py "$OUT" "$symbol" --code-range 0x27 0x195
same=(evidence{,-holdout}/zh-medium-normalized-direct/{is_match,find_any})
matched=(evidence{,-holdout}/{zh-medium,zh-short,bank-short,en-medium}-normalized-{direct,shared-or-256}/{is_match,find_any,batch_is_match,batch_find_any})
```

For same, compare the candidate's zero-pad worker to each of its
four layouts at 5 ms. In the self comparison the eight individual
CPU medians ranged from -3.03% to +3.45%. Keep these as individual
observations, since swapped_runs requires distinct binary hashes.
At pads of 16, 32 and 48 bytes respectively, is_match CPU fell
21.9%, 22.7% and 14.2% and find_any fell 22.6%, 23.4% and 14.8%.
The source and compiler output were unchanged. Relinking alone can
move enough time to explain much of the original difference.

For matched, compare both revisions at each common address modulo
64. Use 6 ms blocks with three process pairs in each order. In order
of residues 0, 16, 32, 48 the baseline pads are 48, 0, 16, 32 and
candidate pads are 0, 16, 32, 48. Check all eight loop bodies against
one another after generating the manifests.

```bash
PYTHONPATH=scripts/perf python3 - "$BASE_DIR" "$CANDIDATE_DIR" <<'PY'
import sys
from pathlib import Path
from native_layout import OFFSETS, symbol_info

loops = set()
for directory in sys.argv[1:]:
    for pad in OFFSETS:
        worker = Path(directory) / f"profile-{pad}"
        address, code, name = symbol_info(worker, "Rows>::next_report::<true>")
        assert len(code) == 440
        loops.add(code[39:405])
assert len(loops) == 1
PY
```

Whole-function verification failed because the first RIP-relative
displacement changed. Rechecking the existing candidate workers with
the explicit interval and linking the baseline with the same check
confirmed 366 identical bytes (99 instructions). Both zero-pad
workers matched the original unpadded executables byte for byte.
Only this loop is matched. Other code and data can still move.

| Contract | CPU at 0 | At 16 | At 32 | At 48 | Geometric mean CPU / wall |
| --- | ---: | ---: | ---: | ---: | ---: |
| is_match | +0.4% | -1.8% | +0.3% | +0.8% | -0.1% / -0.1% |
| find_any | -2.7% | +0.8% | -0.5% | +2.0% | -0.1% / -0.1% |
| batch_is_match | -2.7% | +3.0% | -1.2% | -3.1% | -1.0% / -1.0% |
| batch_find_any | +0.5% | +7.3% | -4.1% | -1.2% | +0.6% / +0.6% |

Each row gives the four equally weighted paired log ratios after
pooling baseline-cost-weighted selectors within each layout. Chinese
medium single is_match varied between -0.6% and +1.1%, averaging
+0.1%. Banking short batch_is_match improved at all four offsets
and averaged -1.5%. English medium batch_is_match averaged -3.4%
but varied from -10.4% to +11.8%. Retain the existing specialized
Boolean loop for its lower work and code size. Do not introduce
padding into the library or promise a particular wall-time change.

Residues in the matched panel used vCPUs 0 through 3 respectively.
The actual two Boolean batch entry points both cover four offsets,
but their addresses are not matched pair by pair. Repeat on vCPUs
2, 3, 0, 1 respectively, adding raw and mixed controls.

```bash
extra=(evidence{,-holdout}/{bank-short,en-medium,zh-medium}-normalized-{direct,shared-or-256}/{batch_find,batch_match_ids,batch_is_match} evidence{,-holdout}/{zh-short,zh-medium}-raw-only-or-25/{batch_is_match,batch_find_any} evidence{,-holdout}/bank-short-{woven,expanded,alternating,mostly-ascii}/{batch_is_match,batch_find_any})
```

| Contract | CPU at 0 | At 16 | At 32 | At 48 | Geometric mean CPU / wall |
| --- | ---: | ---: | ---: | ---: | ---: |
| batch_find | +5.3% | -1.3% | -4.8% | -0.5% | -0.4% / -0.4% |
| batch_match_ids | +0.5% | -0.3% | -0.7% | +0.4% | 0.0% / +0.1% |
| batch_is_match | -0.8% | +0.5% | -0.8% | -1.9% | -0.7% / -0.7% |
| batch_find_any | +1.2% | +1.7% | -2.7% | -0.3% | 0.0% / -0.1% |

The original unpadded batch_find control was 9.9% slower. These
results describe sensitivity to different builds. They do not undo
the regression observed at that particular placement.

## Resolve public IDs at the result boundary

Against dead530b, return the internal rule ordinal from direct, mask,
counted, streamed and accumulated evidence. Boolean queries consume
presence in both single and batch calls. Only callers requesting an ID
read the public rule table. The general existence plan excludes literal
queries. The converse need not hold for an original literal witness.

Use the same paired protocol in both orders with 5 ms blocks, three
pairs and four blocks per pair. The first panel has 320 selectors.

```bash
panel=(evidence{,-holdout}/{zh-short,zh-medium,en-medium,bank-short}-normalized-{links,links-128,boundary,mixed-edges,counted-edges,mixed,mostly,direct}/{is_match,find_any,match_ids_into,batch_is_match,batch_find_any})
matched=(evidence{,-holdout}/{zh-short,zh-medium,en-medium,bank-short}-normalized-{links,links-128,mixed-edges}/{is_match,find_any,batch_is_match,batch_find_any})
```

Excluding direct controls, CPU fell 3.1% for is_match and 3.6% for
batch_is_match. Unchanged direct controls also fell 8.5% and 10.5%.
Repeat the smaller panel at matched residues as above, verifying the
same 366 loop bytes across all eight builds. The unpadded candidate
starts at residue 16. Take the geometric mean across the four
baseline-cost-weighted ratios.

| Input | is_match CPU / wall | find_any | batch_is_match | batch_find_any |
| --- | ---: | ---: | ---: | ---: |
| Chinese short | -2.2% / +0.1% | -1.1% / -0.2% | -2.3% / -1.8% | -2.2% / -1.2% |
| Chinese medium | -0.6% / -0.6% | -0.9% / -1.4% | -0.6% / -0.8% | +0.1% / -2.1% |
| Banking short | -0.8% / -0.8% | +0.1% / +0.9% | -1.2% / -1.4% | -1.2% / -0.5% |
| English medium | -0.4% / +2.0% | +0.1% / -0.3% | +0.2% / +0.7% | +0.4% / +0.4% |
| Combined | -0.6% / +0.9% | -0.2% / -0.4% | -0.3% / 0.0% | 0.0% / -0.3% |

On held-out Chinese medium and banking short links and links-128,
all 16 simulated signatures agree. Boolean instructions fell 0.26%
to 1.72% single and 0.24% to 1.62% batch. Single find_any ranged
from -0.15% to +0.37%. Keep the simpler result boundary and 1,184
fewer bytes of bench .text. Wall time remains mixed.

## Multi-view literal witnesses

Against e0695720, carry the dictionary reference and its local pattern
number out of each scan. For Boolean callers check for presence. For
find_any read postings(pattern)[0].id from the owner, avoiding the rule
table. This includes shared projections, the paired stream, single
spellings and the fallback after normalization. General expressions
still need an ordinal. A smaller prototype changed only Group's Boolean
fallback and left shared and paired witnesses resolving subscribers.

The full prototype passed both native configurations including a
cross-dictionary test with two different pattern zeros, the ignored
reference test and 118 focused tests per cross target. Bench .text
grew 1,360 bytes. Use both orders with three pairs of four blocks.

```bash
common=(evidence{,-holdout}/{bank-short,zh-short,en-medium,zh-medium}-{direct,compact-direct,normalized-direct}/{is_match,find_any,batch_is_match,batch_find_any})
plans=(decisions/{shared-views,stream-pair,shift-pair}/{is_match,find_any,batch_is_match,batch_find_any})
paired=(evidence{,-holdout}/{bank-short,zh-short,en-long,zh-long}-{paired-bank,paired-prose,direct}/{is_match,find_any,batch_is_match,batch_find_any})
```

In the common panel exclude normalized-direct as an aligned control.
After concurrent builds ended, repeat with 8 ms blocks. CPU / wall
changed -0.4% / -0.6% for is_match, +0.9% / 0.0% for find_any,
-0.2% / +0.4% for batch_is_match and +0.8% / +0.7% for batch_find_any.
Both ID calls used more CPU in both orders in 11 of 16 selectors.
The earlier 5 ms trial also had both ID calls slower. Simulated
instruction changes for 16 single-query holdouts ranged from -2.45%
to +1.16% with identical signatures.

At 6 ms the synthetic stream-pair CPU fell 21.6% to 24.4% across
the four calls. All reuse three documents with a common ASCII prefix.
They do not provide four independent confirmations. Repeat against
the same benchmark change on both builds with the paired panel at
6 ms. Alternate deletion and normalization by word in the banking
dictionary. Append ordinary prose words in the second dictionary.

Both dictionaries select StreamPair in a local plan check. Each long
partition contains eight articles per language, all over 4 KiB. The
English articles are ASCII throughout. Every Chinese article includes
non-ASCII text in its first 64 bytes. The short controls use the same
dictionaries below the streaming threshold. Exclude direct from these
cost-weighted CPU figures.

| Input | is_match | find_any | batch_is_match | batch_find_any |
| --- | ---: | ---: | ---: | ---: |
| Chinese articles | -24.9% | -25.0% | -24.8% | -25.0% |
| English articles | -1.9% | -2.4% | -2.1% | -2.0% |
| Chinese short | +3.6% | +3.7% | +3.8% | +4.4% |
| Banking short | +0.7% | +1.1% | +1.5% | +0.5% |

Pooled is_match CPU fell 19.2% even though eight of sixteen selectors
were slower in both orders. The long-document gain reproduces, but
returning a dictionary on all paths penalizes short calls. Drop the
broad prototype. Isolate the change inside the paired scan and preserve
the existing return value for the ordinary multi-view path.

## Where the paired scan spends work

Start at 8e9896de. In the witness callback, return the transform and
local pattern. After scan_pair breaks, choose the owner and read the
first subscriber. This leaves the ordinary multi-view path alone.
Repeat the paired panel with 8 ms blocks and rotate the four CPUs by
two relative to the first 6 ms trial.

| Input | is_match CPU | find_any | batch_is_match | batch_find_any |
| --- | ---: | ---: | ---: | ---: |
| Chinese articles | -22.6% | -24.6% | -25.5% | -25.0% |
| English articles | -1.1% | -2.5% | -1.8% | -1.7% |
| Chinese short | +3.7% | +5.7% | +4.9% | +5.6% |
| Banking short | +0.1% | +1.2% | 0.0% | +0.6% |

The synthetic gain came from the cost of **non-accepting** transitions.
In this x86-64 build the inner report closure had its own symbol.
The scanner wrote its captures on each character before testing
acceptance. Returning the transform and pattern allowed the compiler
to inline reporting. On an ordinary non-matching three-byte scalar
the loop went from 59 to 39 instructions and nine to zero stack
writes. The bench text section grew by 64 bytes. Both Chinese
article dictionaries used about 30% fewer simulated instructions.
The English prose dictionary usually retires within the initial ASCII
probe. The banking dictionary usually needs separate scans after it.

All 16 holdout signatures agreed. Short simulated counts changed by
at most 0.01%. The short rows cannot enter the paired scan. The outer
any_view_rule kept the same 923 instructions after removing address
differences, but moved from offset 16 to 32 modulo 64. The short
timing regression is real for these binaries. Its size cannot be
attributed to subscriber decoding from these measurements.

## Separating witness ownership from scalar cursor costs

Start each experiment independently from 33508f17. Use the
[paired procedure](shared-alternatives.md) with both orders, three
worker pairs per order and four blocks (6 ms for paired witnesses,
5 ms for scalar queries). Run four panels on separate vCPUs after
builds finish. Verify signatures, orient both
orders to the same baseline and pool CPU and wall costs with
`native_report.cost_mix` and replay disabled. Use both corpus
partitions. The percentages describe these panels, without assuming
production weights.

* For paired witnesses, return the transform and local pattern from
  a non-inlined function wrapping the existing scanner. Resolve the
  subscriber once in the caller. Keep the ASCII probe and retry rules.
  Use the `paired` panel above, plus the controls below.
* For scalar queries, pass a string slice to the shared dense loop
  and return the report and remaining byte count. On a projection
  barrier the count includes the triggering scalar. Check the cost
  of reslicing after each accepting state on inputs with many hits.

```bash
controls=(evidence{,-holdout}/{zh-medium,zh-short,bank-short,en-medium}-normalized-{direct,links,links-128}/{is_match,find_any,find,match_ids_into})
scalar=(evidence{,-holdout}/{zh-medium,zh-short,bank-short,en-medium}-normalized-{direct,links,links-128,shared-or-256,boundary,mixed-edges}/{is_match,find_any,find,match_ids_into,find_all_into})
```

The scalar change raised CPU / wall by 4.38% / 4.16% over 240
selectors. CPU rose in both orders for 163, fell for 27 and split or
tied for 50. Chinese short rose 8.14% / 8.13%, Chinese medium
17.71% / 17.66%. All ten Chinese medium links selectors cost more
CPU in both orders, with a pooled increase of 29.53%. English medium
rose 1.20% / 0.86% and banking short 0.46% / 0.64%. The bench text
section grew by 4,160 bytes. In the baseline x86-64 build both loops
already kept the cursor in a register between reports. The alias-aware
loop returned in two registers and the ordinary loop in one. Retain
the iterator and avoid rebuilding a checked suffix after each hit.
Holdout simulated instructions rose only 1.35–1.36% for Chinese
medium links is_match and find_any. The measurements do not isolate
the cost of the additional slice check.

For paired witnesses, all 192 selectors agreed on results. The
table pools paired-bank and paired-prose, excluding direct controls.
Each of the four paired rows contains 16
selectors, including the two batch APIs.

| Source | CPU | Wall | CPU lower / higher / split in both orders |
| --- | ---: | ---: | ---: |
| Chinese articles | -20.19% | -20.16% | 16 / 0 / 0 |
| English articles | -1.86% | -1.80% | 14 / 0 / 2 |
| Chinese short | +1.11% | +0.90% | 0 / 12 / 4 |
| Banking short | +0.92% | +0.79% | 0 / 11 / 5 |

Chinese article CPU fell 19.20% for is_match and 20.02% for
find_any. On holdout, subtract one pass from five under Callgrind
and divide by four times the row count. Both APIs executed 30.26%
fewer instructions on paired-bank and about 31% fewer on paired-prose.
English article reductions were 1.59% and 17.28–17.73% respectively.
The former separate report closure disappeared. The executable's
text section grew by 112 bytes.

The short samples cannot enter the paired scanner. Their simulated
instruction counts fell by 0.06–0.10% while elapsed costs rose.
The enclosing any_view_rule grew from 4,034 to 4,175 bytes and
moved from offset 0 to 16 modulo 64. This leaves layout as a
possible contributor. The 96 normalized controls rose 1.09% CPU
and 1.07% wall. Holdout instruction counts for the direct and links
controls changed by less than 0.04% for both single witness APIs.

Rotate the four vCPUs by two and repeat the paired panel and controls
with 10 ms blocks. Chinese articles changed -20.81% / -20.76% and
English articles -2.48% / -2.44%. All 32 paired article selectors
used less CPU in both orders. Chinese short rose 1.16% / 1.22%
and banking short 2.07% / 1.65%.

The aggregate controls conceal an important regression. English medium
normalized-direct is_match and find bypass the paired scanner. Both
were slower in both orders on both partitions in both runs. At 10 ms
is_match cost 16.4% more CPU on development and 14.9% more on holdout.
For find the increases were 14.3% and 16.6%. Keep this control for
placement experiments before accepting the paired change.

### Placement check for the paired witness

Use the [relink procedure](../../DESIGN.md#checking-placement-sensitivity)
on 33508f17 and the isolated paired witness. The zero-pad executables
matched the originals byte for byte. Rebuilding the baseline in a
different directory with a name of equal length also preserved the
text section. On this x86-64 build, the first 571 bytes of the hot
scan_contiguous and 683 bytes of the ordered scan_lanes were unchanged
across all eight workers. Both scan entries moved forward by 16 bytes
modulo 64 in the candidate.

For each baseline padding of 0, 16, 32 and 48 bytes, choose candidate
padding of 48, 0, 16 and 32 bytes respectively. This matches both
scan entries modulo 64. Recheck the actual offsets when changing
builds. Run both orders on one vCPU per layout with three worker
pairs of four 8 ms blocks.

```bash
english=(evidence{,-holdout}/en-medium-normalized-direct/{is_match,find_any,find})
paired=(evidence{,-holdout}/{zh-short,bank-short,zh-long}-{paired-bank,paired-prose}/{is_match,find_any})
direct=(evidence{,-holdout}/{zh-short,bank-short}-direct/{is_match,find_any,batch_find_any})
```

Pool each selector family within each layout, then take the geometric
mean of the four cost ratios. Include both partitions in each family.

| Family | CPU | Wall |
| --- | ---: | ---: |
| English medium direct is_match | -0.74% | -0.79% |
| English medium direct find | -0.49% | -0.71% |
| English medium direct find_any | +0.06% | -0.05% |
| Chinese articles paired | -24.61% | -24.54% |
| Chinese short paired | -0.60% | -0.58% |
| Banking short paired | -0.39% | -0.31% |
| Chinese short direct | -0.96% | -1.22% |
| Banking short direct | -1.17% | -1.18% |

The Chinese article CPU changes were -19.06%, -19.39%, -31.20% and
-28.05% in padding order. Keep the isolated witness. Both the English
medium regression and the roughly 17% gain in find_any disappeared
with placement controls. The three English holdout instruction counts
changed by at most 0.01%. Relinking also moves other code, so these
measurements establish sensitivity without isolating a specific
instruction. Retain the original binary results as a deployment risk.

The all-features suite and extended reference comparison passed.
QEMU AArch64 musl and Node WASI each passed 19 focused tests,
including the probe crossing and dictionary ownership check.

## Batch witnesses with vetoes on every rule

With a veto on every rule, a positive term alone cannot retire a row.
Use the same final proof as batch_match_ids. For batch_is_match take
presence of a proved rule and for batch_find_any return one proved
subscriber. Retain each row's proof across lane refills. Leave empty
placeholders alone after the scalar fallback. Test repeated exact
terms, count thresholds, later vetoes, overlapping suffixes, projected
and long rows and multiple tiles against full single-row results.

First apply this to both local and combined masks on 6e19f815.
On banking short the two witness APIs saved 35.65% CPU for links
and 34.00% for one-count. On English medium they saved 4.16% and
10.36%. But English medium normalized-links cost 6.83% more CPU
and 6.88% more wall. Its holdout instruction counts increased 2.37%
and 2.41% for batch_is_match and batch_find_any. Keep single-group
queries on their existing route.

Repeat with the shared mask path limited to multiple groups with
one combined index on 92236daa. Check routing on both partitions.
The two English vocabularies enter this path for links and one-count.
A table of remapped raw terms is optional and cannot identify all
eligible dictionaries. Use three worker pairs per order, four 6 ms
blocks and one vCPU per source. Check signatures in both orders.

```bash
rows=(evidence{,-holdout}/{bank-short,bank-medium,en-medium,zh-medium}-{links,one-count,normalized-links,normalized-links-64,normalized-links-128,normalized-boundary,normalized-mixed,mixed,mostly,normalized-direct,raw-only-mixed,raw-only-bounded,raw-only-one-triple}/{batch_is_match,batch_find_any,batch_match_ids})
```

| links and one-count, both APIs | CPU / wall vs 92236daa | CPU / wall vs 33508f17 | Holdout CPU vs 92236daa |
| --- | ---: | ---: | ---: |
| Banking short | -34.71% / -34.68% | -35.68% / -35.76% | -35.72% |
| Banking medium | -18.88% / -19.07% | -18.33% / -18.29% | -17.25% |
| Prose medium | -8.10% / -8.07% | -8.64% / -8.44% | -4.03% |

Of 24 selectors, 23 improved CPU in both orders against the previous
kernel and one split. All 24 improved against the fixed baseline.
Holdout batch_is_match instructions per row fell 22.87% and 21.19%
on banking short, 14.57% and 14.47% on banking medium and 2.42%
and 7.69% on prose medium. The corresponding batch_find_any
reductions were 23.25% and 21.57%, 14.62% and 14.52%, 2.40% and
7.66%. On the same sources the other witness selectors changed
+0.06%, -0.04% and -0.47% CPU against the previous kernel. For all
ID selectors the changes were -0.39%, +0.14% and -0.02%.

Chinese medium ran the original row algorithm but took 6.94% more
CPU and 7.02% more wall on witness queries, 8.28% and 8.45% more
on IDs. Against 33508f17 the increases were 8.25% / 8.17% for
witnesses and 9.43% / 9.58% for IDs. Check this separately before
adopting the combined mask path.

Repeat against the fixed baseline with 32 bytes of diagnostic padding
to match the scalar loop offset. Run links, one-count, normalized-links
and normalized-direct on both partitions across the same three APIs
using 7 ms blocks. Chinese medium changed +0.27% CPU / +0.26% wall
over 24 selectors. Chinese short changed +0.92% / +0.91%. On Chinese
medium, links and one-count witness CPU changed +0.79% and +0.47%,
normalized-links -0.35%, and the four ID shapes together +0.09%.
The natural binary still has a substantial placement penalty.

On dense repeated words the eligible witnesses saved 19.03% CPU
and 18.88% wall on banking short and 58.31% / 58.43% on prose medium
against 92236daa. Fullwidth edits instead send the rows back through
the single query. Banking short then cost 2.89% / 2.95% more with
all eight selectors slower in both orders. Banking medium changed
-0.22% / -0.31%. Against 33508f17 the fullwidth changes were
+2.18% / +2.05% and -0.04% / -0.04% respectively.

On Chinese medium links, holdout instructions against 92236daa
changed +0.044%, +0.020% and -0.012% for batch_is_match,
batch_find_any and batch_match_ids. For one-count they changed
+0.048%, -0.010% and +0.004%. Fullwidth banking short links really
did more work, with the two witness APIs up 1.90% and 1.70%. The
first trial borrowed scratch separately for each projected row.

### Selecting the combined index directly

Repeat the previous witness comparison against 92236daa. Check
combined_index and early_witness before counting short rows, then
share the existing batch eligibility checks with ID and position
queries. This avoids scanning a batch to decide whether rules with
early answers can use the new path.

Banking short and medium saved 35.95% / 36.03% and 20.95% / 21.15%
CPU / wall on links and one-count. Prose medium saved 7.80% / 8.24%.
Of the 24 selectors, 23 used less CPU in both orders and one split.
The remaining witness shapes changed -0.26%, -1.18% and -0.53% CPU
on the same three sources. The Chinese medium control still showed
a 6.47% / 6.47% increase for witnesses and 7.44% / 7.49% for IDs
with the same offset 48 as the first trial. Fullwidth banking short
and medium cost 1.34% / 1.28% and 0.05% / 0.12% more. The combined
trial should also share one scratch borrow for fallback rows.

### Using column zero to reset the scalar row

Start independently from 92236daa. Column zero remains zero in
every dense row since real labels and fallback completion start
at one. Remove the label-zero branch in Rows::next_report and
let the transition load reset the row. Keep the projection barrier
before that load. Repeat both orders with three pairs of four 8 ms
blocks. Each row in the table covers both partitions and 18 selectors.

```bash
scalar=(evidence{,-holdout}/{zh-short,zh-medium,zh-long,zh-sparse}-normalized-{direct,links,links-64}/{is_match,find_any,match_ids_into})
```

| Input | CPU | Wall |
| --- | ---: | ---: |
| Short | +23.71% | +23.84% |
| Medium | +28.73% | +29.06% |
| Long | -2.10% | -2.26% |
| Sparse | -1.09% | -1.00% |
| Repeated short | +10.62% | +10.59% |
| Repeated medium | +9.28% | +9.41% |
| Misses short | +27.29% | +27.64% |
| Misses medium | +39.08% | +39.13% |

All 36 ordinary short and medium selectors regressed in both orders.
Holdout medium is_match instructions rose 26.31% on direct, 27.38%
on links and 25.12% on links-64. With only misses they rose 35–36%.
Keep the explicit reset. It breaks the dependency on the previous
row and avoids a checked load for a nonparticipating scalar.
