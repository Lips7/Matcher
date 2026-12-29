# Core admission and placement controls

Two effects are separable. The decision case really switches scanner. The Cyrillic cases never reach a window lookup.

## Scalar admission

The `decisions/covered` rules pack 511 distinct raw literals plus one covered count expression. The lower-ID `card` literal already proves any hit on that extra rule. Its threshold prevents derivation, and the 512-rule packed scan budget admits a remainder of one. There are four initial bytes (c, d, p, t), no shared prefix or candidate filter and no vector plan at 511 terms. Therefore a successful sample selects scalar windows on all eight 4–21-byte documents, for both first methods. The comparison case `covered-small` at 256 rules has no remainder budget and uses the general compiler.

| Sample | Extra checks | Maximum bucket | Budget | Scanner |
|---|---:|---:|---:|---|
| 9b9fdadf | 4,514 | 10 | 573 | Unfiltered DFA |
| lit7, combined7 | 48 | 3 | 573 | Scalar windows |
| Proposed vector-only rehash | 4,514 | 10 | 573 | Unfiltered DFA |

The 4,591-byte dictionary contains 508 terms longer than eight bytes, 503 final anchors and only three anchors at offset zero. The three offset-zero words are exactly the only spelling hits in the documents. Across 83 input bytes, five rows terminate at the beginning. The baseline makes 44 DFA transitions per method. The new route makes 37 scalar hash probes for existence or 39 for first, seven positive mask tests each, five singleton bucket checks, five successful entries and zero debt fallbacks. The hash path pays setup, mask and entry verification on these short documents. The repeated median CPU regressions of +76–78% find and +109–111% is_match correspond to tens of ns per document. There is no evidence here that long spelling comparisons were expensive. None were attempted.

Two of 104 core fixtures share one literal table that changes admission. Three of 208 API cells switch scanners because independent-delete/is_match always uses the long-input DFA.

* The 42 corpus fixtures include normalized/mixed expressions, Chinese character dictionaries taking prefix or other non-window paths, and English or split dictionaries retaining 3-byte words. Every English dictionary has at least four triples. The 4 mixed-rule fixtures exceed the exception budget. Among the 10 decisions, covered and independent-delete share this 511-term packed set. A single DELETE exception fits the latter’s remainder budget. There the original and new existence paths skip scalar windows on all three long messages because each exceeds 4,096 bytes. The find method admits scalar windows on all three. The other decisions have derived terms, too many exceptions, or no competing packed plan.
* The 48 varied fixtures contain 16 literal dictionaries. The eight 32-term tables and two ASCII 2,048-term tables stay within both density gates. The holdout mixed 2,048 dictionary fails both (7,709 and 5,909 vs 3,669). Remaining 2,048 sets have no ASCII word. Admission is unchanged for these generated cases.

## Cyrillic

Both Cyrillic-2048 seeds select Charwise and its dense scalar transition table. No vectors above 192 words and no raw ASCII words are possible. The two dense first loops and the unchanged code-layout evidence are reported in `../eighth/layout/README.md`. Regressions also occur in the fourth Cyrillic cell at +24.6% and +26.0% CPU despite the failure of that cell to clear both drift thresholds.

## Trial

`lit7-controls-vector.patch` applies against 9b9fdadf. Retain trigram scoring and scalar sampling. When actual pair masks were built and every word has a complete four-byte anchor, clear the touched rows and rebuild their lengths and masks in the same allocation. These two loops each visit at most 192 entries. This focuses dispersion on vector witnesses which directly probe the bucket. It preserves exact scalar admission and any wildcard triple on every architecture. A dynamic multiplier still appears in shared query code. The standalone `lit7-controls-tests.patch` requires the vector backend only on enabled machines, checks 32 shared trigrams whose fourth bytes collide in their low five bits, and includes NUL, EOF and several probe starts. No Rust build was run in creating these diffs.

For an alternative conservative early cutoff, let c be the selected count for a trigram. The lower bound on legacy extra checks is the sum of c(c−1), since each selected occurrence passes its own mask and sees every entry in its bucket. It can be accumulated while scoring as twice the prior count with u64 arithmetic and no additional table. The bound is 4,472 vs 573 for covered. It cannot prove admission when below the budget. Capturing the old scalar decision exactly is simpler with the original scalar route. A separate survey of 112 unique external literal dictionaries larger than 192 terms found 54 without any ASCII word, 49 with triples or length ineligibility, and 9 that fail both density gates. No motivation for a specialized scalar threshold emerged.

## Reproduction

Run in ongoing/seventh with the original scratch fixture roots, performance scripts and binary artifacts available.

```bash
. /workspace/scratch/tool-env
. /workspace/scratch/business-results/env
python3 -B lit7-controls.py
python3 -B lit7-controls-scalar.py
python3 -B lit7-controls-layout.py
python3 -B lit7-controls-gen.py
```

The first three scripts run offline only. The last regenerates the trial diffs from immutable 9b9fdadf source and rustfmt. The trial and companion test passed git apply --check in a scratch index.
