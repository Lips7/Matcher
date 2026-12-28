# Batch experiments and rejected designs

The integrated revision comparisons live in [measurements](../measurements).
This directory is the exploratory record. Some runs shared a VM with builds,
many had only one pair of processes, and several summaries use rounded
per-block ratios. Use the raw worker clocks when available. Do not pool these
screens with the final comparison. The patches are independent alternatives
or snapshots of work in progress. They are not a patch series.

## Search

[Scanner screens](scan/README.md) cover projection, stepping two positions
at a time, live-state copies, short rows and several ways to outline the
drain. Outlining improved dense early hits but lost on English dictionaries
and full-output queries. [Later trials](scan/long-notes.md) recover the
parallelism of one document once the inter-document lanes run dry.

[Filter trials](filter/REVIEW.md) cover unconditional routing, sparse
sampling, shared prefixes, uneven lengths and bursts. The first versions
lost on early hits, ordered queries or samples that misrepresented the rest
of the batch. The shipped selector is restricted to the two exhaustive
contracts. It can change which complete scanner runs. It cannot rule out a
match by itself. Bench-only diagnostics in these patches stay out of the
production compiler.

## Output

[Materialization trials](output/README.md) cover capacities, one-rule
projection, eligibility and scratch. The direct audit checked 535,680 rows
and 11,904 single-rule dictionaries. A single literal ID can be projected
from existence. General threshold and guard rules keep their full semantics.
Comparisons of packed and flat results in combined/ change the result
representation. They helped diagnose allocation costs. The new Rust caller
buffers preserve the familiar nested row shape.

[Bitmap trials](output/bitmap-readme.md) isolated a bad inference from fewer
promotions. Keeping a lane in bitmap mode after its dense row hurt later
sparse rows. The repeated sparse diagnostic cost about 14–16% more in the
matched out-of-line comparison. The candidate retains storage and starts
each document inline. See the reversal between 851c1f4 and 950558c.

## Integrated alternatives

In combined/, buffers and solo-rows cover materialization. The earlier
tail, joint, staged, lean, spill, independent, retail, prefix, early, unify,
compact, prepare and sticky snapshots explore how the changes compose.
Use the parent blob IDs in each patch to identify compatible source.
The 72e4772 tree already contains the row-buffer and single-rule changes.
Some local helpers refer to the original temporary worktree paths. Their
archived outputs can be inspected without rerunning those helpers.

Late experiments start at 51b2476 with the external benchmark kit on both
sides. The reference for the inline, boolean and dispatch results is that
first candidate. Each used two fresh process pairs with four 7 ms blocks.
The common panels have 90 external and 90 synthetic short cells. The extra
coverage file has 230 cells including uneven tails, or 70 for boolean-risks.
See [sensitivity.txt](../sensitivity.txt) for the exact summaries.

* inlining.patch forces the scanner into its caller. Synthetic short
  booleans cost 3.77% less CPU. On the external data find cost 4.38% more
  and match_ids cost 3.69% more.
* boolean.patch bypasses ID resolution in the source. Synthetic short
  booleans moved by only −0.13%. An optimizing compiler may already remove
  unused work.
* dispatch.patch inlines just the boolean variant. Its synthetic short
  boolean gain of 1.36% did not repeat on the external set (+1.15%).
* adaptive.patch removes a hard maximum pattern width. The first
  implementation allowed the probe to consume half the suffix. The final
  bounded.patch uses the existing DFA split predicate on what remains
  after the probe. This avoids multiplying a large overlap for very
  little work and needs fewer lines than the fixed cap.

## Testing the width boundary

This diagnostic tests a specific risk raised in independent review. It has
no weight in the main population. Each input has sixteen rows. Between one
and three trailing rows contain 8 KiB. The remaining rows contain 41 bytes.
A dictionary of 32 or 512 rules has one 32, 64, 65 or 128 byte outlier.
The two contracts are existence and any ID. The files width-aa, width-ab,
width-new and width-bounded all use the master engine on side A. Their B
sides are the master engine, 51b2476, adaptive and 0b44ee5 respectively.

The fixed cap removed the old two-long-row interleave even when a long
pattern prevented restarting the new scanner. In the 65/128-byte two-tail
subset, CPU cost increased 93.46% against master in the first candidate.
The final candidate reduced cost 33.62% on the same subset. The 48 cells
together showed 44 repeatable improvements and zero repeatable losses.
A very long pattern with too little remaining text can still force a serial
drain. No claim about the prevalence of this input shape follows from this
test.
