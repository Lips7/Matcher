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

## Long witness tails

Keep the four-way main loop. On exhaustion, if two remaining witness scans
each have at least one block unread, advance those two states together up
to the first matching transition or shorter row end. Leave any matching
transition to the regular drain. The pair neither reorders bytes nor
changes which matching pattern is returned. It uses no extra allocation.

The first pair implementation (`duo`) passed the witness checks, yet a
separate control showed 5.7–6.2% slower first positions on English 4K and
16K. The scalar `find` control also slowed despite unchanged scalar source.
The position-only build did not reproduce it. Keeping the pair helper out
of line removed the repeatable slowdown on this machine. See
`duo-repeat-*.pair`, `duo-scalar-find.pair`, `position-controls-*.pair` and
`isolated-devcheck-*.pair`. The mechanism behind this code generation
sensitivity is unconfirmed.

### Rejected alternatives

Whole-batch fallback for all-long rows improved English 1K but hurt 4K by
60%. Even preserving EarlyIndex dispatch tripled time on uniform long rows
matching at the start. Switching to independent blocks as soon as the four
lanes could no longer refill still regressed 4K by 43%. A 64-byte sequential
probe before the switch kept early exits cheap, but the gain on dev did
not generalize. The four-window tail lost 7–9% on the held-out 128 and 1K
English sets in all six blocks (`inline-confirm-*.pair`). Carrying the partial
DFA state instead of replaying the overlap improved all eight rotations of
dev 128 and 1K, yet still lost 7% on held-out 128 (`rotations.tsv`,
`carry-validate-batch_is_match.pair`). Removed both implementations.
The holdout served as a rejection gate and was reused for verification.
It is no longer an unseen estimate of generalization.

- See `long-is_match.tsv`, `dispatch-is_match.tsv`, `tail-is_match.tsv`,
  `tail+delay-is_match.tsv` and `candidate-tail-*.pair`. The latter six-block
  runs cut English 128 and 1K witness time by 54% and 60% respectively.
  At 4K, 16K and 32K, early hits and full misses, signs were inconsistent.
- Tried two and eight lanes with explicit unrolling after generic loops
  proved slower (`unroll.tsv`, columns case, query, four-lane ns/doc, two-
  and eight-lane time deltas in percent). Two lanes helped tiny varied rows
  but cost 40–65% across the three measured mixed short and medium queries.
  Eight lanes improved the long outlier witness by 12% but slowed mixed
  witness queries by 24–25%. Keep four lanes.
- English and mixed long ID regressions from the previous batch rewrite
  did not recur in the first six-block comparison (`final-long-*.pair`).
- Extending ordered lanes to long rows reduced `batch_find` time at English
  1K but regressed 128 and 32K by 25–28% and long misses by 12.5%
  (`longfind.tsv`). Keep scalar position search for long documents.

## Python boundary

Built separate ARM64 CPython 3.15 wheels with the same interpreter and
`maturin build --release --locked` (local scripts `pywheel`, `pybench.py`).
Six alternating ABBA/BAAB blocks use a fresh Python process per wheel
and validate every result against single calls before timing. The first
candidate regressed long English `batch_find` by 3.1%, confirmed at 2.6%
with longer samples. The position-only wheel was within 0.7%. Moving the
scalar fallback to its original caller still cost 2.1%. Inlining the shared
window scan and passing the already known overlap recovered parity (+0.1%,
`long-inline.tsv`). That four-window variant was subsequently rejected.
The final candidate is labeled `minimum` in the raw data.

The temporary diagnostic wheel measured input conversion alone, then
conversion plus native work with discarded outputs, then the whole call.
Differences include destruction and timing noise. In `py-components.tsv`,
dense eight-hit `batch_find_all` took about 288 ns/doc, split roughly into
8.5 for input, 108 for Rust and 171 for result conversion. On mixed short
rows the corresponding values were 8.7, 72 and 21. An explicit PyList
prototype did not help dense spans and regressed long spans in screening.
PyO3 0.30.1 rejected combining a freelist with the current class declaration
at macro expansion. Kept the existing class, GIL policy and result types.

## Checking variation across processes

The out-of-line pair helper alone (`isolated`) still showed a second, much
slower mode in mixed first positions. The 12 ms medium holdout run even
gave a +26.8% median. Individual processes were internally consistent.
In `ablate-dist.tsv`, 5 of 48 candidate processes took 898–925 ns/doc,
versus none of 48 position-only processes and none of 24 baseline processes
above 400 ns/doc. Do not discard these as transient load.

Moving just the lookahead out of line cost 323 ns/doc on average, slower
than the original scalar loop. Keeping the whole earliest-position scan
out of line instead gave 202–225 ns/doc over 72 fresh processes
(`boundary-dist.tsv`). That version cost 7.7–7.9% across all four single-row
exhaustive methods on mixed short dev (`boundary-build.pair`). The
position-only build did not reproduce it (`variants-final.tsv`).

Kept only the pair helper out of line and used `zip` to traverse the common
prefix of both unread slices. Across 96 more fresh processes, the median
was 217 ns/doc and the slowest was 248 (`validate-dist.tsv`). Six-block
single-row ID controls changed +0.5% on dev and -0.1% on holdout. All spans
on dev changed +1.1% with mixed signs. See `zipped-scalar-*.pair`. Recheck
after compiler or scan changes. The microarchitectural cause is unknown.

## Underfilled batches

The `zipped` prototype regressed `split-boundary-8` first positions by
8.0% across six blocks. Just three of the eight rows were short enough to
enter the four-way scan. All three drained serially, bypassing scalar
optimizations. The same fixture improved at 32 rows and above.
Requiring four nonempty short rows for every short-only scan (`fill`)
cost 7–8% for scalar mixed `is_match` on dev and holdout
(`fill-scalar-is_match.pair`). Keeping dispatch out of line removed that
consistent regression but slowed Chinese prefix first positions by 2–4%
(`dispatch-zh-batch_find.pair`).

Require a full group only for first positions. Exhaustive scans can collect
even a single short row. Witness scans still admit long rows and retain
the Split all-long fallback. The minimum is a compile-time parameter.
Checking stops at the required number of nonempty short rows.
`minimum-zh-batch_find.pair` gave -0.3% for Split at the eight-row boundary
and 0.0% and +0.6% for Chinese short at 128 and 4K. Chinese 32K any ID
changed by -0.4%. None exceeded the repeat gap in all six blocks.
Mixed short dev single methods ranged from -0.5% to +0.4%
(`minimum-all.pair`).

## Acceptance

The old engine and the final engine use identical benchmark sources. Build
each with `just bench-batch --tier quick short-hit-32` and preserve the suite
binary printed by the runner before changing the engine. For the old engine,
use `e9c8e22` with the final `matcher_rs/benches` tree. The local binaries
are `target/batch-lab/{base,minimum}`. Local scripts `minimum-start` and
`confirm-final minimum` cover the full synthetic suite, dev and holdout
in ABBA order with `--large`, and six standard paired blocks per control.
To reproduce a paired measurement, run
`just bench-pair target/batch-lab/base target/batch-lab/minimum --tier standard --query batch_find corpus-holdout/mixed-medium-literal-2048`.
Use the same command with `batch_find_any` and
`corpus-holdout/en-long-literal-1024` for long witnesses. Each
`minimum-confirm-*.pair` records all six deltas and the median same-build
repeat gap. The new times below use median baseline plus median absolute
change. Percentages are medians of the paired percentages.
The complete corpus sweep has 598 comparable rows including build and
single-query controls. Each partition has 23 dictionaries × five batch
methods. Selection of controls also includes adverse screening results.

Representative standard runs, ns/doc. Negative deltas mean less time.
Throughput in millions of documents per second is 1,000 divided by ns/doc.

| Held-out workload | API | Old | New | Time | New M docs/s |
|---|---|---:|---:|---:|---:|
| Mixed short 2K | batch_find | 95.32 | 65.68 | -31.2% | 15.23 |
| Mixed medium 2K | batch_find | 303.64 | 212.26 | -30.1% | 4.71 |
| English long 1K | batch_is_match | 104.04 | 89.77 | -13.7% | 11.14 |
| English long 1K | batch_find_any | 105.98 | 91.09 | -14.2% | 10.98 |
| English long 1K | batch_match_ids | 4,426.99 | 4,441.40 | +0.3% | 0.23 |
| English long 1K | batch_find_all | 4,620.68 | 4,602.32 | -0.4% | 0.22 |

All six blocks improved beyond the repeat gap on each mixed short and
medium first-position case. Dev time dropped 28.3% and 29.1%, respectively.
In 96 fresh processes, the medium holdout median was 213 ns/doc and the
slowest took 333 ns/doc (`minimum-dist.tsv`). English long holdout at
128, 1K and 4K improved in every block for both witness methods. Median
reductions ranged from 9.8% to 14.2%. At 16K, the two were 1.7% and 1.9% slower
with inconclusive comparisons. Long first-position controls at 4K dev and
32K holdout changed by -1.2% and +2.2%, also inconclusive.

### Python and memory

`matcher_py/.venv/bin/python target/batch-lab/pybench.py minimum` produced
`py-minimum.tsv`. Six alternating blocks of separate wheel processes gave
the following mean ns/doc and median paired time changes.

| Input | API | Old | New | Time |
|---|---|---:|---:|---:|
| Mixed short, 256 rows | batch_find | 109.2 | 78.0 | -28.9% |
| Mixed medium, 64 rows | batch_find | 315.0 | 221.7 | -29.3% |
| English long, 8 rows | batch_is_match | 247.8 | 234.3 | -5.2% |
| English long, 8 rows | batch_find_any | 252.9 | 239.0 | -5.6% |
| English long, 8 rows | batch_find | 414.0 | 416.7 | +0.2% |

In a separate focused run (`long-minimum.tsv`), Python first positions
changed by -27.3%, -31.5% and -0.2% on short, medium and long inputs.
The long-input change ranged from -2.1% to +1.4% across blocks.

`just profile-memory corpus-dev/mixed-short-literal-2048 batch_find` is one
of 30 comparisons. First and reuse allocation counts, additional peak bytes
and net bytes matched exactly across six workloads and five methods
(`ref-memory.txt`, `minimum-memory.txt`). For mixed short, the allocation
counts and peaks were 1/256 B (boolean), 1/2,048 B (any ID), 1/8,192 B
(first span), 50/6,928 B (IDs) and 50/10,848 B (all spans), with zero net
bytes after dropping outputs. The bench executable grew by 16,752 bytes
and the compressed wheel by 708 bytes.

### Adverse controls and decision

Treat the 1 ms corpus sweep (`minimum-runs/accept.tsv`) as a screen.
Chinese 32K first positions initially looked 96% slower with a 95% repeat
gap. Six standard blocks gave -0.8% with a 6.5% repeat gap. The 131K
holdout control gave -0.2%. English 4K scalar `find` changed by 0.0%
on dev and +0.6% on holdout. Mixed short dev build time changed by
+0.4% and +2.3% in two runs, both inconclusive. Compilation is unchanged.

The clearest adverse signal in the paired runs was English 16K dev
`batch_find_any` at +4.7% (+0.56 ns/doc) with a 1.5% repeat gap.
Isolating that query with `--sample-ms 15` gave +1.0% with a 4.6% gap.
English 32K dev gave +2.7% and +4.7%, with gaps of 3.6% and 5.1%.
There may be a small cost on very early hits. No reliable gain at these
sizes. See `minimum-en-long-literal-*.pair` and `minimum-isolated16-*.pair`.

English 1K dev and mixed long dev IDs changed by +1.7% and -0.8%.
At Chinese 32K, ID and all-span changes were +2.5% and +2.9%, within
repeat gaps of 3.1% and 5.5%. No consistent gain for exhaustive methods.
Other controls include `minimum-adverse-*.pair` and `minimum-zh*.pair`.

The benchmark gains justify bounded first-position scans and paired
witness tails. Stop here. The remaining measured costs are mostly scanning
and creating requested results. Wider loops, new dispatch paths and changes
to Python output creation did not survive the controls.

### Correctness

All 645 synthetic proof rows matched the old engine. All 598 corpus rows
agreed across the four runs. A fixed-seed wheel comparison checked 9,888
rows against single calls, including empty batches, 7/8/9 rows, UTF-8,
block boundaries, transforms and compound rules. It checked witnesses
against the valid IDs, ordered first positions against the minimum span,
and sorted all IDs and spans before comparing digests across wheels.
See `differential.py`, `differential-base.txt` and `differential-minimum.txt`.

Final checks passed with `cargo fmt --all -- --check`,
`cargo test --locked -p matcher_rs` (322 tests), the same command with
`--all-features` (330 tests), `cargo clippy --locked --workspace --all-features --all-targets -- -D warnings`,
`just check-corpus` and `just test-bindings`. The installed release wheel
also passed 97 Python tests. Local logs are in `target/batch-lab/`, including
`minimum-gates.log`, `wheel-test.log` and `bindings.log`.
