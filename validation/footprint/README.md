# Plain vocabulary dispatch and scalar transition tradeoffs

Detached revision `a5d345542571068726ada14f129c7f5354b361fc`. All source changes here are experimental. Keep the current scalar row cap and 32-bit representation for now. The strongest lead is choosing between the auxiliary byte DFA and scalar rows using early match activity. The crossover has direct measurements. An actual adaptive implementation still needs validation.

## What runs

The established vocab-pilot contains 96 fixtures, two single-document API contracts and 13,480 API calls per full trace. See `results/dispatch.tsv`. The scalar index with lead-byte skip covers 54 fixtures. All 3,727 witness calls on that plan walk scalar rows. Only 2,860 exhaustive calls do. The other 867 use the auxiliary byte table, with 858 entering independent lanes. The rest of the panel is 30 prefix, six General and six DFA fixtures.

For the medium ru/el/hi group all 75 documents in each fixture take the same route per API.

| Dictionary | Witness | All positions |
|---|---|---|
| ru head2048, ru tail2048, el head2048, hi head2048, hi tail2048 | scalar rows | scalar rows |
| ru head256, el head256, el tail256 | scalar rows | auxiliary byte DFA |
| hi head256, hi tail256 | scalar rows | scalar rows |
| el tail2048, ru tail256 | General | General |

A potential 2.42 MiB scalar table for el tail2048 is irrelevant. Selection takes General before the scalar table budget can apply. There are seven route controls within 24 focal cells. Their sparse-to-dense CPU change was +0.12% with no consistent directional flags.

## Dense and sparse

The `focal` run uses three fresh process pairs, four paired blocks per pair and 11 ms targets, with 3.63% CPU and 3.51% wall A/A p90. Across five actual 2048 scalar exhaustive cases dense rows cost +11.80% CPU and +11.73% wall, +13.00% CPU weighted by base cost. Four cases were slower in all pairs by both clocks beyond A/A. The 256 scalar witnesses improved 11.4% CPU, all five repeatable. For the 2048 scalar witnesses the mean change was −0.91%, with two wins and one loss.

| Medium exhaustive | Sparse → dense CPU | Wall | Scalar steps/doc | Accepts/doc |
|---|---:|---:|---:|---:|
| ru tail2048 | +8.22% | +8.69% | 241.56 | 8.76 |
| ru head2048 | +21.92% | +21.16% | 241.56 | 39.32 |
| el head2048 | +14.69% | +15.41% | 266.49 | 46.87 |
| hi head2048 | +10.79% | +9.40% | 169.59 | 39.71 |
| hi tail2048 | +4.19% | +4.73% | 169.59 | 6.40 |

For ru medium tail2048 the exploratory 3 ms pair run was inconclusive in the opposite direction, −14.33%. At 11 ms the three pair CPU changes were +25.6%, +7.3%, +8.2%. The independent 9 ms `fullscan` repeat measured +26.74% CPU and +26.80% wall, with all three pairs above A/A. Replaying the same 75 documents in four cycles measured +24.65% CPU, +24.77% wall. Grouping four adjacent copies of each document instead made this inconclusive at −11.39% CPU, with mixed pair signs. Results are sensitive to warm-up and access order.

The broader 9 ms repeat for the five scalar dictionaries found +2.56% on short, +8.41% on medium and −14.04% on long exhaustive queries. Long documents accounted for enough CPU to improve the one-document-per-fixture aggregate by 11.81% across the 15 cells. The replay control held documents and frequencies fixed. Cycling the long corpus yielded −13.71%, grouping four equal consecutive rows +2.41%. Locality or predictability matters. Avoid applying a universal size or character-count rule from these tests.

## Transition footprint

Per-document means for ru medium tail2048 exhaustive. Bytes shown are transition storage alone, including unused node slots on the sparse side. The compiled sparse trie remains present in dense variants. The dense index has 7,461 rows at stride 65 and 2,375 report records of 12 bytes each.

| Mode | Table bytes | Lookup count | Unique rows | Unique offsets | Lines | Pages | Warm modeled L1 misses/step |
|---|---:|---:|---:|---:|---:|---:|---:|
| sparse | 151,552 | 331.41 | 129.37 | 216.32 | 172.91 | 26.80 | .260 |
| dense | 1,939,860 | 241.56 | 127.81 | 177.64 | 149.31 | 72.59 | .361 |
| short | 1,193,730 | 241.56 | 127.81 | 177.64 | 142.27 | 61.71 | .318 |
| stripe | 1,014,690 | 241.56 | 127.81 | 177.64 | 141.76 | 53.99 | .283 |

Dense eliminates 87.87 sparse failure steps per document. Its active union grows to 3,387 lines in 461 pages across the corpus versus 1,733 lines in 37 pages. A 32 KiB model suggests additional warm misses despite fewer unique lines within each document. About 23.1% of dense transitions have label zero but only 11.4% of modeled misses come from those resets. The same dense miss rate was .363 on ru long tail2048, which favors dense. Cache size alone cannot explain the speed differences. We did not measure hardware performance counters. Branch history and memory-level parallelism remain confounded.

Both 16-bit variants retain the normal eligibility gate. Reserved values 0xc000 through 0xffff encode complemented report indices. The short mode pads rows to a multiple of 16 and stores base/16, requiring a shift in the dependent chain. Stripe groups four labels and uses offsets row×4 plus a label-dependent group bias. Both fall back to 32-bit rows if encoded ranges do not fit. They reduce memory and modeled warm misses, but focal gCPU changed +0.42% and +1.56% against dense. Neither produced a repeatable focal acceleration, and compact runs had occasional large scheduler gaps. The ru medium tail2048 specific deltas were +0.58% and −4.90%, both inconclusive. No adoption recommended.

## Auxiliary byte table crossover

`refull` repeated all 18 cases where `visit_plain` selects the auxiliary table. The comparisons suppress the auxiliary table in the builder, retaining the scalar lead skip. The clean repeat used four process pairs, six blocks, 4 ms targets with A/A p90 of 4.20% CPU, 4.44% wall. Earlier independent `initialfull` and `otherfull` runs had noisy wall readings, up to 31% A/A p90. Preserve those raw controls but prefer `refull` for direction.

* Existing scalar rows cut CPU by 24.88% and wall by 24.86% on all five medium head fixtures. Each beat A/A in every pair. The same five long dictionaries averaged −10.37% CPU.
* On medium tail256, bypass increased CPU by 34.38% for el, 67.79% for he and 73.08% for ar. Long el tail256 cost +105.87%. Medium and long he tail2048 instead improved 22.28% and 36.06%.
* Every repeatable scalar win across these 18 cases saw ≥37 accepting transitions per 1,000 scanned bytes. Every repeatable loss saw ≤8. A witness occurred within 32 scanned bytes in 88–100% of medium head documents and 4–17% of medium tail256. These are observed ranges, without a calibrated decision threshold.

`perturb` mixed head and tail subsets from the same inputs and also shuffled scalars independently within each document, preserving the exact symbol histogram and lengths. The scalar benefit on el head256 changed from −33.38% to +3.37% when acceptance dropped from 73.4 to 19.7 per kB. With unchanged he tail2048 it changed from −22.92% to +1.86%. The two ar dictionaries mix64 and tail256 both have 267 report records, but scalar bypass measured −4.18% and +97.08%. Among the 11 mixtures using the auxiliary table, the delta averaged −12.89% with seven repeatable wins and two losses. The twelfth (ru mix64) took a different plan, a useful control. See `results/bypass.tsv`.

Test a bounded actual-hit signal within the existing full-table decision. Measure the complete cost including misses and any replay. A short prefix witness can choose a scanner without supplying any output. If reusing emitted hits, preserve idempotence, crossing matches, and the distinct scanner's fixed-suffix-chain proof. Validate no-hit, very late hit, front-loaded and bursty documents with independently sourced text before adoption. This packet measures static alternatives only. The derivative panels share the original corpus and serve as counterexamples.

## Reproduction

`toggle.patch` is the exact test-only source delta. The worker reads selectors in construction only, so the same binary executes both sides without reading environment variables during a query. Small structural differences from unmodified a5d34554 include a private compact vector and an additional dispatch check in the dense method. This is a mechanism test. The benchmark extension in `extended.patch` is isolated from production. The instrumented build adds `trace.py` and `trace.rs` after saving the timed worker. These traces never run under the timer.

The trace scripts record incoming rows, exact distinct lookup offsets and the maximum incoming row offset. Sparse lookup counts include attempted child probes and actual fallback or root node fetches. A 64-byte line, 4 KiB page, 64-set eight-way LRU simulation uses the virtual addresses in the trace build. It starts with one complete warmed pass. It excludes text, labels, output records and all competing cache users. Cache alignment can change on another run. The `total_*` columns count unions across all documents. The per-key summaries count calls entering each route and otherwise report per-document means. Hits count exhaustive raw outputs before deduplication. Witnesses stop on the first acceptance. Sorted result signatures and counts agree across modes on all 13,480 original and 4,500 derivative calls per applicable trace. The native paired worker independently checks workload proofs.

The reported ratios are medians of pair-level median log ratios following `native_report.py`. Per-side absolute nanoseconds in result tables are independent medians across raw slots. Dividing the two displayed absolute values need not reproduce the paired ratio. Times were recorded on virtual CPU 3, AMD EPYC 9V74 with rustc 1.101.0 and Python 3.12.14. Shared-host interference is visible in p90 elapsed/CPU and in A/A. The 20 runs, including controls, are listed in `labels`. In keys ending in `-nf`, scalar route counts in the timing report refer to the base plan's auxiliary calls. `results/bypass.tsv` joins those costs to the scalar trace taken with that table disabled. The repeated-order panel inherits the corresponding single-pass logical counts per document.

Recreate summaries without a corpus using `bash analyze` inside a copy of this packet. To rebuild from a fresh checkout use a separate directory with this packet as `package`, and the original external vocabulary fixture tree verified by `vocab.sha256`. No corpus text or executables are included.

```bash
export MATCHER_BENCH_DATA=/path/to/vocab
export CARGO_TARGET_DIR="$PWD/target" CPU=3
# Use the available build toolchain and offline dependency cache.
git -C /path/to/Matcher worktree add --detach "$PWD/src" a5d345542571068726ada14f129c7f5354b361fc
# Copy scripts and plans only into a fresh packet for the new measurements.
mkdir package
cp -a /path/to/saved-packet/{*.py,*.patch,trace.rs,plans,schedule,analyze,build,build-trace,count,prepare,rerun,run} package/
bash package/rerun
```

`schedule` is the saved sequence. Running a fresh copy creates new `labels` and refuses to overwrite a prior paired TSV. The original known panel is the only corpus source. Independent test corpora remain untouched.
