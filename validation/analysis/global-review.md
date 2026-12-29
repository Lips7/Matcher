# Independent global owner-list audit

**No wrong-result counterexample found.** I verified that `next/global-all.patch` matches the engine and tests in `main/global` against df9e0c06 (SHA-256 prefix c6c497fc). I used source inspection, existing logs and the test generator's draw schedule without building or timing either worker.

## Admission and ownership

- A successful `JointFold(p)` builds one group with the same nonempty pipeline p. The check in `compiler/frontier.rs:54–62` permits only NONE or NORMALIZE, so a joint DIACRITIC, VARIANT or multi-stage pipeline cannot enter. An unsuccessful joint build resets both the plan and the fact layout. A remapped dictionary is created only for raw and NORMALIZE rules and covers all their postings.
- In independent groups every rule must have exactly the group's transform. NONE and NORMALIZE each have a single scope, so no companion or simplified pipeline can hide an occurrence. Every selected group must have targets, excluding literal-only or anchor-only dictionaries with missing evidence. The query and compiler select the same remapped dictionary when present and otherwise the original groups. They never mix an identity subset into the proof.
- Compiling after the input plan but before `Layout::finish` is correct. Input-plan construction may revisit a term, but equality includes its scope pair, alternatives with guards, and threshold. The same raw and normalized bytes cannot merge counts. A veto and positive in one scope may share a fact. The reverse map scans positive uses independently of posting order. The later nominee swap does not renumber facts.

## Cross-group proof

Each group's cutoff is mapped to a **source** start before taking the minimum. That limit only decreases. A raw candidate collected before a narrower transformed bound is ignored at final resolution if it no longer qualifies. Eviction lowers the same bound, and equal starts at the bound cannot win. Neither scan order nor projected byte differences can let a later candidate escape. A normalized hit has exactly one applicable NORMALIZE group. A raw candidate ignores any previously allocated normalized view. Full-view repeat lookup reopens the first occurrence before advancing one byte, preserving overlaps and changes of projection coordinates.

## Simplification and checks

Use a single source-transform allowlist for NONE and NORMALIZE and keep the per-group pipeline, target and width checks. This removes the joined exception and makes the invariant local. The later `contracts` branch already uses this reduction. The original whole-input non-ASCII requirement check is absent in global. A joined dictionary with mandatory non-ASCII terms and ASCII partial positives could now do speculative searches on an impossible ASCII document. A prefix-only ASCII test would be unsound.

The archived global unit log recorded 285 passing tests and four ignored diagnostics. All four separate diagnostic runs succeeded. The original split generator included alternatives that enable a joined index. Reproducing its deterministic draws gave exactly the logged shape counts and only **six of 256 dictionaries without alternatives**. Do not count those 16,384 rows as wholly independent-group checks. For the unguarded split variant verify `groups.len() == 2`, `remapped().is_none()` and `starts.is_some()`. The newer contracts branch built a remapped full scanner for all 256 corrected dictionaries while retaining two original groups.

The subsequent corrected global run in `next/actual-split.log` asserted those conditions on all 256 dictionaries. It passed 16,384 rows with 7,613 direct successes. I verified matching content for all six production files in global-all. The diagnostic checkout additionally contained a separate Boolean witness change in `query/evaluate.rs`, outside this first-range query.

Focused cases in `next/extra-guards.rs` test separate veto scopes and a long transformed spelling crossing the raw cutoff. Run these against global itself if choosing that architecture. Add one rejection check with guarded raw `\bcat\b` and DIACRITIC `\bcafe\b`. Verify the joint pipeline exists and the shortcut is absent.

The archived cooccurrence CPU changes were −63.20% for find, −63.47% for batch_find and approximately flat for Boolean calls. This supports keeping the independent-group option. It does not establish a gain for sparse misses.
