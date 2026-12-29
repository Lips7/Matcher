# Interleaved batch expression experiments

The independent candidate is [guarded.patch](guarded.patch), based on c85ef090. It affects batch_find, batch_match_ids and batch_find_all, including caller-owned output. The two early-witness methods retain their existing dispatch. All patches here apply separately to the same revision.

## Algorithm and limits

A short expression row with source-aligned DFA offsets can use the existing four-document interleave. Retain one accepting state and end per match position. Each state still owns its full ordered suffix chain. Finish each document independently, using the ordinary counters, guards, original spelling checks and position finalizer. A miss needs no per-document scratch. The 64-row tile stores up to 24 terminal states per row, about 12 KiB of stack before row descriptors and counters. A saturated row restarts before contributing any facts. This trades a possible partial rescan for bounded memory. No new unsafe code or platform feature is needed.

The scheduler requires eight nonempty rows below the existing 384-byte evidence threshold. A row needing a changed projection or a larger block uses its ordinary scanner. Direct-majority rules, independent SIMD prefixes, scalar aliases and anchored single groups retain their existing plans.

## Measured scope

| Guarded panel | API cells | CPU | Wall | Lower / higher |
| --- | ---: | ---: | ---: | ---: |
| Short mixed-case expressions | 99 | −25.42% | −25.55% | 81 / 0 |
| Same texts and expressions, raw only | 99 | −29.86% | −30.02% | 87 / 0 |
| Chunks of eight and 24 rows | 90 | −14.57% | −14.70% | 56 / 0 |
| Ordinary short expressions | 72 | +0.88% | +0.89% | 0 / 1 |
| Built-in expression controls | 96 | +0.22% | +0.33% | 0 / 4 |

The mixed-case panel uses 11 languages and 24, 128 or 512 rules. Its CPU change is −27.05% for first proof, −27.98% for IDs and −21.06% for all proofs. Chunked gains were −9.29% at eight and −19.55% at 24. The raw and chunk variants reuse the short data. They are sensitivity checks. Three further 54-cell panels, fresh, confirm and hold, ranged from −0.19% to +0.34% CPU. The gains concentrate on short expressions using unfiltered byte DFAs. They cannot be generalized to all batch calls.

The longer core-repeat check covers four fixtures including those implicated by the original direct-majority issue or the guarded screen. Across 12 selected cells CPU moved +0.08% and elapsed cost rounded to 0.00%. No repeat cleared the drift threshold in either direction. This selection is separate from the broad panel.

## Alternatives and controls

* hits projected up to 32 rows at once and buffered full triples. It gained 13.91% CPU on the short panel but lost on six Greek and Russian cells. Mixed non-ASCII pilots were close to flat.
* bounded kept only source-aligned rows and bounded the stored terminal count. Short CPU fell 26.10%. ready added individual fallback and coverage for normalized single groups. It displaced the fast direct-literal exit in decisions/covered-small, increasing first-proof CPU by 259.71%. guarded excludes direct-majority groups.
* signed used an offset relative to the first accepting row to combine lane tests with a bitwise AND. It cost 3.92% more CPU on 144 built-in batch cells, 2.68% more on 60 corpus cells and 5.65% more on 48 varied cells. Reject this variant.

## Replay

From this directory run `python3 -B summary.py` to validate schedules and regenerate [summary.txt](summary.txt). Run `python3 -B check.py guarded` for API and family details. Each matched A/A and A/B run uses the same CPU and workload checks. Two fresh process pairs each alternate four ABBA/BAAB blocks targeting 3 ms per sample. The selected core-repeat controls use three pairs, six blocks and 8 ms. Shared-host scheduling can affect both clocks. The headline averages median block log ratios per process pair, then takes the median across pairs and gives equal weight to fixtures after averaging their APIs. Lower and higher require both clocks in every pair to clear the panel's 90th-percentile absolute A/A drift. Unit and pass columns weight by the corresponding baseline costs.

With the repository and its parent validation kit available, use a fresh output path.

```sh
python3 -B replay.py guarded novel-short-all /tmp/verify-batch --repo /path/to/Matcher --kit /path/to/validation/replay.py --cpu 3
```

The script builds the base and candidate in detached worktrees with the same external harness. Supply `--data` instead of the kit to use a prepared panel directory containing external/index.tsv. The raw variant uses raw.py to change the family to expression and preserve the exact texts and terms. Built-in inputs use MATCHER_BENCH_DATA. The checked two-cell replay with existing binaries is in replay-smoke.log. The final unit and Clippy logs are unit-guarded.log and lint.log.
