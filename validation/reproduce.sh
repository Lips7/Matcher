#!/usr/bin/env bash
# Run in a clean checkout of archive/architecture-validation with full history.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
final=$(git rev-parse 'archive/architecture-validation^{commit}^')
out=$(mktemp -d)
echo "Results in $out"
export MATCHER_BENCH_DATA="${MATCHER_BENCH_DATA:-$root/target/bench-data}"
if [[ ! -d "$MATCHER_BENCH_DATA/dev" ]]; then
    python3 scripts/perf/prepare_bench.py
fi
export MATCHER_BENCH_DATA=$(realpath "$MATCHER_BENCH_DATA")
unset MATCHER_BENCH_QUERY MATCHER_BENCH_SAMPLE_MS
mkdir "$out/held"
ln -s "$MATCHER_BENCH_DATA/holdout" "$out/held/dev"
cp validation/memory_check.py "$out/"
for name in base final; do
    rev=$final
    if [[ $name == base ]]; then rev=3cf5cc03ca46d03e80237b9e5f40a98488a2fc01; fi
    git worktree add --detach "$out/$name" "$rev"
    (
        cd "$out/$name"
        git restore --source="$final" --staged --worktree -- matcher_rs/benches
        cargo build --locked --profile bench -p matcher_rs --bench suite --bench panel --bench memory --bench profile \
            --message-format=json > "$out/$name.jsonl"
        for target in suite panel memory profile; do
            exe=$(python3 -c 'import json,sys
print(next(r["executable"] for line in sys.stdin if (r:=json.loads(line)).get("executable") and r["target"]["name"]==sys.argv[1]))' "$target" < "$out/$name.jsonl")
            cp "$exe" "$out/$target-$name"
        done
        git restore --source=HEAD --staged --worktree -- matcher_rs/benches
    )
    git worktree remove "$out/$name"
    panel="$out/panel-$name"
    suite="$out/suite-$name"
    dst="$out/raw/$name"
    ir=scripts/perf/panel_ir.py
    python3 "$ir" "$panel" "$dst/panel"
    python3 "$ir" "$panel" "$dst/reverse" --reverse
    MATCHER_BENCH_DATA="$out/held" python3 "$ir" "$panel" "$dst/held"
    python3 validation/checks/reference.py "$dst/panel/ir.tsv"
    python3 validation/checks/reference.py "$dst/reverse/ir.tsv"
    python3 validation/checks/reference.py "$dst/held/ir.tsv" --holdout
    for group in corpus-dev matrix decisions mixed-rules batch varied; do
        python3 "$ir" "$suite" "$dst/$group" --focus "$group"
    done
    python3 "$ir" "$suite" "$dst/holdout" --focus corpus-dev --holdout
    python3 "$ir" "$suite" "$dst/varheld" --focus varied --holdout
    "$suite" --focus corpus-dev --verify-only > "$out/$name.verify"
    "$suite" --focus corpus-dev --holdout --verify-only > "$out/$name.holdout"
    "$suite" --tier standard > "$out/$name.standard"
done
python3 validation/report.py "$out" --tails
python3 "$out/memory_check.py" "$out/memory-base" "$out/memory-final"
if [[ ${NATIVE:-0} == 1 ]]; then
    mkdir -p "$out/native"
    for job in controls:8:20 main:6:12 held:6:12 risks:10:25 tails:10:25 controls-repeat:8:20; do
        IFS=: read -r group blocks ms <<< "$job"
        second=final
        if [[ "$group" == controls* ]]; then second=base; fi
        cp "validation/native/$group.txt" "$out/native/"
        mapfile -t cells < "$out/native/$group.txt"
        python3 scripts/perf/native_pair.py "$out/profile-base" "$out/profile-$second" \
            "$out/native/$group.tsv" --blocks "$blocks" --ms "$ms" "${cells[@]}" \
            > "$out/native/$group-summary.tsv"
    done
    cp validation/native/{analyze,sensitivity}.py "$out/native/"
    python3 "$out/native/analyze.py" controls main held risks tails controls-repeat
    python3 "$out/native/sensitivity.py"
fi
