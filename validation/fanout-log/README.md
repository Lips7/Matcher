# JointFold compiler fanout diagnostic

This counts work on b53a2d8 without measuring time. Use a clean detached
worktree at that commit, with DIR pointing to a copy of this directory.
The diagnostic creates a temporary example and adds logging and an assertion
in Group::build. It leaves every plan decision in place.

    taskset -c 1 nice -n 12 bash
    . /workspace/scratch/tool-env
    . /workspace/scratch/business-results/env
    export CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/workspace/scratch/invariant-target
    python3 "$DIR/instrument.py"
    cargo run -q --locked -p matcher_rs --example fanout > "$DIR/audit.tsv"
    python3 "$DIR/summary.py" "$DIR/audit.tsv"

Inputs come directly from the development benchmark constructors. Only
the development corpus partition is loaded, with both large cases enabled.
Varied uses the existing development seed. Matrix, mixed-rules, literal-shape,
decisions and batch use the complete fixture sets. The six underlying batch
dictionaries are each counted once. The five service panel rule groups are
each counted once. Repeated dictionary shapes across test cases are retained
as fixtures and counts describe no production frequency. No holdout is read.

The columns of audit.tsv are suite, case, size in rules, and screening
decision. Only expression dictionaries containing raw and transformed rules
and at least one OR or boundary marker can reach the optional plan. This
quick exclusion is sound for these fixtures. Tokenizing transforms that
generate a word edge are excluded from JointFold. The remaining cases use
the actual compiler with a check that all rules survive compilation.
For joint candidates the trailing columns give the existing plan decision,
maximum literal fanout, postings, unique literals and total unique literal
bytes. The final three figures describe the dictionary leading into index
construction. They do not count native instructions or allocated bytes.

Compiler instrumentation compares the maximum sorted posting list length
with Layout::max_fanout after the actual merges. The two agree by construction
for a fresh joint layout. Singletons start at one and every larger chunk
updates its participating facts with the full chunk length. The maximum
cannot decrease when multiple edges designate a shared fact. An earlier
decision can avoid layout and index construction for discarded candidates.
The parser, stable sort, chunk inspection and independent fallback remain.
For a kept candidate the entire saving is one max reduction over usize
entries, without any change to the eventual dictionary or query plan.

The extra diagnostic cases are kept separate. One normalized guarded rule
is combined with 3, 4, 7, 8, 32 or 512 raw conjunctions containing a common
positive term z. One version has a word guard on each private term, the
other leaves each unguarded to allow local anchors. These controls distinguish
the two fanout cutoffs and demonstrate discarded proposal accounting.

## Outcome

Among 205 development fixtures, nine passed the coarse source screen.
Reduced-views failed the actual planner check. The other eight were
all varied compound dictionaries. Each had exactly one subscriber per
literal and kept the joint build. Moving the decision would avoid zero
index builds, leaving a saving of one pass over 12,480 usize values across
all fixtures. The largest such pass contains 3,072 entries.

Eight of the twelve artificial controls discarded their joint proposal.
The 512-conjunction controls each have 514 distinct literals in that
proposal. A new early exit could save substantial work specifically on
these repeated-term mixtures. All twenty proposed joint groups passed
the equality assertion. There was no broad fixture benefit to offset
adding a second fallible construction path for this case.
