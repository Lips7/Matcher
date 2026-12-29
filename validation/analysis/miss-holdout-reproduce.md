# Reproducing the held-out scalar analysis

## Inputs and tools

Use a Python 3.12 environment and a Rust toolchain compatible with the release checkout. The analysis scripts use only Python's standard library and the checkout's `scripts/perf/native_report.py`. Run the following commands in Bash. Set these absolute path variables for your environment.

- `REPO` points to a Matcher checkout containing the tested commits, scripts/perf and matcher_rs/process_map.
- `VALIDATION` points to archive 06's validation directory, with the analysis scripts in analysis and the archived TSVs in candidates/runs, main/runs and pilot/runs.
- `SHIFT`, `PAIRED` and `NATURAL` point to the roots of the generated shift, paired and mixed-expression compound inputs. Each has an external/index.tsv below it. Use the 17-language shift generator, the archived unseen literal dictionaries and the compounds panel from kit/challenge.py. To generate the paired input in an unused directory, set UNSEEN_DATA to the unseen data root and run `UNSEEN_DATA="$UNSEEN_DATA" python3 -B "$VALIDATION/analysis/miss-review.controls.py" "$PAIRED"`.
- `PROFILE_DIR` is optional. It points to unstripped x86-64 profile-on-* binaries for the machine-code check, which requires GNU nm and objdump. Binary addresses are build-specific.

In the development workspace, the corresponding paths for candidates and main were sixth/trials and sixth/final. All input and result directories used in the commands below are explicit. No benchmark is run during replay.

## Replay archived samples and counters

```sh
set -eu
A="$VALIDATION/analysis"
cd "$A"
common=(--repo "$REPO" --shift-data "$SHIFT" --paired-data "$PAIRED")
python3 -B miss-holdout.py "${common[@]}" --runs "$VALIDATION/candidates/runs" \
  --paired-runs "$VALIDATION/pilot/runs" --verify-traces .
python3 -B miss-holdout.py "${common[@]}" --shift-only --variant union6 \
  --runs "$VALIDATION/candidates/runs"
python3 -B miss-holdout-keys.py --repo "$REPO" --data "$NATURAL"
for build in guard6 stack6
do
  python3 -B miss-holdout.py "${common[@]}" --shift-only --variant "$build" \
    --runs "$VALIDATION/main/runs"
  python3 -B miss-holdout-natural.py --repo "$REPO" --runs "$VALIDATION/main/runs" \
    --variant "$build" --panel natural-cjk --trace miss-holdout-cjk.txt
  python3 -B miss-holdout-natural.py --repo "$REPO" --runs "$VALIDATION/main/runs" \
    --variant "$build" --panel natural-other --trace miss-holdout-other.txt
done
if [ -n "${PROFILE_DIR:-}" ]; then
  python3 -B miss-holdout-layout.py "$PROFILE_DIR"
fi
```

The first script asserts the dictionary classes and byte lengths of these panels. Broader inputs may need a more general scanner model. It verifies every predicted call count, transition count and zero count against the dense literal traces. The optional layout output gives build, entry address, symbol length, address modulo 64, byte count through the first return and equality of that byte sequence with miss. A/A comparisons are within each run family. An inactive scalar cell can still improve directly from changes to byte lanes.

## Rebuild the untimed diagnostic

The recorded diagnostic uses guard6 plus counters, applied to 4c093421. The example visits each document once for each single-document API. Set `WORK` to a fresh absolute work directory. The CPU affinity and low priority here reflect the original isolated run. Select an available CPU on other machines. Offline Cargo needs the locked dependencies in the local cache.

```sh
set -eu
A="$VALIDATION/analysis"
mkdir -p "$WORK"
git -C "$REPO" worktree add --detach "$WORK/tree" 4c093421d039a4579ff6eacf12de196e2c031ffe
cd "$WORK/tree"
git apply "$A/miss-holdout-probe.patch"
export CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR="$WORK/target"
taskset -c 1 nice -n10 cargo build --offline --locked -p matcher_rs --example miss_trace
probe="$CARGO_TARGET_DIR/debug/examples/miss_trace"
taskset -c 1 nice -n10 "$probe" "$NATURAL" ja- ko- zh- > "$WORK/miss-holdout-cjk.txt"
taskset -c 1 nice -n10 "$probe" "$NATURAL" ar- el- he- hi- ru- > "$WORK/miss-holdout-other.txt"
taskset -c 1 nice -n10 "$probe" "$SHIFT" > "$WORK/miss-holdout-shift-trace.txt"
taskset -c 1 nice -n10 "$probe" "$PAIRED" > "$WORK/miss-holdout-paired-trace.txt"
for f in cjk other shift-trace paired-trace
do
  diff -u "$A/miss-holdout-$f.txt" "$WORK/miss-holdout-$f.txt"
done
```

The counters cover ordinary and alias dense calls, transitions and zeros, ASCII zeros, projection cuts, sparse scalar walks and start-ordered prefix visits. A prefix visit counts an entry even if its pair filter rejects the input. A projection marker does not contribute to the transition denominator. The hardware-selected start filters may vary on other platforms. A different index.tsv order can be compared by sorting trace data rows by case and API. Batch rows in the timing report are labeled by the corresponding single route. A specialized batch entry can use another implementation.

## Equivalence to stack6

I compared the actual guard6 production diff with stack6 at 9b9fdadf. The only differences in matcher_rs/src are search/dense.rs and search/lanes.rs. The former changes the visibility of Table::common_candidates. The latter changes lane dispatch and the ordered column buffer for byte tables. Both versions of Index::blocks check for Self::Automaton with Backend::Dfa before the differing heuristics. Index::Prefix fails this check. The ordered column buffer belongs to Table and cannot be used by InStartOrder. The compiler, independent prefix admission, SIMD filters, projection, prefix visit, dense scalar walk and all query selectors are identical source. These facts establish the same Japanese prefix route in both builds. They do not establish identical runtime costs.

To verify the source comparison, use a detached 4c093421 checkout. The guard6 production patch has no counters. Applying the probe patch and the production patch together would duplicate changes.

```sh
git -C "$REPO" worktree add --detach "$WORK/guard" 4c093421d039a4579ff6eacf12de196e2c031ffe
git -C "$WORK/guard" apply "$A/guard6.patch"
git -C "$WORK/guard" diff 9b9fdadfb4ffe0fc2af8cc83fe38361fd10827b2 -- matcher_rs/src
```

For an optional independent stack6 counter build, use a new WORK with the same build and input commands above. Replace the checkout commit with `9b9fdadfb4ffe0fc2af8cc83fe38361fd10827b2` and use only `miss-holdout-probe-stack6.patch`. This instrumentation-only patch passed applicability checks. The archived counters came from the guard6 build.
