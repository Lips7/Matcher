# Scalar label-zero bypass on held-out literals

**Keep the unconditional scalar reset for ordinary input.** The independent 17-language shift panel supports a useful effect wherever this scanner is actually reachable. One extra branch is a reasonable exchange for skipping a dependent load and breaking the transition chain. The measured total improvement depends strongly on the mix of APIs, vocabularies and documents. The same-width trials below are diagnostics only.

## Which paths can change

The shift panel has 68 unique literal dictionaries. In 49, at least one pattern starts with ASCII. None of these can have the 1,024 distinct non-ASCII initials required to fall back to a mixed scalar plan. Six more take PrefixIndex, including both Korean 256-word sets. The remaining 13 satisfy disjoint-scalar admission and fit within the dense table limit. They cover Arabic, Hebrew, Hindi and one Greek set. The allocations range from 40,992 to 595,200 bytes. This models compiler admission on 4c093421, assuming ordinary allocation success.

All dense sets have one to three initial UTF-8 lead bytes and every tested document reaches the first such lead. The nine two-byte-initial sets also fit the auxiliary byte DFA. On medium exhaustive scans these bypass the scalar walk after the start check. This leaves 13 × 2 lengths × 2 first APIs plus 13 × 2 short complete cells plus 4 × 2 medium complete cells, or **86 of 544** for each of single and batch. A Charwise primary index does not expose a batch DFA, so these batch wrappers still dispatch per document.

## Measured impact

The following table compares the paired miss build against on-bounded. Fixture means follow native_report, giving equal weight to each fixture after averaging selected API log ratios. Cell means give equal weight to each API case. The A/A reference is the respective panel's 90th percentile absolute log drift on each clock, with both independent process pairs required in the same direction on both clocks. Counts below are descriptive.

| Cells | N | Fixture CPU | Cell CPU | Fixture wall | Beyond A/A down / up |
|---|---:|---:|---:|---:|---:|
| Single, exposed | 86 | −9.91% | −10.56% | −10.79% | 53 / 1 |
| Single, inactive | 458 | −0.17% | −0.12% | −0.23% | 4 / 5 |
| Single, all | 544 | −1.85% | −1.85% | −2.05% | 57 / 6 |
| Batch, exposed | 86 | −10.61% | −10.80% | −10.54% | 48 / 0 |
| Batch, inactive | 458 | +0.10% | +0.07% | −0.02% | 3 / 3 |
| Batch, all | 544 | −1.73% | −1.73% | −1.81% | 51 / 3 |

All 13 exposed dictionary averages were lower in both single and batch calls. Single first APIs improved 8.99%, exhaustive 12.91%. Gains were larger in the lower-frequency rank-768 sets at both dictionary sizes. Exposed cells represent just 7.82% of single and 9.16% of batch baseline cost with one document per cell. Under that weighting the full shift comparison is −1.37% single and −0.99% batch. The largest flagged increase, Korean medium batch_is_match, is on an unexposed mixed-initial vocabulary. The two process ratios differ substantially (+13.0%, +74.5%). The only flagged exposed loss, Hindi medium 256 frequent words is_match, is +7.51% on 20.6 ns/document, around +1.5 ns.

A direct substring model stops the first walk at the earliest accepting end, since any further earliest-start refinement uses the unchanged sparse step. Of 1,560 first walks, 731 never see a zero. Zero labels account for 16.52% of the 21,765 visited scalars. In 1,200 full walks all see a zero and 21.48% of 71,856 scalars are absent. Roughly 95% of those zeros are ASCII and 84–85% are spaces. Continual text without separators, unfamiliar glyphs mixed into the same script, and boundary-heavy short witnesses can behave differently.

## Equal-state diagnostic

The 160 additional cells vary 64 same-width scalars at constant acceptance and state sequences, then append a fixed late suffix to half the rows. Root controls replace noninitial letters while staying at root. Live controls preserve each starter and vary only the following letter completing an absent bigram. Known and absent controls are in the same UTF-8 width family. All 40 fixtures reach the changed scanner. Interpreting matched changes relative to their known-only treatment controls removes some unrelated shifts across builds.

| Treatment contrast | Root, 16 cells | Live, 16 cells |
|---|---:|---:|
| Random quarter of eligible slots absent vs known | −12.30% | −10.36% |
| Random half vs known | −14.26% | −8.22% |
| Clustered half vs known | −8.60% | −7.02% |
| All eligible slots absent vs known | −17.74% | −12.02% |
| Random half vs clustered half | −6.19% | −1.29% |

The last comparison favors randomized placement in 15/16 root and 13/16 live cells. Distributed resets can split long dependency chains more often. Repetition of 96 fixed rows may also train the branch predictor. The test provides no hardware-counter evidence. Known-only cells already averaged −3.02%, indicating other build or layout effects. Both increases that exceeded A/A occurred in live randomized-half is_match, +15.37% Bulgarian 1,024 and +16.31% Tamil 192, roughly +31 and +25 ns/document. The opposite dictionary sizes improved in both languages. This argues against a vocabulary-size or script selector. Keep a held-out text control for any release layout change.

## Release combinations

The same eligibility test on the three additional release builds gives these fixture-weighted CPU ratios. The first subset includes is_match and find. The complete subset includes IDs and ranges. The inactive subset is relative to the scalar change only, since the column and lane changes do affect many other cells.

| Build | First, single / batch | Complete, single / batch | All exposed, single / batch | All 544, single / batch |
|---|---:|---:|---:|---:|
| miss | −8.99% / −10.79% | −12.91% / −10.80% | −9.91% / −10.61% | −1.85% / −1.73% |
| guard6 | +1.92% / +1.14% | −10.71% / −9.51% | −2.15% / −1.39% | −2.05% / −1.83% |
| union6 | −8.31% / −8.97% | −12.61% / −12.02% | −9.57% / −9.69% | −3.92% / −3.08% |
| stack6 | −8.59% / −9.87% | −12.43% / −11.83% | −9.62% / −10.44% | −3.78% / −3.64% |

Guard6 exposes a real sensitivity on first lookups. Its is_match subset regressed +6.25% single and +5.24% batch, with nine increases above A/A in each. Those first-call regressions are confined to two-byte dictionaries, mostly the 256-word sets. The intended stack6 build at 9b9fdadf instead improves is_match by 7.81% and 8.07%. Only one of 172 exposed cells cleared both clocks upward in stack6, Arabic medium frequent-256 is_match (+28.35% on 24.3 ns/document, +6.9 ns). The anomalous union6 Hindi medium 1,024 match_ids_into increase in CPU cost (+29.36%) does not repeat in any of the other three builds. It had 31.36% median absolute dispersion and a baseline over three times that of other runs on the same cell.

The x86-64 paired binaries have identical machine bytes through the first normal return of the ordinary Rows::first specialization of Rows::walk (352 bytes) for miss, guard6, union6 and stack6. Its entry offset modulo 64 is 32, 0, 32 and 32 respectively. This can contribute to sensitivity along with surrounding call sites and CPU conditions. It does not establish alignment as the cause. Avoid prescribing binary padding from these data. The two independent layouts with gains and the repeated integrated result support retaining the simple unconditional branch. Do not assume the fixed percentage survives every layout.

## Mixed expressions and Japanese tail queries

**Retain the bypass on the normalized label path too.** The Japanese flags need separate investigation. The isolated diagnostic used the guard6 production source with counters compiled into an untimed debug example. It exercised all four single-document contracts on every row. The compiler and scalar selectors in stack6 are unchanged. The same executable also confirmed every eligibility, walk, zero-label and ASCII-zero count in the literal model above, across 544 natural and 160 synthetic cells.

The Japanese tail words are normalization-stable. Across tail128, tail512 and tail2048 there are 115, 357 and 865 distinct initials, passing the prefix table admission limits of 32, 128 and 512. All nine dictionary/length fixtures used the start-ordered PrefixIndex path. The 36 API cells cover 2,604 document calls. There were 3,134 prefix entries including repeated witness windows, zero ordinary or normalized dense calls and zero sparse scalar calls. The zero-label fraction is therefore undefined. These 36 cells are +9.56% guard6 and +9.10% stack6. All six single-call upward flags on guard6's CJK panel are in this unaffected subset. The cost is real in the measurements. Removing the ALIAS reset has no mechanism to eliminate a scalar transition penalty here. Layout and code-generation effects, including the projection and prefix routines in the caller, remain plausible.

Across the whole CJK panel the only dense ALIAS exposure is Korean tail512 at short and medium lengths. The long inputs used a different path. The other two Korean remapped sets require 3,648,832 and 6,327,000 bytes of scalar transitions, beyond the 2 MiB cap. ALIAS saw 15,022 zero labels in 40,614 steps (36.99%), no projection cut. For non-CJK mixed inputs, Greek and Russian supplied the dense ALIAS exposure, 284,364 zeros in 1,360,476 steps (20.90%) with five cuts. The counts below use single-document traces, including some cells where trimming or projection changes the path by document.

| Single-query group | API cells | guard6 CPU | stack6 CPU | guard6 / stack6 increases beyond A/A |
|---|---:|---:|---:|---:|
| CJK dense ALIAS | 8 | −16.94% | −11.60% | 0 / 0 |
| CJK prefix | 180 | +4.14% | +4.32% | 6 / 6 |
| Other languages, dense ALIAS without ordinary dense | 90 | −8.88% | −10.17% | 0 / 0 |
| Other languages, both dense modes | 21 | −12.70% | −9.41% | 0 / 0 |
| Other languages, ordinary dense only | 221 | −2.08% | −2.64% | 3 / 4 |

These are associations with paths. A process may also use other scanners, so the full ratio cannot be assigned exclusively to the changed loop. In particular, the ordinary-only non-CJK expression group is +0.83% with one document per fixture on stack6 despite the geometric gain. Small alphabets with few long dependency chains remain a reasonable negative control.

## Artifacts

See `miss-holdout-reproduce.md` for the reproduction commands. The saved first report is `miss-holdout.txt`. The shift combination reports are tagged by build. The natural reports join per-query debug counters to the existing paired samples and label batch rows only by the corresponding single path. No new timed workers were run.
