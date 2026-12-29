#!/usr/bin/env bash
# Cross-target QA for an explicit Matcher candidate SHA. This script builds and
# runs ARM tests under QEMU, then compiles and executes WASI tests with SIMD on/off.
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "usage: $0 CANDIDATE_SHA" >&2
  exit 2
fi
sha="$1"
if [[ ! "$sha" =~ ^[0-9a-fA-F]{7,40}$ ]]; then
  echo "expected a 7-40 digit hexadecimal commit SHA" >&2
  exit 2
fi
root=/workspace/Matcher
d=/workspace/scratch/research
m="$d/meter"
wt="$m/worktrees/$sha"
logs="$m/logs/$sha"
target_owner="${METER_TARGETS_SHA:-$sha}"
targets="$m/targets/$target_owner"
jobs="${METER_CARGO_JOBS:-1}"
arm_threads="${METER_ARM_TEST_THREADS:-2}"
mkdir -p "$m/worktrees" "$logs" "$targets"

if [[ ! -e "$wt/.git" ]]; then
  git -C "$root" worktree add --detach "$wt" "$sha"
fi
resolved=$(git -C "$wt" rev-parse HEAD)
requested=$(git -C "$root" rev-parse "$sha^{commit}")
if [[ "$resolved" != "$requested" ]]; then
  echo "worktree SHA mismatch: $resolved != $requested" >&2
  exit 1
fi

source /workspace/scratch/tool-env
export CARGO_TARGET_DIR="$targets"
export CARGO_BUILD_JOBS="$jobs"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER="/workspace/scratch/arm-tools/usr/bin/qemu-aarch64 -cpu max"
cd "$wt"

run_logged() {
  local name="$1"
  shift
  echo "[$(date -u +%FT%TZ)] $name SHA=$resolved" | tee "$logs/$name.log"
  "$@" >>"$logs/$name.log" 2>&1 || {
    status=$?
    echo "FAILED ($status); log: $logs/$name.log" >&2
    tail -50 "$logs/$name.log" >&2
    return "$status"
  }
  awk '/^test result:/{a+=$4;b+=$6;c+=$8}END{printf "passed=%d failed=%d ignored=%d\n",a,b,c}' "$logs/$name.log"
}

run_logged arm cargo test --locked -p matcher_rs --target aarch64-unknown-linux-musl --all-features --lib -- "--test-threads=$arm_threads" search::window search::first search::start search::batch compiler::input search::double_array search::plan search::xor search::prefix compiler::plain query::batch query::evaluate query::frontier query::scratch views::projection search::lanes search::quads compiler::group search::simd

run_wasm() {
  local name="$1"
  local feature="$2"
  local log="$logs/$name.log"
  echo "[$(date -u +%FT%TZ)] $name SHA=$resolved RUSTFLAGS=-C target-feature=$feature" | tee "$log"
  cargo clean -p matcher_rs --target wasm32-wasip1 >>"$log" 2>&1
  if ! RUSTFLAGS="-C target-feature=$feature" cargo test --locked --target wasm32-wasip1 -p matcher_rs --lib --no-run >>"$log" 2>&1; then
    echo "WASM compile failed; log: $log" >&2
    tail -50 "$log" >&2
    return 1
  fi
  local bin
  bin=$(find "$CARGO_TARGET_DIR/wasm32-wasip1/debug/build/matcher_rs" -type f -name 'matcher_rs-*.wasm' -printf '%T@ %p\n' | sort -n | tail -1 | cut -d' ' -f2-)
  if [[ -z "$bin" ]]; then
    echo "no matcher_rs WASI test binary found; log: $log" >&2
    return 1
  fi
  echo "Executing $bin with Node WASI" >>"$log"
  if ! node --no-warnings /workspace/scratch/cross-check/run-wasi-test.mjs "$bin" --test-threads=1 >>"$log" 2>&1; then
    echo "WASM execution failed; log: $log" >&2
    tail -50 "$log" >&2
    return 1
  fi
  awk '/^test result:/{a+=$4;b+=$6;c+=$8}END{printf "passed=%d failed=%d ignored=%d\n",a,b,c}' "$log"
}

run_wasm wasm-simd +simd128
run_wasm wasm-scalar -simd128
echo "Completed ARM plus WASM SIMD/scalar QA for $resolved; logs: $logs"
