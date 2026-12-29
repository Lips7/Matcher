Diverse external challenge recipe

Run: python3 /workspace/scratch/continuum/ledger/mix/generate_diverse.py

The generator reads only /workspace/scratch/continuum/main/vocab/external/{lang}-{short,medium,long}-head256.docs and {lang}-short-head{256,2048}.rules. It writes 96 documents, 96 matching rule files, and a 4-column index.tsv under ledger/mix/external. It writes 192-cell plans to main/plans/diverse.txt and main/plans/diverse-away.txt.

Each panel covers zh, ja, ko, hi, he, el, ar, ru × short/medium/long × dictionary size 256/2048 × is_match/find/match_ids_into/find_all_into. Both use multilingual rows with a leading Latin preface on alternating rows. `diverse` draws multilingual source phrases from the full eight-language set. `diverse-away` excludes the fixture's target language from all source passages. Both retain the target-language rule dictionary; each fixture's document is identical across dictionary-size variants. Row counts match each target language's source document count for that length label.

Generation is deterministic: fixed language rotations and modular source-line indices; no randomness. The generator asserts each row contains non-Latin text, every prefaced row has the expected leading Latin text, and all 192 cells per plan are unique. `SOURCE_SHA256SUMS` records source inputs; `SHA256SUMS` records generated data and both plans. A two-block profile-rethink-direct smoke run passed on one `is_match` fixture from each panel with the new data root.
