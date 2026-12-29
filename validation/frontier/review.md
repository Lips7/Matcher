# A separate earliest-match plan for mixed expressions

This study targets `find` in `query/position.rs`. The joined NORMALIZE scan handles complete ranges and earliest ranges in much the same way, including a final walk of the nominees. The returned key is (original start, original end, rule ID). The winning start belongs to some positive occurrence, which can be an alternative, the first hit of a counted condition, or the non-nominating side of a conjunction.

## Coverage on archived fixtures

I reconstructed positive starts in the first 256 source bytes using the archived mixed-rule generator convention (odd rules use NORMALIZE, even rules use raw text). I excluded starts with fewer than one longest normalized key in Unicode scalars plus one right neighbor still in the prefix. All normalized replacements are nonempty. I considered a single threshold-one condition settled, tried a second overlapping occurrence for a lone unguarded count of two, and allowed one unguarded full-view lookup for the remaining veto or other positive in a two-term rule. Each trial stops at the first successful start after resolving every tie. The model used a maximum of four distinct rules. Failure or an unsupported case goes back to the existing engine. Ties involving more than four rules can invalidate the trial.

The two screening scripts in `ongoing/frontier/package` use existing files under /workspace/scratch. Single-owner trials reject every tie. The four-rule screening uses the earliest positive start, including the earliest partial count, with a deterministic secondary order by view offset and rule segment in generated fixtures. It estimates coverage, not a semantic reference for every rule. The scripts model dictionary shapes directly without proving which dictionaries the production planner joins. The Python Unicode predicates and simplified parsing can differ from Rust. Test the real dispatch before making performance claims.

| Long mixed panel | Rows | First unique owner solves | Four attempts solve | Archived find / find_all CPU ms | Find ms on covered rows, estimated |
|---|---:|---:|---:|---:|---:|
| novel-s | 285 | 144 | 262 | 10.12 / 10.59 | 9.35 |
| novel-hold-s | 402 | 180 | 356 | 15.40 / 14.81 | 13.67 |
| natural-other head | 342 | 119 | 327 | 12.68 / 13.93 | 11.97 |
| natural-other tail | 342 | 85 | 185 | 5.40 / 5.02 | 3.39 |
| natural-cjk head | 147 | 60 | 130 | 2.29 / 2.51 | 2.04 |
| natural-cjk tail | 147 | 31 | 48 | 0.91 / 0.67 | 0.46 |
| language-s | 124 | 51 | 78 | 5.22 / 4.82 | 3.27 |
| fresh, confirm and hold eval | 362 | 61 | 142 | 4.46 / 4.32 | 1.59 |
| rules-eval | 440 | 18 | 39 | 5.40 / 5.94 | 0.52 |

CPU is the sum over fixtures of median side-one CPU ns / passes in `ongoing/main/runs/*-combined.tsv`. The last column multiplies each fixture by its fraction of solved rows. It estimates exposure and ignores setup, projection and secondary-search costs. Dictionaries share documents and each family has its own weighting. Several sparse and high-sharing controls are poor fits. The novel-hold label denotes an archived set already inspected by the model. Keep separate unseen controls.

## Prototype and limits

The local `first_anchor` plan rejects guards, requires a tiny vocabulary of secondary checks, and defers when a secondary itself occurs in the prefix. The trial in `horizon/architect/REVIEW.md` resolved only 18 of 110 long logic documents by testing the first positive without further probes. Earlier literal-prefix reuse also cost 15% on medium infrequent queries. Here every positive condition can supply the start. A compact reverse index keyed by fact supplies all positive owners, even when the fact was first interned as a veto. The ordinary nominee list is insufficient. Bound the candidate list and disqualify any retained start reaching the first omitted start. Keep the winning end at a tied start deterministic. Independent suffix probes must use the exact original or normalized spelling for that rule. A folded ASCII DFA can borrow an uppercase view, which requires an exact folded comparison before accepting. A counted hit inside an expansion needs its view offset for the second overlapping search.

An initial pilot should use the existing complete projection in long joined queries only. That keeps the position map, both kinds of guards and remapped aliases exact. The optional side index can decline dictionaries with heavily shared facts. No candidate evidence should escape a failed probe. Keep all other contracts and sparse fallbacks. Validate exact source ordering, partial counts, equaling ties, transitive sharing of conditions, delayed vetoes, overlapping second occurrences, normalization expansion, lowercasing and mixed case, and boundaries near the cut. Recheck small and sparse controls with a separately built binary, since previous work demonstrated layout drift.
