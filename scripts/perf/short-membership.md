# Membership costs on short rows

Compare to 8e766fb5 with identical bench sources. Use the paired
procedure in [shared alternatives](shared-alternatives.md).
Use both corpus partitions and both binary orders. Run these Bash
selectors and pass the forward and reverse TSV files to
native_report.swapped_runs and the baseline binary supplied by name.

```bash
widths=(evidence{,-holdout}/{bank-short,zh-short,bank-medium,zh-medium,en-medium}-normalized-{shared-or-64,shared-or-65,shared-or-256,reversed-or-256,shared-or-1024,reversed-or-1024}/{match_ids_into,find_all_into})
short=(evidence{,-holdout}/{bank-short,zh-short,bank-medium,zh-medium,en-medium}-{normalized-direct,normalized-or-2,normalized-or-4,normalized-or-25,normalized-shared-or-64,raw-only-or-4,raw-only-or-25}/{match_ids_into,find_all_into})
```

Use four milliseconds per block for widths and five for short.
Reversing the public IDs changes the internal rule ordinals because
the compiler sorts the input by ID. The vocabulary, pairings and number
of subscribers do not change. Compare proofs within each selector.
Swapping the order of insertion alone would leave those ordinals intact.

## Alternatives

* With only one subscriber per spelling, a prototype sent every hit
  to the ID set directly. This saved 4.6% CPU on English prose or-2
  but cost 12.3% on or-25 relative to a collector using four local
  words for each set. A previously seen rule can still have other
  spellings whose suffixes introduce new rules. Keep two separate sets.
* Selecting a single word only when the entire key range fits helped
  small dictionaries. At 256 shared rules the same approach cost
  4.5% more CPU on English prose IDs in the first comparison.
* Four words per set saved 16–18% CPU on English prose IDs with 256
  rules in either order. It also raised CPU on short banking OR IDs
  by 7% and short Chinese raw or-4 IDs by 13% in that build.

## Single local word

Keep membership for ordinals 0 through 63 in a local word. Use the
existing sparse set for higher keys, retaining its four inline entries
before promotion to the generation bitmap. No extra allocation is
required. The two key spaces remain independent. The spelling range is
local to the selected view and the ID range covers the whole dictionary.

Measured against the baseline with the same 1024-word harness.
Each cell is the percentage change in paired CPU / wall cost per row,
aggregated with native_report.cost_mix (replay disabled). OR combines
2, 4 and 25 normalized rules. Shared uses 64 overlapping rules.

| Source | OR IDs | OR positions | Shared IDs | Shared positions |
| --- | ---: | ---: | ---: | ---: |
| Chinese short | -8.7/-9.4 | -4.6/-7.8 | -10.1/-11.5 | -3.6/-14.1 |
| Banking short | -3.3/-2.7 | -0.5/-1.9 | -6.6/-4.0 | -1.6/-1.6 |
| Chinese medium | -9.7/-10.0 | -4.6/-4.5 | -15.3/-15.4 | -4.1/-4.1 |
| Banking medium | -7.5/-7.8 | -4.5/-2.7 | -10.8/-10.9 | -5.2/-5.4 |
| English prose medium | -13.5/-13.0 | -11.1/-10.2 | -17.8/-16.6 | -9.9/-14.6 |

Short-row timing is sensitive to the build. Before extending the
harness, the same implementation saved only 1% on Chinese short OR IDs.
Callgrind on held-out or-2 showed 576 to 562 instructions per row
and shared-64 showed 618 to 594. On English prose shared-64 the
count fell from 12,665 to 10,771. Do not extrapolate the timing table
to all dictionaries. English prose ID changes at widths 64 and 65
were -13.9% and -14.1%. At 1024 they were -4.5% with the frequent
core first and +4.4% with reversed IDs. At 256 they were -1.8% and
+6.4%. The reversed case intentionally pushes frequent ordinals
into the sparse path while retaining exactly the same hit counts.

## Countercheck and follow-up

A prototype let the first hit select the aligned 64-key window in
each set. It reduced English prose ID cost for reversed 256 and
1024 rules by 1.2% and 2.8% against baseline. Positions rose 4–7%
at both widths and in both orders. The rule and spelling sets have
different locality. Compiled rule ordinals follow public IDs, whereas
the compiler assigns spelling ordinals in sorted spelling order.
A useful next experiment is to vary only the rule set. Keep ordinary
position and direct queries as controls and measure the additional
state on empty rows. Four fixed words moved the same problem to
1024 rules, with +8.4% ID CPU in reversed English prose.

For an end-to-end check, compare the final binary against the older
b0930358 harness on common selectors, omitting raw-only, bank-medium
and the extra width cases. Chinese short OR ID CPU measured -1.5%,
shared-64 -3.4%, OR positions +1.4%. This older comparison includes
the early completion changes and a different bench build. Only the
same-harness comparisons above isolate the membership change.

The follow-up changed only the rule set. Relative to 4779abc1,
letting the first rule choose its aligned 64-key window saved 9.8%
and 9.5% CPU on English prose reversed 256 and 1024 IDs. It raised
Chinese short normalized OR IDs by 4.8% and short shared-64 IDs
by 3.9%. Banking short or-2 instructions rose from 1,099 to 1,134.
Keep the fixed word and stop tuning the window. The next question
is whether each compiled spelling can merge its subscribers into
an ID proof directly, while wide dictionaries retain sparse lists.
Test both repeated hits and rare hits, preserving full-dictionary
ordinals in reduced ASCII groups.

## Rechecking the high ordinals

Use 52a5efba as the baseline and the spread selectors from
[literal masks](literal-masks.md#counterchecks-on-the-wider-harness).
Run three process pairs, four 4 ms blocks and both worker orders.
Pool the two corpus partitions with native_report.cost_mix and replay
disabled. Check small alternatives and pure literal queries separately.

```bash
controls=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,direct-256,or-2,shared-or-64}/{match_ids_into,find_all_into})
```

* Keeping the low word and growing a generation bitmap on the first
  higher key reduced spread CPU by 4.4% for IDs and 3.1% for positions.
  English medium shared-256 IDs took 11,199 simulated instructions per
  row, down from 11,707. Banking short direct-256 went the other way.
  CPU rose 11.1% and 8.0% for IDs and positions. A second pass at 10 ms
  per block measured +8.5% and +6.9%, with both instruction counts up
  about 1.9%. An isolated high key can also retain scratch proportional
  to the largest ordinal on every worker.
* Caching four tagged bitmap words before falling back on collisions
  cost 8.8% and 6.1% more CPU on spread. Storing a rule ID in one of
  64 scratch slots and checking collisions separately saved 2.5% on
  spread IDs but cost 4.0% on banking short IDs.
* Growing only the rule bitmap saved 1.9% CPU and 2.3% wall on spread
  IDs. Positions, whose algorithm did not change, rose 1.6% and 1.5%.
  The strongest gain was scattered IDs at 4.7% CPU. This alone gives
  little reason to change the sparse allocation policy.

The disjoint pairs give each spelling exactly one subscriber. The
original construction also assigns the first 26 vocabulary entries to
the first 13 rule ordinals. That places the entire frequent core inside
one local word. Check the same pairings in descending and permuted ID
order before attributing gains to the removal of spelling membership.
Use identical bench sources for both binaries.

```bash
orders=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{disjoint,descending,shuffled}-or-{256,1024}/{match_ids_into,find_all_into})
```

## One subscriber per spelling

Compare to 6795500d with the orders, spread and controls selectors above.
The local mask still takes priority. This changes the earlier or-25
tradeoff because those small rule sets now combine entire masks. Only
unmasked alternatives need this comparison. A spelling with one subscriber
can prove only that rule. Check the rule once at each hit and skip the
spelling set altogether. For positions, require the compiler's
[first-interval proof](settled-alternatives.md) before dropping the
output offset table.

The first version shared one out-of-line visitor across IDs and positions.
Cost-weighted CPU changes across both partitions and widths follow.
Each column describes a distinct result contract.

| Rule order | IDs | Positions |
| --- | ---: | ---: |
| Original | -21.1% | -23.5% |
| Descending | -16.6% | -19.1% |
| Shuffled | -14.7% | -12.5% |

The orders panel favors English paragraphs by cost. Broken down by
source, IDs and positions changed by -23.3% and -23.5% for English
paragraphs, -1.1% and -5.2% for Chinese paragraphs, -2.7% and -3.7%
for banking short messages and +3.7% and -1.1% for Chinese short
messages. For Chinese short IDs at 1024 spellings, all three orders
added about 18 simulated instructions per row. At the same width
on English paragraphs with descending IDs the count fell from
11,054 to 9,745. Use Callgrind with five passes minus one on
evidence-holdout, divided by four times the row count.

Starting a fresh bitmap generation whenever prior queries left enough
space, with an inline promoted lookup, raised those two counts again
to 844 and 9,991 for descending IDs. Keep the sparse policy.

Inlining the visitor into each result contract removes the dynamic
callback and makes the projection choice constant. This also changes
the dispatch check to compare subscriber count against spelling count.
Each literal spelling contributes at least one posting, so equality
implies a single posting everywhere. This adds no compiled tables.
The profile binary's text section grew by 81,696 bytes on this build.

At 1024 spellings, Chinese short ID instructions now fall by 3.4%
for every numbering. English paragraph IDs fall by 16.0–23.3% and
banking short IDs by 10.7–11.2%. Position instructions fall by
5.6–6.7%, 14.7–26.4% and 16.8–20.0% respectively. All 18 holdout
signatures match. On spread with 4 ms blocks the CPU and wall changes
were -5.1% and -5.4% for IDs, -6.9% and -7.3% for positions. This panel
includes overlapping pairs where the new collector cannot apply.

To isolate the Chinese short fixed costs, split each zh-short.txt
partition after keeping lines matching the full regex [一-鿿]+.
Use the 1024 distinct words assembled in evidence.rs. Put rows
containing any of the words in one file and all other rows in another.
Check the split with match_ids on the normalized disjoint pairs.
Development has 90 positive and 156 empty rows, holdout 78 and 170.
Run the three 1024 orders on each subset with 7 ms blocks. The
out-of-line visitor cost 6.9–12.0% more CPU on empty IDs. The inlined
visitor saved 3.9–5.2% on empty IDs and 11.0–13.5% on positive IDs.

### Isolated rerun at 99a60bd4

Repeat orders at 6 ms per block without concurrent compilers or
other benchmarks. Figures are percent changes against 6795500d.
Use CPU and elapsed time per input row, weighted by baseline cost
within each corpus. The panel is specific to single-subscriber pairs.

| Source | ID CPU | ID wall | Position CPU | Position wall |
| --- | ---: | ---: | ---: | ---: |
| Chinese short | -8.6 | -8.6 | -9.8 | -9.8 |
| Banking short | -6.7 | -6.6 | -13.2 | -13.1 |
| Chinese medium | -13.4 | -13.5 | -14.2 | -14.2 |
| English medium | -26.5 | -26.5 | -23.1 | -22.9 |

A separate 7 ms ID control used shared-or-64 and scattered-or-256/1024
with the same sources and partitions. English medium scattered-1024
cost 4.4% more CPU. The other eleven controls ranged from -3.5% to
+1.7%. Shared spellings still need the general subscriber walk.

## Batch suffix delivery

Compare to 99a60bd4 with both partitions, three process pairs, four
4 ms blocks and both binary orders. Use the same orders and spread
selectors, substituting batch_match_ids and batch_find_all for the
single-row APIs. The normalized Chinese cases exercise fallback.
Report banking short and English medium separately to measure the
aligned batch route. Rows requiring projection can still fall back.
For simulated instructions use the same holdout pass subtraction on
those two sources with disjoint, shuffled and scattered at 1024.

The interleaved DFA visits a fixed suffix chain for each spelling.
The first prototype used only rule membership. Banking short ID and
position CPU fell 8.7% and 6.9%, English medium 9.9% and 9.3%. But
repeating a spelling now walks its entire chain. Conversely, skipping
suffixes on a repeated rule is incorrect. With card|bank and ank|coin,
the input "card bank" must still deliver ank.

A logical bound check uses a dictionary with the first 32 powers of
"a" and enough unrelated alternatives to keep the row active and
disable local masks. At each end from 1 through 350, visit lengths
min(end,32) down to 1. Stopping at the first repeated spelling visits
381 outputs. Always walking the chain visits 10,704. Recording a
spelling only when its rule repeats visits 412. For a chain that can
continue, each spelling can pass through at most twice before later
visits terminate the walk. This limits work without assuming repeated
rules have identical suffixes.

Recording all repeated rules' spellings saved about 7% of simulated
instructions on banking short but only 3–4% on English medium.
Restricting this second mark to spellings that have a DFA suffix
saved about 7% on both. The global rule count is the spelling offset
in this layout. Using the selected view's smaller rule count would
alias high global rule IDs on ASCII subsets. Keep the old layout for
shared spellings to check spelling membership before fanout.

Test all four single-row and batch APIs together, with 6 ms blocks,
both partitions, and the disjoint-1024 and shuffled-256 pairs from
orders. The separate batch visitor reduced English batch CPU by
6.7–9.4% in this check. Chinese medium disjoint-1024 position CPU
rose 18.1% in batch and 19.4% for single rows. Moving that visitor
out of line left the increases at 18.2% and 20.1%. The batch fast
path is inactive for these Chinese rows. In the first build their
simulated batch instructions changed from 6,340 to 6,345 for IDs
and 6,518 to 6,515 for positions. The elapsed-time changes were
reproducible despite similar work. The underlying cause is unconfirmed.

Keep one visitor with a single-subscriber branch and a shared
retirement check. Repeat the 6 ms comparison, adding scattered-1024
as a control. Chinese medium disjoint-1024 changed by -0.3% and
-1.0% CPU in batch, 0.0% and +0.1% on individual rows. Banking short
disjoint-1024 and shuffled-256 saved 4.8–4.9% batch ID CPU and
5.5–5.7% batch position CPU. English medium for those two orders
ranged from -0.5% to +1.4%. Scattered-1024 English medium batch IDs
fell 2.8% while positions rose 3.1%. Simulated instructions for those
two controls rose 1.24% and fell 0.03%. The 1024 disjoint and shuffled
instruction panels show 4.9–6.0% savings on banking short and changes
within 1% on English medium. This is primarily a short-row improvement.
The profile binary's text section grew by 1,288 bytes. A next experiment
could move the decision about repeat evidence into the DFA output
representation, so common suffix-free hits do not consult two tables.

## One membership word per batch lane

Compare the single-spelling collector against a0896d88. A spelling
owns at least one rule, and each rule subscribes to exactly one
spelling in this collector. With at most 64 rules a bit per local
pattern suffices. Take an empty output row as the first hit after a
refill. A repeated spelling has already delivered its fixed suffixes.
Keep the existing inline set and bitmap for wider groups. Multiple
spellings of a rule still use the separate alternative collector.

Use the [paired procedure](shared-alternatives.md) on both partitions,
three pairs of four 5 ms blocks in each order, one vCPU per source.
Check signatures and use CPU weights with replay disabled.

```bash
rows=(evidence{,-holdout}/{zh-medium,bank-medium,bank-short,en-medium}-{normalized-direct,normalized-direct-4,normalized-direct-8,normalized-direct-16,normalized-direct-64,normalized-direct-256,direct,raw-only-or-25,normalized-shared-or-256}/{batch_match_ids,batch_find_all})
```

The 60 eligible English selectors cover both APIs and five widths
through 64. Of these 55 used less CPU in both orders, one more,
and four had split or tied results. Check the 256-word path and
separate collectors as controls.

| Panel | CPU | Wall |
| --- | ---: | ---: |
| Eligible IDs | -9.99% | -10.12% |
| Eligible positions | -9.58% | -9.64% |
| Banking short | -2.00% | -2.08% |
| Banking paragraphs | -4.08% | -4.08% |
| Prose paragraphs | -13.53% | -13.67% |
| English direct-256 | +0.11% | +0.16% |
| Other English controls | -0.41% | -0.36% |
| Chinese medium direct through 64 | +1.07% | +1.07% |

The eligible mix changed -9.77% / -9.87%. On a denser repeat with
two CPU positions of rotation, it changed -11.11% / -11.21%.
Of 60 selectors, 58 used less CPU in both orders and two split or
tied. English direct-256 changed +0.58% / +0.46%.

Compare five minus one passes under Callgrind for the held-out
4, 26, 64 and 256-term dictionaries. Across ID and position
queries, the 26 and 64-term dictionaries used 0.75–0.85% fewer
instructions on banking short, 3.14–3.42% fewer on banking paragraphs
and 8.08–9.02% fewer on prose paragraphs. The four-term cases used
0.02–2.42% fewer. The wide controls used 0.11–1.09% more.

Repeat the lane experiment on top of 6e19f815. Use the same paired
settings. Compare the ordinary panel and a repeat-heavy input both
to the immediate predecessor and to 33508f17. The latter includes the
earlier witness and start-filter changes. The repeat-heavy panel uses
the six normalized direct widths and the same four sources.

| Panel | CPU / wall vs 6e19f815 | CPU / wall vs 33508f17 |
| --- | ---: | ---: |
| Eligible English | -7.53% / -7.47% | -8.26% / -8.24% |
| English direct-256 | +3.33% / +3.71% | +2.44% / +2.53% |
| Eligible English repeated | -11.32% / -11.36% | -10.42% / -10.47% |
| English direct-256 repeated | +0.37% / +0.34% | +1.77% / +1.61% |

All 60 repeated selectors were faster in both orders against the
immediate predecessor. The wider control remains a cost to check in
later builds. The new membership word cannot replace the sparse set
on that control.

With the expression start filter removed from 3e020d28, repeat
against 33508f17 at 7 ms. The 60 eligible English selectors changed
-9.14% / -9.17%, with 49 faster in both orders, two slower and nine
unresolved. CPU changes for banking short, banking paragraphs and
prose paragraphs were -1.19%, -4.49% and -12.66%. The dense repeat
changed -10.82% / -10.75% with all 60 faster in both orders.
The ordinary 256-term controls rose 1.52% / 1.53%, split three
faster, three slower and six unresolved. The repeated 256-term
controls rose 1.22% / 1.33%.

### Choosing the collector before the first hit

Start from 92236daa and move the width check outside batch.visit.
Small groups use four lane words without borrowing LITERAL_BITS or
constructing Seen. Wide groups keep their original membership set
without a word test on every output. Both paths share delivery and
retirement. Repeat the preceding natural and repeat-heavy panels at
7 ms per block on both partitions in both orders.

| English groups | CPU / wall vs 92236daa | CPU lower / higher / split |
| --- | ---: | ---: |
| Up to 64 rules | -2.52% / -2.36% | 37 / 11 / 12 |
| Up to 64 rules, repeated | -4.80% / -5.00% | 53 / 0 / 7 |
| 256 rules | -0.13% / -0.17% | 4 / 2 / 6 |

On the natural small groups banking short saved 0.76% CPU,
banking medium 2.86% and prose medium 2.60%. Repeated 256-rule
inputs changed -0.78% / -0.94%. Against 33508f17 the natural
small groups changed -10.38% / -10.41% with 49 of 60 faster in
both orders, five slower and six split. The wide controls still
cost 1.76% / 1.72% more than the fixed baseline.

On holdout prose medium the 26 and 64-rule groups used 2.92–2.97%
fewer instructions for IDs and 3.19–3.25% fewer for positions than
92236daa. With 256 rules they used 0.77% and 0.32% fewer. The
additional scanner instantiations grew the profile worker's text
section by 17,456 bytes to 3,376,630 bytes (+0.52%). This measures
the linked benchmark. Keep the single width split given the lower
work and the repeat-heavy results.
