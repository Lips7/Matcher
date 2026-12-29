# Sparse edits in folded views

**Trial views11 on 32351e04.** A single non-ASCII normalization key makes both folded view builders process the remaining suffix with the general edit iterator. It looks up each scalar after trimming stable trailing ASCII blocks and writes each subsequent ASCII capital separately. After an expansion or width change the positions builder records each such write plus any intervening copied span.

## Algorithm and contract

Keep the borrowed path and first-key test unchanged. Emit only mapped non-ASCII scalars from the remaining suffix, then lowercase the finished string once. Resume the existing NON_ASCII_NORMALIZE_KEY search after the first key. The next probe starts at least 64 source bytes after the preceding probe began. Walk intervening scalars directly in a dense cluster. This bounds scanner startups to one per block plus a tail with constant extra state. No new tables, target intrinsics, unsafe code, dispatch gates or query caches.

The build script generates both predicates used by NORMALIZE_ASCII_FOLD_SAFE. ASCII changes are exactly A–Z to a–z. No replacement emits uppercase ASCII. Lowercasing the assembled string therefore preserves every normalized byte. NON_ASCII_NORMALIZE_KEY tests the input key, including ß → ss. NON_ASCII_FOLD alone would miss expansions into ASCII.

ASCII edits preserve byte displacement. The existing append_edits still breaks identity for every width change or multi-scalar replacement, even ß → ss with two bytes on each side. A copied span describes displacement only. In scan_folded the raw check still compares input with the remapped raw word or owned view slice. Raw and transformed boundaries retain their respective strings. The compact view consumer of Projected::copied is a separate path. Witness windows, counts, retirement, late vetoes and scalar-prefix recovery remain unchanged.

## Reach

The 43.05% in tenth/general-review.md counts all work in 198 case-variety ID and complete-position single cells at joint9 side-B costs. The 27 likely ASCII-folded sets among 33 account for 1,978,527 of 2,218,099 ns when assigning one document per cell. Weighting each cell by the fraction of rows needing projection gives 1,015,461 ns across case-variety, 45.8% of that family's total. Weighting by changed suffix bytes gives 727,345 ns. For all 774 ordinary cells these proxies are 1,476,397 and 1,078,131 of 5,152,956 ns. Both include the rest of the query. Neither measures normalization or production frequency.

The census walks each dictionary/document pair once before shortcuts. The syntax filter models the archived fixture grammar and ASCII-folded planning test. A plan fallback, early exit, scalar prefix, chunking or batch specialization can change actual work. Ordinary includes 27 case, 24 rules and 18 western eligible dictionaries per band. Case short and medium row counts agree with eighth/case-review.md.

| Family | Projected / eligible rows | Suffix bytes | Current scalar walk | Trial scalar visits, VBMI / portable | Current / trial spans |
|---|---:|---:|---:|---:|---:|
| Case short | 177 / 3,429 | 10,575 | 9,831 | 2,904 / 2,904 | 330 / 168 |
| Case medium | 249 / 2,025 | 53,340 | 50,886 | 2,811 / 13,344 | 1,935 / 354 |
| Case long | 291 / 543 | 868,284 | 838,716 | 17,475 / 460,902 | 31,119 / 1,653 |
| Ordinary short | 411 / 8,763 | 23,449 | 21,741 | 5,684 / 5,684 | 970 / 492 |
| Ordinary medium | 595 / 5,175 | 125,104 | 119,746 | 5,937 / 25,476 | 5,765 / 1,038 |
| Ordinary long | 641 / 1,345 | 1,941,116 | 1,882,292 | 37,089 / 843,858 | 90,001 / 4,759 |

Current scalar counts omit preflight and the initial prefix check and account for trailing trim. Trial counts add explicit iterator visits to modeled probe decodes, including redundant key checks. VBMI uses 64 lanes and the generated lead/successor classes. Portable uses the existing word filter with no architecture-specific prefix scan. Its fallback decodes the rest scalarly on two or more lead bytes in an eight-byte word. Counts omit SIMD and word operations, allocation, copy and lowercase costs. Across ordinary inputs, 69,805 ASCII edits become a bulk operation. The 4,382 non-ASCII edits remain. Stored ranges fall from 96,736 to 6,289 for a full positions projection. Actual buffer capacity and allocations depend on reuse.

German alone supplies 27,663 of 31,119 long case spans. Portuguese, Romanian and Swedish together contribute 497,802 suffix bytes even though the latter two retain identity offsets. Dutch has no projected case rows in that band. In the non-UD holdout a JNI page repeated across four dictionaries accounts for 4,204 → 52 spans. Git and GTK short messages offer little span benefit. PyO3 and Vim contain no active rows.

## Decision and checks

Measure this independent change before adding an output cache. It complements the borrowed-input experiment in eighth/case-review.md. Earlier leaders and utfkey trials studied preflight, which this patch leaves unchanged. Projected::aligned cannot represent the 99 long case rows with changed widths or expansions. Streaming a DFA over fragments would need to preserve crossing matches, overlapping counts and guards across each boundary.

Check complete single IDs and positions first, then first-result, witness, short batch and dense Unicode controls. Sample German plus Portuguese, Romanian or Swedish to separate span compression from scalar work. Check Dutch and ineligible Greek/Russian sets for unrelated layout effects. Dense Unicode with adjacent keys and very short tails can pay extra scanner startup and bulk lowercase costs. Affected short rows are only 5.2% of eligible case short inputs. No speed or cross-target gain is assumed.

## Replay

The detached trial tree uses 32351e04e4a66b791b19a533964e01e17bae47d6. views11.patch is source only, views11-tests.patch is tests only and views11-all.patch combines both. The scripts read the pinned mapping and staged scratch files directly. No worker, build or timing was run. validate.py compares normalized bytes and every scalar endpoint with a direct per-scalar oracle, modeling the scanner contract. The Rust tests in the patch remain unexecuted.

```sh
cd /workspace/scratch/ongoing/eleventh/views
python3 -B validate.py | diff -u validate.txt -
python3 -B exposure.py | diff -u exposure.txt -
git -C trial diff --check
git -C trial apply --reverse --check ../views11-all.patch
sha256sum --check manifest.sha256
```

For a fresh tree, replace trial with a detached checkout of the pinned revision and apply views11-all.patch. exposure.py accepts --repo, --scratch and --runs for alternate local paths. validate.py accepts the checkout path as its first argument.
