# Matcher architecture validation

The reference is `perf/kernel-simd` at 3cf5cc03ca46d03e80237b9e5f40a98488a2fc01.
The tag's parent is the research branch snapshot. The final engine is 33b3cfaa4e88e2ba78afaef8c5db3bd94f3b91d3.
This tag holds evidence separately so checking out the research branch does
not install experiment data.

## Decision

Retain the compiler, shared facts and existing scan backends. Make each
query pay for its requested result. These changes have no public API or
target-feature changes. The net Rust library change is 69 lines across 16
files. No new unsafe blocks or CPU-specific dispatch were needed.

* Batch refills reset the DFA state. Window probes verify in order without
  materializing a lane mask. The compiler scatters entries into buckets
  using counts it already has, avoiding a sort. The shifted hash multiplier
  discards the fourth byte before selecting a bucket.
* Locally anchored expressions can avoid building a second subscription
  table. The position path iterates active terms. Joined and shared rules
  retain the general evaluator.
* ASCII deletion and Unicode mapping use generated key coverage. Context
  policies still run on potential keys. An empty transformation borrows
  the source at the common boundary.
* A view that preserves source offsets can resolve the first result
  directly in the index. When eligible, that search and exhaustive
  collection share ordered multi-lane traversal. The first accepting
  state retains the live prefixes needed to settle the earliest start.
  Views with shifted offsets still require projection.
* When every group shares one nonzero normalization test, compile both
  answers using the existing dictionaries. A negative result also holds
  for prefixes. A positive outcome keeps the ordinary transformations.
  A pre-existing plan that removes scanners takes precedence. The new
  shared probe is bypassed from 4 KiB, since a complete set of IDs can
  sometimes be established in the first 64 bytes.

## Results against 3cf5cc0

Each percentage below is relative to the reference, rounded to two
decimal places. CPU and rate are geometric means across the primary
serial and batch cells together. The median uses those same cells. Ir
is shown separately by mode. Lower cost and higher rate are favorable.

| Workload | Cells | CPU / doc | Median CPU | Docs / s | Serial Ir | Batch Ir |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Corpus, development | 168 | −7.86% | −3.63% | +8.41% | −6.95% | −6.57% |
| Corpus, held | 168 | −6.86% | −2.89% | +7.52% | −6.37% | −6.16% |
| Generated, development | 192 | −7.19% | −3.84% | +7.78% | −5.70% | −5.99% |
| Generated, held | 192 | −7.01% | −4.37% | +7.58% | −5.75% | −5.87% |

317 of 720 cells saved more than 5% CPU. Nine cost more than 5%.
The other 394 fall between these cutoffs. This is a descriptive threshold,
not a significance test. Only 14 of 17,280 timed samples took over twice
as much wall time as CPU time in the final run. As a sensitivity test we
removed the mixed-script 2,048-entry corpus cases, all mixed generated
cases and every earliest-range API. The remaining 108 cells per group
saved 2.89%, 2.49%, 4.86% and 4.85% CPU respectively.

Other workloads have smaller changes. The separate 100-cell multi-view
panel saved 1.24% Ir with a median of zero. Across the historical census
of 1,251 development API rows including aliases, the median Ir change was
−0.11%. Two of those rows rose over 5%. In fanout-specialized-hit-256
find_all, 1,368 of the extra 1,370 Ir/document came from libc. In the
32,768 sparse mixed batch ID case the extra work was partly in libc and
partly in search. Targeted CPU-time changes for these two cases were
+1.90% and −5.41%. The repeated-symbol late-hit stress case used 3.38%
more CPU in that same probe. We did not add an input-specific branch.

The shared check removed a slowdown in the earlier df00299 candidate.
For han-fold-2048/match_ids_into, the longer paired comparison with
3cf5cc0 changed from +7.43% to −8.12% CPU. This applies to dictionaries
that qualify for the common predicate. The development corpus contained
no repeated probes. See the [counter experiment](experiments/rechecks/).

### Construction and storage

`memory.tsv` covers 149 builds, each in a separate process. The largest
increase in retained allocator bytes was 208. The 2,048-entry Han fold
case added two allocations with no change in peak requested bytes.
Temporary window bucketing can require an extra entry per word. Across
the measured builds the largest peak increase was 31,223 bytes.
For 32,768 sparse mixed rules, peak extra bytes fell from 17,835,228 to
16,131,196 and retained bytes from 11,389,631 to 9,947,727. The allocator
does not measure process RSS or static tables. The four mixed builds
averaged −8.92% Ir. Native build times include destruction.

## How to read the results

`work.txt` reports fixed-work Callgrind instruction counts across 11 runs.
`native/sensitivity.tsv` reports timing on the pinned corpus and generated
workloads. The geometric mean gives each case and each primary contract
one vote within a group. Existence, earliest range, all IDs and all ranges
are the four contracts. The serial collector uses reusable outputs.
Arbitrary witnesses and allocating aliases remain in the audit and tails.
Builds, single-document and batch APIs have separate rows in
`native/summary.tsv` and `work.txt`. There is no assumed customer traffic mix.

The pinned corpora have 21 cases per split. The generated suite has 24
cases per seed, with ASCII, Han, Cyrillic and mixed scripts, literal,
folded and compound rules, dictionary sizes 32 and 2,048, and 24 documents
per case. Three lengths cross no injection, early, late and repeated
injections. Incidental hits are allowed. The second seed changes both
dictionary and text. Both seeds share a generator. The held splits were
also run on an earlier candidate and are reused validation. The repeated
meal and hotel panel controls are separated from new inputs.

The final timing pass covers 720 primary query cells. Each cell uses two
warmed Linux workers pinned to CPU 4 and equal passes, with alternating
ABBA and BAAB blocks. The reported cost is the median of within-block CPU
ratios. A query unit is a document including each row in a batch. A timed
build includes dropping the result. Worker CPU time includes pipe work.
Rust elapsed time covers only the inner loop. The final report also gives
absolute CPU nanoseconds per unit and p90 of elapsed time over CPU for
individual samples. No observations were dropped.

The two final lists ran in sequence with six blocks targeting 12 ms per
sample. In an earlier df00299 run two lists ran concurrently on separate
CPUs with other tests on the remaining CPUs. Elapsed time exceeded twice
the CPU time in 1,844 of 20,160 samples. Running the lists in sequence
reduced this to 35 of 17,280 on the same engine. See `native/ordered/`
for the two runs on that intermediate commit. Two rounds of 12 A/A controls
give an indication of noise. Small effects on individual cells are
uncertain. The 20 risk cases and targeted follow-ups do not contribute
extra votes. The follow-ups include the historical watch list and all
final primary CPU regressions over 5%. None of the nine initially above
5% was still above 5% in the longer comparison. Among all 62 follow-ups,
cyrillic-literal-2048/find_all_into rose 6.38% while winning four out of
ten blocks. This is unresolved variability. All original observations
remain in the primary totals.

### Why instruction counts alone would have picked the wrong scan

On `varied/mixed-fold-2048/find`, f7c98b4 executed 14.91% fewer simulated
instructions and reduced modeled branch mispredictions. Native CPU time
rose 13.12% in the first broad run and 5.67% in the longer risk run.
The input had shifted from multiple independent cursors onto a dependent
DFA state chain. Restoring ordered lanes used slightly more instructions
than that candidate but took 25.30% less CPU time in the direct paired
comparison. The final engine saved 16.46% CPU in the risk run against 3cf5cc0.
The opposite example is `han-literal-32/find`. Ir rose 11.99% and 12.23%
across the two seeds while CPU fell 59.54% and 58.33% on 33b3cfa.
This is consistent with overlapping independent lookups. There are no
hardware cycle or stall counts to identify the precise mechanism.

The host exposed AMD EPYC 9V74 x86-64 under virtualization, with a four
CPU quota. Linux perf events were unavailable. Binaries use Rust 1.101.0
(4fe83d837), LLVM 23.1.8 and the locked bench profile. Callgrind 3.24.0
provides deterministic instruction attribution plus a separate cache and
branch simulation on 218 windows. See `cost-model/README.md` for a
register-only bit-test that even generated simulated data references.
Neither a uniform cycle price per instruction nor a sum of estimated
penalties is used. AArch64 and WASM results verify semantics only.

## Historical checks and alternatives

The two earlier validation tags have parents 5ace3b2 and 3cf5cc0. We
verified all 78 saved files of the latter against its tagged tree. On the
archived binaries all 125 panel instruction counts repeated exactly. The
273 corpus rows had the same proofs and at most 0.00191% Ir drift. The
older comparison shows strong panel wins and much smaller, uneven savings
across the standard suite. The prior serial alternative lost 33 of 35 paired
samples in five tested workloads. This supports retaining the existing
multi-lane mechanism. The evidence does not establish that every historical
optimization is necessary. No conclusions depend on the lost 7426256
object. See `experiments/luna-evidence.tsv`.

The [experiment index](experiments/README.md) explains the prototype
names and costs. We rejected a shorter deduplication loop, extra queues,
a separate unordered ID traversal and a version of the shared predicate
that could cause a third scan. Saved profiles show self instructions per
unit. Inlining can change symbols. Review aggregate changes before
attributing them to any one function. The executable hashes identify the
binaries used here. Toolchain or path differences can change those hashes.

## Correctness

The [test census](checks/results.tsv) lists passing and ignored tests
per configuration. The workspace run passed 402 tests. The extended
differential is normally ignored and passed separately on the host
(205,738 cases). Cross builds used QEMU for AArch64 and both scalar
and SIMD128 WASI. The same slow test remains excluded in those runs.
Formatting and workspace Clippy across all targets and features with
warnings denied passed.

* All 1,427 standard benchmark proofs matched. The development and
  held fingerprints agreed. A separate scalar implementation checked
  all 125 panel cells on each of the normal, reversed and held runs
  (6,400 rule/document pairs per run).
* Three seeds exercised 47,000 expression dictionaries × 28 documents.
  Additional checks compared 90,000 mixed-rule cases with independent
  single-rule queries and 82,500 literal cases with direct substring
  search, including batch results.
* A public API probe compared the digest stream for 36,000 documents
  and all diagnostics byte for byte against the reference. The included
  audit script builds the probe as a Rust example for portability.

## Reproduction

Use a full clone with the archive tag checked out. Run from the repository
root. The first commands verify the saved counts, fingerprints, trial order,
timing units and paired ratios without executing the matcher.

```sh
python3 validation/report.py --tails
python3 validation/native/analyze.py controls main held controls-repeat risks tails
python3 -B validation/native/sensitivity.py
python3 validation/checks/reference.py validation/raw/final/held/ir.tsv --holdout
(cd validation/experiments/rechecks && python3 summarize-mask.py)
```

For a full rebuild install a compatible Rust toolchain, Python 3.10+ and
Valgrind with Callgrind. On Linux set `NATIVE=1` to rerun paired workers.
The build script prepares the pinned inputs if necessary. Use
`MATCHER_BENCH_DATA` to select an existing prepared directory.
The detached worktrees build both engines with the same benchmark sources.
The temporary output directory printed by the script keeps the raw traces
needed for function attribution.

```sh
NATIVE=1 bash validation/reproduce.sh
bash validation/checks/replay.sh
bash validation/checks/audit.sh
```

The timing runs compare completed work per document in warmed loops.
They do not estimate cold-start latency, service tail latency or speed on
other CPU models. No benchmark frequency is a production traffic estimate.
