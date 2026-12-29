# Combined ID scans on the independent scope scale panel

The 64 small-fixture case estimates use the archived df9e0c06 versus 2467f682 release pair, processed with the repository's native_report reader. Current changes are from scale-ids, previous CPU changes from scale-others. I ran no timed workers. The offline test at 2467f682 compiled each fixture twice, raw on even IDs and NORMALIZE on odd IDs, all expressions. It compares the selected plan to one with the new combined-index admission disabled. The latter restores the old separate ID path for this workload. It is an in-build diagnostic control. Each of the 1,552 sorted ID vectors agreed, including multiplicities.

|Case|CPU now / earlier|Old delivery → new|Notifications / unique facts per doc|Raw checks / span mappings per doc|
|---|---|---|---|---|
|ur-1536-moderate|+26.4 / +31.9%|2 blocks → 1 block|125.1 / 35.2|66.6 / 0|
|ur-480-moderate|+28.7 / +32.0%|2 blocks → 1 block|46.7 / 22.8|25.0 / 0|
|hy-1536-moderate|+9.9 / +12.9%|2 filtered → 1 filtered|71.6 / 15.4|10.7 / 72.4|
|hy-1536-small|+11.8 / +9.6%|2 filtered → 1 filtered|47.8 / 5.3|1.1 / 47.9|
|mr-480-moderate|+7.2 / +9.7%|2 filtered → 1 filtered|18.8 / 12.2|5.6 / 0|

These are the five cases that exceeded current A/A drift on both clocks in every process pair. The other 59 include 39 repeatable CPU and wall reductions. Counts are per document, not timings. The averages support the following interpretation.

* Every prior plan calls both local RuleMasks. Each scope has positive pairs and veto rules, so there were no early successes or veto exits. Neither plan used quads. Small, moderate and distributed dictionaries all switched to the combined group. Popular dictionaries retained both local masks and had no repeatable losses.
* The 48-rule Urdu dictionary alone has two unfiltered DFAs among the 8- and 48-rule sets. Both original ID scans already used six-lane blocks and four cheap word ORs per hit. The new scanner issues one full occurrence callback and one fact notification per hit. It performs no remapping here. The 8-rule Urdu dictionary instead replaces one filtered path plus a block with one block and improves by 39–40%. Persian moderate has a similar mixed pair and improves 13–20%. Bulgarian moderate has nearly as many hits as Urdu and improves 24–26% by replacing two filtered paths. Hit density alone is an inadequate gate.
* Only Armenian has consistent width-changing normalization in these two families. On long documents every input changes width and each candidate goes through two partition searches in Projected::original. Most hits only feed normalized subscribers. On shorter documents 75% change width, with +4.8% and −4.4% CPU. Remapped key counts alone also fail to explain the losses. Bulgarian moderate changes nine raw keys yet has identity offsets. The scalar alias trie is available for remapped keys but does not serve these DFA-sized complete inputs.
* Marathi 480 has 8 documents and +7.2% CPU (roughly 150 ns on its prior per-document cost). The same dictionary's two long documents improve 28%. The plans share their filter byte and both use ordered scanners throughout, without edits. The small sample does not identify a distinct mechanism beyond the additional per-hit and fixed work.

Try restoring fixed-size lanes indexed by approved facts for full ID queries, preserving the existing source, guard and threshold checks. Borrowed exact keys in unguarded, uncounted scopes can also use ID-only delivery. When no cut must be checked, computing source ranges only for raw targets or position consumers would remove most partition searches on expanding transforms. Recheck mixed filters and unchanged high-fanout groups. Avoid language-specific exceptions. These are mechanism-based proposals, not measured speedups.

## Files and reproduction

The test-only patch applies to the private checkout at 2467f682. The original checkout is already instrumented. In a fresh sibling directory called scale-inspect apply instrumentation.patch once, then run the following from that checkout with the tool environment loaded.

```sh
CARGO_TARGET_DIR=/workspace/scratch/opt-target taskset -c 2 cargo test --offline --locked -p matcher_rs --lib compiler::scale_audit::inspect_all -- --exact --nocapture
taskset -c 2 python3 -B ../scale-audit/summary.py > ../scale-audit/rows.txt
taskset -c 2 python3 -B ../scale-audit/groups.py > ../scale-audit/routes.txt
```

prepare.py and detail.py generated the instrumentation in that order from inspect.rs. plans.tsv describes compiled scopes and optional combined group C. Its bytes column covers only transition rows and blocks. docs.tsv lists raw counters. summary.tsv joins the archived paired deltas to per-document means. In rows.txt an asterisk denotes a filter. old_ids_scalar routes through the dense scanner, which can choose ordered lanes internally. routes.txt breaks out ordered calls, candidate probes and steps. raw_check counts entries into source eligibility, including the cheap unchanged branch. mapped_hit counts calls with a nonempty source map. changed_raw_keys counts retained raw spellings that change under normalization. The comparison language in the findings concerns the 8- and 48-rule sets unless stated otherwise.
