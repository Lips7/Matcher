# Batch performance experiments

Baseline engine `e9c8e22`, Apple Silicon, Forge bench profile. Raw runs are local
under `target/batch-lab/`. Changes in time below use negative values for faster
execution. Each experiment compares the same input and output contract.
Diagnostic counters and memory instrumentation are excluded from timings.

## Baseline

- `just check-corpus` passed on the original engine. `just bench-scaling` now
  compares immediate consumption, collecting single calls into the same output
  type, and Batch. In `standard-scaling.tsv`, 512 documents, collect vs Batch
  in ns/doc for mixed short text was 82.61 vs 53.62 (exists), 84.34 vs 53.72
  (any), 106.70 vs 70.47 (IDs), 104.68 vs 72.00 (all spans) and 90.41 vs
  90.15 (first span). English long exists took 86.99 vs 101.22.
- `MATCHER_BENCH_SAMPLE_MS=1 just bench-batch --tier full` captured 595 rows
  including old-engine proofs in `reference.tsv`. Use `just bench-corpus`
  with dev filters for real inputs. A temporary counter build (`fixed-diag.txt`)
  confirmed that the varied ASCII and mixed synthetic cases use the direct DFA
  and Split joined DFA, respectively. A shared digit or CJK suffix in the
  preliminary fixtures prevented those paths and was removed.
- On mixed short dev, 256 rows supplied 21,422 bytes. Witness scans retired
  49 documents, traversing 18,696 interleaved bytes and 137 serial tail bytes.
  Exhaustive scans visited 57 matching states over 21,232 + 190 bytes.
  English long 1K retired all eight rows, but 1,300 of 1,612 visited bytes
  were serial tail work. Chinese 4K and 131K used the prefix index. Bank
  compound and normalized English used the general fallback.
- `just profile corpus-dev/mixed-short-literal-2048 batch_find 2` attributed
  55.6% self time to overlapping DFA search. Mixed long ID queries spent 59.6%
  in the single-document block scan. `just profile-memory` reported one
  allocation for each fixed-width result and 50 for either nested result
  on mixed short dev (49 matching rows). See `ref-memory.txt`.
- Next test single-document block scanning for long witnesses, then compare
  position-aware lanes and output collection separately.

## First positions and output collection

Two early-hit cases exposed regressions that the initial fixtures missed.
The extended old-engine run is `reference2.tsv` (645 rows). In particular,
continuing a joined DFA until another hit or the end of the row took 463
instead of 29 ns/doc on split-early-32. A later hit can win only by starting
earlier. After the first matching state we finish just that DFA state through
at most best_start + max_pattern_len - 1 bytes from the original start of the
document. Long documents and unsupported dictionaries retain scalar matching.

Six standard paired blocks (`position-dev-batch_find.pair`, via
`just bench-pair target/batch-lab/base target/batch-lab/position --tier standard --query batch_find corpus-dev/mixed-short-literal-2048 corpus-dev/mixed-medium-literal-2048`)
reduced time by 29.6% and 29.3%. Split early improved 35.6%. The long outlier,
transform, bank, Chinese prefix and long English controls were inconclusive.

Rejected separate experiments (screening runs in `target/batch-lab`):

- Forcing scalar calls cost 50% on mixed short witness queries and 172% on
  equal-length ASCII scans. One long outlier per eight rows instead favored
  scalar by 13%, even at fixed total bytes and hit count (`scalar-is_match.tsv`).
- Collecting directly into nested vectors changed mixed short IDs by +1.8%
  and all spans by +0.1% (`direct-*.tsv`). It did not remove row allocations.
- Seeding Seen directly on the first hit helped synthetic varied hits by
  about 3–5% but was inconsistent on real data. Dense 512-row ID scans
  made 1,029 allocations including just four bitmap allocations. Retaining
  four additional bitmaps per thread would save little (`seen-*.tsv`).
- Sharing one scratch borrow for general first positions saved about 4%
  on bank, with a similar or greater change in the opposite direction on
  other paths. Avoid a second general dispatch path (`scratch-find.tsv`).
- Next isolate the serial tail of witness scans. Keep short initial matches
  cheap even on very long documents.
