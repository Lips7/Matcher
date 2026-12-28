# Cross-target QA for 17e21c4

Candidate: `17e21c48e883761584c9c36912fc3374b35b1c1d`.

Ran `/workspace/scratch/research/meter/qa-cross.sh 17e21c4` from `/workspace/Matcher` with `/workspace/scratch/tool-env` sourced and `METER_TARGETS_SHA=7541140`, `METER_CARGO_JOBS=1`, and `METER_ARM_TEST_THREADS=2`. The process ran via `taskset -c 3 nice -n 12`. The script built in detached worktree `/workspace/scratch/research/meter/worktrees/17e21c4`; cargo artifacts used `/workspace/scratch/research/meter/targets/7541140`.

Results: AArch64 Linux musl under QEMU: 425 passed, 0 failed, 1 ignored. WASI SIMD (`+simd128`): 224 passed, 0 failed, 1 ignored. WASI scalar (`-simd128`): 224 passed, 0 failed, 1 ignored.

Per-target logs are `arm.log`, `wasm-simd.log`, and `wasm-scalar.log`. `run.log` records the invocation and final summary. WASI test binaries were found and executed by the script's Node WASI runner. No production files were edited.
