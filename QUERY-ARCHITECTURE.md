# Query kernel migration

Start at 1ef40dba on master. Keep perf/matcher as the fixed recovery
point. Develop on refactor/query-kernel. Each step is independently
revertible. Compare the current result with both its parent and the
fixed point, using the same harness. Record reversals as well as wins.

## What the kernel must prove

| Request | Sufficient evidence | Work that may be skipped |
| --- | --- | --- |
| is_match | One irrevocable rule | ID translation and competing hits |
| find_any | One irrevocable rule and its public ID | Ordering and span mapping |
| match_ids | Every surviving rule, once | Ordering and source offsets where no guard needs them |
| find | Minimum original (start, end, ID) across all live scopes | Later hits after the earliest possible competing prefix |
| find_all | Earliest original interval for each surviving rule | Further occurrences of a settled rule, subject to counts and vetoes |

A candidate is a possible spelling. A verified occurrence still needs
the correct transform, guard and count. A completed condition may be
shared by rules with different vetoes. These distinctions determine
where a scanner is allowed to stop. A compact hit crossing a deletion
cannot prove an exact raw condition. A folded hit can leave another
subscriber pending. Empty input, stable duplicate ID admission, ordering
of public metadata, serialization and caller-owned buffers are contracts.

## Decisions after three independent reviews

Keep two physical families. Ordinary packed literals can answer directly
from an index and optional remainder. The general compiler interns shared
conditions and selects local masks, dense tables or sparse facts. Resolve
dictionary properties once. Defer input-dependent questions such as
edits, lane overlap and the presence of non-ASCII bytes until the row
is known. A query borrows scratch only for the work it actually needs.

The compiler review proposed separate packed and general types. The
counterargument was the cost of duplicating dispatch and exposing
general-only operations through unchecked accessors. Prototype the split
in isolation. Require a smaller invalid-state surface and a net reduction
in coupling before adoption. The evidence review proposed sharing final
nominee reduction. Preserve separate ID and range consumers when the
shared implementation would load range metadata or materialize an
event per occurrence. Keep scanner loops statically dispatched.

## Execution and acceptance

1. **Reference and recovery.** Check raw literal answers against a
   substring model and compound rules against independent references.
   Reuse the [cost decomposition](scripts/perf/query-attribution.md)
   for the packed filter, where the probe-only measurement does not
   verify a spelling. Compare only complete operations as substitutes.
   Establish fixed natural and held-out controls before editing.
2. **Compiler lifetime.** Separate rule admission from index assembly
   and final specialization. Freeze parsed slices while the source text
   is alive. A failed joint attempt must restart the fact layout before
   constructing independent groups. Pair only identical memberships.
   Preserve stable pipeline ordering and finalize literal shortcuts once
   all groups exist. Exercise invalid IDs before, between and after
   admitted UTF-8 rules and recheck metadata round trips.
3. **Coverage.** Give compiler facts, ID delivery, position delivery and
   batch eligibility one answer for unconditional folded coverage.
   A sole joint group replaces the independent indexes. An auxiliary
   combined group preserves them for early raw witnesses. Keep
   conditional identity and deletion coverage separate. Batch admission
   carries the decision about spelling retirement to row delivery.
4. **Views and evidence.** Move scans serving multiple goals out of the
   position collector. Share exact source checks only where offsets
   still identify the source. Keep scalar labels, projection barriers
   and compact gaps explicit. At a restart, replay enough input for a
   crossing spelling and its left neighbor. Deliver each counted end
   once. Test source expansion, deletion, repeated spellings, mixed
   exact and folded aliases, vetoes and UTF-8 boundaries.
5. **Completion and outputs.** Make complete coverage, a winning
   witness and a required separate scan distinguishable at the caller.
   Eliminate duplicate routing while keeping count saturation distinct
   from whole-query completion. Check first versus exhaustive intervals,
   sorted ID signatures, arbitrary witness membership, and row versus
   batch equivalence with reused buffers.
6. **Representation and scheduling.** Investigate packed ownership and
   independent suffixes. A covered remainder can be omitted for a
   witness yet still contribute IDs after a primary hit. A competing
   remainder participates in earliest-range comparisons. Preserve
   independent TLS borrow lifetimes. Share a decision when rows can use
   the same evidence contract. Do not impose eager scratch or a worker
   pool on callers.
7. **Delivery.** Run native all-feature tests and the extended differential
   test, formatting, Clippy and the ARM and WASI scanner/query subsets.
   Compare CPU and elapsed time in both orders, logical work separately,
   and held-out English banking, prose and Chinese commands. Start with
   single calls and then check batches. Check code placement and repeat
   important losses on unchanged paths. Reject a candidate for semantic
   drift, a persistent unexplained common regression, or additional
   machinery with no measurable or structural payoff. Publish results
   and verify the remote branch. Keep master at the reviewed baseline.

## Implementation checkpoints

| Boundary | Change | Independent check |
| --- | --- | --- |
| Scanning | 8db7ff09 moves the shared scan into `query/joined.rs` and centralizes original spelling checks. | Projected offsets retain their own checks. |
| Compilation | e026c183 separates admission, group building and literal specialization. | Invalid and duplicate IDs leave gaps around valid UTF-8 rules. |
| Coverage | 98971034 shares folded coverage across compiler, query and batch. | An auxiliary folded scan still allows a separate raw witness. |
| Completion | 91306381 gives coverage a named outcome and shares counted ID delivery. | Retirement of a spelling is tested separately from completion of a query. |
| Representation | 850fa20e restricts packed remainders to general programs and dispatches at query entry. | 9ff4e85b includes a packed dictionary with three folded competitors, reused outputs and a serialization round trip. |
| Collection | d0649212 dispatches directly into either program for IDs and intervals. | The general path no longer sets up the packed collector stack. |
| Ordered search | c20fc0e2 moves earliest-match competition inside the packed program. | Four link placements distinguish dispatch work from address sensitivity. |

[Design](DESIGN.md) describes the resulting data flow. The
[validation report](scripts/perf/query-architecture.md) records the
comparison with master and the alternatives considered.
