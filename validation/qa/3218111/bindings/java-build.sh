#!/usr/bin/env bash
. "$(dirname "$0")/common.sh"
export CARGO_TARGET_DIR="$s/bind-java"
cargo build --locked --release -p matcher_java
sha256sum "$CARGO_TARGET_DIR/release/libmatcher_java.so"
