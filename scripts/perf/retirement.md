# Retiring spellings in independent expression dictionaries

Use ac9928f6 as the baseline, the same pinned documents and rules
in each worker, three pairs per executable order, four blocks per
pair and 5 ms blocks. Use the two-clock [paired procedure](separators.md)
and aggregate cost at equal document frequency. Cross-check the work
with the five-pass minus one-pass method from [positions](positions.md).

A fact can finish while a second subscriber to the same spelling
still needs a later occurrence. Conversely, the first position of
another spelling can still improve an interval after a fact reaches
its threshold. Only retire one spelling, in one view, after all its
subscribers have accepted sufficient evidence. A failed guard leaves
the spelling live.

## Counted positions

Compare two implementations. The compiler already creates per-pattern
limits when there are at least eight postings and no guards or remap.
Try creating limits also when the row has more than one target and
any threshold above one. This uses the maximum threshold as a safe
upper bound. It can change batch eligibility, because an ASCII-folded
row with limits does not enter the row scanner. Separately, leave
the compiler alone and consult the actual state of each accepted
subscriber in position_hits. Reuse the pattern bitmap for completed
spellings, including singletons. Do not change the aligned visitor
in either experiment.

```bash
cells=(evidence-holdout/{zh-short,bank-short,zh-medium,en-medium,zh-long,en-long}-{normalized,raw-only}-{one-triple,all-range,bounded}/{find,find_all_into})
```

The one-triple control counts one spelling. The all-range shape has
a lower threshold, an upper bound and an independent veto per rule.
The bounded dictionary also uses counts but has different partners.
For batch controls use one-triple and all-range with batch_match_ids
and batch_find_all.

With extra compiler limits, long all-range find and find_all_into
changed -39.9/-40.1% and -41.8/-41.8%. Bounded changed -34.1/-34.4%
and -33.4/-33.5%. The long one-triple control changed -3.8/-3.8%
and -3.4/-2.5%. The short cells stayed within 1% CPU. The change
dropped en-long normalized-all-range from 460347 to 255153 simulated
instructions per document, zh-long from 192972 to 169243. Raw-only
paragraphs rose about 1–2% in simulated work.

Reject the extra compiler limits. Short all-range and one-triple
batch_match_ids rose 49.9/50.4% and 47.2/46.7%. Short batch_find_all
rose 8.9/8.9% and 11.0/10.9%. A table intended to save position work
had disabled row scanning even for ID queries.

## Use accepted evidence

The second version retains existing limits and marks a spelling after
all subscribers accept an occurrence and every required count is met.
The new bitmap test first uses an occurrence of the same spelling that
previously failed a guard. The proof can retire only after all guards
pass. When one spelling settles, its alternatives must still be able
to improve the earliest source start.

| Long find_all_into | Extra limits CPU / wall | Accepted evidence CPU / wall |
| --- | --- | --- |
| one-triple | -3.4/-2.5% | -11.4/-16.8% |
| all-range | -41.8/-41.8% | -41.4/-45.4% |
| bounded | -33.4/-33.5% | -38.4/-38.7% |

Short CPU ranged from -1.0% to +1.4% across both position APIs and
three shapes. On raw-only all-range, paragraph instructions rose 3.1%
for Chinese and 3.5% for English. The single-view normalized paragraph
plans use different collectors and showed almost no change in work.
For controls use raw-only-mixed, raw-only-one-guard, raw-only-boundary,
normalized-mixed-boundary, normalized-links and links on the same six
sources (72 cells). Short, medium and long CPU / wall changed
+0.1/-0.3%, -3.0/-3.0%, -22.9/-26.4% for find and +0.3/+1.9%,
-4.1/-3.5%, -21.1/-25.7% for find_all_into. Compilation and emulated
tests ran concurrently, so prefer broad changes supported by both
clocks and independent instruction counts.

This leaves a redundant counter. A route cap is set only for an
unguarded list whose subscribers always consume this spelling, with
a limit equal to their largest threshold. The bitmap will already
exclude the first occurrence that the cap could skip. Remove the
extra route increments and setup from position_hits. Preserve route
limits for IDs and the existing batch plan.

Confirm the mechanism using a mapping callback. In the regression
test, the first two hits only advance unguarded counters. The fifth
occurrence completes the last guarded count. The next 64 occurrences
do not invoke the callback. A later veto still gets its own mapping.
An alternative test reaches a threshold on two short suffixes and
then accepts the earlier start supplied by a longer spelling.

| find_all_into | Baseline | Extra limits | Accepted evidence | Bitmap only |
| --- | --- | --- | --- | --- |
| zh-medium-normalized-one-triple | 4472 | 4472 | 4472 | 4472 |
| zh-medium-normalized-all-range | 5112 | 5112 | 5112 | 5112 |
| zh-medium-normalized-bounded | 4948 | 4948 | 4948 | 4948 |
| zh-medium-raw-only-all-range | 5434 | 5554 | 5603 | 5595 |
| en-medium-normalized-one-triple | 12096 | 12096 | 12096 | 12096 |
| en-medium-normalized-all-range | 22002 | 22002 | 22002 | 22002 |
| en-medium-normalized-bounded | 16652 | 16652 | 16652 | 16652 |
| en-medium-raw-only-all-range | 21792 | 21990 | 22554 | 22603 |
| zh-long-normalized-one-triple | 151602 | 148950 | 145246 | 144934 |
| zh-long-normalized-all-range | 192972 | 169243 | 169490 | 169426 |
| zh-long-normalized-bounded | 180657 | 157443 | 156216 | 156009 |
| zh-long-raw-only-all-range | 140167 | 120950 | 121199 | 121135 |
| en-long-normalized-one-triple | 239316 | 232992 | 207360 | 205318 |
| en-long-normalized-all-range | 460347 | 255153 | 246651 | 245054 |
| en-long-normalized-bounded | 395729 | 233866 | 222580 | 220709 |
| en-long-raw-only-all-range | 430611 | 245176 | 237229 | 235727 |

## Decision

Keep the bitmap-only position collector. It uses existing subscriber
state, removes the singleton exception and saves route counter updates.
The compiler and batch eligibility are unchanged. Relative to ac9928f6,
the 72 counted position cases gave these CPU / wall changes in percent.

| Query | Short | Medium | Long | Equal document frequency |
| --- | --- | --- | --- | --- |
| find | +0.7/-0.8 | +0.1/+1.1 | -34.0/-35.1 | -32.2/-33.3 |
| find_all_into | +0.6/+2.2 | +1.3/-3.1 | -34.7/-34.5 | -32.6/-32.6 |

The extra checks are visible when counts do not often settle.
Raw-only all-range paragraph instructions rose by 3.0% in Chinese
and 3.7% in English. On both scopes combined, medium all-range CPU
rose 3.0% for find and 4.0% for find_all_into. In contrast, on long
documents the latter fell 43.0% for all-range, 38.8% for bounded and
11.7% for one-triple. Long all-range and one-triple batch_find_all
changed -39.9/-41.0% and -12.6/-14.7%, respectively. Short batch ID
CPU changed +0.6% and +0.9%. ID queries have no change in algorithm.

For the separate 72 controls, short, medium and long CPU / wall
changed +0.1/+0.1%, -2.2/-2.6% and -21.6/-22.1% for find.
For find_all_into they changed -0.2/-0.6%, -5.0/-5.2% and
-22.8/-22.8%. English long controls saw the largest reduction
(-32.5% CPU for all positions) and the corresponding Chinese long
controls fell 3.9%. The short and paragraph controls without many
repetitions matter when considering additional per-hit work.

## Guarded ID masks

Separately, use Proof::delivered for uncounted guarded views. Retire
a spelling on a hit between two word boundaries or when it has no
guarded subscribers. A partial boundary match can leave other postings
unproved. Keep joint raw/folded proofs and counted masks unchanged.
Use the same six sources and both scopes with one-guard, boundary
and mixed-boundary, is_match and match_ids_into (72 cells).

Reject this version. The two APIs changed -3.0/-3.1% and -3.7/-3.8%
CPU / wall across all lengths. But on paragraphs they rose 2.0/2.1%
and 5.1/5.1%. Only long English inputs consistently benefited, with
-6.0/-5.9% and -9.4/-9.5%. On the normalized English long boundary
and mixed-boundary cases, ID instructions fell by 11% and 13%.
On the short banking messages instructions increased 2.7–3.2% on
all three normalized shapes. Do not pay for this bitmap on every hit.
