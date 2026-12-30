# Completing alternative rules at the last missing witness

Compare against 44e6606e with the same profile bench. Use the
[shared alternatives procedure](shared-alternatives.md) on both
partitions, both binary orders and both complete APIs. Include all
three shared widths for batch as well as single calls. For medium
English also run bank-medium (five banking messages per row) and the
direct widths 4, 8, 16, 64 and 256. Report changes in cost per row,
weighted by baseline cost within each source, API and rule family.
These rule shapes are probes of the engine, with no assumed traffic mix.

For a low-overlap control, create a separate data root with dev and
holdout directories. Within each partition split en-long.txt at
whitespace, write ten words per line to bank.txt including the final
partial line, then run bank-medium with the banking vocabulary. This
keeps the data partitions separate. Of 495 rows, 386 have no hits,
only seven finish both OR rules and none finish all four.

## Alternatives considered

* Tracking only rule IDs in each lane repeatedly expands subscriber
  lists. In English prose with 64 shared rules it also took 15,898
  simulated instructions per row for positions against 14,661 before.
* Tracking a row bit per pattern and rule removes repeated expansions.
  Two generation-tagged words per key can retain 4 MiB per thread with
  131,072 patterns and as many rules. Reuse the four lane bitmaps
  instead. At those sizes the logical payload is 256 KiB. Both figures
  exclude vector capacity rounding. No-hit lanes need no bitmap growth.
* Keeping the buffered block scan until it delivers a witness delays
  early completion. With two OR rules on held-out English paragraphs,
  the compile-time proof alone reduced single position instruction
  counts from 11,172 to 5,846. Ordered delivery reduced that further
  to 2,376 in the selective prototype. These are Callgrind estimates,
  independent of the paired native time measurements.

## Decision

Choose ordered delivery for short aligned ASCII rows when there are
at least twice as many spellings as rules and results can finish once
every rule has a witness. Retain the existing block decision otherwise.
Using ordered delivery unconditionally helped sparse banking vocabulary
but raised CPU cost for shared rules on English prose by 8–10% in two
paired panels despite reducing simulated instructions for shared-64 by
about 5%. Wall time in that comparison was noisy under concurrent
builds. The selective version needs no new scanner or length threshold.

Rounded paired CPU cost changes against 44e6606e for the initial selective
version, combining development and holdout. OR spans 2 and 4 rules,
shared spans 16, 64 and 256. Negative values mean less CPU per row.

| Source and rules | Single IDs | Single positions | Batch IDs | Batch positions |
| --- | ---: | ---: | ---: | ---: |
| Chinese short OR | +1% | 0% | +1% | +1% |
| Chinese medium OR | 0% | -15% | 0% | -14% |
| Banking short OR | -5% | -7% | -25% | -19% |
| Banking medium OR | -14% | -18% | -30% | -27% |
| English prose medium OR | -44% | -69% | -62% | -76% |
| English prose medium shared | +1% | -1% | -22% | -13% |
| Low-overlap medium OR | -17% | -18% | -25% | -8% |

For English prose medium OR the corresponding paired wall changes
were -49%, -73%, -65% and -78%. Shared-64 never completed all rules in
the short prose rows. Its batch position instruction count dropped
from 14,661 to 12,353 per row with interleaving and spelling deduplication.
The Chinese rows still use individual projected queries. Treat small
changes on unchanged paths as controls. The profile executable grew
by less than 1% in .text.

## Checking the crossover

Use the harness in b0930358 on both sides of the comparison. Add
normalized-or-25, raw-only-or-4 and raw-only-or-25 to the five short
and medium sources. With 26 distinct spellings, or-25 has 24 singleton
rules and just one alternative pair. In English prose, ordered delivery
increased single ID and position CPU by 10% and 11% respectively on
this shape. On medium banking inputs it saved 8% and 5%.

The initial selective prototype allowed any dictionary with more
spellings than rules. The final scheduling heuristic requires twice
as many spellings as rules. When completion is possible, one witness
per rule then suffices to prove all rules with at most half as many
distinct spellings as the vocabulary. The ratio never authorizes a
result. The positional proof and actual output count decide completion.
The table above uses shapes on which both policies select the same
scanners. The low-overlap control uses five milliseconds per block.

Final check against b0930358 with 140 single and 140 batch cells.
For single calls use direct, or-2/4/25 and shared-or-16/64/256, all
normalized. For batch replace shared-or-16/256 with raw-only-or-4/25.
On English prose the or-25 single ID and position changes were +0.3%
and 0.0%, batch -19% and -10%. Single positions on or-2 and or-4
cost 79% and 56% less in English and 28% and 5% less in Chinese
medium rows. Batch shared-64 on English prose saved 22% on both
contracts. Raw or-4 batch IDs saved 51% on Chinese short rows and
56% on English prose.

Short Chinese single IDs regressed by 4–10% depending on shape,
including direct. A second comparison with the original 44e6606e
binary also showed +5–9%. The scanner choice is unchanged on these
rows and simulated instruction counts changed by at most one on
direct, or-2 and shared-or-64. The timing cause is unresolved. Keep
these rows in the next panel, alongside raw single and batch positions.

## Reusing the collector on original bytes

Against 71e591dd, compare both raw-only-or-4 and raw-only-or-25 on
both partitions of every short and medium source. Use the same native
pair settings and include both single and both batch contracts.
The raw group already has an index over exactly the bytes the caller
provides. Bypass the ASCII classification and projection dispatch,
including when the source contains non-ASCII characters. Keep the
same spellings, ordinal sets and early completion criterion. Raw batch
IDs already used this algorithm in 71e591dd and serve as controls.

CPU changes per row against 71e591dd. Each pair gives 4 then 25 rules.

| Source | Single IDs | Single positions | Batch positions |
| --- | ---: | ---: | ---: |
| Banking short | -20%, -16% | -36%, -32% | -44%, -45% |
| Chinese short | -23%, -17% | -43%, -39% | -55%, -57% |
| Banking medium | -13%, -4% | -27%, -18% | -23%, -20% |
| Chinese medium | -16%, -5% | -32%, -20% | -21%, -18% |
| English prose medium | -28%, -14% | -58%, -10% | -70%, -15% |

Batch ID CPU changes stayed within 2% in either direction. Single
position wall time fell by 10–59%. In a separate low-overlap comparison
against b0930358, raw single position costs fell 32% and 17% and
batch position costs fell 24% and 24%. No output order is assumed
when comparing complete results.

For the cumulative check against b0930358, run the same 140 batch
selectors for single calls too. Chinese short normalized direct IDs
now measured -2%, while normalized OR IDs still cost 5–7% more.
The corresponding medium Chinese OR IDs remained within 2% and
positions on or-2 and or-4 fell by 28% and 5%. The raw selector
adds two simulated instructions on the short normalized ID probes.
The next comparison should isolate per-row rule and spelling tracking
from the normalized scalar walk on these short inputs.
