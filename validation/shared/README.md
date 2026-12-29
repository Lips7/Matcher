# Sharing expression consumers across document scans

The baseline is 3e2fc231 with [proofs.patch](proofs.patch), the guarded implementation with continuation at a full evidence buffer. All alternatives retain the direct-majority and local ID mask shortcuts, keep joined ASCII negatives on the ordinary path, and preserve the source-alignment tests. The revision 59ba90e4 already contains the ASCII negative check. The direct delta for that revision is [select-from-release.patch](select-from-release.patch).

## What changed

* The unify pilot uses a common dispatch object for single-view and batch positions and IDs. Each folded match checks its raw subscribers before counting toward an unconditional route. It defers fixed-pattern retirement in folded groups. Mixed short CPU rose 7.97% and raw short rose 10.92%, despite recovering 10.39% on shared real snippets.
* The split pilot resolves folding once per row and shares the ordinary unguarded presence consumer with raw batch IDs. This rescued the repeated and real panels, at −4.60% and −17.12% CPU. It still cost 7.17% on mixed short and 7.29% on raw short. A boundary-guarded payment fixture saw an 89.47% ID regression. Both pilots were rejected.
* The select candidate uses the common consumers only for raw dictionaries with an existing saturation table. An unconditional spelling retires once the largest threshold is reached, using the ordinary scanner's length policy. A sole unconditional subscriber with threshold one can retire at its first hit. Other alternatives can still improve the interval. Where all direct conditions have succeeded, the end-ordered row can stop after the last possible competing start. The stop signal propagates across saved terminal states, their suffix chains and continued DFA traversal.
* IDs with unguarded threshold-one facts share the ordinary pattern set. Counted or guarded IDs with a populated route table and all folded dictionaries with such a table retain their single-document scanners. An uppercase folded occurrence can fail the raw check, so retiring the entire spelling on that occurrence would be unsound.

## Results for the selective version

The selective version recovered most of the benefit on real snippets with shared terms. It preserved the large improvements the baseline already had on ordinary short mixed expressions. These are incremental time changes against 59ba90e4.

| Panel | API cells | CPU | Wall | Lower / higher |
| --- | ---: | ---: | ---: | ---: |
| Shared real snippets | 36 | −17.10% | −17.15% | 31 / 0 |
| Support snippets | 42 | −12.11% | −11.93% | 19 / 0 |
| Mixed short | 99 | −0.07% | +0.09% | 0 / 0 |
| Raw short | 99 | +1.10% | +1.06% | 1 / 2 |
| Mixed 96–320 bytes | 126 | −0.78% | −0.81% | 4 / 1 |
| Single queries on real snippets | 48 | −0.97% | −1.28% | 4 / 0 |
| Single queries on support snippets | 56 | −0.60% | −0.64% | 0 / 0 |

The shared real panel improved across all three APIs. CPU fell by 22.20% for first positions, 17.65% for all positions and 11.07% for IDs. The initial proof-guard comparison also showed a 7.64% CPU reduction on the 30 repeated-term cells and 3.88% on the 27 compact cells. Keep the earlier and release comparisons separate because they reuse inputs and candidate binaries.

The longer [revisits](revisits.txt) covered every flagged increase in the selective comparisons. None of the three release increases cleared the longer control. One of the three earlier increases did. IDs on a 96-byte row with 24 repeated terms shared by 128 rules still cost 4.52% more CPU and 5.20% more wall time than the guarded worker. The largest initial increase, 71.69% CPU on four payment rules, occurred on a bypassed path with unusually variable timing. Its longer trial measured −2.15% CPU. All samples remain in runs.

## Data and sampling

The challenge panel uses 10 repeated-term fixtures, 19 small-mask fixtures, 14 synthetic support dictionaries and 12 fixtures on unchanged English, German and Spanish texts with common or overlapping terms. The separate compact panel varies repeated hits across 56 and 96 bytes. The gap panel truncates medium English, French and Swedish texts to 96–320 bytes, dropping partial UTF-8 scalars. Novel short uses 11 languages and 24, 128 and 512 mixed raw and normalized expressions. Raw short changes only the transform. These are controlled reuses of prior panels. They do not estimate production traffic.

Each A/B sample compares the named candidate to the guarded implementation. Names ending in -current use a fresh 59ba90e4 release control. The -focus checks revisit all six flagged comparisons with nearby APIs on their original controls, using three pairs, six blocks and 8 ms. A/A on the same worker supplies a per-panel reference and is reused for candidate comparisons in that panel. Runs use fresh processes on CPU 1 of a shared host. Standard runs use two process pairs and alternate four ABBA or BAAB blocks per pair targeting 3 ms per sample. Unit counts, proofs and schedules are checked. The summary takes median log cost ratios over blocks and pairs, averages equally over APIs per fixture, then equally over fixtures. Lower and higher cells must exceed both clocks' 90th percentile absolute A/A drift in both process pairs. These are descriptive controls. Negative numbers mean less cost.

## Replay

From this directory, with the project and parent validation kit available, run the following using a fresh output directory.

```sh
python3 -B summary.py
python3 -B check.py select
python3 -B revisits.py
python3 -B replay.py real-current /tmp/verify-selected --repo /path/to/Matcher --kit /path/to/validation/replay.py --cpu 1
```

For a different panel use the file stem from plans. Use --variant split or --variant unify on a plan without the -current suffix to recheck either rejected prototype. The replay builds two detached workers with the same external harness. To reuse prepared inputs, pass --novel for mixed-source fixtures or --prepared for a final panel directory containing external/index.tsv. The optional --bins argument reuses two workers.

The separate test helper runs in a private checkout with the candidate already applied. It temporarily appends [route.rs](route.rs) and restores the previous test file on exit. Set packet and novel to absolute paths.

```sh
python3 -B "$packet/generate.py" /tmp/dispatch-data "$novel"
taskset -c 1 bash "$packet/test" /tmp/dispatch-data
```

A first test dictionary for the positional horizon selected another scanner. The revised dictionary includes shared conjunctions and verifies eligibility before checking the crossing alternative and late veto. The test checks IDs, spans and first results against single-document calls. ID and full-position lists are compared after sorting by ID. Route counts are possible visits before guard tests and retirement. The plan column is for positions. ID masks and guarded or counted shared ID queries have additional exclusions.

## Verification

The selective source passed 276 library tests in [unit.log](unit.log) and Clippy with warnings denied in [clippy.log](clippy.log). The additional plan check passed with all 55 challenge dictionaries and the two new regression tests in [tests-select.log](tests-select.log). The release patch was checked against the existing 59ba90e4 checkout. The replay smoke used existing workers and recreated all challenge fixtures with matching hashes.

```sh
cargo test --locked -p matcher_rs --lib -- --test-threads 1
cargo clippy --locked -p matcher_rs --lib --tests -- -D warnings
```
