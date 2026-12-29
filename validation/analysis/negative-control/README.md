# CJK negative control for views11 versus ends10

**Keep the regression visible. Defer a code change.** Japanese CPU moved up in both worker orders, +7.01% / +7.37% single and +7.73% / +7.26% batch over 72 cells each. The strongest lead is placement of the UTF-8 loop shared by these workers. This is an association across existing builds. The evidence does not justify padding, a different query route or a language-specific workaround.

## What ran

Each row compares the same archived cell. CPU is views11 over ends10 in original and swapped worker order. The next two columns give shares of exclusive ends10 instructions, counted per complete pass. The final column gives additional indirect calls and data reads within the matcher, equal in each cell.

| Cell | CPU original | CPU swapped | changed_suffix | InStartOrder visit usize | Extra calls / reads |
| --- | ---: | ---: | ---: | ---: | ---: |
| ja long head128 find | +17.44% | +13.42% | 62.89% | 13.21% | 30 |
| ja long tail128 is_match | +22.52% | +16.41% | 45.43% | 43.22% | 88 |
| ja long tail128 match_ids_into | +25.66% | +11.58% | 46.09% | 45.03% | 15 |
| zh short tail128 is_match | +9.99% | +6.48% | 35.21% | 32.77% | 127 |

These were four unusually adverse single-query cells selected for profiling. All cleared the original paired A/A screen, none the swapped two-clock screen. Wall drift in that screen was 55.92%. The all-Japanese results come from `../reverse/oriented.txt`. The four cells cover two Japanese dictionaries and one Chinese dictionary. They cannot establish how the whole panel ran.

For each binary we subtract exclusive event totals by object and symbol in the 10-pass run from those in the 30-pass run and divide by 20. Costs following `calls=` are excluded to prevent double counting. The sums reconcile to every Callgrind `totals:` event. The constant two-instruction difference from `summary:` cancels. Units and proof hashes match across repetitions, binaries and native runs. **Every matcher symbol has the same exclusive instruction count and write count per pass.** Whole-process instruction differences of −1.30 to +3.25 belong to worker verification, formatting and core memrchr. The 25-symbol union in `hot.tsv` and `symbols.tsv` retains symbols with at least 0.5% in either worker, plus changed indirect-call sites, covering 97.99–98.93% of total instructions per cell.

## Actual x86-64 code

Both worker SHA-256 values match the archived probe and reverse digests. Addresses below are ELF virtual addresses. `symbols.tsv` also records on-disk offsets, lengths, alignment, binding and full function hashes. The two binaries are different.

* `changed_suffix` moves from 0x60d470 to 0x60d580. The only differences within 711 bytes are the displacements of two RIP-relative LEAs at +0x51 and +0x1a6. Both resolve to 0x220a3 in both images. All 2,228,224 bytes of the scalar mask match. The scalar mask test JNE at +0x1bc and the return to the test after decoding three bytes at +0x23e occur at 0x60d62c and 0x60d6ae in ends10. Both instructions straddle 64-byte boundaries at 0x60d73c and 0x60d7be in views11. Three-byte CJK input makes both branches relevant when the scalar loop runs.
* `InStartOrder::visit::<usize>` moves from 0x460480 to 0x4604c0 with 6,540 bytes. The six-wide prefix callback moves from 0x5a8d00 to 0x5a8cd0 with 533 bytes. Both match except PC displacements. Overall, 19 of 25 selected bodies differ only at encoded PC displacements. This checks differing bytes and instruction boundaries. It does not assert equivalence of every external target.
* All six remaining callers contain a real encoding change. A direct five-byte call to the local `changed_suffix` becomes a six-byte indirect call through GOT slot 0x6a0b88, whose ELF relative relocation resolves to 0x60d580. Only `scan_folded` and `Group::exact_view` contribute these calls in the four deltas. The first row has 3 and 27 respectively. The other rows use `scan_folded` alone. Indirect branch misses do not rise in simulation. After ignoring padding, branch addresses, RIP addresses and that call substitution, five callers match textually. `scan_folded::<false,false>` also reorders a byte load and store and changes register selection near 0x48d39b versus 0x48d3dc. These line-only profiles cannot identify a specific dynamic instruction within a symbol.

## Cross-check and limits

`controls.tsv` covers all 11 non-control variants in this round with archived natural-cjk panels paired directly against ends10, under the same digest checks. Each has the same 711-byte suffix body modulo PC displacements. All six with the two split branches (bounds, mask, views, walk, rank and labels) show Japanese single CPU +5.31% to +7.44% and batch +6.78% to +7.73%. The five other placements span −1.52% to +1.39% single and −0.79% to +1.33% batch. Five of the six slower builds still call directly. Combined11 uses the GOT and shows −0.25% / +0.41%. An extra read is real, but it is a weak explanation for the shared regression.

This cross-check is exploratory. Variants differ in other code and execution schedules. Callgrind simulates caches and branches, with no direct evidence of hardware front-end stalls or exact hot instruction addresses. A placement-only intervention would be needed for causal attribution. Removing redundant scalar work could be investigated separately if supported by broader evidence. These four deltas give no indication that views11 added such work.

## Offline replay

From this directory, with the original scratch tree, GNU binutils, Python 3 and the repository's native_report.py available, run

```sh
python3 -B audit.py > audit.txt
python3 -B check_callers.py > callers.txt
python3 -B controls.py
sha256sum --check SHA256SUMS
```

No worker runs, builds, new profiles or timing jobs are part of this check. `changes.tsv` lists every self-cost change in instruction, read, write, conditional and indirect branch counts or indirect misses. `calls.tsv` reports static sites including untaken ones. `displacements.tsv` covers the suffix body. `branches.tsv` gives inclusive branch byte ranges per image. In `controls.tsv`, selected columns use the four cell names or their batch equivalents with fixture weighting. They are separate from the 72-cell language summaries.
