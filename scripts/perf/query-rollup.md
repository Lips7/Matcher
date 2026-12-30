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
