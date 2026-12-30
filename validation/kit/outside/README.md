# Independent UD AVX2 symmetry controls

This panel supplies external document/rule cases for the Quads AVX2 symmetry proof. It uses three Universal Dependencies families from `flow/inputs`: German GSD, English EWT, and Spanish AnCora. It does not use documents from `horizon/scope-log/ordinary` or `rethink/mine/compounds`.

## Rebuild

The six train/test source files are pinned in `kit/source-inputs.sha256`. With those same UD 2.16 files available, recreate the entire panel with:

```sh
python3 kit/generate.py --inputs /path/to/flow/inputs --out /path/to/independent
```

The generator reads only the train files for word-frequency ranking and the test files for documents. A document is the exact payload from one UD `# text = ` record; only the metadata prefix and line ending are removed. Test texts duplicated in train are excluded. Remaining texts are sampled by a stable SHA-256 sort within fixed UTF-8 byte bands, not by match latency or hit rate.

## Cases

There are 54 rule/document cases: 3 languages × 3 document-length bands × 6 rule families. Each case has 12 original UD test documents. The bands are 12–80, 81–160, and 161–600 bytes; sampled documents span 15–387 bytes. The rules use corpus frequency only. They are never filtered for timing or document matches.

- `raw16`: 16 plain literals, all at least 4 UTF-8 bytes.
- `and32`: 16 AND expressions using 32 distinct literals, all at least 4 bytes.
- `veto64`: 32 veto expressions using 64 distinct literals, all at least 4 bytes; raw and `\b`-guarded sides alternate.
- `mixed96`: 48 AND expressions using 96 distinct literals, all at least 4 bytes; raw and guarded sides alternate.
- `top97`: 97 simple, frequency-ranked literals at least 4 bytes long, selected without checking the test documents. This gauges prevalence without hit-based selection.
- `short48`: 48 frequent one-to-three-byte literals as the short-token control.

All long-literal families include ASCII-initial literals. The root `index.tsv` records rule and document byte lengths, literal counts, ASCII initials, document coverage by any literal, and per-file hashes. `data/external/index.tsv` has the standard four columns (`case`, `kind`, `numdocs`, `numrules`) consumed by the external profile worker. Documents are preserved once per language and length band across the six paired rule families.

`plans/outside-first.txt` contains `is_match` and `find` for each case. `plans/outside-all.txt` contains `match_ids_into` and `find_all_into`. Each plan has 108 shuffled API cells; together they cover all four contracts for all 54 cases. `manifest.sha256` pins the generated data, plans, index, generator, and source-hash list.
