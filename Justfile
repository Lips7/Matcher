# Matcher — high-performance multi-language word/text matcher in Rust
#
# Workspace: matcher_rs (core), matcher_py (Python), matcher_java (Java), matcher_c (C)
# Toolchain: nightly Rust, divan (bench harness), cargo-nextest (test runner)
# Bench scripts: scripts/ (Python, run via uv)
# Bench records: scripts/bench_records/ (timestamped dirs with aggregate.json)

ext := if os() == "macos" { "dylib" } else if os() == "linux" { "so" } else { "dll" }

# ── Build ─────────────────────────────────────────────────────────────────────

# Full workspace build + copy binding artifacts to language-specific dirs.
build:
    cargo build --release -p matcher_c -p matcher_java -p matcher_py
    cp ./target/release/libmatcher_c.{{ ext }} ./matcher_c/libmatcher_c.{{ ext }}
    mkdir -p ./matcher_java/src/main/resources
    cp ./target/release/libmatcher_java.{{ ext }} ./matcher_java/src/main/resources/libmatcher_java.{{ ext }}
    cd matcher_py && uv sync

# Upgrade all dependencies (requires cargo-upgrade).
update:
    cargo update --verbose --recursive
    cargo upgrade --verbose --recursive

# ── Check / Format ────────────────────────────────────────────────────────────

# Fast type-check: no codegen, catches errors quickly.
check:
    cargo check --workspace --all-targets

# Auto-format all Rust code.
fmt:
    cargo fmt --all

# Check formatting without modifying files.
fmt-check:
    cargo fmt --all --check

# ── Lint ──────────────────────────────────────────────────────────────────────

# Full lint: per-crate lint + workspace-wide all-features clippy + doc build.
lint: lint-rs lint-py lint-java lint-c lint-scripts
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo doc --workspace --all-features --no-deps

# Check-only lint (no auto-fix) — used in CI and pre-commit.
lint-check: lint

[working-directory('matcher_rs')]
lint-rs:
    cargo fmt --all --check
    cargo all-features clippy -- -- -D warnings

[working-directory('matcher_py')]
lint-py:
    cargo fmt --all --check
    cargo clippy -- -D warnings
    uv run ruff check && uv run ty check

[working-directory('matcher_java')]
lint-java:
    cargo fmt --all --check
    cargo clippy -- -D warnings
    ./mvnw checkstyle:check

[working-directory('matcher_c')]
lint-c:
    cargo fmt --all --check
    cargo clippy -- -D warnings

[working-directory('scripts')]
lint-scripts:
    uv run ty check --config-file ty.toml

# ── Test ──────────────────────────────────────────────────────────────────────

# All languages: Rust feature matrix + doctests, Python, Java, and C.
test: test-rs test-py test-java test-c

# Rust: four scan/transform combinations, all-feature integration, and doctests.
# Default `perf` covers dfa + simd_runtime_dispatch and verifies the alias wiring.
[working-directory('matcher_rs')]
test-rs *args:
    cargo nextest run --no-default-features {{ args }}
    cargo nextest run --no-default-features --features dfa {{ args }}
    cargo nextest run --no-default-features --features simd_runtime_dispatch {{ args }}
    cargo nextest run {{ args }}
    cargo nextest run --all-features {{ args }}
    cargo test --doc --all-features

# Rust: exhaustive public feature matrix for release or periodic validation.
[working-directory('matcher_rs')]
test-rs-exhaustive *args:
    cargo all-features nextest run {{ args }}
    cargo nextest run {{ args }}
    cargo test --doc --all-features

# Rust: default features only (fastest iteration).
# Pass-through args: test name (substring match), --no-default-features, --test <file>.
[working-directory('matcher_rs')]
test-quick *args:
    cargo nextest run {{ args }}

[working-directory('matcher_py')]
test-py:
    uv run pytest

test-java:
    cargo build --release -p matcher_java
    mkdir -p ./matcher_java/src/main/resources
    cp ./target/release/libmatcher_java.{{ ext }} ./matcher_java/src/main/resources/libmatcher_java.{{ ext }}
    cd matcher_java && ./mvnw test

test-c:
    cargo build --release -p matcher_c
    cp ./target/release/libmatcher_c.{{ ext }} ./matcher_c/libmatcher_c.{{ ext }}
    {{ env("CC", "cc") }} -Wall -Wextra -L./matcher_c -Wl,-rpath,./matcher_c -lmatcher_c -I./matcher_c \
        matcher_c/tests/test_matcher.c -o matcher_c/tests/test_matcher
    ./matcher_c/tests/test_matcher

# ── Benchmark ─────────────────────────────────────────────────────────────────
# Harness: divan. Orchestration: scripts/run_benchmarks.py.
# Output: timestamped dirs under scripts/bench_records/.
#
# Bench targets (3 binaries):
#   bench_search    — search throughput (scaling, rule shapes, text length, hit/miss)
#   bench_transform — text transform pipeline overhead
#   bench_build     — SimpleMatcher::new() construction time
#
# All bench recipes accept pass-through args for run_benchmarks.py:
#   --quick             sample-count=5, min-time=0.5, repeats=1, no warmup
#   --filter <pattern>  divan module filter (e.g., scaling, rule_complexity, text_transform)
#   --repeats N         recorded runs (default: 3)
#   --profile <name>    cargo profile (default: bench)

[private]
_bench_script := "scripts/run_benchmarks.py"

# Search preset: bench_search + bench_transform.
bench-search *args:
    uv run {{ _bench_script }} --preset search {{ args }}

# Build preset: bench_build only.
bench-build *args:
    uv run {{ _bench_script }} --preset build {{ args }}

# All presets: search + build.
bench-all *args:
    uv run {{ _bench_script }} --preset all {{ args }}

# Compare two benchmark runs. Inputs: run dirs, aggregate.json, or raw .txt files.
bench-compare baseline candidate *args:
    uv run scripts/compare_benchmarks.py "{{ baseline }}" "{{ candidate }}" {{ args }}

# Interactive HTML dashboard from benchmark results (single run or comparison).
bench-viz *args:
    uv run scripts/visualize_benchmarks.py {{ args }}

# Rebuild std with -C target-cpu=native for authoritative measurements.
# Use before final adopt/revert bench-compare runs. Adds ~30s compile time.
bench-buildstd *args:
    RUSTFLAGS="-C target-cpu=native" cargo +nightly -Z build-std=std,core bench --profile bench -p matcher_rs {{ args }}

# ── Engine Characterization ───────────────────────────────────────────────────
# Sweeps the production engine wrappers across materialized/streaming paths,
# match densities, and DAAC SOG eligibility → CSV to stdout.
# Override via env: ENGINES, MODES, SIZES, PAT_CJK, TEXT_CJK, SCENARIOS, SOG,
# ITERS, BUILD_ITERS, TEXT_BYTES, SAMPLE_MS.

# Full matrix sweep.
characterize-engines *args:
    cargo run --profile bench --example characterize_engines -p matcher_rs --features _engine_characterization {{ args }}

# Quick subset for directional signal.
characterize-engines-quick:
    SIZES=500,2000,10000 PAT_CJK=0,50,100 TEXT_CJK=10,30,40,50,70 \
    MODES=materialized,streaming,is_match SCENARIOS=miss,sparse SOG=eligible,ineligible \
    ITERS=3 BUILD_ITERS=1 TEXT_BYTES=200000 \
    cargo run --profile bench --example characterize_engines -p matcher_rs --features _engine_characterization

# Visualize dispatch CSV as interactive Plotly heatmaps.
characterize-viz *args:
    @test -n "{{ args }}" || (echo "Usage: just characterize-viz <dispatch.csv> [--open]"; exit 2)
    uv run scripts/visualize_dispatch.py {{ args }}

# ── Profiling ─────────────────────────────────────────────────────────────────
# macOS only (Xcode Instruments Time Profiler). Targets: profile_search, profile_build.
# Subcommands: record, analyze, open.
#   just profile record --scene en-search --analyze
#   just profile record --target build --dict en --rules 50000 --analyze
#   just profile analyze scripts/profile_records/prof_*.trace

profile *args:
    @test -n "{{ args }}" || (echo "Usage: just profile record [options] | analyze <trace> | open <trace>"; exit 2)
    uv run scripts/instruments_profile.py {{ args }}

# ── Fuzz ──────────────────────────────────────────────────────────────────────

[working-directory('matcher_rs')]
fuzz target="fuzz_matcher_new" *args="":
    cargo fuzz run {{ target }} {{ args }}

[working-directory('matcher_rs')]
fuzz-list:
    cargo fuzz list

# Run each fuzz target against the committed seed corpus for a bounded number of inputs.
# Intended for post-merge CI; use `just fuzz <target>` for an unbounded local session.
[working-directory('matcher_rs')]
fuzz-smoke:
    temp_dir=$(mktemp -d); \
    cleanup() { rm -rf fuzz/corpus; mv "$temp_dir/original" fuzz/corpus; rm -rf "$temp_dir"; }; \
    trap cleanup EXIT; \
    mv fuzz/corpus "$temp_dir/original"; \
    cp -R "$temp_dir/original" "$temp_dir/corpus"; \
    ln -s "$temp_dir/corpus" fuzz/corpus; \
    cargo fuzz run fuzz_matcher_new -- -runs=100; \
    cargo fuzz run fuzz_text_process -- -runs=100

# ── Coverage ──────────────────────────────────────────────────────────────────

coverage:
    cargo tarpaulin -p matcher_rs --fail-under 75 --out xml \
        --exclude-files 'matcher_rs/benches/*' \
        --exclude-files 'matcher_rs/examples/*' \
        --exclude-files 'matcher_py/*' \
        --exclude-files 'matcher_java/*' \
        --exclude-files 'matcher_c/*'
    @echo "Coverage report: cobertura.xml"

# ── Clean ─────────────────────────────────────────────────────────────────────

clean:
    cargo clean
    rm -f matcher_c/libmatcher_c.{{ ext }}
    rm -f matcher_java/src/main/resources/libmatcher_java.{{ ext }}
    rm -f matcher_c/tests/test_matcher
