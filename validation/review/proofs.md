# Independent review of batch expression proofs

I inspected c85ef090 through 3e2fc231 plus `main/proofs.patch` (SHA-256 prefix `79eefe585264`, matching `main/accept` at the start of review). I read existing paired samples and tests without running builds or timings. **No correctness or memory-safety blocker found. Keep stateful continuation. The direct positive proof horizon still merits a dense-input test.**

## Outstanding risks

1. **Positive proof horizon.** In `query/batch.rs:130–156`, delivery ignores the first crossing returned by `record_position`. In `query/position.rs:937–970`, the ordinary direct plan stops after every condition crossed and one maximum spelling width has elapsed. Try at least eight rows of `"abcdefghijklmnop".repeat(22)` with raw `ab&cd`, `ef&gh`, `ij&kl`, `mn&op`. All conditions cross at byte 16. The ordinary visitor stops at 18, while the proposed path can dispatch 176 hits for both position APIs. The existing prefix fixture pads with x, so it lacks this repeated work. Allow `RowEvidence::visit` to stop delivery, including the resumed tail, and reuse the direct-plan crossing count and horizon. A later alternative can improve the first position, so crossing alone cannot authorize stopping.
2. **Mandatory Unicode.** `joined_proofs` can immediately reject ASCII if `group.requires_non_ascii`. A dictionary with raw `a|b&猫e` and normalized `c|d&犬f` has four ASCII initials, yet both rules require Unicode. Compare eight rows of `"a".repeat(383)` with mixed rows including true matches. The original patch could dispatch 383 events per ASCII row. During review `main/accept` restored this rejection by routing these rows through the ordinary plan and added a regression test. The table below predates that fix. The length gate counts eight short rows before checking eligibility. All eight could require projection. Include all-fallback and mostly-fallback batches in controls.
3. **Shared-term tradeoff.** Excluding every saturation table fixes a severe regression but also excludes every real-snippet dictionary in `batch/challenge/packet/route.tsv`. A general alternative is to feed interleaved events to the existing ordinary proof consumers. For single-scope groups reuse `begin_group` and `saturated` for positions, plus `Seen` for presence-only IDs. Keep local ID masks. Never mark a mixed folded spelling as saturated before raw verification or on a failed guard. Vary hits below and above 24, fanout below and above 8 and document sizes around 64 and 384. Changes here should justify their extra branches on sparse workloads.

## Evidence

Fixture-weighted CPU changes from `main/results`, each against the base worker. The first two panels overlap the mixed corpus. These are separate A/B runs with reused A/A controls.

| Panel | Restart, aligned | Stateful, proofs |
|---|---:|---:|
| Mixed, medium | −0.40% | −11.18% |
| Lengths 96 through 320 | −4.10% | −26.80% |
| Small masks, IDs only | +34.36% | +3.08% |
| Real snippets with shared terms | −17.66% | +1.28% |
| Payment support | −10.04% | −1.66% |

The independent guarded challenge cost +191.26% CPU on repeated terms. Stateful proofs with exclusions cost +0.51%, with zero cells flagged higher. A length cap alone would discard gains such as −18.21% at 320 bytes. The mixed hold panel shows −26.44% short, −7.74% medium and +0.67% long. Separately, `unseen-batch-proofs` shows +2.40% for literal `batch_find` with 17 of 45 cells flagged higher, also +3.03% in `combined`. Those literal fixtures bypass expression replay. Confirm the scalar first-hit path independently before attributing the regression. I found no language or fixture key in the product selectors.

## Soundness

- Only a complete raw or folded group and an unfiltered full DFA can enter. ASCII-only edits preserve UTF-8 endpoints and boundary classes. Remapped aliases compare exact raw words. Stable raw spellings reject uppercase letters. Each nonempty proof starts a new epoch and clears its output type's scratch. Miss slots start empty. Ordinary fallback runs outside the scratch borrow.
- Each accepting state owns its complete suffix chain. The 24th retires its lane immediately, and continuation advances the same DFA from the next byte. The final ordered drain restores at least one maximum spelling minus one byte of history. Absolute offsets include any skipped ASCII prefix and fit in u16. The added crossing test exercises counts, suffixes and vetoes. Also exercise eight or more rows with case aliases and a late raw hit after 24 failed raw candidates.
- No new unsafe operation in replay. The existing cursor reads row offsets produced by its own immutable table. The SIMD normalization path checks all required features, loads only complete or padded vectors, and limits stores to actual edits. Valid UTF-8 separates continuation carries, scalar replacements and ASCII capitals. Scalar fallback rows retain accepting state depth for earliest-hit refinement. The 2 MiB ceiling covers transition cells alone.
