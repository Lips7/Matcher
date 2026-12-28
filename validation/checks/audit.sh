#!/usr/bin/env bash
# Build a public-API probe as an example against the two engines.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
out=$(mktemp -d)
for name in base final; do
    rev=$(git rev-parse 'archive/architecture-validation^{commit}^')
    if [[ $name == base ]]; then rev=3cf5cc03ca46d03e80237b9e5f40a98488a2fc01; fi
    git worktree add --detach "$out/$name" "$rev"
    (
        cd "$out/$name"
        mkdir -p matcher_rs/examples
        cp "$root/validation/checks/audit.rs" matcher_rs/examples/validation_audit.rs
        cargo build --locked --release -p matcher_rs --example validation_audit \
            --message-format=json >"$out/$name.jsonl"
        exe=$(python3 -c 'import json,sys
print(next(r["executable"] for line in sys.stdin if (r:=json.loads(line)).get("executable") and r["target"]["name"]=="validation_audit"))' <"$out/$name.jsonl")
        "$exe" >"$out/$name.results" 2>"$out/$name.err"
        test "$(wc -l <"$out/$name.results")" -eq 36000
        if grep -q INCONSISTENT "$out/$name.err"; then exit 1; fi
        rm matcher_rs/examples/validation_audit.rs
    )
    git worktree remove "$out/$name"
done
cmp "$out/base.results" "$out/final.results"
cmp "$out/base.err" "$out/final.err"
echo "Matched all probe results in $out"
