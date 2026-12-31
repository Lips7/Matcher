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
