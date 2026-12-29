# Fused and ordered first-match review

**Recommendation.** I found no correctness blocker in fused, prove or ordered. I favor the independent, sorted candidate approach in ordered. It retains prove's lower-bound ordering while removing the dependency on projected offsets surviving a prefix extension. Fused is appealing when many incomplete owners require coordinated scan progress. It changes a shared scanner and reaches fewer early exits in several broader panels.

I verified that `next/fused-fresh.patch` matches the production diff from df9e0c06 in `main/fused` (SHA-256 prefix 05a3393b). I also reviewed `main/prove` and the later `main/ordered` production diff d700affc. No builds, benchmarks or source edits.

## Fused correctness

- The checkpoint only runs for First on a complete joint or remapped dictionary with non-erasing normalization. It defers *all* hits ending at the final source scalar, including separate offsets of an expansion. On resume, relative ends through `input.len() - skip - 1` were already delivered. The overlapping suffix retains one maximum spelling plus a left neighbor, allowing four source bytes per normalized byte when offsets differ. Adding `skip` to `source_base` restores absolute ranges. Retired patterns require every subscriber to pass in its own scope at threshold one. Counted patterns stay live.
- A completed positive without a veto is stable. A partial count still supplies a possible earlier start. The exclusive bound is the minimum of the suffix restart offset, any unsupported positive start and the second open start. Equal open starts force fallback. The single earlier open candidate may be resolved by an exact lookup. The ordinary emitter compares all completed ties. In a separate finite model I checked 20,736 ordered sets of four facts with three start positions and four states (closed, unresolved, open success, open failure). All 7,606 accepted cases covered every open tie at or before the winner. This models the selector only.
- Positive use is determined independently of whether a fact was first posted by a negative term. Fact IDs include scope, spelling alternatives, guards and threshold. The secondary inherits its rule's exact scope. If a pending veto hits and another closed proof permits an early exit, publishing the veto fact before emission is essential. It suppresses the otherwise false result and permits positive subscribers of that same fact. If a lookup fails to settle the prefix, no speculative range or count has been committed. Full repetition lookup starts the second search one byte after the first start, preserving overlap.
- Suggested tests with padding to 1,024 bytes or more. Raw ID 0 `\bcat\b~end`, normalized ID 1 `\bcat\b`, raw ID 2 `end` on `cat` plus 124 periods and `end` should return ID 1. Uppercase `END` should return ID 0. Replace the normalized rule with `f{2,}` and omit ID 2. On `cat` plus 122 periods followed by `ﬃ` and then `end`, expect ID 1 at 125..128 after continuation.

## Ordered applicability

The new single-group branch requires all rules, no companion or merge, an exact transform match for every rule, a NONE or NORMALIZE pipeline, and complete evidence targets. This excludes reduced dictionaries, simplified rules from other pipelines, compact companions, literal-only indexes and local-anchor plans lacking targets. An eligible direct-majority group retains complete targets even if it has local anchors. Shared facts involving negative and positive subscribers obey the same positive-owner logic as joined groups.

Reopening the first occurrence for repeats in the full exact view is safe because it is a single unguarded spelling. A borrowed prefix may retain ignored edits such as ™ that move byte offsets in a full normalized projection. Keeping source endpoints only avoids this hazard. A completion can only increase its retained end, so the sorted (start, end, ID) break is safe. Existing `ordered-oracle.log` reports no differences over 49,152 rows in the joint, raw and normalized variants. The pure variants had zero normalization barriers, so keep dedicated non-ASCII barrier tests.

The broader plan precedes cheaper existing shortcuts. Raw `x{2,}` on 1,024 x characters previously settled in two visits. Ordered inspects 128 prefix hits and performs two further lookups. A raw direct-majority dictionary such as `x`, `y`, `z&k` can also settle on the first byte. Consider leaving raw single-spelling and direct-majority groups on their original paths. The extra starts table then also disappears for those groups.

## Archived measurements

CPU cost changes from the common on-release worker in `next/results` follow. These are panel comparisons, not measurements against df9e0c06 alone.

| Panel | prove | fused |
|---|---:|---:|
| ranges | −44.65% | −20.15% |
| natural-other-first | −34.10% | −11.41% |
| natural-cjk-first | −17.57% | −9.97% |
| cooccur | −26.02% | −15.34% |
| structural | −50.95% | −42.29% |
| structural-other | −54.29% | −72.25% |

Prove still costs 86.97% more on blocked64 and 50.10% more on missing64. The four-owner limit bounds repeated searches but does not eliminate speculative misses. The ordered separate panel saved 72.67% CPU over 92 fixtures, with 63 screened lower and none higher. This supports extending to eligible one-group dictionaries.
