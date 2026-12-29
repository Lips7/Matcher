# Shared-page audit

The pages prototype addresses the worst-case fanout in packed while preserving a single indexed lookup for facts that contribute to one 16-rule word. I found no semantic discrepancy in the source or differential run. Its main tradeoffs are the larger per-fact table and eager expansion when a common fact has many subscribers and their other requirements seldom arrive.

## Why the shared bitmap is sound

* Preparation walks rule ordinals in ascending order. Each fact therefore visits its destination blocks monotonically. The current block accumulates bits until a new block arrives, then the old page is moved to the tail and the head starts afresh. A page contains all uses of that fact in its block, including positive and veto uses. Multiple vetoes can write one rule lane.
* MaskedIds receives only approved facts. Counted targets reach their thresholds through the ordinary counter. Upper limits and exact counts create separate veto facts, so a later excess can still invalidate an earlier approval. A guard must pass in the right scope before an occurrence reaches the bitmap. Raw aliases and normalized subscribers still have their own identities.
* For a multipage fact, marking its fact ID guarantees that the first occurrence delivers every page once and future occurrences are redundant. Using a destination veto bit instead would be unsafe, since an unrelated veto may set that same bit while other pages require delivery. Single-page facts bypass the bitmap because an OR is idempotent. The initial zero to nonzero transition records each modified word exactly once.
* The IDs bitmap is advanced by ids.clear before every masked scan and by the ordinary and batch ID collectors at their own boundaries. Its generation starts fresh even after switching between matchers. Wrapping the generation clears stale bitmap words. The RETIRE pattern bitmap remains separate. No witness or position request enters the masked collector. The compiler only selects complete joined dictionaries.
* The exact borrowed branch requires unit thresholds, no guards, stable raw keys, a nonfolding index and an unchanged or proven irrelevant projection. It further excludes independent start plans. Its early return can skip finalizing positions since this is a full ID query. The projection is borrowed, so there is no owned buffer to return. The branch can bypass long-input pattern retirement and will still reprocess singleton pages for dense repeated occurrences.

## Cost

Let H be the number of delivered fact notifications and B the sum of distinct destination block counts for observed multipage facts. Page delivery costs O(H + B). Packed and shards can pay O(H times maximum fact fanout). Dense rule coalescing fits up to 16 rule ordinals per page. Sparse ordinals may touch one page per subscriber. Even a once-only expansion of a very popular positive or veto can cost more than the existing nominee approach when the low-fanout nominating fact never arrives. Test this separately from many repetitions of one spelling.

On a 64-bit machine each Page has two usize indices plus a u64, for 24 bytes before vector slack. A packed destination takes 16 bytes and pivot takes 32 bytes per distinct fact. Checked 32-bit page and word indices could reduce Page to 16 bytes. Reserve the all-ones next sentinel and decline this optional table if the bound cannot fit. The number of destinations is bounded by the sum of fact slots and term incidences. A typed Ids helper would keep the proved bitmap private. The bitmap grows by fact ID on first access to a shared fact, so a single rare high-index shared hit can still allocate a large sparse prefix. The lane and touched vectors retain their largest allocations per thread.

## Evidence

The differential case in pages-diff.log covered 190 dictionaries and 28,124 documents. It ran 380 twelve-row batches, reused thread-local buffers across dictionary sizes, and observed up to 513 result IDs. All 171 supported dictionaries had masks. The 19 four-positive dictionaries were ordinary fallbacks.

| Mask | Dictionaries | Potential exact dictionaries | Rows including empty | Exact route entries | Exact entries with output |
| --- | ---: | ---: | ---: | ---: | ---: |
| Active | 171 | 39 | 25,312 | 2,532 | 750 |
| Inactive | 19 | 0 | 2,812 | 0 | 0 |

There were 25,141 active nonempty queries. Static potential checks presence-only, nonfolded and stable keys. Actual entry additionally depends on projection and scanner eligibility. The table counts the main ID call for each row. Across all auxiliary queries and batches before the dense probe, instrumentation observed 3,418 exact entries, 27,612 redundant multipage notifications skipped, and 1,011,536 page writes.

A separate case used 1,024 alternating raw and normalized rules. Each required a guarded common word and a unique private tag. In 4,000 source bytes the word occurred 1,000 times, with no tag and no winners. The test measured 1,998 duplicate fact rejections and 128 page writes. The two scopes each had 512 subscribers in 64 blocks. A subsequent query selected rule 1023, and an uppercase raw impostor failed on 1022. No timing was performed.

## Replay

The base is ef4d3fc53dd4e1bc3e6d092cc92f15d413b10e76. Apply pages-instrumented.patch directly to the base in a private worktree. It includes the candidate, diagnostic and test-only counters. Alternatively apply main/pages.patch (SHA-256 b2937eeac6e537ef5cb1bffda7b6522b88e31761533a0518a205161fc8dec6ad) and run instrument-pages-pivot.py pages WORKTREE from this directory. The script reads packed-diff.rs. Then touch matcher_rs/src/lib.rs and run the command below from the worktree.

```sh
taskset -c 0 cargo test --locked -p matcher_rs --lib pages_differential_and_thread_local_reuse -- --nocapture --test-threads=1
```

The reference turns off both the mask table and the borrowed shortcut. It is cross-checked against positional IDs and sampled witnesses. Compiler and scanner infrastructure remain shared. Use the instrumented tree only for this one diagnostic, since its test-only bypass is process-wide.
