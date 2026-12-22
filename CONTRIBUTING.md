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
just test-rs        # Core feature checks and doctests
just test-bindings  # Python and Java integration tests
just test-scripts   # Check workspace and binding versions
just test           # Rust, Python, Java and release versions
```

Run `just build` to prepare all bindings. Use `just build-java` for the JNI
library or `just build-py` to install a release build into `matcher_py/.venv`.
Use `just test-py` or `just test-java` to exercise one integration.
When changing a query, cover the Rust contract first and check the corresponding
binding results, including UTF-8 offsets and empty input.

### Pre-commit Checks

Pre-commit hooks are configured in `.pre-commit-config.yaml`. Run before committing:

```shell
prek run
```

Hooks run according to the staged file paths: Rust formatting checks, Clippy, documentation builds, and language-specific linters. Hooks use the same read-only lint recipes as `just lint-check`. Run `cd matcher_py && uv run ruff check --fix` to apply Python fixes explicitly.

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

Build timings report the median of five builds after one warmup. Each sample
excludes dropping the previous matcher. The suite times all four buffer reuse
methods alongside the allocating queries.

The runner saves results and comparisons under
`scripts/bench_records/<tier>/<UTC timestamp>/`. It uses the latest compatible
run of the same tier as the baseline. Positive deltas mean slower or larger.

Keep the machine idle and run one comparison at a time. Check result proofs
before interpreting timing differences. Compare identical fixtures, queries,
toolchains and backends. Record commit IDs and machine details alongside the
measurements. Report construction time and memory where relevant.

Run `just profile CASE QUERY 3` with samply installed, for example
`just profile compound-dense find 1`. Use `just fuzz-smoke` for short
runs against temporary copies of both seed corpora.

## Release checks

Preview with `scripts/bump-version.sh --dry-run X.Y.Z`. The actual command
reads workspace members with `cargo metadata` and updates manifests, lockfiles,
the local Maven project version and the changelog. Check
the diff before committing. Run `just lint-check`, `just test` and
`just fuzz-smoke` before publishing.

From `matcher_py`, build a wheel with `uv run maturin build --release --locked --out dist`
and a source distribution with `uv run maturin sdist --out dist`.
The tag workflow checks versions with
`scripts/bump-version.sh --check vX.Y.Z` before building. Only `matcher_rs`
and Python distributions are published. Build Java from source.

## Project Structure

- `matcher_rs/` — Core Rust library (all algorithms)
- `matcher_py/` — Python bindings (PyO3)
- `matcher_java/` — Java bindings (JNI)

See [DESIGN.md](./DESIGN.md) for the architectural walkthrough.

## License

By contributing, you agree that your contributions will be licensed under MIT OR Apache-2.0.

## Transform data

Run `uv run scripts/generate_process_map.py --check` to verify the pinned
downloads, generated maps and manifest. Omit `--check` to regenerate them.
A trailing tab represents an empty replacement.

Run `python3 scripts/audit_process_map.py --corpus` for an offline check of
idempotence, maximum output bytes, overlapping keys and dictionary collisions.
Add `--baseline PATH` pointing to an older process_map directory for a diff.
The collision counts are the number of distinct words sharing a complete
output with another word under each individual file's mapping. The raw
ROMANIZE file contains unspaced readings. These counts measure collisions,
not query false positives.
