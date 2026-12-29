# Aligned UTF-8 normalization in joined expression queries

The source baseline is Matcher `c85ef090e29e47cbdfe22179c0081df82af07f73`. Apply only `barrier-checked.patch` for the guarded vector implementation. The separate `design.patch` documents its behavior. The separate scalar experiment and its incremental patches are described below. The benchmark harness adds `extended.patch`. This directory includes the paired timing samples and generators without executable workers or corpus files.

## Why the query can skip position mapping

Joined expression groups either check stable raw terms or verify remapped hits against the original spelling. Both can share one transformed scan when every input scalar has exactly one output scalar of the same UTF-8 width. All byte positions and scalar boundaries then remain valid. A raw subscriber still uses the source for spelling and guards. A normalized subscriber checks the transformed neighbors, which can have different word classes.

For pure normalization on non-ASCII inputs of at least 128 bytes, an x86 worker with AVX-512 VBMI, BW and F can process 64 lanes at once. Existing scalar and architecture-specific paths handle unsupported machines. One generated constant certifies that the ASCII edits are exactly lowercasing. The current table admits 88 two-byte scalar pairs differing by 32. The calculation flips the continuation's bit five and sometimes increments the lead. Each admitted lead has its own bit in a generated table ordered by scalar. Additional leads beyond eight stay on the ordinary route. A pair starting at lane 63 carries one flip to lane zero. A second, conservative table filters supplementary candidates. A remaining key that actually changes the text discards any partial copy and invokes ordinary projection before emitting evidence.

The four tables add 256 bytes of shared read-only data without changing dictionary layouts. The original guarded implementation's worker reports 6,004 additional text bytes via GNU size. Only changed inputs take a copy, using the reusable text buffer. A late unsupported edit can rescan most of a window. The same non-ASCII precheck as the baseline avoids unnecessary work when the group's conditions allow it.

## Measurements

See [summary](results/summary.txt) and [worker sizes](results/workers.txt). Negative changes mean faster execution. CPU and wall are geometric ratios with equal fixture weight after averaging APIs in log space. Unit and replay show cost estimates for one document and one full pass per fixture. Plans overlap and some were used to choose the implementation. The results describe this machine and these workloads.

* The scalar prefix walk and fused evidence storage experiments made little difference. A vector candidate iterator reduced CPU in small mixed dictionaries by 17.81% but increased simulated Russian workload cost by 4.23%.
* Direct vector folding without the non-ASCII precheck reduced CPU by 32.93% on the mixed small fixtures. The cost on unchanged Han text rose 11.43% at 32 rules and 13.95% at 2,048 rules. Restoring the existing precheck removed those slower flags.
* The measured `barrier.patch` reduced CPU by 32.46% at 32 mixed rules and 28.87% at 2,048. Wall fell 32.67% and 29.07%. Every one of these 16 cases cleared the paired drift screen on both clocks. The longer [repeat](results/check-barrier.txt) again flagged all 16 lower and no increases across the 32 mixed and Han cells. Dense ASCII mixed rules were little changed at +0.18% CPU overall across 16 built-in cells.
* Across [72 generated cells](results/extra-barrier.txt) CPU fell 16.20%. All 24 mixed-script cells screened faster. Five Russian cells screened slower. All 24 Russian miss documents contain Ё, requiring fallback after the first such character. The [longer Russian repeat](results/extra-miss-barrier.txt) flagged five increases in the 12 miss and spread cells. Long unchanged, late-edit and frequent-edit controls averaged −1.16% CPU with two lower flags and zero higher.
* Natural expression controls averaged −3.05% CPU over 96 cells, case-preserving dictionaries −3.17% over 66, and the Ukrainian, Bulgarian and Armenian set −3.97% over 72. The two Latin panels averaged −0.26% and +0.67% over 72 cells each. The detailed reports identify adverse cases, including Arabic and Romanian cells.
* A guard for the generated ASCII premise and a comment on deterministic lead allocation produced `barrier-checked.patch`. The original and guarded workers have identical [.text digests](results/bench-text.txt). The guarded library passed [263 tests](results/lib.log) and [Clippy](results/clippy.log) with warnings denied. The [focused test](results/targeted.log) checks every Unicode scalar, including exceptional edits after a partial copy.

Measurements used logical CPU 2 of a shared AMD EPYC 9V74 Linux VM. Each cell used two fresh worker pairs, four alternating ABBA or BAAB blocks and 3 ms calibration. The check, extra-confirm and extra-miss repeats used three fresh pairs, six blocks and 5 ms calibration. A/A controls have the same plan, processor, unit counts and result digests as A/B. Each panel reuses its baseline A/A for different alternatives. A lower or higher flag requires every process pair on both clocks to exceed the corresponding 90th percentile absolute A/A log drift. These are screening counts. No production traffic assumptions or non-x86 performance estimates follow.

## Independent same-width scalar experiment

The separate `scalar.patch` and `scalar-design.patch` apply to the original baseline. Use `from-checked.patch` and `from-design.patch` only for a checkout that already has the guarded vector and design patches. The executable code in the timed scalar worker is identical in source to this experiment. Its additional compiler guard test was added after the worker build.

Each exceptional scalar's mapping already requires an exact lookup. If the replacement is one scalar of the same encoded length, the experiment writes its complete byte sequence into the lazily allocated output. Even if it ends in a later block, continuation bytes cannot be ASCII or leads. Every vectorized pair is identified by its own disjoint lead in the original input. A masked vector store only touches ASCII capitals and bytes of those pairs. The current mapping admits 2,565 same-width scalar edits, including 418 supplementary inputs. Any change of width or scalar count retains the full fallback.

The [focused tests](results/scalar-focused.log) require the direct path for every eligible scalar. They also cover a supplementary edit straddling blocks next to vectorized pairs, with a later expansion forcing a full restart. Independent raw and normalized guards around ⼀ and 一 differ on both sides of a word. The tests check those differences for both stable and remapped dictionaries at all block lanes. See [library tests](results/scalar-lib.log) and [Clippy](results/scalar-clippy.log).

* Cyrillic built-ins at 32 and 2,048 rules fell 29.27% and 21.01% in CPU cost. Mixed-script results fell 30.18% and 25.59%. The two Han sizes showed +0.19% and +1.38% with no directional flags.
* Every generated mixed-script and Russian case screened faster. CPU fell 37.80% across the 24 Russian cells and 47.46% for the [12 longer Russian repeats](results/extra-miss-scalar.txt). The generated English repeat32 boolean case screened higher. The 16 built-in mixed-rule controls averaged +0.03% CPU, with one increase and one decrease.
* Natural expressions fell 1.95% with 14 lower flags and zero higher. The [72 language controls](results/language-check-scalar.txt) averaged −0.06% CPU and +0.49% wall with 11 lower flags and eight higher. One mixed [late-expansion](results/extra-edges-scalar.txt) ID query rose 21.16%. These tradeoffs and the remaining fallback cost matter when comparing the two alternatives. Each was measured against the original baseline.

## Replay

From a Matcher checkout set P to this directory. Python 3 and the repository's benchmark scripts can validate the timing evidence offline.

```sh
export PYTHONPATH=$PWD/scripts/perf
python3 -B "$P/report.py" | diff - "$P/results/summary.txt"
python3 -B "$P/check.py" barrier small,large
(cd "$P" && sha256sum -c SHA256SUMS)
```

The Linux worker builder uses a locked bench profile and one Cargo job in temporary detached worktrees. Select a free logical CPU. Use `--bins BASE CANDIDATE` to supply existing extended executables. The default candidate is the timed barrier implementation. The built-in small, large, check and built panels and all extra panels require no external text.

```sh
out=$(mktemp -d)
python3 -B "$P/replay.py" extra . "$out/sample" --cpu 2 --candidate barrier-checked
python3 -B "$P/replay.py" check . "$out/repeat" --cpu 2
python3 -B "$P/replay.py" extra-miss . "$out/ru" --cpu 2 --candidate scalar
```

Optional panels use the Universal Dependencies 2.16 generators from Matcher tag `archive/matcher-continuum`. The generator fetches pinned sources and checks manifests. Local verification used the existing source layout, including re-generation and checksum verification of the novel and language panels. The data argument is the root containing the corresponding external directory.

```sh
python3 -B "$P/prepare.py" "$out/data"
python3 -B "$P/replay.py" fresh-eval "$out/data/flow/data" "$out/fresh" --cpu 2
```

| Plan | Path under generated data |
|---|---|
| fresh-eval | flow/data |
| hold-check | horizon/hold/data |
| natural-check | rethink/mine/compounds |
| novel-check | validation/unstable/novel |
| language-check | validation/unstable/language |
