# Natural low frequency vocabulary panel

This directory prepares a deterministic comparison panel for the five frozen
treebank training inputs used by `twentyfifth/reserve/generate.py`. It keeps
that generator's token filter, descending frequency and length ordering, and
`reserve-r216` SHA-256 tie break. After ranking, it skips the first 1,024
distinct eligible spellings and takes the next 48 or 256 spellings. Selection
uses training counts only; it does not inspect performance or rule hits.

For every source (`et`, `fi`, `pl`, `sr`, `tr`), length (`short`, `medium`,
`long`), scale (`t48`, `t256`) and mode (`mixed`, `normalize`), the generator
writes one `.rules` and one `.docs` fixture and adds its row to
`data/external/index.tsv`. The document bytes are copied from the matching
source and length in `twentyfifth/hold/data/external`; both scales and modes
therefore use identical frozen source text. The rules retain the original
training spellings in both modes, matching the hold panel convention.

Replay from this checkout with:

```sh
python generate.py
(cd data/external && sha256sum -c ../../generated.sha256)
```

`generated.sha256` contains hashes for every file under `data/external`, with
bare filenames so the check is run from that directory. The input paths are
resolved relative to this directory and refer to the frozen local inputs and
holdout text in the adjacent `twentyfifth` tree. No network access, timing, or
Rust execution is part of preparation.
