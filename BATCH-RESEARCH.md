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
