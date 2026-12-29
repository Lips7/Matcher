# Short literal probes and the fourth anchor byte

This is a static review against 9b9fdadf. I ran no Rust builds or timings. The two optional source patches are alternatives. Both accept the accompanying test patch.

## Recommendation

Test `lit7-hash.patch` first. The scanner already probes eight scalar starts independently and screens 64 starts per VBMI vector. Hashing all four bytes when every word needs at least four lets the existing scalar and vector verifiers discard redundant comparisons after the screen. No new language, text length, dictionary cardinality or collision thresholds enter the query. Keep the side table at 8,192 rows. I would drop wildcard replication and the alternative `lit7-full.patch` unless measurements point elsewhere.

A full four-byte product row is the top 13 bits of the low 32 bits of an odd product. For identical first three bytes and a different fourth, the difference is an odd constant times a nonzero byte difference times 2^24, modulo 2^32. At least one of the top eight bits changes. Unlike the current five-bit membership mask this also separates fourth bytes that differ by 32. Different three-byte prefixes still collide. Full verification is unchanged and the mask and table use the same product in construction, sampling, insertion, scalar probing and vector bucket lookup.

If any literal has three bytes the entire table keeps the old trigram product, preserving the wildcard fourth byte and EOF zero padding. The preferred variant computes the old trigram frequencies and anchor scores, using the as yet unassigned u16 row cursor for the selected trigrams' loads. Each term contributes exactly one and the dictionary already caps terms at u16::MAX. Resetting these touched cursors before row placement leaves the original contiguous insertion proof intact. Anchor offsets, the two work budgets, scalar edges, exact long-word verification and all match endpoints are unchanged. The approach adds a stored u32 multiplier, an eligibility pass and one cursor reset per term. A dynamic multiply or extra register pressure can outweigh the savings for already sparse starts.

## Static evidence

`lit7-count.py` simulates the existing VBMI admission, greedy mask assignment and starts on raw literals with widths 4–64. All 24 old real dictionary admissions agree with the archived `rethink/third/anchors.tsv`. Each simulated whole scan checks distinct matched IDs against independent byte containment. The table counts bucket entries visited in hypothetical complete scans. An entry can fail before comparing the spelling. The replay columns approximate documents exceeding a budget. The simulation counts work through the entire document, ignores dispatch outside Windows, omits EOF triple work and suffix alignment, and approximates immediate witnesses, scalar tails and fallback. None of the counts predict a wall time. Width cells with the same rules repeat the same dictionary.

| Panel with old and new approval | Documents | Entry visits, old → hash | Exhaustive debt, old → hash | Witness debt proxy, old → hash |
|---|---:|---:|---:|---:|
| Real short, 17 dictionaries | 1,936 | 4,613 → 3,987 | 3 → 2 | 262 → 156 |
| Real, all widths | 3,550 | 81,606 → 69,543 | 86 → 36 | 863 → 626 |
| Additional challenge | 6,272 | 108,063 → 87,494 | 229 → 64 | 762 → 432 |
| Ordinary | 1,806 | 11,344 → 11,178 | 0 → 0 | 8 → 16 |
| Confirm | 1,935 | 11,491 → 11,020 | 0 → 0 | 17 → 22 |
| Dense | 840 | 17,851 → 17,237 | 0 → 0 | 91 → 77 |
| Hold | 2,031 | 15,548 → 15,168 | 0 → 0 | 29 → 27 |

Real approved dictionaries still have 1,214 multi-entry probes, down from 11,400. Of 69,543 post-change entry visits, 69,216 have an identical four-byte anchor, leaving 327 potential gains from further dispersion. Only 17,679 are complete raw spelling hits. The next plausible filter would test other discriminating bytes at known offsets. The existing two-ended verifier already does this cheaply for 5–8-byte terms. Caching aggregate IDs per row cannot safely remove verification of longer spellings or reconstruct first endpoints when anchor offsets vary. Even suppressing repeated exact hits on the short panel removes at most 57 of 986 hits, as 929 document/ID pairs are distinct.

The candidate also changes dictionary admission. On the real panel, the excess checks per dictionary byte fall from .150 to .050 for el-common and from .2875 to .025 for he-common. Both now pass the .125 gate. Their 195 short documents would need 885 entry visits versus 1,641 had the old Windows table been used. The old shipping path used a different engine. Benchmark old dispatch directly. The new el-common table still breaches the simulated exhaustive budget in 21/75 medium rows and 24/24 long rows. de-frequent also newly passes in the ordinary panel. The unchanged lead gate excludes he-mid, he-rare, hi-mid and hi-rare. hi-common still exceeds the bucket budget.

The shorter `lit7-full.patch` uses four-byte pressure in anchor selection. It changes frequencies seen by the SIMD filter, admits hi-common with simulated debt in 72/75 medium rows, and pushes dense-panel SIMD candidates from 18,938 to 21,222 and witness debt from 91 to 102. Separate it from the effect of row dispersion.

## Historical checks

* `archive/matcher-rethink:validation/third/README.md` measured wider Windows admission on 288 real cells, with large gains for non-ASCII and a construction and ASCII cost. Preserve current density checks and control for newly admitted dictionaries.
* `archive/matcher-horizon:validation/partial-log/README.md` established the masked partial-vector and EOF behavior. The witness-log experiments support the current independent witness budget. The large-log gather experiment already exposed the cost of random access to a 64 KiB table.
* `archive/matcher-axiom:validation/probes/README.md` explored projected keys and multiplication for prefix probes. The present change retains anchor position, filter assignment and complete spelling checks across output contracts.

## Reproduction

In this directory, run each Python script with `python3 -B`. `lit7-count.py`, `lit7-triples.py` and `lit7-replica.py` produce the corresponding .txt files using archived /workspace/scratch data. In `lit7-count.txt`, transition labels always describe old → hash even for the full variant. `lit7-prepare.py` uses git show and rustfmt on scratch copies to regenerate `lit7-hash.patch`, `lit7-full.patch` and `lit7-tests.patch`. The test constructs 128 distinct key-plus-byte spellings including zero, low-five-bit collisions and EOF. It checks first and witness at scalar and vector offsets.

## Three-byte census

`lit7-triples.txt` deduplicates raw literal dictionaries within the 17–192 term and 3–64 byte bounds in the listed fixtures. Seven of 138 include a three-byte literal, a total of 98 terms among 11,992. There are none in the real or ordinary panels. All seven are historical burst, partial or row-recheck controls. This is a fixture census with a minimum-width bias, not a production prevalence estimate.

`lit7-replica.txt` compares one, four and sixteen rows per wildcard triple using the correspondingly shifted odd multiplier and the old anchor choices. Counts include the EOF three-byte probe. The seven controls together have 33,832 → 32,510 → 34,703 bucket entries in hypothetical complete scalar scans before budgets. Table entries grow from 488 → 782 → 1,958. All seven pass the dictionary excess-work test throughout. At four replicas the synthetic triple-heavy 128-word control improves 2,752 → 2,178, but the 128-word partial control worsens 14,828 → 14,866. Built-in en-128 and en-1024 increase excess checks from 1 to 3 and 298 to 401. en-4096 and larger still fail the budget. I see no basis for adding wildcard replication or risking the u16 cursor bound.

## Independent review of the companion patches

### AVX2 pair symmetry

`vector/hash7-all.patch` is algebraically exact. The first and last six pair columns have reversed inputs. Under wrapping byte addition the row index is identical under reversal for both 32- and 16-row AVX2 layouts. Every insertion uses a single chosen bit for all columns. The two halves therefore agree bit for bit even on hash collisions. Omitting the repeated conjunction preserves candidate masks, offset order, scan debt and every verified hit. Retaining the existing 12-column build also preserves its greedy bucket assignment. No other backend uses multiplier 1. Scalar test probes carry the explicit multiplier. Windows still uses all six tests on VBMI and five on the other architectures.

Production Quads selects AVX2 full when it is the fastest detected backend, for eligible independent expressions of 16–96 distinct spellings with at least one ASCII initial. On inputs of 4,096 bytes or more the sparse gate lowers the limit to 64. Slim follows full AVX2 under the same feature predicate and is only exercised directly in Quads tests. Continuations requires 64 rows, and uses the asymmetric hash. A default VBMI worker cannot demonstrate this speedup. The archived assembly census in `vector/counters.txt` shows 48 → 24 byte shuffles and 24 → 12 vector blends in all three full AVX2 instantiations. The new directed-mask equality test is an appropriate oracle.

### Shared stable scalar path

I found no semantic regression in `scope7.patch`. Its compiler guard admits stable joint raw spellings, a nondeleting single normalization stage and an existing Charwise trie. Only untouched characters acquire live direct labels. A changed input whose whole nonempty replacement is absent from the alphabet resets every trie suffix. All other relevant changes, including equal-width aliases, hand off at the source scalar start. Supplementary mapped scalars use the conservative handoff. Both dense and sparse walks report the same cut and traverse the original pattern ordinals and suffix chains. Consequently a live direct run has exact source spelling and source byte offsets. The raw guard reads original neighbors. The transformed guard takes the first or last normalized neighbor scalar, valid because replacements cannot disappear.

Before the cut, no live run contracts. Any later crossing match requires at most the longest spelling in original bytes plus four bytes of left context. Whole-prefix source endpoints are excluded from the replay, so counted suffixes cannot advance twice. A normalized expansion may still generate multiple legitimate overlapping occurrences with a shared source endpoint after the cut. The projected path retains them. The ordinary remapped case still requires per-pattern raw spelling checks.

The fresh labels add 128 KiB and a BMP traversal to each eligible group's build. The archived natural sample has 3,426 short or medium documents, zero edits, and just 318 skippable characters of 398,364. It is favorable for the new route. Counter-check misses in unrelated scripts, long ASCII prefixes, relevant changes near byte zero and near the end, many transformed guards, and sparse scalar tries over the dense-table limit. The current direct path bypasses the ordinary lead, pair and suffix skips. Reusing their original non-ASCII sets can miss aliases. Any ASCII-prefix optimization must establish both the absence of ASCII starts and that ASCII normalizes only to ASCII. Large mixed Charwise dictionaries exist beyond the DFA budget. An alias at the first non-ASCII code point must still observe its true left neighbor and absolute offset.
