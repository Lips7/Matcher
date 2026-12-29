# Ninth staging schedule audit

Static review of the harnesses, panel plans, and run state at 2026-12-29 19:35 UTC. No benchmark or build was started for this audit.

## Pairing and plan equivalence

- `native_pair.py` interleaves both workers in 4-sample blocks, alternates block order, and reverses launch/sampling order on odd fresh pairs. Its final worker proof check requires equal unit count and proof output for both sides; it also rejects a changed fingerprint across process pairs. `native_report.read` checks paired block order/completeness, CPU, unit count, proof, and the same schedule/signature between control and candidate TSVs.
- Root plans and `integration/plans` match byte-for-byte for all 18 panels the integration harness imports. Their root AA `.done` sources and labels were present. Integration copies the AA TSVs and appends the matching root label before running `joint9` (all groups) and `adjacent9` (the per-ID `testgroup` subset).
- `expanded` and `current` use identical 72-cell plans for `fresh-batch`, `confirm-batch`, and `hold-batch`. Their controls differ intentionally: expanded compares `ax-isolated` with `proof8`; current compares `proof8` with `joint9`. The expanded audit reports six validated TSVs and 216 comparison plus 216 control rows. All six AA/`proof8` run markers exist.
- `quads` and `ends` plans match byte-for-byte for all 11 panels. `quads` measures AA (`proof8` vs itself) and `quad9`; `ends/schedule` waits for those AA rows, copies them into the ends tree, then measures `ends9` against the same AA. This is a sound paired-control reuse design, subject to the same CPU and workload signatures that the report script checks.
- The root plans for `fresh-eval`, `confirm-eval`, `hold-eval`, and `rules-eval` also match the corresponding quads/ends plans. Candidate and control order is explicit in each `results/labels` row.

## Schedule and current progress

- The primary five-worker schedule (`go`) runs IDs 0–4. Each starts only after the corresponding eighth cumulative marker; it measures offset8 on the `early` groups, then blend9 on `early + extra`, with `PAIRS=2`, `MS=3`, `BLOCKS=4`. `retire-run` waits for each primary run and uses the same settings. Integration waits for each retire marker, imports the prior AA controls, and then evaluates joint9/adjacent9.
- Expanded completed its three panels at the 19:32 snapshot. The run was launched around 19:22; it took about 10 minutes, so later three-panel runs should budget roughly that order of time under similar load.
- Current began around 19:32. At the 19:35 snapshot, `fresh-batch-aa.done` existed and `fresh-batch-joint9` was still writing; the other two panels had not started. Based on expanded’s observed duration, allow roughly another 10 minutes for all three current panels, with concurrent system load as a source of variance.
- Integration had all 17 imported AA controls marked done, and three joint9 groups marked done (`natural-other`, `natural-other-batch`, `natural-cjk-batch`); additional joint9 groups were active. Its remaining duration is less predictable because IDs unlock serially on retire-run completion and the panels range from 72 to 544 cells.
- Quads had four AA runs active after `profile-on-quad9` appeared at 19:34; no run was yet marked complete at the snapshot. `profile-on-ends9` did not yet exist. The ends schedule is gated on both `quads/widths.txt` and the successful ends test log; the ends test log already says 300 passed, but quads had not generated widths yet. The quads and ends workers use nice 7 and CPUs 0, 1, 3, and 4.

## Gaps and provenance notes

- Both `quads/go` and `ends/schedule` deliberately enumerate CPUs 0, 1, 3, and 4, omitting CPU 2. This is internally consistent across those stages, but if the intended coverage is all five CPUs, CPU 2 is a missing trial.
- The run labels record CPU ID, panel, control/candidate names, pairs, blocks, and duration, but do not embed executable SHA-256, source revision, or corpus/tree digests. Build JSON logs identify source trees (`quad9`, `ends9`, `joint9`, `proof8`, and `axiom/.../isolated`) and build completion, but are not joined to the TSV labels. Preserve those JSON/build logs and capture binary/data hashes before treating results as independently reproducible.
- Panel routing in each measure script is explicit and the referenced roots exist for sampled families (`flow/data`, `flow/confirm-log/work/data`, `horizon/hold/data`, `continuum/main/unseen/data`, and `rethink/mine/compounds`). The scripts do not hash the routed corpus at run time.
- Resuming after a partial `native_pair.py` invocation is fragile: it opens output TSVs with exclusive-create mode. A killed process can leave a partial TSV without `.done`, and a normal rerun at that path will fail instead of replacing or validating the partial file. Existing files should be checked before resuming.
- `quads`/`ends` only schedule IDs 0, 1, 3, and 4; `integration/go` has cases for all five IDs. No missing panel-to-plan mapping or duplicate cells were found in the audited plans.

## Static outcome

The current AA/candidate schedules are structurally paired, the imported integration controls have matching source panels, and quads-to-ends control reuse has matching plans. The primary follow-ups are to decide whether CPU 2 omission is intentional and to add durable binary/source/data provenance alongside the existing labels.
