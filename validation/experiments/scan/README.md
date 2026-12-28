# Batch DFA experiments at edb357f

Every patch applies independently to the original Rust tree. Binaries were built with the locked bench profile. The baseline was the existing profile-guarded executable from architecture validation. The Rust profiler and scripts/perf/native_pair.py verify equal work counts and result signatures. All compilation and measurements used CPU 0. Other processors ran separate experiments, so consider small changes and large MADs inconclusive.

The first screen covers 10 generated batch cases with 512 rows each and 15 development corpus cases. It uses both batch_is_match and batch_find_any, except proj checks only batch_is_match. The corpus includes unmodified fallback paths as controls. The drain-others run covers the three remaining batch APIs. The risks script adds the varied suite and workloads with 32 rows. The paired screen used 4 blocks of 6 ms per worker sample, except proj used 5 blocks of 7 ms, drain-others 4 of 5 ms, and shadow and finish 4 of 7 ms. The risk runs use 8 blocks of 12 ms. The raw files retain every sample. The summary gives each cell one vote, uses the median CPU-time ratio within a cell, and aggregates the rounded percentages. Positive CPU changes are slower.

| Patch | Change |
| --- | --- |
| proj | Emit booleans without computing pattern IDs |
| tail | Add ordered, overlapping lane scans for final long documents to proj |
| step | Test two sets of transitions together and replay on a hit |
| drain | Move final-row processing out of line, use a direct range loop, and bypass boolean ID resolution |
| min | Eliminate rows shorter than the minimum pattern and use a range loop |
| drain2 | Skip the out-of-line drain in drain when no row remains |
| shadow | Copy the final rows before lending them to the two-lane helper and bypass boolean ID resolution |
| finish | Restrict the out-of-line drain to witness calls and bypass boolean ID resolution |

The command `python3 summary.py` regenerates summary.tsv on standard output. Each patch and its raw files use the same stem. The drain-others and drain-risks samples use the drain binary.

## Independent replay and decision

The drain-multi run repeats selected cells using three fresh process pairs and alternating launch order. It uses the native_pair.py driver from d134e04 with 5 blocks of 8 ms per pair and 15 total ABBA or BAAB blocks. All 558 measured comparisons completed the workload and result-signature checks. The same workload can appear in more than one comparison.

Retain the original scanner. The out-of-line drain cut the CPU cost of the dense 512-row boolean case by 43.59% and the corresponding arbitrary-ID case by 37.21%. Each won 15 of 15 blocks. However, arbitrary-ID queries over eight English documents cost 8.05% more at 16,384 rules and 12.48% more at 32,768 rules. Both lost every block. The range APIs also showed persistent losses of 13.07% for dense find and 17.84% for balanced find_all. The witness-only finish patch still hurt English and longer generated batches. None of the remaining designs delivered broad gains.
