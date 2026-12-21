# Forge is preferred; set MATCHER_BACKEND=llvm for Cargo.
ext := if os() == "macos" { "dylib" } else if os() == "linux" { "so" } else { "dll" }
pyext := if os() == "windows" { "pyd" } else { "so" }
backend := env_var_or_default("MATCHER_BACKEND", "auto")
forge := env_var_or_default("FORGE", env_var_or_default("HOME", "") / ".forge/bin/forge")
runner := if backend == "llvm" { "cargo" } else if backend == "forge" { forge } else if backend == "auto" { if path_exists(forge) == "true" { forge } else { "cargo" } } else { error("MATCHER_BACKEND must be auto, forge, or llvm") }
target_dir := absolute_path(if runner == "cargo" { env_var_or_default("CARGO_TARGET_DIR", justfile_directory() / "target") } else { env_var_or_default("FORGE_TARGET_DIR", justfile_directory() / "target/forge") })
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

lint-check: fmt-check lint-rs lint-py lint-java lint-c lint-scripts
    {{compile}} doc --workspace --all-features --no-deps --document-private-items

lint-rs:
    {{compile}} clippy -p matcher_rs --all-targets --all-features -- -D warnings

lint-py: python-env
    {{compile}} clippy -p matcher_py -- -D warnings
    cd matcher_py && uv run --no-sync ruff check && uv run --no-sync ty check

lint-java:
    {{compile}} clippy -p matcher_java -- -D warnings
    cd matcher_java && ./mvnw checkstyle:check

lint-c:
    {{compile}} clippy -p matcher_c -- -D warnings

lint-scripts:
    cd scripts && uv run ty check --config-file ty.toml

python-env:
    cd matcher_py && uv sync --no-install-project

build-native:
    {{compile}} build --release -p matcher_c -p matcher_java
    mkdir -p matcher_java/src/main/resources
    cp "{{target_dir}}/release/libmatcher_c.{{ext}}" "matcher_c/libmatcher_c.{{ext}}"
    cp "{{target_dir}}/release/libmatcher_java.{{ext}}" "matcher_java/src/main/resources/libmatcher_java.{{ext}}"

build-py: python-env
    PYO3_PYTHON="{{justfile_directory()}}/matcher_py/.venv/bin/python" {{compile}} build --release -p matcher_py
    mkdir -p "{{target_dir}}/python"
    cp "{{target_dir}}/release/libmatcher_py.{{ext}}" "{{target_dir}}/python/matcher_py.{{pyext}}"

build: build-native build-py

test-quick *args:
    {{compile}} test -p matcher_rs --lib --tests {{args}}

test-rs *args:
    {{compile}} test -p matcher_rs {{args}}
    {{compile}} test -p matcher_rs --features serde {{args}}
    {{compile}} test -p matcher_rs --all-features {{args}}

test: test-rs test-py test-java test-c test-scripts

test-scripts:
    python3 -m unittest discover -s scripts -p 'test_*.py'

test-py: build-py
    cd matcher_py && PYTHONPATH="{{target_dir}}/python" uv run --no-sync pytest

test-java: build-native
    cd matcher_java && ./mvnw test

test-c: build-native
    {{env("CC", "cc")}} -Wall -Wextra -I matcher_c matcher_c/tests/test_matcher.c -L matcher_c -lmatcher_c -Wl,-rpath,"{{target_dir}}/release" -o matcher_c/tests/test_matcher
    ./matcher_c/tests/test_matcher

bench *args:
    {{ if args == "" { "python3 scripts/bench.py --tier standard --runner " + quote(runner) + " --target-dir " + quote(target_dir) } else { compile + " bench -p matcher_rs --bench matrix -- " + args } }}

bench-quick:
    python3 scripts/bench.py --tier quick --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-full:
    python3 scripts/bench.py --tier full --runner {{quote(runner)}} --target-dir {{quote(target_dir)}}

bench-matrix *args:
    {{compile}} bench -p matcher_rs --bench matrix -- {{args}}

bench-corpus *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench -p matcher_rs --bench corpus -- {{args}}

bench-corpus-parallel *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench -p matcher_rs --features parallel --bench corpus -- {{args}}

bench-batch *args:
    python3 scripts/prepare_bench.py
    {{compile}} bench -p matcher_rs --features parallel --bench batch -- {{args}}

profile case query='match_ids_into' seconds='3':
    env CARGO_PROFILE_RELEASE_DEBUG=2 {{compile}} build --release -p matcher_rs {{if query =~ "^par_batch_" { "--features parallel" } else { "" }}} --example profile
    samply record --save-only --unstable-presymbolicate -r 1000 -o {{quote(target_dir)}}/profile-$(date -u +%Y%m%dT%H%M%SZ)-$$.json.gz -- {{quote(target_dir / 'release/examples/profile')}} {{quote(case)}} {{quote(query)}} {{quote(seconds)}}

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
    cargo fuzz run fuzz_transformed_queries "$corpus_dir/fuzz_transformed_queries" -- -runs=100

coverage:
    cargo tarpaulin -p matcher_rs --fail-under 75 --out xml --exclude-files 'matcher_rs/benches/*'

clean:
    CARGO_TARGET_DIR="{{target_dir}}" cargo clean
    rm -f matcher_c/libmatcher_c.{{ext}} matcher_java/src/main/resources/libmatcher_java.{{ext}} matcher_c/tests/test_matcher
