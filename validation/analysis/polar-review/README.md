# Review of sign-tagged row offsets

Reviewed `../polar12-all.patch` (SHA-256 860656c98e040b29e93af38e42ef7596fecd6377c44b30cb3840653c2e541147) against ad72f3d3. No new build, worker execution or timing in this review.

**Provisional recommendation** — the rotation and bounds arithmetic are sound for this builder. Keep the split between flat Dfa and General. The speed hypothesis chiefly concerns full six-lane scans. Earlier results and generated code make a uniform improvement very unlikely. Check short, filtered and interleaved calls separately, including compilation.

## Historical counterexample

The closest prior implementation is `../../batch/packaged/signed.patch` against c85ef090. It centered offsets on the first accepting row, used negative misses, and ANDed across lanes. It retained externally visible positive row numbers, converting back after a lane hit or scalar step. The current design preserves zero as the root and requires no conversion on a hit. Earlier commits 683f9390 and f69df458 established four-step contiguous scanning and exact row width respectively. Neither tested a sign-tagged root at zero.

| Earlier signed trial | Cells | CPU | Wall | Lower / higher than drift |
| --- | ---: | ---: | ---: | ---: |
| Built-in batch | 144 | +3.92% | +4.07% | 3 / 25 |
| Corpus development | 60 | +2.68% | +2.82% | 1 / 8 |
| Varied | 48 | +5.65% | +5.44% | 0 / 12 |

These are old batch results. All 12 panel-by-API geometric means went up. Built-in batch_is_match rose 7.48%, including ascii-long-early-512 at +42.32%. The panel A/A CPU cutoffs were 5.82%, 5.53% and 7.33%. A/B uses median paired log ratios and equal fixture weights. See `signed.txt`. No single-query effect can be read from these numbers.

Static x86-64 instructions in `code.txt` show why the old approach deserves scrutiny. The earlier six-lane baseline used a sequence of unsigned comparisons. Signed used separate `movslq` on the previous state and an ordinary indexed load per lane, including a recurring state spill at 42c19c and 42c1fb. In four-row exists, 3b4cf7 through 3b4d31 similarly perform four separate sign extensions and reduce the misses via AND and TEST. The old loss cannot be attributed solely to wraparound decoding. Capacity, spills, code placement and register moves can matter even with predictable misses.

## What the sign can replace

In views11 the six-lane scan_block executes up to six outer compare/branch pairs in lane order, then on a hit tests individual lanes again to establish ownership. Sign reduction can replace the outer checks with five OR operations and one branch. It leaves every per-lane test, trie transition, input and class load, and report in place. It also waits for the last lane before deciding. A miss-heavy loop replaces many predictable macro-fused branches with ALU work. An early first-lane hit can have a higher outer instruction count. A less predictable stream can benefit disproportionately.

| Prior full-scan model | Steps | With any hit | Old outer decisions | New outer | Same inner | Reduction in acceptance decisions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Case medium | 147,548 | 65.2% | 587,979 | 147,548 | 577,464 | 37.8% |
| Case long | 383,015 | 64.6% | 1,540,871 | 383,015 | 1,485,390 | 38.3% |
| Other long | 362,231 | 17.4% | 2,007,724 | 362,231 | 379,050 | 68.9% |

From `../../eleventh/evidence/columns.txt`, modeling 27 dictionaries per row (the two case rows each cover 9 languages × 3 sizes). Use (oldOuter − steps) / oldCmp. These estimates assume one full walk. They omit dispatch, ownership, reporting and any early return. They do not measure speed or branch misses. The 27 case short sets had zero six-lane blocks. The short and sparse controls are critical to distinguish this effect from an unrelated shift in code layout.

**Most exposed contracts**

* Complete IDs and positions on unfiltered medium and long byte-DFAs, with max length at most 64, especially mixed rules. Six lanes can run from 384 bytes, or from 128 when the view has at least 12 maximum widths. Group consumers may still retire early. The first block of dense queries and sparse misses are separate tests.
* First match, witness and short ID scans can use four lanes when at least 64 bytes survive the start filter, the longest key fits one quarter of the remaining view, and no selective DFA filter remains. Some filtered scans also split after checking candidate density. Tiny witnesses, early probes and selective candidates are mostly scalar. Full pure-miss work is possible even in early APIs.
* Four independent batch cursors cover packed literal existence, first, earliest and exhaustive calls. Mixed-expression interleaving requires at least 8 nonempty rows under 384 bytes and a self-contained, unfiltered group. Quads, direct majorities, and folded groups with subscriber limits are excluded. Qualifying rows use this path in batch_find, batch_match_ids and batch_find_all. Batch witness and fallback paths may still use ordinary row scanning. The 24th accepted end can trigger scalar continuation, preserving the live negative state.
* `views/mapping/stream.rs`, first-start refinement, literal replay and the evidence tail use checked `next_state`. Validation of each external offset now needs a wrapping add before comparing. Four serial transitions in scan_contiguous retain a load-to-address recurrence. Check these paths independently, particularly transformed inputs.
* General's flat and blocked tables, scalar tries and Quads-only work have no direct acceptance improvement. A Quads fallback or a second dictionary can still use the changed DFA. Use genuine inactive cases to assess layout drift.

## Safety and memory

Let w be row width in cells, S the initialized cell count, B the final construction split, and R = S − B. Both partitions contain complete rows. A nonempty dictionary has a nonaccepting root and at least one accepting row. Dfa requires S ≤ i32::MAX, and successful allocation additionally enforces size in bytes ≤ isize::MAX. The usual 128 MiB max implies ≤ 33,554,432 cells even before planner reductions.

* After rotating left by B, a legacy row r < B maps to physical R + r. A row r ≥ B maps to R + (r − S). Both leave space for the entire row. Negative destinations are stored as the u32 bit pattern of r − S. Root, failed transitions, cursor reset and source projection resets remain zero. Row width, class bytes and alignment are unchanged.
* For arbitrary u32 s the guard (s + R modulo 2³²) ≤ S − w is equivalent to 0 ≤ R + signed(s) ≤ S − w. A negative sum wraps above i32::MAX. A positive sum cannot overflow u32 because R ≤ i32::MAX. This guard permits a non-row start only when every column still addresses an initialized slot. Every stored destination is valid. u32 is converted through i32 before isize, then offset from a pointer inside the root row. There is no cross-allocation arithmetic or self-pointer. General keeps root 0 and unsigned states in both layouts. Its flat state fits isize because allocation succeeded.
* At the kth matching row, the wrapped negation is k·w. The reciprocal head calculation therefore gives exactly the old index. Inherited matches, multiple aliases at a terminal, folded spelling checks, suffix order and terminal_len are unchanged. Preserve u32 for all saved/replayed reports. Never feed a bitwise OR to transition or reporting functions, because it may be an invalid row.
* In every recorded depth interval at least one terminal was allocated, so its old upper bound H < S. The new interval [lo, H − S modulo 2³²) retains every valid positive row ≥ lo and every negative row corresponding to an old index < H. The middle gap has no reachable states. A signed comparison would be wrong. A useful refinement chain is keys ab and zabxy on zabxy, where zab inherits ab, zabx is nonmatching and zabxy wins on start. The existing long inherited-prefix and interval tests exercise this principle.
* Retained storage and scratch are unchanged. The extra full destination pass and rotate_left add linear traffic at build time. Rotation changes root and partition positions within cache lines and pages even without padding. Construction still happens in old row order, and rotation occurs only after initialization and set_len. If compilation loses materially, one option is to encode each trie edge at assignment and decode only the fallback read of that edge during construction. Failure-row copies then preserve the encoding and the full conversion pass disappears. Keep rotation independent until compilation costs justify added complexity.

The optional pointer-sized cursor in `../polar/extensions.py` sign-extends flat Dfa state on assignment and preserves unsigned General offsets, with zero reset unchanged. It returns the original u32 for all reports. A pointer and one additional isize occupy two words on mainstream 32- and 64-bit targets, the same as the existing pointer and u32 after padding. This encourages sign extension at load time but gives no code-generation guarantee.

On AArch64 a load can use an extended W index with SXTW #2 after computing the column base. A signed extending load is another possibility. On x86-64 an indexed movsxd is possible, but the archived code shows LLVM may explicitly extend a register before each following load instead. On 32-bit x86 and wasm32 the index width is already native. Rust's allocation bound still applies. Big-endian scalar arithmetic uses the same u32 sign test. No target-specific intrinsic, endian-dependent byte test or new target feature is required. These cross-target points are source analysis only.

## Reproduction

Run from this directory with archived inputs available.

```sh
python3 -B rotation.py > model.txt
python3 -B ../../batch/packaged/check.py signed > signed.txt
python3 -B disasm.py > code.txt
```

The independent Python integer model enumerated 1,475 dictionaries, 10,943 prefixes, 33,419 class transitions, 9,571 depth predicates, 105,981 guard inputs, 4,608 head-index extremes and 4,352 lane sign cases. It includes duplicates, suffixes, multibyte keys and zero bytes. It checks the representation under an independent longest-suffix transition oracle. It does not run Rust, prove compiler code generation or substitute for aliasing and memory checks. The candidate patch adds an all-byte comparison against General with no shared tail, including ASCII fold and both physical bounds.
