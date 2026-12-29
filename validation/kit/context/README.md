# Matched and unrelated language contexts

The generator uses the exact 18 stable scalar expression dictionaries from kit/challenge.py. It assigns three contexts per dictionary, one local language, one Latin-script control, and one non-Latin control. Head and tail alternate by dictionary size and script within each context. Each context has three languages and three sizes. The resulting 54 fixtures run independently shuffled, disjoint API plans. context-first covers is_match and find. context-all covers match_ids_into and find_all_into.

Sentences are intact Universal Dependencies 2.16 text lines from Arabic PADT, Hebrew HTB and Russian GSD development sets, and Hindi HDTB, English EWT and Spanish AnCora test sets. Training duplicates and sentences present even inside earlier packed natural documents of their language are excluded. The generator excludes sentences with noncanonical whitespace. The lowest SHA-256 values within fixed UTF-8 byte bands determine the held-out rows. Each short set uses 64 sentences, 12–255 bytes each. Each medium set uses 40 sentences, 256–1023 bytes each. English is restricted to ASCII and Spanish to non-ASCII. Texts are reused across dictionaries to hold content fixed. The 2,808 fixture rows comprise 480 distinct sentences in nine document sets, with no replicated rows inside a fixture.

Coverage columns count document rows. Edits means NORMALIZE changes the text. Barrier means a replacement contains a non-ASCII character. Cut means a mapped supplementary input or a BMP replacement containing a dictionary character. Lead means at least one normalized scalar starts with a dictionary initial byte. Term counts a literal substring candidate in the normalized view before boundary checks, multiplicity, conjunctions, raw verification and vetoes. It gives no final rule hit count. Neither term nor mapping incidence influences selection. The away-medium set rotates the medium Arabic, Hebrew and Hindi sets by one language, making it a paired negative control. Latin-medium has sparse non-ASCII content. Mapped-short uses natural case changes in Russian and checks rejection of unrelated edits. ASCII-short ordinarily rejects before the proposed scanner.

## Regeneration

The commands assume absolute paths. REPO is a Matcher checkout at 9b9fdadf, KIT is the archived validation kit directory, and CONTEXT holds these scripts and the archived checksums. NATURAL is the compounds directory produced by kit/challenge.py. SHIFT holds the 34 train and test conllu files from kit/shift/fetch.py. TIER holds the inputs files from kit/fetch_tier.py. UNSEEN is needed only to survey all known sources and holds the input files from kit/fetch_unseen.py. Use the archived kit inputs.sha256, tier_input.sha256, original.sha256 and compounds.sha256 to verify the inputs as in replay.py. OUT is an empty output directory.

```sh
python3 -B "$CONTEXT/generate.py" --natural "$NATURAL" --repo "$REPO" \
  --shift-inputs "$SHIFT" --tier-inputs "$TIER" --out "$OUT"
(cd "$OUT" && sha256sum -c --quiet "$CONTEXT/manifest.sha256")
python3 -B "$CONTEXT/exposure.py" --natural "$NATURAL" --repo "$REPO" \
  --shift-inputs "$SHIFT" --tier-inputs "$TIER" --unseen-inputs "$UNSEEN" --kit "$KIT"
```

For the existing external-input runner set MATCHER_BENCH_DATA to OUT/data. Each plan contains 108 cells. No benchmark runs during generation or inspection.
