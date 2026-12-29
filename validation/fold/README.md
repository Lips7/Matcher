# Joined scans for compound rules

This folder preserves the per-variant experiments against Matcher e5f9782. Each worker used the same benchmark extension and the same input as its control. The sample files contain selectors, checksums, pass counts and timings only. Corpora, rule sets and binaries are excluded.

## Interpretation

Lower time is better. Each fixture counts equally after averaging its API log time ratios. A lower or higher flag requires every pair on both CPU and wall time to clear the corresponding 90th percentile of absolute median baseline-control log drift. The flags are screening diagnostics. They do not establish statistical significance. For example, on natural CJK those thresholds were 5.14% CPU and 7.04% wall. The optional volume column weights CPU deltas by median baseline cost per unit, giving each fixture/API one unit. Production workloads may differ.

Each main panel used two fresh worker pairs pinned to CPU 3, four alternating ABBA/BAAB blocks and a 3 ms target per sample. The narrower rechecks used three pairs at 5 ms. The native harness checks the pass counts, units and result proofs. See results/schedules.txt for exact settings and qa for executable hashes, section sizes and host details.

| Panel and variant | Cells | CPU | Wall | Lower | Higher |
| --- | ---: | ---: | ---: | ---: | ---: |
| Natural CJK single, barrier | 216 | -17.38% | -18.08% | 81 | 0 |
| Natural CJK single, prefix | 216 | -6.81% | -6.74% | 76 | 18 |
| Natural CJK single, both | 216 | -29.95% | -31.10% | 148 | 1 |
| Natural CJK single, pair | 216 | -32.76% | -33.42% | 155 | 0 |
| Natural CJK batch, pair | 216 | -32.85% | -33.47% | 153 | 0 |
| Natural CJK build and drop, pair | 18 | -18.78% | -18.89% | 15 | 0 |
| Core Han single, pair | 16 | -17.76% | -17.89% | 8 | 0 |
| Core Han batch, pair | 16 | -18.36% | -17.73% | 8 | 0 |
| Natural Hindi single, pair | 72 | -2.20% | -2.36% | 7 | 1 |
| Fresh single, pair | 72 | -0.05% | -0.56% | 0 | 0 |
| Fresh batch, pair | 18 | -0.30% | +0.88% | 0 | 1 |
| Rules single, pair | 288 | +0.76% | +0.64% | 0 | 2 |
| ASCII-only misses, pair | 54 | +12.23% | +13.24% | 0 | 24 |
| Fresh single, short | 72 | -5.68% | -5.91% | 26 | 1 |
| Fresh batch, short | 18 | -0.66% | -0.35% | 1 | 0 |
| Rules single, short | 288 | -5.70% | -5.96% | 110 | 0 |

The three narrower rechecks cover 36 cells around four slower pair results in Hindi, Fresh and Rules. None remained flagged higher. The ASCII-only control is a separate, material slowdown on randomized miss documents of 80–99, 320–339 and 4096–4115 bytes with nine CJK head dictionaries. Those numbers predate the proposed ASCII bypass. The short variant saved CPU on short and medium singles in Fresh and Rules, with long singles at +1.26% and +0.85% respectively. Do not sum gains across variants.

## Variant boundaries

The five measured patches in patches each apply independently on e5f9782.

- **barrier** allows a nonempty replacement that emits only ASCII to separate stable, entirely non-ASCII terms. Raw boundary guards still inspect source characters. A transformed guard could observe changed word boundaries and excludes this optimization. Any replacement emitting non-ASCII, such as ⾒ to 見, still takes the projection path. See results/exposure.txt for dictionary eligibility and document edit counts.
- **prefix** reuses the six- or nine-byte prefix search for a single joined group. It verifies full spellings. Start order implies end order per fixed spelling, and projection is monotone. Threshold-one alternatives can keep independent minimum endpoints. Shared counters above one with multiple spellings retain the ordered scanner. The separate plain literal prefix path and its ordinal mapping remain unchanged.
- **both** combines the first two patches.
- **pair** shares the start-order visitor through a callback and uses a pair filter only if the product of mask densities is at most 1/16. The executable text increase drops from 353,708 bytes for both to 80,548 bytes for pair. Resident memory was not profiled. On natural CJK, CPU fell 53.67% for Chinese, 24.22% for Japanese and 13.39% for Korean. The volume-weighted CPU change across all 216 cells was -35.51%.
- **short** uses a complete direct evidence scan for a folded group of threshold-one conditions when only ASCII case can change. Hits share intervals and boundary classes across scopes. Uppercase source bytes reject inexact raw matches. Long exhaustive scans retain retirement. Witnesses limit the additional input probe to 512 bytes.

The after-barrier patch adds the pair engine and integration tests on top of barrier. The short-ready and ascii-skip proposals each apply after c0c0759, or after 777eaa0 plus veto-context. The short-ready patch includes the short engine with targeted tests and design notes. The ASCII bypass relies on the joined plan preserving ASCII and every indexed prefix beginning with a three-byte scalar. Both integration proposals passed patch application checks. Benchmarks here cover the standalone workers only. The added integration tests and the ASCII bypass still require validation in the combined tree.

## Reproduction

From this directory, Python 3 can recompute the archived comparisons without a checkout or corpus.

```sh
python3 -B report.py natural-cjk barrier prefix both pair
python3 -B check.py pair natural-cjk-batch natural-cjk-build core-han natural-hindi fresh-eval rules-eval ascii-control
python3 -B check.py pair natural-hindi-check fresh-check rules-check
python3 -B check.py short fresh-eval rules-eval
```

To rerun timings, set FOLD to the absolute path of this folder and run from a Matcher checkout containing e5f9782. The script creates a temporary detached worktree, compiles both workers in the new work directory, then runs the control and variant. Choose a permitted CPU. Use --limit 6 for a smoke run. The core-han panel accepts the checkout itself as its data argument. External panels require a fixture directory containing external/index.tsv and its named rules and documents. Natural CJK and Hindi use the compounds challenge from archive/matcher-rethink, validation/mine/challenge.py. The check panels reuse the corresponding evaluation data.

```sh
python3 -B "$FOLD/replay.py" core-han pair . /tmp/fold-core --cpu 3
python3 -B "$FOLD/replay.py" natural-cjk pair "$COMPOUNDS" /tmp/fold-pair --cpu 3
python3 -B "$FOLD/ascii_control.py" "$COMPOUNDS" /tmp/fold-ascii-data > /tmp/fold-ascii-selectors
python3 -B "$FOLD/replay.py" ascii-control pair /tmp/fold-ascii-data /tmp/fold-ascii --cpu 3
python3 -B "$FOLD/exposure.py" "$COMPOUNDS"
```

The library logs record 246 passing tests for barrier and 247 for both and pair. The independent single-rule oracle exercised 6,012 document and dictionary combinations across ten result contracts on pair. To repeat in a disposable checkout at e5f9782, run the following commands.

```sh
git apply "$FOLD/patches/pair.patch"
cargo test --locked -p matcher_rs --lib -- --test-threads 1
cp "$FOLD/oracle.rs" matcher_rs/tests/fold_oracle.rs
cargo test --locked -p matcher_rs --test fold_oracle -- --nocapture
```
