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
