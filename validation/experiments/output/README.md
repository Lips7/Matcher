# Batch materialization experiments

All patches apply independently to edb357f. Build helper and run helper expect
the isolated worktree as CWD, with tool-env and business-results/env sourced in
that order, CARGO_TARGET_DIR=/workspace/scratch/control-target, CARGO_BUILD_JOBS=1,
out=/workspace/scratch/batchlab/outputlogs. Pin the shell to CPU 1 before commands.
The run helper invokes scripts/perf/native_pair.py against the prebuilt
architecture/profile-guarded, using 5 blocks × 10 ms per sample by default.
Timed outputs and samples use .txt and .tsv, respectively. Report helper summarizes
rounded per-cell CPU medians. These are exploratory screenings with simultaneous
compilation and other pinned jobs on the four-CPU quota, so wall/CPU tails show
scheduler delays. Keep overall comparisons for the final integrated code.

* one uses a single witness for each singleton match and allocates exact hit space.
* solo shares the same one-rule helper across APIs and adds test_batch checks.
* idgate projects the sole ID from is_match after checking literal_queries. General
  rules retain the original ID evaluation. All singleton ranges still use find.
  audit.rs verifies every valid transform mask across 31 rules and 45 documents,
  including overlapping occurrences, count thresholds, vetoes, word boundaries,
  ordinary and deleted views, and a multi-kilobyte document.
* slot appends in place in the fallback. A separate reusable-rows API may benefit
  more than this isolated test.
* restart seeds the inline seen set directly with the first pattern on each row.
* seed adds a per-lane capacity hint in 4..32 based on the last nonempty row.
  Changes to scan loop layout had unstable impact, even on unchanged paths.
* contract.rs is a dispatch control, outside the benchmark suite. The contracts
  script compiles it against restart's rlib. The three hard links select ordinary
  batch_match_ids, a map of find_any, and a map of is_match plus a known ID.
  No workload in this control uses an eligible batch DFA. Each batch uses 64
  distinct documents. All rows are checked against batch_match_ids before timing.
  The unconditional two alternatives regress on threshold/guard workloads, which
  justified restricting the optimization to literal_queries in idgate.
