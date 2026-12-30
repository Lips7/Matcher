# Query research checkpoint for rounds 16–23

This source archive preserves 23 candidates that passed their isolated library tests. Work on measurements, portability and adoption is ongoing. The tag has the label and prefix candidate as its parent so every patch base is reachable. For production use the reviewed branch perf/matcher. Completed measurements and decisions use separate archive/matcher-ongoing-NN tags.

Each line of candidates.tsv contains the candidate name, its exact base commit, the resulting tree and the SHA-256 digest of the patch. A candidate includes its regression tests. The adjacent log records the library test run. The extra benchmark harness is separate. The matching historical inputs and harness are available in archive/matcher-ongoing-15 under validation.

From the project root after fetching the tag with its history, verify all patches without changing the working tree.

    (cd experiments && sha256sum -c SHA256SUMS)
    python3 -B experiments/verify.py

To build a single variant in a fresh directory, for example context20, use the following commands. The other variants apply independently on their own listed bases.

    name=context20
    base=$(awk -v n="$name" '$1==n {print $2}' experiments/candidates.tsv)
    path=$(mktemp -d)
    git worktree add --detach "$path" "$base"
    git -C "$path" apply "$PWD/experiments/$name.patch"
    (cd "$path" && cargo test --locked -p matcher_rs --lib)

| Round | Candidate | Research question |
|---|---|---|
| 16 | solid16 | Can complete queries consume stable scalar labels and skip unrelated projections? |
| 16 | matrix16, owners16, cached16 | Can alternate prefix tables and deferred owner checks lower first-position cost? |
| 17 | switch17, early17, bitmap17, strip17 | Which improvements survive same-program controls, result selection and changes in scan order? |
| 18 | mode18, scatter18 | Does the work saved by position masks persist in other dictionaries and after layout changes? |
| 19 | contact19, protect19, duo19, watch19 | Can the dictionary reject edits, advance in pairs, or close a first-position search earlier? |
| 20 | first20, sole20, cell20, packed20, context20 | Can accepting states report directly, and can scalar neighbors rule out substitutions? |
| 21 | direct21, ordered21 | Can a complete scan consume reports out of order and avoid buffering? |
| 22 | update22 | Can range insertion supply the first proof without an empty sentinel? |
| 23 | tails23b | Can short documents share partial SIMD blocks while verifying against their original rows? |
