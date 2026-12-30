#!/bin/bash
set -euo pipefail
cd /workspace/scratch/ongoing/twentysixth/draft
s=/workspace/scratch; . "$s/tool-env";R=$s/rethink;q=$s/ongoing/twentysixth/qa/draft;export CARGO_BUILD_JOBS=1
git diff 2eb0cb37 -- matcher_rs/build.rs matcher_rs/src matcher_rs/tests | cmp - "$s/ongoing/twentysixth/joint26-all.patch"
CARGO_TARGET_DIR=$s/lint-target cargo clippy --locked --workspace --all-targets --all-features -- -D warnings >"$q/final-clippy.log" 2>&1 || { tail -15 "$q/final-clippy.log";exit 1; }
tail -1 "$q/final-clippy.log"
python3 -B -m unittest discover -s scripts/perf >"$q/final-metrics.log" 2>&1
tail -4 "$q/final-metrics.log"
CARGO_TARGET_DIR=$s/review-check-target RUSTUP_HOME=$R/third/msrv cargo +1.91.0 test --locked -p matcher_rs --lib > "$q/msrv.log" 2>&1 || { tail -15 "$q/msrv.log";exit 1; }
tail -2 "$q/msrv.log"
