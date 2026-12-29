# Calibration across link layouts

Compare proof8 (side A, boundary table and symmetric AVX2 probe) with offset8 (side B, additionally defer offset arithmetic in the dense scalar walk). The benchmark uses existing executables. It does not rebuild either variant.

## Findings

**The offset change reduces work in this walker, but the first-result timings depend strongly on code placement.** The ordinary build shows effectively flat exposed cost per document (+0.05%, fixed A/A weights). This panel alone does not justify adopting the change for first-result queries. Recheck it with the final linked code and wider query contracts, particularly methods that continue after a report.

| Geometric CPU cost change | Cells | Ordinary | Entry 0 | Entry 16 | Entry 32 | Entry 48 | Four-layout mean |
|---|---:|---:|---:|---:|---:|---:|---:|
| All | 36 | −0.81% | −3.79% | −4.55% | +0.11% | +3.68% | −1.19% |
| Walker exposed | 24 | −0.53% | −5.69% | −4.94% | −0.10% | +4.79% | −1.57% |
| Walker absent | 12 | −1.38% | +0.12% | −3.77% | +0.53% | +1.50% | −0.42% |
| Generated Cyrillic | 4 | +1.27% | −15.35% | −2.13% | +10.12% | +17.31% | +1.71% |
| Unseen prose | 8 | −1.66% | −1.90% | −5.73% | −3.70% | −0.47% | −2.97% |
| Arabic and Hebrew prose | 8 | −0.01% | −6.21% | −7.48% | +0.10% | +6.39% | −1.95% |
| Partial exposure | 4 | −1.06% | −1.81% | −0.90% | −2.83% | +0.66% | −1.23% |

The all-cell fixed-weight CPU estimate is −0.36% ordinary. The exposed fixed-weight estimates at matched entries are −9.44%, −5.28%, +5.28% and +10.96%. Each of the four generated cells reverses from lower CPU at 0 and 16 to higher at 32 and 48, and each averages higher over all four. The unseen prose aggregate is lower at each placement, although only three of its eight cells are individually lower at all four. Across the 24 exposed cells only four are lower at every placement. Even controls can move materially. The four away controls, which never enter this walker, shift −10.63% at entry 16. Several of those short cases have high block variation in runs/diverse-r16.log. No layout should be selected based on these results.

The paired runs shared CPU 2 with other work, including another benchmark. In machine.txt the shared cgroup reports throttling in 1,024 of 1,027 periods during this sweep. The earlier A/A p90 absolute drift is 3.05% for CPU and 34.50% for wall. In A/B the p90 paired disagreement between clocks ranges from 1.225× to 1.324×. The exposed wall average is −2.71% across layouts, ranging from −10.06% to +10.60%. Only the two lower-frequency Arabic and Hebrew find cells at entry 16 clear the joint direction rule in favor of offset8. Neither does so at any other entry. No ordinary cell clears the rule in either direction. Treat the control as a descriptive reference and avoid reading small CPU or elapsed differences as reliable speedups.

As a post hoc check, `python3 -B sensitivity.py` recomputes all 216 CPU medians independently from the raw rows and checks them against report.txt. Dropping any one layout gives an exposed mean between −3.61% and −0.16%. Across the eight fully exposed natural fixtures the balanced mean is −2.46%, with corresponding three-layout means between −4.19% and −1.04%. The generated result moves from −3.01% to +8.13% across these omissions. These ranges show sensitivity to layout selection. They carry no statistical confidence level. See sensitivity.txt for all omissions.

## Reproduction

The frozen panel.tsv contains 18 workload keys from eighth/layout with find and is_match in the original order. The original proof8-runs controls use its unpadded profile-0 on both sides. They were collected earlier on CPU 2. The same 36 cells use three fresh process pairs, four ABBA/BAAB blocks per pair and a four millisecond target per visit. No timing from the within-proof8 padding trials contributes to this comparison. A lower cost favors offset8.

Use Python 3.10 or newer, on the original x86-64 host for measurement. The default scripts come from ninth/metrics/scripts/perf. Set MATCHER_PERF to an equivalent checkout's scripts/perf directory if needed. For a fresh reproduction use a nonexistent output directory. Use --layout DIR and --scratch DIR to relocate the existing binary folders and staged corpus trees.

```sh
python3 -B run.py --check-control
python3 -B run.py --output rerun
python3 -B report.py rerun
```

For the recorded measurements, run `python3 -B report.py` to read runs offline. That directory includes the proof8 and offset8 manifests verified with native_layout.verify, the exact order and file pairings in plan.tsv, and the copied A/A controls. Each A/B invocation uses native_pair.py with the same methods, CPU and sampling plan as A/A. A successful run verifies worker hashes again after the last panel and writes the complete marker. The reporter uses native_report.read to check workloads, signatures, clocks, units, pair and block order against those controls. The original full plan has 1,728 A/A rows and 8,640 fresh A/B rows, excluding headers.

The ordinary column is a separate measurement of profile-0 versus profile-0. The four other comparisons match the entry address of the first-result dense scalar walker modulo 64. All four addresses are sampled once per build. The code bytes are identical within each set of four, as checked by native_layout.verify. The two implementations have different function lengths and branch locations. Equal entry residues need not align individual loop instructions. Other functions and linked data can move too.

For each cell take the median block log ratio within each process pair and the median across pairs. Each block compares sums of both visits to each side. Then average the two query logs and give each fixture equal weight. Report each phase, the equally weighted mean of the four phase logs, and the range of the four phase estimates, converted to percentages with expm1. Ordinary and A/A observations are excluded from that mean. Cells lower or higher in all four layouts count signs of medians only. The separate dual-clock flags follow the stricter native_report.direction A/A rule. Fixed-weight estimates use baseline nanoseconds per document from the same A/A for every comparison.

The exposed, null and original subgroups follow panel.tsv. Two-heavy combines both Cyrillic generators, Bulgarian, Ukrainian, Arabic and Hebrew. Three-heavy combines Georgian and Tamil. These secondary groupings were motivated by the earlier proof8-only experiment. None of these groupings estimates production traffic.

## Instruction paths in the two generated Cyrillic fixtures

Run `python3 -B path_cost.py` for a separate static estimate. `proof8.asm` and `offset8.asm` record the first-result walk from the ordinary workers, disassembled with GNU objdump -d -M intel --no-show-raw-insn between the address and address + size from each manifest. PCs and branch destinations in these records are hexadecimal byte offsets from function entry. The script compares the recorded binary hashes, addresses and symbol lengths to the measurement manifests. The ranges in PATHS describe these exact builds. Reinspect the control flow and regenerate the disassemblies before applying the model to another compiler or source.

Both fixtures have 24 nonempty documents. All documents begin with in-alphabet two-byte letters. Only ASCII spaces have zero labels and every scalar is in bounds for the 65,536-entry label table. The model uses 3,030 letters and 810 spaces before the first reported end or EOF in varied, and 3,008 letters and 812 spaces in varied-holdout. Both have 18 reports. These counts were checked by rerunning `cyrillic` in seventh/lit7-controls.py. Both methods call this same walker. Counts exclude callers and subsequent work. The instruction model predicts architectural instructions along each successful control-flow path. It does not simulate micro-operations, instruction fetch, speculation, caches or timing.

For proof8 the loop carries the byte offset in r11, with a sub and an add at +0x30/+0x33 on every continuing scalar. It saves the old input pointer at +0x42. For offset8 the two arithmetic instructions run on a report at +0x136/+0x139. The in-bounds two-byte path also replaces a conditional branch followed by a jump at +0xc1/+0xc7 with a taken conditional branch at +0xcf. This changes the dynamic jump count as well as arithmetic. The two-byte decode branch moves from +0x70 to +0x73 and the label load from +0xf0 to +0x100. Comparing equal entry residues leaves both instructions at different positions.

A continuing two-byte in-alphabet step costs 33 modeled instructions in proof8 and 29 in offset8, counting the loop-head check. The corresponding space costs 18 and 15. The resulting walker instruction totals per complete pass are 115,194 → 100,626 in varied and 114,504 → 100,018 in varied-holdout (−12.65% each). All jumps excluding returns decrease by about 10.8%, largely because one unconditional jump disappears on each two-byte in-range path. Conditional branches decrease by only 36 per fixture.

### Cross-check on the separate short Bulgarian input

This post hoc check uses the existing eighth/walk-work Callgrind study outside the timing panel. The short Bulgarian is_match input visits all 120 documents through 84 hits or EOF. Its prefixes contain 2,009 labeled two-byte scalars, four unlabeled two-byte scalars and 396 unlabeled ASCII scalars. Every hit ends in a two-byte scalar. Recheck these assumptions with `python3 -B path_cost.py --bg-root /workspace/scratch/continuum/main/unseen/data/external`. The default command uses the recorded counts for offline replay.

The model predicts 76,605 → 67,281 instructions and 15,955 → 15,787 conditional branches in the walker per pass. The corresponding differences of −9,324 and −168 closely match the whole-worker Callgrind differences of −9,325.80 Ir and −168.30 Bc in eighth/walk-work/totals.txt, computed as the 30-pass minus 10-pass totals divided by 20. This supports the instruction count mechanism. The separate first-result CPU sweep shows why that saving alone does not predict elapsed time.
