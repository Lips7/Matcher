# Independent public-document holdout

This panel freezes **200 query cells across 25 fixtures** before timing. Its 789 evaluation records come from five public software projects. No UD input, production traffic, private repository content or generated documents enter the panel. The vocabulary, documents, dictionary construction, controls and API list were selected independently of worker timings. The expressions are generated search requests. They do not estimate how often real users submit each kind of request.

## Source and split

| Panel | Record | Training | Test | Test bytes | Median bytes | Max bytes | Non-ASCII rows | Rows ≥ 4,096 bytes |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| held-git | Git French diagnostics | 2,838 | 256 | 13,853 | 48 | 274 | 166 | 0 |
| held-gtk | GTK German interface messages | 800 | 256 | 5,294 | 14 | 107 | 65 | 0 |
| held-vim | Vim release-note patch records | 3,681 | 256 | 54,215 | 183 | 2,706 | 9 | 0 |
| held-pyo | PyO3 guide pages | 22 | 16 | 152,039 | 9,286 | 30,246 | 4 | 12 |
| held-jni | JNI crate documentation pages | 5 | 5 | 84,511 | 17,692 | 32,931 | 2 | 4 |

The median column uses the upper middle record. See documents.tsv for exact length bands. The sources represent several kinds of technical writing. The repeated labels in Vim and the markup and examples in the Rust guides affect term frequencies. The long-input evidence comes from two related projects and only 16 long pages. No sample estimates a production traffic mix.

sources.tsv identifies the Debian archive versions, installed file paths, crates.io archive names, Matcher normalization map revision and SHA-256 of every input. The Debian package names are git, libgtk-3-common and vim-common. Their upstream licensing notices are in /usr/share/doc/<package>/copyright. PyO3 and JNI include their license notices in their crate archives. Keep this corpus in scratch storage. No dataset or fixture changes were made in git.

generate.py reads the original binary catalogs, omitting headers and plural forms. Vim paragraphs start with a versioned patch heading. Markdown pages are whole files under PyO3 guide/src excluding SUMMARY.md and JNI docs. Embedded line breaks become spaces so each external document occupies one line. Outer spaces and tabs are stripped. All other punctuation, format strings, capitalization, UTF-8 characters and internal spacing survive. There is no padding, target byte alignment, planting of terms, truncation or concatenation across documents.

For each source separately, retain the first copy of each distinct serialized record with at least one alphabetic character. Sort by SHA-256 of the UTF-8 bytes of the fixed held-v1 prefix, a zero byte, source name, a zero byte and the record. Use the first floor(n/2) for vocabulary training. Take the next 256 records for each catalog or patch source and the next 16 for each guide, or all remaining records when fewer are available. No document or vocabulary is selected by its query results. splits.tsv identifies source record positions, archive member names or patch numbers and the partition, size and digest of every eligible record. There is no within-source train/test overlap. The two-byte format token `%d` occurs independently in the Git training and GTK evaluation catalogs. It contributes no dictionary term. The five evaluation sets are distinct.

## Dictionary construction

Apply the pinned NORMALIZE scalar map to training text only for vocabulary extraction. Rank alphabetic tokens stable under a second mapping by descending document frequency, then descending token frequency, then by a deterministic hash. The first 128 words between 4 and 64 UTF-8 bytes form the active list. The first three-byte word in the same ranking supplies the control. terms.tsv stores all selected words and their training counts.

Each of the n words starts one expression and appears once as a secondary term five positions later in the cyclic pairing. With zero-based row i, take word i as the first term and word (i + 5) modulo n as the second. Guard both word boundaries of the first term on every third row. Use a veto for residues 0 and 3 modulo 4 and conjunction otherwise. This gives each scope both operators and puts each word in both scopes of a mixed dictionary. The inserted guards and operators are part of the registered query language only.

| Case suffix | Runner family | Rules and unique terms | Purpose |
|---|---|---:|---|
| raw64 | expression | 64 | All raw, case-sensitive |
| mix16 | mixed | 16 | Raw even rows and normalized odd rows |
| mix64 | mixed | 64 | Same rule strings as raw64 with alternating scopes |
| mix128 | mixed | 128 | Upper end of the sparse VBMI gate |
| control64 | mixed | 64 | Replace term 64 in mix64 with a common three-byte term |

The active sets meet the VBMI four-byte plan's length, count and hash chain requirements. The maximum chain length is four. Each control breaks the minimum width condition for the complete dictionary. The short word appears in two rules and can change output density, so check controls by comparing the same case across binaries. The controls exercise a different dispatch path and do not isolate a pure treatment effect by subtracting their time from mix64. Other gates, early success, projected length, backend selection and fallback can affect actual work. The width eligibility column in dictionaries.tsv is a static property. It cannot establish actual activation. The file also records the two scope counts, vetoes, guards, width census and payload digests.

## Verification and replay

The external runner reads data/external/index.tsv and the named .docs and .rules files. Each plans/held-*.txt contains exactly 40 disjoint selectors, ordered by a deterministic hash. The four single methods are is_match, find, match_ids_into and find_all_into. The four batch methods are batch_is_match, batch_find, batch_match_ids and batch_find_all. Keep the five panels separate when reporting source-specific results. The five dictionaries per source share documents and vocabulary, and methods share the fixture. The 200 cells are not independent observations.

reference.py independently evaluates the restricted expression grammar by overlapping substring search. It checks guarded neighbors in the matching view, maps normalized scalars to original byte intervals, combines the earliest two required intervals or rejects any occurrence of a veto, and hashes the original documents, ordered matches and rule metadata in the external runner's format. It uses Python alphanumeric classification plus underscore. Different Unicode tables can disagree on some characters. The worker validates the full serial and batch APIs in addition to reporting its result. reference.tsv supplies expected matching documents, hits, dictionary and result digests per fixture. expected.tsv binds every selector to its row count and comparison proof.

Only two untimed smoke checks were performed. smoke.py starts existing profile workers with --paired, immediately sends zero and checks both the worker proof and the independent counts. The French mix128 single query and PyO3 mix64 batch query passed. smoke.tsv identifies the two executable hashes. No workers were compiled and no timed passes were requested. Expected values for the remaining cells are reference calculations awaiting a worker comparison.

The staging environment used Python 3.12.14 with Unicode 15.0.0 and only standard-library modules. Run from this directory. The following verifies the staged files and reproduces all generated files in a temporary directory.

```sh
sha256sum -c manifest.sha256
python3 -B verify.py --reproduce
```

For a fresh directory, place the three Debian files under the relative paths in sources.tsv below --debroot, the two .crate files directly below --cache and the normalization map under --repo. The default paths point to this workspace. The generator rejects byte differences before processing and makes no network requests.

```sh
python3 -B generate.py --debroot / --repo /workspace/Matcher
python3 -B reference.py --repo /workspace/Matcher
python3 -B verify.py
```

Point MATCHER_BENCH_DATA at this directory's data folder and pass the lines of one plan as separate arguments to the existing native_pair.py driver. Use the same panel and settings for both runs. To check completed files, supply the actual pair and block counts and the corresponding panel name. The checker requires exact cell coverage, expected units and proofs, valid block orders and matching CPU and schedules across supplied files.

```sh
export MATCHER_BENCH_DATA="$PWD/data"
python3 -B verify.py --panel held-git --pairs 3 --blocks 4 \
  /path/to/held-git-aa.tsv /path/to/held-git-candidate.tsv
```

generated.sha256 covers the 60 generated files including the plans and every fixture payload. manifest.sha256 pins the source manifest, scripts, reference and smoke outputs, this guide and generated.sha256. The reproduction check regenerated the 60 files, their checksum list and both reference tables byte for byte. A temporary mock layout check also exercised the saved-run validator and confirmed a deliberately wrong proof is rejected.
