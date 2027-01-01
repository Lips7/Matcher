# Query cost attribution

Start from ec37eddc on perf/matcher. Hold production code fixed while
varying one input property at a time. Use these controls to identify
where an experiment can save work. Use natural text and unseen rows
to decide whether to keep it. The synthetic rows are diagnostic inputs,
not an estimate of traffic.

## What a result proves

* A raw literal witness needs one exact spelling. A miss needs evidence
  for every possible start. A boolean can skip translating an ordinal to
  a public ID. An arbitrary ID cannot skip that translation.
* A first span has to beat any still-live earlier prefix. A DFA that
  reports ends in order can report a suffix before the leftmost spelling.
* Distinct IDs need neither a count of every occurrence nor a sorted
  output. A first span per rule must preserve original UTF-8 offsets.
* A negative clause can invalidate an otherwise complete proof anywhere
  in the row. Conversely a veto already seen cannot be undone. Multiple
  views of the source can compete or contribute evidence to one rule.

## Measurement boundaries

The public entry includes input checks and dispatch. On a plain dictionary
without a competing matcher, bind the packed rules outside the loop, then
bind the exact same small filter and pattern storage. All three compute
existence. For a controlled negative input only, also run the vector probe
until its first candidate. This fourth operation cannot replace a query.
It neither verifies spellings nor guarantees that a scalar tail is clear.
The raw entry immediately rejects an empty string. Bypassing that check
does different work on the empty input.

Timing differences across these entry points are not additive. Inlining,
live registers and loop placement can change even when the same scan
executes. In particular, an intercept from a length sweep includes the
first vector, any fallback setup and the driver. It cannot identify the
cost of dispatch alone.

For a three-byte probe, a full block of L starts needs L+2 bytes.
L+3 can already require an overlapping right-aligned second load. VBMI
also covers a partial block with masked loads. Short inputs on AVX2
can go directly back to the DFA. Record the selected plan, byte length,
hit location and verification density when comparing these paths.

## Controls at ec37eddc

Linux x86-64 EPYC 9V74, release, warmed buffers, native VBMI. Each
single-worker point below uses the geometric mean of the two order
medians (five samples per order, thread CPU / elapsed ns per row).
Several panels ran concurrently on separate virtual CPUs. Treat these
as scales and transitions within a sweep. Do not subtract numbers
from different panels or rank small changes across builds. Hardware
events were unavailable (perf_event_open denied). Callgrind uses AVX2
here. Its instruction and simulated cache counts describe that path.

| Four banking words, clean miss | Public | Bound filter | Probe only |
| --- | ---: | ---: | ---: |
| 0 B | 7 / 7 | 42 / 42 | 7 / 7 |
| 1 B | 55 / 55 | 44 / 44 | 7 / 7 |
| 66 B | 40 / 40 | 30 / 30 | 12 / 12 |
| 67 B | 45 / 45 | 36 / 36 | 15 / 15 |
| 130 B | 44 / 44 | 35 / 35 | 14 / 15 |
| 131 B | 47 / 47 | 39 / 39 | 17 / 17 |

For 33, 34, 35, 66, 130, 256 and 1024 B the public worker ran
451, 299, 334, 337, 413, 562 and 1474 instructions per row. Binding
the filter saved 83 throughout. At 1024 B a head, middle or last hit
cost 32 / 32, 89 / 89 or 120 / 120 through is_match. Asking for IDs
still cost 112 / 112 on the head hit because other words remained live.

* Replace four bytes by carX every 8 or 12 bytes on a 1024 B miss.
  Four banking words cost 181 / 181 then 1373 / 1373. At stride eight
  false checks exhaust the witness budget and a filtered DFA can skip
  the rest cheaply. Sixteen words have an unfiltered DFA and cost
  1203 / 1202 then 1208 / 1207. Four Chinese words with 播X and a
  filtered DFA cost 888 / 909 then 1042 / 1041. Fallback cost depends
  on the selectivity of the remaining scan.
* Vary the path touched in each 192 B row, keeping twelve probes and
  a hit in slot seven. Use 16 final symbols to avoid a common suffix
  shortcut. English 1024 / 10000 / 100000 words select full DFA /
  full DFA / Bytewise. Chinese selects PrefixIndex / Charwise /
  Charwise. At 10000 English words, one hot path versus rotating
  through the wide set took 214 / 214 versus 589 / 589 for IDs with
  the same 2647 instructions. Simulated D1 read misses rose from
  3.63 to 12.12. This supports a locality experiment within one plan.
* At 128 words, 512 B and 16 occurrences, returning 1, 4, 5 and 16
  distinct IDs cost 463 / 463, 489 / 489, 543 / 543 and 596 / 596.
  Moving from four inline IDs to five with a reused generation bitmap
  raised instructions from 7610 to 7860. At 32 words, four and five
  both cost about 427 ns. Separate promotion from occurrence delivery.
* At 256 B with a late hit, raw, NORMALIZE unchanged, uppercase,
  fullwidth, DELETE unchanged and edited took 636, 2306, 2306,
  5393, 2990 and 3132 instructions for existence. First span took
  665, 2776, 2776, 9240, 8457 and 8551. The unchanged folded source
  already pays for a different scan. At 1024 B its early and late
  existence costs were 65 / 71 and 2078 / 2076.
* With card cash stop at the head of 1024 B, the two conjunctions
  card&cash and book&cash~stop already have final answers. IDs took
  158 / 158 versus 98 / 98 without the negative clause. When the
  first rule also had a live veto, IDs took 785 / 784. That last
  suffix is necessary. Counted positives similarly need the last
  required occurrence or proof of exhaustion.
* For 256 rows, half hits, mix equal numbers of 32 and 256 B rows.
  Collecting per-row booleans versus batch took 43 / 43 versus
  47 / 47 (four English), 30 / 30 versus 36 / 36 (sixteen English),
  39 / 39 versus 38 / 37 (four Chinese). Grouping by length changed
  the Chinese comparison to 36 / 36 versus 32 / 32.
* Fixed total work, warmed workers, one shared Small matcher at
  1 / 2 / 4 workers took 245 / 246, 272 / 142 and 452 / 142.
  Separate copies took 286 / 288, 334 / 172 and 401 / 134.
  Four-worker Bytewise wall cost varied from 282 shared to 1517
  with independent copies. Even the shared run appeared superlinear.
  Partition locality and virtual CPU variability preclude a scaling
  claim. No reproducible shared-lock penalty calls for per-worker
  index replication.

## Screening the architecture changes

Build from ec37eddc with the same hooks in each worker. Use
forward and reverse processes on the same virtual CPU, switching
between them outside the timed regions for each cell. The initial
whole-panel runs showed substantial frequency drift, including
opposite changes on the same scan. Use matched observations instead.
Screen combinations in disjoint paths to reduce rebuilds, then isolate
the candidate intended for release.

* Dispatch. Testing the packed plan once at entry saved 20 instructions
  for is_match and eight for find_any on the 32 and 256 B negatives.
  The two public calls did not agree on a native win over the length
  sweep. Avoid introducing another entry around the remainder matcher.
* Layout. Keep the first two levels in breadth-first order and group
  deeper prefixes by lexical path up to the first possible output.
  This preserves ordered output ranges but needs temporary offsets.
  In the 10000-word one-hit case both versions ran 2647 instructions.
  Simulated hot and wide D1 read misses stayed at 3.63 and 12.12.
  Adjacent rows still span multiple cache lines.
* Output. Folding bitmap promotion into the existing out-of-line insert
  increased instructions for four and sixteen distinct IDs from 7610
  and 8234 to 7910 and 8387. Keep sparse insertion separate.
* Rule completion. Compare the set of non-vetoable rules with those
  still live, allowing a mixed mask to stop as soon as all remaining
  positives are proved. This saved work in the deliberate 1024 B
  mixed example (1556 to 1195 instructions, CPU / wall -14.4% / -14.4%).
  Without a veto clause the control rose from 1238 to 1247 instructions.
* Tiny dictionaries. Two overlapping four-byte comparisons for
  spellings of length four through eight still need the entire start
  filter, ID lookup and bounds check. Head and end hits moved by
  roughly two percent despite specializing the verifier. The expensive
  case is the number of false verifications.
* Batch. Prebinding the plain dictionary on the fallback path still
  dispatches once per row inside the packed index. On the mixed rows
  the four-word English batch comparison split by order (+5.1% and
  -18.6% CPU), and sixteen words were nearly unchanged. Avoid two
  more paths for translating boolean and ID results.
* Sharing. The worker experiment above already compares shared and
  private compiled plans. The output scratch is thread-local. Keep the
  read-only index shared and let callers schedule independent batches.

The mixed retirement case needs all vetoable rules to fail and
all other rules to pass early. In a second build the CPU changes
were +0.3% and -14.2% across orders. This would change delivery
even for long unresolved mixtures. Keep the current delivery plan.
Sharing the witness budget with ordered and exhaustive scans did
cut the stride-eight four-word false-positive cost. The sixteen-word
control barely changed at that stride and the combined build raised
raw natural ID time by 13%. Neither result justifies a universal
budget change.

## Folded witnesses

The four banking words fit Shift-And. With longer dictionaries the
compiler can pick a streaming DFA instead. Both require ASCII
spellings. The original streaming path used a serial search on
short rows and Shift-And could start with a whole-row ASCII test.
The question for is_match and find_any is whether any occurrence
can prove a rule. The first end in the row has no special value.

1. Reuse the parallel plain witness scan. For four words at 256 B,
   the unchanged late hit went from 2306 to 2445 instructions despite
   lower native time. Parallel dependencies explain why an instruction
   count alone cannot choose a scanner. Applying the source-first
   route to every Shift-And dictionary doubled the time of a fullwidth
   hit at the start of 1024 B in the four-word test.
2. Skip impossible source starts with three existing SIMD nibble
   lookups. One bit per bucket survives a letter in either case.
   A collision only shortens the skip. At 256 B the separate probe
   experiment cut the late hit to 534 instructions and the miss from
   2347 to 451. Keep the original input for normalization retries.
   Spend one nullable pointer per dictionary and a 96-byte table plus
   backend and allocation overhead only on eligible plans. Leave
   Shift-And without a probe on its old route, including two-byte words.
3. Check the remaining length at the candidate. A six-lane scan
   can repeat essentially the whole suffix when a word exceeds the
   row length. The unguarded version cost about 2.5 times baseline
   for a 96-byte word and a 32-byte incomplete prefix. It also
   regressed short English prose with 26 unrelated banking words.
   Use the same split eligibility as the ordered DFA. Leave packed
   raw queries alone. In the global experiment, a four-byte head hit
   in a 256-byte raw row rose from 166 to 178 instructions. For a
   96-byte near miss in 256 B, serial execution cut instructions from
   6288 to 2694 but lengthened the dependent chain. Six overlapping
   lanes have width 126 there, even though they perform more total
   transitions.

## Natural rows at 629c0d62

Use the same harness and compiler for both revisions. Match
ec37eddc against 629c0d62. Use a warmed release build, five
observations per executable order at a 2 ms target per operation.
Keep a worker alive on either side of the comparison and alternate
the timed intervals. For each cell take the median paired ratio per
order then the geometric mean across orders and cells. Report percent
change in CPU / elapsed time. Relink both workers with identical
section shuffling (seed 42) as a placement sensitivity check.

Use four panels, each with 4, 8, 16 or 26 words, short and medium
rows and separate development and held-out partitions. Take up to
256 rows per cell. Banking uses one or five lines, Chinese commands
one or ten lines and English prose eight or 64 tokens. Use banking
words again on the prose to expose misses. The 36 affected cells
cover both banking dictionary panels and the 26-word prose dictionary.
Chinese and the smaller prose dictionaries serve as controls.
Check the sorted ID signatures and membership of each returned witness
outside timing (23824 row and dictionary combinations across both views).

| Panel | is_match | find_any |
| --- | ---: | ---: |
| Affected, 36 | -53.06 / -53.12 | -54.10 / -54.26 |
| Affected, relinked | -54.05 / -54.00 | -53.45 / -53.48 |
| All NORMALIZE, 64 | -36.99 / -37.05 | -37.10 / -37.23 |
| NORMALIZE held out, 32 | -39.31 / -39.52 | -34.82 / -35.06 |
| Raw, 64 | +0.43 / +0.35 | +1.64 / +1.92 |
| Raw, relinked | +4.22 / +3.96 | +0.18 / +0.10 |

The 36-cell CPU changes in forward and reverse order were -52.12%
and -53.98% for is_match and -54.90% and -53.29% for find_any.
Raw controls in the original link changed sign between orders.
The Chinese four-word medium holdout took the same 1833 instructions
for existence in both versions. Do not attribute its native fluctuations
to the new scan. The corresponding banking case fell from 1198 to 418.
A repeated carX false prefix in 256 B raised instructions from 2347 to
2931 as the parallel DFA verified the suffix. At 1024 B this pressure
case still saved 49.9% CPU and wall time. Keep the scope limited to
folded witnesses. There is no implied improvement to ordered results,
other languages or other instruction sets.

## Finishing a candidate at 0fa03ded

A fixed 16-byte prefix changed the cost of a real long hit at
offset zero. A 96-byte word at the start of 1024 B took 1029
instructions at ec37eddc and 4961 at 629c0d62. The other lanes were
already running before the first spelling could finish. Let the
folded scanner test one maximum spelling width before splitting.
The eligibility test already limits this to a quarter of the suffix.
Keep the original packed probe length. The same case now takes 1195
instructions. A 32-byte word at the start of 256 B moved from 578
to 1953 to 555 instructions in those three builds.

Run the preceding natural panel again, this time keeping all three
processes alive. The following changes compare 0fa03ded to ec37eddc.

| Panel | is_match CPU / wall | find_any CPU / wall |
| --- | ---: | ---: |
| Affected, 36 | -52.67 / -52.77 | -54.30 / -54.29 |
| Affected held out, 18 | -53.81 / -53.91 | -57.44 / -57.42 |
| Affected, relinked | -51.39 / -51.35 | -52.29 / -52.31 |
| All NORMALIZE, 64 | -37.28 / -37.28 | -38.85 / -38.87 |
| NORMALIZE held out, 32 | -39.61 / -39.63 | -42.48 / -42.52 |
| NORMALIZE, relinked | -35.38 / -34.87 | -33.99 / -33.90 |
| Raw, 64 | -1.86 / -1.96 | -0.94 / -0.88 |
| Raw, relinked | -2.60 / -2.61 | +4.15 / +4.11 |

The 36 affected cells saved 53.02% and 52.33% CPU by order for
is_match, 55.22% and 53.35% for find_any. Against 629c0d62 the
corresponding CPU costs rose 1.99% and 2.35% overall with opposite
directions by order. The reason to keep the width change is the
reduction in wasted work on long early hits. Neither raw control
supports a general speed claim.

### Checking regressions

* Repeat the long-word cases with six pairs of 8 ms blocks. For
  32-byte words at the head of 256 and 1024 B, CPU changed -14.9%
  and -23.8%, then -15.0% and -24.4% after relinking. For 96-byte
  words the corresponding changes were +5.1% and -5.6%, then +5.4%
  and -5.1%. The 256 B case cannot split. It pays for a source
  candidate probe before the same serial verification, with 1122
  instructions in both new builds versus 1029 at baseline. A 95-byte
  incomplete prefix cost 1.9% more at 256 B and 22.8% less at 1024 B.
  Keep that bounded cost rather than checking every dictionary for an
  unusually long initial match before the vector scan.
* An initial 12.91% raw ID CPU increase did not reproduce over the 64
  cells at 3 ms. CPU / wall changed -1.87% / -1.75% and +2.18% /
  +2.06% in the relink. Four of six raw ID instruction controls were
  unchanged, the others increased by at most 0.13%.
* The 16-word raw cross-domain development case for find_any initially
  regressed in both builds. With seven pairs of 7 ms blocks it changed
  +12.4% and +0.3% CPU. Its held-out counterpart changed +3.6% and
  -12.5%. Instruction counts on the development case moved from
  509.8 to 506.8.
* The four-word raw English prose control on medium rows retained
  layout risk. Repeat with seven pairs at 10 ms, in the default link
  and with seeds 42, 7 and 97. Held-out find_any CPU changed +41%,
  -4%, +27% and -21%. Development changed +36%, -1%, +31% and -15%.
  Held-out is_match changed -24%, -8%, -36% and +27%. For find_any
  the two candidates ran the same number of instructions, within one
  instruction per row of ec37eddc. Some binaries really are slower
  on this control. Neither the sign nor the magnitude generalizes.

### Verification and replay

The source checkpoint is 0fa03ded. Restore ec37eddc for the fixed
baseline or 629c0d62 for the intermediate implementation. The P0
archive Matcher-ec37eddc-cost.zip contains the isolation harness and
raw samples. Matcher-0fa03ded-query.zip contains the P1 patches,
replay driver, controls, results and verification logs. The replay
audit reconstructed both source and test trees and checked the
aggregate reports. Hardware counters and native ARM performance
were not measured.

Native all-feature tests including documentation passed (665), as
did the separately selected extended transformed reference test,
formatting and Clippy with warnings denied. Filtered unit suites
passed on AArch64 Linux under QEMU (161) and WASI SIMD128 (160).
WASI skipped one expected-panic test. Sorted ID signatures agreed
with baseline on natural rows, fold cases, long words and candidate
pressure. Each find_any witness belonged to the row's complete set.
