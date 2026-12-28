# Recovering the Matcher performance branch

The parent of this archive commit is the tested tree at `5ace3b2`.
The other archive tag,
`archive/kernel-next-recovery`, holds the fragments available before rebuilding.
Neither tag claims to be the lost Git object `7426256`.

## Evidence and scope

The historical terminal report compared eight changes to `e848b2e`. That object,
the complete final patch, and the original panel inputs were unavailable.
The primary comparison here uses the actual published parent `f8c1a49`. The
secondary comparison uses a partial reconstruction. Direct comparisons of
percentages across the two generations of panels would mix rule and code changes.

The rebuild restores the DFA and lane plans, suffix-chain cutoffs, shared
condition facts, scoped counts, vetoes, paired views, coverage checks, source
range projection, stable raw witnesses, and independent mask evaluation. The
new eligibility checks account for generated non-ASCII folds. Query code can
deliver presence evidence directly when no subscriber requires a deletion cut.
A speculative raw scan on all multi-view dictionaries was rejected after
lower hit rates exposed repeated scans. No SIMD backend was replaced.

## Query panel

Each of five families runs against five fixed sources, 256 inputs per source,
through five single-document APIs. The 16-by-16 meal and hotel combinations
are controlled examples. The other sources use the repository's MASSIVE,
Banking77, and Kubernetes dev fixtures. The panel was used for tuning. It does not estimate production traffic. The same bench source is used for all binaries.

Callgrind counts instructions only inside `measure_panel`. Each window executes
three passes over the input batch. Native runs use 17 rounds of 32 passes per
cell, with the pair order reversed on the return pass. Each API's full results
are verified before timing. The measured loops check result counts. One cell gets one vote
regardless of its duration. The overall median excludes `find_any`, which shares
the witness path. It includes 100 cells. A negative change means less work or
less elapsed time.

| Query | Instructions | Time forward | Time reverse |
| --- | ---: | ---: | ---: |
| is_match | −23.86% | −32.22% | −34.17% |
| find_any | −23.89% | −25.68% | −29.31% |
| match_ids_into | −34.80% | −35.33% | −41.96% |
| find | −59.81% | −62.20% | −60.76% |
| find_all_into | −59.88% | −62.58% | −60.13% |
| Four distinct contracts | −36.22% | −40.38% | −39.45% |

Against `f8c1a49`, 87 of 100 cells save over 5% of simulated instructions,
with none increasing over 5%. Both traversal orders give the same rounded
aggregate. In native runs, 7 and 6 cells respectively take over 5% longer.
Wall-clock measurements on the shared VM include scheduling effects. The
benchmark was pinned to one vCPU. Other cores ran tests and builds during
parts of the run. No physical ARM throughput was measured.

Six cells including `find_any` slowed by over 5% in both traversal orders.
We repeated each of these cells in six alternating ABBA and BAAB blocks,
using seven rounds of 64 passes per process. Their median changes ranged
from −24.22% to −0.33%. In particular, the short MASSIVE route `find`
change was −0.33% in the paired rerun. The first measurements are retained.
The recheck is diagnostic and does not replace data in the table.
Run `python3 validation/recheck.py "$BASE_PANEL" "$FINAL_PANEL"` with the
prepared dev data to regenerate `panel/recheck.tsv`.

`proxy.patch` applies to `544eb0d` and backs out selected final optimizations
using recovered compiler, projection and scanner snapshots. It retains other
rebuilt code. The proxy is a diagnostic. Relative to it, the median instruction
change is −4.23% and 46 of 100 cells save over 5%. Three short MASSIVE ID
cases cost more than 5% extra, with a maximum of 8.30%. The historical
last-eight-commit result cannot be verified with this proxy.

## Additional data on the final tree

The supplemental run switches the three public sources to their holdout splits
with the same benchmark binaries. Ignore the two controlled sources, which
repeat the development run. This leaves 15 rule/source pairs, 3,840 documents
with rules, and 60 cells across four contracts. Median simulated instructions
fell 18.27%, with 49 of 60 cells improving by over 5% and none worsening.
The source medians were −10.88% on MASSIVE, −18.27% on Banking77 and −54.63%
on Kubernetes. The last two fixes came from the standard suite. We repeated the holdout comparison on the resulting tree.

The panel reads only a directory named `dev`. For the supplemental run,
point `MATCHER_BENCH_DATA` at a fresh temporary directory with a `dev`
symlink to the prepared `holdout` directory. This leaves both original
directories unchanged. The reference uses the CSV split field and alternating
Kubernetes articles directly. Run it with `--holdout` after the TSV path.
The raw files are `panel/base-held.tsv` and `panel/final-held.tsv`. Filter
`panel/held-change.tsv` to the three public sources and omit `find_any`
before computing the median.

## Standard suite and targeted checks

The standard suite includes construction, the public queries and batch
calls. Each run has 1,427 measurements. The dev and holdout verification
files cover 21 cases each, including dictionary and result signatures.
`suite_report.py` checks those files byte for byte and requires matching
case keys and proofs across all four standard runs. It gives each row one
vote. The two medians for each binary are combined before computing changes.
The median across these 1,427 changes is −1.14%. The five batch API medians
range from +0.67% to +0.97%. Many timing differences are smaller than the
variation between repeated runs.

The broader suite exposed two costs absent from the panel. A 32,768-rule
mixed dictionary performed subscriber lookup in the inner scan callback.
Returning a pattern first restored inlining. A delayed veto could rescan the
whole document even after seeing the veto itself. The new position check
uses the earliest still-unchecked end, including a possible tie. The table
`suite/profile.tsv` records the per-callback counts. Running
`python3 validation/suite/profile.py "$BASE_SUITE" "$FINAL_SUITE"` with
Callgrind and the pinned data reproduces the two endpoint columns.
The sparse and miss cases went from about 52% additional instructions to
about 3%. The late veto position query went from +42.10% to +1.39%.

The files in `suite/before/` are targeted checks on `c4a178a` before the
last two fixes. The final paired checks in `suite/paired-*.tsv` and `suite/second-*.tsv`
used `scripts/perf/bench_pair.py` with a 5 ms sample target. Two construction
cases remained above repeat noise in all six blocks. Building the tiny
normalize-short-hit dictionary took 9.49% longer, about 34 ns on this host.
Building the single conjunction in compound-dense took 49.65% longer,
about 386 ns. These are separate from the query measurements. Across all
124 standard construction rows the median was −1.74%.

## Reproduce the comparisons

Use a full clone with this tag checked out. Python 3.12, Rust 1.101.0 and
Valgrind 3.24.0 were used on an AMD EPYC 9V74 Linux VM. Per-cell instruction counts and per-round times
are in `panel/` and `suite/`. The reference checker implements scalar projection
and substring matching for the fixture grammar using repository mapping data.

```sh
python3 validation/reference.py validation/panel/final-ir.tsv
python3 validation/compare.py validation/panel/base-ir.tsv validation/panel/final-ir.tsv /tmp/ir.tsv
python3 validation/compare.py validation/panel/proxy-ir.tsv validation/panel/final-ir.tsv /tmp/proxy.tsv
python3 validation/compare.py validation/panel/base-forward.tsv validation/panel/final-forward.tsv /tmp/time.tsv
python3 validation/suite_report.py
```

To build the historical controls in disposable directories, add the panel
files to the baseline and the patched proxy without changing their engines.

```sh
root=$PWD
work=$(mktemp -d)
git worktree add --detach "$work/base" f8c1a49
git worktree add --detach "$work/proxy" 544eb0d
git -C "$work/proxy" apply "$root/validation/proxy.patch"
for name in base proxy
do
  git -C "$work/$name" restore --source=5ace3b2 -- matcher_rs/Cargo.toml matcher_rs/benches/panel.rs matcher_rs/benches/panel scripts/perf/panel_ir.py
done
python3 scripts/perf/prepare_bench.py --verify
export MATCHER_BENCH_DATA="$root/target/bench-data"
cargo build --locked --profile bench -p matcher_rs --bench panel --bench suite --message-format=json
```

Build the other versions with the same Cargo command in each worktree.
Use the compiler-artifact executable field from Cargo's JSON output for `PANEL_BIN` or `SUITE_BIN`.
The Callgrind wrapper needs an output directory that does not yet exist.

```sh
python3 scripts/perf/panel_ir.py "$PANEL_BIN" "$work/profile"
python3 scripts/perf/panel_ir.py "$PANEL_BIN" "$work/profile-reverse" --reverse
"$PANEL_BIN" --rounds 17 --repeat 32 > "$work/forward.tsv"
"$PANEL_BIN" --rounds 17 --repeat 32 --reverse > "$work/reverse.tsv"
"$SUITE_BIN" --tier standard > "$work/standard.tsv"
"$SUITE_BIN" --focus corpus-dev --verify-only > "$work/dev.tsv"
"$SUITE_BIN" --focus corpus-dev --holdout --verify-only > "$work/holdout.tsv"
```

## Correctness and portability

`checks/tests.tsv` shows individual invocations, many of which overlap.
The ignored extended reference test ran separately with 26 suites and 7,913
documents each, comparing five queries. The randomized checker ran 1,316,000
dictionary and document pairs. It reuses parsing and projection from the
library and independently enumerates matches and verifies their bounds.
The focused checks in `checks/replay.sh` work in a temporary Git worktree.
The exhaustive binary DFA check covers 511,560 dictionary and text pairs.
The projection model uses a hand-authored scalar table. The long-text veto
check compares all five APIs to direct string matching in 18,432 cases.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo clippy --locked -p matcher_rs --all-features --bench profile --bench memory --bench panel -- -D warnings
cargo test --locked --workspace --all-features
cargo test --locked -p matcher_rs --test test_transformed_reference -- shared_conditions_extended --ignored
python3 -m unittest discover -s scripts/perf
bash validation/checks/replay.sh
```

AArch64 Linux musl with NEON ran under QEMU 10.0.13 with `-cpu max`.
The WebAssembly core tests ran in Node 24.22.3 on WASI Preview 1, rebuilding
in separate configurations with `-C target-feature=+simd128` and
`-C target-feature=-simd128`. The Node runner accepts the compiled .wasm
path followed by `--test-threads=1`. These are functional checks.

The Python tests ran against the locally built extension. Java ran via Maven
with JDK 21. Node and Bun each ran the same contracts against the native and
WASI builds. Both scalar and SIMD WASI artifacts were built. The integrated
WebAssembly figures in the test table also include a separate focused Rust
test of the single-veto end boundary in each WASI configuration.
