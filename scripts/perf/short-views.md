# One spelling set for complete short queries

Baseline 14e77c31. A normalized dictionary can have aliases, repeated
occurrences and shared suffixes even when each rule has exactly one
spelling. Each spelling's first end is its first start in the normalized
view. Where source offsets are aligned, that first occurrence settles
every alias. An OR rule could instead have a later end with an earlier
start. A deletion companion could provide an earlier span in a second
view. Both stay in the ordinary evaluator.

## Why selection belongs at compilation

Across both partitions, 343/512 Chinese short messages contained no
literal spelling in the default normalized vocabulary. Another 136
contained just one distinct spelling. Only eight occurrences repeated a
spelling within a message. English banking requests had 60 empty rows,
244 with one distinct spelling and 26 extra occurrences. These are raw
text counts, before edits. Avoid paying for global rule deduplication,
per-view fact slots, view competition and projection setup on every miss.

A scalar-only ID prototype buffered a 64-bit set of spelling ordinals.
On holdout zh-short at 26 terms it reduced simulated instructions from
762 to 547. English bank-short increased from 1491 to 1521 and the
256-term control gained nothing. Sharing one collector across IDs and
positions helped both languages. Dispatching it dynamically still
charged ineligible short OR queries for the proof. Compile the proof
once and keep the same scanner across both contracts.

Using Seen avoids a width limit. Four distinct hits stay inline. In a
separate experiment a generation bitmap grew to the highest spelling
on the very first hit. That can reserve 32 KiB of thread-local capacity
for one sparse hit in a 131072-term dictionary. Keep the sparse set.
A projection barrier rolls the output back to the length on entry.
It can occur even after promotion to the bitmap. In the regression
test, ㏠ emits 1日, completing both 词31 and 日历 across the edit.

## Reproduction

Use native_pair.py in both argument orders and native_report.swapped_runs
with cost_mix, replay disabled. Three pairs of processes, four blocks
and four milliseconds per block. Cross evidence and evidence-holdout
with zh-short, bank-short, zh-medium and en-medium. Use normalized-direct
at 4, 8, 16, default 26, 64 and 256 terms, plus bilingual, direct,
compact-direct and normalized-or-2. Run match_ids_into and find_all_into
for 160 cells. Keep bilingual separate from the three ineligible controls.
Use the instruction simulator on holdout with the default, four-term and
control shapes, subtracting the one-pass count from five passes and
checking the proof signatures. Concurrent builds can affect elapsed time.

## Compiled selection

Use the input plan to eliminate impossible ASCII rows or select its
folded subset. Stay below MIN_EVIDENCE_BYTES, the existing limit for
aligned batch scans. Once the source prefilter is eligible, keep the
original complete stream decision. Projection, deletion companions,
competing alternatives and long inputs retain their original paths.

For normalized-direct, baseline-cost-weighted changes in CPU/elapsed
percent across all six widths were as follows. Negative is less time.

| Input | IDs | Positions | Bilingual IDs | Bilingual positions |
| --- | --- | --- | --- | --- |
| zh-short | -23.9/-28.0 | -34.7/-39.2 | -23.2/-24.2 | -34.3/-34.5 |
| bank-short | -17.2/-17.4 | -28.6/-29.2 | -18.4/-23.5 | -26.7/-29.4 |
| zh-medium | -2.2/-2.2 | -6.3/-7.6 | +2.5/-0.2 | -14.7/-10.6 |
| en-medium | -13.2/-14.6 | -1.4/+0.3 | -6.9/-8.7 | -12.9/-12.9 |

At 256 terms ID/position CPU fell 20.8/32.0% for zh-short and
16.1/26.6% for bank-short. The ineligible three-shape mix changed
-0.1/+0.1% and -1.6/+0.4% on the two short inputs. At 26 terms
simulated ID/position instructions changed from 762/887 to 611/612
on zh-short and from 1491/1830 to 1261/1266 on bank-short. The
zh-medium source-probe control grew from 2764/2849 to 2803/2886.

A second panel included batch IDs and positions, the 26- and 256-term
normalized dictionaries, bilingual and commands, on both short inputs
and the corresponding paragraph groups. On 26-term zh-short the batch
savings were 18.1% and 31.5%. Bank-short already uses the aligned
batch DFA and moved +2.8% and -2.2%. Bank-medium IDs/positions saved
8.1/13.4% with English terms, but cost 6.4/9.8% more with the
nonparticipating command dictionary. The source preflight decision can
precede the ASCII rejection. Check row classification separately.

On zh-long, zh-sparse and en-long complete queries moved within 1.4%
CPU. A find control on the two Chinese long inputs rose about 15%.
This entry point never calls the short collector. Track the rebuild
sensitivity alongside the earlier normalized-starts comparison.
