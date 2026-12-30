# One direct scope and one expression scope

Use 2cf9a81d with the same benchmark fixtures on both sides, locked
bench workers in separate target directories and [paired binary
orders](separators.md). Each order uses three process pairs, four blocks
and 5 ms. Report cost per document with equal frequency per cell.
Negative changes mean less CPU / wall time. The synthetic rule mix
isolates plan choices. Real corpora supply the text.

```bash
cells=(evidence-holdout/{zh-short,bank-short,zh-medium,en-medium,zh-long,en-long}-{mostly,reverse-mostly,disjoint-mostly}/{is_match,find,match_ids_into,find_all_into,batch_match_ids})
```

In mostly, every fourth rule is a conjunction with a veto. All such
rules are raw, and the normalized scope consists of direct matches.
Reverse-mostly exchanges the two scopes. Disjoint-mostly uses even
rotations within each 26-word dictionary so that the raw expressions
never subscribe to normalized words. This distinguishes sharing the
scan from sharing the spellings themselves.

## Why retain the original indexes?

A direct rule can settle a Boolean query before the second scope
starts. A complete query still owes the caller the second scope's
results. Apply the existing combined full scan when either scope
needs expression evaluation. Only consider replacing both indexes
when both scopes need it. The spelling length, fanout, transform and
source verification checks remain in force.

Compare individual rule matchers against the combined matcher on
aliases, transformed expansions, raw spelling checks, boundaries,
thresholds, late vetoes and crossing byte windows. Verify the complete
ID set and spans, the earliest span with its tie break, witness
membership and batch outputs. Assert that the test actually builds
two independent groups and the extra combined index.

## Cross-checks

The initial mostly comparison used both partitions and included
bank-medium. For the 56 cells covering is_match, match_ids_into,
find_all_into and batch_match_ids, CPU / wall costs changed -8.6% /
-8.7%, -38.5% / -37.8%, -39.5% / -39.5% and -39.4% / -40.1%,
respectively. Long Boolean inputs rose 1.4% / 1.7%. The independent
witness can already settle near the start.

For holdout ID queries, compare the three shapes using the
five-minus-one Callgrind procedure in [source-proof](source-proof.md).
The result signatures matched across workers. Instructions per
document changed as follows (rounded).

| Corpus | mostly | reverse-mostly | disjoint-mostly |
| --- | --- | --- | --- |
| zh-short | 1214 to 590 | 1214 to 590 | 1213 to 590 |
| bank-short | 2365 to 1385 | 2364 to 1329 | 2346 to 1356 |
| zh-medium | 8418 to 3561 | 8418 to 3561 | 8220 to 3560 |
| en-medium | 13746 to 9989 | 13779 to 9732 | 12397 to 9716 |

## Final paired run

All 90 holdout cells agreed on result signatures. Each length column
combines two sources and three rule shapes. Repeated use amortizes
building the extra index. In a separate 12-cell development build
panel (zh-short, bank-short, zh-medium, en-medium), construction CPU
rose 132.5% and elapsed time rose 164.7%. Scheduling varied during
construction, so treat the elapsed estimate with caution.

| API | Short | Medium | Long | Overall CPU / wall change (%) |
| --- | --- | --- | --- | --- |
| is_match | -28.4/-25.9 | -3.2/-3.2 | +1.7/+1.3 | -8.1/-7.6 |
| find | -45.6/-49.7 | -26.3/-26.5 | -26.2/-26.4 | -26.5/-26.8 |
| match_ids_into | -54.3/-54.4 | -43.8/-45.7 | -32.0/-32.1 | -32.6/-32.8 |
| find_all_into | -60.7/-62.5 | -50.3/-51.2 | -35.6/-35.7 | -36.6/-36.8 |
| batch_match_ids | -62.7/-66.2 | -48.4/-48.7 | -31.7/-33.2 | -32.7/-34.1 |

Repeat the four scalar APIs with small-pair and reverse-pair, keeping
only the first two rules in either orientation (48 cells). Short and
medium ID costs fell by 32–49% CPU. Long reverse-pair IDs rose 5.2%
CPU / 4.8% wall. Instructions changed from 117368 to 120410 in Chinese
and 102662 to 97649 in English. Long reverse-pair witnesses rose
5.8% / 4.4%, with an additional 29 simulated instructions on both
sources (993 to 1022 and 652 to 681). The optional plan adds dispatch
before the independent early exit. Keep this control for subsequent
work on witness selection. No dictionary-size or language exception.

## Witness order after 4fcbdb02

Compare two placements of the independent raw literal scan with
4fcbdb02. Use the same holdout sources plus zh-sparse, and the
reverse-mostly, reverse-pair, mostly, mixed and links shapes, is_match
only. Include zh-sparse separately because its cost dominates totals.

Scanning raw literals before attempting any joint proof saved 23–31%
CPU on long texts in the two reverse shapes. It also made short
reverse-mostly queries 57% more expensive. Chinese short messages
went from 810 to 1388 simulated instructions per document. A miss
can force two scans where a single scalar scan sufficed.

The second variant takes the raw literal shortcut inside the existing
loop over independent groups. It preserves all joint proof choices
and does not inspect the raw text twice. The loop can skip choosing
a transform, recycling a view and looking for pending expressions
when this group consists of direct rules.

| Source | reverse-mostly instructions | reverse-pair instructions |
| --- | --- | --- |
| zh-short | 810 to 808 | 788 to 785 |
| bank-short | 1313 to 1304 | 1844 to 1736 |
| zh-medium | 1896 to 1834 | 3384 to 3298 |
| en-medium | 795 to 727 | 965 to 896 |
| zh-long | 1701 to 1632 | 1022 to 956 |
| en-long | 923 to 855 | 681 to 615 |
| zh-sparse | 29153 to 29084 | 114125 to 114016 |

Keep the second placement. In reverse-mostly, short, medium and long
CPU / wall changed -2.6/-2.7%, -3.9/-3.7%, -6.9/-7.1%. Reverse-pair
changed -3.2/-3.4%, -3.3/-3.4% and -7.4/-6.6%. With sparse documents
included, the two totals came to -2.7/-2.7% and -0.2/-0.2%. The links
and mixed controls changed -0.7/-0.7% and +0.5/+0.7%. The effect is
small for late or absent hits. It reduces setup on early witnesses.
