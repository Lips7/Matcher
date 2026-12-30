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
The initial collector rolled output back to the length on entry
at a projection barrier. A barrier can occur even after promotion
to the bitmap. In the regression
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

## Compiled selection at 95cff184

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
Simulation of the ten long Chinese find controls (two vocabularies
on the same articles, five rule shapes) differed by at most 0.2%
in instructions per document.

## Classifying once and keeping previous proofs

Classify the whole row before selecting a scanner. An all-ASCII row
can resolve to no groups, an ASCII subset or a case-folded byte index.
If those are inapplicable, retain the regular evaluator. A non-ASCII
row can use aligned labels even if the first 64 bytes were ASCII.
Respect the prefilter threshold for dictionaries with a source probe.

An intermediate version kept the rollback. Relative to 14e77c31,
woven messages saved 27.2% ID and 31.6% position CPU. Forcing an edit
into every message instead cost 22.4% and 18.9% more. These diagnostics
combine English and Chinese requests and optionally insert an expanding
ligature or full-width text. There is no assumed frequency for edits.
Rollback repeated both dispatch and the aligned scan.

Only the first hit of a spelling is needed. A later crossing hit of
that spelling has a later normalized end and the same normalized length.
Its source start cannot be earlier. Keep emitted aliases and the same
spelling set on retry. Scan the transformed bytes once to recover new
and crossing matches. Map source ranges only when positions were asked
for and only when accepting a new spelling.

### Final classification and retry results

Against 14e77c31, the 26-term holdout instruction counts for IDs and
positions changed from 762/887 to 556/555 per Chinese message and from
1491/1830 to 1236/1238 per English banking request. English paragraphs
changed from 12787/11130 to 10922/10917. The Chinese paragraph control
changed from 2764/2849 to 2807/2889. All proof signatures matched.

For bilingual evidence use the same pair schedule with five milliseconds
per block. Woven short ID/position CPU fell 22.1/28.0%, alternating
21.8/31.3%, mostly-ASCII 17.1/29.6%. With forced expansions it changed
-1.4/-1.7%, and the batch version changed +1.8/-2.5%. Five-row woven
paragraphs changed -5.5/-3.0%. Replaying these paragraphs as individual
bilingual rows on each side of the 384-byte threshold gave -5.0/-10.3%
for the 34 eligible rows and -2.2/-3.5% for 70 longer rows.

Long controls remain important. The 26-term complete Chinese article
queries changed by at most 0.2% CPU, and English by at most 1.5%.
Chinese find timings rose 6.6% on technical articles and 19.5% on
sparse articles. Neither uses the new collector. Simulated find
instructions per article changed from 1011 to 1013 and 12393 to
12394, respectively. The timing shift is unresolved. Do not count
the short-query result as a witness improvement.

Final 160-cell panel against 14e77c31, both orders, weighted by
baseline cost across six dictionary widths. Each entry is the percent
change in CPU / elapsed time for one normalized-direct query.

| Corpus | IDs | Positions |
| --- | ---: | ---: |
| zh-short | -33.6 / -33.6 | -42.8 / -43.0 |
| bank-short | -17.5 / -17.5 | -27.1 / -27.2 |
| zh-medium | -0.7 / -0.7 | -6.1 / -6.2 |
| en-medium | -14.0 / -13.5 | -1.9 / -2.8 |

The combined direct, compact-direct and normalized-or-2 short controls
changed +1.1/+0.2% CPU for Chinese and -1.0/-0.6% for English (IDs
and positions). In the separate 26-term batch panel Chinese messages
changed -26.9/-36.8%, English banking requests -0.1/-0.1%.
Chinese commands against English banking paragraphs changed -31.5/-38.1%
for single rows and -26.5/-38.8% for batch after classification.

Next test whether multiple postings and OR aliases can share a spelling
proof while preserving earliest positions and avoiding per-row rule
initialization. Keep single-posting and non-normalized controls.
