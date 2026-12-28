# Keeping the group iterator small

The isolated variant on 1f3b42c adds one inline(never) attribute to delete_inert in compiler/input.rs. The filter for active_groups normally accepts a singleton or a long input immediately. Its less common path must inspect a deletion companion. In the key-ids worker the compiler included the deletion check in an out-of-line specialized slice Iterator::find, saving six registers and reserving stack space before it could check the singleton case. This function was absent in the start and delivery workers and 1,134 bytes in both offset and key-ids. It disappears again in the dispatch trial. A 388-byte standalone delete_inert remains. See symbols.txt.

The key-ids column named compiler.Group> as core in results/explain/key-ids.tsv identifies which built-in cells executed this specialization under Callgrind. A positive value selects a query for analysis. A few examples charge 51 instructions per unit to this symbol, among them the normalized short one-term batch find and the mixed 1,024-rule miss. Some of that work occurred inside the caller in other builds. The symbol count alone cannot establish net savings.

## Reproduction

Run build in a clean scratch location with taskset --cpu-list 3 nice --adjustment=4. The script creates a separate detached worktree, applies only dispatch.patch to the engine, uses the extended profile harness on both sides and builds in review-target. The original horizon-key-ids worker is the comparison baseline. The hashes and Cargo freshness data are in builds.tsv. Both engine and benchmark compiled with optimization level 3 and debug assertions off. No separate test suite ran on the scratch worker.

The plan.py script writes the seven initial panel selectors. The flags panel combines all earlier built-in single and batch increases flagged on 1f3b42c. The file prior-repeats.txt freezes the subset of those that also cleared both clocks on the longer batch recheck or the CPU check on the longer single recheck. The other built-in panels select the remaining cells that entered the specialized iterator, taking four single contracts and all five batch APIs. The three external text panels rotate APIs over six families, three lengths and nine languages. The rules panel uses all 72 is_match controls from the ordinary rule experiment.

Run these commands from this directory with CPU 3 affinity and niceness 4. These sample collection steps need the original local fixture folders and an empty output location.

```sh
python3 -B plan.py
./run flags fresh singles hold batch confirm rules
python3 -B report.py > summary.txt
python3 -B spot.py
MS=7 BLOCKS=6 PAIRS=3 ./run spot
python3 -B report.py spot > spot-report.txt
```

The two report commands can run from archived TSVs. Each uses the unchanged-worker control for its own panel. The script checks plan, schedules, units, CPU and proofs with native_report. Tables use equal cell weights, medians of paired block log ratios within each process pair and then across pairs. The low and high counts require both clocks in every pair to clear the corresponding 90th percentile absolute control log drift. Related API variants, lengths and dictionaries share inputs. In particular, the flags and spot panels cannot estimate typical performance.

## Findings

**Do not stack this directive on the scalar-tail change.** Both alternatives that read the suffix from the scalar iterator already eliminate the oversized filter specialization in the measured profile build. Compilers can make different inlining decisions for other targets or build flags. A fresh isolated dispatch test is appropriate if the specialization returns and ordinary short workloads dominate.

The initial comparison covered 688 cells and the selected repeat covered 37, each with a matching unchanged-worker run. All 49,360 samples passed the paired schedule and worker proof checks. In the table, affected means the key-ids worker charged some instructions to this specialization in the simulator. The first row overlaps the third.

| Panel | Cells | CPU | Elapsed | Lower / higher |
| --- | ---: | ---: | ---: | ---: |
| Previously repeated affected batch losses | 21 | −7.00% | −6.18% | 1 / 0 |
| Affected built-in singles | 163 | −1.06% | −1.00% | 6 / 4 |
| Affected built-in batches | 205 | −1.04% | −0.91% | 6 / 5 |
| External singles including ordinary rules | 234 | −0.21% | −0.38% | 4 / 2 |
| External batches | 54 | −0.28% | −0.20% | 1 / 2 |

The 17 remaining repeated batch losses also fell 2.17% on CPU. Other changes in generated code or timing variability can contribute to the observed gains. The 149 affected built-in singles outside the initial flags measured −0.65%, and the 177 corresponding batches measured −0.19%. The long choices and late conjunction costs described in critical/END.md have separate causes.

The optional longer spot run overlapped QA compilation on CPU 3. Its unchanged-worker drift was 6.48% CPU and 37.30% elapsed. The 28 previously repeated affected losses changed −6.69% on CPU while nine newly flagged built-in increases changed +2.17%. Treat these as a noisy sensitivity check. The elapsed recheck is inconclusive.
