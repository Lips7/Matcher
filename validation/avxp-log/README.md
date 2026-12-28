# AVX2 Unicode prefix trial

The proposed v1.patch applies directly to a6dea94. It changes only the
prefix scanner and one test file. It also passes a dry-run application
with light.patch already present. That change to the common scan loop
was absent from both timing binaries.

## Scope and correctness

VBMI remains first on x86. CPUs without that path can try AVX2. AArch64,
other targets, the scalar fallback and the generated table are unchanged.
No target-wide feature flags were used. The AVX2 branch handles 32 possible
starts per step and loads two overlapping byte vectors from a 33-byte array.

* First bytes 0xc0 through 0xff fall in four rows of sixteen. Each row is
  duplicated in both shuffle halves. Exactly one high nibble equality can
  hold for a lead and none holds for a continuation byte or ASCII.
* The second byte supplies payload bits 3 through 5. A shift of each 16-bit
  lane followed by masking every byte with 7 gives the same three bits for
  the two bytes individually. The fifth shuffle turns each index into
  the corresponding bit and the intersection filters impossible scalars.
* The generated ASCII_STAGES proof permits only uppercase normalization
  and deletion on ASCII. Every ASCII deletion candidate is admitted. If
  the block exceeds four candidates the common scalar walk takes over from
  its beginning. Verification uses the exact scalar mask on sparse blocks.
* The direct AVX2 test uses U+10FFFF as padding. Its lead byte has no key
  in the generated maps. Zero to three lowercase ASCII letters vary byte
  alignment while keeping all blocks within the four-candidate limit,
  including for DELETE. The test asserts the exact first offset for all
  141,578 active key and bit pairs (72,776 scalars, 12,270 DELETE keys).
  Calling AVX2 directly when available also exercises the implementation
  on hosts that prefer VBMI.

## Comparison and reproduction

Build on the same host with the locked bench profile and the same ordinary
target features. Pin the shell to logical CPU 3, source tool-env followed
by business-results/env and set CARGO_BUILD_JOBS=1. Use detached a6dea94
worktrees. The bench snapshots flowavx0.patch and flowavx1.patch contain
the identical extra.patch fixture extension and both disable just the VBMI
prefix branch. Binary 0 therefore uses scalar prefix checks and binary 1
uses AVX2 on this host. Other vector dispatch, including ASCII and search
kernels, remains enabled on both sides. The unforced source for review is
v1.patch. The hashes file identifies binaries. avx2.s contains the candidate
function disassembly on this compiler.

The build helper takes 0 or 1. The measure helper takes a candidate label,
panel, target sample milliseconds, process pairs and blocks in that order,
with flowavx0 as reference. The log records the exact invocations. The
first four panels use two pairs, four blocks and 5 ms targets. Both sides
must agree on units and result proofs. Every panel is repeated on the same
binary and paired with identical cells for the drift calculation. From
the repository root, run report.py with one or more panel names. The
summary uses scripts/perf/native_report.py for paired process medians,
equal weight by fixture and p90 A/A drift on both clocks. Repeated case
families and the four contracts are correlated.

The extensions panel uses both primary sizes on the earlier generated
and corpus holdout cases. Quick and batch use development cases, including
matrix controls on the former and two batch fixtures on the latter. These
are targeted multilingual panels. The dedicated split named ablate for
historical reasons changes only benchmark documents. Every query still
uses the same joint-fold logic on both sides. It splits 32-rule compound
inputs by four scripts, unchanged or a single marker at either end, and
short or long. Short rows are capped at 96 source bytes before inserting
the optional marker. Long rows have 180 to 182 words. None of the short
rows can reach the 128-byte vector threshold. Both workers used the same
dedicated fixture harness. Other CPUs could be active, and brief assembly
inspection overlapped some split-panel timings. The repeat panel includes
all sixteen short Chinese corpus holdout cells and every other cell over
+8% CPU in these screens. Its three pairs use six 10 ms blocks. These
selected follow-ups carry no additional weight in the main panels.

## Checks

The forced AVX2 build passed all 218 native library tests, including the
direct all-key AVX2 test. With normal CPU dispatch restored, all 21 mapping
tests passed again. The unforced patch passed cargo fmt and Clippy on Rust
library and tests with warnings denied. No other source files are needed
for the scanner. The extra.patch benchmark extension is separate. See
tests-forced.log, tests-native.log, fmt.log and clippy.log.

## Native results

The 168-cell extensions panel measured −4.90% CPU and −4.88% elapsed.
The matched A/A p90 factors above unity were 3.45% and 3.59%. Both
fresh process pairs cleared both drift bands in 68 cheaper and 2 more
expensive cells. The latter were short Chinese mixed find_all_into
and normalized batch_find. CPU changed by −6.92% across the 128
generated cells and +1.89% on 40 corpus controls. By API mode the
changes were −4.75% serial and −5.04% batch. The first screen keeps
all results, including any cells selected for independent follow-up.

The quick development panel measured −3.66% CPU with 11 cells lower and
none higher beyond both clocks' control bands. Its A/A drift was unusually
high (6.54% CPU and 10.43% elapsed). The development batch panel measured
−3.57% with 16 lower and none higher. Corpus controls measured +0.73% and
+0.51% CPU on the two panels.

The 96-cell dedicated length and change split measured −8.45% CPU. The
48 long rows measured −17.83% while 48 short rows measured +2.00%.
For non-ASCII long unchanged, late-edit and head-edit rows the changes
were −22.24%, −41.25% and −1.87%. Fourteen short cells got more expensive
beyond both control bands. Short inputs do not reach the AVX2 scanner.
In particular, disabling the only original prefix SIMD branch allows the
compiler to delete the length guard in the reference. Extra dispatch and
code layout can therefore affect the comparison even without vector work.
The small regressions here cannot be assigned to the AVX2 instructions.

The selected 19-cell risk follow-up includes all 16 short Chinese
holdout comparisons. The latter measured +2.64% CPU. Only normalized
batch_find remained higher beyond the new drift bands on both clocks
and every fresh pair, at +4.97% CPU and +5.06% elapsed. See the
risk-summary.log file for the other groupings and the raw pair TSVs
for all blocks. The repeat does not replace original results.

I recommend the unforced v1.patch for machines with AVX2 support but
without the existing VBMI path. Gains were substantial in two distinct
non-ASCII alphabets for both compound and folded expressions and for
both individual and batch queries. This evidence comes from forcing
dispatch on one machine. No native AVX2-only host was available.
