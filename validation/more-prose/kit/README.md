# More prose fixture kit

This kit prepares additional French, German, and Spanish prose windows for offline matcher validation. It uses the fixed Gutenberg source files and training split already pinned by `eleventh/books/kit`, plus the main and rare rule dictionaries pinned by `eleventh/books/kit` and `twelfth/vocabulary/kit`.

## Recreate

Run from any directory:

```sh
python3 /workspace/scratch/ongoing/fourteenth/more-prose/kit/generate.py
```

The generator reads only the existing local inputs. It checks their hashes and the prior book window ranges, then writes headerless data files under `data/external/`, selector plans under `plans/`, and proof/source tables at the fixture root. `--refresh-expected` is only needed when intentionally accepting a changed proof table; ordinary replay verifies the archived expected table and refuses a mismatch.

The files in `kit/` contain generator/proof metadata, not corpus payloads. The three `.txt` originals remain in `eleventh/books/texts/`.

## Selection and coverage

For each source, paragraphs are deduplicated and split at 35% for dictionary training and 65% for documents, matching the existing book fixture. New windows come only from the reserved document portion. All previous windows are blocked, and new windows are selected without byte-range overlap or duplicate text. Short windows are selected first, then medium, then optional long windows. Sentence or paragraph boundaries are preferred; token-aligned slices fill shortages. Selection is deterministic.

The same selected documents are paired with the existing main and rare dictionaries at 24, 128, and 512 rules. All eight API selectors have expected proof rows. Counts in `source-audit.tsv` are:

| Panel | Short | Medium | Long |
| --- | ---: | ---: | ---: |
| books-fr | 80 | 80 | 0 |
| books-de | 80 | 36 | 0 |
| books-es | 80 | 80 | 80 |

The German reserved prose supports only 36 disjoint medium windows after prior windows are excluded. French and German have no remaining long windows under the fixed selection bounds, so those cells are absent rather than synthesized. This fixture is not a timing result; it records candidate data and correctness proofs only.

## Review files

- `source-pins.tsv` records source and dictionary hashes plus the normalization map pin.
- `source-audit.tsv` records training/reserved split hashes and selected counts.
- `fragments.tsv` records byte offsets, lengths, hashes, and selection kind for each new window.
- `reference.tsv` includes prior dictionary hit baselines and new expected proof summaries.
- `expected.tsv` contains all API proof rows; `kit/expected.tsv` is its archived replay check.
- `generated.sha256` covers generated fixture, reference, and plan files.
- `kit/manifest.sha256` covers the generator and archived expected table.

No benchmark workers or builds were run to prepare this fixture.
