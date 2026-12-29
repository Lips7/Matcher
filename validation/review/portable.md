# Independent review of 17cd04b8..bb6183af

I found no correctness blocker by source inspection. These notes supersede my prototype replay concern.

## Portability and edge cases

* The four-byte filter uses existing target gates and lane loads. Unsupported targets skip it. The build tables match the wrapping low bits of SSSE3 and Wasm SIMD (x−3y), AVX2 (x+y), VBMI (x−2y) and little-endian AArch64 NEON (x+13y). Explicit little-endian prefix hashing and exact verification handle ASCII case and collisions in punctuation or UTF-8. The maximum 512 entries fit the one-based u16 links. The backend loop in tests/unit/search/quads.rs can run zero iterations on an unsupported target.
* The three extra bytes cover shifted vector reads. Tail ownership excludes duplicate starts. On density fallback the first unchecked candidate rounds up to a scalar boundary, skipping only impossible continuation starts. Offsets are restored before guard checks. Per-spelling hit order survives the switch. Group eligibility excludes alternatives with a shared count above one where cross-spelling completion order matters.
* The joint normalization plan requires nonempty mappings, no ASCII initial keys and a representable BMP trie. Stable raw labels are retained. Source spans remain valid through equal-width single-scalar transitions. An irrelevant expansion resets state. A relevant expansion or width change requests projected replay, including mapped supplementary inputs. Guard checks use the adjacent mapped scalar at each edge. query/position.rs clears both IDs and ranges before replay. The focused normalized_input_labels_preserve_source_guards_counts_and_replay test asserts dispatch. The earlier random/adversarial.rs always includes ASCII initials and cannot establish that coverage.

## Further directions

No broad replacement is supported by the saved data. In probe_terms.txt the median simulated VBMI candidate share and fallback byte share are 17.50% and 79.36% for 19 novel medium dictionaries with two-byte minima, versus 4.07% and 0% for 23 ordinary medium dictionaries with four-byte minima. The panels differ and this is a selectivity diagnostic only. The portable multiply probe in ../probes/packaged gained just 0.32% geometric CPU on unseen single queries with 22.56% more build CPU. Blanket scalar aliases cost 17.35% more CPU on natural CJK.

One narrower experiment merits measurement. AVX2 sums are symmetric, so each reversed table in FoldedPairs duplicates a forward table. Benchmark omitting the six reversed lookups on native AVX2 while keeping build scoring identical. Other backends use asymmetric hashes.

The follow-up checker in ../scalars targets all-non-ASCII starts and passed 200,704 document–dictionary pairs. Its public API comparisons complement the unit dispatch assertion.
