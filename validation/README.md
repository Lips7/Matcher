# Matcher batch validation

**Keep the changes on perf/batch for evaluation.** Across 154 fixtures and
five batch queries, CPU cost fell 3.38% and elapsed cost fell 3.29%. Most
cells were too close to separate from process and scheduling noise. The
largest repeatable gains came from uneven input lengths and repeated
collection of results. Some short boolean and dense range queries became
slower. Individual queries were nearly flat overall.

[Raw panels](measurements) · [Results](summary.txt) · [Replay](REPLAY.md) ·
[Rejected designs](experiments/README.md) · [External data](outside/README.md) ·
[QA logs](qa)

## What was compared

* Master was edb357f9f619ea5fb89bde3494116367dc214cb7. The timing reference
  d134e04b2d537cfb72346f38d8ffcf1d5d5ab094 adds the chunk harness and
  fresh worker pairs with identical matcher source.
* The first frozen candidate was 51b247623a562c86555accbad0df564c4891099a.
  Its binaries used 950558c, which has identical Rust source and benches.
  The first measurements, tests and [summary](first/summary.txt) remain in
  first/. Only this stage had a previously unseen external holdout.
* The final candidate was 0b44ee566990f307e30d34e0817eeaa7176e308b. A
  review found that just one longer pattern could disable the new witness
  path and lose the old two-row interleave. The final version uses pattern
  width and the existing split criterion. All panels were rerun against
  the same timing reference. The external inputs were now known. Comparing
  the two stages' point estimates cannot isolate the effect of this fix.

The baseline includes prior work on result contracts, shared evidence,
SIMD filters and interleaved scanning. The archived architecture validation
provided the previous fixed-work rows for the same source tree as master.
The original dev and holdout sets had both been seen during past research.

## Native time

Each entry is a relative cost change. Negative values mean less time.
Counts in the last two columns require every fresh pair to move past the
corresponding control drift on **both** clocks. They count cells, which
share dictionaries and documents. These counts are descriptive.

| Comparison | Cells | CPU | Elapsed | Lower | Higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Full batch suite | 770 | −3.38% | −3.29% | 92 | 16 |
| Single-document controls | 413 | −0.33% | −0.04% | 13 | 11 |
| Rust releases, Japanese and Turkish texts | 90 | −2.12% | −3.12% | 10 | 3 |
| Uneven generated inputs, chunks of 8, 11, 16 or 24 | 160 | −39.64% | −41.43% | 150 | 0 |
| Corpus chunk sizes 1, 7, 8, 17 and 64 | 125 | −0.93% | −0.03% | 3 | 1 |
| Synthetic short-message follow-up | 90 | +1.51% | +0.79% | 6 | 14 |

The uneven panel deliberately increases the number of partly filled groups.
It measures a mechanism, so its result stays separate. On the original
natural corpus holdout, CPU moved −0.20% and elapsed −0.57%. On the new
external panel, 18 fixtures reuse text across dictionaries and query shapes.
The first frozen candidate measured −3.65% CPU and −3.75% elapsed there.

| Public batch query | Full CPU | External CPU |
| --- | ---: | ---: |
| is_match | −2.40% | +3.48% |
| find_any | −2.61% | −0.93% |
| find | −2.10% | −2.97% |
| match_ids | −5.92% | −8.99% |
| find_all | −3.84% | −0.78% |

### What happens if the largest effects are removed

The [sensitivity analysis](sensitivity.txt) drops the lowest and highest
10% of cell log ratios separately per clock. CPU on the full set moves
−1.62% after trimming, with a cell median of −1.11%. On the external set
the corresponding numbers are −0.60% and −0.07%. Excluding both varied
suites leaves 530 full-panel cells at −2.31% CPU. Excluding match_ids leaves
72 external cells at −0.33%. The external evidence for other APIs is weak.

The main results keep all blocks. A [scheduling check](scheduling.txt)
discards an entire block if any of its four elapsed samples exceeds worker
CPU time by more than 15%. It retains cells with at least two remaining
blocks in every process pair. Among 758 such full-panel cells CPU changes
from −3.36% to −3.48% after screening, elapsed from −3.18% to −3.49%.
The screen is post hoc. Elapsed and CPU cover slightly different intervals.

### Regression checks

We repeated high-cost cells in fresh processes, including losses that
did not pass both clocks. The repeat and external-repeat lists were
selected from first-stage full, single and external screen medians at
+8% CPU or worse, plus the Japanese counterpart of a short boolean case.
The final new-repeat panel adds all 30 previously unselected cells meeting
that cutoff on the final full and single screens. No additional external
cell reached it. Selection used the native_pair block summary. Reports
then aggregate by process pair. These selected lists are biased toward
losses and remain separate from the broad panels.

* Dense ASCII find_all cost 13–14% more CPU on the longer repeat. English
  long literals with 4,096 rules cost 16% more on is_match and 12% more
  on find_any in the original corpus holdout.
* Eight of the 30 additional cells reproduced a loss beyond both control
  bands. Several involve a 32-rule Han compound case including single
  calls. This rules out attributing every loss to the new batch logic.
* Existence on 45 synthetic short cases cost 4.68% more CPU. Some
  individual short, rare natural-language cases showed double-digit
  increases that varied across worker pairs and builds. The external
  short rows cannot reach the split threshold. These queries also skip
  the SIMD selector. Inline and boolean-only variants failed to improve
  the mix consistently. The cause remains open.

## Output reuse and the cost of the public interfaces

These comparisons use **one final executable** with different call modes.
Do not add them to the revision gains.

| Candidate mode comparison | Cells | CPU | Elapsed | Lower | Higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained rows vs fresh output | 102 | −7.27% | −8.49% | 20 | 0 |
| Retained rows vs fresh output on external cases | 36 | −10.10% | −10.11% | 13 | 0 |
| Batch vs collecting serial calls by chunk | 180 | −3.43% | −3.04% | 38 | 11 |

The new Rust methods batch_match_ids_into and batch_find_all_into accept
caller-owned nested vectors. A shorter batch discards excess rows. Capacity
in retained rows trades memory for fewer allocations. Across one repeated
pass of each of 102 cells the fresh-output versions both made 16,956
allocation or reallocation calls. The retained version made 148, with 90
cells at zero. Scratch can still allocate. The [allocation rows](measurements/allocations.tsv)
include initial growth, peak and net bytes. The numbers count calls and
do not represent bytes or a single request.

The serial comparison gives both sides the same output lifetime, observes
the results and includes the last partial chunk. Batch CPU cost fell
17.58% on seven generated fixtures but rose 1.75% on eleven corpus fixtures
and 7.48% on five varied fixtures. For a caller already collecting rows,
batching alone is not a guaranteed win.

## Measurement and validation

The host was a virtualized AMD EPYC 9V74 with a four-CPU quota. Each panel
pinned its workers to one logical CPU. Other pinned work, builds and
emulation could overlap. The Rust 1.101.0 bench build used the locked
workspace settings. No CPU-specific build flags were required.

Workers validate the same work and observable result contract before the
comparison is accepted. An arbitrary valid matching ID can differ if
several rules match. Each fresh pair calibrates equal passes and alternates
ABBA and BAAB blocks. Launch and initial sampling order reverse between
pairs. Each side appears twice per block. The normal plan uses two pairs
of four blocks targeting 6 ms per worker sample. The short and width
diagnostics use 7 ms. Repeats use three pairs, six blocks and 12 ms.
Process CPU includes worker pipe activity. Elapsed covers the Rust loop.

The report takes the median log cost ratio across blocks for each fresh
pair, then the median across pairs. It averages over queries and sizes
within each fixture before giving every fixture equal weight. Each clock's
control band is its 90th percentile absolute log ratio on the unchanged
binary with equal modes. Master A/A controls were reused on the same CPU
and plan. Same-candidate mode tests have fresh A/A controls. These checks
do not provide confidence intervals or a production workload distribution.

All 2,266 fixed-work signatures matched. Valgrind 3.24 Callgrind gave
−0.36% simulated instructions over 770 batch cells, approximately zero
over 1,309 single cells and +0.07% over 187 builds. Simulated dispatch can
hide AVX-512. Hardware cycles and instruction events were denied by the
host, so no IPC estimate is reported. Native speed claims apply to this
machine only. The next useful independent check is a second native CPU or
compiler build, particularly for short boolean and compound rules.

## Compatibility checks

The final build passed 408 all-feature workspace tests and 398 Rust tests
in each of the default and minimal configurations. The one ignored extended
differential test passed separately across 205,738 cases. Formatting,
all-target all-feature Clippy with warnings denied and 27 Python performance
tool tests passed. Emulated AArch64 Linux passed 404 tests. Node WASI with
SIMD enabled and disabled passed 205 library tests each. One extended test
was ignored on each of those cross runs. The new wide-pattern probe test
ran on every target. Python passed 97 binding tests, Java 26 and Bun 42
across native and WASI. The reusable output APIs are Rust additions. No new
instruction-set requirement or unsafe block was introduced.

The [replay smoke test](qa/replay) reran the four selected external cells
on another logical CPU to check the replay script, independently of the
reported aggregates. Its controls and results are preserved separately.
