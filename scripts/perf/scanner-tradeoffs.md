# Candidate filtering, DFA storage and batch selection

Start at 79f49355. Use the [small dictionary procedure](small-dictionaries.md)
with a freshly linked baseline. The original 60 natural cells still cover
the two partitions, three sources, two lengths and five widths. A baseline
rerun took 0.622 times AC auto and 1.013 times regex union CPU time for
existence. The earlier 0.967 regex ratio illustrates why a small difference
against a separately linked program is inconclusive.

Keep the following additional checks separate from the core panel.

* Rotate the initial match across the dictionary and move it 1–15 bytes
  into the input. Check cold words and a common initial as well.
* For Japanese, Korean, Arabic, Russian, Latin text with diacritics and
  mixed scripts with emoji, use author-written controls. Each partition
  has a separate 26-word dictionary and 12 sentences per group. Form
  64 medium rows from permutations of five sentences. These rows reuse
  material and do not estimate the frequency of any workload in production.
* Check existence, earliest span, all distinct IDs and batch witnesses
  against overlapping exact substring matches outside the timed loop.
  Any matching ID is valid for an arbitrary witness.

## Screening decisions

All ratios below compare the experimental code with 79f49355 in the
same binary. Smaller elapsed ratios are better. Keep raw CPU and wall
measurements for each order and profile instructions separately.

- Two adjacent byte probes instead of three cost 1.140/1.137 CPU/wall
  on natural text. Shifting by one byte where possible cost 1.060/1.059.
  On banking terms in prose these rose to 1.51 and 1.84 times baseline
  CPU. Verification cost outweighed the saved loads.
- For buckets with one word, nibble tests prove up to three bytes. A
  four-byte suffix can finish the proof for words up to seven bytes.
  This approach measured 0.961/0.962 but lost ground on cold English
  words, shifted matches and Arabic.
- Three pair hashes measured 0.938/0.938 and improved sparse text.
  For two-byte terms only one hash remained. Under VBMI the key for
  `he` equals that for a space followed by `a` modulo 64. Of 91
  potential aliases before the first match in the four-term medium
  prose holdout, 76 were this pair. Medium prose CPU rose 14%.
- Merging full, partial and overlapping final blocks behind one visitor
  saved 42,128 linked .text bytes but added 5.8% CPU for existence and
  7.6% for all IDs. Keep the ordinary full-block loop simple.
- Packing transition destinations into three bytes cut retained English
  matcher allocations from 6,319,001 to 4,825,205 bytes at 10k terms and
  from 31,131,458 to 24,242,986 at 100k. Address calculation, unaligned
  reads and masking raised existence CPU by 19% and 17%. The linked
  client grew by 166,272 code bytes. Keep full-width transitions.

## Batch witnesses

Re-use the two existing sample positions, one in each half. For small
vector dictionaries, sample the same 16-byte prefix the interleaved
scanner would probe. Only choose independent rows if both samples would
need a second scan. Samples only select the plan and never exclude a
row or a crossing match. Short rows and early matches retain the original
interleaved option. A batch with unrepresentative samples can still
choose a slower plan.

The isolated change measured 0.962/0.963 on natural batch existence
and 0.971/0.971 for arbitrary IDs. Medium rows accounted for the gain.
On medium twelve-term holdout rows, AVX2 Callgrind instructions per
document for existence changed from 1,037 to 911 for Chinese commands,
1,475 to 1,318 for banking terms in prose, and 663 to 670 for banking
requests. A shared initial cost about 4% more elapsed CPU in screening,
with the same 575 instructions per document.

## Further checks

Removing the terminal length from dense accepting states saved 546,880
bytes for 100k English terms and 320 linked code bytes. It forced another
dependent lookup and a prefix-depth check for first spans. On a relink,
the apparent four-term banking regression reversed with near-identical
instruction counts. The large dictionary effect persisted. With 10k
terms, instructions on an immediate banking hit rose from 301 to 331.
With 100k terms, first-span time in prose rose 19–29% on the repeat.
Retain the terminal length.

A mixed probe with an exact first byte and two adjacent hashes removed
the `he` collision. The simpler direct lookup on 64-entry backends
measured 0.947/0.948 and 0.940/0.938 across two natural screens. It also
helped rotated immediate and offset matches. This variant used the low six bits of
each of three bytes. Each block needs three lookups instead of six.
Keep both nibbles on smaller tables. The filter tables grow from 96
to 192 bytes per selected index on all backends. This does not change
normalization preimage probes.

## Three direct lookups at 53e23d4a

Use the 53e23d4a replay package on Linux with the three commits
available in a local checkout. The fixed baseline is 79f49355, the
intermediate batch change is 4c0462e0 and the combined code is 53e23d4a.

```sh
MATCHER_REPO=/path/to/Matcher bash setup_replay 79f49355 53e23d4a 4c0462e0
bash full.sh paired
bash profile.sh paired
bash logical.sh
```

The native machine supports AVX-512 VBMI. Callgrind 3.24 only exercises
the AVX2 path here. To evaluate wide-table work, instrument a separate
build and count blocks, candidate starts, spelling checks and exits to the
DFA. Compute table lookups as blocks times the lookups per probe. These
are algorithmic counts, not hardware counters. The 48 cells using the
filter cover 12,848 documents. The other 12 use the ordinary prose DFA.

| Work on the filter path | Fixed | Combined |
| --- | ---: | ---: |
| Vector blocks | 13,973 | 13,992 |
| Table lookups | 83,838 | 41,976 |
| Candidate starts | 8,762 | 8,587 |
| Spelling checks | 10,414 | 9,992 |
| Verification budget exits | 155 | 97 |
| Holdout table lookups | 42,012 | 21,048 |
| Holdout spelling checks | 5,232 | 5,028 |

At two, four and eight terms, checks were unchanged. Larger dictionaries
can also reject some mixed candidates that previously survived sharing
a nibble bucket. In sparse banking-on-prose queries the number of checks
fell from 8,657 to 7,187. Two deliberate low-six-bit collision panels
demonstrate the reverse. Repeating punctuation that aliases `he` or
`abc` forces three failed verifications before the witness scanner
returns to the DFA. The original filter rejected every candidate.

## Code generation and portability

An initial implementation wrapped the three vector lookups in a local
closure. It was correct but the AVX2 compiler emitted calls across the
target-feature boundary. The medium 16-term sparse holdout went from
2,184 to 5,064 instructions per row. Keeping the three operations
directly in the probe restored inlining. Under AVX2, final instructions
per row against 79f49355 were 670 vs 671 for banking, 302 vs 302 for
prose, 2,183 vs 2,184 for sparse and 1,032 vs 1,031 for Chinese commands.
In the VBMI witness routine, nine byte permutations replaced eighteen
nibble shuffles across the compiled paths. The standalone client's
linked .text grew by 3,504 bytes and .rodata was unchanged.

ARM under QEMU and WASI SIMD128 under Node check correctness. They
provide no native throughput evidence for those platforms, in particular
for the four-register table lookup on NEON.

## Intermediate results at 53e23d4a

Time ratios for the 60 natural small-dictionary cells. The intermediate
column isolates the filter change after batch selection.

| Query | CPU / fixed | Wall / fixed | CPU / intermediate | Wall / intermediate |
| --- | ---: | ---: | ---: | ---: |
| Existence | 0.940 | 0.939 | 0.932 | 0.931 |
| First span | 0.949 | 0.948 | 0.956 | 0.956 |
| All IDs | 0.930 | 0.930 | 0.946 | 0.945 |
| Batch existence | 0.916 | 0.916 | 0.951 | 0.949 |
| Batch arbitrary ID | 0.919 | 0.918 | 0.949 | 0.947 |
| Batch IDs | 0.958 | 0.960 | 0.962 | 0.964 |

Existence took less CPU in both orders on 49 cells. No cell cost over
5% more CPU in both orders. Development and holdout CPU ratios were
0.934 and 0.945, short and medium 0.962 and 0.918. Banking, prose and
Chinese commands measured 0.927, 0.974 and 0.920. The separate sparse
panel measured 0.877/0.878. The 26- and 128-term existence controls
pooled to 0.992/0.994.

Against AC auto and regex union in this binary, the pooled existence CPU
ratios were 0.559 and 0.900. By increasing dictionary width, the regex
ratios were 1.147, 1.075, 0.997, 0.718 and 0.671. The all-ID ratios were
0.356 against overlapping AC plus deduplication and 0.392 against
RegexSet. Compare paired runs within one binary. The external reference
timings also change with code placement.

## Why the first byte keeps both nibbles

With the four words `to`, `in`, `no` and `on`, dates containing `4/`,
closing parentheses followed by a period, and paths containing `./` or
`/.` can all survive the three-direct-lookup filter. Each character
differs from the corresponding letter by 64. Verification preserves
the answers but makes the scanner do avoidable work.

Use eight hand-written templates per group and vary the numbers. These
are stress tests, separate from the 60 natural cells. CPU ratios against
79f49355 in the screening program were as follows.

| Four-term existence | Three direct lookups | Both nibbles first |
| --- | ---: | ---: |
| Dates | 1.648 | 0.977 |
| Paths | 1.448 | 0.953 |
| Parentheses | 1.311 | 0.975 |
| Plain logs | 0.947 | 1.000 |

The second build of the direct version still cost 1.616, 1.477 and
1.309 times baseline on the first three groups. Keep both nibbles on
the first byte on every backend, then use two direct lookups on wide
tables. This gave up some throughput on natural and sparse text but
avoided the larger regressions. A shared first byte can still leave a
false candidate. For example, `o.` and `on` share the same second-byte
index on a 64-entry backend.

## Final implementation at 9b17e524

In the 9b17e524 replay package, use the original baseline and the
adjacent three-lookup implementation for the two comparisons.

```sh
MATCHER_REPO=/path/to/Matcher bash setup_replay 79f49355 9b17e524 53e23d4a
bash full.sh paired
bash profile.sh paired
bash logical.sh
```

On the same 48 cells using the filter, the final implementation processed
13,981 blocks. Four table lookups per block give 55,924 estimated lookups
versus 83,838 at baseline. Candidate starts fell from 8,762 to 8,596,
checks from 10,414 to 10,075 and budget exits from 155 to 129. Holdout
checks fell from 5,232 to 5,071. The sparse panel went from 8,657 to
8,100 checks and the six additional languages from 8,939 to 8,714.
Both deliberate punctuation controls returned to zero checks. Dates,
paths, parentheses and plain logs matched baseline verification counts.

A further control deliberately includes file names and addresses such
as `foo.org`. Over 598 rows the number of checks increased from 214
to 1,462 with no budget exits. This is a remaining limitation of using
only six bits for the second and third bytes.

The release client grew from 3,110,611 to 3,114,819 bytes of .text
and from 4,254,844 to 4,254,956 bytes of .rodata.

| Final query | CPU / 79f49355 | Wall / 79f49355 | CPU / 53e23d4a |
| --- | ---: | ---: | ---: |
| Existence | 0.975 | 0.975 | 1.037 |
| First span | 0.974 | 0.974 | 1.033 |
| All IDs | 0.970 | 0.970 | 1.025 |
| Batch existence | 0.945 | 0.944 | 1.028 |
| Batch arbitrary ID | 0.939 | 0.938 | 1.018 |
| Batch IDs | 0.976 | 0.975 | 1.007 |

Existence used less CPU in both orders on 32 of 60 cells. None cost
more than 5% extra in both orders. Development and holdout measured
0.977 and 0.973. Banking, English prose and Chinese measured 0.974,
1.002 and 0.949. The benefit was modest, strongest on medium rows.
Short and medium batch existence measured 0.996 and 0.896. Immediate
and shifted hits measured 0.962–0.992 against 79f49355. That comparison
does not establish parity with the old scalar probe at 1f4c8d87.

Against AC auto and regex union, existence CPU measured 0.568 and
0.933. Ratios against regex at 2, 4, 8, 12 and 16 terms were 1.175,
1.151, 1.053, 0.727 and 0.682. At the smallest widths regex remains
faster here. All-ID time measured 0.368 against overlapping AC with
deduplication and 0.397 against RegexSet.

The final VBMI witness code contains six byte shuffles and six byte
permutations. AVX2 retains twelve shuffles and two call sites. Medium
16-term AVX2 holdout instructions per row measured 670 vs 670 on
banking, 302 vs 302 on prose, 2,183 vs 2,184 on sparse and 1,034 vs
1,030 on Chinese commands.

### Repeatability and limits

* Rotating the natural panel gave CPU ratios of 0.973 for existence,
  0.977 for all IDs and 0.960 for the first span. The 10k and 100k
  controls pooled by language measured 1.005 for English existence
  and 1.000 for Chinese. Retained matcher bytes were unchanged on
  these large dictionaries. Each selected small filter adds 96 bytes.
* The 26- and 128-term batch controls measured 0.997 for existence
  on rotation. A Chinese 26-term medium result moved from 1.167 to
  0.922. Relinking also reversed apparent medium prose regressions
  at two and four terms with essentially unchanged instruction counts.
  Repeating a false shared prefix (`abcX`) on short rows still measured
  1.12–1.25 on relinking. This uses the existing shared finder and
  bypasses the small filter. The eight-term holdout instruction totals
  were identical. The remaining timing difference is unresolved.
* On the six author-written panels, existence took 0.960 for Japanese,
  0.950 for Korean, 0.962 for Arabic, 1.070 for Russian, 0.968 for
  accented Latin and 0.973 for mixed text. Russian measured 1.039 on
  repeat with 0.992 and 1.088 in opposite orders. Checks increased from
  2,844 to 2,871 while budget exits fell from 246 to 239.
* Six pairs at 9 ms gave existence ratios of 0.961, 0.957 and 0.938
  for dates, paths and parentheses. The residual `o.` control took
  1.630 times baseline and 0.822 times the adjacent version. This
  control concentrates matches of the first byte and aliases of the
  second. A complete spelling check is still required at each such
  candidate. The regular load mix does not justify a separate scanner
  for this input.
* The final revision passed 664 native tests, the separate extended
  differential run, formatting and Clippy with warnings denied. QEMU
  AArch64 and WASI SIMD128 each passed the five targeted filter and
  SIMD tests on this revision.
