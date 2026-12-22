# Forge is preferred; set MATCHER_BACKEND=llvm for Cargo.
backend := env_var_or_default("MATCHER_BACKEND", "auto")
forge := env_var_or_default("FORGE", env_var_or_default("HOME", "") / ".forge/bin/forge")
runner := if backend == "llvm" { "cargo" } else if backend == "forge" { forge } else if backend == "auto" { if path_exists(forge) == "true" { forge } else { "cargo" } } else { error("MATCHER_BACKEND must be auto, forge, or llvm") }
target_dir := absolute_path(if runner == "cargo" { env_var_or_default("CARGO_TARGET_DIR", justfile_directory() / "target") } else { env_var_or_default("FORGE_TARGET_DIR", justfile_directory() / "target/forge") })
native_dir := target_dir / 'release'
compile := 'env CARGO_TARGET_DIR=' + quote(target_dir) + ' ' + quote(runner)

check:
    {{compile}} check --workspace --all-targets

# Upgrade Rust dependency locks and requirements (requires cargo-edit).
update:
    cargo update --verbose --recursive
    cargo upgrade --verbose --recursive

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint: lint-check

lint-check: fmt-check lint-rs lint-py lint-java lint-scripts docs

docs:
    {{compile}} doc --locked --workspace --all-features --no-deps --document-private-items

lint-rs:
    {{compile}} clippy --locked --workspace --all-targets --all-features -- -D warnings

lint-py: python-env
    cd matcher_py && uv run --no-sync ruff check && uv run --no-sync ty check

lint-java:
    cd matcher_java && ./mvnw checkstyle:check

lint-scripts:
    cd scripts && uv run ty check --config-file ty.toml

python-env:
    cd matcher_py && uv sync --no-install-project --inexact

build-java:
    {{compile}} build --locked --release -p matcher_java
    mkdir -p target
    printf '%s\n' {{quote('"-Djava.library.path=' + replace(native_dir, "\\", "/") + '"')}} > target/matcher-java.args

build-py: python-env
    cd matcher_py && CARGO_TARGET_DIR="{{target_dir}}" uv run --no-sync maturin develop --release --locked

build: build-java build-py

test-quick *args:
    {{compile}} test -p matcher_rs --lib --tests {{args}}

test-rs *args:
    {{compile}} test -p matcher_rs {{args}}
    {{compile}} test -p matcher_rs --features serde {{args}}
    {{compile}} test -p matcher_rs --all-features {{args}}

test: test-rs test-bindings test-scripts

test-bindings: test-py test-java

test-scripts:
    scripts/bump-version.sh --check

test-py: build-py
    cd matcher_py && uv run --no-sync python -I -m pytest

test-java: build-java
    cd matcher_java && ./mvnw -Dmatcher.native.dir={{quote(native_dir)}} test

bench:
    python3 scripts/bench.py --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-quick:
    python3 scripts/bench.py --tier quick --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-full:
    python3 scripts/bench.py --tier full --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-matrix *args:
    {{compile}} bench -p matcher_rs --features diagnostics --bench matrix -- {{args}}

bench-corpus *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench -p matcher_rs --features diagnostics --bench corpus -- {{args}}

bench-corpus-parallel *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench -p matcher_rs --features parallel,diagnostics --bench corpus -- {{args}}

bench-batch *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench -p matcher_rs --features parallel --bench batch -- {{args}}

profile case query='match_ids_into' seconds='3':
    env CARGO_PROFILE_RELEASE_DEBUG=2 {{compile}} build --release -p matcher_rs {{if query =~ "^par_batch_" { "--features parallel" } else { "" }}} --example profile
    samply record --save-only --unstable-presymbolicate -r 1000 -o {{quote(target_dir)}}/profile-$(date -u +%Y%m%dT%H%M%SZ)-$$.json.gz -- {{quote(target_dir / 'release/examples/profile')}} {{quote(case)}} {{quote(query)}} {{quote(seconds)}}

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
    cargo tarpaulin -p matcher_rs --fail-under 75 --out xml --exclude-files 'matcher_rs/benches/*'

clean:
    CARGO_TARGET_DIR="{{target_dir}}" cargo clean
