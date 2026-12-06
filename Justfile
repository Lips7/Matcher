# Local development uses Forge when available; set MATCHER_BACKEND=llvm for
# plain Cargo. Forge builds use target/forge to keep artifacts separate.
check:
    scripts/matcher-cargo check --workspace --all-targets

fmt:
    scripts/matcher-cargo fmt --all

fmt-check:
    scripts/matcher-cargo fmt --all -- --check

lint-check: fmt-check
    scripts/matcher-cargo clippy --workspace --all-targets --all-features -- -D warnings
    scripts/matcher-cargo doc --workspace --all-features --no-deps --document-private-items

test-quick *args:
    scripts/matcher-cargo test --workspace --lib --tests {{ args }}

test-rs: test-quick
    scripts/matcher-cargo test --workspace --doc

test: test-rs

build:
    scripts/matcher-cargo build --workspace --release

bench *args:
    scripts/matcher-cargo bench -p matcher_rs --features _bench --bench matrix -- {{args}}

# Direct Cargo's nextest route remains available for environments that need it.
cargo-test-quick *args:
    cargo nextest run --workspace {{ args }}
