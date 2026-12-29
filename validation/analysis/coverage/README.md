# `changed_suffix` prefix census

This is a read-only, content-free census of the input windows named by the eleventh iteration's frozen `probe`, `exposure`, `reading`, and `vocab` plans. It does not run the matcher, build code, or measure time. The Python script reads local `.docs` files and the pinned normalization map, but writes only content hashes, dataset labels, lengths, and counters. There is no document payload in this directory.

The source reference is the `archive/matcher-ongoing-10` tag at `fe03d5a3697b869f7bb7add72bc8b68e10f74820`. The `prefix.rs`, `mapping/mod.rs`, `views/mod.rs`, and `build.rs` files in the current checkout match that tag; the normalization-map SHA-256 is `213d1eb579b7b88cdd1ddf6eb20234c66d3a958b58e8c07bfc799ab85dae3ca3` both in the tag and current tree. Inputs came from 403 probe datasets, 316 exposure datasets, 27 book datasets, and 27 vocabulary datasets. The vocabulary panel resolves to `/workspace/scratch/ongoing/twelfth/vocabulary/prepared/data`, as recorded in its measure script.

## What the code actually scans

`mapping::untested` calls the prefix scanner only for strings of at least 128 UTF-8 bytes and one-bit masks (`mapping/mod.rs:178-190`). On x86 it chooses VBMI only when VBMI, BW, and F are all detected; otherwise it chooses AVX2 when available; without either it returns offset zero. AArch64 uses NEON. The high-level `folded_parts` route first excludes ASCII input and then calls `changed_suffix` with `NON_ASCII_NORMALIZE_KEY` (`views/mod.rs:84-92`). Other mapping/projection paths pass stage masks to `may_change`/`untested`; the census does not claim that each document took any one such path. Composite masks are not SIMD-eligible because they fail the one-bit check.

The block strides are confirmed directly from the scanner closure types and `base += N - 1` in `prefix.rs`: VBMI uses a 65-byte window for 64 candidate starts, AVX2 uses 33 bytes for 32 starts, and NEON uses 17 bytes for 16 starts. A block is sent directly to the ordinary scalar walk when the coarse first-byte/second-byte classes have more than `(N-1)/8` candidates: thresholds are 8, 4, and 2 respectively. Candidate hits are still checked against the exact scalar mask. The generated prefix table classes are reproduced from `NORMALIZE.txt` using the same UTF-8 lead plus high three second-byte bits as `build.rs:223-235`.

The script models three one-bit masks separately:

- `nonascii_normalize_key`: source scalars that have a normalization mapping and are non-ASCII. This is the exact mask used by `folded_parts`.
- `nonascii_fold`: non-ASCII normalization keys whose replacement still contains non-ASCII. This is a mask-level scenario, not a claim that a current high-level call passes this bit by itself.
- `normalize`: the full `Transform::NORMALIZE` key table, including ASCII uppercase keys. The scalar model for this mask uses the ordinary character walk, because `changed_suffix` only uses its 8-byte lead-byte loop when the mask has no ASCII-stage bits.

The input condition is deliberately broader than “key found”: every non-ASCII document is included as a conditional input when the relevant path and mask are used. Thus no-key documents are counted. `query_transform` and call frequency are not recoverable from document text or the plan's API label; the counts are logic coverage and potential work, not observed runtime invocation counts.

## Findings

Across the plan rows there are 51,306 document observations and 7,150 distinct document hashes. The same text is often paired with several dictionaries/contracts, so row counts are not independent documents. There are 38,948 non-ASCII observations; 18,750 of those are at least 128 bytes and would satisfy the scanner's size condition if a matching one-bit path ran. `reading` and `vocab` each have 108 unique hashes, and all 108 overlap exactly; they are repeated windows from the same three book sources, not independent prose evidence.

For the primary `NON_ASCII_NORMALIZE_KEY` scenario, the long non-ASCII rows produce these model outcomes:

| Scanner | Dense-block scalar fallback | Dense fallback with no key | SIMD finds an exact key | No key by end |
|---|---:|---:|---:|---:|
| VBMI, 64 starts | 3,368 | 2,274 | 5,252 | 12,343 |
| AVX2, 32 starts | 3,461 | 2,316 | 5,222 | 12,343 |
| NEON, 16 starts | 3,656 | 2,411 | 5,140 | 12,343 |

These are repeated document observations. The unique-text counts for dense fallback are 713, 731, and 783 respectively; the separate `fallbacks.tsv` provides unique-text counts for each outcome and group. The narrower strides trigger the density cutoff more often in this sample, but this is not a cycle comparison.

Notable no-key/high-density cases in `probe`:

- `probe:ja`: 540 long observations (90 unique texts) have no `NON_ASCII_NORMALIZE_KEY` hit, and all 540 cross the density limit and fall back immediately for all three widths. These are false-positive candidate classes from the coarse UTF-8 prefix table.
- `probe:ka` and `probe:ta` also have long no-key runs that always hit the density fallback: 208 observations/104 unique texts and 172/86 respectively.
- `probe:ar`: 594 long observations (99 unique texts) have no key but no dense block. The vector scan proceeds through the available blocks and the remaining tail is scalar. Avoiding dense fallback does not mean the path exits early.

Some text groups do reach an exact key through the SIMD candidate path. For `probe:zh`, all 528 long observations (88 unique texts) do so under `NON_ASCII_NORMALIZE_KEY` at each width with no density fallback. For `probe:ru`, 873 of 891 long observations (97 unique texts) do so with VBMI and NEON; AVX2 has 855 hits and 27 density fallbacks. Book/vocabulary windows also commonly hit under the generic `NORMALIZE` model, though those two panels are exact content duplicates.

The generic `NORMALIZE` table has more first-byte candidates because it also includes ASCII normalization keys. Its all-panel long-row density fallbacks are 3,436 (VBMI), 3,659 (AVX2), and 4,132 (NEON); it still finds exact keys in 12,267, 12,059, and 11,608 rows. `NON_ASCII_FOLD` has its own smaller exact-key set, and should not be conflated with the primary `folded_parts` call.

## Limits

The counts estimate candidate blocks, exact candidate verifications, and the scalar tail. They are not CPU cycles, and a SIMD “hit” is not evidence of a speedup. The census treats every non-ASCII document as a potential input to each mask scenario, but actual calls depend on the compiled query's transforms, API path, and document reuse. It does not infer how often `changed_suffix` runs in a real benchmark. The candidate tables and corpus line lengths are exact inputs to the model; source dispatch and line-level logical coverage are separately documented above.

## Reproduce

```sh
PYTHONDONTWRITEBYTECODE=1 python3 /workspace/scratch/ongoing/thirteenth/coverage/census.py
```

`documents.tsv` has one row per planned dataset/document observation, including hashes and per-mask scanner outcomes. `summary.tsv` groups row counts and unique hashes by panel, language, and declared length. `fallbacks.tsv` isolates dense fallbacks, exact hits, no-key cases, and unique-text counts. None contains document text.
