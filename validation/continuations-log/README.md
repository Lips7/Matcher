# Filtered DFA continuations

All production diffs in this directory are relative to Matcher 5036736.
The archived release is the baseline (profile-fenced, profile-fencedext).
Only the extended executable on each side gets the existing test reader
from flow/kit/extended.patch. The worktree and benchmark helpers use
one Cargo build job and logical CPU 1.

## Question

When a filtered table has a candidate in its leading sample, must an
expression query check the distributed samples before collecting any
hits? At the baseline, a first-end or earliest-start query alone had a
16-byte serial probe. A caller that could finish on more than one hit
always paid for the distributed decision first, then started from scratch.
The candidates here give other visitors the same opportunity to finish.
The existing sampling regions and thresholds are unchanged.

## Trials

* c1 carries an exact DFA cursor across the first 16 bytes and uses it
  as lane zero. A full lane buffer hands its last lane-zero state back to
  the serial scanner without replay. This first diagnostic variant
  exposes the table field to siblings, so it is **not a candidate for
  integration**.
* c2 makes the table accessor read-only and validates the overflow
  cursor once. The three dense conjunction ID/witness costs are roughly
  halved. However, the x86-64 bench executable grows by 81,988 bytes of
  text. The changed ordered loop spills two of the four DFA states
  through the stack every step for earliest-position queries. Compare
  the Stop<(u32, usize)> specialization with loops.py. Find becomes
  15–22% more expensive on two language fixtures and 29–41% more
  expensive on three dense decoy lengths. This variant is rejected.

* c3 confines changes to dense.rs. It lets all visitors use the existing
  contiguous scanner on the prefix, passes the cursor to the sparse loop,
  and rebuilds at most one pattern width of overlap on the ordered path.
  The stock lane kernels avoid c2's register spills. Immediate conjunction
  results generalize to the family and proof sets. However, paying for
  a four-byte loop even on first-state queries raises the cost of
  immediate literal hits by 24–40% on the early bursts queries and by
  24–43% on several decoy cases. This variant is rejected.
* c4 retains the first-state probe, limits the new continuation to
  multi-hit visitors and starts ordered lanes at the consumed boundary
  when the DFA is back at its root. The live-cursor path leaves the
  candidate-loop state intact. Both fallback paths exclude every already
  delivered hit end.

## Recommendation

For independent review use c4-complete.patch. It includes the change,
a design note and a differential Aho-Corasick test for long prefixes,
UTF-8, sparse and dense continuations and stopping at different hits.
All 225 library tests passed, as did cargo fmt --check, git diff --check
and cargo clippy --locked -p matcher_rs --lib --tests -- -D warnings.
The production-only diff is c4.patch and the remaining diff is
c4-checks.patch. No other worktree was edited.

c4 is preferable to c3 because it preserves early single-hit performance,
but there is no demonstrated general corpus benefit. Retain the baseline
unless independent validation justifies the extra work on multi-hit
literal scans. The original three-API corpus comparison has no directional
changes beyond matched controls. Medium script fixtures with exhaustive
output still cost about 9–13% more in several three-pair rechecks.
The profile executable grows by 37,832 bytes of text. No batch scores
are included. A future design could limit the prefix to visitors whose
callers already know an early proof can terminate the scan.

| Panel | Cells | c3 CPU | c4 CPU | c4 wall | Lower | Higher |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| corpora | 126 | -0.81% | +0.23% | +0.14% | 0 | 0 |
| guards | 54 | +0.26% | +0.51% | +0.19% | 1 | 0 |
| wordchecks | 166 | -0.38% | -0.50% | -0.62% | 11 | 7 |
| scripts | 120 | +2.57% | +1.96% | +2.76% | 0 | 12 |
| bursts | 50 | +1.65% | +1.78% | +1.85% | 1 | 2 |
| decoys | 84 | +3.34% | +0.86% | +0.92% | 2 | 4 |
| family | 162 | -11.04% | -10.63% | -10.92% | 45 | 6 |
| proof | 81 | -6.08% | -4.61% | -4.67% | 12 | 2 |
| mask | 15 | -26.88% | -27.20% | -29.04% | 15 | 0 |

The corpora panel uses is_match, match_ids_into and find on all 42
original corpus fixtures. Across the 15 conjunction and veto cells in
previous, c4 cost 9.40% less CPU directly against the archived b53a2d8
binary (profile-flowcurrent). Seven cells cleared the two-clock bands
and none increased beyond them. The check panels have longer runs only
on adverse observations chosen by recheck.py. They do not count again
in the original panels.

## Measurements

Each row in labels gives the plan stem, report label, executable suffix,
then optional nominal ms, blocks, and fresh pairs. Defaults are 4, 4 and
2. run invokes scripts/perf/native_pair.py, alternating ABBA/BAAB blocks.
For each plan, aa uses the baseline against itself. The output TSV files
contain all worker measurements and result signatures. The reports use
scripts/perf/native_report.py. Across APIs each fixture gets equal weight.
The two-clock drift test is descriptive. A cell must clear both A/A p90
bands on every fresh pair before counting in a direction. A machine with
other users working on other logical CPUs is still subject to preemption.
An interrupted initial control overlapped my own build and was discarded.
Its files are kept separately in interrupted.

The mask panel includes three matrix fixtures (no veto, absent veto, late
veto), each with five single-document APIs. The guards panel covers short
and long documents from varied inputs and six original corpus fixtures.
The scripts, bursts, decoys and wordchecks plans are unchanged from the
5036736 validation archive. To generate additional expression fixtures
and the family and proof plans, run families.py here. Family varies
two or three terms, overlap, UTF-8, length and hit placement. Proof
varies the number of positive conjunctions between 4, 16 and 48. Repeated,
early, crossing, late, short, sparse, partial and absent evidence are
kept separate. These generated families do not estimate production
query frequencies.

From the repository worktree, set S to /workspace/scratch, L to this
directory, F to S/flow and B to S/batchlab. Source S/tool-env and
S/business-results/env. Export CARGO_BUILD_JOBS=1 and CARGO_TARGET_DIR
pointing to S/review-target. Pin the shell to CPU 1. Apply the desired
production patch on a clean 5036736 worktree before running L/build with
the experiment label and optional ext. Use fresh labels and a clean
output directory to avoid overwriting archived samples. For example,
set PYTHONPATH=scripts/perf and run python3 -B "$L/analyze.py" c2
mask guards bursts scripts decoys to recompute subgroup results from
the original TSVs, verifying proof signatures and control layouts.
