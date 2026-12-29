# Literal dictionaries on 4c093421

## Where the flags live

The cumulative comparison in the third package is c85ef090 to 2467f682. All 14 positive vocabulary flags occur in the 1,024-word lower-frequency window. All 14 use `PlainIndex::Search` with a Charwise XOR trie and compiled scalar rows. Every key in each of those five dictionaries uses two-byte UTF-8 scalars. Eight flags are witness or earliest calls, six are short complete queries below the 256-byte auxiliary threshold. Batch lookup asks the primary index for its DFA. A Charwise index has none, so those wrappers use the single-query path per document.

The relevant change is a5d34554, which introduced the dense scalar rows, with subsequent terminal and first-report changes in 13c17aee and df9e0c06. Later joined-expression changes have no direct role in this path. Matched dictionary and panel traces show greater pressure in the lower-frequency window. For Ukrainian, higher-frequency to lower-frequency shifts the table from 50,416 to 657,580 bytes and the mean witness walk from 7.0 to 29.1 scalars. Modeled misses per witness step rise from near zero to 20.4%. The model has no hardware-counter evidence. Ranks and cardinalities change together. Across four paired comparisons to c85ef090 only hy-short batch_find was flagged up every time. None of the five single flags was uniformly up. Code layout and process timing remain plausible contributors. The 1,024 group as a whole was still 6.95% faster on single-query geometric CPU.

## Larger opportunity

For the 180 vocabulary single cells, the 80 two-byte scalar cells account for 2.3% of baseline CPU with one unit per cell and 7.5% with one pass per cell. The 40 medium and long auxiliary byte-DFA cells account for **67.43%** and **66.76%** respectively. Long auxiliary calls alone account for 60.82% and 47.78%. These are sample costs without a production traffic assumption. The proposed fullblocks trial addresses this larger cost and leaves the 14 flagged paths alone.

In `query/literals/plain.rs::visit_plain` the scalar lead filter still determines the first possible offset. For a sufficiently large complete literal query the auxiliary byte table then takes over. One to three distinct initial bytes produce a filtered DFA. The old `Index::blocks(text, false)` rejects that table, even when `Table::scan` later finds common candidates and runs four ordered lanes. Each ordered lane scans its overlap, and only lane zero reports immediately. Once eight columns with hits in other lanes have been stored, the ninth ends parallel scanning. The serial restart restores up to M−1 bytes preceding the current lane-zero position, then scans the rest of the document. Unfiltered tables also reach this path when the dictionary is smaller than one lane's byte count. The prior continuum `channels.patch` relaxed this size criterion only on unfiltered tables.

## Reconstructing the work

Run `python3 -B literal-counts.py` from this directory. Default inputs are the staged continuum unseen fixtures, the Matcher performance reporter, and archive tags matcher-ongoing-01, -02 and -03. Override with `--repo` and `--data` if needed. The saved output is `literal-counts.txt`. The original trace measures is_match and find_all_into. For find and match_ids the script infers the scanner from source, without attributing the witness step count to find. Timing ratios come from the archived paired samples.

The auxiliary count uses exactly one complete find_all_into pass over each of 20 dictionary/size fixtures. Enumerating overlapping exact words yields the set of accepting ends, including suffix chains. The model checks distinct counts, lane use and byte-DFA cursor advances against every archived trace row. For an N-lane scan of n bytes and maximum pattern length M, stride is floor((n−M+1)/N), width is n−(N−1)×stride. If the ninth later-lane column occurs at one-based step d, old four-lane work is 4d + min(d,M−1) + n−d. The serial portion includes the warm-up and remaining input. Most of that input still needs scanning in the new lanes.

| Complete auxiliary fixtures | Documents | Replays now | Replays avoided | Old advances | Estimated new advances |
|---|---:|---:|---:|---:|---:|
| Medium | 800 | 305 | 267 | 499,447 | 475,413 |
| Long | 220 | 172 | 172 | 861,390 | 829,434 |
| Combined | 1,020 | 477 | 439 | 1,360,837 | 1,304,847 |

Old routes were 652 four-lane, 366 six-lane and two serial. Filtered dictionaries account for 427 of the 477 replays. The patch admits 882 documents, 516 newly buffered. It would move 732,986 of 744,462 serial-restart transitions to parallel scans while reducing total transitions by 55,990 (4.1%). A no-overflow four-lane control would execute 1,265,287 transitions. These are work counts. They omit instruction cost, branch prediction, candidate probes, cache contention and buffering. All original auxiliary suffixes fit one 8 KiB block. The model verifies the new per-lane capacity and that no dictionary saturates before the scan completes.

## Prototype and proof boundaries

`main/fullblocks.patch` applies on 4c093421. The trial keeps the input threshold, first possible source offset and existing start constraint. After both skips the suffix must have at least 128 bytes, each of six lanes must have space for two actual pattern widths, and M must be at most 64. The index builder requires a nonempty literal. Filtered tables also need the same first-eight-byte and quarter-sample candidate checks as the current ordered route. Failure uses the old distinct scan. Sparse failures may repeat this cheap probe. There is no script, rank or dictionary-name check.

The auxiliary table is an exact full DFA. Reusing `PlainBlocks::visit_ends::<true>` preserves ownership of each end and drains in end order. An earlier delivered copy of a fixed pattern also delivered every fixed suffix, so the existing freshness test remains valid. Both the scalar skip and auxiliary skip are added back exactly once. The existing block replay handles capacity overflow. No expression count, transform, witness or earliest path enters this method. No new state or buffers are needed.

Compare the large-column control and this candidate on ordinary and shifted words, front-loaded and sparse bursts, repeated suffix chains, misses in another script, late first hits, and unrelated full-scan controls. Exercise source skip, block seams, final tails under 64 bytes, lane overflow above 341 accepting ends and tied suffixes against independently enumerated earliest ranges. Measure cold and repeated documents. Six lanes increase overlap when four lanes would have finished without replay, particularly on medium sparse 1,024-word dictionaries. If buffering dominates, an independent later trial can deliver lanes immediately, tracking the minimum end per pattern. Such a scan still needs 7,021 corrections to earlier ends in this panel. Stopping at the first seen suffix is sound only when its stored end is already no later. ID-only output needs membership alone.

Source formatting and whitespace checks passed. No builds or timing were performed for this review.
