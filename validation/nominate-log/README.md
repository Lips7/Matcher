# JointFold prefix proof

The candidate is nominate.patch on a6dea94. The combined matcher records a
rule when it sees one nominated positive fact. The first such event can
occur before another required fact. A witness scan of a 128-byte prefix
used to discard the completed proof in this case. Before restarting, the
candidate tries the same final proof check as the complete scan and keeps
only a rule with no negative condition. Every positive already observed
remains true on extension. Boundary checks at the end of the projected
prefix remain deferred. A miss still resets all partial facts and counts.

## Replay

Use an empty output directory and detached worktree at a6dea94. In these
commands DIR points to this archived directory, OUT to the empty output
directory. The two rustc workers link the corresponding Cargo release rlibs.
The exact workload source is trial.rs for the diagnostic and the unchanged
matcher_rs/benches/profile.rs for the general comparison. The binaries
are exploratory and built independently of the standard bench profile.

    taskset -pc 1 $$
    . /workspace/scratch/tool-env
    . /workspace/scratch/business-results/env
    export CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/workspace/scratch/invariant-target
    cp "$DIR"/{trial.rs,link,recheck,summary.py} "$OUT/"
    cargo build --locked --release -p matcher_rs --lib
    cp "$CARGO_TARGET_DIR/release/libmatcher_rs.rlib" "$OUT/libbase.rlib"
    git apply "$DIR/nominate.patch"
    cargo test --locked -p matcher_rs --lib
    cargo build --locked --release -p matcher_rs --lib
    cp "$CARGO_TARGET_DIR/release/libmatcher_rs.rlib" "$OUT/libnew.rlib"
    bash "$OUT/link"
    bash "$OUT/recheck"
    python3 "$OUT/summary.py" "$OUT/control-new.tsv" "$OUT/variety-new.tsv"

The original link process finished the two baseline workers before the
new rlib was available and stopped. The candidate workers were then
linked with link-new, which runs only the second loop iteration.
Both release builds and links succeeded. library.log contains 218 passing
library tests, including the new both-orders and delayed-veto test.

## Interpretation

The main diagnostic uses two process pairs with four blocks and 3 ms
targets on CPU 1. Within the two filler types, raw2 and fold1 are the
cases where the nominated fact arrives first. The other ordering, an
unresolved veto, an incomplete conjunction and an unrelated prefix serve
as controls. The verifier asserts both APIs against the expected answer
before reporting the work proof. The general diagnostic uses eight
generated compound dictionaries and two corpus controls with 4 ms targets.
Both diagnostics have matching same-binary controls. The helper summary.py
groups the per-pair log medians across equal-weight cells. Column order
is CPU cost followed by elapsed cost. Initial, shorter screens are in
ordered.tsv and general.tsv. The first ordered screen overlapped linking
another worker. Another build used CPU 1 during the rechecks, so elapsed
cost is noisy. Report CPU results as directional. These panels do not
estimate the prevalence of early conjunctions in real inputs.
