#!/usr/bin/env bash
set -euo pipefail
s=/workspace/scratch
t=$s/horizon/binding-check
export PATH="$s/bind-node/node_modules/@oven/bun-linux-x64/bin:$PATH"
cd "$t/matcher_node"
# Node's generated loader looks for an optional debug module before the shipped
# module. Run the original contracts in a scratch copy with only release files.
tmp=$(mktemp -d "$s/horizon/wasm-check.XXXXXX")
trap 'rm -rf -- "$tmp"' EXIT
ln -s "$t/matcher_rs" "$tmp/matcher_rs"
mkdir -p "$tmp/matcher_node"/{dist,test}
ln -s "$t/matcher_node/node_modules" "$tmp/matcher_node/node_modules"
cp package.json "$tmp/matcher_node/"
cp test/contract.test.mjs "$tmp/matcher_node/test/"
cp dist/{index.mjs,index.js,matcher.wasip1.cjs,*.node} "$tmp/matcher_node/dist/"
simd=matcher.wasm32-wasip1.wasm
scalar=matcher.scalar.wasm
if cmp -s "dist/$simd" "dist/$scalar"; then
    echo "Expected distinct scalar and SIMD builds." >&2
    exit 1
fi
for module in "$simd" "$scalar"; do
    echo "Verifying release $module"
    # Keep both loader URLs, with identical contents in this run.
    for name in "$simd" "$scalar"; do
        cp "dist/$module" "$tmp/matcher_node/dist/$name"
    done
    (
        cd "$tmp/matcher_node"
        sha256sum dist/*.wasm
        bun test
        node --test test/contract.test.mjs
    )
done
