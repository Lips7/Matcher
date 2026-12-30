# Position checks at the nominating fact

Start from `b986e22d`. The archived nominee24 experiment in
[the language review](language-review.md) stored checks on ID posting
lists. A position query often needs two further lookups after one
condition nominates a rule. The old experiment only covered up to one.
For example, the `links` rotation always has two requirements and a veto.

## Alternatives

Build each executable with `cargo build --locked -p matcher_rs --profile bench --bench profile`.
Use the same data and toolchain. Measure each executable against the
starting binary. Report CPU time changes using `native_report.read` and
`cost_mix(replay=False)` within each result contract and document size.
Negative values mean less time. The paragraph column includes banking,
Chinese and English. Each measurement includes both evidence partitions.

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" "$out" \
  --pairs 4 --blocks 4 --ms 6 --cpu 2 \
  evidence{,-holdout}/{bank-short,bank-medium,zh-short,zh-medium,en-medium,en-long}-{links,mostly,mixed}/{find,find_all_into}
```

| Prototype | Paragraphs, all positions | All lengths, all positions | All lengths, first position |
|---|---:|---:|---:|
| One loop over requirements and vetoes after the first fact | −1.3% | +0.9% | −0.9% |
| Read the next rule offset only after all requirements pass | −0.9% | −0.1% | +0.2% |
| Break fanout ties with the longest minimum spelling | −2.0% | −0.1% | −0.5% |
| Index bounds directly by fact with an epoch and active list | −2.8% | −1.2% | −1.7% |
| Per-rule remaining checks with machine-sized indices | −3.7% | −1.4% | −0.3% |
| Per-rule checks plus output ID with 32-bit indices | −3.0% | −1.6% | +0.6% |
| Per-fact checks for a unique nominee, initial version | −8.0% | −1.8% | −1.3% |

The two per-rule versions still require a dependent load for the
nominee index. The per-fact version skips that dependency. On compiled
dictionaries it trades 16 bytes per interned fact on this 64-bit build
for less work on each query. A fact without a nomination can still
provide evidence for another fact's candidate. A fact nominating
several rules retains its full posting list. Any threshold or word
boundary has already been checked before the fact enters the range set.

Do not read small changes as precise estimates. Some builds ran alongside
timing. Recheck medium `find_all_into` and `match_ids_into` in reverse order
on CPU 3. On CPU 1, check both `varied` partitions with
`{ascii,han,mixed}-compound-{32,2048}` and
`matrix/shared-anchor-{hit,late-veto,dense}` for both APIs. Anchor plans
can bypass the position emitter. Shared nominations are also covered by
explicit span tests in `matcher_rs/tests/unit/query/evaluate.rs`.

## Final checks

For the selected implementation, share the interval calculation between
the direct and general paths. A conjunction takes the latest required
completion. Alternative views of one fact take the earliest completion.
In either case, keep the entire interval supplying the earliest start.

Callgrind simulated instructions per development document for
`find_all_into`, rounded to the nearest instruction. Collect only
`*Paired*Profiler*query*` on the `--paired` runner, subtract one pass
from five passes and divide by four times the document count. Check
the digest and units before subtraction.

| Paragraphs | Links | Mixed | Mostly direct |
|---|---:|---:|---:|
| Banking | 7,821 → 7,587 | 7,452 → 7,320 | 11,097 → 10,954 |
| Chinese | 6,433 → 6,278 | 6,154 → 6,088 | 10,375 → 10,304 |
| English | 18,671 → 17,942 | 20,862 → 20,451 | 21,066 → 20,741 |

For a second document mix use the
[Universal Dependencies recipe](language-review.md#independent-document-check)
with English-EWT / en_ewt and Chinese-GSDSimp / zh_gsdsimp for dev,
English-GUM / en_gum and Chinese-PUD / zh_pud for holdout. In each
partition also put the English sentences, one per line, in `bank.txt`
to measure a sparse dictionary. Keep the same evidence rotations and
vocabularies. This changes documents, not rule distributions. The two
varied suites separately change dictionaries.

The selected version compiles directly from the finished nomination
heads and links. The initial 72-cell comparison above gives −6.1%
paragraph CPU for all positions, −2.5% across all lengths and −0.2%
across all lengths for the first position. The reverse medium run put
the baseline 4.8% above the candidate on all positions and 1.1% below
on IDs. Both the 32- and 2,048-rule controls showed no aggregate ID
penalty.

A second implementation built identical position descriptors through
the nomination iterator. On the isolated Chinese medium links ID control
it cost about 30% more CPU in both orders. The direct builder instead cost
+2.5% development and +1.6% holdout on CPU 2, six pairs of four blocks
at 10 ms. Reversing the binaries gave −3.0% and −1.6% for the baseline.
All versions executed 3,524.1 simulated instructions per development
document. The ID scanner had the same instruction sequence apart from
relocations and different placement in the binaries. This does not
establish the cause of the timing difference.

### Final single and batch comparison

Compare `b986e22d` and `d952d95d` with the same command, changing the
two APIs to `{find_all_into,batch_find_all}`. Use 5 pairs of 4 blocks at
8 ms on CPU 2 with the pinned documents, then 4 pairs of 4 blocks at
6 ms on CPU 3 with the second mix. No builds ran during this check.
Results are CPU cost changes for all positions. The two mixes use the
same dictionaries, so the second banking row measures sparse English
sentences against the banking vocabulary. Long documents dominate the
all-length cost weighted result.

| Documents | Pinned single | Pinned batch | Second single | Second batch |
|---|---:|---:|---:|---:|
| Banking short | −1.3% | −1.4% | −3.7% | −0.2% |
| Banking paragraphs | −3.9% | −1.4% | −0.9% | −1.1% |
| Chinese short | +0.5% | 0.0% | +0.7% | +2.4% |
| Chinese paragraphs | −0.6% | −0.2% | −1.2% | −1.1% |
| English paragraphs | −8.0% | −5.7% | −2.7% | −2.9% |
| English long | −1.3% | −0.6% | −1.1% | +0.3% |
| Paragraphs combined | −6.0% | −3.8% | −2.0% | −2.1% |
| All lengths | −2.1% | −1.1% | −1.3% | −0.1% |

The benefit concentrates in paragraph position queries. First-position
queries and sparse short inputs remain less conclusive. Next measure
work before the final candidate loop. In particular, count how often
position scans update a fact after both its start and its end are final.
Keep counted terms and cross-view proofs separate from threshold-one
terms in a single ordered view.

## Shared position visitor

Baseline `bbc77cbf`, visitor `0f3de640`. One untimed development pass through `find_all_into`
counted first writes to threshold-one bounds and subsequent writes that
improved neither endpoint. In en-medium-links 10,145 of 16,008 writes
were redundant. Of 8,222 pattern occurrences, a 64-bit delivered set
could skip 5,151. In en-medium-mixed 8,294 of 12,951 writes were
redundant. Counted conditions received another 972 occurrences before
saturation and 358 after. A full-length scan already retired 7,990 of
8,222 occurrences in en-long-links. In zh-short-links only 6 of 222
bound updates repeated. This argues for saving projection work as well
as delivery work.

Instrument `Bounds::add` before mutation by comparing both endpoints,
and `SegmentPosition::record` by comparing the old count with its target.
Count ordered spelling hits once before subscriber dispatch. Count a
possible skip only after a previous occurrence passed every subscriber.
Keep one word per document and ignore ordinals from 64 onwards.

The aligned visitor combines raw verification, guards, count delivery
and position recording. Stable scalar labels belong to the dictionary
so counted and guarded rules can avoid projection as well. An extra
scalar trie can now be built even when masks are unavailable. This
increases construction cost and retained memory, including the BMP
label table. No target-specific intrinsics changed.

Callgrind Ir per document, rounded, on development positions. Send
`5\n0\n` and `1\n0\n` to separate runs of the profile executable with
`evidence/<fixture> find_all_into --paired`. Verify the proof and units.
Divide the difference of instruction summaries by four times the units.

| Fixture | Baseline | Shared visitor, mask labels only | Shared dictionary labels |
|---|---:|---:|---:|
| bank-medium-links | 7587 | 6431 | 6431 |
| bank-medium-mostly | 10954 | 10955 | 10955 |
| bank-medium-mixed | 7320 | 6250 | 6250 |
| zh-medium-links | 6278 | 4759 | 4750 |
| zh-medium-mostly | 10304 | 10304 | 10305 |
| zh-medium-mixed | 6088 | 6095 | 4589 |
| en-medium-links | 17942 | 13135 | 13135 |
| en-medium-mostly | 20741 | 20742 | 20742 |
| en-medium-mixed | 20451 | 12705 | 12705 |
| en-long-links | 205506 | 205509 | 205508 |
| en-long-mostly | 315252 | 315254 | 315251 |
| en-long-mixed | 208028 | 208033 | 208031 |

The earlier version with scalar labels only in the mask plan saved almost
nothing on counted Chinese paragraphs. Moving labels to dictionary scope
removed a quarter of those instructions. On English mixed paragraphs
the main saving comes from sharing the aligned visitor. The long paths
and mostly-direct controls saw very little change.

As a separate batch trial, change 64 rows with 24 accepting ends each
to 32 rows with 48 ends each. Keep the same stack budget. Compare on
both partitions of `{bank-short,bank-medium,zh-short,zh-medium,en-medium}-{links,mixed,normalized-links}`
with 4 pairs, 4 blocks and 6 ms. On the intermediate mask-only version,
English paragraphs improved 9.4% for batch positions and 12.3% for
batch first. Banking and Chinese short positions cost 2.5% and 2.7%
more. Chinese short and medium batch IDs rose 8.2% and 17.5%.
Keep the row count. An overflow policy should shorten serial tails on dense
rows without reducing parallelism for the rest of the tile.

### Native costs of the shared visitor

Use the same baseline, pinned inputs and UD data construction as above,
with both partitions and the original dictionaries. For UD use CPU 3,
4 pairs at 6 ms and only the two full-position methods. Use the following
pinned command. Some compiler and test jobs ran concurrently. Values
are percent CPU / wall change per document within each row, including
both partitions and all three rotations.

```bash
python3 scripts/perf/native_pair.py "$base" "$visitor" "$out" \
  --pairs 5 --blocks 4 --ms 8 --cpu 3 \
  evidence{,-holdout}/{bank-short,bank-medium,zh-short,zh-medium,en-medium,en-long}-{links,mixed,mostly}/{find_all_into,batch_find_all,find}
```

| Documents | All positions | First | Batch positions | UD positions | UD batch positions |
|---|---:|---:|---:|---:|---:|
| bank-short | -8.6 / -6.4 | -3.4 / -3.9 | +1.0 / +3.6 | -7.4 / -7.5 | -1.9 / -2.1 |
| bank-medium | -10.8 / -10.9 | -5.6 / -6.0 | -2.7 / -4.4 | -2.2 / -2.2 | -1.5 / -1.4 |
| zh-short | -36.5 / -36.9 | -33.9 / -34.6 | -35.9 / -38.2 | -25.8 / -25.8 | -22.7 / -22.6 |
| zh-medium | -15.9 / -16.0 | -14.3 / -14.3 | -15.0 / -14.9 | +0.7 / +0.5 | -0.4 / -0.4 |
| en-medium | -22.1 / -22.1 | -13.1 / -13.1 | -17.0 / -17.0 | -11.7 / -11.8 | -7.4 / -7.4 |
| en-long | -0.2 / -1.1 | +1.2 / +1.2 | -0.2 / -0.2 | -3.1 / -3.2 | -0.5 / -0.7 |

### Controls and placement

An additional 96 cells included `varied{,-holdout}/{ascii,han,mixed}-compound-{32,2048}/{find_all_into,is_match,match_ids_into}`
and `evidence{,-holdout}/{bank-short,zh-short,zh-medium,en-medium,en-long}-{links,mixed}/{is_match,match_ids_into,batch_match_ids}`.
Use 4 pairs, 4 blocks, 6 ms on CPU 1. Varied positions were +0.1% CPU,
IDs −1.6% and Boolean +6.2%. English paragraph batch IDs rose 9.4%.
Chinese short and medium IDs improved 41.0% and 11.6% but Boolean
queries rose 7.6% and 12.7%. Investigate the largest upward move
separately before attributing it to extra evidence work.

Run `native_layout.py` on the visitor with the symbol substring
`Rows>::walk::<true, core::option::Option<u64>`. Compare each of the four
outputs with the same unpadded baseline for
`evidence{,-holdout}/zh-{short,medium}-links/{is_match,match_ids_into}`
on CPU 2 with 4 pairs of 4 blocks at 6 ms. The byte identity check
failed. Inspecting the four 758-byte functions with `symbol_info` and
`objdump -d` found one differing byte at offset 0x4e in the displacement
of a RIP-relative load-address instruction. All four resolve to 0x23002.
The relink moves other functions too.

| Padding bytes | Entry mod 64 | Short Boolean | Medium Boolean | Medium IDs |
|---:|---:|---:|---:|---:|
| 0 | 16 | +13.2% | +26.7% | +26.0% |
| 16 | 32 | −0.2% | −1.6% | +2.7% |
| 32 | 48 | +1.0% | −5.3% | −2.2% |
| 48 | 0 | +3.4% | −3.4% | −3.1% |

On development Chinese medium links, Boolean Ir per document moved
from 3,645 to 3,642. The default binary really did slow down here,
but the sign changed with placement. Leave code padding out of the
engine. Neither this control nor the position results explain every
variation in unrelated APIs.

## One normalized dictionary with aligned ASCII folding

Compare 5148b969 with the same aligned position collector previously
used by the two-scope joint scanner. The opportunity is a single
expression group where the scanner already accepts ASCII case pairs,
and every possible change preserves the source coordinates and guards.
Keep direct proofs, literal queries, projection after width changes,
anchor plans, large block scans and raw deferred vetoes on their existing
paths. An ordinary raw expression already borrows the source. Moving
that path could lose early termination and saturation for repeated hits.

Use paired orders with three process pairs per order, four blocks and
5 ms. The last shape below is a joint control. Inputs are held-out
documents with the same dictionaries as the development partition.

```bash
cells=(evidence-holdout/{bank-short,bank-medium,en-medium,en-long,zh-short,zh-medium}-{normalized-one-triple,normalized-counted-edges,normalized-mixed-edges,normalized-links,normalized-mostly,links}/{find,find_all_into})
```

The table shows rounded instructions per document for find_all_into,
using the five-pass minus one-pass procedure. Check result signatures
before subtraction. No extra dictionary or per-query table is required.

| Source | One triple | Counted edges | Links | Mostly | Joint control |
| --- | --- | --- | --- | --- | --- |
| bank-short | 2060 to 1515 | 2247 to 1744 | 2058 to 1512 | 2017 to 1471 | 1678 to 1675 |
| bank-medium | 6662 to 5799 | 7840 to 7168 | 6657 to 5788 | 6443 to 5574 | 6490 to 6495 |
| en-medium | 14587 to 12096 | 21830 to 20275 | 14400 to 11908 | 13470 to 10978 | 13194 to 13199 |
| en-long | 239287 to 239317 | 459056 to 459084 | 230212 to 230241 | 228652 to 228682 | 210618 to 210646 |
| zh-medium | 4472 to 4472 | 4910 to 4910 | 4449 to 4449 | 4348 to 4348 | 4732 to 4757 |

First place the shortcut next to the independent scalar label path.
Changes below are CPU / wall percent, normalized shapes only, equal
document frequency per cell. Negative means a cost reduction.

| Source | find | find_all_into |
| --- | --- | --- |
| bank-short | -21.4/-22.6 | -26.9/-27.1 |
| bank-medium | -12.8/-13.0 | -13.6/-13.5 |
| en-medium | -20.4/-20.5 | -19.3/-19.2 |
| en-long | -2.2/-2.3 | -2.2/-2.3 |
| zh-short | -3.9/-4.1 | +3.5/+4.4 |
| zh-medium | +4.2/+6.0 | +7.7/+7.9 |

Including the joint control, the 72 cells gave -3.7/-3.8% for find
and -3.3/-3.4% for find_all_into. On 40 development cells with the
five normalized shapes and bank-short, en-medium, zh-short, zh-medium,
find_all_into CPU changed -29.4%, -20.5%, +1.5% and +6.4%. A 36-cell
holdout run with normalized-one-triple, normalized-counted-edges and
normalized-links on the six sources changed batch_find by -1.2/-2.5%
and batch_find_all by -4.2/-4.8%. The batch result includes a +7.6%
CPU change for zh-medium batch_find_all. Existing row scans bypass
the new scalar path when eligible.

The Chinese position control uses scalar labels. Its instruction count
stayed within one per document on the four normalized shapes above,
yet the paragraph timing regression appeared in both partitions.
Try moving dispatch to the start of view preparation. This leaves
scalar label selection untouched and keeps a single call to visit_views.

With the second placement, the same 72-cell comparison gave -3.7/-4.2%
for find and -2.4/-1.1% for find_all_into. On zh-medium normalized
shapes the changes were +7.0/+6.4% and +7.2/+6.7%. Moving the check
did not resolve the regression. The extra call into view preparation
added about 41 instructions per document for the four normalized
bank-short shapes. Keep the first placement. Both partitions show
a substantial gain on English short messages and paragraphs, while
the Chinese paragraph cost remains a limitation relative to 5148b969.
The measured work does not explain the timing difference. Revisit
this control when changing the scalar scanner. Avoid language-specific
routing or changing an algorithm on the basis of timing alone.

Directly compare d72d3652 to ac9928f6 on the 48 position cells in
[independent counts](independent-counts.md) (one-triple, all-range,
counted-edges and mixed-edges). This measures both changes together.
Short, medium and long find CPU / wall changed -38.3/-38.4%,
-14.3/-14.3% and -0.8/-0.4%. For find_all_into these were
-44.1/-44.1%, -15.5/-15.7% and -1.2/-0.5%. Across all documents,
find changed -1.6/-1.3% and find_all_into -2.1/-1.5%. The long
Chinese control rose 6.0/6.1% for find and 1.6/1.4% for find_all_into.
