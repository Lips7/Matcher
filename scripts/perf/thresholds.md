# Choosing one scan and counting shared facts

The engine baseline is 19377597. For replication, use the same version
of `matcher_rs/benches/suite/evidence.rs` on both sides, the pinned
evidence inputs and the profile bench build from DESIGN.md. The commit
8e6ad1c3 adds the first five fixtures without changing the engine.
Use the later benchmark file for the four additional controls.

## Why two changes

A minimum of three occurrences already allowed a joint scan in the
rotated 26-word vocabulary. An upper bound of two introduces a veto
on occurrence three. That extra subscriber could force two scans even
though two other terms in the same scope already shared one fact.
For a one-scan ablation, apply only the change to compiler/input.rs.

On development inputs, use `one-upper,some-range,all-range` with the
seven document groups below. With just that planner change, per-document
CPU for single IDs fell 44.7%, 24.8% and 27.5% for short, medium and long
texts respectively. English prose with one upper bound still rose about
8% at medium length. A full scan can now deliver each counted fact into
packed proof words, so a threshold crossing needs no subscriber walk.
Range queries can share the scan decision without using the packed proof.

The first counter trial never retired a spelling. On development
`en-long-one-triple` its simulated instructions per document increased
from 204,657 to 245,587. Retiring a spelling only after exact delivery
and all its counts are complete brought this down to 163,025.
A separate two-bit encoding for thresholds two and three improved
short triple queries but charged existing double and mixed queries
extra work and could not express arbitrary intervals. Keep the smaller
two-occurrence path intact.

## Protocol

Run the two binary orders, alternating ABBA and BAAB inside each run.
The first command below shows one order. Swap binaries, change the
output path and repeat. Use three pairs at 4 ms for the planner-only,
unchanged and additional control panels. The extended control panel
uses the development partition. All comparisons verify result signatures.

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" ids.tsv \
  --pairs 4 --blocks 4 --ms 5 --cpu 2 \
  evidence-holdout/{bank-short,zh-short,bank-medium,zh-medium,en-medium,en-long,zh-long}-{one-triple,raw-triple,last-triple,one-upper,some-range,all-range}/{match_ids_into,batch_match_ids}
```

Orient each ratio candidate over baseline. For each cell use the
geometric mean across orders and weight by the geometric mean of
baseline CPU ns per document. Report each length separately. This
assigns equal document frequency to the cells in each row. The
distribution is experimental. Counted conditions often fail to reach
three on a short command. These cells mostly measure the cost of
checking the rest of a dictionary when one term needs a counter.

## Controls and remaining questions

The `wide-65` and `wide-128` dictionaries need no counters. Testing for
a counter table inside the scalar callback raised simulated instructions
on Chinese short queries from 661 and 669 to 699 and 706. Selecting the
callback outside the scan reduced those to 669 and 678. On Chinese
paragraphs the 65-rule cost moved from 3,807 to 3,915 to 3,819.
Use the same Callgrind protocol as in [fanout](fanout.md) with
`evidence/zh-{short,medium}-wide-{65,128}/match_ids_into`.

The four controls use the same seven document groups with
`{range-33,range-129,alternatives,bounded}` and
`{match_ids_into,batch_match_ids,find_all_into,is_match}`.
The two range dictionaries use a private counted term per rule
and one shared condition. They exceed the packed counter capacity.
On short messages and paragraphs single IDs improved in both orders.
Long English and Chinese documents cost 4–30% more for single IDs.
Boolean cost fell across all three lengths. Check the full scan
strategy independently of the early witness before increasing capacity.

In the alternatives control three facts share the same spelling.
Banking paragraphs took about 20% more CPU for Boolean queries with
the joined plan. Simulated instructions rose from 4,142 to 5,091.
Short banking queries and Chinese paragraphs took fewer instructions.
Check whether preserving an independent raw proof can help without
penalizing conjunctions that seldom settle on the raw view.
