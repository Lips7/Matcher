#!/bin/bash
# Run in a fresh checkout of the validation tag. The script uses a detached
# worktree so that instrumentation is never added to the source checkout.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
inputs=$(dirname "$(realpath "$0")")
tmp=$(mktemp -d)
git worktree add --detach "$tmp/source" "${1:-HEAD}"
(
  cd "$tmp/source"
  cp "$inputs/rreview.rs" matcher_rs/src/rreview.rs
  printf '\n#[cfg(test)]\nmod rreview;\n' >> matcher_rs/src/lib.rs
  cat "$inputs/scan-proof.rs" >> matcher_rs/tests/unit/search/dense.rs
  cp "$inputs/join-model.rs" matcher_rs/tests/join_model.rs
  cp "$inputs/veto.rs" matcher_rs/tests/veto.rs
  cp "$inputs"/test_review*.rs matcher_rs/tests/
  cargo test --locked -p matcher_rs --lib exhaustive_binary_first_proof -- --nocapture
  cargo test --locked -p matcher_rs --test join_model --test veto
  cargo test --locked -p matcher_rs --release --test test_review --test test_review_windows
  SEED=2078953841 NUM=4000 cargo test --locked -p matcher_rs --release --lib rreview
  SEED=872307595591 NUM=40000 cargo test --locked -p matcher_rs --release --lib rreview
  SEED=1520000001 NUM=3000 cargo test --locked -p matcher_rs --lib rreview
)
git worktree remove --force "$tmp/source"
rmdir "$tmp"
