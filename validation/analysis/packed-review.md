# Packed and sharded ID proofs on ef4d3fc5

I inspected both implementations. The differential run in this report was on packed. I found no wrong-answer case in either design under the existing compiler gates. The largest concern is repeated expansion of a popular fact, including facts that never nominate a rule.

## Invariants

* Both consume approved facts from an exhaustive joined query. Only Combined and JointFold supply a complete joined stream. Preparation follows Layout::finish, so its choice of the best nominating positive fact is already reflected in the condition order. Reordering positives preserves conjunction. External IDs are obtained from the rule array after extracting the bit.
* A rule has one to three positives. Every missing lane starts true, and all vetoes feed one lane. Unused slots in the last block cannot prove a rule because they have no positive evidence. Up to three actual positives remain necessary even if a later fact proves a veto. Posting counts and guard decisions are resolved before OR-ing bits. The compiler rejects any dictionary with more than three positive conditions in one rule.
* The four-bit layout takes bit zero of each nibble after intersecting the word, its shifts by one and two, and the complement of its shift by three. The final 0x1111... mask excludes cross-rule carry. A touched block starts at zero before its first OR. Its first write records it in the touched vector, and it cannot return to zero during that scan. The next masked query clears those blocks even when its dictionary is smaller. The lanes vector never shrinks beneath previous touched indices.
* Shards stores one bit per rule in each of four words per 64-rule block. Slots invalidates stale indices by clearing entries and checking each stored key at lookup. Packed uses fewer pointer lookups per occurrence and a denser touched-block granularity. Shards needs fewer block reductions when outcomes are dense.
* Ordinary witnesses can internally request Goal::Ids for an all-veto joined group. The dedicated Goal::MaskedIds prevents misrouting these witnesses. The packed shortcut on borrowed views additionally requires a nonfolded, unremapped, guard-free, unit-threshold dictionary. Those conditions make an exact index hit conclusive for both scopes. A folded view borrowing uppercase ASCII would be insufficient for a raw spelling.

## Dense and sparse costs

Both original tables spend two native words per stored destination. When many rules share one fact, they restore a linked walk proportional to subscriber count on every approved occurrence. The ordinary implementation sets one bitmap bit per fact on the first occurrence and deduplicates all later notifications. The existing fanout check limits distinct targets on a pattern after sharing. It does not bound the number of rules that consume a single shared target.

For example, 1,024 rules alternating scopes and requiring a guarded common term plus a private tag can see 1,000 occurrences of the common term in 4,000 bytes. With no tags, there are zero winners. Two approved facts per occurrence each have 512 subscribers. Both linked layouts can perform 1,024,000 updates. A shared-page implementation uses two lists of 64 block words, with at most 128 first-time updates and 1,998 repeat rejections. This is a logical-work count. No timing was run.

I favor coalescing all uses of a fact in a 16-rule word and marking multiword facts once per query. A compact version can store a 64-bit payload and two checked 32-bit indices for block and next page, with a reserved terminal index and ordinary fallback when an index cannot fit. It keeps one direct page lookup, avoids per-hit bounds conversions between rule ID and lane, and uses 16 bytes per page on a 64-bit target. The two usize indices in the current pages prototype use 24 bytes per page. Singleton-heavy workloads pay the extra storage even with few matches. For a stronger memory reduction, a tagged singleton destination and a contiguous shared range require a more complex construction pass. I would test the simpler fixed page first.

## Differential

The source snapshot in packed-test is based on ef4d3fc53dd4e1bc3e6d092cc92f15d413b10e76. Its product diff matches the SHA-256 of main/packed.patch, 170219bb7e2e1b36dc86e3a96b2b134af7ac46178faffe99689fb901bdd38e6a. The companion shards patch SHA-256 starts b6aed35a901a3923.

Append packed-diff.rs to matcher_rs/tests/unit/compiler/input.rs in a private checkout with packed.patch applied. Touch matcher_rs/src/lib.rs before using a shared build cache. Run the following under the supported native toolchain.

```sh
taskset -c 0 cargo test --locked -p matcher_rs --lib packed_differential_and_thread_local_reuse -- --nocapture --test-threads=1
```

The test compares sorted ID output with the masks removed from the same compiled object, then with IDs from all positional proofs. It periodically checks the earliest position, boolean and arbitrary witness membership. It reuses a single thread, dirty output storage and changing dictionary sizes across queries. Batches of 12 rows are checked twice per dictionary. The generated cases exercise reverse registration with sparse IDs, rule boundaries around 16, 32, 64, 128, 256 and 512, mixed transforms, shared positive and veto facts, overlap, guards, exact and upper counts, aliases, expansions and late vetoes. Both comparison paths share scanner and compiler logic. These checks isolate the reduction and shortcut changes. They cannot independently certify every scanner or parser behavior.

The run in packed-diff.log passed 190 dictionaries, 28,124 source rows and 380 batches. All 171 supported dictionaries admitted masks. The remaining 19 use a four-positive rule. There were 25,141 nonempty masked requests and up to 513 matched IDs in one row. The 171 admitted plans include 95 JointFold, 38 remapped, 19 with scalar labels and 38 with counts. Of the admitted dictionaries 39 met the static presence-only, nonfolded and stable-key criteria for a potentially borrowed view. The packed run did not instrument the number of actual borrowed calls.
