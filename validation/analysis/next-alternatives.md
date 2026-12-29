# Alternative query paths on df9e0c06

## A fused earliest-result checkpoint

The independent trial in `fused-fresh.patch` changes the joined expression scanner. The earlier `credit` experiment first probed 128 source bytes, ranked up to four owner records, checked unresolved terms and, if inconclusive, called the ordinary scan from the beginning. A sparse miss could pay for two projections and two scans of the prefix. This matters especially when the ordinary index has an inexpensive SIMD rejection path. Existing scratch already keeps the best interval, earliest completion, and first interval of an incomplete count. These are sufficient to decide whether the remaining scan is necessary.

The trial keeps the 1024-byte lower threshold and reserves one 128-byte window inside `scan_folded` for `Goal::First`. It shares the window boundary, spelling checks, guards, projection and count bookkeeping with witness and complete queries. The compiler attaches a secondary fact index and scope to eligible positive facts. The ordinary emitter owns ties, eliminating the extra candidate list, sort and rule-ID ranking. A temporary lookup uses the exact normalized or raw scope. The engine patch has 250 insertions and 6 deletions. It builds on the same target-independent sources as the current scanner.

### Why the early stop is safe

1. Every rule starts at a positive occurrence. The scan already defers the last source scalar of an incomplete window so the next linearly ordered scan can see its right neighbor. A deferred or crossing hit can reach back by at most one maximum key width in an identity view, or four source bytes per projected byte under nondeleting normalization. The existing overlap includes a further four bytes for the left neighbor. Its source restart offset is a conservative exclusive bound. With a wide pattern and a length-changing projection the bound can be zero.
2. Iterate active ranges and incomplete or complete count records. A fact can be the positive condition in one rule and a veto in another. Index all positive uses before the compiler permutes nominating conditions. A shared or unsupported positive lowers the bound. Ignore negative-only facts. Any single positive with its count met, or a supported conjunction with both terms present, gives an irrevocable completion. An already fired veto rules out its rule. Keep the earliest remaining uncertainty and lower the bound to the next unresolved start, including ties. Evidence starting after the best closed candidate cannot defeat it because every earlier positive has its own entry.
3. A winner strictly before every uncertainty and the window bound is final. If a single unresolved start competes, look up its remaining unguarded condition. For a repeat, find its first full-view occurrence then resume at the next byte, preserving overlaps and occurrences inside a shared expansion. Only publish an actual interval if this search settles the query. On failure with no guaranteed earlier winner, discard the result. The regular scanner retains its prefix evidence and consumes the suffix with the overlap, suppressing previously owned source ends. Source coordinates advance by the restart offset.
4. All closed rules tied at the winning start are evaluated by the ordinary emitter. An interval wholly after the bound cannot contribute an earlier anchor or improve an already closed end. If a separate search disproves a veto candidate before a competing closed winner, publish the real veto interval so the emitter excludes that candidate. Cases that cannot be resolved still execute the ordinary proof path. No change to the public ordering is intended.

### Why a local-only solver is too restrictive

The 1280-byte range panel illustrates the difference between existence and earliest match. I screened its simple rule families statically, treating even rules as raw and odd as normalized. I cut the source at 128 bytes, dropped its last scalar, translated with NORMALIZE.txt, tested the listed alternatives and adjacent Python word predicates, and counted the earliest two overlapping hits of each spelling. The screening bound retained a full maximum normalized spelling width in projected bytes. A late veto remained open. I required the smallest closed positive start to precede both the first open positive and the crossing bound. This approximation ignores compiler admission, fact sharing and Rust-specific boundary details. Actual fused counts below come from the compiled diagnostic checks. The panels overlap and are development data.

| Family | Rows | Any positive-only proof in prefix, estimate | Earliest proof without lookup, estimate | Fused early result, measured count |
|---|---:|---:|---:|---:|
| case24 | 229 | 189 | 58 | 130 |
| case512 | 229 | 207 | 27 | 97 |
| head128 | 163 | 82 | 4 | 79 |
| head2048 | 163 | 111 | 3 | 59 |
| tail128 | 163 | 4 | 0 | 11 |
| tail2048 | 163 | 21 | 1 | 35 |

Earlier incomplete conjunctions are a major obstacle. Enlarging the local-only screen from 128 to 384 bytes raised the estimated head128 and head2048 closure counts only to 15 and 9. A full scan of a single carefully selected remaining spelling is often justified. On sparse inputs its downside still dominates.

### Counterexamples and next test

The initial structural CPU comparisons against release were −42.10% on credit and −42.29% on fused. These are separate paired experiments. Sparse miss64 moved from +9.88% to +5.61% and late64 from +6.41% to +3.69%. Costs remained high when the speculative full search failed, including missing64 at +50.45%, blocked64 at +37.42%, and veto64 at +46.97% on fused. These are relative CPU means in the corresponding result files. Simultaneous host activity affected wall time. The 72 ordinary rule fixtures showed +0.20% CPU for find on fused. Only two find calls cleared each direction threshold.

A simple next control is to spend a secondary search only if `best < limit` after the prefix reduction. If a pending term is at or before that best start, either outcome of its search settles the query. This removes speculative full-view failures by construction. It sacrifices successful late conjunctions, repetitions and vetoes without an independent local winner. Measure the resulting loss explicitly on structural-other, head, and case before adopting the stronger requirement. An intermediate alternative permits a full search when the active prefix contained another independent positive even if it has not closed. This criterion can still suffer multiple incomplete counts and blocked vetoes. Avoid length or dictionary-size thresholds selected per language.

This integration has a cost of its own. It initializes ordinary scratch on successful early returns and disables the remapped direct scalar walk during the checkpoint. The latter matters for dictionaries whose ordinary index has no dense DFA. The first cut also changes the block size seen by the suffix scanner. Compare an unmodified fused build, a version declining the checkpoint when that direct scalar path is active, and an empty prefix callback that retains the split and its state. Keep the same controls for query contracts outside find. The method recycles the prefix projection and may still build a full exact projection for a secondary lookup. A failed normalized lookup then projects the overlapping suffix again. Reusing that full view would require preserving exact source-end ownership across the existing folded/borrowed paths.

### Validation and diagnostics

The private worktree is `../fused-try`. Production source is `fused-fresh.patch`, SHA-256 prefix 05a3393b75e5. The independent diagnostic snapshot `../fused-try/fused-diagnostic.patch` includes that source and temporary test-only instrumentation. Apply it alone on df9e0c06 to reproduce the checks. Use `FUSED_DATA` set to a scratch root containing `next/ranges/data/external` and `frontier/challenge/external`. Without it the external-data check is skipped. The command is `cargo test --locked -p matcher_rs --lib query::position::frontier::tests:: -- --test-threads=1 --nocapture`. See `../fused-try/fused-diagnostic.log`. The initial test generator for the new crossing cases used a backspace byte in place of a boundary escape and therefore failed its plan-admission assertion. The corrected generator uses Rust raw strings.

All eight checks passed, with no difference from the minimum (start, end, ID) of full results. These tests compare two query contracts sharing parsing, spellings and projections. They do not independently validate that shared preprocessing.

| Diagnostic | Rows | Prefix checks | Early results |
|---|---:|---:|---:|
| Generated long, 256 dictionaries including remapped spelling and guards | 16,384 | 16,320 | 4,828 |
| Crossings near the source cut, late guards, counts and vetoes | 17,280 | 17,280 | 8,821 |
| Range interpolation and both structural panels | 8,186 | 4,866 | 2,223 |

## Close independent raw vetoes before the next witness scan

The separate patch `closed-raw.patch` applies to df9e0c06 independently of the fused patch. It changes nine production lines in `query/evaluate.rs` and adds two focused tests. For a long remapped witness the joint scan can decline. The ordinary evaluator then visits the raw group and the normalized group separately. An unconditional positive can return from `Ids::notify` immediately. A veto-bearing raw rule may require the entire raw scan. Once that scan ends its veto is definitive, but the existing evaluator can still project and scan the normalized group before checking its pending nominations.

**Safety argument.** The `InputPlan::Remapped` constructor verifies exactly two original groups ordered NONE then NORMALIZE, with `joint_fold::<true>` excluding all other transforms. Each rule is wholly in one group. Fact sharing in `Layout::merge` includes the original scope. Neither a transformed positive nor a transformed veto can complete or invalidate a raw rule. On the witness path, examine completed raw nominations before entering the second group. A hit can return the original rule index directly. If none remain viable, resetting the ID scratch cannot discard a fact needed in the other group. The local-mask and local-anchor paths already self-resolve. Full ID and position queries are unchanged. A witness may now return a different valid ID when both views match. No ordering is promised by find_any.

The focused tests put a raw veto at the end, vary its exact case, use an overlapping normalized spelling that also requires a second term, verify the complete ID set, and require the internal break on the raw-only winner. A separate DELETE companion test places the veto only in the compacted view. That case must retain the earlier rule's pending evidence. I checked patch applicability alone and jointly with fused and delegated execution to the integration run.

This strategy adds a nomination walk on misses. In a dictionary with many incomplete raw nominations followed by a very cheap normalized match, the old path could skip that walk. Profile separate raw-veto success, late veto failure, normalized-only success, no match and early raw positive controls. Verify that remapping is active and that the witness actually visits both ordinary scopes on baseline. The prior unstable-spelling experiment in `continuum/unstable/packaged/README.md` recorded a +183% long head512 is_match case with merged scanning, shorter initial windows and several other changes. Keeping independent scopes for early raw witnesses preserves the cheap existing path.

## Integrated range comparison

The integration runs in `results/*-credit.txt` and `results/*-fused.txt` favor testing the integrated solver further. These are independent comparisons against the release binary. Changes include binary layout and any co-integrated patches. The difference between the two percentages is not a direct paired comparison. No new benchmark was run for this review.

| Find panel | Cases | Credit CPU | Fused CPU | Credit increases | Fused increases |
|---|---:|---:|---:|---:|---:|
| ranges | 330 | −17.75% | −20.15% | 36 | 17 |
| ranges tail128 subset | 40 | +11.54% | +4.65% | 18 | 11 |
| natural-cjk-first | 54 | −4.52% | −9.97% | 12 | 2 |
| natural-other-first | 90 | −9.22% | −11.41% | 2 | 3 |
| novel-s-first | 36 | −18.68% | −18.69% | 0 | 0 |
| novel-hold-s-first | 63 | −24.39% | −25.02% | 0 | 0 |
| rules-eval-first | 72 | +1.24% | −0.02% | 3 | 3 |
| structural-other | 64 | −71.60% | −72.25% | 14 | 8 |

The residual sparse penalties are concentrated. Every repeatable increase on ranges under fused is in a tail family. The next useful comparison should distinguish the cost of a checkpoint with zero active positives from the extra cost of a failed full lookup. Observe the latter immediately before the full-view search and distinguish whether a second positive or a closed contender exists. Run counters separately from timing workers.
