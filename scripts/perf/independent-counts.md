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

## Dispatch placement

Hold the binaries and cases fixed within each comparison. For the
control panel, the baseline has no independent packed table. First
try an inline wrapper around the initial plan check. Disassembly on
this build still showed a call before checking the input plan.
Instead make the decision once in search, after other complete
proofs have had a chance to return. This also lets IDs and existence
use the same view preparation and dispatch.

For the eight short holdout ID controls the delayed check brought
simulated instructions back close to baseline. The shared counter
visitor could still carry its entire counter array by value. Borrow
the array from the caller to avoid copying 288-byte closures when
entering the buffered block scanner. The scalar walk does not take this
block path. Do not attribute a scalar timing change to the copy.

| Holdout mixed-scope short | Initial table | Inline wrapper | Delayed | Delayed with borrowed counts |
| --- | ---: | ---: | ---: | ---: |
| Boolean CPU | +2.5% | +1.8% | −1.3% | −0.8% |
| IDs CPU | +3.1% | +3.4% | −1.2% | −0.5% |

On zh-medium one-triple and links, the reference used about 3842
and 3505 instructions per ID query. The borrowed version used 3833
and 3505. CPU changed by −0.8% and about +16% respectively. The
initial table had raised one-triple by 20.7%. These timings moved
substantially across builds despite nearly unchanged scalar work.
Keep both fixtures as diagnostics.

The delayed placement with borrowed counters retained reductions on
the 96-cell independent holdout. Boolean CPU / elapsed cost changed
by −26.3% / −28.0%, ID cost by −25.5% / −26.8%. Short inputs alone
changed by −7.8% / −8.5% and −6.2% / −5.5% respectively. The separate
48-cell dual-scope control showed −2.4% / +3.3% and −0.2% / +7.0%.
The observed wall/CPU p90 exceeded 1.4 in both orders of that control.
For the eight short ID controls, the mean instruction change per
document was +33.7 with the original dispatch, +34.7 with the
inline wrapper and −0.8 with either delayed variant.

## Settled spellings and packed rows

From 83655685 compare three choices with both evidence partitions,
zh-long and en-long, raw-only and normalized, each of one-triple,
all-range and bounded, using is_match. Keep the same sampling flags.
These 24 selectors vary repetition and veto coverage.

* Rechecking all veto fields after every occurrence lowered English
  CPU but raised Chinese CPU. Checking only after 64 more occurrences
  still raised Chinese CPU by 7.8% and 7.3% in the two partitions.
  English CPU fell 9.4% and 15.1% in that paired rerun.
* Instead, once a spelling has supplied its direct fields and no
  subscriber has a live count, cache that spelling for this document.
  A single word covers the first 64 ordinals. Higher ordinals can
  replay safely. The rule fields only accumulate bits and satisfied
  thresholds no longer advance. Apply this to full blocks of an
  already prepared independent view. Chinese CPU fell 2.1% and 2.4%,
  English CPU fell 14.0% and 13.5%. The two alternatives were rerun
  serially on one CPU after overlapping jobs affected the first run.

A separate 36-cell comparison used both partitions of zh-short,
zh-medium and zh-long with one-triple, all-range and wide-65 for
Boolean and ID queries. Replacing the scalar retry offset with a
simple retry flag raised medium CPU by 8.0% and 7.2%. Keep the
existing offset-aware scanner.

For batch IDs, the existing aligned collector already has every
occurrence for each eligible row. Feed these directly into the same
counter proof with fresh state per row. Never apply the joined raw
case check to a standalone uppercase spelling. Keep fallback rows
and positional queries unchanged. Compared with 83655685 on the
96-cell independent batch holdout, ID CPU dropped 9.0% for short
inputs and 36.5% for paragraphs. Long inputs were flat. Batch Boolean
cost changed less than 1% in each length group.

## Combined holdout against 54be7c61

Both orders used 96 cells per panel, covering raw and normalized views,
one-triple, all-range, bounded and one-guard across six held-out corpora.
Each entry is a cost-weighted percent change in CPU / wall time. The
combined change includes the earlier standalone counting work.

| API | Short | Paragraph | Long | All |
| --- | --- | --- | --- | --- |
| is_match | -8.2 / -8.3 | -36.4 / -36.5 | -30.2 / -30.3 | -30.3 / -30.5 |
| match_ids_into | -4.3 / -4.5 | -36.8 / -39.0 | -32.1 / -33.8 | -32.2 / -33.9 |
| batch_is_match | -9.4 / -10.6 | -33.0 / -33.4 | -28.8 / -29.9 | -28.9 / -30.0 |
| batch_match_ids | -8.7 / -8.6 | -37.5 / -38.6 | -27.9 / -28.9 | -28.4 / -29.4 |

## Boundary subscribers in one view

Compare against 1b793e83 with the one-guard subset in both partitions.
A single guarded subscription previously sent the whole dictionary
through the general evaluator. Reuse the existing four boundary classes
on a prepared view. Only spellings with guarded subscribers consult
their neighbors. A later occurrence can have a different class.
Do not use the unguarded scalar index or the aligned local mask shortcut
for these rules.

In 48 cells, Boolean CPU / wall changed -28.6% / -30.7% and ID cost
changed -30.8% / -32.3%. Held-out CPU alone changed -29.0% and
-31.4%. The earlier prototype had smaller gains (-26.3% and -28.1%
across both partitions). This panel has one guarded rule and a veto
on every rule. It does not establish performance for mixed witnesses.

Held-out controls used one-guard with find_all_into and batch_match_ids,
plus normalized-links with is_match and match_ids_into. Position CPU
changed +0.8%, batch ID CPU -29.9%, unguarded CPU -0.1% and -0.6%.
Wall time on the unguarded Boolean control rose 10.7% while compilation
was running concurrently. Treat exact timing magnitudes as uncertain.
