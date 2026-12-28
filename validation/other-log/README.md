# Skipping unchanged UTF-8 prefixes

The source patches apply independently to 82ca1c2 unless the name ends in
`shared`, which denotes a snapshot with `shared.patch` already applied. The
standalone `flowo7.patch` adds AArch64 NEON, x86 AVX-512 VBMI and regression
tests. All other targets use the existing scalar walk. The filtered path
requires one nonzero stage or metadata bit and at least 128 bytes after any
ASCII end trimming. Existing multi-stage paths still consume the exact masks.

## Why the filter is sound

* The builder walks every mapped scalar already present in the exact mask.
  Its first UTF-8 byte selects a row. Every applicable transformation bit
  records the group of eight possible second bytes containing this scalar.
  An ASCII key sets all eight bits so the next byte can be arbitrary.
  Including the internal non-ASCII fold bit requires 16 × 256 bytes.
* For a sequence of N starts, the implementation requires N + 1 input bytes.
  One vector looks up the first bytes and a second selects the bit for each
  successor. The first-byte table is zero for all continuation bytes. VBMI
  masks them away. NEON uses three disjoint table ranges.
* Candidates are consumed in source order. A candidate must pass the original
  scalar membership test. The exact walk resumes at the first positive
  scalar, allowing the context-dependent edit rules to run as before.
  If more than one eighth of starts are candidates, the exact walk takes
  over from the start of that block. This limit only affects cost.
* A block may end inside a scalar. All earlier lead bytes were checked, and
  continuation bytes cannot introduce another scalar. Advancing to the next
  UTF-8 boundary is therefore safe. Any remaining tail is processed normally.
* The scan changes no input byte and allocates no scratch. In the edit path,
  offsets remain relative to the original source. In the probe path, the
  scalar check discharges the same predicate as before.

## Trials

1. Scalar four-start batches with a 32 KiB prefix mask and exact candidate
   verification. Several positions improved, but filters slowed dense edits.
2. Vector masks with greedy grouping by second-byte coverage. A broad group
   admitted many ordinary lowercase letters. Mixed folds regressed.
3. Group the second byte by its top three payload bits. Retain the vector
   state for the whole scan. Fewer false probes, but dense expansions and
   short mixed rows still paid for larger iterator state.
4. Restrict the filter to the unchanged prefix before the original iterator.
   Most Han and Cyrillic gains remained.
5. Emit one 256-byte table per bit. Use a single target-feature loop.
6. Return the untested string suffix to avoid extra offset checks on the
   small path. Test every generated key and exercise dense blocks, scalar
   boundary crossings, punctuation and mixed edits. Tested on top of shared.
7. Keep one candidate walk with a closure per vector backend. AArch64 uses
   four-register table lookup for each 64-entry page and 16 starts per block.
   VBMI handles 64 starts per block. No CPU-specific build switches.

## Replay

Use taskset on CPU 3, the existing tool-env followed by business-results/env,
and one Cargo build job. The build and measure scripts record the exact
source snapshot, bench build output, trial labels and TSV data. Run
`python3 /workspace/scratch/flow/other-log/summary.py flowo5-quick flowo5-batch`
from the repository root. Each reported family gives every cell equal weight.
Within a cell, take the median log ratio over blocks per process pair and
then the median across pairs. The quick and batch panels use four contracts,
the former on individual documents and the latter on batch methods.

The standalone screens compare profile-checked (0b44ee5) with a candidate
on 82ca1c2. The latter includes an earlier change in bitmap storage. The
shared comparisons have identical 82ca1c2 plus shared.patch on both sides.
The extensions panel uses the previously seen varied and corpus holdout
splits with 32 and 2,048 rules across all scripts on the generated side.
No new holdout data were opened. The workload proofs cover units and output
agreement, in addition to separate source tests. CPU and elapsed times
pertain to the local virtualized x86 host. Concurrent processes could be
active on other CPUs. AArch64 emulation is a correctness check only.

## Additional joint-fold experiment

Do retain the joint-fold input precheck. The v7x executable is shared plus
flowo7.patch and the bench-only extra.patch. The 7ax executable additionally
applies noprobe.patch to remove that precheck in scan_folded. Both sides ran
on CPU 3 with two fresh pairs, four blocks per pair and a 6 ms target. The
independent outputs, raw samples and family summaries are in the ablate and
ablate-ext files. The 5% cutoff in ablate-report.py is descriptive only.

The original varied development dictionaries and text seeds are reused.
For each script, the dedicated probe panel uses 24 unique documents and
32 compound rules. Short rows contain 4–6 generated words capped at a
character boundary before 96 bytes, plus any marker. Long rows have 180–182
words. Lowercasing the alphabets, including the generated uppercase terms,
leaves all constituent scalars unchanged under NORMALIZE. This was checked
against the generated scalar masks. The only activation is an optional
single Q in ASCII or a fullwidth A on the other scripts, at the head or
tail. Hits are still permitted. The two normal proof assertions about
injections are omitted in these diagnostic cases because truncation and the
marker can change the number of matches and where they first occur.

Dropping the check reduced CPU cost 10.91% on non-ASCII short rows with
a tail edit and 9.28% on non-ASCII long rows with a tail edit. It raised
CPU cost 18.80% and 5.36% on their respective unchanged controls. The
12 non-ASCII short unchanged query cells all cost 12.53% to 26.68% more.
A head edit cost 0.43% less on short rows and 3.01% more on long rows.
Across all 96 cells including ASCII CPU cost rose 0.15%. The ordinary
population of 64 varied and 16 short corpus cells measured +0.74% CPU,
including +3.60% across 16 Han cells. This small overall effect alone
would not resolve the choice.

## Checks

The main patch contains 2 new tests. With shared.patch, all 217 native
library tests passed. Formatting and Cargo Clippy for the Rust library
and tests passed with warnings denied. The emulated AArch64 musl run
passed all 15 mapping tests, including every generated scalar key at a
varying byte offset, and mixed edits at block boundaries. See
flowo7shared-tests.log, flowo7shared-clippy.log and flowo7shared-arm.log.
The worktree was restored to flowo7.patch alone after the trials.

The avx2.py and avx2.rs files are untested notes outside the proposed patch. The AVX2-only fallback uses the established scalar walk.

## Paired v7 extension results

The summary in extension-summary.log uses shared as the unchanged control.
The local 90th-percentile drift factors above unity were 4.17% CPU and
4.15% elapsed. Across 168 cells CPU cost changed by −5.84% and elapsed cost
by −5.86%. The serial and batch CPU changes were −5.99% and −5.70%.
Generated cases changed by −7.79% CPU and the corpus cases by +0.67%.
Both clocks cleared their control bands in both fresh pairs on 63 cheaper
and two more expensive cells. These are targeted inputs with repeated
dictionaries, and the two populations should be considered separately.

The two more expensive cells were repeated independently with matching A/A
trials using three pairs, six blocks and 12 ms. Short mixed Chinese is_match
repeated at +7.27% CPU and +7.28% elapsed. The 2,048-rule mixed folded
batch_match_ids case came back at −1.12% CPU and −1.13% elapsed. These
focused follow-ups carry no extra weight in the original comparison. The
short Chinese rows seldom reach the vector path. Even a small extra test
on a hot short-input path or changes in instruction layout may matter.
No causal attribution was isolated for that remaining regression.
