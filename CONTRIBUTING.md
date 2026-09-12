# Contributing to Matcher

## Prerequisites

To contribute to Matcher, please ensure you have the following tools installed:

- **Rust Nightly**: Configured in [rust-toolchain.toml](./rust-toolchain.toml). Install via [rustup](https://rustup.rs/).
- **just**: Command runner. Install via `cargo install just` or your system package manager.
- **cargo-nextest**: Test runner. Install via `cargo install cargo-nextest`.
- **cargo-all-features**: For checking/testing configured Cargo feature combinations. Install via `cargo install cargo-all-features`.
- **prek**: Pre-commit runner. Install via `cargo install prek`.
- **uv**: Python package/environment manager. Install via [astral.sh/uv](https://astral.sh/uv/).
- **Python**: The bindings declare Python >= 3.8; benchmark and maintenance scripts require >= 3.10. `matcher_py/` and `scripts/` have separate environments: run `uv sync` in the project you are working on.
- **Java (>= 21)**: Required for Java bindings (`matcher_java`). The `just` recipes use the included Maven wrapper, `matcher_java/mvnw`.
- **C compiler** (e.g. `cc` / `clang` / `gcc`): Required for C bindings (`matcher_c`).

## Development Workflow

### Branch Naming

Create a descriptive branch from `master`:

```shell
git checkout -b fix-romanize-boundary
```

Use hyphens, not slashes. Keep names short and descriptive.

### Making Changes

```shell
just check          # Fast type-check (seconds)
just fmt            # Auto-format all Rust code
just test-quick     # Default-feature Rust tests
just test-rs        # 16 feature combinations, defaults, and all-feature doctests
just test           # All languages (Rust + Python + Java + C)
```

The `cargo-all-features` allowlist in [matcher_rs/Cargo.toml](./matcher_rs/Cargo.toml) covers all 16 combinations of `dfa`, `simd_runtime_dispatch`, `rayon`, and `serde`. `test-rs` also tests the default `perf` alias and runs doctests with all features. Internal profiling/characterization features are excluded from the behavior matrix and included in workspace Clippy.

### Pre-commit Checks

Pre-commit hooks are configured in `.pre-commit-config.yaml`. Run before committing:

```shell
prek run
```

Hooks run according to the staged file paths: Rust formatting checks, Clippy, documentation builds, and language-specific linters. The Ruff hook can apply fixes. Use `just lint-check` for the repository-wide checks.

### Commit Messages

Use the format: `scope: concise imperative summary`

```
fix: correct Romanize boundary handling for multi-char sequences
feat: add batch_process method to C bindings
refactor: extract shared page-table helpers into replace/mod.rs
docs: update DESIGN.md density-based dispatch section
test: add proptest for Delete transform edge cases
```

### Pull Requests

- Fill out the [PR template](./.github/PULL_REQUEST_TEMPLATE.md)
- Keep PRs focused on a single concern
- Run the full test suite before submitting: `just lint-check && just test`
- Update `DESIGN.md` if you change non-trivial internals

### Benchmarking

If your change touches the hot path, measure before and after:

```shell
just bench-search --quick    # Smoke run: one repeat, no warmup
just bench-search            # Repeated search and transform measurements
just bench-build             # Construction measurements
```

Compare results:

```shell
just bench-compare path/to/baseline path/to/candidate
```

Results are saved under `scripts/bench_records/` with a manifest and raw measurements. Run serially with low background load. A quick run cannot establish stability: one repeat has no measurable between-run spread.

For acceptance, build the baseline and candidate with identical settings, verify matching results, and alternate their runs. Evaluate each affected scenario rather than only an overall average. For small differences, require a confidence interval that resolves the agreed regression bound; stop and report inconclusive results when noise remains too large. Record construction time and memory when relevant. See [the architecture guide](./DESIGN.md#performance-evidence) for the current experiment gate.

## Project Structure

- `matcher_rs/` — Core Rust library (all algorithms)
- `matcher_py/` — Python bindings (PyO3)
- `matcher_java/` — Java bindings (JNI)
- `matcher_c/` — C FFI bindings

See [DESIGN.md](./DESIGN.md) for the architectural walkthrough.

## License

By contributing, you agree that your contributions will be licensed under MIT OR Apache-2.0.
