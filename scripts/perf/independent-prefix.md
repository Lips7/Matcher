# Start-ordered probes for independent expressions

A single word has fixed byte width. Its start and end order agree.
Distinct spellings can share a threshold-one fact because the collector
takes separate minima for its first interval and its completion. A higher
threshold shared by alternatives needs global end order. Preserve the
existing compiler test for independent counters.

The existing SIMD continuation probe inspects the four continuation
bytes of two leading three-byte scalars. A standalone group must have a
working continuation probe to displace its default scanner. Unsupported
backends and spellings keep the original plan. Avoid the joint index's
normalization shortcut for standalone guards, which can observe an edit
even when none of its characters participate in a word.

## Counterexamples

The first prototype let a direct position query use an end-based stop
condition on a start-ordered stream. For a conjunction on
甲乙丙丁戊己庚辛壬癸子丑寅卯辰, after the first proof a longer word ending
at 辰 stopped the scan before a shorter alternative ending at 辛. Both
find and find_all returned bytes 0..36 instead of 0..24. The regression
test short_alternative_after_long_overlap_improves_finish exercises
5, 8 and 16 spellings. The initial fix disabled the cutoff for prefix scans.
A subsequent experiment used the maximum view end E across all first proofs,
including any earlier long spelling. At an end >= E + maximum word
length, that word starts at or beyond E. A start-ordered scanner can
only report later starts. An end-ordered scanner has the same lower
bound for all later ends. A dense fallback resumes at the first
unchecked start. Monotone source projection preserves these bounds.

At five spellings the distinct-initial sample was capped at one.
Consequently the compiler mistook a truncated sample for proof that
all spellings have a common initial. The prototype missed the entire
match. Require a sample capable of seeing a second initial, and retain
the original small dictionary plan below eight spellings.

## Reproduction

Use the [paired procedure](separators.md) with executable orders swapped,
three process pairs, four blocks and the same benchmark driver in both
workers. Include the new vocabulary selectors on the baseline. Raw
ranges combine counted conditions with vetoes. Normalized links combine
positive conditions and a veto. Grow both dictionaries from the fixed
core with distinct words from the existing corpus vocabulary. The
two long Chinese cases share articles but have different core words.

```bash
widths=(evidence-holdout/{zh-short,zh-medium,zh-long,zh-sparse}-{normalized-links,raw-only-all-range}-{8,16,32,64,96,128,256}/{find_all_into,match_ids_into})
batch=(evidence-holdout/{zh-short,zh-medium,zh-long,zh-sparse,en-long}-{normalized-links,normalized-all-range,normalized-boundary,raw-only-all-range}/{batch_match_ids,batch_find_all})
```

## Results

Compare to ec881f60 with the same benchmark cases, 3 ms blocks for
widths and 4 ms for batch. All 112 width and 40 batch signatures agreed.
On the runtime-selected x86 64-row backend, the 8 to 256 word panel
gave the following CPU / elapsed percent changes at equal document
frequency. Negative means less time.

| Source | find_all_into | match_ids_into |
| --- | --- | --- |
| zh-short | -18.1/-18.7 | -16.6/-18.1 |
| zh-medium | -22.1/-22.3 | -29.0/-29.2 |
| zh-long | -30.1/-30.3 | -32.3/-32.3 |
| zh-sparse | -61.9/-63.5 | -65.6/-67.5 |

Raw ranges contributed most of the short gains. At 8 through 64
words, normalized links on short input changed between -0.2% and
+1.2% CPU across both APIs. At 96 through 256 words the normalized
short reductions were 5.9% to 17.8%. Both long vocabularies showed
reductions on every measured width and both rule structures.

On the 26-word batch panel, batch_find_all and batch_match_ids CPU
changed +6.6/+8.1% on zh-short, -6.7/-5.7% on zh-medium, -20.4/-22.8%
on zh-long, -56.0/-60.8% on zh-sparse and -0.6/-0.5% on en-long.
Replacing the ordinary DFA removes row interleaving on raw ranges.
On zh-short that shape cost 20.9% and 22.8% more, while zh-medium
cost 25.1% and 27.4% less. Test retaining an auxiliary DFA for short
batch rows. Keep emulator results separate from native timing.

## Preserving short batch scans

For a single raw group eligible for proof rows, try a second DFA
with the existing 1 MiB construction budget. Only unfiltered DFAs
qualify. Rows below 128 bytes can interleave, other rows use the
single-query path. This cutoff also applies to the aligned mask path
when a batch contains both short and long documents.

Against 0cfc6770, the first auxiliary DFA experiment covered 100 cells
across both corpora, five document sizes, normalized links, raw ranges
at 8, 26, 64 and 128 spellings and both complete batch APIs. At four
milliseconds per block, zh-short CPU / elapsed changed -12.0/-11.4%
for batch_find_all and -12.4/-12.6% for batch_match_ids. Other size
groups were within 1% CPU. The final version also avoids constructing
the auxiliary table for mixed views and direct-majority groups.

## Narrower probes

On the same x86 host, restrict Backend::detect in search/simd/x86.rs
to the first supported backend with rows() == 32 in both builds.
This isolates AVX2 probe selection, not the behavior of an AVX2-only
processor. With the unrestricted prototype, medium raw range CPU rose
14.3% at 128 spellings and 10.5% at 256. Admit at most 64 spellings
on this backend. This is conservative, 96 still helped some cases.
Leave 16-row plans alone.

Repeat the width panel on evidence-holdout with three milliseconds
per block against the original 64-row gate. In the 8 to 64 range,
across the two complete single-query APIs, CPU fell 24.7–35.3% on
short raw ranges and 20.9–58.3% on long raw ranges. Normalized links
changed -1.3% to +0.7% on short messages and -43.0% to -11.9% on
long documents. Inactive widths also moved in both directions,
so small differences should not be attributed to the probe.

## Combined check

Compare ec881f60 to the bounded scanner with short row interleaving.
Use both evidence partitions, normalized-links and raw-only-all-range
at the original 26 spellings, four milliseconds per block, and six
APIs. The 144 cells gave these cost-weighted CPU / elapsed changes.

| API | zh-short | zh-medium | zh-long | zh-sparse | bank-short | en-long |
| --- | --- | --- | --- | --- | --- | --- |
| is_match | -16.8/-16.9 | -15.1/-15.1 | -31.8/-31.2 | -68.5/-69.4 | -0.8/-0.8 | +1.4/+1.4 |
| find | -18.3/-18.4 | -17.9/-17.9 | -28.0/-28.3 | -64.8/-65.5 | +0.5/+0.5 | +0.3/+0.1 |
| match_ids_into | -20.1/-20.4 | -15.0/-15.6 | -30.6/-30.7 | -65.6/-66.3 | +0.2/+0.2 | +3.4/+3.6 |
| find_all_into | -20.4/-20.2 | -19.0/-18.8 | -29.0/-29.1 | -65.3/-65.6 | -0.3/-0.7 | -0.2/-0.9 |
| batch_match_ids | +0.7/+1.6 | -7.2/-6.5 | -31.6/-31.6 | -66.5/-66.5 | +0.6/+0.4 | +0.8/+0.8 |
| batch_find_all | -0.7/-0.8 | -13.9/-13.7 | -28.7/-28.8 | -64.7/-64.8 | -0.1/-0.2 | +0.2/+0.1 |

The aggregate hides +5.3% CPU for short normalized is_match and
+5.7% for long English raw match_ids_into. English words do not use
this continuation plan. Keep these as controls in the next run.

Repeating those two controls with five pairs and 12 ms blocks gave
+1.9/-1.8% for short normalized is_match and +5.7/+5.8% for long
English raw IDs. The latter is reproducible for this executable pair.

For an isolated bound comparison use the same driver in both builds,
changing only query/position.rs from 8f3abf65. Run both partitions
with raw-only-requires and normalized-requires on all eight document
groups for find and find_all_into (five milliseconds per block).
The 64 cases changed CPU / elapsed -0.5/+0.9% for find and +0.2/+0.8%
for find_all_into. Medium CPU increased about 1% on both. The common condition did not establish a general speedup.

Revert the bound experiment from 3e075d75. In an isolated comparison
with the same driver, four pairs and 9 ms blocks, long English raw IDs
cost 4.1% more CPU and 4.0% more elapsed. The ID path does not read the
position cutoff. Callgrind on the holdout measured 150068 vs 150069
instructions per long document and 8846.52 vs 8846.49 on paragraphs,
with matching result signatures. The timings are binary-specific and
do not establish extra algorithmic work. Keep the existing exclusion
of start-ordered plans and the two positive-only benchmark shapes.
