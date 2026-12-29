#!/bin/bash
set -euo pipefail
cd /workspace/scratch/ongoing/eleventh/folded
s=/workspace/scratch; . "$s/tool-env";R=$s/rethink;q=$s/ongoing/eleventh/qa/folded;export CARGO_BUILD_JOBS=1
git diff 32351e04 -- matcher_rs/build.rs matcher_rs/src matcher_rs/tests | cmp - "$s/ongoing/eleventh/folded-all.patch"
{
sha256sum "$s/ongoing/eleventh/folded-all.patch"
cargo --version;rustc --version --verbose
git diff --check 32351e04;cargo fmt --all -- --check
} > "$q/checks.log" 2>&1
for v in all extended nodefault;do
 case $v in
 all) args=(--workspace --all-features --no-fail-fast);;
 extended) args=(-p matcher_rs --test test_transformed_reference -- shared_conditions_extended --ignored --nocapture);;
 nodefault) args=(-p matcher_rs --no-default-features);;
 esac
 f="$q/$v.log"
 cargo test --locked "${args[@]}" > "$f" 2>&1 || { tail -34 "$f";exit 1; }
 awk -v suite="$v" '/^test result:/{a+=$4;b+=$6;c+=$8}END{print suite,a,b,c}' "$f"
done
