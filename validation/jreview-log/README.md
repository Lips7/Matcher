# JointFold adversarial review

The scripts test a release binary that can disable the optional selector at matcher construction. The change is confined to a throwaway worktree. One executable constructs both versions, then times queries without changing any environment variables. Every invocation is single-threaded and pinned to CPU 2.

For a fresh reproduction on this machine, replace the final argument with the desired candidate version. The script leaves changes in the new worktree for inspection. Use a different directory and Cargo target when testing a second version concurrently.

```bash
. /workspace/scratch/tool-env
. /workspace/scratch/business-results/env
git -C /workspace/Matcher worktree add -qd /workspace/scratch/flow/jreplay 82ca1c2
cd /workspace/scratch/flow/jreplay
export CARGO_TARGET_DIR=/workspace/scratch/jreplay-target
taskset -c 2 ../jreview-log/run g7 inject
```

For the g5 run this uses `logs/shared.patch`. For g6 and g7 the scripts use `general-log/g6.patch` and `general-log/g7.patch` respectively. The batch changes in shared do not change how these mixed dictionaries are dispatched.

## Interpreting the files

* `review.rs` combines three procedures. The original single-file probes are `jcheck.rs`, `jcheck2.rs`, and `jrandom.rs`. `g5.times`, `g5_extra.times`, and `g5_random.log` correspond to those probes. `g6.log` contains the combined run.
* `jrandom.rs` compares all five single queries and their batch equivalents to the sorted source ranges from the same dictionary with JointFold disabled. It checks that every witness belongs to the matching IDs and that position ties resolve by start, end, then ID. This is a differential check of 630 dictionary pairs and 15,750 document pairs across 63 nonempty combinations of six scalar transforms. Some dictionaries can choose fallback plans. The test intentionally includes scratch reuse, combining marks, expansion and removal, word guards, partial multibyte cuts, long folded alternatives, counts, vetoes, and OR.
* The first timing group compares raw `a|word{i}` rules to a normalized guarded rule. Variant 0 uses raw `a|word{i}~v`, variant 1 uses `a&word{i}`, and variant 2 uses `a|word{i}`. Each adds a raw guard and a normalized guard. Variants 3 through 5 swap the two scopes. The printed n is the size of the raw scope after any swap.
* `janchors.rs` compares 4, 16 and 512 conjunctive `word{i:03}&z` rules with an independent guarded rule. Each group of four lines covers repeated lowercase followed by z, lowercase without z, uppercase followed by z, then repeated fullwidth A. Each set is repeated with scopes swapped.
* Timings are single-process minimum elapsed nanoseconds over three calls for each method, printed as baseline then candidate. They are useful for finding large regressions and do not estimate general performance. Worker contention and CPU frequency affect these numbers. Some examples were linked with rustc directly against the release rlib, so only within-binary ratios should be compared.

## Additional verification

`g7_all.log` contains `all_probes.rs` with all three original probes, the anchor cases, and two additional cases where some VARIANT rules simplify to a raw group. With the `inject` argument, `force-capacity.py` makes the optional joint build return an `AutomatonBuild` failure after populating the fact tables. The disabled baseline planner bypasses the failed proposal. The differential suite then checks the rebuilt independent tables against that baseline. See `g6_injected.log` and `g7_injected.log` for the debug runs.
