# Crossed rule structure fixtures

This fixture pairs the same `more-prose` documents and 128-rule main/rare dictionaries under two rule structures. It contains French, German, and Spanish short and medium documents. Names follow `x<language>-<length>-<dictionary><structure>128`, for example `xfr-short-mainSingle128` and `xfr-short-mainCompound128`.

`data/external/index.tsv` uses the external profile format: case name, `mixed`, document count, and rule count. Each indexed case has a `.docs` and `.rules` file. Within each pair the document files are byte-identical. Compound rule files preserve the original r128 bytes. Single files replace each `&` with `|` and preserve all other characters, including `~`, guards, spelling, order, and odd/even normalization parity.

The Matcher syntax parser in `matcher_rs/src/syntax/mod.rs` accepts `|` as alternatives within one condition. The fixture's independent Python checker evaluates each original `&` rule as a conjunction and each transformed `|` rule as a disjunction, while preserving the existing first-occurrence, guard, normalization, and veto behavior. It checks per-rule/per-document that every compound hit is also a single hit. `pair-audit.tsv` records input hashes, document-level hit rates, hit counts, and containment results. Rare dictionaries include low-hit and zero-hit controls; main dictionaries provide high-hit cases.

## Recreate

Run:

```sh
python3 /workspace/scratch/ongoing/sixteenth/crossed/kit/generate.py
```

The script reads only the existing local `fourteenth/more-prose` inputs, the local normalization map, and the independent Python model in `eleventh/books/kit/generate.py`. It creates no corpus source copies outside this fixture. `generated.sha256` covers only the frozen `.docs`, `.rules`, and `index.tsv` benchmark inputs. `pair-audit.tsv`, this README, and the generator are review/provenance files, not benchmark inputs.
