# One scalar walk for stable mixed expressions

**Trial for separate measurement.** A self-contained NONE + NORMALIZE expression group can detect relevant changes in its existing scalar automaton. A full preflight is redundant if the transitions themselves certify source alignment. The main risk is losing the ordinary start filter on documents in a different language. Compare context-all and context-first separately by stratum before deciding.

## Implementation

scope7.patch applies to 9b9fdadf. It retains the compiler's existing joint-fold or combined selection, requires a scalar trie, stable raw spellings, exactly NORMALIZE and nonempty replacements, and leaves every raw and literal query on its existing plan. An extra label table points at the original trie. No second transition matrix, suffix lists, spelling copies or posting maps are needed. Both the dense and sparse walkers accept a label slice. The existing remapped dictionary keeps its own trie and direct same-width aliases.

* An unchanged symbol keeps its label. A changed symbol with a nonempty replacement entirely outside the index alphabet resets the automaton. A relevant change produces PROJECT, including a width-preserving alias. All mapped supplementary inputs conservatively produce PROJECT. A raw term is already stable, so a changed scalar cannot be required to complete it. Resetting on an irrelevant replacement cannot bridge two fragments.
* A direct hit consists entirely of unchanged scalars. Its original byte range therefore needs no correction, even if an earlier disjoint replacement changed width. Raw guards inspect source neighbors. Normalized guards inspect the last or first scalar of the adjacent replacement. The nonempty requirement makes this valid even on the hit immediately before a cut.
* A cut occurs at the source start of the first relevant edit. The existing continuation backs up one maximum pattern width plus a neighbor and rounds down to a UTF-8 boundary. Participating pre-cut scalars are unchanged. A crossing hit therefore starts within the retained prefix. Evidence ending at or before the cut belongs to the prior walk, and every occurrence involving the edited scalar projects past it. The same count, negative-fact, guard, source mapping and first-result code handles the tail. An idempotent unguarded presence mask can safely repeat a bit.
* The stable path runs only outside progressive witness windows and long retiring scans. Early positive witnesses return immediately. Any proof depending on a veto requires complete evidence. The existing first-result frontier remains in front of a potential full search. Batch proof rows need a byte DFA and reject these scalar normalized groups, leaving per-row proofs eligible.

## Reach and uncertainty

The archive 01 activation trace classifies the 48 original natural mixed dictionaries as 18 stable scalar, 15 stable prefix and 15 remapped. Archive 06 dense counters agree on both full contracts to the exact scalar step, including leading skips. The 18 eligible dictionaries use Arabic, Hebrew and Hindi. They span both frequency bands and 128, 512 and 2,048 rules. All 3,426 short and medium fixture rows are unchanged under normalization. The ordinary lead filter skips 318 of 398,364 scalars per exhaustive API on these matching-language documents.

| Contract | Short eligible rows | Medium eligible rows | Potential source bytes bypassed |
|---|---:|---:|---:|
| is_match | 2,076 | 0 | 163,932 |
| find | 2,076 | 1,320 | 757,560 |
| match_ids_into | 2,076 | 1,350 | 796,776 |
| find_all_into | 2,076 | 1,350 | 796,776 |

These counts estimate eligibility only. They total 12,324 of 13,704 calls and 2,515,044 source bytes. Thirty further medium find rows may fall through the frontier. The 126 potentially active cells carry 44.09% of single-document and 43.88% of batch baseline CPU on the 384 short/medium natural mixed cells, using one document per cell and median stack6 CPU per document. Including long rows reduces those shares to 6.10% and 6.32%. An earlier witness can save more work. SIMD can make even a whole preflight inexpensive.

The overlay costs 128 KiB and one pass over 65,536 entries at construction. The eligible transition tables range from 17,172 to 1,190,400 bytes. Building all inverse spellings is especially unattractive here. Arabic dictionaries have between two billion and 322 billion single-scalar combinations even before expansions. A full second automaton and spelling table would also duplicate established compile work. The raw witness lead skip is unsafe before detecting changes because a lead previously absent can itself produce the first term.

## Independent context controls

The separate context/generate.py generator produces 54 mixed fixtures with 18 untouched original dictionaries and 480 distinct intact UD sentences. Each dictionary receives one local, one Latin and one non-Latin fixture. Six strata each contain nine fixtures. The plans are disjoint, 108 first-contract cells and 108 exhaustive-contract cells. The counts in context/coverage.txt are fixture rows and reuse sentences across dictionaries. The dictionaries see zero relevant cuts in this holdout.

| Stratum | Rows | Text changes | Non-ASCII replacement | Possible leading byte | Term candidate |
|---|---:|---:|---:|---:|---:|
| Local short | 576 | 0 | 0 | 576 | 483 |
| Local medium | 360 | 0 | 0 | 360 | 318 |
| Other eligible script, medium | 360 | 0 | 0 | 0 | 0 |
| Spanish medium | 360 | 360 | 0 | 0 | 0 |
| Russian short | 576 | 576 | 567 | 0 | 0 |
| English ASCII short | 576 | 477 | 0 | 0 | 0 |

Other-script medium uses exactly the local-medium texts with dictionaries rotated to another script. The ordinary lead filter can skip the entire input. Spanish medium also loses a highly selective lead test. Russian case changes often defeat the original broad barrier despite being irrelevant to the indexed words. Pure English ASCII should retain early rejection. The archived shift, unseen and tier UD sources together contain 24,965 sentence lines, including 6,468 with a non-ASCII replacement. None contains any of the 654 relevant BMP keys or 2,299 mapped supplementary keys for the union of these dictionaries. Real projected-tail timing is an open question.

An optional incremental scope7-ascii.patch skips full initial ASCII blocks using the existing start helper, only when normalized ASCII stays ASCII and all terms begin outside ASCII. It preserves original byte offsets and the original text for guards. This helps a long ASCII prefix followed by an isolated other-script scalar. It cannot restore rejection of dense, unrelated scripts. If cross-language losses dominate, investigate a conservative initial lead union including every key that can generate an initial. Do not dispatch by language, test name or corpus membership.

## Checks and reproduction

The Rust patch adds a differential test comparing all four query contracts against independently built raw and normalized controls, with width-preserving substitutions, expansions, mapped supplementary input, edge classes, counts, overlapping hits and vetoes. Formatting and patch applicability were checked. I ran no Cargo or timed worker. The offline scope7-cuts.py checks 9,264 cases including all 6,432 mapped keys. It compares exact raw and normalized event multisets with original byte ranges and both neighboring scalars against full projection. Both direct and initial-ASCII-skip models agree on 233,574 events including 3,210 nonempty-prefix cuts. This model checks the handoff logic independently of Rust code generation.

For the following commands REPO is a checkout of 9b9fdadf, NATURAL is the regenerated compounds directory, A6 is archive 06 validation/analysis, RUN6 is its validation/main/runs, and ACTIVATION points to archive 01 validation/diagnosis/results/final-activation.txt. See context/README.md for corpus regeneration and source hashes.

```sh
python3 -B scope7-count.py --repo "$REPO" --natural "$NATURAL" \
  --analysis6 "$A6" --runs "$RUN6" --activation "$ACTIVATION"
python3 -B scope7-cuts.py --repo "$REPO"
```

### Additional sparse continuation check

scope7-sparse.patch applies after scope7.patch and changes only the scalar unit tests. It builds 768 distinct repeated two-scalar words. The root and each distinct internal first scalar require at least 769 rows with at least 769 columns, or 2,365,444 bytes at four bytes per entry. This exceeds the 2 MiB allowance even before the count and veto rules. The test explicitly checks the Charwise variant, absence of a dense table, and use of the stable labels. It verifies the source cut offset and every reported prefix occurrence, followed by the four public result contracts across aligned case changes, an expansion and a mapped supplementary scalar. The base dense differential test passed in the separately run test-scope7.log. I did not compile the incremental test.

For a guard against unrelated-script losses, try admitting a stable direct walk only if `group.index.scalar_start(text).is_some()`. The existing start check usually costs one byte on same-language documents. A raw miss chooses the baseline projection, since it cannot rule out a normalized hit. The raw start offset itself must never be used to truncate source input before detecting mapped initials.
