# Scalar evidence for expressions in a single view

A single normalized expression group may already have a scalar index
and subscription tables. Its position collector can process these
labels directly. For IDs and witnesses the general query can otherwise
prepare the view and then scan a byte index. Compare the two scans
using the [paired procedure](shared-alternatives.md), three pairs,
four 4 ms blocks in both executable orders. Use cost_mix without replay.

```bash
rows=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{mixed,mixed-range,mixed-edges,counted-edges,links-96,links-128,links-256,links}/{is_match,match_ids_into})
slices=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-{mixed-edges,links-128}/is_match evidence{,-holdout}/{zh-long,zh-sparse}-normalized-links-128/match_ids_into)
```

Mixed rules can have early witnesses. Their exhaustive IDs already
use the count table. Counted-edges lacks early witnesses. The small
links case uses local masks and the English dictionaries can fold
ASCII case in the DFA. Keep these controls separate from affected
queries. The wide links tests use three subscribers per spelling.

## First experiment

Baseline 42abead9. Reuse scan_normalized below the block cutoff for
general single-view IDs and witnesses. Clear partial nominations and
retry on the whole view at a projection barrier. Chinese short links-128
CPU fell 38.5% for is_match and 38.7% for IDs. Chinese medium rose 28.2%
and 29.3%. Mixed-edges is_match fell 41.6% on short inputs and rose
15.9% on medium inputs. Both groups fit below 384 bytes.

Use the [article fragment procedure](aligned-answers.md#where-to-stop)
to check whether this holds beyond concatenated commands. The following
changes are paired CPU percentages on links-128. Sparse uses the command
vocabulary on the same articles as technical.

| Bytes | Technical witness | Technical IDs | Sparse witness | Sparse IDs |
| ---: | ---: | ---: | ---: | ---: |
| 64 | -2.3 | -10.6 | -12.8 | -17.7 |
| 96 | -16.0 | -12.4 | -13.6 | -12.3 |
| 128 | -9.0 | -5.5 | -0.1 | +0.7 |
| 160 | +2.7 | +8.0 | +25.9 | +21.6 |
| 192 | +7.1 | +9.2 | +28.8 | +27.6 |
| 512 | +29.6 | +34.2 | +91.5 | +96.5 |
| 2048 | +60.7 | +53.9 | +158.9 | +166.5 |

The full-range scalar scan also revisits each subscriber on every
occurrence of a shared alternative. Preserve the existing saturation
logic and the selective byte path outside the first witness window.

## Reuse the position scanner

Baseline ec4fb935. At most one witness window (128 bytes), reuse
scan_folded on single normalized groups with targets and no local
anchor plan. Keep prefix counts across a projection using the same
overlap as positions. Repeated hits on a presence-only group, or
a group with fanout limits, use the existing retirement proof.
This can defer an early answer on the projected tail. Beyond the
window retain the ordinary expression path.

The rows panel gives the following paired CPU / elapsed changes
in percent, weighted by baseline cost per selector. Wide includes
links-96, links-128 and links-256. Mixed includes mixed, mixed-edges
and mixed-range. Run the additional panel separately.

```bash
extra=(evidence{,-holdout}/{zh-short,zh-medium,bank-short,en-medium}-normalized-{mixed,links-128,mixed-edges}/{find_any,batch_find_any,batch_is_match})
```

| Rows | is_match | match_ids_into |
| --- | ---: | ---: |
| Chinese short wide | -34.9/-34.4 | -33.9/-34.2 |
| Chinese short mixed | -35.5/-40.6 | +0.5/+2.3 |
| Chinese medium wide | +1.3/-1.0 | -1.1/+0.6 |
| Chinese medium mixed | -0.4/-2.3 | +0.1/-4.0 |
| Banking short all | +0.6/+1.3 | +0.2/+0.2 |
| English medium all | -1.3/-1.1 | -0.7/-0.6 |
| Entire panel | -2.7/-3.1 | -1.6/-1.8 |

On the extra panel Chinese short find_any, batch_find_any and
batch_is_match cost -36.7/-37.6, -35.8/-37.6 and -38.1/-41.9.
Across all four sources the changes were -2.8/-3.0, -5.2/-5.4
and -4.4/-5.0. Repeating the fragment tests with 5 ms blocks,
128-byte technical and sparse links-128 IDs changed -8.3/-11.5
and -6.9/-7.2. At 160 bytes they changed -0.2/+1.7 and +0.2/+0.2.

On holdout Chinese short and medium, compare the three mixed cases
and links-96/256 with Callgrind (five passes minus one, divided by
four times the number of rows). All 20 signatures agreed. Short
mixed is_match executed 34–36% fewer instructions with stable ID
counts. Short links-96 and links-256 IDs fell 34.0% and 18.6%.
The medium cases all stayed within 2.1%.
