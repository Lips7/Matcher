# Review of independent and joint first-match proofs

Base `df9e0c06198a6a27167c21f813e0149226904a20`. I reviewed `global-all.patch` (SHA-256 prefix `c6c497fcc434`), `joint-all.patch` (`dbd451de447d`) and `closed-raw.patch` (`357a986852ee`). This is a source review and reanalysis of archived measurements. I did no builds or timings.

**I found no wrong-result case in global plus closed-raw.** Global is the safer choice of the two original variants for mixed callers who care about individual Boolean queries. Joint has stronger aggregate performance for the four contracts at equal weight. The newer contracts variant looks like a better direction than either, subject to validation on misses, small dictionaries and construction costs.

## Why the global proof holds

1. `Starts::compile` and `Compiled::check_starts` choose the same remapped index when present and otherwise use the original groups. The joint plan has one group covering both scopes. For independent groups, the allowed transforms and rule-to-pipeline equality exclude companion evidence. A scope with missing postings or a key longer than 64 bytes disables the shortcut. It does not use an identity or reduced subset as a complete posting list. Keep the check on nonempty normalization, because deletions can change which source boundaries remain visible.
2. The compiler visits every positive use, even if a fact was first registered as a veto. Fact equality includes the view pair, threshold and guarded alternatives. `Layout::finish` subsequently swaps the nominated term within rules while preserving fact IDs. Any ambiguous or unsupported positive occurrence lowers the exclusive bound for a shortcut, forcing fallback for candidates at the same or a later start. Negative-only facts cannot start a match.
3. For a flat prefix of length P and maximum pattern width W, an unseen match must end after P and therefore begin after P − W. Mapping the cutoff to its earliest source boundary and using a strict inequality excludes expansion ties and leaves a right neighbor for transformed guards. Taking the minimum across scopes and rechecking the final bound prevents a raw candidate from surviving a tighter normalized cutoff. Eviction of a fifth owner lowers the bound too, including when several owners tie at the same source start.
4. A retained owner's minimum candidate key is a lower bound on its final `(start, end, id)`. A single required first occurrence or a second overlapping occurrence can only extend the end. A veto invalidates the whole candidate. Only singleton unguarded secondary spellings qualify. For a repeat, reopening the first occurrence in the exact full view before advancing one byte handles overlapping hits and offsets changed by a previously ignored edit. A later candidate can improve a resolved key only at the same start. This justifies comparing only end and ID when updating the best resolved answer.
5. Raw hits are checked against original bytes before their guards. A retained normalized projection is ignored by raw secondary lookups. Skipping edits that replace scalars with nonempty ASCII is valid only for the existing non-ASCII key barrier and guard restrictions. Future deletions, multiple transformed pipelines, or empty patterns would need another proof.

## Why closed-raw is independent

The extra check runs inside `query/evaluate.rs::search` only when looking for one witness, after an original raw group finishes and the compiled object has a remapped index. That input plan requires a raw group followed by a normalized group. Each original rule belongs to a single scope. All its vetoes have been checked once its scope is complete. Matching a pending raw nomination can therefore end the query. If no nomination succeeds, discarding the raw bitmap, nominations and live waiting slots loses no fact usable by the normalized group. Local masks and anchors already handle their own witnesses. Enumeration with an output buffer bypasses the new branch. The first-range shortcut only reads the compiled owner plan and uses recyclable projection storage. It contributes no query facts to this branch.

`find_any` may choose a different valid ID when both scopes succeed. The API permits this. A complete raw group with many incomplete nominations followed by an immediate normalized hit may pay for an extra walk. Never generalize the branch to arbitrary raw groups. In the DELETE test, `Foo…S.T.O.P` can still supply the veto for `\bFoo\b~STOP` in the companion view.

## Evidence and a coverage correction

The `global-tests` checkout includes the separate closed-raw change. `global-ut.log` recorded 285 passing tests and four ignored diagnostics. `global-oracle.log` ran the four long-input diagnostics against the minimum of all ranges. Its original split generator admitted kind 5, an alternative that re-enables joined scanning. Replaying its deterministic choices left only 6 of 256 dictionaries without alternatives, or 384 truly separate rows. The corrected test in `actual-split.log` asserts two groups, no joint or remapped group and an admitted shortcut on every dictionary. It passed 16,384 rows with 14,312 matches and 7,613 direct successes. This corrects the original coverage gap. The generated range checks give no direct evidence about Boolean witnesses. The two focused tests in `tests/unit/query/evaluate.rs` exercise late exact vetoes, a changed-case normalized match, valid ID membership and a DELETE companion.

The global timing worker under `../main/global` contains global alone. Its results cannot be attributed to the combination with closed-raw. Measurements below compare each worker with its paired release baseline. They are not a direct race between the two workers.

## Four single-query contracts

I aggregated the archived `cooccur`, `cooccur-bool`, `cooccur-list` and `cooccur-guard` TSVs with `summary.report`. These cover 92 fixtures × 4 contracts. Percentages are changes in cost. Negative values are faster. Unit CPU uses baseline costs for an equal number of operations. Direction counts are descriptive flags under the panel's own A/A drift rule.

| Worker | Contract | Geometric CPU | Geometric wall | Unit CPU | Replay CPU | Lower / higher |
|---|---|---:|---:|---:|---:|---:|
| Joint | All four | −32.66% | −33.69% | −33.78% | −32.95% | 222 / 33 |
| Global | All four | −21.97% | −22.85% | −19.66% | −18.48% | 63 / 5 |
| Joint | find | −70.77% | −72.42% | −73.61% | −70.52% | 82 / 0 |
| Global | find | −63.20% | −65.44% | −65.06% | −60.88% | 59 / 1 |
| Joint | is_match | +5.59% | +5.77% | −7.80% | −7.57% | 14 / 26 |
| Global | is_match | +0.41% | +1.04% | −0.44% | +0.41% | 2 / 1 |
| Joint | match_ids_into | −15.39% | −15.52% | −14.17% | −14.21% | 58 / 6 |
| Global | match_ids_into | −0.52% | +0.36% | −0.38% | −0.24% | 2 / 0 |
| Joint | find_all_into | −21.25% | −21.53% | −19.86% | −20.05% | 68 / 1 |
| Global | find_all_into | +0.83% | +1.08% | −0.40% | −0.34% | 0 / 3 |

**The count regression cannot be loss of rule masks.** The generator produces 84 fixtures with 512 rules and eight with 291, split across two scopes. Every scope has at least 145 rules. Masks have a 64-rule ceiling and also require threshold one. The planner change in joint allows stable, unguarded counts and conjunctions to replace their independent raw index with a shared projected scan. An independent raw witness may finish on the second exact hit before normalization. This is the likely explanation for the count-specific regression. The unguarded 23 count cells show +30.43% geometric CPU, +30.45% unit CPU, +31.29% wall and 0 / 15 direction flags for joint. Global yields −0.99% geometric CPU, −0.90% unit CPU and 0 / 0 flags. Pair booleans are +7.76% and +1.19% respectively. Veto booleans are −12.96% and −0.19%. Expensive veto rows explain why joint's cost-weighted witness aggregate is favorable despite many higher cells. These panels cannot establish a typical production mix.

## Recommended direction and counterexamples

The newer `contracts-all.patch` (`eebdea798b74`) implements the useful separation. Keep the original raw and normalized plans for early witnesses. Within the existing merged-index budget, allow an additional normalized index for full scans. Stable spellings use the regular joint compiler, and changed spellings retain raw verification. Keep the existing fanout veto. Preserve the closed-raw condition on the original two scopes. Use the same combined dictionary at compilation and query time for the first-range proof. This keeps the semantics of the above argument even where a newer remapped index has no raw spelling table.

Initial completed contracts panels support this split. Over all 92 `find` rows CPU is −70.35%. Across the same 23 rows per unguarded Boolean family, counts are +2.32%, pairs −0.12% and vetoes −66.16%. The 69 unguarded list rows per API show −20.57% for ID enumeration and −27.24% for all ranges. Compare these last two only against the same subset. `contracts-oracle.log` passes its corrected split generator with 256 remapped dictionaries and 7,639 direct successes. The corrected global test covers the separate fallback.

Before selecting a general default, retain these controls.

- Measure 32, 64 and 65 rules per scope with threshold-one local masks. Include a threshold-two raw repetition near byte zero, no raw hit, an immediate normalized hit, a late normalized hit and all-veto dictionaries. Check the construction and memory cost of keeping the extra index. Include high fanout where local anchors should survive.
- Stress repeated failed candidates. Global's `structural` blocked64 and missing64 cost +75.45% and +55.24% CPU. `structural-other` overlap64 and overlaping64 cost +95.14% and +103.64%. A 128-byte head bounds nomination work only. Up to four whole-document secondary searches, a normalized projection and the ordinary fallback remain possible. One shared whole-document search allowance is a sensible control to compare. Check a second plausible winner behind a rejected early one.
- Restore the existing all-rules mandatory non-ASCII rejection for a joined/remapped group when appropriate. Testing only the head would be unsound. A required non-ASCII term can first appear near the end. A single independent group's rejection cannot discard a candidate from the other.
- Keep raw `Cat~STOP` versus normalized `cat&after` on `Cat…after STOP` and `Cat…after stop`, raw `ß~end` versus normalized `s{2,}`, and transformed expansions across the cutoff. Check raw and normalized candidates tied on start, end and then ID, and pattern widths of 64 and 65. Require the intended planner state before claiming coverage.

To reproduce the table from this directory, use the archived TSVs and the repository performance helper.

```sh
PYTHONPATH=/workspace/Matcher/scripts/perf python3 -B - <<'PY'
from summary import report
mix = 'cooccur cooccur-list cooccur-bool cooccur-guard'
for worker in ('joint', 'global'):
    report(worker + ' all', mix, worker)
    for api in ('find', 'is_match', 'match_ids_into', 'find_all_into'):
        report(worker + ' ' + api, mix, worker, select=lambda k: k.endswith('/' + api))
    for family in ('counts', 'pairs', 'except'):
        report(worker + ' ' + family, 'cooccur-bool', worker,
               select=lambda k: '-' + family + '/' in k)
PY
```
