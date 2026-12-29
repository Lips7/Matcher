# Independent checks of the other search changes

I read the normalization guard and bounded SIMD evidence patches against 17cd04b. The following checks are code review observations.

The normalized alias table looks up replacements in a snapshot of the original labels. Each accepted scalar that can participate in a hit therefore contributes exactly the same byte width as its key. An expansion containing only unindexed scalars can reset the walk without hiding a hit. An expansion containing an indexed scalar triggers replay. The nonempty replacement gate in compiler/input.rs matters for the normalized boundary check, because only one neighboring source scalar is inspected on each side.

A late fallback may leave threshold-one bounds in scratch.ranges. These were already verified in source and transformed scope, including the actual right neighbor. Replaying a genuine hit leaves the minimum unchanged. Counted positions must be discarded before replay, and the fallback's positions.clear and begin_terms reset them. A useful additional challenge combines an earlier guarded hit, incomplete count, a late relevant expansion and a subsequent veto. Reuse the worker for a second document with no matches.

The SIMD proof filter clears bit five before assessing the pair tables. A wrong ASCII punctuation alias or UTF-8 continuation can only survive to full verification. Its fallback restarts on a character boundary at the first unvisited start. A continuation there cannot begin a match, so rounding upward is correct. Prefix order preserves per-spelling counts and threshold-one minima. Counted alternatives sharing a counter still need the explicit compiler restriction. For positional evidence, retain the guard disabling the old end-ordered early stop on this scanner.
