#!/bin/sh
set -eu

cd "$(dirname "$0")/../../matcher_py"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
maturin sdist --out "$work"
archive=$(basename "$work"/*.tar.gz)
root=${archive%.tar.gz}
tar -xzf "$work/$archive" -C "$work"

# Maturin removes unrelated workspace members but copies the full Cargo.lock.
# Prune its unused dependencies in the extracted workspace, keeping registry pins.
cargo update --workspace --offline --manifest-path "$work/$root/Cargo.toml"
# Maturin looks for the type stub beside the relocated pyproject.toml.
cp "$work/$root/matcher_py/matcher_py.pyi" "$work/$root/"
mkdir -p dist
COPYFILE_DISABLE=1 tar --format=pax --no-xattrs -czf "dist/$archive" -C "$work" "$root"
