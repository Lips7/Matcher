# Boolean proof scheduling on folded source

I compared candidate workers with the archived profile-horizon-char-tail worker. That worker uses 843829b plus the external-data benchmark extension. Each candidate patch is relative to the same commit in a detached checkout. The benchmark builds use the same extension, one Rust build job and the bench profile. The scripts pin compilation, QA and measurements to logical CPU 2. The shared KVM host also ran other jobs. Scheduling and machine contention affect absolute timings and control drift.

In the initial screen each selector received two fresh process pairs and four alternating ABBA or BAAB blocks per pair. Each sample targeted three milliseconds. The existing scripts check for matching unit counts and result proofs. The summary uses the median of block log ratios within a pair, then the median over both pairs. Separate fixture means receive equal weight. A lower or higher flag requires both clocks of both pairs to cross the corresponding 90th-percentile absolute log drift from the unchanged worker on both sides. These flags describe repeatability within this screen. Related API cells are correlated. Additional worker runs can change absolute costs.

## Plans

* `ordinary` uses the six-language independent dictionary panel for is_match, with shared alternatives, guarded topics, vetoes, and mixed normalized spellings. Its `choices` subset contains 400 rules. Each pair of alternatives has 20 partner words. The expression generator alternates raw and normalized scopes.
* `ud1` and `ud2` exercise guarded mixed rules from the original six-language panel. The `hold` plan includes the later three languages and logic controls.
* `variety` and `varietyany` reuse the archived independently repacked texts at seven and three lengths respectively. There are five families. Raw conjunctions are a control. The positive family uses unguarded mixed conjunctions. The other mixed families exercise counts, guards, vetoes and less frequent terms.
* `builtin` selects all 104 built-in single fixtures, both is_match and find_any.
* `cross` is an additional dictionary check on Portuguese, Romanian and Swedish documents from the hold panel. Running `cross.py` produces a local fixture directory, a checksum list and selectors. Each of three vocabulary bands contributes 128 disjoint pairs of alternatives with shuffled private partners, alternating raw and normalized rules. Each family uses either a positive or veto partner. All three document lengths and both witness APIs are present. The ranks refer to training frequency only. Documents are reused across rule families. The 108 cells are separate from the older panels.
* `probe-work.py` counts possible direct proofs on the first 256 source bytes for the unguarded families with stable ASCII terms. It independently evaluates the raw and ASCII-only folded conditions and checks each possible positive against the complete scalar-normalized answer. It does not simulate automatic early retirement. Each document counts once per dictionary.

## Versions

1. `loose.patch` delivers unordered spans from the four independent DFA lanes in every folded witness window. It keeps one owner for each end and all suffix outputs. The same loop supplies ID-only consumers. Range queries retain their ordered scanner. It regressed short, medium and less frequent cases. On the 72 ordinary cases CPU moved +2.35%, with −1.61% on long choices and −25.16% on long exceptions. Across 105 repacked cases CPU moved +7.25%. Built-ins moved +1.82%, including several large increases for small mask plans.
2. `probe.patch` restricts this experiment to folded joint witnesses with unconditional segments, every count equal to one, nondeleting normalization and maximum width at most 64 bytes. It checks at most 256 source bytes before projecting. Raw terms are stable by construction, so uppercase ASCII invalidates a raw candidate. A normalized candidate is accepted only if every change inside its bytes is ASCII case. Neighbors cannot affect unguarded presence. Duplicate notification does not alter presence. Veto-dependent proofs finish only after the remaining scan. For a miss, the first non-ASCII key or probe end gives the boundary of fully covered evidence. Continuing from one pattern width minus one byte earlier, rounded down for UTF-8, preserves crossing matches. At most one probe can be re-read due to a key.
3. `ordered.patch` uses a smaller alternative to the probe patch. It leaves the original IDs and ordered lane scanner intact. It obtains the prefix through the first key or block end in advance, then treats that source prefix as complete on both scopes, subject to exact raw spelling. On a miss the next scanner overlaps by at most one maximum term width, rounded to a character boundary.

The first discarded A/A files were collected while the compiler was still running on the worker core. The first attempted comparison started before the binary was ready and produced no paired records. All reported controls and comparisons started after compilation finished.

## Reproduction in this workspace

Set the working directory to the detached checkout in `tree` with exactly one applied candidate patch. `../build LABEL` saves a current-source patch and builds the worker after temporarily applying the common external-data benchmark extension. It rejects a cached profile artifact and records the binary hash. `../measure aa ordinary` produces the unchanged-worker control. `../measure LABEL ordinary` produces the candidate comparison. Append additional panel names to the measure command, then run `python3 -B ../report.py LABEL ordinary` with the same panel names. `../qa LABEL` checks formatting, unit tests, the extended transformed reference and Clippy. The earlier fixture generators are under the original horizon archive. Generated text and dictionary copies are local only.

## Selection and safety review

The unguarded proof is a good candidate for integration. Keep the original ordered scanner, including its fallback on dense output. Retire spellings only during a complete ordered pass. Additional specialization for the four-lane span visitor fails the lower-hit checks.

| Paired comparison to 843829b | Fixtures | API cells | CPU | Wall | Lower | Higher |
|---|---:|---:|---:|---:|---:|---:|
| Probe · six-language choices | 18 | 18 | −15.55% | −15.68% | 13 | 0 |
| Probe · additional rank panel | 54 | 108 | +3.88% | +4.15% | 4 | 30 |
| Ordered · six-language ordinary | 72 | 72 | −3.02% | −3.46% | 15 | 0 |
| Ordered · choices subset | 18 | 18 | −9.66% | −10.56% | 12 | 0 |
| Ordered · additional rank panel | 54 | 108 | −6.19% | −5.62% | 45 | 1 |
| Ordered · positive subset | 27 | 54 | −6.50% | −5.98% | 23 | 1 |
| Ordered · veto subset | 27 | 54 | −5.87% | −5.26% | 22 | 0 |
| Ordered · repacked is_match | 105 | 105 | −2.65% | −2.48% | 17 | 0 |
| Ordered · repacked find_any | 45 | 45 | −2.21% | −1.88% | 7 | 0 |

Across three disjoint sets of 18 additional fixtures, ordered cost 7.70%, 5.43% and 5.41% less CPU in the head, middle and tail ranks. Grouped by length, short, medium and long cases saved 8.74%, 8.08% and 1.57%. The long middle-frequency positive subset cost 2.16% more. The six-cell recheck of this subset is discussed below. The 21 repacked unguarded positive is_match cells saved 13.88% CPU, with 17 lower. The nine find_any equivalents saved 14.43%, with seven lower. Long choices saved 7.75% CPU, medium 8.16% and short 12.98%. A larger early positive win in probe came with a broad cost when misses were common. The study estimates effects on this family of inputs. It gives no production frequency estimates.

`ordered-with-edges.patch` has the same engine as `ordered.patch` with one additional test covering maximum-width crossings and the width-65 control. This patch includes two new unit tests. The ordered benchmark worker was already building when the second test was added. The QA commands include both. The first probe test establishes that the group is folded, unguarded and eligible. Each spelling is checked against a complete query. The other case moves an expansion or case change across the end of the direct block including the 63-byte overlap required at maximum eligible width.

For the ordered path, the first-key check bounds the completely known prefix. An ASCII case substitution preserves each byte offset. A source prefix without any other edits can therefore be scanned directly. Raw terms passed the joint compiler's stability test. A folded candidate containing a source uppercase ASCII letter cannot satisfy a raw term. In the normalized scope that candidate is already valid. Every segment is unguarded with a threshold of one. Its proof survives any suffix. A veto-dependent rule still needs all possible vetoes checked. The continuation cannot erase proved facts, and an overlapping term can be notified twice because the fact bitmap is idempotent. The largest possible crossing term needs its width minus one byte from the prefix, rounded down to preserve UTF-8. After that point the ordinary evaluator handles any expansion or additional window. Restrict the shortcut to the single-stage folded index, nonempty normalization outputs and bounded widths. Those checks keep the ordinary continuation on its evidence-preserving path.

The separate retirement experiment in `../audit/v2.patch` records the spelling once every subscriber of that spelling passed in one event at threshold one. The index emits spans in end order. For a fixed byte spelling its starts are also nondecreasing. Scalar projection maps both endpoints monotonically even when several projected bytes have identical source extents. Thus a later acceptance cannot improve either the minimum source interval or earliest completion retained in Bounds. Failed guards, failures of raw case, and counts above one leave the spelling eligible for later visits. Other alternatives and suffix outputs have separate pattern IDs. The bitmap generation is reset for the complete pass. A previous generation cannot suppress a later query.

When combining with 6316565, apply the ordered prefix only when the query is a witness and some rule can be proved before end-of-input. Select retirement on complete long-text scans. All-veto queries are logically complete scans under 6316565. Benchmark that extension separately if selected. For the prefix continuation, call the nonretiring fold worker while keeping scratch.ids intact. The isolated measurements above cannot establish the performance of a combined binary.

## Reading the archived measurements

From this directory set `MATCHER_REPO` to a checkout containing `scripts/perf/native_report.py`. The analysis scripts also look for that checkout among the current directory and their own ancestors. In a writable copy, these commands reconstruct the three summary files and the rank breakdown.

```sh
python3 -B report.py loose ordinary variety varietyany hold ud1 ud2 builtin
python3 -B report.py probe ordinary ud1 ud2 variety varietyany cross builtin
python3 -B report.py ordered ordinary ud1 ud2 hold variety varietyany cross builtin
python3 -B report.py ordered cross-repeat
python3 -B exposure.py probe ordered
```

The `*-summary.tsv` files report per-cell costs. The files without a summary suffix contain all block samples. The file `builds.tsv` gives the four worker hashes and compiler freshness markers. The QA logs record the two candidates that proceeded to unit and extended differential testing. The first broad unordered version ran through the paired workers' checks and was rejected before the full QA stage.

## Rebuilding cross

Use the hold data generator from the horizon archive at `archive/matcher-horizon`. It prepares training vocabulary and held-out texts, and verifies the downloaded public data against pinned hashes. If the prepared data are already available, skip preparation and point `--hold` at the directory containing `external`. The next commands assume `HORIZON` points to the validation folder of the horizon archive and `OUT` is an absolute path to a new writable directory.

```sh
python3 -B "$HORIZON/hold/prepare.py" "$OUT/hold"
python3 -B cross.py --hold "$OUT/hold/data" --out "$OUT/panel"
cmp cross.txt "$OUT/panel/cross.txt"
cmp cross.sha256 "$OUT/panel/cross.sha256"
(cd "$OUT/panel/crossdata/external" && sha256sum --quiet --check ../../cross.sha256)
export MATCHER_BENCH_DATA="$OUT/panel/crossdata"
```

Run `scripts/perf/native_pair.py` with one selector per line of `cross.txt`, the two workers patched with the common benchmark extension and identical CPU affinity for all pairs. The archived `measure` script records the exact workspace invocation. `probe-work.py` additionally expects the original prepared `scope-log/ordinary/external` and `early/variety/external` directories inside the path passed to `--horizon`, a Matcher checkout passed to `--repo` and the same `--out` as cross preparation.

## Controls, recheck and verification

Ordered moved +0.15% CPU and +0.27% wall across the 208 built-in witness cells. One cleared the drift screen on the lower side and none on the higher side. The two original guarded mixed subsets moved +0.56% and +0.80% CPU, with no drift flags. The 54 later mixed and logic cells moved +0.35% CPU, with two lower and none higher past drift. The built-in control drifts were 5.30% CPU and 7.90% elapsed. Some built-in samples ran concurrently with archive checks. These results bound the evidence for changes outside the selected path.

The cross screen flagged `sv-long-mid-positive/is_match` at +12.94% CPU. A fresh three-pair, four-block comparison at 9 ms covered both APIs for all three long middle-frequency positive fixtures. The selected case remained +11.43% CPU and the neighboring find_any case was +16.18%. Across these six rechecks CPU moved +1.11% and wall −0.45%. The unchanged control had 6.71% CPU drift and 25.57% elapsed drift while another compilation shared the CPU. No repeat cleared both thresholds on all pairs. Treat the CPU increases as unresolved. The selected recheck is unsuitable as a population estimate.

```sh
MS=9 PAIRS=3 ../measure aa cross-repeat
MS=9 PAIRS=3 ../measure ordered cross-repeat
```

Both probe and ordered-with-edges passed all 240 library unit tests, all eight transformed-reference tests including the extended 205,738-case test, formatting and Clippy with warnings denied over matcher_rs targets. The tested workers and the product source of the QA patch agree. Two different added tests account for the difference in coverage between the two versions. The archive contains no downloaded texts, generated dictionaries, worktrees or worker executables.
