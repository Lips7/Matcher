check:
    cargo check --workspace --all-targets

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

lint-check: fmt-check
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo doc --workspace --all-features --no-deps

test-quick *args:
    cargo nextest run --workspace {{ args }}

test-rs: test-quick
    cargo test --workspace --doc

test: test-rs

build:
    cargo build --workspace --release

# Forge is an opt-in experiment on its supported stable toolchain. RUSTFLAGS
# keeps the machine-specific CPU setting while replacing the user's nightly-only
# -Z threads flag for this process. A separate target dir avoids artifact reuse.
forge := quote(env_var_or_default("FORGE", env_var("HOME") / ".forge/bin/forge"))
forge_target := quote(env_var_or_default("FORGE_TARGET_DIR", "target/forge"))

forge-check:
    CARGO_TARGET_DIR={{forge_target}} RUSTFLAGS="-C target-cpu=native" {{forge}} +1.100.1 check --workspace --all-targets

forge-test *args:
    CARGO_TARGET_DIR={{forge_target}} RUSTFLAGS="-C target-cpu=native" {{forge}} +1.100.1 test --workspace {{args}}

forge-build:
    CARGO_TARGET_DIR={{forge_target}} RUSTFLAGS="-C target-cpu=native" {{forge}} +1.100.1 build --workspace --release

forge-bench *args:
    CARGO_TARGET_DIR={{forge_target}} RUSTFLAGS="-C target-cpu=native" {{forge}} +1.100.1 bench -p matcher_rs --features _bench --bench matrix -- {{args}}
