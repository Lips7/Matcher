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

## Holdout against 19377597

Use 59ce8f24 with the command above. Pin both orders to the same
otherwise idle CPU. In each order the median of the reported cell
wall/CPU p90 ratios was 1.00. Discard an earlier trial whose reverse
order had a median of 2.67. Invert each wall throughput ratio to get
wall time per document before weighting. The entries are percent
changes for CPU / wall time. Negative means cheaper.

| Document size | Single IDs | Batch IDs | All positions | Boolean |
|---|---:|---:|---:|---:|
| Short | −36.7 / −37.0 | −48.7 / −48.9 | −61.4 / −61.6 | −33.3 / −33.4 |
| Medium | −54.4 / −54.4 | −54.8 / −54.8 | −42.4 / −42.9 | −19.4 / −19.4 |
| Long | −46.3 / −46.5 | −46.5 / −46.6 | −28.0 / −28.2 | −10.2 / −10.3 |

The ID panel has 42 cells per API, six structures per document
group. Positions and Boolean use the three upper-bound structures
only, with three pairs at 5 ms. Their comparison used the same
planner change before splitting the scalar ID callback. They do
not execute that callback. These gains apply to these counted
dictionaries. On 28 single-ID controls crossing 65 and 128 rules
in both orders (14 distinct cells), the two cost-weighted changes
were +1.3% and −0.1% respectively.

## Raw witness counterexamples

Relative to 59ce8f24, test three changes to the witness branch of
`joined_proofs` separately. Keep the existing early-witness check.
Measure both evidence partitions with single `is_match` on
`{bank-short,bank-medium,zh-short,zh-medium,en-medium}-{alternatives,links,one-count,mixed,mostly}`.
Use three pairs of four 5 ms blocks. For the two raw-first trials
use four pairs and just the two banking groups for the first trial.

* Always trying the tagged proof first increased weighted CPU 7.5%.
  It already ran for the remapped banking dictionary.
* Let an independent raw index compete even with remapped spellings
  past the first witness window. Banking paragraphs with alternatives
  improved 11–17% in the two orders. Conjunctions with vetoes cost
  36–38% more and one double condition cost 50–57% more.
* Require the local raw masks to have a single positive condition
  for every rule as well. This preserved the gain on the alternatives
  workload. The ordinary conjunctions barely changed. Yet the raw
  rules alone can prove 51 of 52 development paragraphs here. A
  query plan cannot assume that distribution.

For two sparse transfer checks use five pairs of four 7 ms blocks
and the last variant on `bank-medium-alternatives`. Supply a separate
benchmark data root. In both partitions replace bank.txt first with
the English prose split on whitespace into lines of ten words, then
with banking lines excluding the case-sensitive substrings card,
payment and account. Retain the normal five-line grouping. CPU time
increased 95.6% on prose and 66.3% on the filtered banking requests.
Keep the combined proof. A useful future design would reuse the first
pass on a miss instead of speculating on raw success.

## Thresholds reached at different occurrences

A complete scan can retire a spelling after all its subscribers have
enough evidence. The previous check asked whether every threshold was
crossed on this occurrence. For a term with bounds 2 through 4, the
lower bound crosses on occurrence 2 and the veto crosses on occurrence
5. Requiring both events on the same occurrence kept delivering every
subsequent hit. Count and interval state already record completion.

A new hit must still update the earliest interval and report its
crossing to the frontier before retiring the spelling. A longer
alternative with an earlier start can finish later. It has its own
spelling ID. The test `settled_counts_leave_longer_alternatives_live`
also checks a late veto reversing the first result.

For an isolated ID trial against 59ce8f24, change only the complete
ID check inside the projected scan. Use both partitions, four pairs
of four 5 ms blocks and the two range sizes on the five medium and
long groups. Cost-weighted long single and batch CPU fell 30.0% and
32.0%. Medium changes were within 1%. The four development single-ID
Callgrind checks give these instructions per document.

| Input | 19377597 | 59ce8f24 | Prior crossings accepted |
|---|---:|---:|---:|
| en-long-range-33 | 357763 | 378548 | 226871 |
| en-long-range-129 | 360179 | 385368 | 233710 |
| zh-long-range-33 | 266403 | 333611 | 301237 |
| zh-long-range-129 | 315532 | 336268 | 303930 |

The final trial also checks the scalar prefix and position counters.
Compare with 19377597 using the same evidence harness for each binary,
both partitions and three pairs of four 5 ms blocks. Run
`{range-33,range-129}/{match_ids_into,batch_match_ids,find_all_into}`
on the seven document groups above. All 84 signatures matched in both
orders. Across both dictionary sizes CPU / wall time changed by
−19.2% / −19.1% for single IDs, −18.7% / −19.0% for batch IDs and
−32.8% / −33.1% for all positions. Chinese long documents with 33
rules still cost 14–20% more wall time for single IDs. This dictionary
requires 66 counters. Check the cost of indexing counters independently
of the 64-bit pending word before expanding the plan.

## Larger counter lists

An isolated trial against 8cb9d101 replaced the pending word with
per-spelling lists of distinct byte-sized slots, moved raw scope to
the counter record and tracked up to 256 counts on the stack. Each
occurrence increments a counter if below its limit. The spelling can
retire on an exact hit after all its counters saturate.

Use the seven development groups with
`{one-triple,all-range,range-33}/{match_ids_into,batch_match_ids}`,
three pairs of four 5 ms blocks in both orders. Single IDs improved
4.0% weighted by baseline cost. Short single and batch CPU increased
13.8% and 10.5% respectively. On Chinese long range-33, instructions
per single document changed from 301,577 to 301,924. On English long
range-33 they fell from 227,868 to 179,937. Merely raising the counter
limit does not address the cost of edits requiring source projection.
Keep the pending word.

## Can complete IDs avoid projection by splitting the scan?

The range-33 counter trial did not address the cost of constructing
source coordinates. On the same Chinese documents, profile the
`match_ids_into` worker for 25 passes using Callgrind. In 8cb9d101 the
joined scan spends instructions appending edit spans and translating
hits back to source offsets. With 19377597 the two expression groups
scan independently and can normalize into a plain string.

Run both evidence partitions against 8cb9d101 with three pairs,
four blocks and 5 ms slots. Use single IDs for
`{zh-long,zh-sparse,en-long}-{links,mixed,one-count,one-triple,range-33,range-129,wide-65,wide-128}`.
Separate the original groups with the existing group search loop,
including local masks, independent anchors and final ID nominations.

* The first trial selected separate groups on combined inputs of at
  least 384 bytes failing the ASCII-case-only check. Chinese technical
  range-33 gained about 15% CPU, but technical links rose from 112,286
  to 195,221 instructions. A punctuation edit can be irrelevant to the
  dictionary. Letting the scalar proof run first avoids the second scan.
* The second trial kept tagged and dense proofs first. It tried separate
  groups after both failed, only with packed fact tables and inputs at
  least 4,096 bytes long. Test the same command again with mixed text.
  In each partition zip the eight English prose lines with the eight
  Chinese technical articles, English first, separated by one space.
  Use the resulting lines as both long inputs. Keep links, one-count,
  one-triple, range-33, range-129 and wide-65. With the English vocabulary
  links cost 50–63% more CPU and one-count cost 99–106% more in the two
  orders and partitions. Neither split is suitable for general use.

Next evaluate a single scan that tracks which projected bytes came
from edits. An unguarded, normalization-stable raw spelling only needs
to know whether it intersects an edited span. Verify nonempty
replacements, expansions, ASCII folds, overlapping aliases and late
vetoes. Use the mixed input above to check transfer. Keep coordinates
for guards, remapped raw spellings and position contracts.

See [the edit bitmap trial and separator proof](separators.md) for the follow-up.

## Trying early retirement on joint folded witnesses

Against 33508f17, try the existing tagged mask for unguarded folded
groups that have at least one rule without a veto. Check source
alignment first and limit the trial to the existing witness probe
window. Process exact spelling, counts and scope using Proof::aligned.
Only a proved rule with no veto can terminate the search early. At
exhaustion return all proved rules. This trial precedes the separate
raw witness path.

Use the [paired procedure](shared-alternatives.md), three worker pairs
of four 5 ms blocks in both orders, both partitions, CPU weights with
replay disabled. Run one source per vCPU.

```bash
mixed=(evidence{,-holdout}/{bank-short,bank-medium,en-medium,zh-medium}-{mixed,mostly,reverse-mostly,disjoint-mostly,small-pair,reverse-pair,links,one-count}/{is_match,find_any,batch_is_match,batch_find_any})
```

All 256 selectors agreed on results. The first six shapes reached
the new proof for the English sources. Chinese medium, links and
one-count are controls. For each source pool the four 26-rule mixed
and mostly shapes, 32 selectors per row.

| Source | CPU | Wall |
| --- | ---: | ---: |
| Banking short | -21.33% | -21.41% |
| Banking paragraphs | +9.04% | +9.14% |
| English paragraphs | +44.37% | +44.58% |
| Chinese paragraphs | +1.65% | +1.67% |

All 32 banking short selectors used less CPU in both orders. All 32
English paragraph selectors used more. On English paragraphs the
two-rule small-pair saved 43.71% CPU but reverse-pair cost 232.31%
more. The latter increased holdout is_match instructions by 283.80%.
For mixed the instruction changes were -3.79% on banking short,
+57.21% on banking paragraphs and +97.81% on English paragraphs.
Keep the existing joint witness dispatch.

### Short inputs with swapped vocabularies

Repeat is_match and find_any with six shapes (omit links and one-count),
three pairs of four 6 ms blocks per order. Hold the vocabulary fixed
by using bank-short for banking terms or en-long for prose terms.
Use separate data roots for banking rows and English prose broken into
eight-word lines. The cost-weighted CPU / wall changes were:

| Documents | Banking terms | Prose terms |
| --- | ---: | ---: |
| Banking requests | -27.0% / -27.0% | -28.0% / -28.1% |
| Eight-word prose | -28.8% / -29.0% | -34.9% / -34.9% |

On banking requests with prose terms, mixed rose 4.5% / 4.4% with
all four selectors slower in both orders. Test a single witness window
before extending this strategy to general inputs.

### Restricting early tagged witnesses to one window

Start from 6e19f815 and use the same folded proof for inputs up to
WITNESS_PREFIX (128 bytes). Keep the existing dispatch for guarded
masks and larger inputs. Repeat the 256-case panel and the 96-case
short vocabulary swap. All result signatures agreed.

The four 26-rule shapes on banking short improved 12.84% CPU and
12.90% wall with 32 of 32 selectors faster in both orders. The two
small shapes improved 34.24% / 34.27% with 16 of 16 faster. The
26-rule shapes changed -0.39%, +0.30% and -0.02% CPU on banking,
English and Chinese paragraphs respectively.

| Documents | Banking terms CPU / wall | Prose terms CPU / wall |
| --- | ---: | ---: |
| Banking requests | -19.7% / -19.8% | -24.7% / -24.7% |
| Eight-word prose | -23.5% / -23.5% | -31.3% / -31.4% |

The mix hides increased work on misses. For banking terms on
eight-word prose, mixed, mostly and reverse-mostly cost 2.5%, 3.8%
and 3.2% more CPU. All twelve selectors agreed on the increase in
both orders. Their holdout is_match instruction counts rose 1.77%,
2.41% and 2.27%. The disjoint-mostly count fell 41.03%. With prose
terms on the same short inputs, mostly fell 21.88% but mixed rose
5.73%. Keep the short input and vocabulary swap as independent
checks of any further witness change.

Repeat against 92236daa, which drops the normalized start filter.
Banking short still saved 13.18% CPU on the four core dictionaries
and 33.55% on the pair shapes. The 600-selector check raised Chinese
medium expression CPU / wall by 9.64% / 8.90%.

To separate row length from term frequency, join whitespace-separated
tokens from bank.txt and en-long.txt separately in each partition with
one space. Cut non-overlapping 96, 128 and 129 byte slices, dropping
incomplete slices and invalid UTF-8. Feed each set to both bank-short
and en-long, preserving their respective dictionaries. These artificial
rows can cross document or word boundaries. Run both witness APIs on
mixed, mostly, reverse-mostly, disjoint-mostly, small-pair and
reverse-pair in both orders with three pairs and four 5 ms blocks.

At 128 bytes the prose vocabulary on prose cost 61.5% / 60.3% more
CPU / wall on mixed, 12.3% / 12.3% on mostly, 36.9% / 36.9% on
reverse-mostly and 15.2% / 15.1% on disjoint-mostly. Both partitions
and both APIs regressed in both orders for every one of these shapes.
Small-pair saved 44.6% / 44.8%. At 96 bytes mixed still cost 72.6% /
73.2% more. At 129 bytes the original dispatch ran and the four
corpus and vocabulary combinations were within 0.5% CPU. Reject the
window shortcut. Length alone does not predict the cost of repeated
folded hits.
