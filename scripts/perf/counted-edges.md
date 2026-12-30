# Counting occurrences with word boundaries

Use 2bcc46f8 as the reference with the same evidence fixtures as the
candidate. Build the two workers in separate Cargo target directories.
Run both [binary orders](separators.md), three process pairs per order,
four blocks and 5 ms. Use native_report.py with the reference worker
as the explicit baseline. Numbers below are cost-weighted percentage
changes per document (CPU / wall). The synthetic rules measure the
cost of each mechanism. They give no estimate of its prevalence.

```bash
cells=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium,zh-long,en-long}-{raw-only,normalized}-{one-counted-edge,counted-edges,mixed-edges}/{is_match,match_ids_into})
```

The first dictionary has one guarded counter among ordinary conjunctions
and vetoes. The second has a bounded whole-word count in every rule.
The third mixes guarded lower and upper bounds, conjunctions and direct
winners. An upper bound of one vetoes a rule on the second occurrence.

## Competing layouts

One layout uses the existing threshold slots for all guarded facts,
including presence at threshold one. Each guarded spelling has four
u64 masks of allowed counter updates. This can exhaust the 64 slots
even when only one fact has a threshold above one.

The other layout uses one ordinary row per unguarded spelling and
four rows per guarded spelling. Each occurrence selects exactly one
row. Its direct bits and counter mask include unconditional and eligible
guarded subscribers. Each distinct fact still owns just one counter,
including when two alternatives match the same spelling and span.

In the 144-cell first trial, the row layout compared to 2bcc46f8 gave

| Shape | is_match | match_ids_into |
| --- | --- | --- |
| one-counted-edge | -16.0 / -16.3 | -17.1 / -17.3 |
| counted-edges | -36.7 / -36.3 | -37.8 / -37.9 |
| mixed-edges | -2.3 / -2.9 | -23.0 / -21.7 |

Compared directly against the row layout on the 36 held-out ID cases,
the mask layout saved 7.5% and 9.4% CPU on long one-counted-edge and
mixed-edges inputs. Short messages cost 2.0–2.7% more in all three
groups. Counted-edges paragraphs cost 13.5% more. On normalized
English paragraphs with that shape, simulated instructions per
document fell from 17,143 to 11,306 with rows and to 13,932 with masks.
Keep the row design for coverage and short-query costs.

## Settled classes

On full blocks, reuse the spelling completion word with the expanded
row ID. Replaying higher IDs remains correct because reached thresholds
are no longer live. Never skip a different class of the same spelling
based on an earlier occurrence. Reserve exactly the expanded number of
rows, retaining the existing posting budget. Joined views continue to
check their own neighbors.

Comparing with the first row variant on both partitions (72 ID cells)
gave the following CPU changes.

| Shape | Short | Paragraph | Long |
| --- | --- | --- | --- |
| one-counted-edge | +0.5% | +0.5% | -11.3% |
| counted-edges | +0.4% | +1.4% | -3.0% |
| mixed-edges | -0.2% | +1.3% | -8.9% |

## Witness dispatch

On held-out raw Chinese short messages with bounded whole-word counts,
the first row prototype raised Boolean CPU 8.5% in both orders. Even a
negative result required a scratch reset, a joined-plan probe and a
traversal of all eight blocks. When every rule has a veto and a packed
table is available, read only the populated words of the completed proof
and return directly from the witness query.

On this cell, a direct witness prototype reduced CPU by 15.9% and
12.1% relative to the row prototype. Development instructions changed
from 981 in the original evaluator to 986 with rows and 830 with
direct dispatch. A separate iterator for all IDs had inconsistent
effects on unrelated queries. Keep the existing block loop there.

## Final controls

The final workers were built in separate targets. The reference
executable SHA-256 prefix was `46e53fbe22f856d4`, the candidate
`e048ab923a1a420a`. Both used the same corrected fixtures. Use
`{links,wide-65,normalized-one-guard,raw-only-mixed,one-triple}`
instead of the scope and shape in the holdout selectors to exercise
60 controls.

The wide-65 control changed -2.7% CPU for Boolean queries and +0.2%
for IDs. Raw-only-mixed ID CPU / wall rose 4.5% / 4.8%. Simulated
instructions rose by two per message or paragraph, and by 17–18 per
long document (under 0.02% for the two long controls). Retain this
timing regression in future controls. On raw Chinese short messages
with bounded word counts the held-out Boolean instruction count
fell from 959 to 815.

With both views, the three counted boundary shapes, all six held-out
corpora and the following three APIs (108 cells), the final changes
against 2bcc46f8 were

| API | Short | Paragraph | Long | Total |
| --- | --- | --- | --- | --- |
| is_match | -9.6 / -10.1 | -34.7 / -37.1 | -28.9 / -29.1 | -29.0 / -29.4 |
| match_ids_into | -15.6 / -16.9 | -39.9 / -43.1 | -30.7 / -31.2 | -31.1 / -31.7 |
| batch_match_ids | -11.1 / -11.9 | -38.5 / -43.5 | -28.8 / -29.4 | -29.3 / -30.2 |

The raw Chinese short bounded Boolean case improved 5.4% and 5.9%
CPU in the two orders. Other jobs shared this virtual host, so treat
differences between the two clocks cautiously.
