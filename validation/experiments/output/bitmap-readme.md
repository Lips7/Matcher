# Bitmap promotion retention diagnostic

Use a detached worktree of 72e4772. Apply one of nonsticky.patch, noretain.patch,
or sticky.patch and apply bitmap-probe.patch. All three compile the same production
source except for Seen::restart. Each uses the proposed batch dispatch in prepare,
with BatchDfa::scan marked inline(never). The first leaves restart inlinable, the
second marks restart inline(never), and the third keeps this latter attribute and
restarts a promoted bitmap instead of returning to the inline array. The production
code of sticky.patch matches the candidate in results/sticky.patch.

Each diagnostic batch has 256 rows and a 1,024-term dictionary of five-byte ASCII
terms from the existing batch fixture. Every document is different within its case.
Each term occurrence occupies five bytes followed by a separator. The longest row
is 192 bytes. Row generation rotates term IDs. Every result is checked against
known IDs and byte ranges before timing. The worker checks all rows in both APIs
even when only one is timed.

* Numeric selectors give distinct hits per row, each term appearing once.
* sparse-after-dense and four-after-dense start with four 32-hit rows, promoting
  all four lanes, followed by 252 rows of one and four hits respectively.
* sparse-repeated and four-repeated use the same dense prefix then repeat the one
  or four terms for 32 total occurrences per row.
* alternating changes between 16 hits and one hit per row. alternating-groups
  changes every four rows.
* five-repeated cycles over five terms for 32 total occurrences in every row.

The standalone diagnostic was linked with rustc -C lto=thin -C codegen-units=1
-C opt-level=3 against the locked bench-profile library. Run bitmap-build and
bitmap-link with each label (from a new scratch directory) after applying its
corresponding patches. Run all commands pinned to CPU 0 with CARGO_BUILD_JOBS=1.
The bitmap-run script invokes scripts/perf/native_pair.py with six blocks of four
12ms samples. The first comparison is nonsticky to sticky (bitmap-matched) and
the second is noretain to sticky (bitmap-isolated). The raw samples have .tsv
extensions. The .txt summaries show CPU change per document as their first
percentage. Negative means the retained bitmap was faster. Treat small changes
as exploratory, especially when the median absolute deviation is high.
