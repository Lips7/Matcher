# Reusing the first normalization key

**Keep reusekey and the exclude version of the earlier probe.** I reviewed results/full/reusekey.patch and the two ordering trials on e74570a. The combined offset.patch also includes the key compiler assertion and keeps the actual pipeline in the position evaluator. I found no blocking correctness problem. This is a source review and a recalculation from worker data. I ran no builds or timing workers.

## Correctness

* **Eligibility.** The index builder requires a pure NORMALIZE pipeline, the generated ASCII lowercase and output invariants, and a DFA whose literals contain no ASCII uppercase. A joint plan separately establishes the stability of every raw term. Binding a DELETE companion cannot satisfy the all-NORMALIZE rule metadata requirement. The joint builder does not request such a companion. The assertion in the binding closure is a useful safeguard because this flag now selects a specific transform directly.
* **First key.** The mask tracks non-ASCII input keys even when the replacement is entirely ASCII. The initial SIMD skip checks every possible lead it passes. In the word walk only a byte starting with two high bits set can survive. Valid UTF-8 makes it a scalar start, including when the scalar ends in the next word. Multiple leads send the whole word through the ordinary iterator. Rounding up a continuation byte skips only a scalar checked in the preceding word. The scalar tail returns the first matching index. Both return paths produce a suffix of the original slice. Taking its length difference therefore yields the absolute byte offset, even after the vector and word skips. Boolean callers can use is_some unchanged.
* **Projection.** A prefix with no such key can be lowercased in place after copying. Its byte width and every scalar boundary remain intact. The suffix passed to projected_edits includes the first key. NORMALIZE has no neighbor-dependent separators. The cleared output and span buffers start append_edits with output length equal to source_offset. The first width change installs an identity span from byte zero, including the entire earlier prefix. Subsequent source offsets are relative to the suffix plus that one base. Equal-byte-width expansion to several scalars also leaves identity mode. A match wholly inside the expansion still maps to its original scalar. The ordinary materialized view and this path therefore use the same endpoint convention.
* **Guards and windows.** Without a key, the borrowed view still relies on the DFA to fold ASCII. ASCII case preserves the word class on both sides of a hit. The raw subscriber check rejects uppercase in borrowed text, and owned text uses exact equality against the original slice. This also rejects raw hits introduced by expansions. Projection is local to each growing window. The deferred final scalar, overlap and end ownership remain valid. Vetoes, counts and nominations are unchanged.
* **Other views.** For ordinary positions the fast path is limited to inputs at or below the 32 KiB cache limit without a selected shared projection stage. Tiles only activate above that limit. A shared mask on at most 64 bytes may make NORMALIZE inactive, in which case the exact key check can also return a borrowed view. A selected folded view is always Full, so the deferred range resolver is unused. Keeping group.pipeline in offset.patch is clearer than the placeholder NONE in the original prototype. Joint views already own a separate projection. Neither path adds a second persistent buffer.

The updated scalar mask test checks the exact suffix at word and vector boundaries. The projection test checks every projected scalar's original range against ordinary normalization, including expansion, contraction, late keys and buffer reuse. Existing joint-scope tests cover guarded raw spelling and thresholds. I would keep these tests with the implementation. One optional simplification is to share a small internal helper for the preliminary ASCII test and suffix lookup with only_ascii_case_changes.

## Why keep the earlier probe too?

For a NORMALIZE group, a stream index reaching this point in first_literal already declined because the entire text is ASCII. Skipping a speculative probe then preserves the ordinary search. For other groups the 64-byte prefix can settle a result before scanning the entire source for a key. The existing 4–16 KiB size interval, UTF-8 rounding, competing start bound and full fallback after an inconclusive prefix remain in place. This preserves the old treatment of misses below 4 KiB. It also avoids the added whole-input ASCII test for the stream route.

I used the common delivery baseline, each panel's matched A/A control and native_report medians over paired log ratios. The percentages below cover single queries. The first three rows of the second table use separate controls per trial.

| Reusekey versus delivery | Cells | CPU | Elapsed | Lower / higher |
| --- | ---: | ---: | ---: | ---: |
| hold-reusekey | 108 | −8.70% | −8.91% | 23 / 0 |
| fresh-reusekey | 108 | −3.79% | −3.99% | 24 / 0 |
| confirm-reusekey | 108 | −3.82% | −3.38% | 18 / 0 |
| unseen | 96 | −7.50% | −7.87% | 34 / 0 |

| Single find versus delivery | Cells | Order CPU | Exclude CPU |
| --- | ---: | ---: | ---: |
| hold-order, long | 3 | −13.78% | −26.35% |
| arch-order, all | 54 | +0.64% | −5.68% |
| arch-order, English long top words | 1 | +19.8% | +0.7% |
| unseen-first | 24 | −1.35% | −11.58% |

Exclude also changed 39 built-in find controls by −0.82% with no repeated increases. On unseen-first, long normalized top-word, midrank and infrequent find changed by −24.37%, −14.20% and −11.50%. The 24 batch_find cells changed by −10.82%. The four new language panels have few independent dictionaries. Some medium inputs also got faster despite falling below the changed probe interval. Layout and host effects can contribute. Use the combined binary for any release figure. The separate improvements overlap, and the original three extra languages are now part of development.

## Final gate on 5cb2380 through 1f3b42c

**Keep both literal extensions and consolidate after final verification.** I compared the engine diff with architect/key-ids.patch, traced call sites and recomputed the direct comparisons. I ran no build or benchmark. I see no remaining general optimization with stronger supporting measurements this cycle.

### Does the ID path earn its size?

Yes. A folded dictionary has already searched the source for the first non-ASCII key. Previously a subsequent transformation could start again at the first ASCII uppercase and check for a later Unicode change. The new ID path copies and lowercases the verified prefix, then uses the same scalar edits as the position path. It holds one text string and needs no spans. A probe can still fail to settle all IDs. The full fallback then scans from byte zero, preserving crossing matches and deduplicating the prefix's postings.

I read each unchanged-worker control and trial with the same native_report plan, checked the ordered fixtures against architect/*.txt and recomputed paired log medians. To check whether a few languages carry the result I averaged the CPU log costs within language and then equally over 13 languages. The last column repeats that calculation 13 times, omitting one language each time.

| External normalized dictionaries | Cells | CPU by cell | Elapsed by cell | CPU by language | Omit one language, CPU range |
| --- | ---: | ---: | ---: | ---: | ---: |
| find | 87 | −9.73% | −9.58% | −10.44% | −11.35% to −9.53% |
| match_ids_into | 87 | −5.32% | −5.27% | −5.68% | −6.13% to −5.04% |
| batch_find | 66 | −12.90% | −12.96% | −13.68% | −14.84% to −12.59% |
| batch_match_ids | 66 | −7.73% | −7.58% | −8.00% | −8.59% to −7.64% |

The single ID reduction is 11.29% on long and 3.16% on medium inputs. It is 7.05% on infrequent and 5.99% on midrank dictionaries. Short IDs cost 1.22% more. The 21 short cases have no corresponding main batch sample. The three late languages have only the most frequent band. These are sensitivity checks on related data. The experiment measures both extensions in one binary. A separate ID-only ablation could isolate code layout effects.

On 39 built-in single ID controls CPU rose 1.61%. The longer spot runs confirmed +6.22% on matrix/normalize-short-hit and +3.25% on corpus-holdout/zh-short-normalize. The former has a single term and the latter includes terms lacking any ASCII letter. Neither can enter the new folded ID emitter. The French short ID increase did not repeat. The Dutch long frequent dictionary contains only ASCII terms. Thirteen of 15 rows have non-ASCII text and can use a stream for find, which bypasses the changed fallback. The two ASCII rows could pay for an extra scratch borrow on find. I cannot attribute the +8.74% single or +10.16% batch find increase to this borrow from the panel alone. Dutch IDs were within drift on both. Keep these costs visible and avoid another selector.

### Safety and coverage

* In query/mod.rs, append_match_ids borrows LITERAL_BITS around all_literals. There is no enclosing SCRATCH borrow. Only the folded case with an actual key borrows SCRATCH for IDs. scan_patterns invokes internal posting and bitmap updates. The view is recycled before returning either ControlFlow result. The prefix and full attempts have separate lifetimes. A residual matcher runs only after both borrows have ended.
* The full first-position fallback now borrows SCRATCH even on a key-free folded input. Earlier prefix calls have returned before this point. visit_first_literal never reenters the evaluator. A competing find runs after the first matcher returns. The ordinary position evaluator calls visit_first_literal directly with its own projection. In query/batch.rs the serial fallback calls precede the interleaved bitmap borrow. The batch-wide scratch borrow applies only to general witness queries. I found no route to a nested RefCell borrow.
* A folded plan requires four distinct ASCII starts and an ASCII letter in every term. This excludes the compiler's optimization for wholly non-ASCII normalization barriers. The index cannot be a single literal, and a pure NORMALIZE mapping has no separator or deletion context. Omitting search_pipeline in the folded branch therefore preserves its decisions. The suffix includes the first key, advances the cursor to the end of each source scalar and copies the tail once. Replacement::append retains the padded-pool and spare-capacity checks. Existing buffer recycling still bounds retained capacity.
* The expanded projection test checks the flat output separately from the mapped output, including no key, equal-byte expansion and reuse. The mixed-word compiler test checks IDs against independent single matchers. The normalized prefix test checks crossings around 64 bytes, 4 KiB and 16 KiB, and compares IDs against positions. The shared-subscriber test covers expansion and alternative deduplication. A useful additional integration test would alternate long and short documents on one thread, with a mixed folded dictionary large enough to exclude Shift, a prefix proving some IDs and a remaining match spanning that cut. Compare single and batch IDs and earliest positions to independent single-rule results. The structural checks and existing coverage leave no known correctness blocker.

### Remaining options

The unshared literal witness fallbacks in query/literals/witness.rs can still classify before applying a view. A common helper might also reuse the key there. The direct key-ids experiment has no witness cells. Frequent positives can stop in the existing 64-byte probe, streams already have a separate path, and shared views have different reuse costs. The regular baseline's midrank and infrequent dictionaries are also raw literals in several panels, whereas the architect trial uses normalized dictionaries. Their cell names alone cannot support a cross-panel comparison. I would revisit only with a measured witness-specific trial covering ordinary misses, early positives, shared views and short controls. The earlier counter, tiled and batch alternatives still have the tradeoffs documented in END.md. The next priority is exact-revision QA, full-panel comparisons against the original start and longer repeats of increases.
