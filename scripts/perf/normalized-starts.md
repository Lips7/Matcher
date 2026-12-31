# Skipping impossible starts in normalized literal queries

Base ec881f60. The [previous long-input comparison](long-normalization.md)
found that two-word dictionaries could lose a selective byte filter when
literal witnesses switched to scalar labels. Of 208 document and dictionary
combinations, 162 had no match. Neither the number of words nor the number
of matching UTF-8 lead bytes is an adequate planning signal. For example,
the two words in pair 06 share a byte that occurs 5699 times in the two
article partitions. Their first characters occur ten times. In pair 12
the initial characters occur 420 times without a single complete word.

## Proof

Use the existing three-byte SIMD filter. An occurrence in the normalized
text starts either on a source initial or inside the expansion of an
input scalar. Include every source key whose replacement contains an
initial anywhere, even after the first character. An unsupported short
key or a table with too many distinct leads retains the original scanner.
All table hits have high nibble E or F at the start, hence even collisions
begin on a scalar boundary in valid UTF-8.

A projection sentinel leaves the rest to the existing scanner. Otherwise,
a root label must accept the initial. If that root child has no output,
another participating scalar must immediately follow. A projection on
that next scalar counts as participating. A disjoint replacement cannot
join two runs because normalization has no empty outputs. Stop at the
first possible start, and add the skipped bytes back to both ends of a
leftmost result. A materialization retry still has the entire input.
For dense candidates, share the same verification budget with the
continuation and four-byte probes. Resume at the first unchecked start.

## Procedure

Use [paired workers](separators.md), both orders on one pinned CPU, three
pairs of four blocks targeting 5 ms each, equal document frequency per
cell. The baseline for the enlarged dictionary panel needs the updated
matcher_rs/benches/suite/evidence.rs in both builds. A pair is one
disjoint two-word slice of the original command vocabulary.

```bash
pairs=(evidence{,-holdout}/zh-sparse-normalized-direct-pair-{00..12}/{is_match,find})
sizes=(evidence-holdout/{zh-long,zh-sparse,zh-short,en-long}-normalized-direct{,-4,-8,-16,-64,-256}/{is_match,find})
controls=(evidence-holdout/{zh-long,zh-sparse,zh-short,en-long,bank-short}-normalized-{direct,links}/{match_ids_into,find_all_into,batch_match_ids,batch_find_all})
```

First include original initials and edits contributing **any** word
character. Resume at the first table candidate. Over the 52 pair cells,
is_match CPU / elapsed dropped 50.1/50.1% and find dropped 59.3/59.5%.
Check the initial and its successor next, then restrict the generated
preimages to initials. This avoids falling back for unrelated changes.

The final paired check used 2 ms blocks for the high-ratio pairs.
Both orders agreed on results. CPU / elapsed per document fell
89.7/93.5% for is_match and 89.4/93.8% for find. For pair 06 both
CPU costs fell 91.1%. On holdout, Callgrind instructions per is_match
averaged 75153 at baseline, 43680 with a candidate-only probe, 8846
with neighbor verification, 8850 with only initial preimages and 8952
with the shared density limit. Use five passes minus one as in
[positions](positions.md). The clocks overlap builds on other CPUs.

With 4 and 8 words respectively on zh-long, CPU fell 70.9% and 56.6%
for is_match and 67.7% and 57.6% for find. On zh-sparse the reductions
were 90.6% and 87.5%, 90.6% and 86.7%. Both 26-word dictionaries need
ten distinct lead buckets and retain the scalar route. The 40 control
cells had pooled CPU changes of -1.9% for match_ids_into, -0.3% for
find_all_into, -0.9% for batch_match_ids and -1.1% for batch_find_all.

The expanded size panel also exposed a cost on short input. On zh-short
find CPU rose 9.1%, is_match 2.5%. Even without probing, the ordinary
26-word dictionary rose from 518 to 545 and 470 to 487 instructions
respectively. Isolate the long-input offset handling from short calls
before drawing conclusions about complete-result policies.

## Reusing the skipped prefix for complete results

Against f3eaf1b0, keep the original source for result coordinates and
only replay the unresolved suffix on projection. Use the complete scan
when the skipped prefix leaves at most CACHE_BYTES of input, and keep
the original tiled plan if the remaining input is longer or the probe
could not skip anything on a long document. A late expansion in a long
document then needs no copy of the irrelevant prefix. Exercise a first
hit before the expansion, another spelling inside it, and a repeated
first spelling on the other side.

For the same pairs and 3 ms blocks, match_ids_into fell 76.2/79.7%
and find_all_into 73.9/77.2% relative to f3eaf1b0. All signatures
matched. A separate 96-cell comparison to ec881f60 with the enlarged
benchmark used the following selection, in both orders at 3 ms.

```bash
panel=(evidence-holdout/{zh-long,zh-sparse,zh-medium,zh-short,en-long,bank-short}-normalized-direct{,-4,-8,-16}/{is_match,find,match_ids_into,find_all_into})
```

| Source | is_match | find | match_ids_into | find_all_into |
| --- | --- | --- | --- | --- |
| zh-short | -5.1/-3.6 | -2.9/-2.9 | +2.5/+2.1 | +4.8/+4.6 |
| zh-medium | -6.3/-7.3 | -11.7/-11.6 | +10.3/+10.9 | +11.7/+10.7 |
| zh-long | -50.0/-57.6 | -49.9/-59.3 | -10.1/-16.1 | -5.6/-5.8 |
| zh-sparse | -70.1/-74.1 | -75.2/-77.0 | -39.4/-40.9 | -43.9/-44.0 |
| en-long | -0.3/-0.0 | -3.9/-5.9 | +0.2/-0.3 | +1.1/+0.6 |
| bank-short | +0.7/+0.6 | -2.2/-1.9 | +0.6/+1.0 | -2.6/-2.3 |

Moving offset handling out of short find calls brought 26-word zh-short
instructions from 545 to 522 and is_match from 487 to 475. In contrast,
zh-medium match_ids_into still costs about 13 additional instructions,
4096 to 4109. Keep the observed complete-result timing regression visible
even when the change in work is small. Concurrent builds affected elapsed
times. The first version with an unbounded projection retry was discarded.

## Source probes for complete results

Baseline 688633c8. Use the existing filtered prefix index for stable
NORMALIZE literals when their initial and preimage filter cannot be built.
The index needs an available continuation filter and a second proof over
all dictionary characters. No normalization key may emit a participating
character on this input. Since every replacement is nonempty and every
spelling is stable, other edits can neither erase a hit nor join a new one.
The source offsets of exact matches are final. The extra tables and packed
spelling copy trade build time and memory for avoided scalar lookups.

Keep the original index. Replacing it with start-order probes broke the
monotone end cursor used by projected deletion scopes. On 甲乙丙丁-戊
a long deleted hit advanced the gap cursor past the shorter normalized
乙丙. The regression test checks both placements of the gap. A second
test exercises aliases and a normalization expansion supplying an
interior character of its replacement.

The first auxiliary implementation combined both filters. On the first
eight technical terms followed by 5000 copies of 甲, adding a single 甲
at the beginning let the old start filter finish almost immediately.
Preflighting the residual document increased position CPU cost by 404%.
At 32769 bytes the residual still fit the cache and both queries cost
about 9.6 times baseline. These are structural early-exit checks, outside
the workload mix. Select the two plans exclusively at build time.

For a diagnostic only, toggle creation of the auxiliary index at build
time of the dictionary inside the same executable. Across 8, 26, 64
and 256 terms in that combined prototype, CPU changed +0.1/-0.3% for
short ID/position queries, -18.7/-28.0% for paragraphs and -36.5/-40.7%
for articles. This isolates plan selection but cannot detect dispatch
overhead shared by both arms.

### Choice of dispatch point

Returning a second scanner kind from the aligned scalar lookup added
about 50 simulated instructions per short ID query and 38 per complete
position query on holdout zh-short, including four-term dictionaries
that cannot use the index. Forcing inlining reduced the ID tax to 20
instructions. Route the source probe in the existing exhaustive stream
selection instead. Keep the short scalar path and its offset intact.

ID queries can also postpone the impact check until all raw hits have
been delivered. A review of 332 eligible paragraph and article cases
found no complete raw sets in the one-term-per-rule workload. There
were five possible edits. Grouping the vocabulary into alternatives
changes early completion substantially. Use normalized-or-2 and
normalized-or-4 to vary the result cardinality without changing the
spelling set or consulting the text. Compare both complete contracts.

Reproduce the main panel with the paired profile runner in both orders,
three process pairs, four blocks, four milliseconds per timed block.
Use evidence and evidence-holdout, zh-short, zh-medium, zh-long and
zh-sparse, normalized-direct with no suffix and with -4, -8, -16, -64
and -256. Collect match_ids_into and find_all_into at every size, plus
is_match, find, batch_match_ids and batch_find_all at the default size.
Include bank-short and en-medium complete results at the default size.
Use native_report.swapped_runs and cost_mix with replay disabled.
Concurrent builds make elapsed times less stable than CPU times.

On the common preflight implementation, simulated short ID and position
costs changed from 745/878 to 755/887 instructions. Four-term controls
changed from 680/813 to 690/822. Delaying the ID check instead took
777 instructions. Simulation measures dispatch on the emulated backend,
not the native SIMD kernel. Native shifted and cache-edge saturation
checks changed -0.2/-2.8% and -0.3/-2.4% CPU for IDs/positions.

Artificial repeated-hit rows still have a crossover. With sixteen terms
and one two-character hit every 6, 15 or 54 bytes, ID CPU changed
+16.6%, +9.5% and -30.4%. Position CPU changed +36.7%, +18.8% and
-31.3%. Repeated candidates require exact verification. Do not infer a
hit-density threshold from repeated copies of a single term.

### Independent deduplication trial

Tested using the count field of Seen as a native-width bit mask whenever
the universe fits one word. On 26-term holdout articles the simulation
saved about 2.3% of instructions for both contracts. Four-term control
queries saved less than 0.1%. Across two builds the four-term article ID
measurement flipped from -17.2% to +12.7%, while the second build changed
the overall article mix by +4.1% IDs and -4.0% positions. Keep the
existing sparse set and generation bitmap. A more useful next experiment
is to avoid repeated candidate verification before the callback.

### Common preflight results

CPU/elapsed percentage changes vs 688633c8. The first two columns mix
all six widths by baseline cost, including the smaller controls. The
last two use the default 26 terms. Negative means lower cost.

| Text | IDs | Positions | Batch IDs | Batch positions |
| --- | --- | --- | --- | --- |
| zh-short | +4.8/+5.0 | +0.8/+3.1 | +2.9/+2.6 | +3.3/+3.5 |
| zh-medium | -16.7/-18.4 | -22.5/-21.6 | -12.3/-12.3 | -21.3/-21.5 |
| zh-long | -27.1/-29.3 | -28.4/-30.6 | -29.8/-29.9 | -32.1/-32.1 |
| zh-sparse | -66.7/-67.1 | -66.4/-66.7 | -76.0/-76.2 | -77.3/-77.5 |

At 16/26/64/256 terms, paragraph ID CPU fell 23.1% on development
and 25.2% on holdout. Article savings were 45.4% and 32.2%.
At 26 terms, English bank-short IDs and positions changed +1.3% and
+1.6%, en-medium -2.0% and +1.3%. The plan checks the spelling shape
and backend support, never the corpus language.

For a same-executable comparison, disable SourcePrefix at dictionary
construction in a diagnostic build. At two and four OR rules this
plan saved 15.7% and 26.6% paragraph ID CPU, 67.6% and 70.7% article
ID CPU. Position savings were 23.1% and 18.4% for paragraphs and
32.9% and 31.7% for articles. Short queries changed -1.8% to +0.4%.

Cross-build normalized-direct find timings at 0bf83233 rose 8.8% to
35.3%, even though these witnesses bypass exhaustive streams. Simulated
holdout find and is_match changed by less than 0.2% in all four input
groups. Toggling only dictionary construction within the same executable
at 4, 16 and 26 terms changed find CPU by +0.4%, +0.1%, +2.0%, -0.8%
and is_match by +0.2%, +0.1%, +2.2%, -0.2% in table order. Code layout
remains a possible factor. Keep this timing difference visible without
claiming a change in witness work.

### When an ID query may defer the edit check

For one spelling per rule, preflight first. If a normalization key could
produce a dictionary character, skip the auxiliary search. For rules
with alternatives the number of distinct IDs can be much smaller than
the number of spellings. The first source hit already proves membership.
Scan for stable spellings first and stop as soon as all IDs are present.
Only an incomplete set needs the edit check and possibly a normalized
retry. Reuse the same rule and fact sets across attempts. A position
query must always preflight because an edit can move the first hit.

The two-rule shape completed on raw text for 45/51 paragraphs and 16/16
technical articles. The four-rule shape completed for 10/51 and 16/16.
These groupings are synthetic, with natural document inputs. Compared
with preflight, unconditional deferral saved 90.2% and 61.8% of article
ID CPU on two and four rules but increased ordinary article ID CPU by
8.2%. Use posting cardinality to distinguish these contracts.

Compared with the common preflight diagnostic executable, selective
deferral changed technical article ID CPU/elapsed by -90.6/-90.7%
for two rules and -60.1/-60.7% for four. Development and holdout CPU
changes were -75.1/-93.8% and -36.2/-70.2% respectively. Batch ID CPU
fell 89.1% and 64.3%. At one spelling per rule, article ID CPU changed
-0.2%. This is the incremental effect on a fixed synthetic grouping,
not a general matcher speed ratio. The final short-query simulation
at 26 terms took 762 ID and 887 position instructions against 745/878
before the source index. Avoid growing the common dispatch further.

Final selective version vs 688633c8, same 136-cell panel, CPU/elapsed
percentage changes. Complete single queries mix all six widths. Witness
and batch controls use 26 terms.

| Text | IDs | Positions | Batch IDs | Batch positions |
| --- | --- | --- | --- | --- |
| zh-short | +1.8/+1.6 | -0.7/+0.6 | +4.2/+4.2 | +0.3/+0.3 |
| zh-medium | -9.8/-9.4 | -18.5/-18.4 | -7.9/-8.0 | -22.6/-22.9 |
| zh-long | -26.6/-27.4 | -29.7/-31.9 | -33.5/-33.6 | -34.2/-34.2 |
| zh-sparse | -64.1/-64.3 | -65.2/-65.3 | -76.4/-76.4 | -76.7/-76.8 |

The four find controls changed -0.5% to +1.1% CPU, is_match -0.4% to
-0.1%. English bank-short changed +1.0%/+0.6% and en-medium +1.6%/-0.3%
CPU for IDs/positions. These timing ranges include rebuild effects.
The next investigation should target short-input dispatch and deduction
of already-settled subscriptions before touching the candidate table.

## Sharing bits across initial bytes

Baseline bd096633. The original filter reserves one of eight bits per
distinct UTF-8 lead. Both 26-word vocabularies need ten leads after
including normalization preimages. Compare the same articles with
the two vocabularies to separate early and late witnesses. As above,
use both corpus partitions and both worker orders, three pairs of
four blocks at 4 ms each. Use the existing normalized-direct-4 and
-8 cases as controls. The unnumbered selector uses all 26 core words.

```bash
starts=(evidence{,-holdout}/{zh-short,zh-medium,zh-long,zh-sparse}-normalized-direct{,-4,-8,-16,-64,-256}/{is_match,find,match_ids_into,find_all_into})
```

For an initial experiment group the distinct three-byte keys into eight
bits. A bit admits the Cartesian product of its six nibble sets.
Assign each sorted key to the bit with the smallest increase in this
volume. Leave dictionaries with up to eight leads alone. Running the
same expanded filter on all contracts displaced SourcePrefix. Paired
CPU on medium Chinese rose 45.4% for IDs and 36.6% for positions in
the 26-word case. On sparse articles the increases were 328.6% and
313.2% even as find saved 60.5%. This comparison used identical workers
with experimental eager batch ID delivery on both sides, measuring
only single queries.

Reserve the extra filter for early answers. Keep the existing source
probe and complete scan selection. With that separation, the same
greedy build changed 26-term medium IDs by -1.2% and positions by
+0.1%. On sparse articles those costs changed -0.8% and -0.7%.
Sparse find still saved 59.8%. However, technical 256-term find
rose 21.7%, with simulated holdout instructions up from 1047 to
1213 per row. A large filter can cost more than reaching a witness.

An alternative simply cycles through the eight bits in sorted lead
order. It admits false positives, always at UTF-8 boundaries, which
the same scalar checks can reject. Inspecting the first 64 bytes on
scalar labels before probing cost 23.7% CPU for 26-term technical
is_match. It also missed opportunities to skip past a common initial
with an impossible successor. Held-out sparse find instructions fell
from 12,388 to 9,567 with that prefix and to 5,091 without it.
Omit the scalar prefix.

Estimate density by summing the eight Cartesian product sizes,
counting overlaps conservatively. For each bit, multiply the number
of admitted values of each of the six nibbles. This is an upper bound
on distinct byte triples, including possible four-byte prefixes.
It does not predict text frequencies. Keep at most 64 × 64 triples,
the number of continuation byte pairs for one unrestricted lead.
This conservative build heuristic rejects both 256-word tables
(11,462 and 12,552), retaining the 26-word tables (855 and 3,692).
An earlier limit of 5,461 made the same selections here but coupled
a count of triples to an unrelated runtime interval in bytes.
Runtime verification remains bounded by the existing byte-based
limit on skewed inputs. In particular, one false positive every 12 bytes
can still incur verification throughout a long input.

### How often must a late witness occur?

A percentage slowdown on a cheap early hit and a percentage saving on
an expensive late one do not cancel at equal frequency. For each API
and dictionary width, compute the absolute CPU delta for each partition
using native_report.swapped_runs. Use the baseline CPU per row times
expm1 of the median paired log ratio. Average by partition separately
for technical and command vocabularies. If early hits cost E additional
nanoseconds and late hits save L, their break-even late fraction is
E / (E + L). This interpolates between two measured fixtures, without
assuming an application traffic mix.

For example with cyclic assignment, no scalar prefix and the loose
one-quarter budget, the 64-word find panel measured +8.6 ns early
and -310.4 ns late. Its break-even was about 2.7%. The 64-word
is_match estimate was 6.1%. At 256 words is_match required 21.1%
and held-out early find rose from 1047 to 1287 instructions.
Run that diagnostic with the long and sparse selectors above, widths
16, 26, 64 and 256, both early-answer APIs and 5 ms blocks.

### Final cyclic filter

Use the 4096-triple limit with no scalar prefix. For the same long
selectors include match_ids_into and find_all_into at 5 ms. Changes
in CPU / elapsed cost per row relative to baseline, averaged using
native_report.cost_mix with replay disabled.

| Vocabulary | Technical find | Technical is_match | Sparse find | Sparse is_match |
| --- | ---: | ---: | ---: | ---: |
| 16 | -18.5/-17.5 | -19.1/-19.2 | -78.1/-78.1 | -75.0/-75.1 |
| 26 | +0.4/+1.5 | +0.7/+0.4 | -63.6/-63.6 | -58.1/-58.4 |
| 64 | +15.3/+14.9 | +22.9/+22.3 | -29.8/-29.9 | -16.4/-16.4 |

At 64 words early find and is_match cost an extra 10.9 and 11.0 ns
per article. Late hits saved 314.9 and 123.5 ns respectively. The
break-even estimates are 3.4% and 8.2%. The extra early latency is
a tradeoff for workloads dominated by immediate witnesses. Held-out
technical find instructions actually fell from 1018 to 907 here.
At 26 words, sparse find fell from 12,388 to 5,092 instructions.
Complete CPU costs stayed within 2% on all eight long combinations.
Both 256-word tables exceed the budget. Technical find instructions
were 1047 vs 1054. Do not credit timing improvements on this control
to the new filter. The simulated backend and native vector widths
can differ.

Run the shorter controls on zh-short, zh-medium, bank-short and
en-medium, both partitions, direct, or-2, shared-or-64 and
shared-or-256 normalized shapes, all four single APIs at 4 ms.
English medium is_match CPU rose 12.9–17.6% and banking short
4.7–6.6%. These controls cannot use the new long prefix skip.
Chinese short shared-64 IDs also rose 6.5%. Track these separately
from the long witness measurements.

## Checking the second transition

Use adef1fc2 as baseline. The first variant checks an actual trie edge
before resuming the scalar scan. Reject a pair when the second letter
belongs to the alphabet but the XOR target has a different parent.
Keep starts at an output or a projection barrier. A second variant
leaves exhaustive queries unchanged and returns a hit immediately
to the document witness or earliest-position caller when a direct
output spans both scalars. A suffix alone cannot settle the earliest
position. For instance, with 猫犬牛 and 犬 the second scalar can report
犬 while a word at byte zero can still win.

Use three pairs of four 6 ms blocks in both orders. Check both
partitions, separate sparse and technical articles, and keep the
shorter inputs and English documents as controls.

```bash
articles=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-direct{,-4,-8,-16,-64,-256}/{is_match,find_any,find,match_ids_into,find_all_into})
controls=(evidence{,-holdout}/{zh-short,zh-medium,en-long}-normalized-{direct,shared-or-256}/{is_match,find_any,find})
```

The first variant cut holdout simulated instructions around 6.6%
on sparse 64-word witnesses while increasing them 6% on technical
64-word witnesses. The sparse 256-word find control rose 34.7% CPU
even though this dictionary had no admissible start filter. Medium
direct controls rose 14–24% without reaching the length gate. This
build cannot isolate the cost of the additional lookup.

The second variant changed technical is_match and find_any CPU by
-2.9% and -4.2%, sparse by +2.9% and -0.8%. Find changed -0.1% on
both panels. At eight words sparse is_match rose 14.2%. CPU on the
short and English controls stayed within 2.5%. Neither variant earns
a permanent second transition path.

## Start probes for normalized expression masks

Start at 33508f17. Compile the existing literal start filter for a
single normalized expression group when a local rule mask is available
and terms have neither counts nor boundaries. Apply it before scanning
labels for witnesses and IDs. All positive terms and vetoes contribute
starts. A skipped prefix cannot contribute a term. The scan still
evaluates the initial masks even if the suffix is empty. If a candidate
edit requires projection, retry on the full source text.

The first trial used the 128-byte impact check threshold for every
eligible filter. Use the [paired procedure](shared-alternatives.md)
on both partitions with three pairs of four blocks in each order.
Use baseline CPU weights with replay disabled, recording CPU / wall
changes. Run the first panel at 5 ms and the remaining panels at 6 ms.

```bash
rows=(evidence{,-holdout}/{zh-medium,zh-short,bank-short,en-medium}-normalized-{direct,links,links-64,links-128,boundary,mixed-edges}/{is_match,find_any,find,match_ids_into,find_all_into})
medium=(evidence{,-holdout}/zh-medium-normalized-links-{8,16,32,64}/{is_match,find_any,match_ids_into})
fragments=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-links-{8,16,32,64}/{is_match,find_any,match_ids_into})
```

Of 240 selectors in rows, 43 cost less CPU in both orders, 110 more,
and 87 split or tied. The cost mix rose 1.27% / 1.21%. Chinese medium
links rose 1.83% / 1.88%, links-64 rose 3.85% / 3.79%. On holdout
their simulated instructions fell about 4.2% and 2.5% for is_match,
find_any and match_ids_into. The two short Chinese controls added
about seven instructions per call.

Use [article fragments](aligned-answers.md#where-to-stop) of at most
512 bytes, 128 rows per partition. The two article selectors use
the same inputs with technical and command terms respectively.
The table reports CPU changes by vocabulary size.

| Source | 8 | 16 | 32 | 64 | Pooled CPU / wall |
| --- | ---: | ---: | ---: | ---: | ---: |
| Chinese medium | -21.76% | -10.21% | +2.11% | +4.11% | -5.86% / -5.71% |
| Technical | -26.88% | -13.12% | -6.47% | -7.59% | -12.73% / -12.90% |
| Sparse | -83.65% | -65.75% | -39.02% | -29.90% | -53.27% / -53.39% |

All 48 fragment selectors used less CPU in both orders.
On holdout technical fragments, is_match instruction counts changed
by -21.20%, -7.94%, -0.85% and -0.04% respectively. Treat timing
improvements in the two wider technical dictionaries with caution.
For sparse fragments the 64-term is_match count fell 21.03%.

Rotate the four CPUs by two. Repeat for fragments of 256 and 1,024
bytes. At 256 bytes the technical and sparse panels changed
-20.17% / -20.10% and -55.66% / -55.92%. At 1,024 bytes they changed
-6.63% / -6.63% and -45.03% / -45.12%. Prepend 配置播放 to each
512-byte fragment and truncate again on a scalar boundary. This
deliberately puts a relevant spelling near the start for both
vocabularies. Costs rose 3.80% / 3.61% and 5.45% / 5.36%.
The start probe adds work when it can skip almost nothing.

### Separating probes with shared lead bits

Against a0896d88, move the probe to the normalized branch of
mask_indices. Keep the 128-byte minimum for tables with distinct
lead bits. When multiple lead bytes share a bit, require the existing
384-byte evidence window to amortize verification. On both Chinese
vocabularies the eight-term table has distinct leads. The 16, 26, 32
and 64-term tables share bits. The 128-rule group has no local mask.
The English dictionaries have no such probe.

Use the same paired procedure at 6 ms. Cross both partitions and
`is_match`, `find_any`, `match_ids_into` with the following cases.
For common use zh-medium, zh-short, en-medium and bank-short with
normalized links at 8, 16, 26 (default), 32, 64 and 128, plus
normalized direct and boundary. For fragments use both Chinese
article dictionaries at 512 bytes with normalized links at 8, 16,
26, 32 and 64. Repeat against the fixed 33508f17 baseline. Each
comparison checks 192 common and 60 fragment selectors.

| Panel | CPU / wall vs 33508f17 |
| --- | ---: |
| Banking short | +0.27% / +0.36% |
| English medium | +0.15% / +0.18% |
| Chinese short | +6.80% / +6.83% |
| Chinese medium | +9.55% / +9.54% |
| Technical fragments | -2.43% / -2.42% |
| Sparse fragments | -48.74% / -48.71% |

Against a0896d88 the sparse panel fell 49.67% / 49.73% with all 30
selectors faster in both orders. But Chinese short CPU rose 8.20%
and Chinese medium 10.35%, including cases with no probe. In the
fixed baseline, a0896d88 and this trial the alias-aware next_report
entry was at offset 16, 32 and 48 modulo 64 respectively. Bytes
[39, 405) of that 440-byte function were identical across the three
workers. Check the combined build before deciding on the filter.
