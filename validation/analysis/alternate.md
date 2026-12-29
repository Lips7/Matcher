# Next single-query experiment on dce04715

I would test a generated UTF-8 index for the **first non-ASCII normalization key**. It changes one shared operation before the scanner. The result is the exact first source byte requiring full normalization, so none of the output contracts or compiled subscriber layouts change.

## Why this route

In `views/mapping/mod.rs::changed_suffix`, `untested` can retire sparse blocks with a coarse SIMD filter on supported machines for inputs of at least 128 bytes. In the remaining text and on shorter inputs, an 8-byte word with two UTF-8 leaders ends the word loop. Every subsequent scalar, including ASCII, is decoded and tested against the 2.2 MB global scalar mask until a key is found. This favors very sparse or all-ASCII input. It leaves repeated work on ordinary multilingual messages and paragraphs. A first key near byte zero leaves little to save.

I counted source text once per language and length for mixed dictionaries in the ordinary, novel and natural panels (`horizon/scope-log/ordinary`, `continuum/unstable/novel`, `rethink/mine/compounds`). Each row counts non-ASCII leaders through the first actual key inclusive. The coarse column models the lead plus the top three bits of the second payload byte. The pair column keeps all six bits. These are static opportunities across the source panels. Actual route use and elapsed savings still need measurement.

| Panel | Docs | ASCII only | Leaders | Coarse | Pair | Docs with a key |
|---|---:|---:|---:|---:|---:|---:|
| Ordinary short | 762 | 420 | 628 | 51 | 33 | 29 |
| Ordinary medium | 450 | 135 | 1,872 | 83 | 46 | 45 |
| Novel short | 1,338 | 449 | 2,142 | 679 | 262 | 252 |
| Novel medium | 825 | 135 | 5,643 | 1,220 | 235 | 232 |
| Natural short | 922 | 0 | 17,757 | 5,714 | 1,934 | 284 |
| Natural medium | 600 | 0 | 61,444 | 16,476 | 4,816 | 224 |

## First patch

* Generate the index in `build.rs` directly from `NON_ASCII_NORMALIZE_KEY`. This is an input predicate, including expansions to ASCII such as ß. The output predicate `NON_ASCII_FOLD` cannot substitute for it.
* Index a 4,096-byte table by `((lead & 63) << 6) | (second & 63)`, widening before shifting. Zero excludes a key, one accepts a two-byte key, two delegates to the existing exact scalar test for four-byte candidates or overflow. Values 3 through 255 select a 64-bit third-byte bitmap for a three-byte prefix. The present map has 101 three-byte prefix rows, about 4,904 bytes total before alignment. Generate overflow fallback to remain exact as the map grows.
* Specialize only `bits == NON_ASCII_NORMALIZE_KEY` after `untested`. Keep the existing ASCII check, SIMD skip, multi-stage and other transforms intact. Enumerate each leader in the current 8-byte word by clearing the lowest set bit of the existing lead mask. Check the original valid UTF-8 slice at that offset, including any continuation bytes crossing the word boundary. Return the first exact hit. Resume the existing scalar tail at `ceil_char_boundary(offset)`. No unsafe access or output allocation is required.
* Separate trial if counters justify it. In `query/position.rs::joined_proofs` an unsuccessful `only_ascii_case_changes` check can be repeated by `scan_folded` and `Projected::folded`. Reuse the known offset only on the identical input span for a full scan. Keep ASCII folding of the projected prefix and exact raw subscriber checks. Never force a witness window or early `find` proof to inspect the entire document, or reuse a split for a resumed slice.

The first trial reaches folded positional and presence paths, literals and batch eligibility where they already request this exact predicate. `is_match` may stop early. `find` needs the earliest source span. `find_all` and IDs may require the whole input. Sharing exact source classification avoids having to unify those stopping conditions. Measure invocation rates by API and actual route before attributing gains.

## Counterexamples and decision

A trigger-only candidate index is a weaker next trial. I modeled one required segment per rule by minimum maximum posting count, breaking ties by fewer alternatives and longer shortest spelling. The normalized lexical model ignores counts, guards and raw restrictions. In the western mixed short panels, 945 of 2,286 rows had no trigger, of which 777 already missed every term. Medium added only 24 new negatives in 1,350 rows and 1,089 rows needed multiple distinct omitted checks by scope and spelling. Natural medium head dictionaries retained 21,168 of 21,175 terms. This makes a second pass expensive on paragraphs. The current anchor planner already narrows nominations.

Earlier `archive/matcher-horizon` work reused a known prefix during projection. `archive/matcher-ongoing-01` tested density signals and prefix precision and optimized aligned projection. Its signal experiment lost 17–26% on three sparse paragraphs. The proposed index targets the scalar remainder directly without predicting density. It can still lose on dense CJK from the per-leader bit loop, particularly when the scalar mask already fits in cache. Include a control that enumerates leaders with the existing exact scalar test to separate traversal from table value.

Verify all Unicode scalars against the generated mask, plus first-key offsets around 8, 16, 64 and 128, sparse ASCII tails after a dense word, and expanding, deleting and guarded raw aliases. Compare release A/A then paired old, traversal-only and indexed runs across all four APIs, short and medium first. Collect classifier entries, bytes retired, dense handoffs, scalar probes, first-key offsets and duplicate probes in a separate diagnostic build. Retain only with reproducible end-to-end gains across held-out panels, checking ASCII and early witnesses, dense and sparse tails, binary size and non-SIMD fallback. No benchmark or build was run for this proposal.

## Trial artifacts

From this directory, `python3 utfkey-counts.py` and `python3 anchor-counts.py` reproduce both source counts in the workspace. The corresponding `.txt` files store their outputs. Use `--scratch PATH` for a relocated data root and `--mapping PATH` for the checkout's `matcher_rs/process_map/NORMALIZE.txt`. UTF-8 counts deduplicate panels by language and size. Anchor counts include each tested dictionary independently.

Apply exactly one of `leaders-all.patch` and `utfkey-all.patch` to dce04715. The former retains scalar verification for every lead. Both specialize only the exact non-ASCII normalization input-key mask. Apply `utfkey-tests.patch` separately on either. It checks every valid scalar at the final byte of a dense word and tests unmapped prefixes before two-, three- and four-byte keys. Run `cargo test -p matcher_rs --lib normalization_key` to exercise both focused tests. Rustfmt and whitespace checks passed. Cargo checks and timing are pending separately.
