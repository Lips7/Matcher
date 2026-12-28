# Dense candidate experiments

These are exploratory single-document trials against b53a2d8. Both variants
charge eight bytes per candidate probe and let long clear regions pay down
the charge. The scan can switch to four ordered lanes when the accumulated
charge exceeds 64 bytes and enough input remains. The DFA must be at its
root so a crossing prefix is impossible. A table that needs separate tail
verification stays on the original path. The first version, dense.patch,
checks a 64-byte window halfway through the remaining text. The second,
dense2.patch, samples 16 bytes at each of three quartiles before switching.
Neither variant should be treated as the integrated result.

## Results and interpretation

The base panel includes two seeds of the 32-rule Cyrillic literal, compound
and folded cases, with English, generated ASCII and Han controls. Version 1
reduced CPU cost about 53% on the literal pair and 26–34% on the compound
and folded pairs. All 30 Cyrillic cells cleared both drift bands on both
worker pairs. No ASCII-based window index can apply to these dictionaries.
Cyrillic uses two frequent UTF-8 initial bytes and a filtered DFA. The
previous b53a2d8 vs 0b44ee5 timing change on this input does not demonstrate
a changed scanning algorithm for that case.

The scripts panel uses Greek, Arabic, Hebrew and Latin. Each alphabet
has 24 and 88 words. Each of three lengths has 40 inputs interleaving
no injection, a first, last, random or repeated injection. Incidental hits
are permitted. The smaller dictionaries benefited more. With more trie
prefixes, the state can stay away from the root through whole words. The
charge then accumulates slowly or never reaches its threshold. The original
candidate probe loop pays the additional arithmetic even on short inputs.

The probes panel uses ASCII dictionaries with no two-byte word. The
vectorized window index can intercept the search before the DFA. These
are controls. The separate bursts panel forces DFA selection with a
two-byte term aQ, except in the rewind case which has no ASCII words.
For the middle and mid-burst cases it inserts forty decoy pairs at the
head of a 16 KiB document, then one decoy or 48 decoys near the midpoint.
The first midpoint guard raised CPU cost by 1,602% and 942% respectively.
The three-window variant reduced those losses to 11–12%, yet still charged
ordinary sparse and irregular inputs. Prefer a solution that avoids
accounting on every probe. Per-fixture changes are in fixtures.tsv.

The unrelated English 128-literal dev and holdout inputs share one
dictionary. The first 16 bytes do not match in any document. Dev sees a
first sequential hit end after 1,333 bytes on average. The old six-way race
would find one after just 60 steps. The corresponding holdout figures are
797 bytes and 256 steps. This helps explain how the switch to sequential
vector anchors can lose on dev and win on holdout. These are reconstructed
positions, not measured instructions. Invoke positions.py with the pinned
benchmark data root to regenerate positions.tsv.

## Reproduction

Use a detached b53a2d8 worktree and the normal locked bench build with
one Cargo job. Workers were on CPU 3. The base panel uses the unmodified
benchmark, flowcurrent against dense1. The three other panels use the
same benchmark-only ../kit/extended.patch on both sides. The labels are
flowhold2 (reference), dense1ext (first), and dense2ext (second). Run
sample.py with a writable root for the scripts and probes documents and
bursts.py with a separate root for the bursts documents. The text plans
list the exact cells. The local helper run records the worker invocation,
two pairs and four ABBA or BAAB blocks per pair with 4 ms targets. Worker
proofs and units must agree. Some CPU activity overlapped on other cores.

Run PYTHONPATH=/path/to/Matcher/scripts/perf python3 -B review in this
directory to regenerate fixtures.tsv. This checks the comparison and
same-executable control layouts and computes paired log cost medians and
the direction counts. The counts are descriptive. Each API and fixture
has equal weight here. These deliberately selected inputs do not estimate
how often any effect would occur in production.

The unit test check.patch applies to either approach and to the original
table scanner. It compares the complete ordered occurrence stream,
earliest end and earliest start against an independent Aho-Corasick
implementation for 386 offsets, including an interior UTF-8 candidate
byte, nonzero scan base, overlapping suffixes and dense output. The
candidate.patch file contains dense2.patch plus this test.

On version 2 the full default library suite passed 223 tests including
frequent_candidates_keep_order_and_crossing_matches. See tests.log.
On the independent script panel version 2 reduced CPU cost by 14.36%,
yet 52 of 120 cells exceeded both control bands in the unfavorable
direction and the short inputs cost 9.14% more CPU. The separate pretest
trial in the main measurement directory samples four disjoint windows
before entering the candidate loop. This strategy is preferable to the
two variants here, subject to the cost of extra setup on early hits.
