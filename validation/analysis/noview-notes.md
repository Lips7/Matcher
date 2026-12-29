# Full ID scans on joined expression dictionaries

**Recommendation — prioritize the 12-line noview-simple.patch.** The 20-line noview.patch also handles guarded and counted exact views. Both stand alone against ef4d3fc5. The simple variant uses only presence_ids. Both leave compiler layout and witness, position and batch interfaces intact. My tests used CPU 0 without timing workers. Release figures below come from the independent archived comparison.

## 1. Reuse the ordinary evaluator when one spelling is exact for both scopes

The compiler already supplies a complete target row for a joined spelling. Recreating a mask or another posting table is unnecessary. For complete IDs, a borrowed, unremapped, non-folded view gives precisely the same bytes for both kinds of target. The non-ASCII barrier can ignore irrelevant ASCII edits only where the builder has proved the key and guard constraints. For a case-folded DFA, borrowing alone is insufficient. The prototype additionally requires an ASCII input with no uppercase bytes. It skips independent start plans to retain the existing quads scanner.

Under those conditions use expression_ids with the same source and view and no deferred veto. For unconditional threshold-one conditions, presence_ids already calls group_ids. Its Seen state folds duplicate spelling hits and notifies the existing nomination table only on the first occurrence. Large dictionaries use the same generation bitmap as before. There is no 64-rule limit. Buffered DFA lanes can omit per-hit starts and unordered hits are safe here. Other backends can still compute incidental offsets inside their own scanners. Counted or guarded rows use ordinary evidence delivery, preserving local endpoints and counts but omitting all source remapping and scope checks. All-veto witnesses converted internally to exhaustive IDs still populate scratch.ids.

The independent cooccur-guard-noview report found +17.82% CPU on ka-5120-blended/match_ids_into. Fourteen of its 18 documents take ordinary guarded dispatch, containing 4,020 per-hit guard/count callbacks. The original long-document path could retire a spelling after proving every subscriber. Ordinary expression dispatch can revisit it, so keep guarded groups on their original branch pending independent evidence. Two other APIs moved on the same fixture, which also warrants retesting for layout effects.

The main cost risks are preflighting lowercase ASCII, bitmap promotion and repeated guard or count checks. The old long-document retire path could already suppress some duplicates. A presence-only control drops the preflight and other dispatch changes. On the tested rows it retains every observed ID-only activation. If counts matter, one existing builder local named unguarded could be persisted as a boolean. An additional ID-only counted route then requires group.unguarded, a full query without deferred veto and no independent start plan. Keep begin_group, route limits and threshold increments for every occurrence. Never use Seen for counted conditions.

|Panel|Compared documents|Eligible|ID-only subset|ID hits → distinct spelling visits|
|---|---:|---:|---:|---:|
|scale|1,552|624|624|14,563 → 5,887|
|cooccur, 512 rules|1,976|1,112|566|116,960 → 40,030|
|blind|7,272|0|0|0|
|extra|288|0|0|0|
|fresh|1,354|0|0|0|

All 12,442 sorted ID vectors agreed with the same build disabling the new branch. On cooccur, 283 of the eligible documents were counted and 263 blended. The remaining 566 eligible docs split between positive pairs and vetoes. The 128-rule distributed scale group used the ID-only branch on 172 documents. No panel triggered the lowercase ASCII preflight. The 512-rule panel had 84,028 entries to the old raw spelling branch, leaving 27,370 after the change. These counts include very cheap unchanged checks. Old buffered retirement means the distinct-hit ratio cannot be interpreted as a callback speedup. The independent fourth/results/scale-ids-noview archive records −4.76% CPU overall and 14 repeatable reductions with no increases. Blind had no active routes and should be considered a layout/noise control.

## 2. Defer mapping until source coordinates matter

Normalization changes, uppercase raw impostors and guarded terms defeat a universal ID-only shortcut. A byte DFA sees the same key for raw cat and folded CAT. A word guard can accept cat and reject bobcat. An ID alone cannot recover these distinctions. On changed inputs, avoid computing source coordinates for a transformed-only hit unless a cut is active. In scan_folded, retain an optional range local to the hit. Populate it on entry if prefix, consumed != 0 or a position goal requires ownership or locations. Compute it lazily on the first raw subscriber otherwise. A transformed guard only needs the original view span in the transformed text. The old target approval, counting, retirement and nominations stay intact.

For dense repeated raw hits the same idea can skip an already approved target before checking a source range, using the existing generation-checked fact bitmap on full IDs only. Do not suppress evidence after the first occurrence of an unapproved spelling. A later raw spelling, boundary or count can still decide it. Do not skip an entire suffix chain based on one target. Keep all position and witness logic unchanged. Extra per-hit tests can outweigh savings on sparse or identity inputs. Limit such an experiment to nonidentity offsets. In this audit the first route left all 4,230 mapped scale occurrences and all 25,890 cooccur mapped occurrences untouched. The prior scale audit found just 1.1 raw checks for 47.9 mapped hits per long Armenian 8-rule document. This is the most favorable known shape for delayed mapping. It is a second hypothesis, without measured results.

## Reproduction

noview-audit.tsv gives all 273 fixture rows. noview-audit.py injects the diagnostic from noview-audit.rs using the saved source copies in this directory. It is for a private test checkout only. Compile from noview-try with the shared tool environment loaded and run the following.

```sh
taskset -c 0 python3 -B ../noview-audit.py
CARGO_TARGET_DIR=/workspace/scratch/fact-check-target taskset -c 0 cargo test --offline --locked -p matcher_rs --lib query::nv_diag::compare -- --exact --nocapture
taskset -c 0 python3 -B ../noview-report.py
```

The delivered private tree excludes test instrumentation. Source, tests and diagnostics are separate. Per-row counters cover scan_folded and the uncounted shortcut. They omit scalar-alias hits that finish before projection and are descriptive, not timing estimates.

noview-tests.log records 290 passing library tests for the broad prototype, including the new differential check against positional results in noview-tests.patch. noview-simple.log records three evaluator tests passing after applying only noview-simple.patch and noview-tests.patch to the base. The full fixture toggle exercise used the broad prototype. The simple variant's 1,190 presence-only activations are inferred from that exercise by retaining the unguarded, non-folded branch.
