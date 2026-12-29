# Short Quads experiment

`quads.patch` (SHA-256 prefix `e9718175a94e`) applies to `2467f682a37b7bf90074ee45bf42f5f7cd825271`. It is independent of `third/scalar.patch`. I ran no timings.

The scalar trial could activate on 4,558 short individual rows. All 24 ordinary rule dictionaries and 25 of 27 Western expression controls chose Quads and could never enter the scalar trial on this host. The cutoff for this independent path is 128 source bytes. Quads has no 64-byte split transition. The existing SIMD scanner, exact verification and dense continuation are unmodified.

* Select a complete uncounted Quads group at construction. Preserve direct-majority, anchor and counted plans. Raw-only groups keep their saturation tables. Stable raw subscribers in a folded group still verify exact case. Remapped spellings are excluded. ID calls retain local masks.
* Short range and ID queries bypass the general dispatcher when the source already has the correct byte coordinates and boundary classes. A non-ASCII normalization key returns to the ordinary engine before publishing evidence. A mandatory non-ASCII condition can still reject a wholly ASCII input.
* A thread-local cell is accessed on eligible calls. A mutable borrow, clear and finalization occur only when the first target has passed its spelling and boundary checks. Every threshold is one, so retained ranges and ID notifications are already complete. No hit array or continuation code is added. A shared helper performs the same target checks as the ordinary uncounted folded path. Witness dispatch is unchanged.
* The extra branch per approved target, code duplication across the three emitter types and a repeated input-key check on late unsupported edits can all cost time. The next control should acquire scratch eagerly in the same specialized dispatch. This separates initial dispatch from lazy borrowing. Keep a dense repeated spelling, a failed boundary and a text containing only uppercase raw impostors. Check the worker on a non-VBMI backend before interpreting coverage across architectures.

## Observable work

The diagnostic `quads-audit.rs` is separate from the patch. `quads-tests.log` passed the two direct tests, two existing scanner tests and the fixture diagnostic. In the table, postings count accepted subscribers after guard and raw verification. A zero-posting row avoids mutable scratch. Rows repeat across dictionaries.

| Panel | Admitted dictionaries | Admitted rows | No verified spelling | No approved posting | Approved postings |
|---|---:|---:|---:|---:|---:|
| Ordinary | 24 / 24 | 2,932 / 3,048 | 619 | 777 | 6,827 |
| Fresh | 6 / 9 | 724 / 1,143 | 275 | 297 | 1,700 |
| Confirm | 6 / 9 | 742 / 1,143 | 190 | 204 | 2,191 |
| Hold | 6 / 9 | 702 / 1,143 | 269 | 286 | 1,546 |
| Total | 42 / 51 | 5,100 / 6,477 | 1,353 | 1,564 | 12,264 |

All 18 mixed and mixed-small dictionaries in fresh, confirm and hold qualified. Seven raw logic dictionaries retained shared routes and two retained anchor plans. No activation occurred on the mixed-case, raw-control, support or natural panels of the scalar study. Each of the 5,100 eligible rows was compared against the ordinary position evaluator, which bypasses the short path. ID sets were checked against that evaluator's result IDs. Of these rows, 2,650 were between 64 and 127 bytes. The focused test additionally checks 1,134 combinations across raw-only, normalized-only and mixed scopes, including direct expected spelling/veto outcomes, a held scratch borrow on evidence-free rows, a width-changing Unicode edit, a dense overlap sequence and the 127/128 boundary. An ordinary evaluator comparison shares the fact and guard implementation with the candidate and cannot independently validate all their semantics.

## Replay

Apply the standalone patch. Run `cargo test --locked -p matcher_rs --lib quads -- --test-threads=1` for the four regular tests. To repeat the five-test run, set MATCHER_SCRATCH to the existing generated data root and temporarily append `quads-audit.rs` to `matcher_rs/tests/unit/query/short_quads.rs` before running the command with `--nocapture`. Restore the test file afterward. The raw diagnostic uses the headers inherited from the scalar trial. The field `ends` counts exact occurrences before subscriber checks here. `verifiedZero` counts rows with no valid subscriber. Only a host with matching backend capabilities and generated fixtures should be expected to have identical admission.
