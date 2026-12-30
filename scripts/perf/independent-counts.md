# Independent counted views

Use the engine and profile fixtures at 54be7c61. The [witness
experiment](witness-costs.md) focused on joint dictionaries. Here
each matcher has one pipeline. Keep the same words, partners, vetoes
and document groups and vary only the scope and shape.

```bash
cells=(evidence/{zh-short,bank-short,zh-medium,en-medium,en-long,zh-long}-{normalized,raw-only}-{one-triple,all-range,bounded,one-guard}/{is_match,match_ids_into})
```

Repeat with evidence-holdout. Use [paired orders](separators.md),
three process pairs per order, four blocks and 5 ms. Each partition
contains 96 cells. For each API and shape use equal document frequency
across the twelve scope and document combinations. Long articles
contribute a large part of that cost. Compare both clocks, with
negative percentages denoting a reduction in cost.

## Occurrence IDs

The baseline obtains positions and checks guards for every counted
expression. For an unguarded ID or Boolean query, deliver every
occurrence through group_ids, preserving multiplicity and using the
existing saturation, count and nomination logic. Keep the original
path for guards and deferred vetoes. This trial leaves the existing
presence flag in place. The integrated version derives it from
unguarded and uncounted so the properties cannot diverge.

| Shape | Boolean CPU dev / held | IDs CPU dev / held |
| --- | ---: | ---: |
| one-triple | −10.4% / −10.9% | −10.7% / −11.3% |
| all-range | −12.6% / −12.8% | −12.4% / −11.4% |
| bounded | −10.8% / −10.1% | −10.6% / −11.4% |
| one-guard | +0.1% / +0.2% | 0.0% / −0.4% |

Across these shapes, holdout CPU and wall cost dropped by 8.5% and
8.5% for Boolean queries and 8.8% and 8.8% for IDs. In the next trial
reuse the packed threshold proof after preparing the single view.
The independent index has its own pattern numbering. Raw keys in an
identity view are exact even when uppercase.

## Single-view packed counts

Use a dedicated input plan for one raw or normalized group. Count
thresholds against the prepared view. Each occurrence is exact in its
own scope, even an uppercase raw spelling. Reuse the existing rule
blocks and threshold update code and discard the temporary sparse
delivery lists. The single-view table does not enter joined batch
verification. For existence, the first ready field gives a witness.
Complete ID queries enumerate all ready fields. Position queries
retain their original path.

Keep guards, early positive witnesses, the deferred single veto and
existing anchors or local masks on their own plans. The packed limits
remain 128 rules, three positive conditions and 64 distinct counted
facts. Cap the auxiliary table at 512K spellings, since alternatives
are unbounded by rule count. Each spelling uses a 64-byte row and
an 8-byte counted-fact mask in addition to per-threshold storage.

The integrated trial combines the occurrence-only path with packed
counts. Changes below are relative to the original 54be7c61 panel.
Do not add the earlier occurrence-only improvements to these values.
Each number pair is CPU / elapsed cost per document. The rerun binary
preceded a source cleanup that hoisted the pipeline eligibility check,
shared the existing posting cap constant and flattened an else-if.

| Length | Dev Boolean | Holdout Boolean | Dev IDs | Holdout IDs |
| --- | ---: | ---: | ---: | ---: |
| Short | −12.7 / −13.2% | −12.2 / −12.2% | −9.5 / −9.7% | −8.7 / −8.2% |
| Medium | −34.0 / −35.4% | −34.1 / −35.3% | −33.3 / −35.4% | −36.6 / −38.3% |
| Long | −25.0 / −27.2% | −24.9 / −26.7% | −23.3 / −24.0% | −25.5 / −27.4% |

Holdout one-guard changed by +0.4% CPU and +1.0% elapsed for Boolean
queries and −1.1% CPU and approximately zero elapsed for IDs.
Callgrind confirms the following development ID work per document
(five passes minus one, divided by four times the document count).
Result signatures matched on all nine cells.

| Input | Normalized one-triple | Raw all-range | Normalized one-guard |
| --- | ---: | ---: | ---: |
| zh-short | 1489 → 1103 | 996 → 781 | 1777 → 1813 |
| en-medium | 14240 → 8372 | 16281 → 8871 | 14443 → 14475 |
| en-long | 243927 → 169285 | 286238 → 166043 | 246360 → 246398 |

On the same holdout cells, batch_is_match changed by −21.4% CPU
and −22.4% elapsed. Batch ID cost changed by −22.0% and −21.7%.
For short inputs alone the corresponding CPU changes were −11.6%
and −4.5%.

Check transfer to dual-scope rules with the same six holdout sources,
links, mixed, one-triple and range-129. Across 24 cells per API,
Boolean CPU changed by −1.8% and IDs by −1.4%. Short inputs rose by
2.5% and 3.1%. For the eight short ID cells the compiled dispatch
added 25–54 instructions per document, even though no single-view
table was selected. Compare an inline gate and postponing the plan
check until after the existing joined shortcuts.
