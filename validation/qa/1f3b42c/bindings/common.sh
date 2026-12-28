#!/usr/bin/env bash
set -euo pipefail
s=/workspace/scratch
t=$s/horizon/binding-check
q=$s/horizon/qa/1f3b42c/bindings
. "$s/tool-env"
export CARGO_BUILD_JOBS=1 CARGO_NET_OFFLINE=true RAYON_NUM_THREADS=1
export BUN_INSTALL_CACHE_DIR="$s/bind-node/buncache" UV_CONCURRENT_BUILDS=1 UV_CONCURRENT_INSTALLS=1 UV_CONCURRENT_DOWNLOADS=1
export PATH="$s/bind-node/node_modules/@oven/bun-linux-x64/bin:$PATH"
cd "$t"
test "$(git rev-parse HEAD)" = 1f3b42ce1def41a7696273d0998d77b7f01e6a9a
test "$(awk '/^Cpus_allowed_list:/{print $2}' /proc/self/status)" = 1
test "$(ps -o ni= -p $$ | tr -d ' ')" = 4
git diff --exit-code
git diff --cached --exit-code
echo "Binding QA on $(git rev-parse HEAD) with $(rustc --version)"
printf 'CPU 1, nice 4, jobs=%s\n' "$CARGO_BUILD_JOBS"
touch Cargo.toml matcher_rs/{Cargo.toml,build.rs,src/lib.rs}
touch matcher_{py,node,java}/Cargo.toml matcher_{node,py}/build.rs
