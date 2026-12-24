[windows]
set shell := ["bash", "-cu"]

import 'scripts/common.just'

generate_maps := scripts + " --only-group maps python scripts/maps/generate_process_map.py"

# Keep plain Cargo available to contributors without cargo-nextest.
test_runner := if runner != "cargo" {
    "test --fast"
} else if env("NEXTEST_PROFILE", "") == "ci" {
    "nextest run"
} else if `command -v cargo-nextest || true` != "" {
    "nextest run"
} else {
    "test"
}

# Cargo skips opt-in profiling benches even with --all-targets.
profile_targets := "-p matcher_rs --all-features --bench profile --bench memory"

[group('development')]
check:
    {{compile}} check --locked --workspace --all-targets --all-features
    {{compile}} check --locked {{profile_targets}}

# Run every local lint, documentation check and test suite.
[group('development')]
verify: lint-check test

[group('development')]
fmt:
    cargo fmt --all
    cargo fmt --manifest-path matcher_rs/fuzz/Cargo.toml
    {{scripts}} ruff format scripts

[group('development')]
fmt-check:
    cargo fmt --all -- --check
    cargo fmt --manifest-path matcher_rs/fuzz/Cargo.toml -- --check
    {{scripts}} ruff format --check scripts

[group('development')]
lint: lint-check

[group('development')]
lint-check: fmt-check lint-rs lint-py lint-java lint-scripts docs check-maps check-wire test-scripts
    @if command -v just-lsp >/dev/null; then just lint-just; fi

# The analyzer exits successfully for warnings, so check its output too.
[group('development')]
lint-just:
    #!/bin/sh
    set -eu
    for file in Justfile scripts/*.just scripts/*/*.just; do
        if ! diagnostics=$(just-lsp analyze "$file" 2>&1) || [ -n "$diagnostics" ]; then
            printf '%s\n' "$diagnostics" >&2
            exit 1
        fi
    done

[group('development')]
lint-rs:
    {{compile}} clippy --locked --workspace --all-targets --all-features -- -D warnings
    {{compile}} clippy --locked {{profile_targets}} -- -D warnings

[group('development')]
lint-py: python-env
    cd matcher_py && uv run --no-sync ruff check && uv run --no-sync ty check --error unused-ignore-comment

[group('development')]
lint-java:
    cd matcher_java && ./mvnw checkstyle:check

[group('development')]
lint-scripts:
    {{scripts}} ruff check scripts
    {{scripts}} --group maps ty check scripts

[group('development')]
docs:
    {{compile}} doc --locked --workspace --all-features --no-deps --document-private-items

# Upgrade Rust dependency locks and requirements (requires cargo-edit).
[group('development')]
update:
    cargo update --verbose --recursive
    cargo upgrade --verbose --recursive

[group('development')]
clean:
    CARGO_TARGET_DIR="{{target_dir}}" cargo clean

[group('build')]
build: build-java build-py build-node

[group('build')]
build-node:
    cd matcher_node && bun install --frozen-lockfile && bun run build

[group('build')]
build-py: python-env
    cd matcher_py && CARGO_TARGET_DIR="{{target_dir}}" uv run --no-sync maturin develop --release --locked

[group('build')]
python-env:
    cd matcher_py && uv sync --locked --no-install-project --inexact

[group('tests')]
test: test-rs test-bindings test-scripts

# Run core Rust tests with default features.
[group('tests')]
test-quick:
    {{compile}} {{test_runner}} --locked -p matcher_rs --lib --tests

[group('tests')]
test-rs: (_suite "-p matcher_rs") (_suite "-p matcher_rs --features serde") (_suite "--workspace --all-features" "-p matcher_rs --all-features")

# Parallel runners need a separate doctest pass. Plain cargo test includes it.
# Only the Rust library exposes doctests. Both bindings are cdylibs.
_suite flags docs=flags:
    {{compile}} {{test_runner}} --locked {{flags}}
    @if [ {{quote(test_runner)}} != test ]; then {{compile}} test --doc --locked {{docs}}; fi

[group('tests')]
test-bindings: test-py test-java test-node

[group('tests')]
test-node: build-node
    cd matcher_node && bun test && node --test test/contract.test.mjs

[group('tests')]
test-py: build-py
    cd matcher_py && uv run --no-sync python -I -m pytest

[group('tests')]
test-java: (_java "test")

[group('tests')]
check-wire:
    {{compile}} test --locked -p matcher_java --lib

[group('tests')]
coverage:
    cargo tarpaulin --locked -p matcher_rs --all-features --fail-under 75 --out xml --exclude-files 'matcher_rs/benches/*'

[group('maps')]
check-maps:
    {{script}} scripts/maps/audit_process_map.py --check
    {{compile}} test --locked -p matcher_rs --lib views::tests
    {{compile}} test --locked -p matcher_rs --test test_transform_semantics --test test_literal_views

[group('maps')]
generate-maps:
    {{generate_maps}}

[group('maps')]
verify-maps:
    {{generate_maps}} --check

[group('fuzz')]
[working-directory('matcher_rs')]
fuzz target="fuzz_matcher_new" *args="":
    cargo +nightly fuzz run {{target}} {{args}}

[group('fuzz')]
[working-directory('matcher_rs')]
fuzz-list:
    cargo fuzz list

import 'scripts/perf/tasks.just'
import 'scripts/release/tasks.just'
