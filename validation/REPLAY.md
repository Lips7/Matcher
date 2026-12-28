# Reproducing the batch comparison

Check out the validation tag in its own worktree. Run from that worktree's root
with Python 3.12, Bash, Rust 1.101.0 and a Linux CPU allowed by your affinity
mask. The reports need only the Python standard library. These checks do not
download or build anything.

```bash
set -eo pipefail
python3 validation/check.py | diff -u validation/summary.txt -
python3 validation/check.py --first | diff -u validation/first/summary.txt -
python3 validation/sensitivity.py | diff -u validation/sensitivity.txt -
python3 validation/scheduling.py | diff -u validation/scheduling.txt -
python3 scripts/perf/native_report.py validation/measurements/full-ab.tsv \
    --control validation/measurements/full-aa.tsv
python3 -m unittest discover -s scripts/perf
```

## Build and time the regular panels

Prepare the pinned text and the two binaries using the locked bench profile.
Keep the control, measured runs and any repeated builds on the same host.
Allow time for the corpora, indexed worktrees and Callgrind dumps.

```bash
set -eo pipefail
root=$PWD
out=$(mktemp -d)
cpu=$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')
python3 scripts/perf/prepare_bench.py --verify
export MATCHER_BENCH_DATA="$root/target/bench-data"
git worktree add --detach "$out/base" d134e04b2d537cfb72346f38d8ffcf1d5d5ab094
git worktree add --detach "$out/candidate" 0b44ee566990f307e30d34e0817eeaa7176e308b
for side in base candidate; do
  (
    cd "$out/$side"
    for bench in profile suite memory; do
      cargo build --locked --profile bench -p matcher_rs --bench "$bench" \
          --message-format=json-render-diagnostics > "$out/$side-$bench.json"
      exe=$(python3 -c 'import json, sys
print(next(r["executable"] for line in sys.stdin
           if (r := json.loads(line)).get("executable")
           and r["target"]["name"] == sys.argv[1]))' "$bench" < "$out/$side-$bench.json")
      cp "$exe" "$out/$side-$bench"
    done
  )
done
for group in full single mixedtails sizes repeat new-repeat; do
  python3 validation/replay.py "$group" "$out/base-profile" "$out/candidate-profile" \
      "$out/run" --cpu "$cpu"
done
for group in warmed serial-batch; do
  python3 validation/replay.py "$group" "$out/candidate-profile" "$out/candidate-profile" \
      "$out/run" --cpu "$cpu"
done
python3 validation/allocations.py "$out/base-memory" "$out/candidate-memory" > "$out/allocations.tsv"
```

The script generates a fresh A/A control, then runs A/B. Use a new output
directory for a new trial. Compare counts under the same allocator and build
configuration. The allocation worker includes the first and the next pass.

## Simulated work

Use Valgrind 3.24 with Callgrind and Linux debug symbols installed. The runner
checks the workload independently of the native timing loops. For each suite
compare units and proof before using the per-cell Ir ratio.

```bash
for side in base candidate; do
  for focus in batch corpus-dev decisions matrix mixed-rules varied; do
    python3 scripts/perf/panel_ir.py "$out/$side-suite" "$out/$side-$focus" --focus "$focus"
  done
  for focus in corpus-dev varied; do
    python3 scripts/perf/panel_ir.py "$out/$side-suite" "$out/$side-$focus-held" \
        --focus "$focus" --holdout
  done
done
```

## External and diagnostic inputs

Copy `validation/outside` to `$out/outside` and follow the data preparation,
patch, build and smoke check in [the kit](outside/README.md) with the two
worktrees above. Work on copies. The 18 external fixtures must pass their file
checksums before the optional synthetic extension changes the index.

```bash
cp -R validation/outside "$out/outside"
# Follow outside/README.md through the smoke checks in the copied kit here.
export MATCHER_BENCH_DATA="$out/outside/data"
for group in external external-repeat; do
  python3 validation/replay.py "$group" "$out/outside/profile-base" \
      "$out/outside/profile-candidate" "$out/run" --cpu "$cpu"
done
python3 validation/replay.py external-warmed "$out/outside/profile-candidate" \
    "$out/outside/profile-candidate" "$out/run" --cpu "$cpu"
python3 "$out/outside/short.py" | diff -u validation/measurements/external-short.txt -
python3 "$out/outside/verify_short.py" "$out/outside/profile-base" \
    "$out/outside/profile-candidate" | diff -u validation/outside/short.tsv -
python3 validation/replay.py external-short "$out/outside/profile-base" \
    "$out/outside/profile-candidate" "$out/run" --cpu "$cpu"
export MATCHER_BENCH_DATA="$out/width-data"
python3 validation/experiments/combined/width.py | diff -u validation/experiments/combined/width.txt -
python3 validation/replay.py width "$out/outside/profile-base" \
    "$out/outside/profile-candidate" "$out/run" --cpu "$cpu"
```

The research tag keeps the source manifests and measurements. Downloaded text,
temporary worktrees, Cargo outputs and Valgrind event dumps stay outside Git.
