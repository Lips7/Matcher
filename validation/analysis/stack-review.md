# Ordered scan stack audit on 4c093421

**Recommendation** — Prefer guard6 for containing stack growth on witnesses, first results, unfiltered scans, expression fallbacks and interleaved drains. For the newly admitted filtered exhaustive literals its existing six-lane scanner takes *more* stack than union6. If the 341-column design wins in broader timings, preserve the existing small buffer for FIRST and the final batch drain by giving ordered a const capacity. Both FIRST result types already have separate monomorphs.

## Binary evidence

Run `python3 stack-frames.py /workspace/scratch/batchlab > stack-frames.txt` from this directory. Only static inspection of the three existing x86-64 ELF workers. The output records SHA-256, symbols, call chains, instruction addresses and probes. It reads GNU nm symbols, readelf frame information and relocations, then resolves objdump direct and RIP-relative linked calls. Sizes include saved registers and the return address. Parent depth is taken at the call site, with a tail jump reusing the caller's return address. In particular, Index::earliest_pattern tail-jumps into Table::earliest, so its own peak 272 bytes do not accumulate. Matcher::match_ids_into aligns RSP down to 32 bytes after six pushes, then subtracts 0x560. Its contribution is 1,440 or 1,456 bytes, shown at the upper value.

| Frame alone, bytes | bounded | union6 | guard6 | 4 KiB probe stores, in order |
|---|---:|---:|---:|---|
| ordered, () or usize | 400 | 8,384 | 400 | 0 / 2 / 0 |
| ordered, (u32, usize) or Option<usize> | 416 | 8,400 | 416 | 0 / 2 / 0 |
| ordered, Hit, Match or bool | 432 | 8,416 | 432 | 0 / 2 / 0 |
| scan_lanes, four ordered cursors | 176–240 | same | same | 0 / 0 / 0 |
| PlainBlocks::visit_ends, false | 16,752–16,816 | same | same | 4 / 4 / 4 |
| PlainBlocks::visit_ends, true | 16,816–16,864 | same | same | 4 / 4 / 4 |
| scan_lanes, six block cursors | 160 | same | same | 0 / 0 / 0 |
| Compiled::batch_proofs | 14,288–14,384 | same | same | 3 / 3 / 3 |

Theoretical four-lane storage rises from 8 × 24 = 192 bytes to 341 × 24 = 8,184 bytes. Actual delta is +7,984 bytes in all seven ordered frames after alignment and spill differences. In union6 the pair-returning prologue at 0x3c5930 pushes six registers, subtracts 0x1000 and stores zero at RSP twice, then subtracts 0x98. The two explicit probe stores happen even if the first byte hits. MaybeUninit avoids initializing every slot. A frame spanning 8,400 bytes occupies parts of three or four 4 KiB pages depending on entry alignment. Probe counts do not estimate page faults or full-page writes. The old six-lane buffer accounts for 6 × 341 × 8 + 48 = 16,416 bytes before spills. The batch evidence arrays account for 64 × (24 × 8 + 16 + 8) = 13,824 bytes before spills.

## Concurrent frames, through the inner lane loop

These are examples from the indicated library entry through scan_lanes, including the inner loop. They exclude the host, any higher wrappers, unresolved visitor calls, allocator and error paths. No dynamic watermark or universal upper bound is claimed.

| Active path | bounded | union6 | guard6 |
|---|---:|---:|---:|
| Compiled::find → earliest_pattern → earliest → ordered | 1,216 | 9,200 | 1,216 |
| Compiled::is_match → first_pattern → Backend::find → ordered | 1,104 | 9,088 | 1,104 |
| append_find_all → visit_plain, newly admitted >64-ID filtered distinct | 1,568 | 9,552 | 18,016 |
| match_ids_into → visit_plain, same case, upper alignment | 2,464 | 10,448 | 18,912 |
| Batch literal drain, find / IDs / all | 1,408 / 1,488 / 1,632 | 9,392 / 9,472 / 9,616 | same as bounded |
| Batch expression evidence drain, find / IDs / all | 15,824 / 15,936 / 16,000 | 23,808 / 23,920 / 23,984 | same as bounded |
| Batch find_all mixed raw-expression fallback with ordered replay | 33,264 | 41,248 | 33,264 |

- The FIRST rows apply only when ordered actually runs. Earliest unfiltered scans require at least 64 remaining bytes and maximum width at most one quarter. The filtered FIRST path needs at least 128 remaining bytes, width at most one eighth, a candidate in the leading eight, no hit in its 16-byte probe and common candidates. The contiguous and selective loops avoid the enlarged frame. Refinement follows the return from ordered.
- The guard6 distinct path uses the existing 16,864-byte closure #6 frame. It adds four page probes on newly eligible inputs. Its tail under 64 bytes can have at most 63 bytes of overlap, below the filtered ordered threshold of 128. Literal overflow at 64 bytes or more goes to replay_literals. Thus the newly admitted filtered path cannot stack ordered on top of the large buffer. Existing unfiltered tiny tails can, for example 63 trailing bytes and a 4-byte pattern allow a 66-byte scan. 
- In search/batch.rs, BatchDfa::scan drains at most three remaining rows serially through finish_ordered. Each enters ordered separately. This cost is neither four nor 64 simultaneous frames. The unordered witness modes skip this drain. Batch proof rows hold the tile while scanning, then finish ineligible rows after the interleaved scan returns.
- An eligible raw expression group with vetoes, multiple rules, no local anchors or quads and an unfiltered DFA can take the batch proof route with enough rows shorter than 384 bytes. A long additional row falls back to expression_positions. More than 341 accepting ends in a lane can force counted/evidence replay via occurrences. The linked chain is 384 + 14,352 + 560 + 576 + 16,784 + (416 or 8,400) + 192 bytes. It has seven explicit probes in bounded and guard6, nine in union6. The earlier six-lane loop and interleaved scan have both returned. This is a source-compatible chain, not a measured fixture. Do not combine proof_rows with a plain-literal fallback on the same matcher, since query/batch.rs excludes literal_queries. Other linked chains in the raw output illustrate call edges only.

## Constraints and lower-cost options

The source explicitly keeps the lane buffer and probes out of shorter scans in search/lanes.rs. The project sets 2,097,152 bytes for Node's Wasm build in matcher_node/package.json. I found no native per-query budget. This shell reports 8,192 KiB stack and 4 KiB pages. Neither is a guarantee for embedders, small thread stacks or other targets. The x86-64 frames here cannot be extrapolated directly to Wasm. Even bounded already has mixed fallback routes over 32 KiB.

If union6 is retained, the smallest source change is one shared fixed capacity of 256 entries (6,144 bytes, expected one explicit probe) or 128 entries (3,072 bytes, expected no explicit probe). Existing offline capacity.txt reports 18 and 110 replay rows, respectively, among 652 four-lane cases, compared with 0 at 341 and 477 at 8. At 128 the modeled total transitions exceed the old eight-column path, so simply shrinking every frame carries risk. For a stronger guarantee, make ordered const-generic over capacity, select eight for FIRST and finish_ordered and retain CAPACITY for exhaustive calls. Only the () drain needs a second instantiation if sharing all other existing result types. Avoid a runtime slice-length switch inside a single large local-array frame, which can still incur the probes on entry. If the goal is avoiding new probes outside expensive exhaustive work, guard6 already does that with the existing frames.
