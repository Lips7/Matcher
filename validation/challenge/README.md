# Shared conditions and early decisions in batch expressions

Apply [guarded.patch](guarded.patch) or [capped.patch](capped.patch) separately to c85ef090e29e47cbdfe22179c0081df82af07f73. The earlier guarded version interleaves up to four short documents, buffering up to 24 accepting ends per row before dispatch. The capped version keeps any dictionary with a populated saturation table on the ordinary path. It also preserves ordinary ID queries with a local mask and reduces speculative scanning to rows below 128 bytes. The exact difference is in [from-guarded.patch](from-guarded.patch). Its length heuristic limits replay cost. Four-window scanning also depends on maximum pattern length, so 128 bytes alone cannot guarantee it.

## Paired costs

Both variants use the same base worker. Negative values mean less cost.

| Panel | API cells | Guarded CPU | Guarded wall | Capped CPU | Capped wall |
|---|---:|---:|---:|---:|---:|
| Shared-term stress | 30 | +191.26% | +213.62% | +0.87% | +0.67% |
| Small masks | 57 | -6.24% | -6.39% | -10.87% | -11.43% |
| Payment snippets | 42 | -8.83% | -8.88% | -2.45% | -2.40% |
| Real snippets and shared terms | 36 | -16.27% | -16.39% | -0.15% | -0.13% |
| Mixed short | 99 | -26.32% | -26.75% | -25.68% | -26.06% |
| Raw short | 99 | -30.31% | -30.43% | -30.72% | -31.05% |
| Ordinary short | 72 | +0.42% | +1.09% | -0.25% | -1.32% |
| Mixed medium | 99 | +2.07% | +2.16% | -4.77% | -4.68% |
| Ordinary medium | 72 | -0.61% | -0.37% | -1.37% | -0.87% |

Only the ID query uses the local mask exclusion. On the 19 small ID cases cost changed from +36.23% CPU and +36.16% wall with guarded to −0.94% CPU and −1.77% wall with capped. The capped short mixed and raw controls retained large improvements. All medium rows bypass that candidate's interleaved scanner, so shifts there could reflect code layout or measurement variability. Mixed medium A/A drift reached 11.00% CPU.

Each of 606 API and fixture combinations used a baseline A/A control and separate A/B runs for each candidate on CPU 1 of a shared host. Two process pairs per run each alternate four ABBA or BAAB blocks targeting 3 ms per sample. The same A/A samples serve both comparisons. The summary takes the median log time ratio across blocks for each pair and the median across pairs, then averages over APIs within each equally weighted fixture. Lower and higher in summary.txt require both pairs and clocks to exceed the panel's 90th percentile absolute A/A drift in the same direction. These are descriptive controls. Individual capped increases still cleared the screen in seven cells, including a German spread ID case at +17.39% CPU. See results for every such cell and highlights.py for selected per-API values.

## Interpretation

* One raw alternative shared across 128 distinct rules and repeated 24 times gives 3,072 possible subscriber visits in a row. The ordinary position scan can retire a shared term once it reaches the largest threshold. ID queries can also deduplicate presence. In the guarded run, the three APIs cost 895.70% more CPU on this case. With only three repetitions, they still cost 84.48% more. A 25th accepting end in the guarded version triggers an ordinary full rescan.
* On a four-rule prefix matching after 16 of 346 bytes, the guarded ID query cost 193.29% more CPU. The corresponding four- and eight-rule payment snippets cost 51.06% and 57.75% more. Keeping local decisions matters independently of the longer-document replay cost. The four-rule prefix over just 32 bytes cost 82.30% more.
* Real short snippets include every row in three language panels. The constructed dictionaries use common words and overlapping spellings with real auxiliary terms. Every dictionary selects a saturation table, including ones where interleaving helped. This broad exclusion loses those wins in exchange for bounding repeated subscriber work. A future alternative is to reuse the ordinary saturation counters inside interleaved delivery.
* All 4,014 mixed and 3,048 ordinary short document and dictionary combinations are 12–110 bytes. The medium combinations start at 300 bytes. Of those, 1,485 of 2,475 mixed and 1,108 of 1,800 ordinary rows are below 384 bytes. The observed split gives no evidence about the best threshold in the gap. This candidate is a sensitivity check, with no claim that a strict length cutoff is preferable to resuming a full evidence buffer.

## Panels

The challenge generator creates 10 repeated-term, 19 small-mask, 14 payment support and 12 real-snippet fixtures. The support set covers raw and folded scopes, guards, counts, shared terms, overlaps and multiple condition families with varied incidence. The mixed and ordinary controls reuse the validation corpus. The raw variant preserves mixed texts and patterns while switching all rules to the raw transform. No raw source corpus is packaged.

The benchmark harness with [extended.patch](extended.patch) validates each worker's proof. The separate [route.rs](route.rs) check compares first matches exactly and verifies IDs and spans as sets after sorting by ID, including multiplicities. Its occurrence counts are potential visits before guards, retirement or fallback. When the planner rejects a dictionary, it inspects a representative group, so these counts need not equal executed work. A true batch column indicates the position planner's decision. IDs additionally exclude local masks in the capped version.

## Replay

In this directory use Python 3, a Rust environment suitable for the checkout and the parent validation kit. The destination directory must be fresh.

```sh
python3 -B summary.py
python3 -B check.py capped
python3 -B replay.py repeat /tmp/probe-repeat --repo /path/to/Matcher --kit /path/to/validation/replay.py --cpu 1
```

Use the other plan names without their .txt extensions. Supply --variant guarded for the earlier implementation. To reuse prepared mixed fixtures for raw, mixed or challenge panels, supply --novel pointing at a directory containing external/index.tsv. For a prepared panel use --prepared. Optional --bins supplies the two already-built workers used in the smoke test. To run the separate route check, apply either candidate to its own fresh detached checkout, then run these commands with absolute paths.

```sh
python3 -B "$packet/generate.py" /tmp/challenge-data "$novel"
taskset -c 1 bash "$packet/test" /tmp/challenge-data
```

Use sizes.py with the prepared mixed and ordinary folders in an empty working directory. Its columns are family, length, fixtures, rows across dictionaries, minimum bytes, maximum bytes, rows below 128 and rows below 384.
