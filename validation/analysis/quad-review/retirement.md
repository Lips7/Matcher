# Retirement before Quads verification

**A dedicated path for complete joined scans is worth testing.** Test a spelling's retirement bit before exact verification at each hash chain entry. Return the existing complete decision from the evidence callback so the scanner can mark its own bitmap after a real, accepted match. Keep the current packed comparison for every live entry. This can save work beyond either packed verifier, including the indirect call on a repeat. It also adds a test for each false candidate. Measure the tradeoff directly. This review made no source changes, builds or timings.

## Bounds on the opportunity

The offline model uses the 181 long documents and nine 32-rule dictionaries in candidates.tsv. It walks the whole normalized document and looks up every four-byte start surviving the pair masks. At each valid match it checks each owner in the appropriate scope, then retires the pattern only when all accept. This is the existing threshold-one rule. An independent substring walk gives the same 9,900 lexical matches and 5,936 repeats. On the observed adjacent scalars, checking the staged Rust word_edges.bin agrees with the previous Python character classification. Each row below counts work, without a speed prediction.

| Operation | Before | Avoided | Remaining |
|---|---:|---:|---:|
| Filtered candidate starts | 11,798 | 0 | 11,798 |
| Chain entries visited | 14,509 | 0 | 14,509 |
| Exact head comparisons | 14,509 | 7,373 | 7,136 |
| Full matches delivered by scanner | 9,900 | 5,936 | 3,964 |
| Failed comparisons | 4,609 | 1,437 | 3,172 |
| Original scalar byte pairs | 70,057 | 33,680 | 36,377 |
| Head-only suffix tests or packed final loads | 8,127 | 3,098 | 5,029 |
| Head-only suffix byte pairs | 12,654 | 4,479 | 8,175 |
| Two-ended middle tests | 194 | 82 | 112 |
| Two-ended middle byte pairs | 409 | 176 | 233 |
| Boundary checks | 1,886 | 0 | 1,886 |

Earlier retirement avoids 50.8% of the exact head comparisons, ranging from 35.7% to 64.7% by language. Of the 7,373 skips, 4,211 are four bytes, 2,954 are five to eight and 208 are longer. Replacing the callback's existing retirement probe with one inline probe per chain entry increases the number of probes by 4,609. Projecting source offsets, raw checks, guards, evidence updates and output costs remain unchanged. The current callback already skips these on retired hits. A fast packed head makes skipping four-byte verifications less valuable, but 5,936 calls and 3,098 suffix checks remain a concrete opportunity. A branch misprediction or a cache load can offset those savings.

Of the 11,798 candidate starts, 84 miss the hash table, 10,220 have one entry and 1,494 have several. At 5,533 starts the entire nonempty chain is retired. Of these, 5,291 are singletons. Another 799 starts mix live and retired entries. **210 mixed starts have an actual live match**, including 130 where a retired sibling also matches. Skipping on the first retired entry, the four-byte prefix, a shared fact or the SIMD bucket would be unsafe. A complete chain skip would require proving every member retired. It would save only 6,024 comparisons against 7,373 with per-ID checks and need extra chain state. No document retired every spelling.

Of 3,964 live matches, 3,141 retired the spelling, 328 reached only some owners on that occurrence, and 495 left every owner unsatisfied. There were 416 failed raw comparisons and 506 failed guard checks. These counts concern individual owners and can overlap. For 213 spelling/document pairs the first acceptable common occurrence came later than the first lexical match. Tracking all owners separately across occurrences would skip just six additional entries here. The current common-occurrence test keeps the proof simple.

## Safe scope

* The candidate optimization belongs in the existing RETIRE branch of query/position.rs::scan_folded, selected on a long source document with a complete scan. Use compiler/dispatch.rs::independent_starts on the actual projected view. A long projection with more than 128 spellings on this VBMI machine bypasses Quads. A shorter projected view may still admit up to 512 spellings. Check the constructor's global bound if choosing a fixed bitmap.
* Compiler/group.rs builds this plan only for independent expressions. In particular, a counted condition has one spelling, remapped raw rows do not participate, and the single deferred veto plan is excluded. A fixed spelling is visited in increasing start order, hence increasing end order. Source projection preserves both orders, allowing ties from expansions. Once accepted, its later threshold-one occurrences cannot improve its own earliest interval or completion. Other alternatives of that fact remain live to improve those minima. IDs and masks already have the accepted fact. A negative fact stays proved, but every other possible veto still needs a scan.
* A candidate can retire only after the complete exact or ASCII-folded byte comparison, source ownership check, each raw verification, each guard in its own scope, and each required evidence update. A rejection, deferred seam, partial expansion, or hash collision cannot mark it. A capitalized input may prove a transformed owner yet fail a raw one. An unguarded owner may accept while a guarded one waits for a whole word. In either case keep the spelling live. This also covers borrowed inputs whose ASCII case fold preserves offsets. The specialized remapped, projected prefix and early witness routines keep their existing behavior.
* Keep thresholds above one live for the first experiment. The existing complete condition is false if any owner is counted. The compiler proves per-spelling order for Quads counts, so a separate extension can allow retirement after every counted owner is satisfied in this view and each position proof has incorporated its accepted interval. A positive crossing result from record_position or count is sufficient on the crossing hit. False can mean either below threshold or already satisfied. With different thresholds on one spelling, simultaneous crossings are conservative and may never occur. To improve this, check the current epoch's actual saturation after updating each owner. An unchanged negative result alone cannot establish saturation. Outside this plan, a counted alternative seen later can still improve a start, so fact-level saturation cannot generally suppress another spelling. There are no counted owners in the nine model dictionaries.

## Implementation and fallback

1. Preserve the all-occurrence visit contract. Keep the ordinary scanner, early witnesses, frontier scans, batch evidence rows, position horizons, literal queries and non-Quads dispatch unchanged. For the long complete scan, select a separate retiring variant at the call site. A const-generic inner loop can share verification logic while eliminating bitmap work for other callers. Check binary size and assembly because duplicating a SIMD loop can change layout elsewhere.
2. Own a local zeroed [u64; 8] inside the specialized visit. This costs 64 bytes per invocation and covers every possible Quads ID. Use a checked ID index and retain the capacity invariant. An alternative for the sparse gate uses two words when the constructor or call site proves at most 128 patterns. Use a wider fallback on a shorter projection. Avoid adding per-dictionary bytes for this work.
3. Keep the density charge for every filtered start, including a retired spelling. Compute the same hash and follow each next link. An unset bit allows the normal packed verifier. On a true match invoke the callback and propagate any break. A callback returning ControlFlow<B, bool> can communicate whether the spelling is complete. Set its bit only on Continue(true). This keeps the mutable bitmap inside the scanner and avoids aliasing the callback's mutable Scratch. Use one retirement check on this path. The callback's growing bitmap is still needed for complete non-Quads walks.
4. A partial scalar tail checks the same bitmap. On excess density, resume the index at the first unvisited start rounded up to a UTF-8 boundary with the original early flag. Add back the byte offset, filter already retired IDs and continue marking newly completed IDs on the suffix. Each live spelling retains every hit in order, including overlapping ones. The compiler already chose a scanner with sufficient per-counter ordering. Do not reset the bitmap or thresholds at the handoff. Reset them at a new document or independent view.
5. The narrowest experiment can rely on the existing complete decision without changing threshold policy. Test both packed variants directly with and without early retirement, holding the worker configuration fixed. Include no-repetition and dense inputs that should see little saving, a long control using the block DFA and short/medium controls for incidental layout shifts. The estimated short and medium savings alone do not justify widening the gate.

| Hypothetical complete walk | Tested chain entries | Skips | Share |
|---|---:|---:|---:|
| 32 short | 1,464 | 32 | 2.2% |
| 32 medium | 5,283 | 724 | 13.7% |
| 256 short | 4,694 | 48 | 1.0% |
| 256 medium | 16,637 | 1,101 | 6.6% |

These counts include length-ineligible chain entries because a probe before verification would see them. One 256-rule medium walk reaches the density handoff. Only its initial Quads segment is counted. Long 256-rule inputs bypass this plan. The model does not simulate early-exit contracts. A real find or witness can finish before the modeled end.

## Checks and replay method

Use the same data, spelling extraction, pair masks, hash function, slot chains and threshold-one owner sets as candidates.py. For each word in a projected document, find every overlapping occurrence in order. Record the first projected byte start t at which all owners accept together, or infinity. For an independent-owner bound record the maximum of the first accepted start for each owner, again taking infinity for a missing one. Iterate every surviving candidate start p through the original density limit. Count a probe for every entry in that chain. An entry skips verification exactly when p > t. Strict inequality leaves the first qualifying hit live. Reuse verify and tail on skipped entries to price the savings. For every run without fallback, compare full-hit counts and skipped full-hit counts to the independent overlapping substring walk. A candidate whose prefix collides but whose tail fails still costs a probe.

For semantic tests compare against the ordinary all-hit walk with callback retirement, preserving every live submission and break. Include sibling words sharing four bytes, same-slot collisions, punctuation and high-bit flips, mixed case followed by a valid raw occurrence, raw and normalized guards, unequal thresholds, alternatives of different lengths, negative facts, repeated overlapping hits, expansion ties, non-boundary density cuts and scalar tails. Cross the 63/64, 127/128 and 511 bitmap indices when permitted. Reuse query scratch across rejected and accepted rows. Check the exact returned ID sets and first/all source ranges in single and batch contracts.
