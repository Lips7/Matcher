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
