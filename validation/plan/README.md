# General expression query experiments

Two independent changes reduce work for common rule shapes.

* `dispatch-ready.patch` lets one raw expression group use its input directly. The proof builder skips view setup and clears only the scratch state its contract consumes. Masks, local anchors, literal groups, joined views, and deferred veto handling retain their dedicated paths. Upstream commit `38abb67` carries this change.
* `veto-ready.patch` records early success eligibility once per dictionary. If every rule has a veto, the scanner buffers evidence and verifies candidates after the scan. The specialized single-veto path can still check its veto separately. Upstream commit `c0c0759` carries this change.

Apply these two review patches in order on `e5f97829404ed8042921be9eeb6d951ff307532a`. The measurements isolate the changes from concurrent work on shared folds and the direct dictionary. Each measured patch applies independently on that baseline. `dispatch.patch` precedes the dispatch documentation and regression test. `veto.patch` combines both changes and precedes final veto comment and documentation edits. All workers also use `kit/extended.patch`, which permits external fixture loading in the profile benchmark.

## What changed in this sample

Percentages measure cost change. A negative value means lower cost. The first two numeric columns use equal fixture weights. The next two use baseline CPU time per document or per full fixture pass. The last two count case/API pairs whose direction repeated beyond the matched A/A reference on both clocks.

| Comparison | Cells | CPU | Wall | CPU per document | CPU per pass | Lower | Higher |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Raw dispatch vs baseline across six languages | 288 | −5.96% | −6.40% | −2.07% | −3.70% | 72 | 0 |
| Same rules with alternating normalized views | 288 | +0.23% | +0.29% | +2.53% | +1.38% | 1 | 5 |
| Nine-language logic and mixed controls | 324 | −1.26% | −1.08% | +1.79% | +0.51% | 25 | 12 |
| Veto vs dispatch, single witnesses | 72 | −20.07% | −19.96% | −40.47% | −34.63% | 34 | 0 |
| Veto vs dispatch, batch witnesses | 72 | −19.71% | −20.23% | −41.19% | −35.47% | 32 | 0 |
| Veto vs dispatch, find and all IDs | 72 | +0.81% | +1.61% | +0.30% | +0.69% | 0 | 0 |

Single raw expression queries saved most setup on short text (−12.15% CPU), then medium (−4.02%) and long (−1.36%). With equal fixture weights `find_all_into` fell 9.62%, `find` 6.72%, `match_ids_into` 3.73%, and `is_match` 3.62%. The original logic-only family showed −4.83% CPU across 108 cells. Results for transformed and mixed expressions are less favorable. Six long Portuguese, Romanian, and Swedish `mixed-small` position queries increased 8.51–11.56% in the dispatch binary. On a selected 24-cell repeat of the long mixed and mixed-small controls, dispatch alone gave +6.86% CPU (10 higher). Both changes together gave −0.49% CPU (0 higher, 0 lower) against the original worker. The mixed slowdown depends on the binary. The selected `hold-repeat` follow-up is kept out of the pooled averages.

The veto panel is deliberately conditional on every rule including a veto. Its single-witness CPU cost fell 43.85% on long text, 8.53% on medium, and 0.59% on short. On the ordinary Spanish, Italian, and Dutch raw panel the incremental effect for `is_match` and `match_ids_into` combined was −2.64% (6 lower, 2 higher). The matching transformed panel showed −0.72% (1 lower, 0 higher). These generated dictionaries and document lengths have no assumed production frequency.

Two other branches were screened. `slots.patch` tested a generation stamp for sparse proof slots and gave +0.12% CPU across 72 raw position cells. `presence.patch` combined veto eligibility with shortcuts for threshold-one delivery and deduplication. It gave −8.29% across 72 raw witness and ID cells against baseline. Follow-up comparisons isolated veto eligibility to reduce implementation complexity.

## Measurement and verification

The TSVs under `runs/` come from `scripts/perf/native_pair.py` on Linux CPU 4. For each case/API, two fresh worker pairs ran four alternating ABBA or BAAB blocks each. The selected `hold-repeat` used three pairs. `results/labels` records CPU, plan, variant, reference, candidate binary path, calibrated target milliseconds (2, 3 or 5), block count and pair count. `aa` compares the original binary to itself. `vs-aliased-aa` compares the dispatch binary to itself. `vs-veto` compares dispatch to the combined change. Plain `veto` compares the original binary to the combined change.

Workers use equal pass counts within each pair. Their workload units and proof digests must agree. A block contributes the log ratio of each side's total time. Take medians within each pair and across pairs, then average methods within each fixture before aggregating fixtures. A direction counts only if each pair exceeds the panel's 90th percentile absolute A/A log drift on both clocks. This is a descriptive repeatability threshold. The machine was shared and the short samples include scheduling noise. `results/sensitivity.txt` removes entire four-slot blocks when a wall time exceeds 1.15 times worker CPU time. With at least two surviving blocks per pair, all 72 veto single-witness cells qualify and their CPU estimate moves from −20.07% to −20.04%.

Callgrind in `work/` provides a separate check. The difference between 30 and 10 passes cancels shared startup. On English short topics, `find_all_into` fell from 1,947 to 1,523 simulated instructions per document (−21.78%). Portuguese long `mixed-small` fell 0.16% despite higher native costs. This comparison cannot determine the source of the native slowdown.

`qa-logs/` retains library, all-feature, formatting, Clippy and extended differential test outputs for the review variants. Dispatch passed 246 default library and 446 all-feature tests. Both changes together passed 247 and 447 respectively. The separately run extended test passed for each variant and covers 205,738 cases across five contracts. `logs/` captures original scratch commands and executable hashes for provenance. For a portable run use the scripts below.

## Reproduction

Run from a Matcher checkout containing the baseline revision. Set `P` to this directory. To recompute the archived reports without any corpus or Rust build, run

```sh
export PYTHONPATH="$PWD/scripts/perf"
python3 -B "$P/report.py" | diff - "$P/results/summary.txt"
python3 -B "$P/sensitivity.py" | diff - "$P/results/sensitivity.txt"
python3 -B "$P/work/counts.py" | diff - "$P/work/counts.txt"
(cd "$P" && sha256sum -c --quiet SHA256SUMS)
```

To rebuild the workers and repeat two panels on Linux, choose a new output directory. This example uses Python 3.12, Git, Cargo and a temporary worktree per worker. `prepare.py` can also take `--inputs DIR` with local copies of the 18 pinned Universal Dependencies v2.16 files. Otherwise it downloads missing sources and verifies their digests.

```sh
OUT=$(mktemp -d)
python3 -B "$P/prepare.py" "$OUT/data"
python3 -B "$P/replay.py" solo-q "$OUT/data" "$OUT/raw"
python3 -B "$P/replay.py" veto-id "$OUT/data" "$OUT/witness" --candidate vs-veto
```

Use `--limit 3` for a smoke test or `--bins BASE CANDIDATE` for prebuilt extended workers. Select plan names from `plans/`, omitting the extension. Worker compilation uses the locked bench profile with one Cargo job. The default CPU is the first available in the process affinity mask.

* `solo` and `rules` use identical generated dictionaries and test documents with raw or alternating raw/normalized rules. The four families contain 96 topics, 192 exceptions, 400 choices, or 128 localized rules. The `s` split covers German, English and French. The `q` split covers Spanish, Italian and Dutch. Position plans exercise `find` and `find_all_into`, and ID plans exercise `is_match` and `match_ids_into`.
* `fresh`, `confirm` and `hold` cover nine languages with 256 logic rules, 256 mixed rules, or 32 mixed rules. All Latin-script panels use training-derived vocabulary and deduplicated test text. Short inputs are 12–110 UTF-8 bytes. Medium and long documents pack sentences through at least 300 and 4096 bytes, respectively.
* `veto` uses the held Portuguese, Romanian and Swedish text with 192 generated raw rules per family. Boundary guards, counts, alternatives and rarer positive terms each pair with a veto. `veto-id` measures `is_match` and `find_any`, `veto-batch` measures their batch versions, and `veto-check` covers `find` and `match_ids_into`.
* The supplementary `core-eval` panels use the repository's `target/bench-data` directory as the second argument after running `python3 scripts/perf/prepare_bench.py --verify`. For `natural-cjk-s`, use the output of `validation/replay.py natural-cjk OUT --limit 1` from tag `archive/matcher-rethink` as the data directory. Its `compounds/external` folder supplies those head-sharing controls.
