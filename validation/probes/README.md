# Independent prefix scans

The A executable is cont-admit from 17cd04b. Every candidate patch applies directly to 17cd04b in its own worktree. 8-tests.patch includes the query implementation from 8.patch and two test changes. 9.patch includes its corresponding tests. The other patches are historical experiments. Version numbers skip variants screened outside the full harness.

## How the candidates work

* 1 selects 16 bits of an eight-byte prefix by bit balance, always retaining a UTF-8 lead bit. BMI2 PEXT packs them into one direct lookup. Short literals are installed at every possible continuation of the selected bits. Within a bucket, dictionary order puts each matching prefix ahead of any extensions, and all bytes are checked. This lost heavily on clustered dictionaries.
* 2 replaces PEXT with one little-endian product. Bits 16–31, 32–47 and 48–63 give independent keys for four, six and eight byte prefixes. The extra lookups and verification calls were expensive.
* 3 uses SSE2 to restrict those probes to positions with two non-ASCII scalar leads. Other architectures have a word-at-a-time fallback. 7 also packs the pending bucket heads together. Both were slower overall.
* 8 returns to PEXT, bounds each bucket at 16 and estimates verification work using the sorted dictionary joined by spaces. It allows one extra check per five sample bytes. The existing PrefixIndex has priority. Other platforms and CPUs without BMI2 retain their usual scanner. PEXT is slow on some older AMD CPUs. No such CPU was timed.
* 9 uses a portable 64-bit mask and multiplication. It selects up to 21 input bits, expands at most seven wildcard bits per word before mixing, and deduplicates bucket entries after mixing. All reads are checked. This version uses safe Rust throughout.

## Reading the measurements

These are paired runs on logical CPU 2 with concurrent jobs on other cores. The last three fields in results/labels are target milliseconds per slot, blocks per process pair and independent process pairs. native_pair checked work and result digests. report.py uses native_report to check matching A/A and A/B schedules and proofs. It averages log ratios by case, and separately estimates costs for one document per case. Negative means lower cost. Low and high require both clocks in all pairs to exceed the absolute A/A log drift p90. This is screening evidence from one machine.

| Version | Panel | Cells | gCPU | gWall | Unit CPU |
|---|---|---:|---:|---:|---:|
| 1 | vocab-lit | 120 | −7.73% | −8.01% | +19.16% |
| 2 | vocab-lit | 120 | +76.60% | +80.48% | +53.63% |
| 3 | vocab-lit | 120 | +10.09% | +10.17% | +1.07% |
| 7 | vocab-lit | 120 | +12.01% | +12.89% | +0.66% |
| 8 | vocab-lit | 120 | −13.74% | −13.77% | −7.88% |
| 8 | vocab-pilot | 192 | −9.55% | −9.72% | −8.82% |
| 8 | vocab-further | 192 | −6.50% | −6.87% | −5.64% |
| 8 | vocab-build | 32 | +20.05% | +20.88% | +31.09% |
| 8 | unseen | 180 | −3.28% | −3.40% | −2.36% |
| 8 | unseen-batch | 180 | −2.14% | −2.15% | −0.66% |
| 9 | vocab-lit | 120 | −11.21% | −11.71% | −7.01% |
| 9 | unseen | 180 | −0.32% | −0.51% | +0.84% |
| 9 | unseen-batch | 180 | −1.02% | −0.82% | −1.33% |
| 9 | vocab-build | 32 | +22.56% | +22.82% | +32.33% |

vocab-lit contains is_match and find_all_into with Arabic, Greek, Hebrew, Hindi and Russian dictionaries. It was used for development. vocab-pilot covers the same two APIs across eight languages and includes the development cases, while vocab-further covers find and match_ids_into on those same inputs. Do not combine these panels as independent observations. For version 8 on the eight additional languages in unseen, most of the improvement comes from Ukrainian and Bulgarian. In the 192-term Ukrainian dictionary the long exhaustive calls still cost 16–27% more CPU. On the development panel two Hindi witness cells also rose 15–25%. Extra work outside the new scanner can change through binary layout.

For version 8, the admission script reports projected-index bytes in isolation, with zero for declined dictionaries. It omits transient allocations, the shared packed dictionary and the existing PrefixIndex selection. Four of 15 unseen dictionaries passed its test, occupying 134,376–236,072 bytes. None of the tier panel dictionaries qualified. Version 9 admitted six of the 15 additional dictionaries. Its broader coverage made the 192-term Persian dictionary expensive. Long exhaustive calls there took 22–25% more CPU. The two projected indexes remain experimental given the dictionary sensitivity and the cost of construction even for many eventual declines.

## Reproduction

Set D to the directory containing this README. The local build and measure wrappers require the original scratch tree, benchmark extension from continuum/kit/extended.patch, matching data roots, and the cont-admit worker. Run from the repository root with the chosen patch applied. For archived comparisons only the repository's Python scripts and the TSV files are needed.

```sh
"$D/audit"
PYTHONPATH=scripts/perf python3 -B "$D/report.py" vocab-lit 8
PYTHONPATH=scripts/perf python3 -B "$D/report.py" unseen 8
```

The external data comes from the checksum-verified Unicode panels in Matcher tag `archive/matcher-continuum`. Its `validation/replay.py` accepts `--bins BASE CANDIDATE` for extended profile workers. It can recreate the vocab-pilot, vocab-further, vocab-build, unseen and unseen-batch panels. vocab-lit is the subset of vocab-pilot in plans/vocab-lit.txt. For the archived unseen sizing, use the generated data with native_pair.py and a 2 ms target. The older replay script defaults to 3 ms.

The initial unit run in test-plan-first.log exposed a compiler test asserting the old scanner shape. The updated fixture includes a single-scalar literal to keep testing the original scalar plan and its auxiliary DFA. A separate test directly checks projected prefix order, wildcard keys, arbitrary offsets and tails against literal search. tests.log records the revised run. All 259 library tests passed for version 8.


The first version 9 fixture was declined by its own cost gate, while the other 258 tests passed. The test-selection-9.log records this. Fixed-width filler numbers in 9.patch make the intended scanner eligible. This fixture-only change preserves the profiled query implementation. The ARM64 QEMU test in arm9.log checks the projected prefixes, wildcard expansion and tails. It makes no claim about native ARM speed. All 259 native library tests passed in tests9.log.

[Review notes](review.md) cover the separate normalization and SIMD evidence ideas.
