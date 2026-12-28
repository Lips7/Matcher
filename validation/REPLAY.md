# Replaying the single-query and batch comparisons

Use a detached checkout of the validation tag. Its parent is the production
commit. The offline reports check each pair of result signatures,
workload sizes, schedules, cell order and control coverage. Python 3.12 with the standard
library handles the reports. The archive check also uses sha256sum.

```bash
set -eo pipefail
(cd validation && sha256sum --quiet --check ARCHIVE.sha256)
python3 validation/primary.py --release | diff -u validation/release.txt -
python3 validation/primary.py | diff -u validation/primary.txt -
python3 validation/check.py | diff -u validation/summary.txt -
python3 -m unittest discover -s scripts/perf
```

## Workers

The collection host used Linux, Bash and Rust 1.101.0. Use a different
Cargo target directory for each source tree. The command below selects
the binary from Cargo's JSON output and avoids assumptions about its path.
The profile worker is for native sampling, suite for Callgrind and memory
for allocation counts. Generated data belongs outside the archive.

```bash
root=$PWD
out=$(mktemp -d)
cpu=$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')
python3 scripts/perf/prepare_bench.py --verify
export MATCHER_BENCH_DATA="$root/target/bench-data"
original=0b44ee566990f307e30d34e0817eeaa7176e308b
checkpoint=b53a2d8aba080beecf21d99bc065d26060db68e5
intermediate=f2e4851cdcdd96e85b62896f6cbcb73075220b47
selected=5036736ef197a0fe6dfa02d51fa673ab2f8e4652
build_workers() {
    local name=$1 sha=$2 patch=$3 bench exe
    shift 3
    git worktree add --detach "$out/$name" "$sha"
    (
        cd "$out/$name"
        export CARGO_TARGET_DIR="$out/build-$name"
        if [[ -n "$patch" ]]; then git apply "$root/validation/$patch"; fi
        for bench in "$@"; do
            cargo build --locked --profile bench -p matcher_rs --bench "$bench" \
                --message-format=json-render-diagnostics > "$out/$name-$bench.json"
            exe=$(python3 -c 'import json,sys
print(next(r["executable"] for line in sys.stdin
           if (r := json.loads(line)).get("executable")
           and r["target"]["name"] == sys.argv[1]))' "$bench" < "$out/$name-$bench.json")
            cp "$exe" "$out/$name-$bench"
        done
    )
}
build_workers base "$original" "" profile suite memory
build_workers current "$selected" "" profile suite memory
build_workers pilot "$checkpoint" "" profile
```

## Native comparisons

Start the scripts from the validation checkout. The control uses the same
baseline twice. Each command runs in a separate process. The scripts
refuse to overwrite measurements. Reserve the target CPU for one comparison
at a time. Native times will vary.

```bash
measure_group() {
    local plan=$1 base=$2 candidate=$3 label=$4 pairs=${5:-2} ms=${6:-5}
    local control=plans/$plan.txt
    if [[ -f "validation/plans/$plan-control.txt" ]]; then
        control="plans/$plan-control.txt"
    fi
    python3 validation/replay.py native "$base" "$base" "$out/$label-aa.tsv" \
        --plan "$control" --cpu "$cpu" --pairs "$pairs" --ms "$ms"
    python3 validation/replay.py native "$base" "$candidate" "$out/$label-ab.tsv" \
        --plan "plans/$plan.txt" --cpu "$cpu" --pairs "$pairs" --ms "$ms"
    python3 scripts/perf/native_report.py "$out/$label-ab.tsv" --control "$out/$label-aa.tsv"
}
measure_group singles "$out/base-profile" "$out/current-profile" singles
measure_group matrix-direct "$out/pilot-profile" "$out/current-profile" matrix 2 3
measure_group corpus-direct "$out/pilot-profile" "$out/current-profile" corpus
measure_group corpus-batch-direct "$out/pilot-profile" "$out/current-profile" corpus-batch
measure_group corpus-direct-recheck "$out/pilot-profile" "$out/current-profile" corpus-direct-repeat 3 9
measure_group corpus-batch-direct-recheck "$out/pilot-profile" "$out/current-profile" corpus-batch-direct-repeat 3 9
measure_group singles-recheck "$out/base-profile" "$out/current-profile" singles-repeat 3 9
measure_group batch-recheck "$out/base-profile" "$out/current-profile" batch-repeat 3 9
measure_group batch "$out/base-profile" "$out/current-profile" batch
measure_group shapes "$out/base-profile" "$out/pilot-profile" shapes
measure_group paths "$out/base-profile" "$out/pilot-profile" paths 3
python3 validation/replay.py memory "$out/base-memory" "$out/current-memory" "$out/allocations.tsv"
```

The paths pilot in plans uses the baseline alone. For each of corpus-dev,
holdout, varied and varheld, native_report.py with --references generates
sample and control plans from that pair of pilot files. The concatenated
samples were deduplicated and shuffled with Python Random(82879). The
archived plans freeze these choices. Run paths with the baseline on
both sides to recover the original gap against this reference.

## Stack isolation

Use the built-in data for these comparisons. Both variants start at
the intermediate commit. The measured binaries use x86-64. Stack
subtractions are specific to the compiler and target.

```bash
build_workers large "$intermediate" "" profile suite
build_workers split "$intermediate" dispatch-log/separate.patch profile suite
measure_group dispatch "$out/large-profile" "$out/current-profile" isolated 2 4
measure_group dispatch "$out/large-profile" "$out/split-profile" split 2 4
python3 validation/dispatch-log/frames.py "$out/"{pilot,large,split,current}-profile
```

Use the intermediate commit as the current worker in both build sections
to remeasure the previous checkpoint. The split trial has Callgrind
measurements for corpus-dev with and without --holdout only.

## Independent inputs

The external kit only adds a benchmark fixture reader to the two builds.
Both scripts download hash-pinned Universal Dependencies r2.16 train and
test splits. The confirm-log README lists the second panel's terms. The
manifest generator emits a single space between hash and file name.
Compare it directly with the reference manifest.

```bash
build_workers ext0 "$original" kit/extended.patch profile
build_workers ext1 "$selected" kit/extended.patch profile
build_workers extpilot "$checkpoint" kit/extended.patch profile
python3 validation/kit/prepare.py "$out/fresh" > "$out/fresh.sha256"
cmp validation/kit/SHA256SUMS "$out/fresh.sha256"
python3 validation/confirm-log/prepare.py "$out/confirm" > "$out/confirm.sha256"
cmp validation/confirm-log/generated.sha256 "$out/confirm.sha256"
for group in fresh confirm; do
    export MATCHER_BENCH_DATA="$out/$group/data"
    for side in ext0 ext1; do
        python3 validation/kit/verify.py "$out/$side-profile" > "$out/$group-$side.tsv"
    done
    cmp "$out/$group-ext0.tsv" "$out/$group-ext1.tsv"
    measure_group "$group" "$out/ext0-profile" "$out/ext1-profile" "$group"
    measure_group "$group-more" "$out/ext0-profile" "$out/ext1-profile" "$group-more"
    measure_group "$group-recheck" "$out/ext0-profile" "$out/ext1-profile" "$group-repeat" 3 9
done
measure_group confirm-direct "$out/extpilot-profile" "$out/ext1-profile" confirm-direct
measure_group confirm-batch-direct "$out/extpilot-profile" "$out/ext1-profile" confirm-batch-direct
measure_group confirm-direct-recheck "$out/extpilot-profile" "$out/ext1-profile" confirm-direct-repeat 3 9
measure_group confirm-batch-direct-recheck "$out/extpilot-profile" "$out/ext1-profile" confirm-batch-direct-repeat 3 9
python3 validation/kit/positions.py "$out/fresh" "$out/confirm" | diff -u validation/kit/positions.tsv -
```

For the synthetic single-query guards, build another external worker
from 2d54bd7. The archived quarters trial compares that worker with
the intermediate commit plus the same benchmark reader. From a temporary directory run dense-log/sample.py and
dense-log/bursts.py with separate output roots and diagnosis-log/decoys.py
with a third. Set MATCHER_BENCH_DATA to the relevant root. Use the
scripts, bursts and decoys plans with the corresponding input. To test
the final eight-byte experiment, concatenate kit/extended.patch and
dispatch-log/word8.patch in a temporary patch, apply it to 5036736
and compare with ext1 using those three plans and the built-in
wordchecks plan. Use two pairs and four milliseconds per sample. The
diverse.py generator accepts an optional second argument to include a
non-ASCII dictionary term.

The extended control uses vector-log/benches-extra.patch with the original
and checkpoint commits. The outside control uses the 18 earlier inputs
and 45 short probes prepared by the outside kit under archive/batch-validation.
See that tag's validation/REPLAY.md for the checksums and generation commands.
Plans ending in repeat or recheck use three process pairs and nine ms
blocks unless noted in labels. Archive-local shell fragments from exploratory
trials retain paths from the collection host.

## Simulated work

Use Valgrind 3.24 and Linux debug symbols. Callgrind's instruction model
can dispatch to a different SIMD path from native execution.

```bash
export MATCHER_BENCH_DATA="$root/target/bench-data"
for side in base current; do
    for group in batch corpus-dev decisions matrix mixed-rules varied; do
        python3 validation/replay.py ir "$out/$side-suite" "$out/$side-$group" --focus "$group"
    done
    for group in corpus-dev varied; do
        python3 validation/replay.py ir "$out/$side-suite" "$out/$side-$group-held" --focus "$group" --holdout
    done
done
```
