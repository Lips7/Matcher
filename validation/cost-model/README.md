# Fixed-work branch and cache simulation

The account below describes the diagnostic pair. The final rerun under
`release/` uses engines 3cf5cc0 and 33b3cfa. The ordered-scan intermediate
(df00299) is recorded under `ordered/`. The prior data in `results/`
explains why the earlier f7c98b4 was revised. All three contain 218 paired windows.
To replay the prior attribution example below, use an f7c98b4 candidate with
the same benchmark sources. The default reproduction script uses 33b3cfa.
See also `../profiles/prior-mixed-fold-2048-find.tsv` and its release counterpart.


The two suite executables use the same benchmark sources and compare engines
3cf5cc0 and f7c98b4. The sample covers 19 selected cases. It includes small
regression probes alongside longer literal, normalized and compound workloads.
Case and API frequency here has no production weighting.

Using the prepared MATCHER_BENCH_DATA directory and the suite executables
produced by the archive's reproduction script, run from this directory

```sh
python3 cost_model.py "$out/suite-base" "$out/suite-final" fresh
python3 changes.py fresh
```

The benchmark verifies each dictionary and query result. Query windows include
one pass over all documents after one warm pass. Build windows cover a single
construction. The script requires the expected suite, case and API set, one
numbered dump per window, equal summary and totals, an empty termination dump,
and agreement between summed counters and Callgrind's collection totals.
It pairs only identical suite, case, API, unit count and proof fields.

- `results/run.txt` records the Valgrind version, options and binary hashes.
- `results/events.tsv` contains both raw counter totals per matched window.
- `results/changes.tsv` reports the relative Ir change in percent and absolute
  changes per document or per build. Positive deltas mean more events.
  Access counts data reads and writes. Branch and misprediction totals include
  conditional and indirect branches. I1 counts instruction cache misses,
  D1 includes data read and write misses and LL includes both instruction
  and data misses at the last simulated cache level.

All events are **simulated**. The model uses separate 32 KiB 8-way L1 caches
and a shared 16 MiB 16-way last level with 64-byte lines, held constant on both
sides. The virtual machine's reported last-level cache geometry is unsuitable
for this comparison. Code and data placement, allocator behavior and execution
order can affect the counts. Filtering changes that order compared with the
complete Ir runs. Each focus starts a fresh process. Within it, uncounted setup
and warm-up may affect subsequent simulated state. Single-document and tiny
rows are particularly sensitive to these effects.

No instruction weight or miss penalty is assumed. These counts cannot tell
which misses overlap, how much memory latency is exposed, which instructions
depend on earlier results, or how the native processor predicts and executes
the branches. Use paired native timing for latency and throughput conclusions.


## What changed

The 218 matched windows comprise 16 builds and 202 query passes. These
examples give absolute changes per document alongside relative Ir changes.
They apply only to the listed workloads.

| Case and query | Ir | Branches | Mispredictions | D1 misses |
|---|---:|---:|---:|---:|
| mixed-medium-literal-2048 / find_all_into | −19.15% | +286.22 | +1.77 | +7.00 |
| en-long-normalize-1024 / find | −62.63% | −1579.00 | −4.00 | −283.63 |
| bank-compound / find_all_into | −6.21% | −6.20 | +1.87 | −0.02 |
| mixed-fold-2048 / find | −14.91% | −1258.75 | −10.50 | −24.79 |
| han-fold-2048 / match_ids_into | +3.31% | −773.88 | −5.46 | +7.63 |

The mixed-medium scan tests candidates as it goes instead of accumulating a
bitmask. A separate conditional branch follows each register bit test.
The cost depends on how often the native predictor gets the outcome right.
The English normalization win is query-specific. Its `find_all_into` count
of 620,145 instructions per eight documents is unchanged.

The mixed-fold `find` row shows why a smaller count can still lose native
throughput. In the full varied run, self instructions per document in
`scan_lanes::<4, ...ordered...>` fall from 5,138.46 to 2,074.67 while
`scan_contiguous::<...earliest...>` rises from zero to 2,528.38.
The identity-offset route can use `earliest`, whose dense scan advances one
cursor. The next transition depends on the preceding table lookup. In
`ordered`, four independent cursors can hide some of that latency. This is
a possible explanation to test with native comparisons of separate changes.
To reproduce the attribution, use the full traces from the archive replay
in a checkout with the matching `scripts/perf/work.py`.

```sh
python3 scripts/perf/work.py "$out/raw/base/varied/ir.tsv" \
  "$out/raw/final/varied/ir.tsv" --profile mixed-fold-2048/find
```

## Register-only instructions and simulated memory traffic

The raw mixed-medium `find_all_into` pass has 31,655 additional simulated
data references over 64 documents. The x86-64 instruction trace explains
why this increase cannot establish higher memory traffic. In
`matcher_rs::query::literals::plain::scan_windows`, register-only `bt`
instructions execute 2,865 times before and 21,422 times after. Valgrind
3.24.0 assigns one read and one write to each of these instructions even
though neither operand references memory. The extra 37,114 simulated
references exceed the entire net increase. Synthetic references can also
affect the cache simulation. The TSVs preserve the unmodified counters.

Run the following from this directory to repeat the single-case audit on
x86-64 with GNU nm and objdump. It checks the result proof and the same Ir,
Dr and Dw totals as the corresponding filtered run and reconciles the
instruction self costs with every event total before writing
`fresh/register_bt.tsv`. Different compiler output may change or eliminate
the corresponding instructions and symbol.

```sh
python3 register_bt.py "$out/suite-base" "$out/suite-final" fresh
```
