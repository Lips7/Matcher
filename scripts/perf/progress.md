# Reusing the result of a count update

Baseline 78bfac84. The first prototype makes the position collector
distinguish an incomplete count, a new threshold crossing and a count
already complete before this occurrence. Only the middle case can
advance a proof frontier. Both complete states allow a spelling to
retire if all of its other subscribers accept the occurrence.
Continue updating the earliest start even after completion. A longer
alternative may start earlier than an already accepted suffix.

This replaces a second lookup in the position table for counts that
did not just cross. Store the completion end only on the crossing.
The aligned collector previously required different thresholds to be
reached on the same hit. The new result lets counts of two and five
retire the spelling on hit five. Separate raw and normalized results
to distinguish these effects. The new test uses a|b{2,}&z on aab,
a gap and z. The b is a fresh spelling of an already completed fact.
Decrementing the number of pending facts for b can miss z entirely.

Use the [retirement panel](retirement.md) with both orders, three
process pairs, four blocks, 5 ms and identical locked profile workers.
Report CPU / elapsed cost per document at equal frequency per cell.
Negative means lower cost. The 72 cells cover six held-out sources,
two scopes and three counted shapes with find and find_all_into.

On the position-only prototype all-range paragraph CPU and elapsed
fell 2.4/2.4% for find and 3.6/3.7% for find_all_into. For all three
shapes together zh-medium normalized find_all_into rose 9.3/9.5%.
The raw-only all-range instructions per paragraph fell from 5595
to 5421 in Chinese and 22603 to 21154 in English. Normalized all-range
changed 5112 to 5105 and 22002 to 21035. The timing and work numbers
describe different effects and are not interchangeable.

The shared version uses the same saturating transition for epochs,
route limits and both ID scopes. A route skips delivery only if the
counter was already settled. A new crossing must still reach every
subscriber. Combining the return values must visit both scopes even
when the first one still has pending subscribers.

## Guarded masks on normalized labels

A single normalized rule mask used to prepare a complete view for
any boundary guard. Instead, compute the edge class at the hit using
the last normalized character of the left neighbor and the first of
the right. This matters even for a neighbor outside the dictionary.
Only a definitive witness or a complete veto can stop the scan early.
Discard an unfinished proof at a relevant projection and retry on the
prepared view. The normal scalar preference and fallback still apply.

Use the same six sources, API names and timing procedure as above,
with the following selections for the isolated mask change, combined
change and batch controls.

```bash
docs=(zh-short bank-short zh-medium en-medium zh-long en-long)
for doc in "${docs[@]}"; do
    p=evidence-holdout/$doc
    guards+=("$p"-normalized-{one-guard,boundary,mixed-boundary}/{is_match,match_ids_into,find,find_all_into})
    singles+=("$p"-{raw-only-all-range,normalized-all-range,normalized-one-guard,normalized-boundary,normalized-mixed-boundary,mixed,wide-129}/{find,find_all_into,is_match,match_ids_into})
    batches+=("$p"-{normalized-boundary,normalized-all-range,raw-only-all-range,mixed}/{batch_match_ids,batch_find_all})
done
```

Isolated mask change, 72 cells, CPU / elapsed change in percent.

| Source | is_match | match_ids_into | find | find_all_into |
| --- | --- | --- | --- | --- |
| zh-short | -61.7/-61.7 | -64.1/-67.9 | -62.0/-64.4 | -69.9/-71.7 |
| bank-short | +0.4/+5.6 | +1.6/+3.2 | -1.3/-5.9 | -1.2/-3.1 |
| zh-medium | -34.1/-34.7 | -34.4/-33.7 | -32.4/-35.8 | -38.4/-40.7 |
| en-medium | +2.7/+6.7 | +2.4/+2.6 | -1.5/-1.7 | +0.8/+0.8 |
| zh-long | +3.5/-0.1 | +1.7/-3.3 | +5.6/+3.1 | +1.6/+9.8 |
| en-long | +1.2/+1.4 | +0.3/+1.1 | -0.4/-0.9 | +1.0/+2.2 |

Five passes minus one in Callgrind for match_ids_into agreed on
all 18 signatures between baseline, isolated and combined builds.
For normalized-boundary the combined instructions per document
changed from 1292 to 597 on zh-short and 5227 to 3956 on zh-medium.
Bank-short rose from 1225 to 1245 and en-medium from 10847 to 10861.
Both long sources stayed within 20 instructions of baseline for this
shape. They retain the block route.

## Combined comparison

All 168 single and 48 batch cases agreed in both orders. The table
includes the wide and mixed controls. The short and medium rows
combine both languages. Long inputs dominate the pooled cost.

| API | Short | Medium | Long | Pooled |
| --- | --- | --- | --- | --- |
| is_match | -14.8/-14.6 | -2.5/-2.4 | -2.2/-1.4 | -2.3/-1.6 |
| match_ids_into | -12.9/-13.8 | -1.2/-1.1 | -0.4/-0.7 | -0.6/-0.8 |
| find | -18.6/-18.9 | -2.3/-2.4 | +0.2/-0.1 | -0.1/-0.4 |
| find_all_into | -22.5/-23.1 | -2.0/-2.1 | +0.0/+0.4 | -0.3/+0.1 |
| batch_match_ids | -8.2/-9.4 | +1.1/+0.5 | -0.2/-0.4 | -0.2/-0.4 |
| batch_find_all | -15.2/-15.2 | +1.5/+1.2 | -0.7/-0.8 | -0.6/-0.8 |

For mixed paragraphs batch_match_ids rose 6.7/2.2% and batch_find_all
5.0/4.8%. Simulated instructions per paragraph changed from 3772 to
3771 and 4852 to 4825 in Chinese, 9624 to 9624 and 13083 to 13083 in
English. Timing remains a concern without a corresponding increase in
logical work. Builds and other tests overlapped these measurements.
