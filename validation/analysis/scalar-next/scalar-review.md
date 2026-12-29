# Single-width scalar report scanner

**Recommendation.** Measure `uniform11-all.patch` against `32351e04`, separating report-heavy and sparse panels. The mechanism is applicable when every dictionary symbol has one UTF-8 width, regardless of language. Keep the generic shared-loop experiment as an independent control. Its comparison can separate visitor outlining from the additional value of the width proof. No new builds, measurements or profiles were run here.

## Why this loop

I parsed the two existing Callgrind repetition counts in `tenth/control-work`. For each named Rows::walk instance, `caller_counts.py` resolves compressed names from both fn and cfn records, sums its own instruction and event lines, and omits the cost row associated with each calls entry. It differences the 30- and 10-pass totals and divides by 20. The denominator uses the same calculation on file summaries. This includes code inlined into a walk specialization. It is a self-instruction share, without any assumption that every instruction has equal CPU cost.

| Control | Rows::walk instructions per pass, ends10 | Share | Conditional branch share |
|---|---:|---:|---:|
| he-long-tail512 find_all_into | 1,170,582 | 79.5% | 88.0% |
| he-long-tail512 is_match | 599,306 | 69.9% | 78.8% |
| ar-long-tail128 batch_find_all | 1,633,350 | 86.1% | 91.8% |
| hy-short-rank512n1024 match_ids_into | 119,644 | 78.1% | 86.5% |
| fa-long-rank512n1024 find_all_into | 0 | 0% | 0% |

All observed walk costs in these controls were non-alias. Joint9 and ends10 have identical rounded self-instruction counts here. The public methods alone do not establish the path. For instance, a plain literal query can select an auxiliary byte DFA on longer inputs. The Persian dictionary passes the width screen but this recorded complete query never reaches the walker.

### Placement and worker-size method

`worker_layout.py` runs `nm -CS --size-sort` on the archived executables named in `workers.sha256`. It matches the complete demangled Rows::walk specialization, records address modulo 64 and sums symbol sizes. Missing or newly introduced helpers must be counted too. Run it with `--extra uniform11` after a profile-on-uniform11 worker exists. Compare the combined walk and helper totals. These are code-symbol bytes, excluding alignment padding and any outer inlining. Equal symbol length alone does not imply identical code.

Both joint9 and ends10 have 55 walk specializations, 54 non-alias, totaling 33,178 bytes. All 55 keep their length and move by +96 bytes, changing the first-result walk from 16 to 48 modulo 64. Labels11 retains all 55, totaling 30,131 bytes. The earlier ninth calibration showed first-result CPU moving −5.69%, −4.94%, −0.10% and +4.79% in the exposed cells at four matched placements, with a −1.57% average. Even unrelated controls moved. One favorable link cannot establish throughput. Check equal-entry placements, saved logical work, the unchanged control and ordinary final links. Sharing two kernels reduces duplication of the active fast path but can also make an unlucky placement affect many callers at once. Uniform11 still contains the mixed-width walkers and may grow total executable code.

## Mechanism

The existing builder visits every scalar while assigning labels. It records its first symbol width, clearing that value permanently on any discrepancy, including a differing interior symbol. This costs one usize per dense Rows object. Use the specialized loops only for a two- or three-byte alphabet and ordinary labels. An alias table may require projection even at a supplementary symbol and always keeps the original decoder. Byte tries, sparse fallback tries and mixed-width or ASCII dictionaries retain their existing paths.

For valid UTF-8 an input lead determines the scalar width. A different width cannot name any active symbol. Skip that complete scalar and reset the state before a label lookup. ASCII consumes one byte and every non-ASCII lead has as many leading ones as its width. For equal widths extract the code unit directly into u16 and index the fixed BMP table. Unknown same-width symbols retain the explicit zero-label dependency break. A suffix shorter than the required width cannot complete any pattern. No new unsafe code, buffers, auxiliary tables or ISA requirements.

A shared function for each width returns only on a report or exhaustion. Report offsets come from the remaining input. The existing caller retains output order, early termination, inherited prefix refinements, suffix chains and report.row as the resumption state. No duplicate report lookup or second input pass is necessary. The cost is one function call per emitted accepting state plus a final search for continuing consumers. The output sign check and the row bounds check remain.

The earlier symbols experiment decoded all UTF-8 cases manually. Letters6 tested ASCII after fetching the label. Miss and the adopted zero reset broke a dependency on every gap. Offset8 moved offset arithmetic to report time. Labels11 handles ASCII and two-byte scalars together on a general input path. Uniform11 instead uses an exact compile-time property of the dictionary. It retains both gap resets and lazy offsets. A two- or three-scalar speculative decoder would read beyond many first reports, cope with alias barriers, and still need the previous report row on a hit. The simpler width proof removes whole classes of loads without a new metadata table.

## Breadth and counterexamples

`width.py` reconstructs each whole vocabulary and computes four bytes per transition times the internal prefix count and compressed alphabet width plus its zero label. It screens for a single width, at least 128 terms, the 2 MiB Rows limit, and the planner’s sufficient four-disjoint-scalar predicate. The narrower columns exclude raw remaps. This conservative shape census omits possible separate scopes and partial routes, and can overstate execution because higher-level plans can choose aliases, prefix probes, filters or byte tables. Width must be inferred from all actual trie symbols, never from fixture names or the first scalar alone.

| Family | Fixture widths | Uniform 2 / 3 within size screen | Stable screen 2 / 3 | Whole-call cost share of stable screen |
|---|---:|---:|---:|---:|
| Natural | 144 | 60 / 51 | 36 / 51 | 50.3% |
| Unseen | 45 | 30 / 12 | 30 / 9 | 81.2% |
| Shift | 136 | 18 / 20 | 18 / 20 | 22.2% |
| Mixed language | 18 | 18 / 0 | 0 / 0 | 0% |
| Case variety | 99 | 3 / 0 | 0 / 0 | 0% |

Weights are medians of archived ends10 side 1 CPU per document, one call per measured single-method cell in `tenth/broad/runs`. Family and fixture together identify the source because unseen and language reuse names for different dictionaries. Whole-call shares are exposure proxies only. For natural inputs the stronger two-byte candidates are Arabic and Hebrew. Three-byte candidates include Hindi and some CJK sets, the latter particularly subject to other prefix plans. Retain the mixed and remapped families as controls. The design does not address the dominant folded-byte case-variety path.

`replay.py` independently walks the entire projected input through a scalar Aho–Corasick automaton with the saved keys. This is a lexical envelope before filters, policy or early termination. Hebrew long tail512 has 8,994 different-width symbols in 42,326 characters, 33,332 equal-width active symbols and zero equal-width gaps. Arabic long tail128 has 10,717 different-width symbols and 866 unknown equal-width symbols in 59,425 characters. The new loop can avoid the other-width lookups and generic multiway decode. Compared with ninth’s archived x86 first-result loop, an ordinary two-byte input takes one width test in place of ASCII and two-byte tests and no dynamic label-length check. Three-byte scalars remove another width test. Compiler-generated checks, dispatch, gap arithmetic, report calls and placement still need validation.

Report density is material. The Arabic long tail128 replay has 0.626% accepting ends and Hebrew long tail512 has 1.992%. Arabic long head512 reaches 15.376% and Hindi short head128 reaches 15.156%. Armenian short rank512n1024 reaches 4.594%. These dense head and short cases can lose through repeated resume calls or setup. A fixed-width dictionary over mostly unrelated text can spend more time skipping gaps than the old generic decoder. Retain candidate diversity in selection and check complete positions, IDs and first-result contracts separately.

## Local validation

`replay.py` checked both lead masks, code-unit extraction and wrong-width skip distances on all valid BMP values and the endpoints of each supplementary lead range. `uniform11-tests.patch` exercises stride extremes, same- and other-width gaps, supplementary separators, mixed interior labels, dense reports, inherited and suffix outputs, early breaks, and mandatory alias projection. Formatting, diff whitespace and forward and reverse application checks passed. Rust compilation and execution are delegated to the parent. The full patch is `uniform11-all.patch`, with production code alone in `uniform11.patch`. Recompute the saved text reports by running each matching Python file in this directory. The scripts expect the existing archived scratch tree.
