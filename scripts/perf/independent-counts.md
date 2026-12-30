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
