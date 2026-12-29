# Parallel expression prefix checks

Use `bounded.patch` on Matcher `17cd04b85bdef1cd449c55d2c0e28cf964d7bb54`. The independent `design.patch` documents its execution model. The additional `horizon-test.patch` exercises an early long alternative followed by a shorter completion in both positional APIs. The three earlier prototypes also apply individually on this same baseline. The harness extension is `extended.patch`. No input text, dictionaries or executables are included.

## Mechanism and cost

A hit needs four matching prefix bytes. For each possible start, twelve SIMD tables test all ordered pairs of byte positions within that prefix. A spelling owns one of eight bucket bits, so clearing bit five before lookup preserves every ASCII case variant. A surviving bit requests a full byte or ASCII-case-insensitive comparison. The evaluator still verifies the original spelling, guard, threshold and source span. The test covers a punctuation alias and UTF-8 starts, overlapping matches and dense fallback.

At least one spelling must start with ASCII. Every spelling is 4–64 bytes. A 64-row backend accepts 16–512 distinct spellings. Narrower tables cap admission at three spellings per row. This additional index uses 8 KiB of hash heads, 768 bytes of SIMD masks, one entry and one copy of each spelling. Buckets with more than 16 verification records disqualify the index. The default scanner remains available if candidates run dense. Switching at the first unvisited start preserves overlap and multiplicity. A counted alternative can need end ordering across different spellings, so the compiler excludes those groups. On positional queries the old end-based cutoff is disabled during a prefix scan.

* `scalar` probed one hash per start, four at a time. It helped short messages and slowed paragraphs and full documents.
* `vector` introduced parallel filtering for joined views. Long exhaustive measurements varied sharply by dictionary.
* `wide` covered raw and normalized groups and bounded dense candidate work. Four raw medium ID queries regressed.
* `bounded` retained the raw presence-only ID path, separated out the full-block callback and limited narrow SIMD tables. It keeps prefix probes below 4096 bytes per view. A long witness query may still use short windows.

## Measurement

See [summary](results/summary.txt) for signed cost changes. Negative values are faster. CPU and wall columns give fixtures equal weight after averaging API log ratios. uCPU and uWall estimate one unit per fixture, rCPU and rWall one complete pass per fixture. No traffic model is assumed. Native workers ran on logical CPU 1 of a shared AMD EPYC 9V74 Linux VM with AVX-512 VBMI. No non-x86 speed claims follow. Each primary cell used two fresh worker pairs, four ABBA/BAAB blocks per pair, and 3 ms calibration. Reused A/A measurements had the same plan, CPU, document counts and digests. Lower and higher require every fresh pair on both clocks to exceed the corresponding 90th percentile absolute A/A log drift. These are screening flags. Related panels overlap and some are used for tuning.

* [Nine Western languages](results/western.txt) span 216 mixed-rule single API cells. CPU fell 14.26% and wall 14.32%. CPU fell 19.59% on short messages, 16.82% on paragraphs and 5.75% on long documents. Five cells were flagged slower. The 54 long-document batch cells averaged +0.07% CPU with four slower flags.
* [Short and medium batches](results/hold-batch-bounded.txt) cover 48 mixed-rule cells in Portuguese, Romanian and Swedish. CPU fell 21.56% on short messages and 15.61% on paragraphs. Wall fell 22.05% and 16.33% respectively. All 24 short cells and 17 out of 24 medium cells were flagged lower, with no increases flagged.
* [Ordinary mixed expressions](results/ordinary.txt) cover 288 cells across six languages. CPU fell 8.77% overall, 12.06% on short messages, 10.24% on paragraphs and 3.80% on long documents. Seven cells were flagged slower.
* [Raw expressions](results/solo-bounded.txt) span 144 cells in Spanish, Italian and Dutch. CPU fell 15.40% overall and 20.86% on short messages. The same underlying documents recur in other plans.
* [Natural language controls](results/natural-bounded.txt) cover 120 mixed-expression cells with non-Latin dictionaries of 512 spellings. [Cross-script controls](results/diverse-bounded.txt) cover 72 literal cells. These measure possible collateral changes to other execution paths.

The [longer recheck](results/recheck.txt) covers every slower flag from initial bounded comparisons. It uses fresh A/A and A/B controls, three process pairs, six blocks and a 6 ms target. Six of sixteen cases still exceeded the paired drift for their own panel. These include two Italian medium choice searches, two Italian medium exception searches, one short Dutch choice search and one long Romanian batch. CPU increases ranged from 6.04% to 12.52%. Each recheck panel has only one to seven cases. Pooling all sixteen A/A repeats instead produces a wall drift threshold of 24.40%, making that comparison inconclusive. Check both clocks per cell before interpreting these numbers.

The bounded worker passed [259 library tests](results/lib.log), including checks against scalar byte comparisons. The horizon test was added afterward and passed in the combined checkout. [Clippy](results/clippy.log) passed with warnings denied. The [release oracle](results/oracle.log) checked 18,576 combined dictionary/document cases, 69,003 matches and ten single and batch APIs using the profiled library. Its reference compiles one matcher per rule. The reference shares the parser and transformation implementation.

## Reproduction

From a Matcher checkout set P to this folder. Python 3 and the repository's native benchmark scripts can validate the bundled measurements offline.

```sh
export PYTHONPATH=$PWD/scripts/perf
python3 -B "$P/report.py" | diff - "$P/results/summary.txt"
python3 -B "$P/check.py" bounded fresh,confirm,hold
python3 -B "$P/check.py" bounded rules,rules-extra
python3 -B "$P/recheck.py" | diff - "$P/results/recheck.txt"
```

Latin script fixtures come from the checksum-verified Universal Dependencies 2.16 generators in Matcher tag `archive/matcher-continuum`. The following commands rebuild them and replay one panel on Linux. Use an available CPU. The worker builder uses detached temporary worktrees, a locked bench profile and one Cargo job. Existing extended workers can be supplied with `--bins BASE CANDIDATE`.

```sh
out=$(mktemp -d)
git archive archive/matcher-continuum validation | tar -x -C "$out"
python3 -B "$out/validation/plan/prepare.py" "$out/data"
python3 -B "$P/replay.py" fresh "$out/data" "$out/sample" --cpu 1
```

For natural and diverse fixtures run the earlier tag's `validation/replay.py` with `natural-other` or `diverse`, a fresh output path, `--repo` pointing at the Matcher checkout and `--limit 1`. Use that output path as the data argument to this folder's replay script. The generated `compounds` and `mix` directories provide the exact inputs.
