# Pivot ID mask and borrowed-view audit

No semantic discrepancy was found. This prototype combines two independent changes. The fixed four-word reducer applies to complete joined dictionaries with at most 64 rules and no more than three positive facts per rule. The borrowed-view scanner also changes ordinary exhaustive ID queries outside those bounds. Changes on larger dictionaries cannot be attributed to the fixed reducer.

## Invariants and costs

* Each rule gets its global ordinal bit, including bit 63. Missing positive lanes start true and every actual condition writes its corresponding lane. All vetoes write one shared negative lane. Unused high bits cannot survive the intersection. The rule array recovers nonconsecutive external IDs. Scratch copies exactly four initial words at each masked query, so shrinking or switching the dictionary cannot retain earlier winners.
* Count thresholds and upper-limit vetoes are separate approvals from the ordinary joined scanner. Exact raw alias checks and guard classification happen before updating any lane. Repeated approval is idempotent. No fanout walk remains. Each delivered fact reads four u64 words and updates the four accumulators, even when a single rule consumes the fact. The table costs 32 bytes per distinct fact plus initial state and metadata. The 64-rule bound alone does not cap veto count or table size.
* The ordinary borrowed path uses presence_ids, including its independent seen-pattern tracking. It can also be reached by all-veto witness requests internally changed to Goal::Ids. That branch continues to notify the ordinary ID state. The masked collector is entered only for Goal::MaskedIds. This distinction preserves boolean and find_any queries. No branch relaxes count, guard, spelling or scope checks on remapped or ASCII-folding indexes.
* For aligned exact hits, snapshots are borrowed, the dictionary is unremapped, the index does not perform ASCII folding, all thresholds are one and guards are unconditional. No expansion or direct raw alias check must be recomputed. Existing independent start plans are preserved. For long repeated inputs the ordinary exact branch deduplicates pattern IDs while masked delivery repeatedly ORs fact masks. A separate exact-only versus reduction-only comparison would help separate the effects on supported dictionaries.

## Results

The recorded run used reverse input order with sparse external IDs, ten rule families and 19 dictionary sizes through 513. All nine supported families activated for sizes 2, 15, 16, 17, 31, 32, 33, 63 and 64. The corresponding 65+ cases and the four-positive family remained unmasked. The 81 masked dictionaries included 45 JointFold, 18 remapped, nine scalar-label and 18 counted plans.

| Mask | Dictionaries | Potential exact dictionaries | Rows including empty | Exact route entries | Exact entries with output |
| --- | ---: | ---: | ---: | ---: | ---: |
| Active | 81 | 19 | 11,988 | 1,189 | 361 |
| Inactive | 109 | 20 | 16,136 | 1,343 | 389 |

Potential exact dictionaries have stable keys, a nonfolding index and only unguarded unit thresholds. The measured entries also require an actual borrowed view and scanner eligibility. The table counts only the primary ID query per input. There were 11,907 active nonempty inputs, 28,124 total inputs, 380 twelve-row batch checks and up to 513 IDs in one result. Including other API calls and batch fallbacks, the counter recorded 4,302 exact entries. No timing was performed.

The reference removed the table from the same compiled object and disabled the borrowed shortcut. Full positional IDs were also checked on each row. Periodic checks validated first-position tie breaking, is_match and find_any membership. These tests isolate the changes while sharing the existing compiler and scanner. They cannot establish correctness of every pre-existing transform or parser behavior.

## Replay

The base is ef4d3fc53dd4e1bc3e6d092cc92f15d413b10e76. Apply pivot-instrumented.patch directly to the base in a private worktree. Alternatively apply main/pivot.patch (SHA-256 f688a0034bce28fd7c722a5e35a9fe8ec8e7b043439e9fbf999bf5b11ace59a6) and run instrument-pages-pivot.py pivot WORKTREE from this directory. The script reads packed-diff.rs. Then touch matcher_rs/src/lib.rs and run the command below from the worktree.

```sh
taskset -c 0 cargo test --locked -p matcher_rs --lib pivot_differential_and_thread_local_reuse -- --nocapture --test-threads=1
```

The process-wide test-only switch suppresses the borrowed shortcut on the reference call and is restored before each subsequent query. Keep the instrumented tree private to this diagnostic. The full console output is in pivot-diff.log.
