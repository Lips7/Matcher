# Position evidence window on 4c093421

**Recommendation.** Try `window-all.patch` as the complete candidate. No correctness blocker surfaced in `../main/settled.patch`. Its generation offset removes a dependent payload read on stale lookups and its specialized first write avoids constructing and merging a sentinel proof. There is no new query dispatch, no extra per-fact allocation and just two extra usize fields in each thread's scratch. The complete candidate removes one internal drain operation and consolidates all invalidation in clear. Keep the combined change if its broad repeat measures hold. The first-write change alone has weak evidence.

## Invariants

- An active ID has index base + row. A retired ID has an offset below base. Unused slots are usize::MAX. The only insertions follow failed lookups, always append, and publish the offset after the push. No swap, truncate or independent deletion can invalidate this argument. A future API that reorders entries would need to update each affected slot.
- Let L = isize::MAX. Every window starts with base < L. A Vec of (usize, T) cannot use the zero-sized allocation exception, even for zero-sized T, so len ≤ L. Then base + len ≤ 2L − 1 < usize::MAX. This covers active offsets, the addition during clear and the last insert before a reset. For a stale offset, wrapping subtraction produces a value greater than L. Subtracting base from the sentinel also exceeds L. Both are rejected by the row-length check. The u32 external rule IDs never index the slots directly. The id + 1 resize is the same precondition as before, using compiler-generated indices. The new reset clears the index length and retains capacity. Future growth fills every newly accessible gap with usize::MAX. A 32-bit thread can reach reset after about 2.15 billion cumulative entries, and regrowth can charge initialization up to its next high key.
- Every former Bounds write used the default pair of maximal coordinates and the maximal completion, followed by independent minima. Storing the first accepted endpoints directly gives the same values. Real source byte ends are bounded by a str length and cannot equal the old usize::MAX sentinel. The membership bit from record therefore matches the previous first-crossing test. A repeated fact still improves the anchor and earliest completion independently, including across views. The horizon decrements only on a first crossing. Count thresholds still use SegmentPosition and are not pooled across views.
- Single-document visit_proofs and batch rows clear ranges before collecting. Counted scans and anchors clear positions before use. Binary witnesses and early veto exits that leave scratch populated do not allow that state to reach another position query. Aliased prefix and suffix scans share one intended count window. Temporary field borrows stay inside the thread-local mutable scratch borrow.

## Drains and simplification

The original settled patch advances the full window before creating Vec::drain(..). A normal early drop discards the remainder, so a partially consumed drain does not expose unread slots. Rust documents unspecified removal for a forgotten Vec::Drain. Current implementations truncate to the prefix at creation, but code should not depend on the resulting length after an explicit forget. The only production drain is a full internal loop in finish_positions, inaccessible to external callers. The original transition test clears immediately after consuming one entry and misses stale aliasing on immediate reuse.

The new implementation reads positions by shared reference. Mutating ranges at the same time is permitted because the two fields are disjoint. The iterator expires before the following positions.clear(). There are no callbacks or early returns in the transfer loop, and the continue for an unmet count still reaches clear. Both value types are ordinary data without drop handlers. An allocation panic while publishing a range would bypass that final clear. The next production scan explicitly clears its count table before collecting, and no public consumer observes a partially transferred result. No new unsafe or leak assumptions enter this implementation.

## Evidence and tests

Reading existing sixth/trials measurements with native_report yielded these CPU changes. The new iterator version has not been measured here.

| Candidate and cells | Geometric | One document per cell | Replay | Down / up beyond A/A |
|---|---:|---:|---:|---:|
| settled, 798 single | −1.40% | −2.34% | −2.59% | 6 / 1 |
| settled, 272 batch | −1.01% | −0.46% | −0.45% | 5 / 2 |
| settled, 280 large single | −2.24% | −2.78% | −3.13% | 3 / 0 |
| settled, 128 scale single | +0.07% | +0.26% | +0.03% | 1 / 1 |
| seed, 798 single | −0.19% | +0.45% | +0.19% | 1 / 6 |

The limited individual-cell agreement and neutral small dictionaries warrant a final integrated check for layout effects. The simple implementation is defensible given real work removed across dictionary families. Additional selectors or plan state would be hard to justify.

The complete patch updates tests/unit/query/slots.rs for stale row reuse, resetting after signed-boundary crossings, independent anchor/completion minima, and expiring below-threshold counts on view changes. `settled-review.patch` is a separate test-only alternative **only for the original settled implementation**, checking partial drains. Do not stack it on window-all. Existing unit coverage also exercises raw expression scratch reuse across proofs, counts and vetoes, plus transformed ties. Rustfmt, whitespace and cached applicability checks passed on the isolated sixth/settled-test worktree. No build, test or timed process ran in this review.
