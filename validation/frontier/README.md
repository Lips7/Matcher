# Earliest positive proofs for long mixed queries

Independent experiment on 59ba90e403359fd94dc523357db5c824bf598e23. The query asks for one minimum (source start, source end, rule ID). Every satisfying rule starts at some positive occurrence, including the first partial count and a conjunction term that does not nominate the rule. A reverse map for those occurrences makes several forms of direct proof possible. This package records experimental versions through **bound**. Subsequent integration and tuning have separate results.

## Snapshots and proof

Apply one full patch to the baseline. **bound-checked.patch** and **bound-with-tests.patch** are identical. These and **compact-with-tests.patch** apply unchanged to 13c17aee. The incremental **compact-to-bound.patch** includes test changes. **compact-to-bound-engine.patch** contains only the query changes. The optional **design.patch** describes bound on 13c17aee. **extended.patch** is a separate experimental bench adapter for both sides. It has no engine changes.

* **first.patch** normalized the full view, checked 256 projected bytes and stored secondary spellings per owner. **first-with-tests.patch** adds tests. The initial screening in review.md and its two Python scripts used approximate parsing and known archived panels. See first-review.md for an independent review of that first version.
* **defer.patch** uses a UTF-8 prefix of at most 128 source bytes and defers suffix projection. At least three quarters of positive uses must have unique owners with supported completions.
* **compact.patch** adds a pooled spelling store keyed by fact and reuses safe normalization barriers. Use **compact-with-tests.patch** for regression tests.
* **bound-timed.patch** records the exact timing source. Its test expectations predate the new fallback policy. Use **bound-checked.patch** for tests. Engine code is identical. A lone conjunction must complete in the prefix. Several competing veto-only checks keep the ordinary scan. ASCII suffixes use the existing normalization resume path.

Only joined raw and NORMALIZE groups with nonempty replacements, keys up to 64 bytes and input of at least 4096 bytes can enter. A negative-only fact cannot supply the start. Shared or unsupported positive uses lower an exclusive source bound. The initial bound is the source start of the projected byte one maximum key width before the prefix cut. Every unseen hit ends later than the prefix. Strict comparison also excludes ties inside an expansion and leaves a right neighbor for guarded hits. Raw spellings are checked in the original document. Up to four distinct owners retain their earliest (source start, source end, occurrence offset), and evictions lower the bound. Evaluate before the bound in source order, comparing every winning tie by end and ID. Supported completions are a single satisfied positive, an overlapping second occurrence from the first offset plus one byte, one other unguarded required spelling or one unguarded veto. Veto checks require the entire relevant view. Uncertainty returns to the existing engine. No partial evidence is published.

## Findings

Time changes below are relative to the same release executable on a shared x86-64 EPYC host. Negative means lower cost. Two independent process pairs, four ABBA or BAAB blocks each, equal pass counts, 3 ms target and CPU 0. Each panel reused an A/A run. A direction flag requires both CPU and wall times of both pairs to exceed that clock's 90th percentile absolute A/A log drift in the same direction. Flags are descriptive. Raw worker proofs and schedules are in runs/. See results/environment.txt, results/labels, results/summary.txt and the per-panel breakdowns, including increases.

| Panel | Fixtures | Compact CPU | Bound CPU | Bound wall | Bound lower / higher |
|---|---:|---:|---:|---:|---:|
| Nine archived long find panels | 129 | −54.98% | −55.02% | −57.07% | 70 / 2 |
| novel-s | 12 | −75.36% | −76.06% | −77.70% | 12 / 0 |
| novel-hold-s | 21 | −85.48% | −84.56% | −86.40% | 21 / 0 |
| natural-other | 30 | −68.69% | −69.69% | −71.51% | 25 / 0 |
| natural-cjk | 18 | −43.15% | −44.21% | −45.75% | 10 / 0 |
| rules-eval | 24 | −0.87% | +0.26% | +0.35% | 0 / 2 |
| core, separate | 28 | −0.10% | +0.32% | +0.96% | 0 / 1 |
| structural, separate | 64 | −39.51% | −54.32% | −55.48% | 32 / 6 |
| structural-other, separate | 64 | −33.39% | −44.16% | −45.03% | 16 / 28 |

The nine-panel aggregate includes language-s, fresh-eval, confirm-eval and hold-eval. CPU by equal per-fixture unit mix was −56.69% and by complete replay −57.21% for bound. The panels favor matches, share text and were inspected during design, including those named hold. They do not establish traffic weights or blind generalization. The initial version cost +24.48% CPU on rules-eval. On compact, the shorter CJK control cost +3.13% with four increases, build CPU ranged from −3.67% to +3.56% across three panels, and 33 long batch_find fixtures used 82.39% less CPU. The bound series did not repeat those controls.

**Counterexamples matter.** On structural, incomplete conjunctions went from +64.43% to +8.85% and late veto failures from +80.36% to +6.31%. All six bound increases were on 4 KiB, 64-rule cases. On structural-other, local conjunctions improved from −56.96% to −95.20%, while a sole late counterpart went from −50.85% to +14.98% and four allowed vetoes from −51.06% to +11.43%. Several incomplete counts cost +58.88% even on bound. The additional families ending in “ing” use the same recipes on the original missing-term rows, which already contain a first positive. These are related controls. Bound still permits up to four whole-text secondary searches. Test a cumulative budget and measure missed opportunities for late matches. Sparse prefix filters could defer proof setup until the ordinary scanner delivers a positive, retaining ordinary prefix evidence on failure.

## Validation and replay

The compact and bound library suites passed 279 and 280 tests respectively. Both passed Clippy on the library and tests with warnings denied. The standalone diagnostic compares find and every successful direct proof against the minimum full result. Both contracts share parsing and normalization. Of 16,384 long generated rows over 256 dictionaries, 16,320 tried the probe and 5,906 settled directly on bound (6,540 compact), with no differences. The generator stresses projected cuts and expansions, raw case, guard boundaries, delayed vetoes, alternative endpoints, overlapping counts and remapped keys. The archived external rows including core gave 1,831 probes in 2,699 rows, 1,191 direct successes on bound and 1,227 on compact. The largest observed additional retained table was 71,474 bytes, including 12 bytes per fact, a 32-byte header and pooled spellings. This excludes the optional dictionary pointer, allocator overhead and construction temporaries.

From a checkout with PACKAGE set to this directory's absolute path, run the following commands.

```sh
(cd "$PACKAGE" && sha256sum -c --quiet SHA256SUMS)
PYTHONPATH=scripts/perf python3 -B "$PACKAGE/report.py" | cmp - "$PACKAGE/results/summary.txt"
python3 -B "$PACKAGE/coverage.py" defer compact bound | cmp - "$PACKAGE/results/coverage.txt"
```

For a clean, private trial checkout at the baseline, apply bound-checked.patch and run the checks below. The diagnostics script temporarily appends ignored tests and restores files on exit. Pass an optional scratch root for the archived row diagnostics with paths listed in activation-compact.rs. Omit it to run the generated cases alone.

```sh
git apply "$PACKAGE/bound-checked.patch"
cargo test --locked -p matcher_rs --lib
cargo clippy --locked -p matcher_rs --lib --tests -- -D warnings
python3 -B "$PACKAGE/diagnostics.py"
```

Apply extended.patch to the trial and to a separate baseline checkout. Build each with a distinct target directory using the following command, retaining separate copies of the executable named in the profile compiler-artifact record.

```sh
cargo build --locked --profile bench -p matcher_rs --bench profile --message-format=json-render-diagnostics
```

With BASE and TRIAL set to those executables and OUT set to a fresh directory, generate both stress panels once and replay them. Select an available CPU. The original files and both generated plans were checked byte-for-byte against regeneration.

```sh
mkdir -p "$OUT"
python3 -B "$PACKAGE/structural.py" "$OUT/data" | cmp - "$PACKAGE/plans/structural.txt"
python3 -B "$PACKAGE/other-structural.py" "$OUT/data" | cmp - "$PACKAGE/plans/structural-other.txt"
python3 -B "$PACKAGE/replay.py" structural "$BASE" "$TRIAL" "$OUT/data" "$OUT/run1" --cpu 0
python3 -B "$PACKAGE/replay.py" structural-other "$BASE" "$TRIAL" "$OUT/data" "$OUT/run2" --cpu 0
```

For other plans use the directory containing external/ recorded in results/labels. Original scratch roots are local provenance. This packet contains no third-party corpus or compiled executable. Historical screening scripts use local absolute paths. The archived summaries can be rebuilt without those files.
