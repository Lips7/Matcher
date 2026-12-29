# Repeated spellings and projected ranges

These experiments compare separate builds based on 843829b. All use the same external workload patch. Percentages are changes in cost on this host. No traffic mix is assumed.

## Why revisit full scans

The archive at `archive/matcher-horizon:validation` reports results for equally weighted fixtures. The companion `weighting.py` asks how those figures compare with a job that makes the same number of calls to each fixture or replays the entire input of each fixture once. It uses four single APIs, `is_match`, `find`, `find_all_into` and `match_ids_into`, and the matching batch results. CPU shares use marginal medians for each cell of the char-tail worker. The paired sensitivity columns use the original worker's marginal cost as the weight for each cell's paired cost ratio. Rows with different breakdowns overlap.

* The two exhaustive contracts consume 84.2% of the built-in single CPU and 75.3% in the nine-language workload at equal calls per fixture. Replaying every row gives 75.5% and 71.9%. The larger raw literal dictionaries and mixed expressions dominate those costs. The 54 single cells using the long mixed dictionaries and needing complete evidence account for 41.0% of the nine-language job at equal calls per fixture and 29.7% on full replay.
* On the ordinary expression panel the six long Boolean choice cells account for about 0.5% of CPU at equal calls per fixture. Both scopes independently find a proof in every one of the 110 long documents. The normalized proof finishes earlier in 63, the raw one in 43. Four are tied.
* `choices.py` resolves the first positive proof in source byte order and counts prefix completions strictly before 128, 256, 384, 512, 1024 and 2048 bytes. It maps edited spellings back to the source scalar's end. For a missing proof the scan length is the whole document. The choice generator aligns the frequent pairs of alternatives with frequent private conditions. Eight shuffles of the private terms retain the overall vocabulary and the rule count in each scope. All 880 long cases still settle in both scopes but the mean source position moves from 183 to 218 bytes and the share before 128 falls from 39% to 29%. Reversing the private word ranks moves the mean to 235 bytes. These counts do not predict the order in which a parallel scan will supply hits.

## Retiring repeated spellings

`certify.py` models the generated choice, exception, topic, localized and mixed expression families, all of which use threshold one. It enumerates overlapping hits, checks each scope and boundary, and deduplicates identical facts. For the first six languages it checks every case against the instrumented engine's full-scan event and position totals. Repeated facts alone cannot justify skipping a pattern. Other subscribers, spellings or needed counts may still be outstanding.

After every target attached to one spelling accepts the same occurrence at threshold one, its later occurrences can be skipped in a full scan. The index delivers nondecreasing view ends. That spelling has a fixed width, so its starts never move backwards either. Scalar projection preserves the ordering of both endpoints even when a source character expands. A different alternative can still improve the result and remains active. A failed raw spelling or guard keeps the pattern active. A counted subscriber keeps the whole pattern active too.

The census retires 15,692 of 33,046 long mixed events across nine languages (47.5%), avoiding 55.8% of accepted deliveries. The first six languages yield 47.5% and the next three yield 47.4%. The ordinary rule families retire 25,943 of 59,006 long events (44.0%). Across nine languages only 12.8% of medium and 1.9% of short events qualify. Retirement uses the existing 4,096-byte long-input boundary. It applies only on full scans. Language and rank do not influence dispatch.

Each retirement candidate reuses the existing per-thread pattern bitmap, lazily growing it to the highest completed pattern encountered. The representation stores a generation and 32 bits of membership per word. A thread using only the folded scanner may therefore allocate more scratch on first use. No new field or table is added to each matcher.

| Workload | Cells | Runtime flag v1 | Specialized v2 |
|---|---:|---:|---:|
| Nine languages, all mixed single calls | 216 | −1.34% | −4.10% |
| Long mixed, single positions and IDs | 54 | −7.81% | −13.40% |
| Shorter mixed, single positions and IDs | 108 | +0.69% | −0.59% |
| Mixed Boolean, all sizes | 54 | +1.36% | −1.16% |
| Long mixed, batch positions and IDs | 54 | −8.99% | −13.92% |
| Ordinary long expressions | 72 | −8.40% | −11.96% |
| Repacked positive, veto, count and rare expressions | 36 | −4.25% | −8.56% |
| Rare subset of the repacked expressions | 9 | +4.74% | −0.12% |

The first trial added a runtime flag in the visitor. The second routes before scanning and uses the same source for two compiler specializations. This lets the long version omit the witness path and lets the other version omit the retirement check. The second version added 17,380 bytes to the profile executable's text section compared with the prior worker. The first added 360 bytes. Source differences are limited to dispatch and the compile-time flag. The second version performed better across all three language groups, avoided the first version's losses on the rare dictionary and had no increases above both control thresholds. The screen does not establish equivalence of any two cells. Differences between v1 and v2 include code layout and separate timing campaigns.

## Two endpoint searches

In `Projected::original`, an identity map needs no offset lookup. Other maps have spans ordered by end offset, each containing copied bytes or the output of a replacement. For a nonempty hit the first span must end after the start, and the last must reach the end. If the first span already reaches the end it supplies both endpoints. Otherwise it has a successor. The adjacent variant checks whether that successor suffices before doing a second search. No size cutoff or rule condition was added.

`span_collect` and `span_meter.py` count these cases in a separate untimed test-profile worker built from 843829b. The instrumented worker checks that each range is nonempty and that both independent endpoint searches agree with the same-span condition. `span_report.py` checks that the measured case, API, proof and unit tuples agree with the runner output. The tables count four single contracts to avoid duplicating wrappers.

| Full-scan `find` | Calls to map endpoints | Nonidentity | Same span | Next span |
|---|---:|---:|---:|---:|
| Nine-language long mixed | 33,046 | 6,432 | 5,559 | 867 |
| Ordinary long expressions | 59,006 | 14,665 | 12,360 | 2,262 |

The measured exposure is far smaller than the fraction among nonidentity hits suggests. Of the 64 synthetic varied single cells involving a fold across both splits, only two individual mapped hits share a span across the measured contracts. Of the 133 mapping calls that actually search spans in the built-in corpus, 110 reach the next span and none use just one. The other mapping paths have different costs. Packed offsets index directly into a table. Deferred scalar ranges advance through a stage and rewind on a backward start. The reverse streaming method walks backward once. Tiled scans, full projections and shared projections already use the same `Projected::original` method. The language bindings use the Rust engine's original byte offsets.


| Workload | Cells | Same span | Same or adjacent |
|---|---:|---:|---:|
| Long mixed, single positions and IDs | 54 | +4.00% | −1.32% |
| Long mixed, single, at least one search skipped | 24 | +3.63% | −1.12% |
| Long mixed, single, no searches skipped | 30 | +4.30% | −1.48% |
| Long mixed, batch positions and IDs | 54 | +3.14% | −0.39% |
| Shorter mixed, single positions and IDs | 108 | +0.30% | −0.16% |
| Mixed Boolean, all sizes | 54 | +0.97% | +0.06% |
| Ordinary long expressions | 72 | +2.37% | −0.95% |
| Repacked expressions | 36 | +3.35% | −0.85% |
| Selected normalized language cases | 15 | +2.27% | −0.92% |
| Selected corpus, decision and varied cases | 45 | +1.33% | +1.04% |
| Selected matrix cases | 20 | +1.19% | +2.15% |

Both candidates were tested separately against the same starting point as retirement. These changes in CPU cost cannot be added to those of v2. The same-span check increased costs across the main panels. The adjacent version saved 1.92% on the 36 ordinary cells where it could skip a search, with no individual change clearing both drift thresholds. Among long mixed single queries the largest average savings arose in the group that could never skip a search. Both selected built-in panels had two cells each with repeatable increases on the adjacent version. The timings include effects of the surrounding compiled code and variation on this host. They give little evidence for keeping either shortcut.

Each candidate passed 239 library tests. The retirement regression test covers overlapping alternatives, shared spellings and counted conditions. The projection test checks all nonempty ranges in three transformed views against linear endpoint searches. The v2 and projection builds passed Clippy for matcher_rs tests with warnings treated as errors.
## Reproduction

From this directory, the primary comparisons and span counts can be checked with the Python standard library and the checkout's `scripts/perf/native_report.py`.

```sh
python3 -B summary.py
python3 -B span_report.py
```

`summary.py v2` restricts output to the specialized build. `summary-*.txt` record the individual reports. To inspect a panel use `python3 -B report.py v2 ud1-long ud2-long hold-long`. This writes per-cell summaries and prints drift and family splits. Each input with a suffix `-summary.tsv` is a derived table. The others in this directory are raw samples.

To recompute `weighting.py` set `MATCHER_HORIZON_ARCHIVE` to the extracted prior validation directory if it is outside the original workspace. `certify.py` and `choices.py` also use the generated training and test sets. `paths.py` accepts `MATCHER_REPO` and `MATCHER_SCRATCH` to locate the checkout and data. The checks use the preceding archive's preparation recipes. Run them with Python 3.12 and the same UD revision. The source recipe for `ordinary` is `scope-log/ordinary.py`, the recipe for `variety` is `early/variety.py`. The external texts and generated dictionaries are excluded.

`build`, `measure` and `span_collect` preserve original Linux paths and environment files. Use a fresh detached 843829b tree under the experiment directory and adapt scratch paths to the host. Apply a single candidate patch to that tree before using `build`. The v1 code patch and its separate test patch were saved at different times. The v2, shortcut and adjacent patches each include their own test. Both the baseline and timing workers use `kit/extended.patch` from the prior archive, which is applied by the build helper. The build uses a single Cargo job, a separate target directory and the bench profile. `workers.sha256` and `sizes.txt` identify the executables used in the measurements.

`select.py` defines the original panels using only case names, rule types and API names. The three language triples are called ud1, ud2 and hold. The long panels run `find`, `match_ids_into` and `find_all_into`. The rest panels cover the same contracts for shorter sizes. Witness panels use `is_match` at every length. The batch panels use the corresponding three long non-Boolean contracts. The ordinary panel uses different rule families on the original six languages. The variety panel repacks three familiar corpora into 7,200-byte passages. It includes rare and counted controls. The two projection trials additionally use `select_span.py` to include every measured normalized, built-in and matrix cell that consulted a span table in the counter run. This last selection depends on exposure, so those rows do not represent all built-ins or all normalized cases.

The multi-process comparison runs on logical CPU 3 with two fresh process pairs, four alternating blocks per pair and a 3 ms sample target. Each candidate has a matched run of the unchanged executable against itself on every panel. Controls are shared between candidates using the same panel. Work on other CPUs can still cause scheduling delays and frequency changes. Equal passes, units and result proofs are checked per block. Comparisons use median log ratios over blocks then across pairs, averaging APIs within a fixture and giving fixtures equal weight. A directional count requires both clocks in both pairs to exceed the 90th percentile of the corresponding control's absolute log drift. The final three columns in each summary give the number of eligible cells and CPU changes before and after excluding blocks with any wall/CPU ratio above 1.15, requiring at least two remaining blocks in each pair. Only the primary columns retain all cells.
