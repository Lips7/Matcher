# Link-only sensitivity control

The goal is to isolate layout sensitivity in a hot loop whose instructions and inputs are unchanged. This diagnostic perturbs **all** text following an extra object. It cannot isolate one function or prove a specific cache, fetch, branch or alignment mechanism. No production files, Cargo manifests, dependencies, or build scripts change.

## Reproduction

On this x86-64 Linux machine the wrapper uses Python 3, GNU binutils including support for SHF_GNU_RETAIN, /usr/bin/cc and the normal rustc-selected linker. Run in a prepared scratch checkout of the revision under test. The existing stack6 scratch snapshot has production source 9b9fdadf plus the standard external profiling harness in benches. Use the same harness on both sides. Keep a separate target directory and a fresh output directory per source variant. Example for 9b9fdadf follows.

```bash
. /workspace/scratch/tool-env
D=/workspace/scratch/ongoing/eighth/layout
"$D/smoke"
cd /workspace/scratch/ongoing/main/stack6
CARGO_TARGET_DIR=/workspace/scratch/layout-target CARGO_BUILD_JOBS=1 \
    "$D/build" "$D/stack6" --compare /workspace/scratch/batchlab/profile-on-stack6
```

The smoke command only compiles a small standalone Rust example. The recorded `smoke.txt` shows four 16-byte address steps, matching code through return and all four dummy executions passing. The build command uses `cargo rustc --locked --profile bench -p matcher_rs --bench profile -- -C linker=…`. It leaves archive and dependency flags alone. Use the normal runner and storage conventions for measurements, with executable paths `$D/stack6/profile-{0,16,32,48}`. Supply a different output name for a new attempt. Omit the optional `--compare` if unavailable, or repeat to compare the reference and candidate. If the archive is elsewhere set D and the compare path accordingly.

One rustc invocation creates the benchmark objects. Its last link runs first with the unchanged argument list, copying that output to profile-0. While those temporary objects still exist, the wrapper repeats the same link three times. Before all rustc objects it supplies one symbol-free retained text section of NOPs with no alignment requirement. Only the output pathname changes in the remaining arguments. This prepends unreachable bytes, leaving the linked code sourced from exactly the same compiled objects. Main checks verify a single symbol matching the dense character walker for first results, the same length, address changes of 0, 16, 32 and 48 bytes and identical bytes through the first return. For this specific function the remainder consists of two bounds-failure panic stubs with relocations. Inspect disassembly if changing function or compiler. Do not use a series if verification fails. A linker may discard, reorder, or absorb padding.

Use a same-binary A/A run and compare each pad against zero for both methods, both seeds. Retain paired process direction, CPU and wall data, and proof equality. Comparing two source variants at the same walker address modulo 64 is a secondary check. Include nearby unrelated controls. Report all layouts including adverse results. Do not select production link padding based on these measurements.

## Motivation from the existing controls

9b9fdadf and `lit7-hash.patch` both use the original dense character walker for these two 2,048-term literal dictionaries. Every term is non-ASCII, both scripts have four disjoint words, and the transport alphabet consists of 33 distinct Cyrillic letters plus reset. Both dictionaries fit the 2 MiB scalar table. The plain first and existence methods call the same routine. The optional whole-pattern byte table serves other contracts. There is no window admission at any stage of either query.

| Generator | Rows | Raw bytes | Internal rows | Transition bytes | Bytes through first report or EOF | Scalars examined | Space resets | Character transitions | Hits | Extra refinement |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| varied | 24 | 14,177 | 8,038 | 1,093,168 | 6,870 | 3,840 | 810 | 3,030 | 18 | 0 |
| varied-holdout | 24 | 14,152 | 8,052 | 1,095,072 | 6,828 | 3,820 | 812 | 3,008 | 18 | 0 |

Existing paired scores are the medians of per-process log CPU ratios relative to stack6. They predate this linker control. Each candidate's shared walker comprises 387 bytes, with all 352 bytes through return identical to stack6. Even though the two modified builds have different callers, they place that walker at exactly the same address.

| Build | Address | varied find | varied is_match | holdout find | holdout is_match |
|---|---|---:|---:|---:|---:|
| stack6 | 0x356320 | baseline | baseline | baseline | baseline |
| late7 | 0x356410 | +6.3% | +10.2% | +18.4% | +16.9% |
| lit7 | 0x356300 | +25.7% | +37.0% | +26.7% | +24.6% |
| combined7 | 0x356300 | +42.6% | +29.6% | +25.1% | +26.0% |

The lit7 and combined7 CPU deltas are positive in all 20 process-pair comparisons. The holdout existence cell misses the joint CPU and wall drift rule in both campaigns. Existing layout correlation is suggestive. The same-object relinks test whether changing placement alone can move this workload comparably.

Prior results, generator and symbol checks live in `../../seventh` (directory `ongoing/seventh`). See `lit7-controls.py`, `lit7-controls-layout.py` and their recorded outputs. Benchmarks in the compiler checkout use `matcher_rs/benches/suite/varied.rs`.

## Compact sensitivity calibration

After a successful relink, choose an available CPU and run the command below. The output directory must be new. The `external` panel runner and its fixtures are required. Inputs are pre-existing documents in the source directories and remain unchanged.

```bash
D=/workspace/scratch/ongoing/eighth/layout
python3 -B "$D/cases.py"
"$D/measure" 2 "$D/proof8" "$D/proof8-runs"
python3 -B "$D/report.py" "$D/proof8-runs"
```

The 18 fixtures in `panel.tsv` exercise find and is_match, for 36 cell pairs per pad. The offline model in `cases.py` checks that selected external literals pass the same scalar scanner predicates, including the disjoint-scalar witness, transition-table cap and one to three initial lead bytes. Then it counts character steps through each document's first report using ordinary substring locations. The static counts in `cases.txt` exclude preprocessing and subsequent earliest-match refinement.

| Category | Fixtures | Reached documents | Purpose |
|---|---:|---:|---|
| cyrillic | 2 | 48 of 48 | Original generated symptom and held-out seed |
| unseen | 4 | 316 of 316 | Bulgarian, Ukrainian, Georgian and Tamil prose with 1,024-word dictionaries |
| ar-he | 4 | 160 of 160 | Arabic and Hebrew prose, frequent and lower-frequency 256-word dictionaries |
| partial | 2 | 58 of 150 | Russian and Hindi dictionaries applied to cross-language text |
| null-away | 2 | 0 of 150 | Same dictionaries on documents rejected before the character walker |
| null-core | 4 | 0 of 64 | ASCII, Han, and two covered-rule paths using other scanners |

For each panel the runner compares profile-0 to itself and to the other three offsets. It rotates the offset order across the four panels. Each call to native_pair.py calibrates equal pass counts, pins workers to one CPU, alternates inside blocks and reverses fresh pair launch order. Defaults are PAIRS=3, BLOCKS=4, MS=4. These parameters may be set in the environment. Record the exact setup, text addresses, hot-byte check and binary checksums in the output directory.

The reporter validates exact plan membership, paired proofs, units, CPU and schedule across offsets. It uses native_report.py for process-level medians of log changes, then averages method means by fixture. Geometric change weights each fixture equally. Unit change uses predicted absolute CPU or wall delta for one document per fixture, weighted by the paired baseline measured in that comparison. The display includes per-cell reference ns/document and all raw effect estimates. Direction flags require all process pairs to exceed the common A/A 90th percentile absolute drift in the same direction on both clocks. The 0 column is a real A/A repeat, so it need not estimate exactly zero. Treat this noise filter as descriptive. An offset that moves only the isolated Cyrillic rows merits a narrower conclusion than an effect across natural text. Changes in nulls can indicate unrelated linked functions moving as well.

The script was statically checked and the report tested with mock TSVs including a deliberately mismatched proof. No timed runs are needed to reproduce the plain dummy smoke.

## First calibration on proof8

The parent-run panel used CPU 2, three process pairs, four blocks and four milliseconds per calibrated sample. `proof8-runs/report.txt` verifies matched signatures and schedules for all 36 cells. The new walker starts at 0x4662d0 and the other variants are exactly 16, 32 and 48 bytes higher. Its 352 hot bytes through RET agree with the existing stack6, proof8 and edges8 artifacts.

| Text padding | Walker address mod 64 | CPU, Cyrillic | CPU, exposed | CPU, nulls | Unit CPU, all |
|---|---:|---:|---:|---:|---:|
| 0 A/A | 16 | +2.32% | +0.23% | −0.13% | +0.83% |
| 16 | 32 | −16.57% | −9.92% | +0.50% | −10.62% |
| 32 | 48 | −9.68% | −7.02% | −1.04% | −6.40% |
| 48 | 0 | +16.53% | +4.43% | +0.81% | +5.53% |

The ratio of the two Cyrillic geometric CPU effects at mod 64 positions 0 and 32 is about +39.7%, consistent with the original regression. This is an indirect contrast against a shared 0-byte baseline. It does not imply that only this one routine changed placement. The relative movement in unexposed CPU controls was within 1.1%. A/A drift was 3.05% CPU and 34.50% wall. No Cyrillic comparisons clear the two-clock direction threshold, so this is descriptive CPU evidence for a layout sensitivity. The source admission proof independently rules out the literal-window scanner on these dictionaries.
