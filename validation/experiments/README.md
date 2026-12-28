# Experiment index

`screen.tsv` summarizes the available fixed-work comparisons. `deltas.tsv`
records proof, units, and raw before and after instructions for every API
change outside ±5%. Each pair was checked for the same inputs and outputs.
These are diagnostics on subsets. Use the root report for the complete
comparison. The patch files preserve the actual alternatives where useful.
Some were based on intermediate trees. The research branch commits are
the canonical source for adopted changes.

* `final` and `archvarbase` in this historical screen mean the 3cf5cc0
  reference with the original or extended benchmark driver. This naming
  is local to the screen. In the main report `raw/final` is 33b3cfa.
* `arch1..4` explore optional window dispatch and distinct literal
  collection. Keep the inline selection. A shorter shared bitmap loop
  in arch2 increased eight matrix rows by over 5%, up to 27.71%.
* `archlane1..6` explore batch output, cursor refill, window verification
  and borrowing. Retaining immutable cursor fields and verifying scalar
  candidates in order survived. A local empty-pipeline branch in
  archlane6 duplicated a choice better handled at the transform boundary.
  `archlane4-native*` are earlier exploratory wall samples.
* `archplan1..6` explore local proof ownership, nomination and position
  storage. Avoiding a second proof layout on local rules saved work in
  all four mixed builds. Reusing positions survived. Further queues and
  pooling lacked a consistent advantage. The cold allocation probe uses
  8,192 rules and reports allocator bytes. The pool census records warm
  allocations, including small temporary source buffers.
* `archorder*` cover window bucket construction. `archgate*` cover
  mapping dispatch and scalar masks. `archborrow` and `archidentity`
  examine the transformation and offset contracts. `arc1..3` are combined
  checkpoints. The separate `arc3/` traces preserve the f7c98b4 regression.
* `archordered`, `archearly` and `archunify` compare ways to retain
  independent DFA chains for earliest-range queries. The common ordered
  dispatcher avoids duplicating eligibility logic. English normalized
  first hits gave back some of the provisional saving. All 12 development
  first-hit probes still improved against the original reference.
  `archunify/` is the df00299 checkpoint before the normalization decision.
* `idflow` attempts to report token and index IDs separately. It helped
  the four Han ID cases but added a path for romanization and increased
  CPU time by about 11% in both banking-normalization ID queries. Across
  the 24 probes, the geometric mean CPU cost rose about 1.4%.
* `rechecks/` counts actual normalization tests within a single document
  query. The same check ran twice in four generated cases. It never ran
  twice in the pinned development corpus. Across the four primary serial
  contracts this accounted for 74,120 repeated scalar checks out of 262,265
  in the generated suite. Run `python3 summarize-mask.py` from this folder's
  `rechecks` subdirectory to verify proofs and recompute the summary.
* `sharedcheck` only reused a negative answer. A positive answer could
  trigger a third scan. `bothcheck` (7a7196f) requires every group to use
  the same predicate and prepares both answers. On the 96 development
  cells in `native/barriers-unify-bothcheck*` all 16 Han and 15 of 16
  Cyrillic fold cells had lower median CPU costs. `finish` adds the
  long-input safeguard for prefix completion. This is the final 33b3cfa.

In the exploratory native filenames, `base` is 3cf5cc0, `premap` is the
state before the mapping guard, `preidentity` is 0e804ca, and `final` is
f7c98b4. The names `ordered`, `early`, `unify`, `idflow`, `sharedcheck`
and `bothcheck` refer to the trials above. `native/prior/` holds paired
runs for f7c98b4, and `native/ordered/` holds paired runs for df00299.
Only the unprefixed top-level `native/main.tsv`, `held.tsv`, `risks.tsv`
and `tails.tsv` compare 3cf5cc0 with 33b3cfa. The controls are A/A.
