# Forge is preferred; set MATCHER_BACKEND=llvm for Cargo.
ext := if os() == "macos" { "dylib" } else if os() == "linux" { "so" } else { "dll" }
pyext := if os() == "windows" { "pyd" } else { "so" }
target_dir := `scripts/matcher-cargo --print-target-dir`

check:
    scripts/matcher-cargo check --workspace --all-targets

fmt:
    scripts/matcher-cargo fmt --all

fmt-check:
    scripts/matcher-cargo fmt --all -- --check

lint: lint-check

lint-check: fmt-check lint-rs lint-py lint-java lint-c lint-scripts
    scripts/matcher-cargo doc --workspace --all-features --no-deps --document-private-items

lint-rs:
    scripts/matcher-cargo clippy -p matcher_rs --all-targets --all-features -- -D warnings

lint-py: python-env
    scripts/matcher-cargo clippy -p matcher_py -- -D warnings
    cd matcher_py && uv run --no-sync ruff check && uv run --no-sync ty check

lint-java:
    scripts/matcher-cargo clippy -p matcher_java -- -D warnings
    cd matcher_java && ./mvnw checkstyle:check

lint-c:
    scripts/matcher-cargo clippy -p matcher_c -- -D warnings

lint-scripts:
    cd scripts && uv run ty check --config-file ty.toml

python-env:
    cd matcher_py && uv sync --no-install-project

build-native:
    scripts/matcher-cargo build --release -p matcher_c -p matcher_java
    mkdir -p matcher_java/src/main/resources
    cp "{{target_dir}}/release/libmatcher_c.{{ext}}" "matcher_c/libmatcher_c.{{ext}}"
    cp "{{target_dir}}/release/libmatcher_java.{{ext}}" "matcher_java/src/main/resources/libmatcher_java.{{ext}}"

build-py: python-env
    PYO3_PYTHON="{{justfile_directory()}}/matcher_py/.venv/bin/python" scripts/matcher-cargo build --release -p matcher_py
    mkdir -p "{{target_dir}}/python"
    cp "{{target_dir}}/release/libmatcher_py.{{ext}}" "{{target_dir}}/python/matcher_py.{{pyext}}"

build: build-native build-py

test-quick *args:
    scripts/matcher-cargo test -p matcher_rs --lib --tests {{args}}

test-rs *args:
    scripts/matcher-cargo test -p matcher_rs --no-default-features {{args}}
    scripts/matcher-cargo test -p matcher_rs --no-default-features --features serde {{args}}
    scripts/matcher-cargo test -p matcher_rs --no-default-features --features rayon {{args}}
    scripts/matcher-cargo test -p matcher_rs {{args}}
    scripts/matcher-cargo test -p matcher_rs --all-features {{args}}

test: test-rs test-py test-java test-c

test-py: build-py
    cd matcher_py && PYTHONPATH="{{target_dir}}/python" uv run --no-sync pytest

test-java: build-native
    cd matcher_java && ./mvnw test

test-c: build-native
    {{env("CC", "cc")}} -Wall -Wextra -I matcher_c matcher_c/tests/test_matcher.c -L matcher_c -lmatcher_c -Wl,-rpath,"{{target_dir}}/release" -o matcher_c/tests/test_matcher
    ./matcher_c/tests/test_matcher

bench *args:
    scripts/matcher-cargo bench -p matcher_rs --features _bench --bench matrix -- {{args}}

[working-directory('matcher_rs')]
fuzz target="fuzz_matcher_new" *args="":
    cargo fuzz run {{target}} {{args}}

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
    cargo fuzz run fuzz_matcher_new "$corpus_dir/fuzz_matcher_new" -- -runs=100
    cargo fuzz run fuzz_text_process "$corpus_dir/fuzz_text_process" -- -runs=100

coverage:
    cargo tarpaulin -p matcher_rs --fail-under 75 --out xml --exclude-files 'matcher_rs/benches/*' --exclude-files 'matcher_rs/examples/*'

clean:
    scripts/matcher-cargo clean
    rm -f matcher_c/libmatcher_c.{{ext}} matcher_java/src/main/resources/libmatcher_java.{{ext}} matcher_c/tests/test_matcher
