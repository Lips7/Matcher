# Matcher validation

Source: `/workspace/scratch/ongoing/main/compiled`

- `taskset -c 1 cargo clippy --locked -p matcher_rs --lib --tests --all-features -- -D warnings` — passed (exit 0). Log: `clippy.log`.
- `taskset -c 1 cargo test --locked -p matcher_rs --no-default-features` — passed (exit 0; 457 passed across the suite, 1 ignored). Log: `test.log`.
- `taskset -c 1 python3 -B -m unittest discover -s scripts/perf` — passed (exit 0; 30 tests passed). Log: `python.log`.

All commands used `CARGO_TARGET_DIR=/workspace/scratch/scan-target`, `CARGO_BUILD_JOBS=1`, and `PYTHONDONTWRITEBYTECODE=1`, after sourcing `/workspace/scratch/tool-env`.
