#!/usr/bin/env bash
# From the validation tag, with Valgrind installed and both revisions available.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
out=$(mktemp -d)
echo "Results in $out"
export MATCHER_BENCH_DATA="${MATCHER_BENCH_DATA:-$root/target/bench-data}"
if [[ ! -d "$MATCHER_BENCH_DATA/dev" ]]; then
    python3 scripts/perf/prepare_bench.py
fi
unset MATCHER_BENCH_QUERY MATCHER_BENCH_SAMPLE_MS
mkdir "$out/held" "$out/panel" "$out/suite"
ln -s "$(realpath "$MATCHER_BENCH_DATA/holdout")" "$out/held/dev"
cp validation/panel/{report,compare}.py "$out/panel/"
cp validation/suite/{report,aggregate,memory_check}.py "$out/suite/"

for name in base final; do
    # The first change after 5ace3b2 introduces measurement code only.
    rev=84828ae
    if [[ $name == final ]]; then rev=3cf5cc0; fi
    git worktree add --detach "$out/$name" "$rev"
    (
        cd "$out/$name"
        cargo build --locked --profile bench -p matcher_rs --bench suite --bench panel --bench memory \
            --message-format=json > "$out/$name.jsonl"
        for target in suite panel memory; do
            exe=$(python3 -c 'import json,sys
print(next(r["executable"] for line in sys.stdin if (r:=json.loads(line)).get("executable") and r["target"]["name"]==sys.argv[1]))' "$target" < "$out/$name.jsonl")
            cp "$exe" "$out/$target-$name"
        done
    )
    git worktree remove "$out/$name"
    panel="$out/panel-$name"
    suite="$out/suite-$name"
    ir=scripts/perf/panel_ir.py
    python3 "$ir" "$panel" "$out/$name-dev"
    python3 "$ir" "$panel" "$out/$name-reverse" --reverse
    MATCHER_BENCH_DATA="$out/held" python3 "$ir" "$panel" "$out/$name-held"
    cp "$out/$name-dev/ir.tsv" "$out/panel/$name.tsv"
    for mode in held reverse; do
        cp "$out/$name-$mode/ir.tsv" "$out/panel/$name-$mode.tsv"
    done
    python3 validation/panel/reference.py "$out/panel/$name.tsv"
    python3 validation/panel/reference.py "$out/panel/$name-held.tsv" --holdout
    for group in corpus-dev matrix decisions mixed-rules batch; do
        python3 "$ir" "$suite" "$out/suite/$name-$group" --focus "$group"
    done
    python3 "$ir" "$suite" "$out/suite/$name-holdout" --focus corpus-dev --holdout
    "$suite" --focus corpus-dev --verify-only > "$out/suite/$name.verify"
    "$suite" --focus corpus-dev --holdout --verify-only > "$out/suite/$name.holdout"
    "$suite" --tier standard > "$out/suite/$name.standard"
done
(cd "$out/panel" && python3 report.py)
(cd "$out/suite" && python3 report.py && python3 aggregate.py)
python3 "$out/suite/memory_check.py" "$out/memory-base" "$out/memory-final"
