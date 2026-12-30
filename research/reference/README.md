# Reserve UD mixed word panel

Reproduce with `python3 generate.py` from this directory. Generation reads local `inputs/` plus Matcher’s pinned `matcher_rs/process_map/NORMALIZE.txt`; it performs no network request. Source downloads used `https://raw.githubusercontent.com/UniversalDependencies/UD_<tree>/r2.16/<file>`.

## Selected sources

Five previously unused treebanks have complete train/test splits: Estonian EDT (24,601/3,207 sentences), Finnish TDT (12,217/1,555), Polish PDB (17,722/2,215), Serbian SET (3,328/520), and Turkish IMST (3,435/1,100). They add independent corpora; Finnish and Turkish provide agglutinative morphology, Polish and Estonian add different inflection patterns, and Serbian brings a distinct multilingual/script context. The source ids and exact SHA-256 digests are in [provenance.tsv](prepared/provenance.tsv). Training is used only to rank word forms; test text only supplies documents.

The attempted Czech PDT and Macedonian MTB URLs returned 404 for train. Bengali BRU had only test available. Kazakh KTB had only 31 train sentences and was excluded. These partial candidates were removed from `inputs/`.

## Fixture construction

There are 30 cases: five languages × short/medium/long × 48/256 terms. Each scale’s vocabulary is built separately from its source train tokens: the high-frequency case takes the first 48 frequency-ranked forms; the medium case takes the next 256. Ordering ties use a fixed digest. Rule rows have no operators and retain source spellings at every position; the mixed runner applies NORMALIZE to odd rows. No term is selected by test matching or performance.

Each short case has 64 intact single test sentences, each 12–120 UTF-8 bytes. Medium cases have 20 paragraphs assembled by joining intact `# text =` sentences with one space (360–540 bytes); long cases have six such paragraphs (3200–3900 bytes). Both rule-count cases share identical docs within a language and band. Original sentence spelling and capitalization are retained. `prepared/data/external/index.tsv` is the runner-compatible four-column, headerless index (`name, family, docs, rules`); its files use the `*-mixed` suffix. `prepared/cross.tsv` follows the eight-column scope format and uses the shared name without that suffix.

`prepared/aggregate.tsv` records only case counts and byte-size summaries. `SHA256SUMS` covers only scripts and aggregate metadata, not raw input, rules, or documents. Source hashes are provenance data, not fixture-content hashes. The corpus and generated text remain local in `inputs/` and `prepared/data/external/`.

## Limits

These are one train/test split per treebank and six constructed paragraphs per length band, not independent language-wide samples. Serbian has a smaller test split than the others. Paragraphs are joined from test sentences, so sentence text remains authentic but paragraph boundaries are synthetic. All checks are data preparation checks; no native runner, speed measurement, or result-based filtering was done.
