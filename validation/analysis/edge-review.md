# Boundary metadata review against 9b9fdadf

**Retain the flat boundary table.** Its semantics match the previous scalar predicate. The pilot shows useful short, medium and long gains beyond the original scripts. A compact table is a separate optional size experiment. There is still a material sparse regression to investigate. Avoid combining the guard and AVX2 benefits arithmetically.

## Correctness, build and portability

* `edges8-all.patch` generates the raw classification for every Rust char with exactly the original underscore-or-alphanumeric predicate. A scalar without a mapping has that bit replicated to both normalized sides. For a mapped scalar the neighbor on the left contributes the **last** output scalar, and the neighbor on the right the **first**. The missing-neighbor case still passes. An empty replacement uses the original scalar, matching the former helper. Correctness of using immediate neighbors in a normalized source walk still depends on nondeletion, as it did before this patch.
* Raw classification is shared by guard normalization during construction and by guards in raw or already projected text. This preserves the handling of nonword pattern edges, unions of guards, counts, aliases and original ranges. A guard on an already projected match must continue using class on that view. Applying normalized_class there could fold the neighbor twice.
* `publish8-all.patch` nests the old two transform flag updates under the same normalization condition. The folded and non-ASCII criteria are equivalent. Its AVX2 specialization is independent of the boundary proof. `proof8-all.patch` and `publish8-all.patch` differ only in the test iterator in tests/unit/search/quads.rs, so the production code tested by the combined profile is equivalent. The new all-scalar test compares each of the three generated bits to the target-side scalar reference. The adjacent-key test also exercises actual transformations. Adjacent windows do not enumerate every neighboring pair, which is fine given the independent per-scalar proof. The tests still need ordinary empty-end, overlapping span and guarded-expression integration coverage. Existing query tests provide it.
* The table uses bytes, so byte order and alignment are immaterial on x86, AArch64, Wasm or big-endian targets. Valid Rust chars are never surrogate values and the maximum index is the final byte. No Unicode data is fetched during the build. The existing Cargo script reads the bundled mapping, tracks process_map and writes only under OUT_DIR. The new predicate uses the host Rust standard library's Unicode data. Conventional Cargo cross-builds use matched host and target toolchains. With a manually mixed sysroot, the all-scalar test would be important. Record the Rust version in reproducibility notes. The old predicate was already Rust-Unicode-version dependent.
* The host now classifies 1,112,064 valid scalar values and the 6,432 normalization entries once per crate build. Generating the vector adds about 1.06 MiB of temporary host storage. The output is immutable and shared by all matchers and threads. There is no per-matcher Unicode scan, new crate or runtime initialization pass. A wasm module can still pay the full data-segment initialization cost. Native memory typically faults in accessed pages and shares clean read-only pages across processes. Do not infer peak resident memory or build-time cost from file size.

## Footprint and code generation

The four observed word_edges.bin files from the base release, eighth debug, lint and test target directories had the same SHA-256, `85de17475c33c1722f69abbfd39b22fdce76a0be2621544bf4c518962acb8e71`. The raw and normalized left flags differ for 835 scalars. Raw and normalized right differ for 774. Left and right normalized bits differ for 97, so collapsing them would be incorrect.

`size -A` on profile-on-stack6 and profile-on-edges8 gives .rodata 3,158,165 → 4,272,277 bytes, exactly 1,114,112 extra bytes. Their .text sections are 2,405,174 → 2,405,142 bytes. With the same x86 GNU objdump options, the boundary::class symbol shrinks from 594 to 318 bytes and 174 to 101 static instructions. This measures code size only. All four Rows::walk instantiations for scan_folded retain their 609-byte bodies and instruction mnemonic sequences, and the stable nonretiring callback remains 1,666 bytes. Entrypoints move by −16 modulo 64. A sparse regression cannot be assigned to table lookup cost solely from these numbers.

The flat data alone compresses to 2,927 bytes under zlib level 9. Distribution size and loaded footprint are different concerns. This version's last nonzero byte is U+3FC3F. A generic generator could retain through the last nonzero value and append one zero sentinel, resulting in 261,185 bytes here, and query via `edges[(ch as usize).min(edges.len() - 1)]`. A checked get with a zero default also works. Compute the cutoff from the emitted data on every build. Never hard-code this Unicode version's endpoint. This saves 852,927 bytes at the cost of a comparison and potential dependency before each load. A 128-byte deduplicated page layout would need 225 different pages plus 8,704 byte indices, or 37,504 bytes today. It would add a second dependent load and needs overflow handling for a different Rust Unicode version. Reusing spare transform_scalar_mask bits is possible but also changes the invariants of ASCII_STAGES, mask generation and prefix tests. I would leave those separate. If a small-footprint target matters, try only the trimmed contiguous table in parallel. The user explicitly allows space for faster lookups.

## Pilot measurements

`edge-review.py` reads eighth/runs and the saved expression inputs. It validates matching A/A plans and semantic proof signatures via native_report. Two process pairs with four blocks at three milliseconds per side are a screen. Each grouping below gives equal log weight to each fixture after averaging methods. Unit and replay use baseline CPU per document and per corpus pass. The final sensitivity column multiplies the per-document cost by the number of syntactic rule segments before canonicalization, counted by the unescaped AND and veto delimiters in this generated panel. This weights large rule sets more heavily. It does not model caller traffic or the physical number of executed operations.

| Cohort | API cells | gCPU | gWall | Unit CPU | Replay CPU | Segment sensitivity |
|---|---:|---:|---:|---:|---:|---:|
| Single combined | 1,332 | −7.37% | −8.17% | −7.73% | −8.03% | −11.52% |
| Single short | 444 | −7.01% | −7.43% | −8.01% | −7.80% | −12.66% |
| Single medium | 444 | −7.61% | −8.66% | −9.07% | −9.13% | −13.50% |
| Single long | 444 | −7.49% | −8.42% | −7.53% | −7.49% | −11.22% |
| Single excluding both natural panels | 756 | −4.25% | −4.54% | −4.20% | −4.65% | −4.74% |
| Matched case and extra-language singles | 468 | −6.09% | −6.72% | −4.81% | −5.30% | −5.39% |
| Same groups, batch | 468 | −5.89% | −7.13% | −3.64% | −4.16% | −4.03% |
| Ordinary rules | 288 | −1.18% | −0.90% | −1.99% | −1.94% | −2.12% |
| Unguarded control | 72 | −0.58% | +1.09% | −1.95% | −1.89% | −1.95% |
| Guarded with any wide neighboring character | 988 | −9.31% | −10.38% | −8.78% | −9.20% | −12.22% |

* The sample contains 111 single fixtures per width and only 39 batch fixtures per width. The first and seventh rows have different workloads. Compare modes using the common 468-cell set. The batch holdout alone is −0.49% unit. The additional-language batch panel improves 14.76% by unit. A standard Latin-only query should not be sold on the larger estimate.
* Under the two-clock A/A screen, 284 singles improved and 13 regressed. No unguarded control crossed either direction threshold. Among the 988 single cells with any non-ASCII neighbor at a guarded lexical hit, 282 improved and 12 regressed. The static classifier computes complete lexical occurrences of distinct guarded words within each scope. Early exit, failed raw aliases, retired targets, postings and guard normalization all affect actual visits. This is a static measure of exposure.
* Natural high-frequency dictionaries yield −15.33% single unit CPU, versus −9.22% for low-frequency dictionaries. Ten of the thirteen single upward flags occur in the two low-frequency 128-rule Arabic/Hebrew sets. They have only 155 potentially guarded occurrences over 411 row uses. The subset shows +12.43% gCPU, −4.62% unit CPU and +2.39% replay CPU. Do not bury that regression in a pooled mean. Inspect whether the inner transition loop changed layout and compare route counters. Avoid script-specific admission criteria.
* Follow-up against final/runs/natural-other-proof8.tsv confirms the cost concentration. The 360-cell natural-other set improves 11.96% gCPU and 13.06% unit CPU. The AR/HE tail128 subset of 24 cells has +10.53% gCPU, −8.33% unit, +1.53% replay. Its eight medium cells alone worsen by 38.27% unit and 42.40% unit wall. In the edges-only pilot these eight were +31.66% and +34.00%. Both binary pairs show seven flags in the medium subset. These comparisons localize the problem but do not identify the cause.
* Reproduce with `python3 -B edge-review.py`. The plain report is edge-review.txt. `python3 -B edge-eligibility.py --flags PATH_TO_word_edges.bin` generates edge-eligibility.txt with each guarded lexical occurrence counted once per spelling and scope. These scripts use the archived working directories by default and accept --repo and --scratch. No Rust build or timing was performed in this review.

## Next opportunity

**Test a right-first boundary predicate where the caller only needs a pass/fail.** Use the existing source or normalized right flag. For a guard mask g, let r be 1 iff the right edge passes. Take the two bits `pair = (g >> (2 * r)) & 3`. A zero pair rejects and a pair of three accepts immediately. Otherwise classify the left neighbor and select bit zero or one. This is exactly the existing left + 2×right truth table and preserves union guards. Use ordinary source flags in projected views, normalized flags only at direct normalized-label hits. Keep class caching across subscribers and observed_guard_classes, which require the full class. Start at scan_folded and scan_normalized in query/position.rs.

The independent lexical overlap pass found 296,044 guarded occurrences, of which 130,062 (43.9%) have a decisive failing right edge. In 32,433 cases this saves decoding a non-ASCII predecessor. The corresponding short/medium/long proportions in the natural panel are 49.2%, 48.6% and 47.9%. Case-variety medium has 19,224 failing right edges among 42,556 hits. Repeated end positions across distinct guarded spellings in a scope account for just 3,347 events (1.1%), so a mutable endpoint cache ranks below this experiment. The short-circuit branch can mispredict, passing words incur extra control flow, and the position code already has multiple monomorphizations. Measure full-word hits, ASCII-only controls, one-sided guards, unions and failed-edge substrings. Keep the existing generic class if the branch wins only when almost every boundary fails.

## Follow-up on short sparse hits and literal witnesses

Two otherwise different regressing groups share the dense scalar loop in `matcher_rs/src/search/xor.rs`. These are **sparse hits in a dense automaton**. The following evidence localizes the loop. Identifying which front-end bottleneck accounts for the deltas requires a controlled comparison.

* For the unseen rank dictionaries whose alphabet contains only two-byte scalars (bg, fa, hy, uk, ur), the saved trace shows dense rows with lead or non-ASCII start filters. The plan still builds a Charwise primary index. Both ordinary witnesses and earliest matches call `Rows::first`. These paths have no guard or projection. The batch DFA probe cannot take a Charwise index, so first-result batches use the per-row scanner. Exhaustive scans have separate auxiliary byte automata and other callback variants.
* The two natural tail128 Arabic and Hebrew dictionaries have 128 distinct spellings each, all initial scalars non-ASCII, no unstable raw keys, maximum posting multiplicity two, and at least four disjoint spellings under the greedy test in `plan::select`. The two-byte starts exclude independent PrefixIndex, Quads and ASCII folding. Mixed positive, guarded and counted rules admit JointFold with a Charwise index and dense rows. All 150 medium documents have zero keys in NORMALIZE.txt. Together they contain 32,416 two-byte scalars and 7,907 ASCII scalars. Each is shorter than 4096 bytes. The nonretiring `scan_folded::<false,false>` variant visits dense rows. All 42 long documents reach 4096 bytes. Their exhaustive queries use `<true,false>`. Boolean witnesses keep the nonretiring variant. The local gains and regressions split along this boundary.
* For proof8 against stack6, the two-byte-only dictionaries show Boolean geometric CPU +12.9% single and +16.8% batch (30 cells each), find +8.7% and +7.9%. The other 15 dictionaries by length, mostly three-byte text, give +0.4% and −1.4% Boolean, +0.6% and −0.8% find. The two exhaustive methods on the two-byte dictionaries stay within 1% geometric CPU either way. In AR/HE tail128, long single Boolean is +41.8% while find, find_all and match_ids improve 19.8–21.9%. Long batch Boolean is +37.1%, with the other three improving 19.1–21.8%. Both medium panels regress across every API. These are observed divergences with different callbacks, text lengths and hit densities. No call counters were added.

| Hot loop, x86-64 | stack6 cmp / jbe | edges8 and proof8 cmp / jbe | Body bytes |
|---|---|---|---:|
| Rows::first | 35638e / 356390 | 46633e / 466340 | 387 |
| scan_folded false,false | 356c0e / 356c10 | 466bbe / 466bc0 | 609 |
| scan_folded true,false | 3570ee / 3570f0 | 46709e / 4670a0 | 609 |

The hot `cmp $0xdf,%al` followed by a taken `jbe` on two-byte inputs moves across a 64-byte line boundary for both regressing variants. The third variant moves across a 32-byte boundary instead. Relative bytes in all three bodies match until offset 0x163 (first) or 0x1f9 (folded), after the tight traversal loop. Remaining differences are displacements to callbacks and cold paths. The generated 0x110000-byte table has a size divisible by 64. Exception and unwind sections also changed size, shifting the start of .text from 0x33ea90 to 0x44ea40, −16 modulo 64. Two separately built candidates with identical entry offsets are weak evidence for causality. Alternatives include branch prediction, target fetch, instruction-cache alignment and other code placement effects.

Reproduce the disassembly on the retained workers with GNU binutils. The ranges are specific to these binaries.

```sh
cd /workspace/scratch/batchlab
for v in stack6 edges8 proof8
do
    f=profile-on-$v
    readelf -SW "$f" | grep -E 'rodata|gcc_except|eh_frame|\.text '
    nm -nCS "$f" | grep -F 'xor::Rows>::walk::' | grep -E 'Rows>::first|scan_folded<'
    start=0x356320
    if [ "$v" != stack6 ]; then start=0x4662d0; fi
    objdump -d --start-address="$start" --stop-address="$((start+0xf80))" "$f" | cut -c1-62 | grep -A1 'cmp.*0xdf'
done
```

For the subgroup ratios below, the script follows the stored A/A schedule and reads only completed TSVs. The two-byte set agrees with `sixth/literal-counts.txt` and the corpus under `/workspace/scratch/continuum/main/unseen/data/external`.

```sh
cd /workspace/scratch/ongoing/eighth
PYTHONPATH=/workspace/Matcher/scripts/perf python3 -B - <<'PY'
from collections import defaultdict
from pathlib import Path
import native_report as n
for panel in ['unseen', 'unseen-batch', 'natural-other', 'natural-other-batch']:
    stem = Path('final/runs')
    plan, base, groups = {}, {}, defaultdict(dict)
    control = n.read(stem / (panel + '-aa.tsv'), plan=plan)
    data = n.read(stem / (panel + '-proof8.tsv'), plan=plan, baselines=base)
    for key, sample in data.items():
        _, case, api = key.split('/')
        lang, size, family = case.split('-')
        if panel.startswith('unseen'):
            bucket = 'two' if lang in ('bg','fa','hy','uk','ur') else 'others'
        elif lang in ('ar','he') and family == 'tail128':
            bucket = size
        else:
            continue
        groups[bucket, api][key] = sample
    for bucket, values in sorted(groups.items()):
        print(panel, bucket, n.summarize(values, n.drift(control)),
              n.cost_mix(values, base, replay=False)[:2])
PY
```

**Controls and possible correction.** Shift the text layout in a diagnostic build, verifying actual branch addresses with objdump. Two or more distinct offsets with the same hot-loop bytes would separate a placement effect from a general improvement. Padding is a diagnostic only. A cleaner source trial is to replace the running `char_indices()` offset with a `chars()` cursor. Compute `text.len() - chars.as_str().len()` only on acceptance, or subtract the scalar width from that exclusive end to obtain the start of a projection barrier. This removes one unconditional subtraction and addition from a typical nonaccepting iteration in the old machine code. Verify that the new code really shortens the miss loop and check dense-hit and alias controls.

The sparse scalar fallback in `Trie::walk` already uses a single byte cursor for addressing and end offsets. There is no duplicated char_indices update to eliminate. An independent simplification would share a label lookup for a decoded scalar with the dense path and use `chars()` in place of the manual UTF-8 decoder. That could remove checked secondary byte loads and redundant supplementary decoding on alias input. The sparse fallback currently discards an unmapped four-byte scalar without decoding its payload, so this could cost time. Keep the byte trie and rare `floor_char_boundary(end - 1)` projection handling unchanged. Test against oversized alphabets where dense construction declines. The cases above give no direct support for changing the sparse loop.

Existing tests in tests/unit/search/xor.rs compare ordinary earliest, first, suffix and all hits against Aho-Corasick over randomized dense/sparse text. The absent_scalars test covers a 3/4-byte barrier following an ASCII-heavy prefix and callback break. The separate `walk8-tests.patch` on 2b1cf62e adds 2/3/4-byte barriers at offset zero and immediately following a same-width alias, overlapping five- and three-byte reports at the same end and a final one-byte hit in mixed-width input. Both dense and sparse execution are forced. A matching suffix follows each barrier, catching accidental delivery after the cut. Rustfmt and git apply checks only, without a compile.
