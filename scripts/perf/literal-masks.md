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

## Where does an empty batch row spend its time?

Start from e6743db1. See the batch selector and low-overlap case
above. Use both partitions, both worker orders, three process pairs
of four blocks at 4 ms on the ordinary and expression panels and
6 ms for low overlap. Separate normalized-direct in the ordinary
and low-overlap panels. Pool the other shapes by baseline CPU per
row using native_report.cost_mix with replay disabled. Check the
other users of the ordered visitor on this separate panel.

```bash
expr=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{links,counted-edges,mixed-boundary,shared-or-256}/{batch_match_ids,batch_find_all})
```

A prototype tracked the rows with any hit in a second u64, setting
one bit per hit during the scan and draining just the set bits at
the end. Low-overlap ID CPU rose 1.7% and ordinary alternative IDs
rose 1.6%. This contradicts the initial suspicion about the final
iteration over empty slots.

Inspect the code produced for BatchDfa::scan on the profile binary
with nm -SC and objdump -d. Follow the ordered visitor called by
batch_match_ids_into on the local mask plan. In the four-input
loop, look for loads from the byte class table followed by dependent
transition lookups. Only count cursor stores and reloads on the edge
that loops without a hit. The x86-64 baseline stored two states on
the stack each iteration. Tracking touched rows increased this to
three. Stack access elsewhere, such as when refilling a lane, has
a different frequency.

As a countercheck extract the accepting state's output walk into
a non-inlined generic function with the state, lane, row, end and
visitor. Keep all output slots and deferred ID expansion unchanged.
The four cursors stayed in registers. Low-overlap alternative IDs
saved 17.0% CPU, ordinary alternative IDs 1.6%. Positions rose
3.5% and 1.2%. The expression and wide controls changed -0.1%
for IDs and -0.3% for positions. This is a code generation effect
on this build. Different compilers and targets may allocate registers
differently.

A separate experiment passed the accepting-state callback as a
mutable trait object. This shared the transition loop across output
contracts and reduced the profile executable's text by 40,032 bytes.
Two cursor spills remained. Alternative ID CPU rose 6.1%, direct ID
CPU rose 12.8% and the expression and wide ID control rose 4.9%.
Low-overlap alternative position CPU rose 21.3%. Retain static
dispatch.

To isolate traversal from finalization, use bank-short with 256
identical lowercase ASCII rows, cycling through the alphabet from
a and truncating at 16, 64, 256 or 352 bytes. Make a separate input
directory for each length and verify that no bank word occurs.
Run both partitions using normalized-direct, normalized-or-2 and
normalized-shared-or-64 batch_match_ids at 5 ms. Count a single
row as the unit regardless of its length. Compare cost growth over
the four lengths. A per-row finalization cost is independent of
length. The scan work grows with the byte count.

The final version marks just the existing closure in BatchDfa::visit
as non-inlined. The transition loop still calls it only on an accepting
state, once for the whole suffix chain. No changes to the bitmap,
temporary storage, lane refills or result semantics are needed. In this
build no cursor spills remained in the four-way no-hit loop.

| Panel | Batch ID CPU / elapsed | Batch position CPU / elapsed |
| --- | ---: | ---: |
| Ordinary alternatives | -4.7% / -4.7% | +0.1% / -0.2% |
| Ordinary direct | +1.4% / +1.2% | +0.2% / +0.3% |
| Low-overlap alternatives | -19.4% / -19.7% | +2.3% / +2.2% |
| Low-overlap direct | +1.7% / +1.2% | +3.6% / +3.5% |
| Expressions and wide controls | +0.1% / +0.1% | 0.0% / +0.1% |

For comparison, rerun the English boolean controls from
[normalized starts](normalized-starts.md) at 7 ms with direct, or-2
and shared-or-64. The long-probe build cost 9.5–10.3% more CPU
on medium English and 0.4–1.9% more on short banking than its
parent kernel. Simulated instructions on medium English stayed
within 0.02% across the three shapes. These ASCII rows are under
4096 bytes. None calls the new long filter. Treat the native change
as a separate observation.

With the final closure the CPU changes for 16, 64, 256 and 352 bytes
were +3.9%, -14.0%, -23.2% and -20.3% on or-2. Shared-64 changed
-0.2%, -14.7%, -21.6% and -21.2%. Direct remained within 1%. A fixed
row cost alone cannot explain the improvement. Against the earlier
d9f498c4 kernel on the low-overlap control with 6 ms blocks, batch
alternative ID CPU was within -2.2% to +0.5% of that baseline.
Position CPU remained 19–25% lower.

### Native counterexamples

On Chinese short shared-256 batch positions the first run cost 10.4%
more. Recheck with four pairs and 9 ms blocks on shared, reversed
and scattered 256, both partitions. CPU rose 14.2%, 13.8% and 13.4%.
Held-out simulated instructions changed by under 0.02% in all three.
Only the masked ID scan of the eleven ordered visitor instances had
a changed instruction sequence in the disassembly after accounting
for relocation. An explicit non-inlined function instead of the
closure measured within 0.6% on this panel with three pairs at 7 ms.
The difference is unresolved.

Compared with the pre-filter kernel at bd096633, 5 ms blocks on
the single-answer subset (direct, or-2 and shared-or-64) show
English medium is_match within 1.1% but find 7.7–8.6% slower.
Held-out find instructions changed by less than 0.03 per row.
Chinese short and medium find remained within 1.6% of that older
baseline. The intervening long-filter binary was faster on these
Chinese controls. Do not attribute single-answer timing shifts to
a change in the work of the batch visitor.

The explicit function also showed +5.8–6.7% English medium find CPU.
Keep the closure for the broader alternative panels and its smaller
source change. The next step is to inspect register lifetimes across
the remaining batch scanners, including complete expression evidence,
and to compare logical work on wide single-row queries independently.

## Resolving batch ID suffixes at build time

A dense batch DFA stores the same suffix link for a given spelling
regardless of which state emitted it. When local masks fit, the
longest output and all its suffixes can contribute one union per
accepting state. This includes inherited heads, such as "bank" at
the nonterminal prefix "xbank" of "xbankz". The same input may need
three distinct start offsets for bank, ank and nk. Preserve the
existing per-spelling masks and walk for positions.

Only raw and ASCII-folded batch groups are eligible. If the mask at
each direct suffix is a subset of its parent, transitivity guarantees
that the original table already contains each union. Otherwise append
one u64 per spelling in the same allocation. Distinct literal suffixes
strictly decrease in length, bounding total compilation work by the
sum of spelling lengths. No rule ID or input language influences the
decision.

```bash
heads=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,or-2,or-25,shared-or-64,ring64-256,ring64-1024}/{batch_match_ids,batch_find_all})
controls=(evidence{,-holdout}/{zh-short,zh-medium,bank-short,en-medium}-normalized-{disjoint-or-1024,shared-or-64,or-25}/{match_ids_into,find_all_into})
```

Use both orders, three pairs and four blocks, 4 ms for heads and
5 ms for controls. Use [the single-row procedure](literal-subscribers.md)
for instruction estimates on banking short and English medium,
excluding direct and ring64-256. The first prototype compared to
7fecb302 returned SkipSuffixes after one visit. English medium ID
instructions fell 1.7–5.7% and banking short fell 0.8–1.1%.
The iterator retained a bounds check and a sentinel check even when
no second output could be visited.

### Counterchecks against e8eee648

A direct head scan read only the longest pattern index at each accepting
state. ID instructions on English medium fell 2.5–6.9% and banking
short fell 1.3–1.7%. Weighted ID CPU on heads fell 4.5%, with positions
within 0.1%. Chinese short single-row or-25 and shared-or-64 ID CPU
rose 9.9% and 11.5%. Moving table selection into the batch caller
restored the single-row instruction counts to within 0.03% of baseline.
CPU still rose 10.9% and 10.6% on those two cases. Chinese medium
disjoint-1024 single-row ID CPU also rose 20.0% in the second build.
Those rows do not use the batch collector. The tests establish a
sensitivity in these binaries and do not explain the mechanism.
Keep the original mask table and batch visitor. Revisit a precomputed
union if it also removes work on individual queries. Keep the inherited
multi-level suffix test independent of the implementation.
