#!/usr/bin/env bash
# Run from an ordinary shell at nice 0, or from an already pinned nice 4 shell.
set -euo pipefail
if [[ ${1:-} != --pinned ]]; then
    level=$(ps -o ni= -p $$ | tr -d ' ')
    exec taskset -c 1 nice -n "$((4 - level))" bash "$0" --pinned
fi
q=/workspace/scratch/horizon/qa/1f3b42c/bindings
t=/workspace/scratch/horizon/binding-check
cd "$t"
test "$(git rev-parse HEAD)" = 1f3b42ce1def41a7696273d0998d77b7f01e6a9a
test -z "$(git status --porcelain)"
for label in java-build java-test node wasm-releases python; do
    log=$label
    if [[ $label == java-test ]]; then log=java; fi
    bash "$q/$label.sh" > "$q/$log.log" 2>&1
done
git status -sb >"$q/status.log"
test -z "$(git status --porcelain)"
python3 -B "$q/verify.py" > "$q/verified.log"
cat "$q/verified.log"
