# Frozen rare-vocabulary supplement

This panel is isolated from the eleventh benchmark directory. It reuses the pinned French, German and Spanish sources, the exact 35% training paragraph partitions and the exact short/medium/long document windows. The document windows are referenced by SHA-256 and copied byte-for-byte into the prepared fixture. No raw book text is stored in `kit/`; generated document windows and rules live only under `prepared/data/external/`.

## Frozen selection

`frozen.tsv` records the selection policy before proof generation. Candidate terms come only from the first 35% training paragraphs. The vocabulary is restricted to alphabetic terms at least four UTF-8 bytes long with document frequency exactly one in training paragraphs, ordered by term frequency, length, and a deterministic SHA-256 tie break. The later document windows are never used to rank, reject, or tune terms. No random or synthetic text is introduced. The normalized scope uses only spellings stable under the pinned normalization map.

There are 27 cases: three source languages × three fixed document sizes × three dictionaries (24, 128, 512 rules). Every case has 12 existing documents and all eight single/batch contracts. Each language panel has 72 selectors. `index.tsv` is headerless, uses case names without `external/`, and has an exact `.rules`/`.docs` pair for every case. Cells use `external/vocab-fr-short-r24/find` style IDs.

## Generate or verify

The local inputs are pinned in `inputs.tsv`. Run from any directory:

```sh
python3 /workspace/scratch/ongoing/twelfth/vocabulary/kit/generate.py \
  --repo /workspace/Matcher \
  --out /workspace/scratch/ongoing/twelfth/vocabulary/prepared
```

The default invocation verifies every input hash and the reused 35/65 source split, generates proofs, and requires `prepared/expected.tsv` to match the archived `kit/expected.tsv`. It does not replace the archive table. `--refresh-expected` is reserved for a reviewed change to the frozen selection policy.

`reference.tsv` stores document/result digests, the rule digest and the final proof for each fixture. `expected.tsv` registers that proof and 12 units per pass for all eight API cells. `source-audit.tsv`, `documents.tsv`, and `dictionaries.tsv` summarize split hashes, length, input-window hashes, df ranges, scope and operator counts, and generated hashes without recording selected terms or book text. `generated.sha256` covers all prepared files.

Check the data-free kit and prepared fixture:

```sh
cd /workspace/scratch/ongoing/twelfth/vocabulary/kit && sha256sum -c manifest.sha256
cd /workspace/scratch/ongoing/twelfth/vocabulary/prepared && sha256sum -c generated.sha256
```
