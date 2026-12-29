# A shared dispatch for joined expressions

I would test the ordinary joined route first. The strongest evidence is in first-match queries and exhaustive ID enumeration. Returning all positions gains much less, and the evidence for lazy scratch acquisition as the main cause is weak. The controls show costs outside the proposed path.

## What the trials change

* The scalar pilot probes a short DFA row and resumes from the first accepting state. It excludes Quads. It gains 4.29% and 5.88% CPU on the two novel short panels and 8.66% on the small challenge. The 42 ordinary and western dictionaries below were effectively flat at +0.09%.
* Quads calls the existing scanner directly from three entry points. An emitter closure borrows scratch on its first approved posting. Construction selects uncounted self-contained groups, excluding remapped keys, direct majorities, anchors and some raw routes. The source cutoff is 128 bytes.
* Eager retains the Quads selection for folded groups. It calls the existing uncounted folded scan and borrows scratch on every eligible row. All activated fixtures in the four panels below are folded, so the selection change should not affect those comparisons. It also changes the organization and specialization of the scanner and delivery code. The difference between the two binaries therefore cannot isolate scratch cost.
* Quick accepts uncounted folded groups without requiring Quads and routes through independent_evidence. It extends the cutoff to the 1,024-byte first-match frontier threshold and splits out an uninlined emitter. It still rechecks input eligibility above the existing dispatch. The cutoff was established for the cost of trying an extra first-match prefix. Its relevance to exhaustive queries is unproven.

## Measured shape

The activation diagnostic in quads-tests.log identifies exactly the 42 selected dictionaries in rules-eval-short, fresh-eval-short, confirm-eval-short and hold-eval-short. The larger diagnostic also contains nine raw or other excluded dictionaries outside these four plans. Of 5,334 document visits, 5,100 were admitted, 2,650 of those had 64–127 source bytes and 1,564 had no approved target. Only 211 had a scanner hit but no approved target. The total includes repeated visits to the same document under multiple dictionaries.

I recomputed CPU changes from the paired TSVs using native_report, taking within-pair medians, then medians across pairs and equal log weight per fixture. The figures in parentheses count faster and slower cells above the panel A/A reference on both clocks in both pairs. They are descriptive flags.

| Short selection | Quads | Eager | Quick |
| --- | ---: | ---: | ---: |
| First, 42 | −13.69% (35/0) | −10.53% (23/0) | −11.70% (25/0) |
| IDs, 42 | −9.70% (31/0) | −6.70% (15/0) | −9.89% (13/0) |
| All positions, 42 | −3.28% (4/0) | +1.54% (0/1) | −1.72% (1/0) |
| All three, 42 fixtures | −8.99% (70/0) | −5.36% (38/1) | −7.87% (39/0) |
| Natural controls, 48 fixtures | +3.21% (1/14) | +1.16% (1/8) | +3.18% (1/9) |
| Combined, 90 fixtures | −2.68% | −1.94% | −2.13% |
| Same 90, one unit per fixture | −1.05% | −0.91% | −0.05% |

The difference of the Quads and eager CPU log ratios correlates only weakly with the fraction of admitted rows having zero approved targets. Across the 42 fixtures Pearson r is −0.053 for first, −0.272 for IDs and −0.126 for all positions. The two trials have separate paired baselines. This diagnostic says little about causality. It does suggest testing removal of front-end checks before retaining a lazy-borrow branch on every accepted posting. Ranges.clear normally stores a zero length. IDs.clear advances a bitmap generation, clears a list and resets witness state. These are cheap relative to clearing a whole dictionary-sized array.

All 48 short natural fixtures report other-index in the Quads log. Their counted rules also block quick. The measured Quads slowdowns include 14 high flags, all among tail dictionaries. Quads also costs 2.74% on natural medium inputs with 10 high flags. The 128-byte specialist never runs on these longer rows. Code layout, inlining, changed common code and machine noise all remain possible explanations. The 90 medium fixtures together cost +3.90% per unit under Quads. Removing the he-medium-head2048 fixture, whose first API cost rose 42.19% with a much slower baseline than in the other runs, still gives +1.30% per unit. Report both, without giving this one fixture decisive weight.

## Sampling and blinding

* All four activated panels ran on CPU 1. Both natural panels ran on CPU 2. The A/A controls match each panel and the process pair schedule is balanced, but panel and CPU remain confounded across groups. Quick shows a large 90th percentile discrepancy between candidate and baseline wall/CPU factors, 1.355–1.762 on the four activated panels and 1.319–1.344 on the two natural short controls. Quads had 1.002–1.007 on those six panels. Repeat with a quiet core and crossed CPU assignment before treating small changes or wall flags as stable.
* novel-shortproof-one contains exactly the union of novel-s-short and novel-hold-s-short, 99 repeated API cells. Treat that as a repeat run. The short selection script excludes is_match and all batch APIs. Separate challenge batch plans give indirect fallback controls only. The same source text is reused across multiple ordinary and western families. Group changes by document pool for an independent-sample sensitivity check.
* The activation data informed the new dispatch. The original short selections are development data. Blind2 adds fresh rules with existing ordinary text and has already been used for other candidate comparisons. Freeze any subsequent dispatch before looking at its scores. Include fresh document sources, plain and transformed single-group fast paths, veto-heavy and dense rows, unsupported normalization edits, 128-byte and 1,024-byte neighborhoods, long documents, witnesses and batch fallbacks. A non-Quads machine is essential to show a scanner-independent gain.

## Minimal variant

The private route.patch moves two single-group exceptions behind existing joined_proofs. No new field, scanner, query entry point, cutoff or input probe is required. Direct-majority and long-input winner checks stay in first. The first_proof reducer still takes the minimum by start, end and ID, including offsets restored after a skipped raw prefix. Only the nonjoined, first-only fallback tests the guarded single literal and fixed-width raw threshold. A guarded hit emits its first nominee and immediately ends that search. A raw threshold result emits at most one hit, including the definitive empty case. Full positional enumeration is unchanged.

For IDs, all retains masks before search. On a nonjoined exhaustive query with an output buffer, search performs the same raw threshold and guarded-class checks as before. The latter still uses the transformed view when appropriate. The IDs state has been cleared, so direct output is not repeated by matching_indices. Witnesses have no output buffer and cannot take these shortcuts. The compiler constructs guarded_rules only for nonjoint groups. The threshold shortcut requires one raw group with one literal and one rule. Neither shortcut can supersede a successful full joined scan. Batch selection and interleaved consumers are unchanged. Per-row fallbacks retain append and clear behavior.

This approach adds a scratch reset and joined-plan test to the two fast exceptions, a risk worth checking directly. If the change falls short, try keeping a single uncounted_folded scanner body and specializing only positional versus ID recording. Preserve witness early returns and all-veto conversion in joined_proofs. Compare that separate change against this variant before combining them. A contractual split avoids three copies for first, all positions and IDs, but still risks scanner code growth.

## Verification

Applied the reordering privately on ef4d3fc53dd4e1bc3e6d092cc92f15d413b10e76. The patch SHA-256 is 4739742a45a8cd1cff27ae32760286ec3bace9b6331aa09174f74c93f5434b65. The complete library suite passed all 289 tests including 14 query batch tests. The existing test_counts and test_guarded_fanout integrations passed all 17 tests, including raw thresholds, overlapping counts, a definitive empty result, first eligible guarded subscriber, rule ordering for duplicate spellings, and boundary classes accumulated across hits. Logs are route-tests.log and route-focused.log. Both invocations used the guard-check-target directory on CPU 3, with lib.rs touched before compilation. The review did not time the reordering.
