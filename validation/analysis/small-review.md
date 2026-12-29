# Long batches of small mixed-expression dictionaries

**Investigate the folded four-byte candidate verifier shared by single and batch queries.** The regression repeats across the three western panels in the current binaries. The batch panels test only long documents. Matching single-query contracts on exactly those documents cost slightly more again. Short and medium singles move in the other direction. The data support a real exposure on this class of long documents. They do not estimate its prevalence or establish a separate batch scheduling problem.

## What repeated

The headline +2.39% fresh and +2.35% confirm numbers pool two dictionary sizes, each with three fixtures and three batch APIs. The third panel, hold, completed during this review. Costs below use proof8 relative to ax-isolated (c85ef090) from eighth/cumulative/runs. Each comparison passes native_report.read with its own A/A plan, two fresh process pairs, four alternating blocks and three milliseconds per visit. Values are geometric changes from process-level median log ratios, equally weighted by fixture. “Single trio” selects find, match_ids_into and find_all_into on the same long documents as the three batch methods, excluding is_match. Unit uses the A side's paired cost per document.

| Panel | Batch both sizes | Batch 256 | Batch 32 | Batch 32 wall | Batch 32 unit CPU | 32 both CPU pairs higher | A/A p90 CPU, wall |
|---|---:|---:|---:|---:|---:|---:|---:|
| fresh | +2.39% | −0.22% | +5.07% | +9.47% | +4.93% | 7 / 9 | 8.35%, 27.54% |
| confirm | +2.35% | +1.54% | +3.17% | +5.81% | +3.60% | 7 / 9 | 4.84%, 16.18% |
| hold | +6.37% | +3.24% | +9.60% | +12.29% | +9.84% | 9 / 9 | 7.31%, 29.66% |
| Combined | +3.69% | +1.51% | +5.91% | +9.16% | +6.32% | 23 / 27 | per panel |

The 32-rule batch find, match_ids and find_all CPU means are +7.29%, +5.84% and +4.63%. Eight of nine language means rise. Removing any one language leaves +5.15% to +6.80%. The same 27 A/A cells average −1.62%. None of the 54 batch cells clears the per-panel two-clock direction screen. Schedule noise is material and the three APIs reuse the same inputs, so the sign count is descriptive. Single trio CPU +6.64%, wall +9.30%, unit CPU +8.31%. Long is_match alone +2.28%. With all four single methods on the 32-rule sets the CPU changes are −2.59% short, −3.60% medium and +5.53% long. The original batch panels do not cover short or medium rows or batch_is_match. Keep the ninth/expanded retest separate.

## Comparison history

Each row below is a direct measurement. A/B percentages from different builds should never be added. Every row reuses the nine fixtures. The release and polish controls even share A/A runs. The axiom row has an earlier baseline and is included to show why simply disabling long sparse Quads would be risky.

| Baseline to candidate | Batch 32 CPU | Batch 32 wall | Batch 32 unit CPU | Batch 256 CPU | Single trio 32 CPU |
|---|---:|---:|---:|---:|---:|
| cont-admit to ax-isolated | −19.73% | −19.81% | −16.65% | −0.23% | −20.07% |
| ax-isolated to release | +0.73% | +1.44% | +0.96% | −1.06% | +0.96% |
| ax-isolated to polish | +0.74% | +0.57% | +0.78% | −0.55% | +0.64% |
| ax-isolated to bounded | +0.81% | −1.12% | +0.58% | +1.17% | +1.67% |
| bounded to stack6 | −2.04% | −1.82% | −2.27% | −2.76% | −3.05% |
| stack6 to proof8 | +6.25% | +9.84% | +7.54% | −0.28% | +6.20% |
| ax-isolated to proof8 | +5.91% | +9.16% | +6.32% | +1.51% | +6.64% |

Sources, in order, are axiom/package/validation/main and ongoing/{package/validation/main, third/package/validation/cumulative, sixth/package/validation/cumulative, sixth/package/validation/main, eighth/final, eighth/cumulative}. Read fresh-eval, confirm-eval and hold-eval under runs with candidates isolated, release, polish, bounded, stack6, proof8, proof8 respectively. Separate the mixed-small suffix before grouping. Relative to stack6 the 32-rule batch means rise in all nine languages, with 24/27 positive medians, 20/27 positive on both CPU pairs, and two upward two-clock flags. This is a much stronger shift than the earlier cumulative results. The earlier axiom/review/dispatch.md reports a strong benefit from preserving sparse independent probes on long mixed-small rows. An indiscriminate return to the block DFA risks giving up that benefit.

## Activation and sampling bias

* The original flow, flow/confirm-log/work and horizon/hold external data contain 181 long documents across the nine languages, 4,096 to 4,426 source bytes. The 256-rule and 32-rule fixtures have identical documents. The latter is exactly the first 32 rules of the former. These are distinct UD training/test sources but one generator. It selects common adjacent lower-case ASCII word pairs of width at least four. Every raw rule has a veto and every normalized rule a conjunction. Half have word guards on the first term. Dictionary size therefore moves together with frequency, sharing and scanner choice. This is a narrow test of a practically relevant architecture, with no evidence for a population frequency.
* In proof8, query/batch.rs::eligible requires plain rules. These are expressions. proof_rows also needs at least eight nonempty rows under MIN_EVIDENCE_BYTES, which is 6 × 64 = 384. Every row here is at least 4,096 bytes. The three batch methods fall back to calls per document. The outer collection API and scratch ownership can still have cost. Reworking interleaved rows cannot address the hot loop seen here.
* Both sets have stable raw spellings and transformed positive evidence, with no counted or remapped terms. The compiler selects JointFold with ASCII folding. Long non-witness calls reaching joined_proofs choose scan_folded::<true,false> including the existing per-spelling retirement bitmap. find can first try the independent earliest-proof shortcut. Long is_match can exit before completing all evidence. The all-ID and all-position calls are the cleanest way to exercise the full scan.
* The nine small dictionaries have 30–59 distinct spellings, 4–14 bytes, at most four per hash bucket. The nine large dictionaries have 206–311 distinct spellings. The active x86 backend prefers VBMI with 64 rows. The long sparse gate in compiler/dispatch.rs and search/quads.rs admits at most 128 entries. All small dictionaries qualify and all large dictionaries exceed it. Normalized views remain at least 4,096 bytes. The larger dictionaries can use block DFA evidence instead. The AVX2-only symmetric hash simplification does not apply to this VBMI kernel.

## Machine code and logical work

GNU nm -CS and objdump -d on the saved batchlab/profile-* binaries identify the relevant complete scan. In proof8, the call at 0x496e81 reaches Quads::visit::<usize> at 0x4d83e0. The dispatch call at 0x4d84cc reaches x86::vbmi::<false, Result<usize,usize>, FoldedPairs, …> at 0x5666a0. The per-hit retiring callback at 0x596f10 calls boundary::class at 0x597171. These addresses are linked virtual addresses in these workers only.

| Function | ax-isolated address / bytes | stack6 address / bytes | proof8 address / bytes |
|---|---:|---:|---:|
| scan_folded true,false | 0x37e0a0 / 8611 | 0x3866d0 / 15691 | 0x496680 / 15691 |
| Quads visit usize | 0x41ac80 / 5656 | 0x3c8430 / 5821 | 0x4d83e0 / 5821 |
| VBMI folded pairs | 0x433a40 / 2536 | 0x45a0c0 / 2536 | 0x5666a0 / 2536 |
| Retiring callback | 0x452840 / 2012 | 0x48a640 / 1965 | 0x596f10 / 1965 |
| boundary::class | 0x4c1b50 / 594 | 0x505d10 / 594 | 0x6123a0 / 318 |

The VBMI scanner has identical mnemonic sequences and relative instruction offsets across all three binaries (459 instruction starts). The main vector test at relative [0x316,0x420) and case verifier at [0x6f0,0x72e) are byte-identical, including the backward branch. The whole function has 37 differing bytes versus ax-isolated and 23 versus stack6. The verifier starts at residues 48, 48 and 16 modulo 64. In proof8 it starts at 0x566d90 and spends 17 x86 instructions per matching byte below length 16, folding both input and stored bytes. The retiring callback moves from residue 0 to 16 between stack6 and proof8 with the same instruction mnemonics and offsets. The boundary routine itself changed. Layout is plausible, and the address observations alone cannot identify the cause of a time difference. Check these exact symbols when sweeping the available relinks.

The separate quad-review directory contains an offline model and alternative verifier. On these 181 long rows the model visits 755,425 normalized bytes, 11,798 surviving candidate starts, 14,509 in-range entries, 9,900 full matches and 5,936 already-retired reports. It predicts no density fallback. Only 1,886 boundary calls remain (10.42 per document), of which 1,874 have both neighbors ASCII or absent. The first four bytes account for 57,403 of 70,057 actual byte-pair comparisons. Treat these as estimates for a complete ordinary evidence walk, excluding earlier success, branch prediction and scheduling. This makes packed verification the more direct opportunity than a more complicated general Unicode guard. Preserve all raw case checks, scope-specific guards and the fallback budget. Recheck 4–8-byte terms, punctuation collisions, missing suffixes and dictionaries with longer shared prefixes, and evaluate against controls that bypass Quads.

## Expanded batch retest

A separate repeat from ninth/expanded/runs covers all three widths and adds batch_is_match. The same workers and language fixtures ran with independent controls, three fresh process pairs, four blocks and four milliseconds per visit on CPU 2. All 216 comparisons and 216 controls validated. Each four-API cell below groups nine languages by four methods. The trio excludes batch_is_match for direct comparison with the original design.

| Rules | Width | Four APIs CPU | Four APIs wall | Four APIs unit CPU | Trio CPU | Trio higher CPU medians | A/A four APIs CPU |
|---|---|---:|---:|---:|---:|---:|---:|
| 32 | short | −2.76% | −4.12% | −2.75% | −4.02% | 5/27 | −0.07% |
| 32 | medium | −2.62% | −6.69% | −2.32% | −3.32% | 8/27 | −0.57% |
| 32 | long | +4.93% | +5.97% | +6.47% | +6.07% | 24/27 | +0.35% |
| 256 | short | −2.28% | −14.33% | −2.19% | −2.18% | 5/27 | −0.10% |
| 256 | medium | −1.67% | −9.71% | −1.86% | −1.87% | 7/27 | +0.69% |
| 256 | long | +0.99% | +4.62% | +2.28% | +1.52% | 16/27 | −1.00% |

The long 32-rule trio rose +4.49%, +3.16% and +10.72% CPU on fresh, confirm and hold respectively. Sixteen of 27 comparisons rose on all three CPU pairs. This follows the same pattern as the original +5.91% aggregate on long rows. No cell passed the two-clock direction screen. A/A wall variation is especially large, so the wall magnitudes are uncertain. Short and medium batch CPU changes follow the single-query improvements. The longer batch-only selection missed these gains. Its measurement of a cost increase on long, frequently matching, sparse dictionaries survives the repeat. The inputs and workers are shared across these repeats, limiting generalization.
