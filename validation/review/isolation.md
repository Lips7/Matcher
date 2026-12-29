# Review of c85ef090 against 05d9a87e

**Retain c85ef090.** The specialization is equivalent for all current callers. The direct paired comparisons show consistent gains on long stable mixed-expression workloads, with a smaller cost on the selected medium workloads. I reviewed the existing sources, binaries and paired measurements without running a build.

## Why dispatch is equivalent

The diff changes only matcher_rs/src/query/position.rs. The RETIRE argument is unchanged at all five call sites. REMAPPED is determined by the dictionary, independently of the query goal or input length.

| Caller in c85ef090 | RETIRE | REMAPPED | Established condition |
| --- | --- | --- | --- |
| joined_proofs, line 139 | true | true | raw_words is nonempty, full block |
| joined_proofs, line 141 | false | true | raw_words is nonempty, shorter view |
| joined_proofs, line 158 | true | false | raw_words is empty, complete query on a full block |
| joined_proofs, line 170 | false | false | raw_words is empty, remaining general scan |
| folded_presence, line 266 | false | false | only called at line 155 after the nonempty branch returned |

In compiler/group.rs the builder initializes raw_words empty and normalized absent. The same remap branch constructs the optional normalized trie and the raw spelling rows. It builds the index against the sorted keys, then maps each sorted row to exactly one raw_words slot and one targets entry, retaining duplicate normalized keys. A stable raw spelling, transformed-only key or absent scalar trie may leave an individual slot empty. The slot itself is still present. Shared dictionaries are immutable.

When REMAPPED is false, the old optional scalar index was absent and raw_words.get(pattern) always returned None. Short-circuit evaluation prevents indexing the empty slice. When REMAPPED is true, the scalar check is unchanged. For every callback reaching the raw comparison, the already executed targets[pattern] proves that raw_words[pattern] is in bounds because those arrays have identical lengths. The old Some(Some(raw)) branch therefore agrees exactly with the new Some(raw) comparison. An empty slot retains the projected-spelling or ASCII-case fallback. The scanner passes the same pattern indices across suffix resume. No changes affect count epochs, guard slices, source_base, consumed, retirement, projected ranges, vetoes or witness decisions. A debug assertion equating REMAPPED with !group.raw_words.is_empty() would document this invariant for future callers and is optional.

## Direct measurements

I used the nine completed *-isolated-isolated.txt panels below. The labels file identifies ax-final as the baseline and ax-isolated as the candidate. Each panel also has its ax-final versus ax-final control. Files with only one isolated suffix have a different baseline. The summary below uses the existing main/summary.py report on the paired TSVs, with sample isolated and panel names ending in -isolated. A negative change means less time.

| Single-query panel | Fixtures | API cells | CPU | Wall |
| --- | ---: | ---: | ---: | ---: |
| Fresh long mixed | 6 | 24 | −3.72% | −3.74% |
| Confirm long mixed | 6 | 24 | −3.54% | −3.49% |
| Held-out long mixed | 6 | 24 | −8.13% | −8.15% |
| Ordinary long expressions | 24 | 96 | −3.16% | −3.21% |
| Selected built-ins | 12 | 48 | −2.34% | −2.46% |
| Natural CJK medium | 18 | 72 | +1.82% | +1.76% |
| Other natural medium | 30 | 120 | +0.41% | +0.33% |
| Held-out case variety medium | 21 | 84 | +0.23% | +0.26% |
| Additional languages, all sizes | 18 | 72 | −0.66% | −0.59% |
| Combined single | 141 | 564 | −1.15% | −1.18% |

The four long expression panels together give −4.02% CPU and −4.05% wall, with 27 lower and one higher cell under the reporter's A/A direction test. The three medium panels together give +0.72% CPU and +0.68% wall, with eight lower and 20 higher. Japanese and Hindi medium tail queries account for several of the increases. The combined single-query CPU changes by −2.84% when weighted by baseline cost per unit and −1.51% for replay. Batch evidence is restricted to 18 long mixed fixtures and 54 API cells. They show −6.55% CPU and −6.50% wall, 22 lower and zero higher. The workloads are selected, so these figures do not predict an arbitrary production mix.

The existing benchmark executables show text sizes of 5,481,000 and 5,519,848 bytes, an increase of 38,848 bytes or approximately 0.71%. The symbol table shows the two original scan_folded bodies at 0x2378 and 0x23e8 bytes. The two remapped versions retain those sizes and the stable versions occupy 0x2108 and 0x21a3 bytes. This is consistent with removing checks from the stable inner loop. The comparison cannot isolate instruction-layout effects or guarantee the same binary-size change in other builds.

The gain on all four long single-query expression panels, the long batch results and the small source change support keeping the specialization. The medium regressions and text-size cost should remain visible in reporting. There is no evidence here for an extra locale or dictionary-specific branch.
