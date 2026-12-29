# Fact-indexed masks for complete joined ID scans

Apply fact.patch to ef4d3fc5. The separate fact-tests.patch contains regression tests using only in-tree data. The private checkout is fact-try. No release or timing runs were performed here.

One bit names a rule in the global rules array. Finalized fact numbers already encode scope, alternatives, guards and thresholds. A single fact can advance several different positive lanes and veto other rules. The first three lanes initially mark unused positive slots of existing rules. Only used bits can ever match. Repetition is idempotent. Every accepted veto remains effective until the end.

The plan compiles only for complete JointFold or Combined groups with at most 64 rules, three required conditions per rule and usable fact tables. It accepts guarded, counted and no-veto dictionaries. The new goal is requested only by all(). It keeps ordinary nomination behavior for witnesses, including those internally converted to Goal::Ids. All three joined acceptance points feed the mask after their existing spelling, boundary and count checks. Raw aliases retain their original approval checks. Batch planning, local RuleMasks and the ordinary Ids evaluator are unchanged.

The prototype adds 32 bytes per compiled fact for eligible plans, a pointer in Facts and four words in Scratch. The dynamic dispatch still pays for the ordinary span callback and source mapping before applying a mask. An ID-only fast path is possible for presence_only, !ascii_folded, non-remapped groups with a borrowed view. If the fast path bypasses spelling checks it must require all four conditions. On expanding transforms with transformed-only subscribers and no resume cut, skipping source mapping for the ID goal is a distinct follow-up.

fact-test.log records the original 289 unit tests. fact-diff.log records two added tests of guarded and counted facts, aliases, shared positives and vetoes, long documents and bit capacity. fact-scale.rs is a separate local fixture check appended temporarily to matcher_rs/tests/unit/query/evaluate.rs.

fact-scale.log confirms agreement for all 776 active 8- or 48-rule documents in the scale corpus. The other 32 fixtures have 128 rules and took the capacity fallback as expected. fact-borrow.patch is an alternative complete patch on the same base. fact-borrow-add.patch contains only the delta from fact.patch. Its short exact ID path also passed all 776 comparisons and the four evaluator unit tests (fact-borrow.log). The private worktree has been restored to fact.patch plus fact-tests.patch.

Archived scale-ids CPU medians from fourth/runs indicate a small gain for the initial fact-only variant (−1.76% overall, −6.03% moderate). The alternative bits.patch variant shows −10.71% overall. On ur-1536-moderate the gains are −3.01% and −50.81%, respectively. The additional fact-borrow variant isolates the benefit of ID-only scans for the subset of exact keys without requiring another spelling-order map. Check full release results before making a choice.

Clippy passed with warnings denied on the initial fact.patch (fact-lint.log).
