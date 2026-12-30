# Delivering literal results

Baseline 7fecb302. Use the [paired procedure](shared-alternatives.md)
with both corpus partitions, both process orders, three pairs and four
blocks. Use 4 ms blocks except for the batch panel at 5 ms. Use
native_report.swapped_runs and cost_mix with replay disabled. Compare
each API separately. For instruction estimates subtract one pass from
five on the holdout partition and divide by four times the row count.

```bash
single=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,direct-256,disjoint-or-1024,shuffled-or-256,scattered-or-1024,shared-or-256,shared-or-64}/{match_ids_into,find_all_into})
batch=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{disjoint-or-1024,shuffled-or-1024,scattered-or-1024,shared-or-64,direct}/{batch_match_ids,batch_find_all})
first=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{direct-256,shared-or-256,disjoint-or-1024}/{batch_find_any,batch_find,batch_is_match})
long=(evidence{,-holdout}/{zh-long,en-long}-normalized-{direct-256,shared-or-256}/{match_ids_into,find_all_into})
```

## Passing suffix information through the visitor

An alternative iterator yielded the spelling, length and whether another
output followed. This avoided reading the same suffix link twice for
repeated rules in the [batch collector](short-membership.md#batch-suffix-delivery).
English medium disjoint and shuffled instruction counts fell 1.9–2.1%
on both APIs. Banking short changed less than 0.1%. English medium
direct ID instructions increased 1.07% and CPU increased 5.1%.
Keep the existing visitor contract while evaluating larger changes.

## Compiling public IDs into subscriptions

The public ID and global rule ordinal serve different purposes.
The former is the caller's result. The latter indexes dense proof
storage even when the selected view contains just a subset of rules.
A rule's public ID is unique and occupies 32 bits, so the ordinal
also fits in 32 bits. Reading both from the same subscription avoids
a dependent load from the full rule table. The payload remains eight
bytes per subscription on 64-bit targets and grows from four to eight
bytes on 32-bit targets. Expression targets and their guards are
unchanged.

The first prototype changed short queries, general direct ID delivery
and complete batch results. On the single panel weighted CPU and wall
fell 2.1% for IDs and 3.7% for positions. Direct-256 saved 5.0% and
7.0% CPU respectively. Chinese medium IDs rose 1.2%, while English
medium IDs and positions fell 3.1% and 4.9%. Check whether moving
the same lookup into compilation also helps batch witnesses and
position delivery on longer inputs.

The expanded version includes batch first results and long direct
positions. Single panel ID CPU and wall fell 1.2% and 1.1%, position
CPU and wall both fell 2.5%. Chinese short CPU fell 2.7% and 3.0%,
banking short 1.1% and 1.6%. Both APIs saved about 7.6% of instructions
on English medium direct-256 and 2.7% on Chinese short direct-256.
Batch find CPU fell 6.2–10.3% on all six first cases. English medium
shared-or-256 batch find wall rose 2.7%. Long CPU was within 1.4%
except for English shared-or-256 IDs at +4.6%. The latter still looks
up IDs in the general rule table after deduplication. Chinese medium
disjoint-or-1024 ID and position CPU rose 5.1% and 9.0% despite both
falling over the full Chinese medium panel. Keep that width as a
separate control for follow-up changes.

## Repeated spellings on longer inputs

Compare to e8eee648 with both partitions, three process pairs, four
5 ms blocks and both binary orders. For holdout instruction counts use
the first selector without the unsized direct case.

```bash
longids=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-normalized-{direct,direct-256,shared-or-256,scattered-or-1024,disjoint-or-1024}/match_ids_into)
controls=(evidence{,-holdout}/{bank-short,zh-short,en-medium,zh-medium}-normalized-{direct-256,shared-or-256,disjoint-or-1024}/match_ids_into)
```

Previously, a literal group built route slots only for spellings with
at least eight subscribers. A repeated spelling with two subscribers
still triggered both rule lookups on every occurrence. A literal
spelling is unconditional and its first hit delivers every subscriber.
Use its existing index as the proof key whenever it has more than one
subscriber. A single subscriber already has a rule membership check.
Use distinct key ranges for a paired scan and retain the proof across
a projected retry. Expression guards and counters keep their own routes.

| Input and selector | ID CPU | ID wall | Instructions |
| --- | ---: | ---: | ---: |
| Chinese long shared-256 | -11.6% | -13.3% | -5.2% |
| Chinese long scattered-1024 | -12.4% | -12.4% | -4.8% |
| Chinese sparse shared-256 | -1.9% | -1.7% | -0.4% |
| Chinese sparse scattered-1024 | -7.5% | -7.5% | -2.0% |
| English long shared-256 | -25.5% | -25.8% | -21.1% |
| English long scattered-1024 | -26.0% | -27.4% | -20.9% |

All 12 instruction checks agreed on output signatures. This removes
the literal route arrays and the intermediate hit record. After five
distinct shared spellings, the thread's generation bitmap can now
cover the entire selected spelling range. At 131,072 spellings the
retained payload is 32 KiB per worker for this set.

A separate 7 ms control rerun measured +12.4% and +16.3% CPU for
Chinese short and medium disjoint-1024 IDs. Those selectors take the
unchanged short path. Holdout instruction counts moved +0.03% and
-0.02% respectively with matching signatures. Keep these as timing
regressions in the controls. Instruction parity alone cannot establish
their cause or rule out slower execution.
