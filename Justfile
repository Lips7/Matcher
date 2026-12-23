set windows-shell := ["bash", "-cu"]

# The checked-in maps use Python 3.13's Unicode database.
scripts := "uv run --locked --project scripts --python 3.13"
script := scripts + " --no-dev python"
generate_maps := scripts + " --only-group maps python scripts/maps/generate_process_map.py"

# Forge is preferred; set MATCHER_BACKEND=llvm for Cargo.
backend := env_var_or_default("MATCHER_BACKEND", "auto")
forge := env_var_or_default("FORGE", env_var_or_default("HOME", "") / ".forge/bin/forge")
runner := if backend == "llvm" {
    "cargo"
} else if backend == "forge" {
    forge
} else if backend == "auto" {
    if path_exists(forge) == "true" { forge } else { "cargo" }
} else {
    error("MATCHER_BACKEND must be auto, forge, or llvm")
}
target_dir := absolute_path(if runner == "cargo" {
    env_var_or_default("CARGO_TARGET_DIR", justfile_directory() / "target")
} else {
    env_var_or_default("FORGE_TARGET_DIR", justfile_directory() / "target/forge")
})
native_dir := target_dir / 'release'
compile := 'env CARGO_TARGET_DIR=' + quote(target_dir) + ' ' + quote(runner)

# Keep plain Cargo available to contributors without cargo-nextest.
test_runner := if runner != "cargo" {
    "test --fast"
} else if env_var_or_default("NEXTEST_PROFILE", "") == "ci" {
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
build: build-java build-py

[group('build')]
build-py: python-env
    cd matcher_py && CARGO_TARGET_DIR="{{target_dir}}" uv run --no-sync maturin develop --release --locked

[group('build')]
python-env:
    cd matcher_py && uv sync --locked --no-install-project --inexact

[group('build')]
build-java:
    {{compile}} build --locked --release -p matcher_java
    mkdir -p target
    printf '%s\n' {{quote('"-Djava.library.path=' + replace(native_dir, "\\", "/") + '"')}} > target/matcher-java.args

[group('tests')]
test: test-rs test-bindings test-scripts

# Run core Rust tests with default features.
[group('tests')]
test-quick:
    {{compile}} {{test_runner}} --locked -p matcher_rs --lib --tests

[group('tests')]
test-rs: (_suite "-p matcher_rs") (_suite "-p matcher_rs --features serde") (_suite "--workspace --all-features")

# Parallel runners need a separate doctest pass. Plain cargo test includes it.
_suite flags:
    {{compile}} {{test_runner}} --locked {{flags}}
    @if [ {{quote(test_runner)}} != test ]; then {{compile}} test --doc --locked {{flags}}; fi

[group('tests')]
test-bindings: test-py test-java

[group('tests')]
test-py: build-py
    cd matcher_py && uv run --no-sync python -I -m pytest

[group('tests')]
test-java: (_java "test")

_java goal: build-java
    cd matcher_java && ./mvnw -Dmatcher.native.dir={{quote(native_dir)}} {{goal}}

[group('tests')]
check-wire:
    {{compile}} test --locked -p matcher_java --lib

[group('tests')]
test-scripts:
    {{script}} scripts/release/bump_version.py --check
    {{script}} -m unittest discover -s scripts/release
    {{script}} -m unittest discover -s scripts/perf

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

# Run against temporary copies so the committed corpus stays unchanged.
[group('fuzz')]
[working-directory('matcher_rs')]
fuzz-smoke:
    #!/bin/sh
    set -eu
    corpus_dir=$(mktemp -d)
    trap 'rm -rf "$corpus_dir"' EXIT
    cp -R fuzz/corpus/. "$corpus_dir/"
    cargo +nightly fuzz run fuzz_matcher_new "$corpus_dir/fuzz_matcher_new" -- -runs=100
    cargo +nightly fuzz run fuzz_transformed_queries "$corpus_dir/fuzz_transformed_queries" -- -runs=100
    cargo +nightly fuzz run fuzz_counts "$corpus_dir/fuzz_counts" -- -runs=100

import 'scripts/perf/tasks.just'
import 'scripts/release/tasks.just'
