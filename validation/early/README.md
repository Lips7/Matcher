# Streaming joint witnesses

The early worktree began at 17e21c4 plus n1s2.patch. Its source, tests and design at that point were verified identical to 102a6cc. The incremental final patch e2-ready.patch applies to 102a6cc. The standalone measured code is e2.patch. Both change only scan_folded in production. No modifications to the early-exit logic for late-arriving conjunctions are included. The preliminary E1 prototype was exploratory. It used a conservative four-source-byte overlap per possible projected byte and skipped a transformed right-boundary guard for the non-normalization fallback, so it is superseded.

## Rationale and invariants

The earlier witness path checked 128 source bytes, then restarted at byte zero and projected the entire document if a conjunction was still incomplete. Many witnesses finish after the first 128 bytes and before the end of a multi-kilobyte document. E2 grows successive scan windows geometrically and retains evidence from prior windows when single-stage normalization emits at least one byte per scalar and the dictionary has a bounded maximum pattern width. The existing local scratch machinery remains responsible for positive-rule nomination and veto checks.

- Every hit whose end is in the last source scalar of an incomplete window is deferred until the next window. The next window skips every hit ending before that scalar. This assigns every occurrence to exactly one window, including several distinct projected ends inside a single expanded scalar.
- A crossing pattern needs at most its maximum width in identity source bytes, or at most four times that many source bytes when a scalar is mapped to a different width. The extra four bytes and UTF-8 boundary rounding supply one whole left neighbor for guards. The original guard check remains for projections that can delete trailing scalars.
- Unbounded patterns and other transforms take the original full-input restart. Queries needing positions and all matching IDs are unsplit. Veto-dependent rules may finish only after processing all windows.

## How the effect was checked

The temporary trace and trace.py instrument the actual scanner in debug mode. The trace adds one line per window and saves lengths, callback counts, the endpoint of the last candidate, proof status and the borrowed or owned projection flag. It records no document content. process-trace.py verifies the same per-document Boolean decisions and computes e2-trace-summary.tsv. The considered byte total includes overlap. Searched bytes include the full projected window for complete scans and the endpoint seen on immediate early exit. This approximates the logical extent of the scan and does not count hardware prefetch.

| Cases | Hits in a partial window | Input bytes considered | Input bytes requiring an owned projection | Candidate callbacks |
| --- | ---: | ---: | ---: | ---: |
| 23 German long choices | 13 → 23 | 44,723 → 6,016 | 42,675 → 1,664 | 294 → 239 |
| 110 long choices, all languages | 43 → 110 | 294,019 → 36,862 | 80,235 → 2,046 | 1,632 → 1,245 |
| 220 long mixed, all languages | 45 → 217 | 758,810 → 182,282 | 239,992 → 18,428 | 3,321 → 2,401 |
| 110 long veto cases | 0 → 0 | 473,628 → 471,529 | 163,899 → 116,467 | 16,114 → 15,948 |

The test patch checks counts, raw spelling, word guards on both edges, expansions, case and late vetoes. Temporary check-all appends three additional differential tests and restores the tracked file. The 233 tests all passed, including 11,192 document comparisons over 192 joint fixtures plus 4,200 generated documents against independently built scopes. Another 13,824 randomized documents checked witness and ID APIs against full positions at widths 1, 4, 12, 64, 65 and 85. NORMALIZE retained a joint group for every width. The exploratory first test run had incorrectly assumed the two-stage NORMALIZE and VARIANT combination would select the same group plan. The logged final run records its actual separate plan and verifies the outputs. See e2-all.log.

## Paired timings

E0 and E2 used matching extensions to the profile executable, the bench optimization profile, CPU 4, two fresh pairs of warmed processes, four alternating blocks each and 3 ms minimum per sample. The native harness checks workload and result proofs. The summary.py script follows native_report.py using per-pair median log ratios and geometric means with equal fixture weights. Lower or higher requires exceeding the A/A 90th percentile drift on both clocks in both pairs. Absolute median nanoseconds per document in the summary tables are independent of paired ratios and need not reproduce the percentage exactly.

| Panel | Cells | CPU | Elapsed | Lower | Higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Mixed UD, DE ES EN, is_match | 18 | −32.98% | −34.88% | 10 | 0 |
| Mixed UD, FR IT NL, is_match | 18 | −32.15% | −32.76% | 12 | 0 |
| Independent rule families, is_match | 72 | −30.67% | −30.77% | 44 | 0 |
| Repacked texts, is_match | 105 | −26.20% | −27.21% | 60 | 0 |
| Repacked texts, find_any | 45 | −25.08% | −25.70% | 31 | 1 |
| Repacked texts, three unsplit APIs | 54 | +0.02% | +0.47% | 0 | 0 |

In the independent rule families, short is_match was +0.49% CPU, medium −23.09% and long −56.87%. The most affected German long choices fixture fell from 4.286 to 0.751 microseconds CPU and from 4.286 to 0.747 microseconds elapsed. Repacked pure raw is_match controls were −0.71% CPU. The mixed positive, counted, veto and rare panels respectively saved 52%, 36%, 15% and 16% CPU.

## Reproduction in scratch

The directory uses /workspace/scratch/horizon/early and an adjacent detached early-tree checkout. Reuse the ordinary and ud data recipes from ../scope-log/README.md. The variety.py generator repacks held-out German, English and French texts to target lengths 171, 256, 350, 768, 1536, 3072 and 7200 bytes and constructs four independent mixed rule families and a pure raw control from training vocabulary. variety.sha256 contains the input hashes. Keep the generated variety directory local because it includes the underlying external corpus. The raw corpus is unnecessary for reviewing results.

Build the unmodified 102a6cc profile and apply the benchmark extension from /workspace/scratch/flow/kit equally to both binaries. Profile labels are horizon-e0ext and horizon-e2ext under /workspace/scratch/batchlab. Helpers b, m and q use the same bench harness as the other experiments. From a worktree, run python3 -B "$E/summary.py" e2 ordinary ud1 ud2 variety varietyany varietyctrl, with E pointing to this folder. The varietycheck plan repeats outlying control cells with four pairs and 6 ms. The full- prefix indicates a separate comparison against profile-fencedext, which includes intervening changes and is unsuitable for isolating E2.

In the nine-cell recheck the single higher find_any cell no longer cleared both clock thresholds. A separate comparison to profile-fencedext reduced is_match by 24.91% CPU and 25.05% elapsed on the independent rule families, with 59 repeatably lower and eight higher. The largest residual CPU increase was 61.63% on it-long-choices. German long choices remained 39.94% higher at 0.516 to 0.721 microseconds CPU. This is a useful cross-check of remaining tradeoffs across the combined changes. The two original mixed UD panels saved 66.08% and 61.86% CPU in this separate comparison with all 36 is_match cells lower.
