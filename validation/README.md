# Matcher performance study

The tag `archive/matcher-horizon` adds validation files to its parent `843829b` on `perf/matcher`. That parent contains the product, tests, benchmark harness and design notes. Compare its engine to `5036736`. The baseline executable uses `5bd24fe`, which adds the cold thread benchmark without changing the engine. Both ends use the same extension for external data. The main branch was left alone.

## Results

The table gives percentage changes in cost. Negative values mean less time for equal work. Each row is a separate study population. Workload weights for users of this library are unknown.

| Population | Task | Fixtures | API cells | CPU | Wall | Lower | Higher |
|---|---|---:|---:|---:|---:|---:|---:|
| Built-in panels | batch | 154 | 770 | -1.03% | -0.97% | 80 | 33 |
| Built-in panels · corpus-dev | batch | 21 | 105 | -2.58% | -2.00% | 21 | 3 |
| Built-in panels · corpus-holdout | batch | 21 | 105 | -3.43% | -3.15% | 20 | 2 |
| Built-in panels | single | 104 | 728 | -2.59% | -2.55% | 68 | 11 |
| Built-in panels · corpus-dev | single | 21 | 147 | -3.07% | -3.02% | 15 | 0 |
| Built-in panels · corpus-holdout | single | 21 | 147 | -4.00% | -3.91% | 19 | 1 |
| Six-language panels | batch | 144 | 720 | -25.51% | -26.20% | 403 | 22 |
| Six-language panels · long | batch | 48 | 240 | -34.17% | -35.34% | 162 | 7 |
| Six-language panels · medium | batch | 48 | 240 | -22.77% | -23.52% | 135 | 1 |
| Six-language panels · short | batch | 48 | 240 | -18.69% | -18.73% | 106 | 14 |
| Six-language panels | single | 144 | 1008 | -24.55% | -24.92% | 684 | 4 |
| Six-language panels · long | single | 48 | 336 | -30.20% | -30.70% | 222 | 2 |
| Six-language panels · medium | single | 48 | 336 | -20.55% | -20.88% | 235 | 1 |
| Six-language panels · short | single | 48 | 336 | -22.55% | -22.82% | 227 | 1 |
| Held languages | batch | 72 | 360 | -27.60% | -28.47% | 212 | 3 |
| Held languages | build | 72 | 72 | -15.48% | -15.83% | 16 | 12 |
| Held languages | single | 72 | 504 | -26.79% | -27.43% | 350 | 0 |
| Rule distribution | single | 72 | 288 | -34.45% | -35.15% | 266 | 6 |
| Dense scripts | single | 24 | 120 | -2.45% | -2.08% | 18 | 7 |
| Diagnostic matrix | single | 83 | 581 | +1.96% | +2.00% | 4 | 14 |
| Additional languages | batch | 24 | 24 | -23.32% | -23.41% | 19 | 0 |
| Additional languages | single | 24 | 96 | -18.41% | -18.51% | 74 | 1 |

The existing corpus, synthetic suites, diagnostic matrix, ordinary expression variants and external panels answer different questions. Keep them separate. The two corpus partitions inside the built-in totals also appear on their own for clarity. The 13-language collection uses public sentences and deterministic rules learned from training text. These are workload models. There is no production trace or traffic-weighted headline here.

[中文结果与取舍](RESULTS.zh-CN.md)

**How to read the table.** Lower and higher count cells where every process pair moved beyond both clock thresholds in the initial screen. Those thresholds are panel-specific. An API cell counts one combination of case and output contract. Each fixture has equal weight in the cost summary. Rows for particular lengths or individual corpus partitions are subsets of the rows above them.

**Where it helped.** On the first six languages, normalized, mixed and infrequent literal rules benefited most. Removing both mixed families and the redundant single APIs still reduced single CPU by 15.88%. For the high-, middle- and low-frequency literal bands together, the separate work tracer logged 6,168 candidate starts for medium-length first-match calls at the baseline and 3,097 at the endpoint. On short first-match calls, candidate checks fell from 43,673 to 13,907. More input blocks can be visited while doing less verification. Growing windows and joint scans can also increase folding and candidate notifications. No individual work counter predicts end-to-end cost.

**How much scheduling matters.** In the six-language panel, 992 of 1,008 single cells retained enough observations after filtering. With those same cells, single CPU changed by −23.51% unfiltered and −23.47% filtered. For 698 of 720 batch cells the figures were −22.37% and −22.31%. The main table preserves all cells. Built-in batch cost changed by −1.03%. The 4,096-word external batch panel changed by +0.70%. On the built-in Callgrind workloads, simulated instructions changed by +0.13% single and −0.48% batch, including the diagnostic matrix for single calls. Callgrind and the external timing panels differ in input mix and available SIMD.

**Resource tradeoffs.** The new per-thread table costs about 520 bytes on this host. In the new-thread allocation trace the sum of allocation and reallocation calls moved from 2,179 to 2,140 for single workloads and from 2,495 to 2,488 for batches. These counts span the allocation suite. They do not measure resident memory. The 16 KiB lane buffer is in a separate frame.

**Remaining regressions.** Among the 113 initial increases, 35 cleared both thresholds in the longer rechecks and 25 more cleared only the CPU threshold. That includes 19 repeated two-clock increases in the built-in batch panel and 11 in the diagnostic matrix. For the six languages, a Boolean choice on long text cost 23.30% more CPU, versus 32.27% less on short inputs and 8.44% less on medium inputs. Long `find` on that same family saved 23.63%. The shared index trades an early proof in raw text for less work on other results. Two Han compound fixtures changed by +10.28% on single Boolean queries. Short Chinese normalization across two corpus partitions changed by +2.80% for batch `find`. Look at the absolute per-unit medians as well as the ratios.

**How the last changes were chosen.** For 12 long normalized position cells in three languages, CPU changed by +11.53% at the earlier delivery stage. Resuming at the first key and reordering a safe probe brought this to −13.56%. Using the same boundary for literal positions and IDs brought it to −23.18%. Returning the suffix from the character iterator directly gave −23.58%. Every stage was measured against the same baseline.

### Confirm the numbers

From the repository root at the validation tag, the following checks use only Python's standard library and the included samples.

```sh
(cd validation && sha256sum --quiet --check ARCHIVE.sha256)
python3 -B validation/audit.py
python3 -B validation/release.py
python3 -B validation/sensitivity.py
python3 -B validation/robustness.py
python3 -B validation/experiments.py
python3 -B validation/ir.py
python3 -B validation/results/work/read.py prior char-tail
python3 -B validation/results/tail/report.py
python3 -B validation/results/tail/cross.py
python3 -B validation/results/tail/attribution.py
python3 -B validation/dispatch/report.py
python3 -B validation/architect/key-ids-report.py
python3 -B validation/architect/key-ids-report.py key-ids spot-regular spot-builtin
```

The matching text files contain captured output. `release.txt` gives each API, rule family, length, control drift and all initial increases above drift. `sensitivity.txt` keeps one API per result contract and separates languages. It also records fresh reruns of all flagged cells, including the two-clock changes and marginal per-unit medians of repeated increases. Measuring only cells selected for regression makes those samples unsuitable for estimating overall performance. `cpu-only` keeps increases above CPU drift in all three repeat pairs even if wall time is inconclusive. `robustness.txt` compares the same eligible cells before and after removing whole blocks affected by scheduling delays. A missing repeat flag can reflect large control drift. It does not establish equivalence.

### Rebuild a comparison

Use a clean Linux checkout of this tag with Git, Python 3.12 and a Rust toolchain suitable for the lock file. The helper builds two detached worktrees in separate target directories. It can fetch the pinned UD files for a panel or use a directory with previously generated files and verify every checksum. Use a new output folder for each invocation. Omit `--limit` to run a full panel. The default CPU is the first allowed CPU. Use `--cpu` to select another.

```sh
python3 -B validation/replay.py hold-single /tmp/matcher-hold --limit 5
python3 -B validation/replay.py hold-batch /tmp/matcher-batch --data-root /tmp/matcher-hold
```

The main panel choices are `fresh`, `fresh-more`, `confirm`, `confirm-more`, `hold-single`, `hold-batch` and `hold-build`. Each of the first two pairs shares its own data directory. Use the corresponding `prepare.py` under `kit`, `confirm-log` or `hold` to prepare data independently. Source hashes and the train/test split are recorded there. `results/unseen` has an additional four-language fetch and selection recipe. The scripts under `scripts/perf` prepare and run the built-in suites. Other shell scripts and notes record the exact cloud run, including original paths under `/workspace/scratch`, tool caches, CPU numbers and worktree names. Adjust those for a different host. The archive excludes downloaded texts, generated dictionaries, build directories and executables.

## Measurement decisions

- The host reported an AMD EPYC 9V74 under KVM. Five logical CPUs were available with a four-CPU quota. Rust was 1.101.0 and Cargo used the bench profile. Different workers and test builds could run on other logical CPUs. Scheduling, code layout, frequency and VM quota affect timings.
- Each side uses its own process pinned to the same logical CPU. The main comparisons use two fresh process pairs and four alternating ABBA or BAAB blocks per pair, targeting 3 ms per sample, or 4 ms on the four-language follow-up. Pass counts are calibrated before collection and held equal within blocks. This amortizes timer cost over repeated work. Per-unit nanoseconds describe those batches of work. They do not measure the latency of an individual call.
- `scripts/perf/native_pair.py` checks the unit count and proof. The workload checks enforce ID sets and ranges, and validate arbitrary witnesses by membership. `native_report.py` verifies CPU, proof and sampling schedule. Use the median of block log ratios in each pair, then the median across pairs. Average the logs within a fixture and give fixtures equal weight. The reported change is the exponential of this average minus one. Builds, single documents and batch API calls are always separate.
- Each panel has a matching unchanged-binary control. A repeatable direction in the first screen needs every pair to clear both absolute log-drift thresholds, estimated at the 90th percentile of the control for the corresponding clock. This is a noise screen. Related documents, API aliases and reused rule lists give correlated cells. No statistical independence or significance claim is implied. Rechecks use three new pairs, four blocks and 9 ms samples per cell with their own controls.
- `labels` gives CPU, plan, output, A, B and optional timing arguments. `plans` contains selectors, `runs` contains raw paired samples and `builds.tsv` gives binary hashes and Cargo freshness flags. A false flag means Cargo compiled the target for that build. The intermediate labels are `core` for 3218111, `delivery` for f28a9db with the same production source as e74570a, `offset` for the 5cb2380 trial differing only in disabled debug assertions, `key-ids` for 1f3b42c, and `char-tail` for the final engine. The candidate patches in `architect` and `results` also retain alternatives that were discarded. Pilot results remain exploratory. Several earlier rows experiments were rebuilt after a cache problem. See `row-recheck/README.md` for the corrected comparisons. The stale trial samples are excluded.
- `ir.txt` gives Callgrind work at equal units and proof. Simulated instructions have different costs, and the simulator hides the native wide backend. `results/explain` attributes exclusive work to symbols. `results/work` instruments logical work outside the timing builds. `results/fresh` counts allocations independently on new threads and warmed threads. `results/full/frames.tsv` checks the generated stack frames, including the isolated lane buffer.

## Data and decisions

Training and test sentences come from Universal Dependencies r2.16. The first group uses German GSD, Spanish AnCora and English EWT. The second uses French, Italian and Dutch. Sentences matching training text after case folding are excluded from test inputs. Short messages span 12–110 UTF-8 bytes. Medium and long texts concatenate sentences to at least 300 and 4,096 bytes. Vocabulary ranks, rare terms, 4,096-term sets, normalization, logical expressions and mixed raw/normalized rules vary while texts stay fixed. See `kit/prepare.py` for exact definitions.

Portuguese Bosque, Romanian RRT and Swedish Talbanken were withheld through the delivery decision. Their results then motivated the first-key work. Treat them as follow-up data for the last two commits. The later Danish DDT, Indonesian GSD, Turkish IMST and Czech CAC samples independently check the normalization hypothesis on different rule frequencies. Those results informed the final decision too. None of these panels can estimate performance on every future dictionary.

### What was reopened

1. `history/REVIEW.md` maps the original objections to the six earlier Git archives, including 16 historical decisions and three priority reopenings. The raw drift audit appears in `history/drift.tsv`. `critical`, `architect` and `counter` contain independent reviews, including contrary findings.
2. The shared-scan decision now uses the actual evidence subscriptions left after interning. A normalized DFA can fold ASCII transitions while preserving the non-ASCII bytes of mixed terms. Verification still distinguishes raw spelling and a non-ASCII key can expand entirely to ASCII. See `scope-log`, `results/norm` and the differential tests. A deliberately repeated case mismatch can still force substantial raw verification. That pressure case is a diagnostic, with no assumed production weight.
3. `partial-log`, `witness-log` and `results/full` explore vector filtering, bounded partial loads and witness verification. `results/width` forces AVX2 and SSSE3 on the same x86 CPU for selected intermediate-build checks. Scalar and portable fallbacks remain. The sparse word scan in `results/map` skips ASCII-only words and decodes isolated Unicode leads from the original UTF-8. Dense words revert to the ordinary walk.
4. `early` compares growing projection windows to a restart. On the 220 long mixed documents in its work trace, prefix completions rose from 45 to 217 and owned input fell from 239,992 to 18,428 bytes. Carry facts only across safe cuts. The bounded last-fact table uses 32 slots and about 520 additional bytes of thread-local storage on this 64-bit build. Collisions defer proof to the final pass. Alternatives included a single slot, a compiler-side mirror and a sparse vector. See `results/last`.
5. `large-log` evaluates ordered versus buffered lanes on exhaustive searches. The isolated 16 KiB buffer remains outside short paths. `row-recheck` and `results/batch` compare per-row vector work with interleaving. A guarded sample can choose row scans without consuming input. For 4,096-term dictionaries, the retained batch scanner used 21.68% less CPU than individual calls on 90 selected cells. Keep that route.
6. `results/anchor` compares immediate, six-lane, small-first-block and scoped delivery. A short first block is useful for conjunctions with no pending veto. Singleton proofs retain immediate delivery. Pending nominees remain available through final verification. On the isolated 216-case combination panel, delivery reduced single CPU cost by 9.37%. Less frequent conjunctions cost 1.44% more. Expanding early delivery unconditionally was much worse for ordinary low-hit paragraphs.
7. `architect/KEY.md` and `critical/KEY.md` cover the late findings on first-match and exhaustive normalization. The initial change to probe a prefix before checking all keys regressed English. A streaming index that declined an earliest-match search has already established ASCII in this case. Excluding such paths avoids the duplicate test. Returning the first changed suffix lets both positional and ID results reuse the prefix. IDs append the remaining edits directly without constructing spans. The isolated 446-cell comparison and targeted repeats are in `architect/key-ids.report` and `architect/key-ids-spot.report`.

8. The remaining short-query regressions motivated a last comparison between the unchanged worker, direct borrowing from the character iterator, forcing that change inline, and isolating the uncommon deletion check. The first nine-language cross-check and the exposed built-in cases favored direct borrowing. See `results/tail` and `dispatch`. The `*-key-ids.txt` intermediate reports and `-replicate` runs preserve the earlier endpoint. The `-retest` files cover the final endpoint. Pass `key-ids` to the release, sensitivity and robustness scripts to recompute the earlier results.

## Verification

The final logs are in `qa/843829b`. All of these checks passed.

- Rust formatting, Clippy with warnings denied across workspace targets and features, and 28 benchmark tooling tests.
- 440 workspace tests with all features, 430 core tests with defaults and 430 with default features disabled. The separate extended differential oracle covers 205,738 generated cases across five query contracts.
- 435 AArch64 tests under QEMU, 234 WASI tests with SIMD and 234 without. Each configuration skips the separately exercised extended oracle by default. These are portability checks. The timings were collected natively only on the x86-64 host.
- 97 Python and 26 Java tests, with Java 17 bytecode verified. Bun and Node each passed 21 native and 21 WASI tests in each of the default, explicit SIMD and explicit scalar binding checks. These suites overlap.
- The instrumented comparisons agree in workload size and result proof for 5,475 logical work records and 2,266 Callgrind records. The 5,271 integrated timing cells include 72 builds. The 113 increases that cleared both initial thresholds have new, longer paired samples and controls.

There is no claim of a universal optimum. The scope of an additional change should be justified by a removable class of work and evidence across ordinary inputs. Prefer remeasurement on different hardware and independent corpora to fitting another threshold to these fixtures.
