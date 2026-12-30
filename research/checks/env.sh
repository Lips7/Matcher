set -euo pipefail
repo=${MATCHER_REPO:-/workspace/Matcher}
here=$(pwd)
rev=2eb0cb37b2203f2345e1f9aaa827b4357859924b
tools=${RUST_BIN:-/workspace/scratch/rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin}
inst=${RUST_DEPS:-/workspace/scratch/validated-solid16-target/debug}
export TMPDIR="$here"
out=("$inst"/build/matcher_rs/*/out/word_edges.bin)
export OUT_DIR=${out[0]%/*}
memchr=("$inst"/build/memchr/*/out/libmemchr*.rlib)
rustc=("$tools/rustc" --edition=2024 --crate-name matcher_rs --extern memchr="${memchr[0]}" -L dependency="$inst/deps")
