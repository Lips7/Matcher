# Shared input for raw and transformed expressions

The recommended source and regression tests are in `flowg5-tested.patch` against
`0b44ee5`. The same engine with the first three tests is `flowg5.patch`. Earlier patches
are independent experiments against that same base.

## Proof

* The plan requires two input groups, a raw rule and one other transform shared
  by all transformed rules. Any use of word guards or alternatives rules out
  a complete local anchor plan. Otherwise the existing plans remain eligible.
* The pipeline excludes generated spacing and DELETE companion semantics.
  Each stage concatenates scalar replacements. The resulting map preserves
  concatenation, even for deleted combining marks and multi-scalar expansions.
  The eligibility check proves each raw term, including vetoes, contains no
  changed scalar. Hence every raw occurrence appears unchanged in the shared
  search. A maximum raw width of 64 bounds verification on overlapping runs.
* Search uses the parsed terms exactly. The parser already applied the pipeline
  to transformed terms. The mixed group cannot use the ASCII-folded index
  because that index requires every rule to be NORMALIZE.
* A hit is mapped to its source interval. A raw posting passes only if those
  source bytes exactly match the hit. Equality proves the interval consists of
  the unchanged scalars of that term, so a partial expansion or joined spelling
  cannot produce an extra raw hit. Guards use source neighbors for raw postings
  and transformed neighbors for transformed ones. Counts and vetoes retain
  their original scopes. Both paths share the existing range and ID evaluation.
* A prefix may prove a rule without vetoes. Guarded hits at its artificial
  end are deferred. A miss discards all provisional evidence and rescans the
  full document including every crossing occurrence.

## Experiments

The labels below are paired CPU costs in the varied compound suite. Each
fixture gets one vote after the median log ratios over blocks, then pairs.

| Trial | Change | Serial | Decision |
| --- | --- | ---: | --- |
| flowg1 | Longer unchanged-input identity test | −14.81% | ASCII witnesses regressed |
| flowg2 | Project once and verify raw hits | −25.31% | Up-front projection hurts some witnesses |
| flowg3 | Single index and guarded prefix probes | −34.28% | Loses anchor early exits in dense controls |
| flowg4 | Preserve anchors, share range evidence | −33.36% | Normalization alone |
| flowg5 | Support other scalar pipelines | −31.89% | Primary candidate |

The first three trials exposed important failure modes. In particular,
flowg3 spent over 50 times as much CPU on dense anchor witnesses. The gating
change in flowg4 preserved the local plan for those cases. The held seed in
flowg5-extra gave −30.98% CPU in serial and −30.79% in batch, across eight
compound dictionaries and four contracts. In both groups 31 of 32 cells had
lower paired CPU cost for both pairs. Mixed-script witnesses at 32 rules were
the exception. The existing bank-compound and zh-short-mixed dictionary shapes
do not select this plan. They and the shared-anchor cases are controls.
The initial samples shared a vCPU with other work. Treat CPU time as directional
and expect considerable interference in elapsed time. See flowg5-recheck for
longer runs of affected cells and controls.

## Reproduction

All commands used CPU 3, one build job, tool-env then business-results/env.
The bench profile used the existing batchlab/build helper with panel-target.
Run native_pair.py with profile-checked and profile-flowgN. The runner uses
4 blocks at 9 ms. The additional suite in bench-extra uses 2 fresh worker
pairs and 4 blocks at 10 ms. The separate recheck uses 3 pairs and 5 blocks at
16 ms. All TSVs preserve raw samples and per-case proofs. The reports are
native_pair output. Run summary.py on those paired TSVs from the repository
root to recompute the serial, batch and build summaries. The memory tables
come from separate memory executables. Peak and retained figures use requested
allocator bytes. Fixture validation warms matcher scratch before query tracking.

## Checks and memory

The generalized plan passed `cargo test --locked -p matcher_rs --lib` with
the five new tests and the additional probe in random5.rs, 214 tests in all.
The probe uses 600 dictionaries across ten pipelines and 13 documents each.
It compares the combined API results with the union from separately compiled
raw and transformed matchers. An initial test run selected ineligible plans in
two fixtures. One had a changing term on the raw side. Another simplified the
entire variant pipeline. The corrected fixtures enforce the tested eligibility
and the earlier diagnostics remain in unit-g5-fixtures.log. Clippy passed with
`--lib --tests -- -D warnings`. The temporary random test is separate from
the candidate patch.

Across the eight varied compound dictionaries, flowg5 cut build CPU 55.94%.
Allocator calls at build fell 46.7–51.7%, peak bytes 42.4–49.4% and retained
bytes 49.1–57.8%. Tracked first and reuse query allocations were identical on
all paired compound fixtures. These are fixture-specific costs. The optimized
plan does build a source projection for ID questions on changed input and can
therefore consume more scratch than separate scans on other documents.

The isolated recheck found 1.83% and 2.89% extra CPU on held mixed-32
serial and batch witnesses respectively (median of all 15 paired blocks).
The other two mixed-32 cells saved 1.25% and 2.11%. The same recheck
measured −0.56% to +3.72% across 16 unaffected position controls. Dense
anchor witnesses and earliest search were within 1% of baseline there.
