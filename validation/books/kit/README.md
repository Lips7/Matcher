# Public domain book fixture kit

This kit creates three deterministic local text panels from the exact Gutenberg downloads pinned in `source-pins.tsv`. It has no corpus payload. `provenance.tsv` records title, author, language, URL and the limits of the embedded rights notices. Each downloaded ebook includes Gutenberg's standard header/license and states free use in the United States. That is the provider's representation; this kit does not make an independent legal finding, and it makes no rights claim for other jurisdictions. Keep the complete source files and their notices together when using or redistributing the source.

## Recreate

With the pinned source files in the sibling `texts/` directory and the `Matcher` checkout containing the pinned normalization map:

```sh
python3 /workspace/scratch/ongoing/eleventh/books/kit/generate.py \
  --sources /workspace/scratch/ongoing/eleventh/books/texts \
  --out /workspace/scratch/ongoing/eleventh/books/prepared \
  --repo /workspace/Matcher
```

The generator refuses source or normalization-map hash mismatches. It writes the actual fixture to `prepared/data/external/` and `prepared/plans/`. There are exactly 27 index rows with no header or `external/` prefix, and every case has an exact `.rules`/`.docs` pair. It writes `prepared/expected.tsv` and compares it byte-for-byte to the archived `kit/expected.tsv`; it will not replace an existing archived expected table. The explicit `--refresh-expected` option is only for a reviewed generator change. No text payload is stored under `kit/`.

## Selection and proof rules

The generator removes the Gutenberg front/back matter using the embedded start/end markers, collapses source whitespace, drops non-prose short fragments and exact duplicate paragraphs, and partitions the remaining paragraphs in source order: floor(35%) for rule-term training and the rest for documents. Dictionary words come only from the first partition. Documents are exact source fragments from the later partition. They are selected as 12 non-overlapping fragments near 70, 400 and 4096 UTF-8 bytes per book; `prepared/fragments.tsv` records their byte intervals in the sanitized document stream and fragment hashes. No source paragraph is in both partitions.

Each book has nine cases: short/medium/long × 24/128/512 rules. Each case has 12 documents and eight API cells: `is_match`, `find`, `match_ids_into`, `find_all_into`, `batch_is_match`, `batch_find`, `batch_match_ids`, and `batch_find_all`. Plans are balanced at 72 cells per book and 216 total. Expression rows alternate raw scope at even rule IDs and normalized scope at odd IDs. The normalized terms come from the original training words after normalization and are retained only when they are already stable under the pinned map. Pool ordering deliberately includes source terms with both ASCII and non-ASCII case changes when available; the generated dictionary census records these counts. Each dictionary has guarded and unguarded forms and both `&` and `~`; it includes frequent short terms where the source permits them.

The adapted Python oracle in `generate.py` matches the independent `check_case` logic in `tenth/package/validation/held/source/reference.py`: it calculates document/rule digests and byte offsets, including normalized-view-to-source-span mapping. `reference.tsv` contains case-level proof details; `expected.tsv` maps every cell to its 12-document units and proof. These are correctness evidence only. They do not contain or imply performance results.

## Files

- `source-pins.tsv`: byte-level pins for three source files and the normalization map.
- `provenance.tsv`: book identity, origin and qualified rights note.
- `generate.py`: standard-library generator and independent proof oracle.
- `expected.tsv`: data-free proof registration for all 216 cells.
- `manifest.sha256`: hashes for kit files (excluding the manifest itself).
- `../prepared/generated.sha256`: hashes for generated fixture, plans, expected table and metadata.

Check the kit with:

```sh
cd /workspace/scratch/ongoing/eleventh/books/kit
sha256sum -c manifest.sha256
```

Check generated files with:

```sh
cd /workspace/scratch/ongoing/eleventh/books/prepared
sha256sum -c generated.sha256
```
