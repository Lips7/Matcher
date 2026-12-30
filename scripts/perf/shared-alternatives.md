# Shared alternatives in complete queries

Base fff79d70. The original normalized-or-2 and normalized-or-4 cases
split the same vocabulary into two or four disjoint rules. This tests
how soon ID collection can finish. It does not test a spelling notifying
multiple rules or the cost of maintaining many incomplete rule results.

For normalized-shared-or-N use the existing N-word dictionary and form
one rule per word, pairing it with the next word around a ring. Each
word feeds two rules. These are controlled dictionary shapes over
natural inputs. They provide no estimate of production rule frequencies.
Keep the original direct dictionaries as independent controls.

Build the profile bench with the same evidence.rs on both revisions.
Use native_pair.py on one CPU with both binary orders, three process
pairs, four blocks and four milliseconds per block. Run the following
selectors using Bash brace expansion.

```bash
evidence_cells=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,or-2,or-4,shared-or-16,shared-or-64,shared-or-256}/{match_ids_into,find_all_into})
batch_cells=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{direct,or-2,shared-or-64}/{batch_match_ids,batch_find_all})
long_cells=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-normalized-{direct,or-2,shared-or-64}/{find,match_ids_into,find_all_into})
```

Check signatures and combine with native_report.swapped_runs and
cost_mix, replay disabled, separately for each source, API and rule
family. For holdout instruction counts run five passes minus one under
Callgrind on direct, or-2 and shared-or-64. Compare identical proof
signatures before dividing by four times the row count. The emulated
backend can use different vector instructions from the native runner.

A first prototype checked both output type and posting cardinality
inside the spelling visitor. Compared with the previous profile binary,
bank-short direct ID CPU rose 5.3%. Moving the output choice to an outer
closure with a second sparse set for OR IDs saved 15.2% ID and 34.0%
position CPU on Chinese short shared rules, but direct queries cost
14.0% and 13.0% more. On holdout direct IDs the latter increased
simulated instructions per query from 556 to 603. Reject both versions.

Extracting the scan into a separate call reduced the Chinese direct
holdout ID count to 589. Choosing the collector at dictionary build
time took it to 565. That prototype still counted all dictionary rules
on ASCII inputs. A dictionary with one Chinese-only rule and two rules
covering card|bank and money|fee can settle every possible ASCII ID on
CARD FEE, even if a long tail follows. Use the selected group's count
for completion and global rule ordinals for membership.

The corrected dynamic visitor with an output index for both contracts
saved 23.6/41.6% CPU for Chinese shared short IDs/positions and
6.9/29.7% for English. However, the English direct controls rose
3.5/2.8% for short rows and 3.1/3.5% for paragraphs. A single high
ordinal in a 131072-rule dictionary could also retain 512 KiB of
offsets per thread for an ID-only query. Compare separate generated
visitors for alternative IDs and positions, keeping one visitor for
both single-posting contracts.

The first specialized build used one temporary object containing the
ID set, result offsets and active count. Shared OR on English paragraphs
saved 21.2/13.5% ID/position CPU, but Chinese direct short positions
rose 7.8%. Both Chinese direct holdout contracts executed about 18 extra
instructions per query. In the single-posting specialization the machine
code still initialized two inline sets. Put rule membership entirely in
the alternative ID caller and offsets in the alternative position caller.

Correctness checks include a later-finishing spelling winning after
projection of ㏠, shared aliases, reduced ASCII views with five global
ordinals above 90, stale output slots and a hand-written reference
enumerating 512 combinations of three fragments. In particular i and
ffia in ﬃa have different normalized starts but the same original
start. The former has the smaller original end.

Keeping a separate scan call inside the scratch borrow then raised
Chinese direct short CPU 12.8/12.6% across six widths. Inline the scan
into each collector and keep those three collectors out of the ordinary
query entry points. The profile executable's .text section grew from
3,097,638 to 3,158,054 bytes (+1.95%). No new persistent dictionary
tables are required. Alternative positions reuse the output index,
which may grow to the largest matched global ordinal. Alternative IDs
retain the four inline slots before bitmap promotion.

## Final holdout instructions

Each cell lists ID / position instructions per query. The three rule
families use 26 words, 26 words grouped into two disjoint rules and
64 overlapping rules respectively.

| Corpus | Direct | Two rules | Shared |
| --- | --- | --- | --- |
| zh-short | 556/555 → 561/560 | 761/928 → 571/571 | 807/988 → 613/602 |
| bank-short | 1235/1238 → 1238/1240 | 1443/1968 → 1217/1333 | 1646/2210 → 1411/1447 |
| en-medium | 10922/10917 → 10926/10921 | 5869/11682 → 5671/11172 | 16078/14783 → 12660/12834 |

## Paired results with fused collectors

Changes in CPU / elapsed time per query, percent. Disjoint includes
two and four rules. Shared includes all three widths. Direct uses the
same six widths as [short views](short-views.md) in a second panel.

| Source | Direct IDs | Direct positions | Disjoint IDs | Disjoint positions | Shared IDs | Shared positions |
| --- | --- | --- | --- | --- | --- | --- |
| zh-short | -0.3/-0.3 | +0.5/+0.2 | -26.9/-26.9 | -42.7/-43.1 | -25.4/-24.9 | -42.4/-42.9 |
| bank-short | -0.4/-0.4 | +0.5/+0.4 | -16.6/-16.6 | -32.3/-32.2 | -13.6/-13.8 | -31.4/-31.6 |
| zh-medium | -2.8/-2.9 | +0.2/+0.2 | +2.0/+1.6 | +4.7/+5.0 | +0.0/-0.8 | +3.2/+3.3 |
| en-medium | +0.6/-0.1 | -0.5/-0.2 | -2.3/-2.2 | -8.0/-8.0 | -19.6/-19.7 | -12.6/-12.6 |

Batch shared-64 ID/position CPU changed -19.2/-36.0% for zh-short,
-10.8/-28.4% for bank-short, -3.6/-0.8% for zh-medium and
-15.6/-5.5% for en-medium. Direct bank-short batch positions rose 3.2%.
Complete long queries ranged from -2.1% to +0.9%. Sparse Chinese
direct find fell 15.1%, reversing much of the previous timing shift.
Find bypasses this collector and the mechanism remains unresolved.

Of 52 zh-medium rows, 51 reach the 128-byte source probe window.
All are shorter than the 384-byte short collector limit. Holdout
or-2 IDs rose from 1705 to 1770 instructions and positions rose from
3085 to 3145. Test skipping collector setup before the source probe.

## Reusing the collector for source probes

After de4aec63, first delay scratch setup until a scan has been chosen.
The Chinese paragraph disjoint position penalty narrowed to 1.4%.
However, Chinese short direct IDs and positions rose 8.1/8.7% across
six widths. Chinese commands against English banking paragraphs cost
45.1/45.6% more CPU even with similar simulated ID work (320 to 323).
Reject the build without attributing the timing difference to extra
logical work. To reproduce the negative control add bank-medium-commands
on both partitions and all four complete APIs.

Instead, share the exact same source scan decision with exhaustive
queries. The prefix index, normalized scanner and projected index all
use the same spelling ordinals. For positions preflight the input
before delivering any exact proof. For alternative IDs the original
text can already prove membership. Stop on a complete set, or test
whether edits could introduce further spellings. If necessary continue
the normalized scan with the same spelling and rule sets. No fallback
into the general complete query is needed. The regression test covers
five exact spellings, an equal-width alias and a later expansion in
one row.

### Single collector results

Against the same fff79d70 baseline, using the original 96-cell panel
with default direct width. CPU / elapsed change in percent.

| Source | Direct IDs | Direct positions | Disjoint IDs | Disjoint positions | Shared IDs | Shared positions |
| --- | --- | --- | --- | --- | --- | --- |
| zh-short | +2.1/+3.8 | +0.8/+0.8 | -29.4/-29.5 | -44.9/-47.7 | -28.1/-29.2 | -44.1/-44.0 |
| bank-short | -0.2/-0.5 | -0.4/+0.3 | -13.8/-13.5 | -32.6/-32.9 | -12.8/-12.5 | -30.7/-30.9 |
| zh-medium | -12.5/-13.0 | -11.0/-10.9 | -11.7/-11.9 | -19.3/-19.3 | -9.3/-9.4 | -22.6/-22.6 |
| en-medium | +0.1/-0.3 | +3.9/+4.0 | -4.1/-4.0 | -5.8/-6.2 | -19.0/-18.6 | -11.4/-11.3 |

All 24 zh-medium cells fell in CPU cost in both orders. Holdout direct
IDs/positions changed from 2807/2888 to 2468/2470 simulated instructions,
two-rule OR from 1705/3085 to 1514/2539 and shared-64 from 3457/3956
to 3190/3101. The direct zh-short control rose from 556/555 to 565/564.
The en-medium direct position timing increase came with only two extra
simulated instructions (10917 to 10919). The profile executable's .text
section grew 1,088 bytes over de4aec63, 1.99% over the baseline.

Repeat direct at 4, 8, 16, 26, 64 and 256 words on a separate pinned CPU
after an initial control shared a CPU with another pair. Across widths,
CPU / elapsed for IDs then positions changed +1.8/+1.8% and +0.4/+0.5%
on zh-short, -1.7/-1.7% and -0.7/-1.3% on bank-short, -8.4/-8.3% and
-8.6/-8.7% on zh-medium, -0.4/-1.1% and -1.3/-2.2% on en-medium.
The bank-medium commands negative control rose 2.3/2.3% and 2.2/1.4%.

In the separately pinned batch panel, shared-64 CPU changed
-21.2/-40.3% on zh-short, -11.2/-28.2% on bank-short, -7.3/-18.2%
on zh-medium and -16.5/-9.4% on en-medium for IDs/positions. Direct
batch zh-short IDs rose 4.6%. Complete article CPU ranged from -2.5%
to +3.2%. Sparse Chinese direct find varied again (-20.6%), outside
the changed collector. Avoid treating this as a witness speedup.

Next compare existing batch row evidence against these single-row
collectors. Test whether one reusable row index suffices for alternatives
without losing ID early exit, suffix hits, or first source intervals.
Include direct short rows and mixed scripts as controls.
