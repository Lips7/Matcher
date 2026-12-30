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
5, 8 and 16 spellings. Prefix scans now collect any remaining evidence
without the end-based cutoff.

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
