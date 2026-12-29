# Complete group scans by byte position

**Recommendation.** Test `stream11-all.patch` alone on `32351e04`. It separates the six independent DFA chains from acceptance and delivery. It is a plausible alternative when output branches dominate. The greatest risk is unconditional memory traffic, especially on no-hit and sparse documents. No fixture-specific admission rule is proposed.

## Design and contracts

A pure hit bitmap fits in 1 KiB for the old 8 KiB block. It loses the accepting state, so it cannot identify exact suffix chains, aliases or counted evidence without further metadata or a second walk. A 16-bit head code could cover many dictionaries but would require per-byte conversion and explicit fallback for large or incompatible tables. The accepted-column buffer introduced in `9b9fdadf` can still overflow. The older mask prototype and the new mask11 both retain sparse writes, capacity checks and overflow replay. State10 acts after collection. The dense log here records full native states, omits stored ends entirely and never runs out of room mid-block.

The prototype changes the buffered group paths in `PlainBlocks::visit` and non-progressive `visit_ids`. Eligibility and prefilters are unchanged. A witness or a first-position plan can still use a complete group scan if the existing evaluator requests one. Progressive group IDs, direct witnesses, distinct literals, start-order probes, scalar plans and first-hit scanners keep their existing implementations. Batch calls delegating to a complete group scan can also reach the new code.

1. Allocate 4,096 uninitialized 32-bit states on the stack, 16 KiB. A chunk includes at most 63 bytes of preceding context. The first scan starts at the existing filtered base.
2. Advance six independent cursors across the existing overlapping windows. Write each state to the corresponding byte position. There is no acceptance test, per-lane count, output callback or capacity check in this inner loop.
3. Read only owned positions in source order. On x86-64 with baseline SSE2, compare 16 states against the first accepting row using four unaligned vector loads. Biasing both operands by flipping the sign bit preserves unsigned order. Signed packing retains the zero or minus-one predicate. Invert the reject mask. Other targets and partial chunks use portable unsigned comparisons.
4. Drain set bits in ascending order and call the existing DFA output iterator. The end is the original filter offset plus the chunk and bit offsets plus one. Full multiplicity, suffix order, repeated occurrences, positions and exact interruption points remain observable. The existing subscriber code handles projection, guards, counts, aliases and any retirement.

### Why overlapping stores work

For stride s and width w, the windows start at 0, s, …, 5s. Their union is the entire input since w ≥ s and 5s + w equals the input size. At byte j the earliest covering lane has the largest step j − i·s. Its store happens last. If i is positive, its first owned step is w − s, at least max pattern length minus one. The accepting state depends on at most the maximum pattern length bytes. Lane zero either starts at the original beginning or has the preceding context in the block. With a zero stride all lanes compute identical states. A single exclusive destination slice avoids creating overlapping mutable slices. No read occurs before every slot is initialized. Normal overlap remains for DFA warm-up. No overflow, retry, duplicate delivery or suffix replay is needed on these complete group paths.

## Work model

`stream_cost.py` reads the archived inputs and the independent serial acceptance counts from `../evidence/columns.txt`. It reconstructs each projected document length and maximum term width, verifies the old transition counts, then models block boundaries and vector tails. It assumes one full scan per eligible document. The 27 case dictionaries span nine languages and three sizes. The 27 other long sets are western and ordinary rules dictionaries exceeding the sparse packed gate. Every modeled old scan fits its sparse buffer. There are **zero estimated replay savings** here. The opportunity is removing hot-loop work on ordinary hits.

| Work | Medium case | Long case | Other long |
|---|---:|---:|---:|
| Documents | 2,025 | 543 | 511 |
| Accepted ends | 131,352 | 377,021 | 68,521 |
| Old transitions | 885,288 | 2,298,090 | 2,173,386 |
| Dense transitions | 885,288 | 2,334,720 | 2,218,566 |
| Old x86 acceptance comparisons | 1,165,443 | 3,026,261 | 2,386,774 |
| SSE2 comparisons plus scalar tails | 202,551 | 571,899 | 538,681 |
| Mask11 decisions | 375,144 | 1,007,601 | 493,927 |
| Dense mask decisions | 180,147 | 519,218 | 202,425 |
| Sparse payload writes + reads | 2.10 MB | 6.03 MB | 1.10 MB |
| Dense payload writes + reads | 6.60 MB | 18.40 MB | 17.41 MB |

One decision here means one mask loop entry or continuation, plus the nonempty-column test in mask11. The old acceptance comparisons follow the archived worker in `../evidence/assembly.txt`. SIMD comparisons operate on four states per instruction. The estimate excludes sign corrections, loads, packing, mask extraction, chunk checks, addressing and actual branch prediction. Scalar backends need one comparison per owned byte. Payload traffic excludes the old lane counter accesses, compiler spills and any second fetch of selected states. It measures logical loads and stores, without inferring cache misses or memory bandwidth.

Across medium and long case documents, 99.28% of bytes fall into full vector groups. The shorter blocks add 1.15% transitions. Warm-up accounts for 5.84% of all state writes, 13.51% on medium and 2.93% on long. Splitting out the warm-up would save relatively few stores and require another loop with different write ownership. The sparse controls increase payload traffic roughly sixteenfold. An old no-hit block can avoid all payload writes. Repeated dense inputs produce the opposite case, because every byte previously needed a pair and could trigger serial fallback.

The saved joint9 cost mix in `../evidence/costs.txt` assigns complete calls in these case dictionaries 44.01% of medium and 37.78% of long single-query ID and position CPU. The other controls account for 12.52% of long CPU. These are whole-call shares on an earlier base. Compare complete API CPU separately at each size, sparse misses, retained early paths, and scalar or non-x86 targets. Verify that the generated inner loop actually keeps independent cursors in registers. If the dense approach only wins in overflow stress tests or loses on ordinary weighted calls, retain the sparse implementation.

## Reproduction and edge case

Run `python3 -B stream_cost.py`, `python3 -B stream_cost.py --balanced` and `python3 -B layout_check.py` from this directory. Their saved outputs are `stream_cost.txt`, `balanced_cost.txt` and `layout_check.txt`. All 262,208 combinations of block length and permitted history satisfy the layout bounds. The split check covers 2,224 lengths and histories per variant. The patch has direct serial-state and output tests for tiny windows, overlap, all stride remainders, accepting prefixes and suffixes, every-byte output, multibyte strings, callback interruption, multiple blocks and unsigned mask cutoffs.

The original split can use three chunks where two suffice at lengths 8,192 − 2h + 1 through 8,192 − h, with h the history length. It remains correct. `stream11-balanced.patch` is an optional incremental change **after** `stream11-all.patch` that reserves history when splitting and updates the seam test. It avoids this additional chunk in the static checks. It changes the ordinary long split locations slightly while leaving all modeled block counts unchanged. Freeze the original for the initial benchmark, then use the adjusted split if the design advances.

No Rust build or timing was run by this reviewer. The parent coordinates execution. The prototype passed rustfmt, diff whitespace, and forward and reverse patch checks. The optional adjustment passed its application check.

The parent’s saved `../stream11-test.log` subsequently showed all 307 unit tests passing, including both added tests, on the original prototype. This does not cover the optional split adjustment.
