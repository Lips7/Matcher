# Compiling literal subscribers into rule sets

A common alternative costs two membership checks on a first occurrence.
The first check tracks spellings and the second tracks rules. Where the
selected group fits in one machine-independent 64-bit word, store the
set of local subscribers per spelling. Union is idempotent. This removes
both membership structures from short ID queries even if the vocabulary
is large. A retry can reuse the same word. Expand once through the
selected group's rule map. The public IDs and even the global rule
indices can exceed 63.

For positions, consume only new bits and map their interval once.
This needs the [first-interval proof](settled-alternatives.md).
Otherwise keep comparing intervals. Dense batch scans keep the word
on the row across refills. A zero delta cannot skip suffixes. For
example after `card` proves `card|bank`, a later `bank` still needs to
report `ank` for `ank|coin`. Deep nested suffixes can therefore cause
more callbacks than the spelling bitmap on repetitive input. No text
heuristic selects the plan.

The normal literal posting list now stores one global rule index per
subscription. Guard and count information needed by other plans remains
separate. On 64-bit targets reducing a literal subscription from two
words to one pays for the optional eight bytes per spelling in payload
space. There is also one boxed slice header per dictionary. The existing
table budget bounds the extra array. A group in a multi-view query may
build masks even when the final query uses ordinary postings.

## Reproduction

Compare the kernel at d9f498c4 with the new kernel using the
[paired procedure](shared-alternatives.md). The base profile binary
includes the 7e720729 harness. The final harness uses as_chunks for
the same fixed 64-word blocks. Use both orders, three pairs, four
blocks and 4 ms per block unless stated otherwise.

```bash
single=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,bank-medium,en-medium}-{normalized-direct,normalized-or-2,normalized-or-4,normalized-or-25,normalized-shared-or-64,normalized-shared-or-65,normalized-shared-or-256,raw-only-or-4,raw-only-or-25}/{match_ids_into,find_all_into})
ring=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,bank-medium,en-medium}-normalized-{shared-or-64,ring64-256,ring64-1024}/{match_ids_into,find_all_into,batch_match_ids,batch_find_all})
wide=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{shared-or-65,shared-or-256,reversed-or-256,shared-or-1024,reversed-or-1024}/{match_ids_into,find_all_into})
long=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-normalized-{direct,or-2,shared-or-64}/{find,find_all_into,match_ids_into})
```

Ring fixes the number of rules while growing the vocabulary. Each
spelling has two subscribers. Wide grows the number of rules and
spellings together. Both use constructed dictionaries on corpus rows.
No production traffic weights are implied.

## Measurements at 78180299

Paired percentage changes in CPU / elapsed cost per row. The first
two columns combine normalized or-2, or-4 and or-25 using baseline costs.
The final columns use the two-subscriber 64-word ring in the ring panel.
Each panel includes both corpus partitions.

| Input | Single IDs | Single positions | Shared IDs | Shared batch IDs | Shared batch positions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Chinese short | -7.3/-6.9 | -6.5/-6.2 | -8.6/-13.4 | -6.2/-10.1 | -6.9/-5.7 |
| Banking short | -8.5/-9.6 | -8.4/-9.3 | -11.0/-11.0 | -8.4/-9.8 | -18.7/-18.3 |
| Chinese medium | -13.9/-11.9 | -8.0/-8.3 | -17.5/-17.5 | -14.7/-14.7 | -7.7/-7.5 |
| Banking medium | -10.3/-10.0 | -4.9/-5.1 | -12.0/-12.4 | -12.1/-11.9 | -23.3/-25.2 |
| English prose medium | -20.1/-20.1 | -8.6/-8.4 | -25.0/-24.9 | -30.7/-32.6 | -29.9/-27.4 |

For English prose with 256 and 1024 spellings the ring saved 43.0%
and 41.4% single ID CPU, 37.0% and 41.6% batch ID CPU. First positions
are unproven in those two dictionaries. Single position CPU changed
-4.3% and +1.9%. On held-out English prose the simulated instruction
count for 1024 spelling IDs fell from 11,371 to 8,071 per row. At
64 spellings it fell from 10,771 to 8,528. Chinese short at 64 fell
from 594 to 525. Profile executable text grew by 105,056 bytes (3.3%).

### Controls and unresolved costs

* Chinese short shared-256 is outside the mask plan. Single IDs cost
  5.8% more CPU in the wide panel, 7.8% in single. Held-out simulated
  instructions rose from 628 to 644. English medium shared-256 went
  from 11,870 to 11,707. Test dispersed IDs and disjoint pairs before
  choosing any wider representation.
* Long controls used 7 ms blocks. Chinese sparse direct find cost
  17.7% more CPU with 12,394 to 12,387 simulated instructions.
  Rebuilding the same candidate kernel with extra benchmark selectors
  moved that difference to +35.7%. This query bypasses the new
  collectors. See also [previous build sensitivity](short-views.md).
  The timing regression remains unresolved.
* For a low-overlap control replace each bank.txt by English prose
  split into ten-word lines from its own partition. Use bank-medium,
  normalized-direct, normalized-or-2, normalized-or-25,
  normalized-shared-or-64 and raw-only-or-4, all four ring APIs.
  Alternative single IDs changed within 2.2% CPU. Batch positions
  saved 20–23% but batch IDs cost 19–28% more. Check whether publishing
  immediately can avoid the final pass over largely empty output slots.

## Counterchecks on the wider harness

Use eabd2ed4 for baseline and candidate with the selectors below.
The scattered ring multiplies IDs by an odd integer modulo 2³².
For these widths no adjacent pair shares a 32-bit membership word.
Disjoint pairs give each spelling exactly one subscriber.

```bash
spread=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{shared-or-65,shared-or-256,reversed-or-256,scattered-or-256,disjoint-or-256,shared-or-1024,scattered-or-1024,disjoint-or-1024}/{match_ids_into,find_all_into})
batch=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,bank-medium,en-medium}-normalized-{direct,or-2,or-25,shared-or-64,ring64-1024}/{batch_match_ids,batch_find_all})
```

1. For unmasked positions covered by the first-interval proof, replace
   the offset array by the same sparse membership used for IDs. This
   saved 5.0% CPU on English shared-256 positions but cost 7.9% on
   scattered-256, and 8.1% on Chinese medium scattered-256. English
   simulated instructions rose from 12,790 to 13,102 on the latter
   distribution of public IDs.
2. Extend that prototype by compiling one (word, bits) per spelling.
   If all subscribers share a 32-bit word, merge them directly into
   the generation bitmap. Otherwise use a bit after the rule words
   for the spelling and visit the original postings only once.
   English medium disjoint-1024 ID and position CPU fell 13.4% and
   24.3%. Shared-256 positions saved 16.8%, scattered-256 saved
   6.4%. But Chinese short scattered-256 positions cost 13.0% more,
   and banking short cost 6.9% more. Simulated Chinese short disjoint
   IDs rose from 803 to 848 at 1024 spellings. The bitmap introduces
   work before the first hit. Keep the sparse path for now.
3. Separately, publish new batch IDs immediately like positions.
   With 6 ms blocks on the low-overlap panel this saved 15–21% CPU
   on alternative IDs against the wider harness. In the batch panel
   above it raised English medium or-25 and shared-64 ID CPU by
   23.7% and 20.5%. Chinese medium ring64-1024 rose 26.8%. Retain
   deferred ID delivery. Reconsider how to avoid touching empty
   slots without moving vector writes into the scan loop.
