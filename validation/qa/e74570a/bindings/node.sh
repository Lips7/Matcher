#!/usr/bin/env bash
. "$(dirname "$0")/common.sh"
export CARGO_TARGET_DIR="$s/bind-node"
cd matcher_node
node --version
bun --version
bun install --frozen-lockfile
bun run build
sha256sum dist/*.node dist/*.wasm
bun test
node --test test/contract.test.mjs
