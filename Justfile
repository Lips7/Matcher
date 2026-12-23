set windows-shell := ["bash", "-cu"]

# Forge is preferred; set MATCHER_BACKEND=llvm for Cargo.
backend := env_var_or_default("MATCHER_BACKEND", "auto")
forge := env_var_or_default("FORGE", env_var_or_default("HOME", "") / ".forge/bin/forge")
runner := if backend == "llvm" { "cargo" } else if backend == "forge" { forge } else if backend == "auto" { if path_exists(forge) == "true" { forge } else { "cargo" } } else { error("MATCHER_BACKEND must be auto, forge, or llvm") }
target_dir := absolute_path(if runner == "cargo" { env_var_or_default("CARGO_TARGET_DIR", justfile_directory() / "target") } else { env_var_or_default("FORGE_TARGET_DIR", justfile_directory() / "target/forge") })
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

check:
    {{compile}} check --locked --workspace --all-targets --all-features

# Upgrade Rust dependency locks and requirements (requires cargo-edit).
update:
    cargo update --verbose --recursive
    cargo upgrade --verbose --recursive

fmt:
    cargo fmt --all
    cargo fmt --manifest-path matcher_rs/fuzz/Cargo.toml

fmt-check:
    cargo fmt --all -- --check
    cargo fmt --manifest-path matcher_rs/fuzz/Cargo.toml -- --check

lint: lint-check

lint-check: fmt-check lint-rs lint-py lint-java lint-scripts docs check-maps check-wire test-scripts

verify: lint-check test

check-wire:
    {{compile}} test --locked -p matcher_java --lib

check-maps:
    python3 scripts/audit_process_map.py --check
    {{compile}} test --locked -p matcher_rs --lib views::tests
    {{compile}} test --locked -p matcher_rs --test test_transform_semantics --test test_literal_views

generate-maps:
    uv run scripts/generate_process_map.py

verify-maps:
    uv run scripts/generate_process_map.py --check

smoke-wheel directory='matcher_py/dist' python='python3':
    {{quote(python)}} -I scripts/smoke_wheel.py {{quote(directory)}}

smoke-musllinux version:
    docker run --rm -v "$PWD:/src:ro" -w /src python:{{quote(version)}}-alpine python -I scripts/smoke_wheel.py matcher_py/dist

check-release tag: fuzz-smoke
    scripts/bump-version.sh --check {{quote(tag)}}
    cargo package --locked -p matcher_rs

docs:
    {{compile}} doc --locked --workspace --all-features --no-deps --document-private-items

lint-rs:
    {{compile}} clippy --locked --workspace --all-targets --all-features -- -D warnings

lint-py: python-env
    cd matcher_py && uv run --no-sync ruff check && uv run --no-sync ty check --error unused-ignore-comment

lint-java:
    cd matcher_java && ./mvnw checkstyle:check

lint-scripts:
    cd scripts && uv run --locked ty check --config-file ty.toml

python-env:
    cd matcher_py && uv sync --locked --no-install-project --inexact

build-java:
    {{compile}} build --locked --release -p matcher_java
    mkdir -p target
    printf '%s\n' {{quote('"-Djava.library.path=' + replace(native_dir, "\\", "/") + '"')}} > target/matcher-java.args

build-py: python-env
    cd matcher_py && CARGO_TARGET_DIR="{{target_dir}}" uv run --no-sync maturin develop --release --locked

build: build-java build-py

test-quick:
    {{compile}} {{test_runner}} --locked -p matcher_rs --lib --tests

test-rs: (_suite "-p matcher_rs") (_suite "-p matcher_rs --features serde") (_suite "--workspace --all-features")

# Parallel runners need a separate doctest pass. Plain cargo test includes it.
_suite flags:
    {{compile}} {{test_runner}} --locked {{flags}}
    @if [ {{quote(test_runner)}} != test ]; then {{compile}} test --doc --locked {{flags}}; fi

test: test-rs test-bindings test-scripts

test-bindings: test-py test-java

test-scripts:
    scripts/bump-version.sh --check
    python3 -m unittest discover -s scripts -p "test_*.py"

test-py: build-py
    cd matcher_py && uv run --no-sync python -I -m pytest

test-java: (_java "test")

package-java: (_java "package")

_java goal: build-java
    cd matcher_java && ./mvnw -Dmatcher.native.dir={{quote(native_dir)}} {{goal}}

bench:
    python3 scripts/bench.py --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-quick:
    python3 scripts/bench.py --tier quick --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-full:
    python3 scripts/bench.py --tier full --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-pair baseline candidate +cases:
    python3 scripts/prepare_bench.py
    python3 scripts/bench_pair.py {{quote(baseline)}} {{quote(candidate)}} {{cases}}

bench-matrix *args:
    {{compile}} bench --locked -p matcher_rs --features diagnostics --bench suite -- --focus matrix {{args}}

bench-corpus *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench --locked -p matcher_rs --features diagnostics --bench suite -- --focus corpus-dev {{args}}

bench-batch *args:
    {{compile}} bench --locked -p matcher_rs --features diagnostics --bench suite -- --focus batch {{args}}

bench-scaling *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench --locked -p matcher_rs --features diagnostics --bench suite -- --focus scaling {{args}}

diagnose case query='match_ids_into':
    python3 scripts/prepare_bench.py
    {{compile}} run --locked --profile bench -p matcher_rs --features instrumentation --example diagnose -- {{quote(case)}} {{quote(query)}}

profile-memory case query='match_ids_into':
    python3 scripts/prepare_bench.py
    {{compile}} run --locked --profile bench -p matcher_rs --features diagnostics --example memory -- {{quote(case)}} {{quote(query)}}

[private]
build-profiler:
    python3 scripts/prepare_bench.py
    env CARGO_PROFILE_BENCH_DEBUG=2 {{compile}} build --locked --profile bench -p matcher_rs --features diagnostics --example profile

profile case query='match_ids_into' seconds='3': build-profiler
    python3 scripts/profile_run.py {{quote(target_dir / 'release/examples/profile')}} {{quote(case)}} {{quote(query)}} {{quote(seconds)}}

profile-hardware case query='match_ids_into' seconds='3': build-profiler
    python3 scripts/profile_run.py --hardware {{quote(target_dir / 'release/examples/profile')}} {{quote(case)}} {{quote(query)}} {{quote(seconds)}}

[working-directory('matcher_rs')]
fuzz target="fuzz_matcher_new" *args="":
    cargo +nightly fuzz run {{target}} {{args}}

[working-directory('matcher_rs')]
fuzz-list:
    cargo fuzz list

# Run against temporary copies so the committed corpus stays unchanged.
[working-directory('matcher_rs')]
fuzz-smoke:
    #!/bin/sh
    set -eu
    corpus_dir=$(mktemp -d)
    trap 'rm -rf "$corpus_dir"' EXIT
    cp -R fuzz/corpus/. "$corpus_dir/"
    cargo +nightly fuzz run fuzz_matcher_new "$corpus_dir/fuzz_matcher_new" -- -runs=100
    cargo +nightly fuzz run fuzz_transformed_queries "$corpus_dir/fuzz_transformed_queries" -- -runs=100

coverage:
    cargo tarpaulin --locked -p matcher_rs --all-features --fail-under 75 --out xml --exclude-files 'matcher_rs/benches/*'

clean:
    CARGO_TARGET_DIR="{{target_dir}}" cargo clean
