# Matcher v3 execution plan

**Mission** — Own Matcher v3 from investigation through implementation, verification and local commits. Start with M0 and M1, report the findings, then immediately pursue the highest-value experiment. Continue through the completion checklist below. No JIT, generated machine code, runtime interpreter, new public configuration or version bump.

**Frozen v2** — `9b6767ac31c8f88cf4a9f0645d431e845eee8fd5`. Compare each candidate with both this revision and the last accepted implementation. Retire v1 comparisons.

## Operating instructions for the executing session

1. **Start or resume.** Read this whole plan, [DESIGN.md](DESIGN.md), [README.md](README.md), [CONTRIBUTING.md](CONTRIBUTING.md), [Justfile](Justfile), [data/README.md](data/README.md) and the relevant compiler, query, search, views and batch code. Inspect Git status and recent commits. Create `codex/matcher-v3` from the current tip containing this plan, or resume the existing v3 branch after checking its history. Keep the frozen revision for measurement. Preserve user changes. Never reset an existing branch to restart work.
2. **Own the decisions.** Prioritize correctness and compatibility, representative end-to-end speed, single-core latency and throughput, maintainability, then build and memory costs. Reorder, replace or reject proposed designs when evidence warrants it. Decide ordinary dependencies, internal interfaces, experiments, tests and tradeoffs independently. Report progress and keep working without waiting for approval.
3. **Divide the work.** The lead owns architecture, hypotheses, priorities, experimental controls and independent review. Use GPT-6 Luna when available for implementation, direct commands, builds, tests, profiling, measurements and data preparation. Parallelize independent tasks with separate write scopes. Run timings serially on an otherwise idle machine. If delegation is unavailable, continue locally. Use Rex and lean-ctx where available, Justfile with Forge for supported work and ordinary Cargo otherwise. Avoid new wrapper layers.
4. **Keep changes local.** Commit accepted work in independently reversible steps. Remove only your own rejected experiments. Do not push, publish, change remotes or disrupt unrelated edits. Escalate only a required change to public semantics or concurrency, an irreversible or high-risk action, or a genuine blocker with no authorized workaround. Continue independent work when possible.
5. **Manage usage.** If a reliable weekly remaining allowance is visible, check it at milestones. At roughly 5% remaining, stop starting experiments. Finish the current one if feasible, save evidence, commit verified changes and leave a precise resume note. If already near the limit at startup, checkpoint immediately. Never infer quota from elapsed time, token counts or a different usage window. When unavailable, use the technical completion criteria. Finish early when they are met. Never manufacture work to consume quota.

Performance hypotheses are open-ended. Study relevant implementations and papers when useful, including Hyperscan, Vectorscan, regex-automata, Teddy and vectorized databases. Consider SWAR, SIMD, ILP, cache layout, precomputation, alternative automata and safe or justified unsafe Rust. Prefer established libraries when they fit. Explore allocator changes last. Keep hot paths direct and modules cohesive. Move decisions to compilation where possible and remove abstractions that only forward calls.

## What would justify v3?

Reduce the work required to answer a query. Determine whether dictionary shape alone selects a good search index, whether transformations can stop sooner, and whether exhaustive queries spend time producing redundant evidence. Preserve fast paths that already win. A smaller change to v2 is a successful outcome if it closes most of the measured gap.

Run baseline measurements before adding instrumentation. For the first forced-backend sweep, keep one unmodified control in the same benchmark binary and verify its timing against the frozen executable. Do not start by introducing a new IR or rewriting the compiler.

```text
build once
  parsed rules ──> existing Compiled / groups ──> eligible strategies
                          │                          │
                  shared rule metadata      choose primary + optional alternate
                          └──────────────┬───────────┘
                                  immutable matcher
per call                                 │
  query goal + cheap facts ──────> select once per group
                                         │
                        borrow / fuse / share / materialize
                                         │
                          scan ──> evidence ──> result
                                         │
                         per-call state in existing TLS
```

Keep dispatch outside byte loops. A plan is a small choice among compiled Rust paths. Only introduce a new private type when two real implementations need the same interface.

## Invariants that gate every experiment

| Surface | Required behavior |
| --- | --- |
| Construction | Preserve builder, table and serialization behavior, errors and process flags. Last registration wins per normalized flags and ID. Different pipelines can reuse an ID. Share canonical pattern IDs across indexes or explicitly remap them. |
| Boolean and any | Existence agrees with exhaustive results. Any may return any satisfied rule. A positive candidate with an outstanding veto is provisional. |
| First | Preserve the exact winner and half-open original UTF-8 range, ordered by start, end, canonical process bits and ID. Never substitute first automaton output. Retain position projection until equivalence is proven. |
| All | Emit each satisfied rule once, with its original expression. Preserve unspecified order, append behavior of process_into, callback stop semantics and reentrancy rules. |
| Logic | Allow different AND segments across eligible views. Count repeated occurrences in one view, including overlaps. Preserve alternative deduplication, per-view word edges, veto thresholds and Delete companion views. |
| Transforms | Preserve bit order, public text/reduce/emit outputs, expansions, deletions and many-to-one edits. A skipped stage must be an identity on its actual input. |
| Batch | Preserve input order, independent document state and empty inputs. Serial batch always runs on the caller thread. Only explicit par_batch_* uses the optional parallel feature and caller's Rayon environment. |
| Integration | Keep Rust, C, Java and Python interfaces unchanged. No matcher-owned workers, process pool, global runtime feedback or mutable indexes. Keep existing CPU feature guards and portable fallback. |

## M0 — Freeze a reproducible baseline

1. Record the tested code revision and any local differences, toolchain, Forge version, CPU, flags, thread count and data hashes. Work on the user's current branch. Leave unrelated changes alone. Keep experiments under ignored scripts/bench_records/ and scripts/profile_records/ unless a reusable test belongs in the repository.
2. Run the commands below on the Mac. Use Forge via Justfile where available. Measure one benchmark process at a time. Save the printed run paths. Preserve the baseline binary or independently build both revisions with identical settings. The runner compares against the last compatible run, so also compare directly with the frozen baseline by suite, case and query.
3. Size the first investigation with profiles. Separate raw enumeration, distinct IDs, result construction and allocation by timing the same fixture with a counting sink, a dedup sink, process_into with reused capacity, and process. Verify counts outside timed loops. Inspect samples before attributing a regression.

```sh
git rev-parse HEAD
rustc -Vv
just test
python3 -m unittest discover -s scripts -p 'test_*.py'
just bench-quick
just bench
just bench-full
just profile cjk-diverse-dense process 3
just profile cjk-diverse-dense process_into 3
just profile mixed-long-literal-8192 process_into 3
just profile zh-short-mixed is_match 3
```

The earlier v1 comparison on M4 suggested three leads. The 4,096-hit CJK case took about 198 µs in v2 versus 88 µs in v1. It uses plain literals, so investigate the selected scanner and output path before general rule evaluation. Mixed 8K exhaustive timings varied across runs. Some standalone sparse transforms lagged despite faster end-to-end queries. Reproduce against v2. V1 is historical context only.

**Exit** — Baseline metadata, profile attribution or explicit uncertainty, and a short list of workloads with reproducible absolute costs. No production change.

## M1 — Measure the best available backend

Start in [search/plan.rs](matcher_rs/src/search/plan.rs), [search.rs](matcher_rs/src/search.rs) and [compiler/group.rs](matcher_rs/src/compiler/group.rs). V2 selects an index by sorted literals and estimated DFA size. It already has specialized single literals, folding, probes and lane scans. Keep these controls intact.

1. Add a private test-only forced selection seam at index construction. Use an ignored release-mode unit test or a disposable benchmark build. Do not expose a builder option, environment lookup in query loops or a permanent public feature. Inject per build, never via mutable global state.
2. Compare current selection, explicit byte DFA, AC automatic, byte Daachorse and character Daachorse on identical legal inputs. Record actual backend, fallback reason and capabilities. AC automatic may itself choose DFA. Count a failed or unsupported build separately. Keep single-pattern Finder as a control. Start with plain dictionaries, then isolate one general group at a time. Preserve folding, overlapping enumeration, pattern order and source offsets.
3. Run a small screen on dev data. Include short Chinese, long English, mixed 2K and 8K, CJK near/late/dense, ASCII miss, shared prefixes and emoji. Vary length, hit position and density **for the same dictionary**. Include a large 131K dictionary after checking projected construction cost. Build candidates serially and release unused indexes. Never force an unbounded dense table.
4. Check results against the baseline before timing. Measure exists, any, first, all and reused all separately. Include batch costs if a candidate changes lane eligibility. Log build time, owned bytes, peak RSS and TLS high water separately. Measure peak RSS in a fresh process per variant if available. Mark unavailable measurements explicitly.
5. Export one row per variant and fixture. Include revision, dictionary hash, input hash, goal, requested/actual backend, eligibility, proof, build time, bytes, samples and ns/doc. Keep diagnostic output outside measured regions.

```text
best fixed      = one backend per dictionary across its input mix
best per goal   = one backend per dictionary and query goal
oracle          = fastest valid choice per measured fixture and goal
realized        = end-to-end candidate including classification and dispatch
headroom        = baseline time / oracle time
```

Use the same weighting for each comparison. Choose fixed and per-goal winners on dev, then evaluate them on unseen inputs. The oracle sees outcomes and is only an optimistic estimate. Repeat close contests to control minimum-selection bias. Do not route on actual hit density or other information unavailable before scanning.

**Decision** — If one backend wins consistently, improve static selection. If the winner changes by goal, bind it at build time. Only pursue input dispatch when a repeatable crossover remains within one goal and inexpensive facts predict it. If gains disappear with dispatch, discard the alternate. Continue to M3 even when M2 is skipped.

## M2 — Choose the cheapest useful plan

**Owner** — [compiler.rs](matcher_rs/src/compiler.rs) owns rule semantics. [search/plan.rs](matcher_rs/src/search/plan.rs) owns backend eligibility and choice. [search/backend.rs](matcher_rs/src/search/backend.rs) owns transitions. Keep [query.rs](matcher_rs/src/query.rs) independent of backend names.

- Model startup, bytes scanned before termination, transformed bytes, emitted occurrences, distinct results and output writes separately. Estimate coefficients offline from paired dev measurements. Use expected work per goal. Do not fit case names, vocabulary IDs or holdout outcomes.
- Compare a static rule with a small decision table. Start with goal and length. Add an already-known flag or bounded sample only if the measured decision improves. A sample may select an equivalent implementation. Only a complete proof may discard input. Never decode or classify a full document just to decide how to scan it.
- Try one alternate on one broad dictionary class. Keep the single-index representation cheap. Share pattern payloads and subscribers. Account for both indexes in heap_bytes. If alternate construction fails or exceeds its measured budget, keep the valid primary. Preserve the original error when no valid primary exists.
- Spend memory when it buys speed. Treat the current 10 MiB transition estimate as a baseline heuristic. Sweep larger budgets offline. Report cumulative index bytes across groups, build latency, peak build RSS and per-thread scratch. For 100K+ dictionaries, check peak memory before doubling an index. Never make first queries build shared state.
- Compute amortization as extra build time divided by time saved per query for a stated workload. Compare a hot repeated dictionary with rotating dictionaries to expose cache costs.

**Exit** — Retain the simplest policy that captures most reproducible gains with dispatch included. Remove diagnostic forcing from normal builds. If no winner generalizes, leave v2 selection intact.

## M3 — Isolate exhaustive query costs

Use [query/literals.rs](matcher_rs/src/query/literals.rs), [query/seen.rs](matcher_rs/src/query/seen.rs) and [search/charwise.rs](matcher_rs/src/search/charwise.rs). Run this after M1 so backend effects are known.

| Dominant sample or measured delta | Experiment | Check against |
| --- | --- | --- |
| Transition / overlap enumeration | Compare equivalent scanners with a count-only sink. Check time per byte and per occurrence. | Same dictionary with near misses, late hits and dense hits |
| Distinct ID tracking | Compare current inline promotion with direct bitmap entry for proven high-output workloads. | Sparse large dictionaries, repeated hits on one ID, 63/64/65 IDs |
| Output writes | Test bounded capacity hints or contiguous ID collection followed by materialization. | Reused buffers, callbacks, zero matches and high fanout |
| General rule dispatch | Separate subscriber traversal from segment saturation and veto checks. | Plain and compound controls with identical literal distribution |

Vary distinct results independently of repeated occurrences. Keep overlap semantics and early completion when all eligible rules have been emitted. Do not reserve the full vocabulary per query. A win confined to one synthetic 4,096-hit layout is insufficient to ship a new strategy.

## M4 — Avoid needless transformation work

V2 already has [bounded fusion](matcher_rs/src/views/pipeline.rs), [shared prefixes](matcher_rs/src/views/prefix.rs), [group dispatch](matcher_rs/src/compiler/dispatch.rs) and [source projection](matcher_rs/src/views/projection.rs). Instrument bytes read, transformed and copied in a separate diagnostic build. Measure production timings without counters.

1. **Fusion.** Compare existing probes, full materialization and a fused stream for an unconditional positive literal with a supported transition interface. Start with exists/any. Carry state across chunks and preserve multi-byte replacements and lookahead. On uncertain context or exhausted probe budget, restart from a known-safe position with clean evidence. A prefix miss never proves a full miss. Do not emit irreversible callbacks before fallback.
2. **Sharing.** Count consumers of each canonical prefix at build time. Only cache a deeper prefix when multiple downstream paths actually consume it and saved work exceeds writes. Use existing TLS buffers with bounded retention. Release after the last consumer. Keep Delete companion paths distinct. Never apply source change masks to later transformed bytes without proof.
3. **Replay.** Compare borrowed, materialized and fused paths on unchanged, sparse and dense inputs, early/late/missing matches, overlapping replacements, chunk seams, combining characters and emoji sequences. Exercise every supported flag combination. Include multiple pipelines sharing two stages and a later stage that becomes active only after a prior edit.
4. **Position and exhaustive queries.** Keep current projection and full evaluation as reference. Extend only with exact origin spans, correct veto completion and measured benefit. Check standalone text_process and both reduce functions separately.

**Exit** — Keep fusion and sharing as independent decisions. If a two-stage cache or streaming loop cannot beat contiguous SIMD processing on representative inputs, delete that experiment.

## M5 — Conditional work, ordered by profile evidence

| Direction | Trigger | Smallest experiment and rejection condition |
| --- | --- | --- |
| Batch | Scalar fallback dominates common mixed batches | Extend existing [batch lanes](matcher_rs/src/batch/inter.rs) to one proven compatible path. Compare repeated single calls, current lanes and candidate for 8–2048 documents, uneven lengths, empty lanes, mixed hit times and tails. Reject if classification, staging or output reordering consumes the win. |
| Selective anchors | Expensive optional views dominate sparse compound rules | Select a necessary positive segment. Include every alternative and every eligible view. A miss prunes only if no valid proof remains. Recheck boundaries, repeats and vetoes over the full input. Reject redundant scans. |
| Dense rule evaluation | Subscriber updates dominate after M3 | Compare sparse evidence with bit masks only for proven compatible positive rules. Retain full counters for repeats and separate veto state. Reject bitmap clearing or cache costs on ordinary inputs. |
| Hybrid automaton | All existing scanners remain transition-bound on broad workloads | Prototype dense shallow transitions with compact deeper states. Preserve failure links, overlapping outputs, pattern IDs and bounds. Compare against the strongest existing backend under equal and expanded memory budgets. Reject a maintenance-heavy marginal win. |

Do not implement the whole table by default. Re-rank after each result. SIMD and unsafe Rust are allowed when the portable path, CPU checks, safety argument and differential tests are present. Keep all concurrency decisions outside the single-core executor.

## Verification and decision rules

- **Correctness first.** Run forced routes against the frozen implementation and a small independent exhaustive reference for generated cases. Compare sorted rule identities with multiplicity, valid any membership, exact first winner and range, appended buffers, callback stopping, transform bytes and serial/parallel batch outputs. Test same IDs across pipelines, empty text, crossing UTF-8 boundaries, overlapping matches, late vetoes and independent adjacent documents. Add a minimal deterministic test for each defect. Never regenerate pinned proofs to hide differences.
- **Development loop.** Run focused tests and just test-quick, profile the target, then just bench-quick. Use just bench for promotion. Use just bench-full after a candidate is frozen. Dev selects policy. Holdout checks generalization. If a holdout informs tuning, mark it as explored and reserve fresh validation data before claiming generalization.
- **Comparison.** Alternate baseline and candidate order over at least three paired runs for decisions. Require matching proof and workload metadata. If the harness changes, rerun both versions with the same harness. Report medians, spread, absolute delta and baseline/candidate ratios per goal and workload family. Repeat unstable cases. Separate construction, single-text latency, serial batch docs/s and parallel scaling. Report worker count and efficiency as parallel throughput divided by serial batch throughput and worker count.
- **Suggested acceptance bar.** Prefer a repeatable gain around 10% or more on a common workload family, or a substantial absolute saving on a demonstrated hotspot. Investigate repeatable regressions above 5% with meaningful absolute cost. A few ns on a tiny isolated fixture do not justify a special branch. Small broad simplifications may ship at parity. Report memory and compile-time costs alongside speed. These thresholds guide review, not automatic pass/fail tests.
- **Release check.** Run just fmt-check, just lint-check, just test, the script tests from M0, just fuzz-smoke for changed parsing or unsafe scan paths, and a final full benchmark. Rebuild Python, Java and C through just test. Check default, serde and all features. Test concurrent readers and the explicit parallel path separately. The initial performance target is Apple Silicon. Report untested platforms honestly.
- **Rollback.** Use one independently revertible commit per accepted optimization. Keep a fully correct primary path. Remove losing code and temporary knobs, retain useful differential tests. Update DESIGN.md only for shipped architectural changes. Keep the public interface and the existing three benchmark tiers stable.

## Continuous execution and review

For each experiment, profile or isolate a cost, state a falsifiable hypothesis and estimate its reach. Build the smallest comparison, prove correctness, then time it. Keep, simplify or revert the change. A failed experiment rules out a direction and frees the next one to start. After M1 report current versus best fixed, per-goal and oracle performance, then run the best justified next experiment. Report milestones without pausing for approval.

**Report after each meaningful result.** In Chinese, briefly explain the bottleneck, supporting evidence, change, before/after numbers and cumulative speedup against frozen v2. Include regressions, memory, build time, complexity, correctness checks, the decision and the next hypothesis with its rationale. Mark unmeasured costs explicitly. A simple repeatable 5% win can be useful. Avoid extra branches for rare inputs or a few nanoseconds. Never optimize for a target multiplier.

**Keep a research log.** Append concise entries to `scripts/bench_records/v3/PROGRESS.md` (ignored locally). Record revisions, commands, fixture and proof hashes, profile and timing paths, decisive numbers, rejected approaches, unresolved risks and the next action. Read it when resuming and verify it against Git. Summarize durable conclusions in commit messages and the final report. Keep experiment history out of DESIGN.md.

**Every 3–5 meaningful experiments**, including rejected ones, pause implementation for an architecture review. Reassess the following questions, record the decision, remove redundant code and continue autonomously.

1. If designing from scratch today, would we choose this architecture?
2. What costly work can disappear entirely?
3. Could another algorithm beat further tuning of this one?
4. Where would more precomputation or memory buy meaningful speed?
5. Is an existing design hiding a simpler solution?
6. What speed and complexity would we lose by deleting a recent module?
7. Has the most valuable remaining problem changed?

## Completion and handoff

When the initial plan runs out, inspect the latest profiles and revisit the assumptions above. Pursue newly discovered high-value opportunities. Close the goal only after checking all of the following.

- M0 and M1 have reproducible results. Each major remaining direction has a measured outcome or a specific evidence-based reason to defer it. Remaining gains are marginal, narrow or disproportionately complex.
- Every retained change passes the verification rules above. An independent architecture and code review has checked the combined result, with cleanup and retesting complete. Use a separate reviewer when available, otherwise perform a fresh review against the frozen diff.
- Rust feature combinations, Python, Java, C, script tests, relevant fuzzing, lint, documentation and final full benchmarks pass. Record outstanding failures honestly and keep working on fixable issues.
- README and DESIGN.md match the shipped behavior. Keep DESIGN.md concise and in English, with ASCII or Mermaid diagrams explaining the final architecture and performance principles. Commit all accepted work locally.
- Deliver a v2 versus v3 report by query and workload family, including absolute timings, ratios, build time, memory, architectural changes, regressions, rejected designs, limitations and future work. Include exact revisions and reproduction commands.

On a quota pause or unavoidable blocker, label the work incomplete. Record the current branch and commit, pending changes, last successful checks, remaining risks and the next command. Resume from that checkpoint.
