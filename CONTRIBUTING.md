# Contributing to Matcher

## Prerequisites

Install rustup and just. The repository selects stable Rust in
[rust-toolchain.toml](rust-toolchain.toml). Just recipes choose Forge when
available and place its artifacts in `target/forge`; Cargo uses `target`.
Use `MATCHER_BACKEND=llvm just test` to exercise the Cargo fallback.

To build and test all languages, install uv, Python and JDK 21.
Use the checked-in Maven wrapper for Java. The optional coverage and fuzz
tasks require `cargo-tarpaulin` and `cargo-fuzz`, respectively. Fuzzing uses `cargo +nightly`. On non-Apple AArch64, use
`RUSTFLAGS="--cfg matcher_nightly_sve" cargo +nightly test -p matcher_rs`
to opt into experimental SVE detection. Stable builds use NEON when available.
The Python binding and maintenance
scripts have separate uv environments. Run `just --list` for available tasks.

## Development Workflow

### Branch Naming

Create a descriptive branch from `master`:

```shell
git checkout -b fix-romanize-boundary
```

Use hyphens, not slashes. Keep names short and descriptive.

### Making Changes

```shell
just check          # Type-check all workspace targets
just fmt            # Auto-format all Rust code
just test-quick     # Default-feature Rust tests
just test-rs        # Core feature checks and all-feature workspace tests
just test-bindings  # Python and Java integration tests
just test-scripts   # Check workspace and binding versions
just test           # Rust, Python, Java and release versions
just lint-check     # Same checks as the commit hook
just verify         # Complete lint and test suite used by CI
```

Run `just build` to prepare all bindings. Use `just build-java` for the JNI
library or `just build-py` to install a release build into `matcher_py/.venv`.
Use `just test-py` or `just test-java` to exercise one integration.
When changing a query, cover the Rust contract first and check the corresponding
binding results, including UTF-8 offsets and empty input.

### Pre-commit Checks

Install the hook with `prek install`. Both `prek run --all-files` and the
commit hook run `just lint-check`. It checks formatting, Clippy, Rust docs,
Python lint and types, Java Checkstyle, the script types, the checked-in maps,
Java wire declarations and version alignment. These checks require the full
development toolchain even for a single-language change.

Run `just verify` for the complete suite. The macOS CI job uses this entry
point. Linux and Windows jobs run `just lint-rs test-rs` for platform coverage.
Release tags reuse the test workflow. Coverage runs through `just coverage`.

Put public API tests in `matcher_rs/tests/test_*.rs`. For private invariants,
mirror the source module under `matcher_rs/tests/unit/` and load it with
`#[cfg(test)]` and `#[path]` in its owning module. Run these with
`cargo test -p matcher_rs --lib`.

Rust, Python and Java consume [the same cases](matcher_rs/tests/fixtures/contracts.tsv).
Each UTF-8 row contains a case name, input text, expected matches and a JSON
rule table separated by tabs. Expected triples use `id:start:end` ordered by
start, end and ID. Use `-` for no match and `error` for an invalid table.
Add behavior shared by all three bindings here. Keep ownership, exceptions
and native representation tests in their respective language suites.

### Commit Messages

Use the format: `scope: concise imperative summary`

```
fix: correct Romanize boundary handling for multi-char sequences
feat: add batch_match_ids to Python bindings
refactor: share candidate filtering across exhaustive queries
docs: explain when the compiler selects a literal probe
test: cover Delete matches across view boundaries
```

### Pull Requests

- Fill out the [PR template](./.github/PULL_REQUEST_TEMPLATE.md)
- Keep PRs focused on a single concern
- Run the full test suite before submitting: `just lint-check && just test`
- Update `DESIGN.md` if you change non-trivial internals

### Benchmarking

Use `just bench-quick` for a smoke run, `just bench` for the standard suite,
and `just bench-full` for extended coverage. Use `just bench-matrix tiny-hit` (or omit the filter for all matrix cases),
`just bench-corpus`, `just bench-corpus-parallel`, and `just bench-batch` for
focused diagnostics. `RAYON_NUM_THREADS=4 just bench-batch` reports per-document
latency, batch throughput on the caller and on one or four workers, and scaling
relative to the calling thread. The [corpus guide](data/README.md) describes the inputs.

The Rust `suite` target handles every tier and focused recipe. Matrix and corpus
timing output uses the same TSV columns as the suite, with nanoseconds per
document for queries, nanoseconds per build, and bytes for `heap_bytes`.
Use `just bench-corpus --verify-only` for document, byte and hit totals.
The batch scaling report keeps its throughput and worker-efficiency columns.
Run one exact case with
`cargo bench --locked -p matcher_rs --features parallel,diagnostics --bench suite -- --case mixed-rules/8192-t25-dense`.
Explicit cases use the selected tier's sample duration and the full catalog.

Build timings report the median of five builds after one warmup. Each sample
excludes dropping the previous matcher. The suite times all four buffer reuse
methods alongside the allocating queries.

The runner saves results and comparisons under
`scripts/bench_records/<tier>/<UTC timestamp>/`. It uses the latest compatible
run of the same tier as the baseline. Select a record explicitly with
`python3 scripts/bench.py --tier quick --baseline PATH`. Positive deltas mean
slower or larger. The report stores individual samples and flags changes within
either run's median absolute deviation as uncertain. Treat quick as a smoke test.

For a paired comparison, build each revision with
`cargo build --locked --profile bench -p matcher_rs --features parallel,diagnostics --bench suite --message-format=json`
and save the suite executable named in the compiler output before switching revisions.
Run `just bench-pair ./baseline ./candidate corpus-dev/mixed-long-literal-8192`.
Six blocks alternate ABBA and BAAB, checking identical inputs and proofs.
Each block compares the mean of the two candidate process medians with the
mean of the two baseline process medians. The range shows the observed
extremes across blocks. The `repeat_gap_pct` column reports the median of
the twelve same-binary gaps, each divided by its pair's mean. A direction
is reported only when all six changes exceed that gap in the same direction.
Append `--fail-above 5` to fail only when every block exceeds both 5% and the
repeat gap. `base_value` and `delta_value` give the median baseline and paired
absolute change in nanoseconds per document, nanoseconds per build or bytes.

For short queries, rebuild both suites with the same harness and try
`python3 scripts/bench_pair.py ./baseline ./candidate batch/short-hit-512 --query batch_find_any --sample-ms 24`.
Each of five timed samples uses a calibrated loop targeting 24 ms. Run the
same command with the baseline on both sides to check local noise. Recheck
small effects across sessions. Machine load and CPU frequency can affect
multiple blocks together.

Separate a repeatable change from one worth maintaining. For each query
and hit distribution, multiply the absolute time change by calls per
second. Sum the results and divide by 1e9 to estimate CPU cores for serial
work. Account for build frequency and memory separately. A 1 ns change at
one million calls per second is 0.001 core. Check slow requests separately
when latency matters. Without production frequencies, report representative
scenarios and label any assumed mix.
Keep exploratory runs separate from acceptance runs on the holdout split.

Keep the machine idle and run one comparison at a time. Check result proofs
before interpreting timing differences. Compare identical fixtures, queries,
toolchains and backends. Record commit IDs and machine details alongside the
measurements. Report construction time and memory where relevant.

### Diagnosing a workload

All profiling recipes accept `SUITE/CASE` and a query name. Unqualified corpus
names select dev. Examples include `matrix/shared-anchor-late-veto`,
`mixed-rules/8192-t25-dense`, `batch/short-hit-512`,
`literal-shape/ascii-long-64-miss`, `rotating-dev/mixed-long-literal-8192` and
`distinct-holdout/mixed-long-literal-8192`.

- `just diagnose matrix/shared-anchor-hit match_ids_into` emits JSON. The
  `instrumentation` feature is exclusive to this diagnostic run. Its process-wide
  counters include Rayon worker threads. `first` starts with cleared query storage
  on the caller and workers, and `reuse` repeats the identical schedule. This
  controls scratch reuse, not CPU caches. The `build` query reports plans only.
- `just profile corpus-holdout/mixed-long-literal-8192 find_all_into 3` saves a
  samply recording and a hotspot report. The report selects query or dictionary
  build stacks, weights samples by per-thread CPU deltas when available and
  includes matching engine stacks on workers inside the parallel query window.
  Inclusive percentages overlap. Inspect the raw trace for scheduling and
  unresolved symbols.
- `just profile-hardware matrix/tiny-hit is_match 3` requests an Instruments
  CPU Counters trace on macOS or a perf stat report on Linux. This measures
  the whole process, including fixture preparation and checks. Hardware event
  availability and permissions depend on the host. Missing counters are unknown.

Use `just profile-memory SUITE/CASE QUERY` to count allocation and reallocation
requests, peak additional live bytes and net live bytes in a separate executable.
Use `build` for dictionary construction. Queries report two passes after validation,
so thread-local scratch may already be warm. Counts are process-wide, include
worker threads and output buffers, and exclude allocator overhead and RSS.

Use `just fuzz-smoke` for short
runs against temporary copies of both seed corpora.

## Release checks

Preview with `scripts/bump-version.sh --dry-run X.Y.Z`. The actual command
reads workspace members with `cargo metadata` and updates manifests, lockfiles,
the local Maven project version and the changelog. Check
the diff before committing. Run `just verify` and
`just fuzz-smoke` before publishing.

Build a wheel and a source distribution from `matcher_py` with
`uv run maturin build --release --locked --out dist` and `uv run maturin sdist --out dist`.
From the repository root, use `just smoke-wheel matcher_py/dist /path/to/python` with one wheel in the
directory and the corresponding interpreter. It installs into an isolated
environment and checks the stubs, typing marker, queries and pickle. The
tag workflow runs `just check-release vX.Y.Z` for fuzz smoke tests, version
checks and Rust packaging. It tests each wheel before
uploading it. Musllinux wheels run via `just smoke-musllinux VERSION` in Alpine. Only `matcher_rs`
and Python distributions are published. Build Java from source.

## Project Structure

- `matcher_rs/` — Core Rust library (all algorithms)
- `matcher_py/` — Python bindings (PyO3)
- `matcher_java/` — Java bindings (JNI)

See [DESIGN.md](./DESIGN.md) for the architectural walkthrough.

## License

By contributing, you agree that your contributions will be licensed under MIT OR Apache-2.0.

## Transform data

Run `just check-maps` to verify local table counts, hashes, idempotence and
composition tests without downloading Unicode data. Run `just verify-maps`
to compare against pinned upstream sources or `just generate-maps` to rewrite
the tables and manifest.
A trailing tab represents an empty replacement.

Run `python3 scripts/audit_process_map.py --corpus` for an offline check of
idempotence, maximum output bytes, overlapping keys and dictionary collisions.
Add `--baseline PATH` pointing to an older process_map directory for a diff.
The collision counts are the number of distinct words sharing a complete
output with another word under each individual file's mapping. The raw
ROMANIZE file contains unspaced readings. These counts measure collisions,
not query false positives.
