# Scalar zero-label bypass on 4c093421

**No correctness blocker.** The four-line change in `../main/miss.patch` is a general identity of this scalar DFA. It adds one per-scalar branch and has no footprint or compiler-plan cost. I would retain it if equal-width held-out controls exclude a material loss for mixed same-script text.

## Proof and consumers

- The scalar trie rejects empty words, assigns each distinct symbol a strictly positive label and reserves zero for missing symbols. Even a literal NUL gets a real label when present. Rows start at zero in increasing depth order, so the root has offset zero. The zero-filled array gets direct edges only for genuine labels. Failure completion visits columns `1..stride`. A leaf borrows its failure row. Consequently every live row `r` satisfies `cells[r + 0] == 0`.
- At each iteration entry, state is a row offset. Complemented reports are handled immediately and either stop the walk or restore `report.row`. The old zero transition emitted nothing and set state to zero. The new branch does exactly this after consuming the entire UTF-8 scalar. Keeping the old state on a miss would spuriously cross an absent character. The next report and its source byte offset, the entire suffix output list, and every callback break therefore agree by induction.
- `Charwise::build` feeds ordinary raw or transformed scalar text. First and earliest use the same first report. Live-prefix refinement uses the unchanged sparse step. Complete scans enumerate every suffix. Byte tries, sparse scalar tries, lead-filter rejections and auxiliary byte DFA scans never enter this branch.
- The remapped joint producer in `compiler/group.rs` can also build `Normalized` over sorted keys. The ALIAS walk checks PROJECT first. A width-preserving alias receives its mapped label. A nonempty expansion all of whose output scalars are absent can only reset the automaton. Relevant expansions, deletions and width changes that may match require projection, as do mapped supplementary scalars. Unmapped supplementary scalars reset. The first projection cut and all earlier callbacks keep their source offsets. This proof depends only on the completed label table and remains valid as mappings change.

`miss-review.patch` adds a direct dense/sparse ordinary and alias test. It interrupts an active prefix, clears a borrowed suffix row after a report, checks the inert ß expansion and source coordinates, compares BMP, supplementary and partially relevant expansion barriers, and stops before the suffix callback at a tied end. The test is isolated in `miss-test`. Rustfmt, `git diff --check` and `git apply --check --cached` together with the implementation patch passed. No compilation, matcher or timing run was performed.

## Existing measurement and limits

`python3 -B miss-review.py` reads the archived matcher-ongoing-01 unseen trace, local unseen inputs and `trials/runs` A/A and miss TSVs. See `miss-review.txt`. It reconstructs start skips and scanned scalars and checks bytes and zero counts against every traced scalar walk. Route attribution uses is_match for witness/earliest and find_all_into for exhaustive calls, including corresponding batch wrappers. These are inferred routes for the current binaries. Walk counts below refer only to the two actual archived trace APIs.

| Group | Cells per panel | Single geometric CPU | Batch geometric CPU |
|---|---:|---:|---:|
| Dense scalar exposed | 128 | −10.94% | −10.77% |
| Auxiliary and other inactive | 52 | −1.07% | −0.75% |
| All | 180 | −8.31% | −8.04% |

Of 57 single cells clearing the A/A reference in both clocks, 56 faster cells were exposed. None were flagged slower. Active 1,024-word first calls gained 15.74%, active 192-word first calls 3.83%. The active single cells account for 16.62% of baseline CPU with one document per cell. Under that weighting, the **whole measured panel** changed by −3.00%. The inactive movements can include code layout and process effects. These repeated inputs do not give a production traffic estimate.

Observed zero rates were 5,435/34,084 (15.95%) witness and 25,576/155,972 (16.40%) exhaustive. Respectively 90.36% and 95.58% of those zeros were ASCII and 73.80% and 77.15% were spaces. UTF-8 width decoding already distinguishes ASCII, so branch prediction may be unusually favorable. Zero-free continuous text still pays an additional test. Mixed scripts, partially covered alphabets and unpredictable same-width missing symbols can create expensive mispredictions, especially for a hot small DFA. A known but noninitial character may have a valid continuation from a live row. Extending the bypass to all such symbols would be unsafe.

## Optional controlled challenge

Run `python3 -B miss-review.controls.py /new/directory` to generate external data and a shuffled cases.txt. Dry-run construction passed. The 40 fixtures use the real 192/1,024 Bulgarian and Tamil dictionaries and 96 rows each, under the auxiliary threshold. Half the documents have a fixed late positive suffix. The others miss. In root controls, change a known noninitial scalar to an absent scalar at the same UTF-8 width. In live controls, precede each replacement with a starter whose bigram has no dictionary prefix. Every pair ends in the same root state, no intervening report, since no dictionary has a single-scalar word and neither replacement is a starter. Thus the state sequence and hits are invariant.

Compare known, all absent, shuffled quarter, shuffled half and clustered half of eligible slots. The live arm has one eligible slot in two. The half versus clustered pair holds label counts fixed. These synthetic controls isolate a plausible downside and should be interpreted alongside held-out natural text, including scripts without spaces and other architectures. Avoid rank, script or language dispatch.
