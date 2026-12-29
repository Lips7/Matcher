# Two packed ends for expression candidate verification

**Keep this as a separate comparison with quad9.** The old verifier rechecks every matching byte. The first-four-byte patch captures most of the opportunity. The remaining candidate work is concentrated in five- to eight-byte words. The alternative here compares two possibly overlapping packed words. It also replaces per-word byte allocations with a single middle-byte pool. A speed change cannot be attributed to either change alone without an ablation.

The standalone ends.patch targets the proof8 source in matcher_rs/src/search/quads.rs and includes a differential test. The patch also applies to ninth/metrics with a two-line offset in the test hunk. It replaces the verifier independently of quad9. The hash, chain insertion order, input ordering, probe tables, candidate budget and resume decision remain unchanged. No checkout was edited for this review. Rustfmt parsed the changes and a patch dry run succeeded. The Rust code and tests have not been compiled here.

## Proof and limitations

* At construction each four-byte part stores a mask and a masked key. The mask clears bit 5 only for a folded ASCII alphabetic key byte. For an ASCII letter the two byte values sharing the remaining seven bits are its upper and lower case forms. For every other byte all eight bits must match. This preserves punctuation pairs such as [ and { and keeps every non-ASCII byte exact. Hash collisions never establish equality. The ordinary exact mode also retains every bit.
* The first four bytes are already required to hash each queried offset. At length four the first comparison settles the whole word. For longer words the input length check precedes the last load. At lengths five through seven the two equalities overlap without a gap, and at eight they abut. Beyond eight the middle slice is compared with exact or ASCII-insensitive semantics. The two parts may split a UTF-8 character. Only slices of bytes are compared. A full spelling still starts and ends at valid character boundaries.
* In either mode the same pattern ID and exclusive byte end reach the existing subscriber callback. A folded hit still needs raw-scope verification and guards in the correct source or projected view. Retirement stays in the callback after all owners have accepted. Neither a rejected spelling nor a rejected guard can mark a pattern complete.
* Quads accepts at most 512 spellings of at most 64 bytes. The pool contains at most 28,672 bytes. A checked u16 offset identifies the middle of a long word. When a dictionary exceeds an encoded limit the plan constructor returns None. There are no unsafe loads. Short inputs, overlapping prefixes, candidate-density fallback and window seams retain the original logic.
* check.py exhausts 131,072 key/input/mode byte comparisons and all 61 width partitions independently of Rust. The added Rust test covers truncated and extended inputs, mixed case, punctuation and mutations at each byte, including high-bit flips. Keep the existing all-backend overlap test and run the full semantic oracle if integrating.

## Evidence

The offline replay in candidates.py uses the nine western mixed-expression fixtures and their original UD inputs. It builds the twelve VBMI pair tables and the 4,096 hash chains from sorted distinct spellings, traverses the whole normalized view, and compares full matches against independent substring searches. It models the work of a complete evidence walk. Actual find and witness searches can finish before this walk or take shortcuts. Lookup counts are logical, independent of speculation or compiler code generation.

| Rules, input | Rows | Candidate starts | Entries checked | 4 bytes | 5–8 bytes | 9+ bytes | Full matches | Already retired | Guard checks | Both edges ASCII or absent |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 32 short | 1,143 | 1,191 | 1,459 | 617 | 773 | 69 | 1,001 | 0 | 560 | 556 |
| 32 medium | 675 | 4,202 | 5,280 | 2,322 | 2,597 | 361 | 3,580 | 0 | 2,229 | 2,193 |
| 32 long | 181 | 11,798 | 14,509 | 6,245 | 7,395 | 869 | 9,900 | 5,936 | 1,886 | 1,874 |
| 256 short | 1,143 | 3,334 | 4,620 | 1,261 | 2,841 | 518 | 2,337 | 0 | 1,875 | 1,856 |
| 256 medium | 675 | 11,752 | 16,603 | 4,396 | 9,941 | 2,266 | 8,334 | 0 | 6,799 | 6,708 |

The three width columns break down length-eligible hash-chain checks. Quads passes through one modeled density fallback on the 256-rule medium panel. Candidate and entry counts there stop at the handoff. Full matches and guards cover the entire row including the remaining DFA suffix. All 256-rule long rows exceed the sparse gate and are excluded. The inputs reuse dictionaries at different widths. The 32-rule lists are prefixes of the 256-rule lists. These observations cannot estimate the fraction of real traffic on these paths.

In the 32-rule long rows, 84 of 181 documents need only ASCII case changes. The remainder use a projected view. The 9,900 exact spelling matches break down into 6,171 of width four, 3,536 of width five to eight and 193 longer. Guarded targets are counted after raw checks and existing retirement, with equal conditions merged per scope. The model uses Python alphanumeric or underscore for adjacent scalar classification. The observed 1,886 calls include 506 rejections. Only twelve involve a non-ASCII neighbor. A separate guard optimization would touch far fewer events than exact verification.

The original bytewise case-insensitive comparator would check 70,057 pairs of bytes. The masked head saves 57,403 of these in exchange for fixed work per candidate. It leaves 8,127 suffix tests involving 12,654 byte comparisons. The two-ended candidate replaces them by 8,127 packed tail checks and only 194 middle tests involving 409 byte comparisons. A second four-byte load can cost more than a one-byte suffix, and an early mismatch can be cheaper in the original loop. A production decision needs direct timing against the head-only implementation.

## Memory model

On conventional 64-bit Rust targets a fat slice pointer occupies 16 bytes. Estimated entry sizes are 24 bytes for the original Box plus link, 32 bytes for the masked head plus boxed tail, and 24 bytes for two inline parts with offset, length and link. On 32-bit they are 12, 20 and 24 respectively. Payload estimates add each stored word, each post-head tail, or each post-end middle plus one pool descriptor per dictionary. Counts exclude the unchanged hash table, SIMD masks, vector headers, allocator overhead and capacity rounding. Verify layouts in the actual target build. The table counts a set of nine dictionaries once.

| Rules | Distinct spellings | Original x64 | Head x64 | Two ends x64 | Original 32-bit | Head 32-bit | Two ends 32-bit |
|---|---:|---:|---:|---:|---:|---:|---:|
| 32 | 403 | 11,958 | 13,570 | 9,883 | 7,122 | 8,734 | 9,811 |
| 256 | 2,297 | 69,538 | 78,726 | 56,002 | 41,974 | 51,162 | 55,930 |

For 32 rules the retained spelling buffers fall from 403 full words or 280 nonempty tails to at most nine nonempty pools. For 256 rules they fall from 2,297 or 1,802 to at most nine. The number of allocations during construction also depends on vector growth. The 32-bit footprint penalty and the greater complexity deserve a direct tradeoff against the simple head-only patch.

## Replay

Run these commands from this directory. The recorded assembly check is bound to the original binary addresses and inspects no other machine code. The candidates script requires the original staged panels but does not download files.

```sh
python3 -B check.py
python3 -B candidates.py --scratch /workspace/scratch --repo /workspace/Matcher
python3 -B assembly.py /workspace/scratch/batchlab
```
