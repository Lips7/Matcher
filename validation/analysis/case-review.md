# Case-variety evidence

**Prefer the source-aligned consumer experiment to a product automaton.** A joined query already walks one byte automaton on most rows. It still resolves source offsets, ownership, and the two kinds of boundaries for each event. On the ordinary borrowed view those computations collapse to one source span and one boundary class. This is a property of the view and the query contract, independent of dictionary language or width.

## Reach

The generator in archive/matcher-continuum retains exact-case vocabulary, alternates raw and NORMALIZE expressions, and includes guards, conjunctions, vetoes, alternatives and counts in every dictionary. The following admission and event counts come from an offline reconstruction over the 33 short rule files and their corresponding texts in all three bands.

* Nine stable 24-rule and 18 remapped 128/512-rule groups qualify for ASCII-folded byte tables. All six Greek and Russian groups lack a required ASCII letter in at least one spelling. They are controls. Every eligible group has a count and the baseline direct consumer requires unit thresholds.
* The short and medium source rows have the following eligibility for a complete single-query scan. The preflight already in Projected::folded supplies all the needed evidence. A mapped non-ASCII scalar retains the original projection path. Existing witness windows exclude the medium band. The first-result frontier begins beyond all these admitted rows.

| Band | Fixture rows | Borrowed complete rows | Input bytes | Pattern reports | Subscribers | Raw checks | Entire reports rejected by case |
|---|---:|---:|---:|---:|---:|---:|---:|
| Short | 3,429 | 3,252 | 211,557 | 40,135 | 49,009 | 24,992 | 1,427 |
| Medium | 2,025 | 1,776 | 675,744 | 130,003 | 158,152 | 82,440 | 3,635 |
| Total | 5,454 | 5,028 | 887,301 | 170,138 | 207,161 | 107,432 | 5,062 |

The counts represent one exhaustive pass. They include inherited suffixes, duplicate normalized keys, failed guards and incomplete rules. Witnesses can stop earlier. Of the 207,161 candidate subscriber visits, 46,517 carry a boundary guard and 27,453 a count. The 37,023 reports with subscribers in both scopes make preserving exact raw verification important. A single report can still prove its normalized subscriber when its raw spelling is wrong.

The eligible 189 of 264 short/medium single API cells carry 85.10% of the stack6 CPU cost in these two bands at one document per cell. This drops to 14.12% of all 396 cells including long texts. Weights include every row in the selected cells, even rows that still need projection. The 543 long rows of these dictionaries retain the existing retirement and witness routes. Many short batch calls already take batch_proofs, which does source-aligned delivery. This change reaches individual batch fallbacks and witnesses. No batch-only gain is assumed.

## Product automata and equivalence

I built the exact raw trie and the ASCII-folded transformed trie, completed their failure transitions and enumerated reachable state pairs from the root. A product column is a pair of the exact raw symbol class and folded symbol class. An absent symbol in a component has its own zero class. The current single table model puts all pre-normalized patterns in one folded trie. Both use 32-bit destinations. Counts are sums over all 27 dictionaries and exclude headers, allocation slack, report lists and build temporaries.

| Rule count | Merged rows | Reachable product rows | Merged transition bytes | Product transition bytes |
|---|---:|---:|---:|---:|
| 24 | 786 | 1,231 | 69,560 | 184,364 |
| 128 | 5,183 | 10,044 | 611,968 | 2,086,044 |
| 512 | 22,498 | 51,878 | 2,924,508 | 11,720,404 |
| Total | 28,467 | 63,153 | 3,606,036 | 13,990,812 |

Partitioning by exact output lists and refining by successor classes to a fixed point leaves every row distinct. Moving reports onto transitions before minimizing reduces the merged table to 21,045 rows and 2,674,008 transition bytes, versus 46,248 rows and 10,269,232 bytes for the product, even assuming a free report payload. This is a byte-level experiment. Additional distinctions might be unnecessary if exploiting forbidden UTF-8 continuations or excluding non-ASCII edit keys from the input domain.

The product would remove many small spelling checks, but only 7,550 raw checks actually fail. Only 5,062 of the 170,138 reports disappear completely. Of all raw checks, 106,411 cover at most eight bytes. The folded canonical spelling may finish with different exact raw suffixes under different capitalization, so one immutable suffix pointer per spelling would no longer suffice. Enumerating distinct output-list tails in decreasing width order produced 13,026 links for 10,458 scope-specific terms. A remapped raw key can also fail to appear literally in projected text. The product cannot replace the existing folded index for that fallback without another proof or separate search. Two independent lockstep automata still add a second transition stream on every byte. These costs weigh against both approaches.

## Candidate and failure modes

case8.patch applies to 9b9fdadf. It keeps the current stable unit-threshold specialization and extends that direct consumer to complete borrowed scans. The new call reuses the already prepared count epoch and cleared positional state. It occurs after the existing view construction and requires an ASCII-folded index, no retirement, no progressive prefix, zero already-consumed source bytes and a borrowed view. This removes repeated view.original calls, source-base additions and cut ownership checks. It adds no new query probe or retained index. It does add one more compiled consumer, so executable layout and the cost of an extra call on misses need measurement.

For an unchanged raw spelling, any uppercase ASCII in the matched range disqualifies the raw targets. For remapped spellings, compare the retained original bytes. Distinct originals with identical normalized keys retain distinct pattern IDs. Each target of one ID has the same raw spelling. The normalized targets remain eligible after raw failure. On this view the only edits are ASCII case changes, preserving word classes and source positions. Each approved target uses the existing threshold, position or joined-ID operation. Vetoes and upper thresholds keep their ordinary semantics. The existing scanner still controls tied suffixes, per-pattern order, progressive witness exits and the legality of independent starts. A completed counted scan drains positions exactly once. An early ID witness never writes positions.

case8-tests.patch compares stable and remapped scopes to independent one-rule matchers, including alternate spellings, counted overlaps, wrong-case vetoes, non-ASCII neighbors, same-start ties, fullwidth edits, repeated scratch reuse and lengths around existing dispatch boundaries. I ran formatting and patch checks only. The separate RETIRE medium trial would take precedence wherever it routes to the retiring specialization. Do not add the effects of the two trials. Include the preexisting uncounted western groups, Greek and Russian, ordinary sparse misses, mixed aliases, long rows and dedicated batch consumers as controls.

Prior evidence supports this scope. Archive matcher-continuum validation/fold measured the existing direct threshold-one consumer at −5.68% and −5.70% geometric CPU on Fresh and Rules singles. Its eligibility excludes the counted and remapped populations above. Archive matcher-axiom validation/review/isolated-cost.md records 38,848 extra text bytes and some adverse controls from an earlier stable/remapped specialization. The fourth-stage short-review also found inactive control changes despite improvements on selected rows. The new experiment needs independent paired validation.

## Reproduction

REPO is the 9b9fdadf checkout, NOVEL contains the regenerated case-variety external directory, and RUN6 is archive 06 validation/main/runs. Place case_model.py beside both automaton scripts. The first script checks the generator's rule syntax and the byte-table budgets. The product script performs full partition refinement. The cost script uses medians of stack6 candidate CPU divided by passes and units for each single cell.

```sh
python3 -B case-count.py --repo "$REPO" --novel "$NOVEL" > case-count.txt
python3 -B case-product.py --repo "$REPO" --novel "$NOVEL" > case-product.txt
python3 -B case-cost.py --runs "$RUN6" --counts case-count.txt > case-cost.txt
```
