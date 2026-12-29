#!/bin/sh
set -eu
cd "$(dirname "$0")"
rustc -vV
for target in "$@"; do
    rustc --edition=2024 --crate-type=lib --emit=asm --target "$target" -O layout.rs -o "layout-$target.s"
    echo "$target"
    grep -A2 '^WIDTHS:' "layout-$target.s"
done
