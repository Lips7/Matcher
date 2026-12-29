# Packed verification review against 2fa419e0

**Advance ends10 alone to final validation. Keep live10 separate.** I found no correctness blocker in the packed comparison. Among tracked Rust source and test paths only search/quads.rs and its unit test differ. The patch matches ends9 byte for byte. At review time no complete ends10 comparison against the new baseline was available. I inspected existing sources, reports and archived samples without building or timing anything.

## Single queries

The ninth/ends and ninth/quads archives compare the two candidates separately against proof8. Both reuse the same A/A data. The 1,008 distinct single-query cells come from fresh/confirm/hold-eval, rules-eval, vector-first/all and outside-first/all. CPU changes are geometric means of process-pair medians. Reused documents and vocabulary limit generalization.

| Set | Cells | Both ends | Head only |
|---|---:|---:|---:|
| All singles | 1,008 | −10.53% | −7.54% |
| Raw vector expressions | 288 | −7.82% | −3.92% |
| Mixed small | 108 | −13.05% | −11.74% |
| Plain literal controls | 108 | +0.26% | −0.28% |

Both ends reduced CPU on 893 medians and both process pairs in 785 cells. Seven cells cleared the two-clock screen downward and none upward. Per-document weighted CPU fell 8.30%. The four contract means ranged from −9.83% to −11.14%. The largest regression, German short mixed-small find, split +181.78% and −12.18% CPU with wall down in both. Retain it in the aggregate and check its repeat. A/A wall noise was high. The head-only difference is indirect and includes storage and layout effects. Require the same direction on current raw and mixed singles, review inactive controls, and use the independently registered public-document holdout before generalizing.

## Safety and cleanup

* Only a folded ASCII letter clears bit five. With the other seven bits fixed there are exactly two valid cases. All punctuation and every non-ASCII byte remain exact. Little-endian conversion is consistent. The unmodified input head must reach verification, even though the hash itself forces bit five. Name Part more specifically, for example MaskedQuad, and document this invariant.
* Four input bytes are available at every queried start. A checked prefix bounds the final load. Lengths 5–7 overlap, 8 abuts, and longer keys compare the complete middle. Outer chunks can split UTF-8 scalars. The complete byte comparison precludes a false continuation-byte start. The separate Continuations probe, chain order, density handoff, hit ranges, early break, source checks and guards are unchanged.
* The 300-test ends9 log includes the direct width sweep. Add an end-to-end collision test with abcdxwxyz and abcdywxyz, plus abc猫犬xyz splitting both outer chunks. Exercise case variants and a middle mismatch before and after dense fallback. The current periodic alphabet makes many pool slices share identical prefixes. Rerun the final tree's normal suite.

## Storage and retirement

At most 512 × 56 = 28,672 middle bytes fit a checked u16 offset. For n entries let S be the sum of min(length, 8). Conventional 64-bit entry sizes stay at 24 bytes, changing retained payload by 16 − S bytes. On 32-bit targets 12 becomes 24, costing 8 + 12n − S bytes. The largest 48-entry Wasm SIMD table adds at most 392 bytes. These are layout estimates before allocator rounding. A single pool removes per-word allocations.

live10 correctly keeps sibling IDs separate and carries its 64-byte bitmap across fallback. It adds a second scanner specialization and a probe per chain entry. The earlier long-row model could avoid 5,936 callbacks but adds 4,609 probes and mostly skips inexpensive short matches. Specialized retirement reaches a narrower set of full scans. Require a direct combined-versus-ends comparison, including low-repeat long rows and ordinary single-query controls, before accepting its complexity.
