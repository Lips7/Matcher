# Skipping edits that interrupt every spelling

Compare 62d1037a with 97537645. The [previous experiment](thresholds.md)
found that separate scans repeat too much work when text mixes scripts.
We tried marking each byte of a replacement in the projected view. A
raw spelling stable under normalization can test that bitmap instead of
recovering both source offsets. Marking every ASCII edit in a scalar
loop lost heavily on prose. Keeping the existing ASCII fold and checking
case on raw hits reduced mixed ID CPU by about 4% in an exploratory run,
but required a per-query bitmap and a second path for counted deliveries.

The shipped proof skips the projection itself. Compile eligibility for
unguarded stable spellings with only alphanumeric ASCII bytes, no raw
remapping and nonempty normalization. A changed non-ASCII source scalar
cannot occur inside any spelling. If its replacement contains only ASCII
separators, neither can the replacement. Both interrupt every match.
Retain the original input coordinates, including after expansions.
Keep ASCII case folding and raw case checks. Reuse the generated change
mask to disprove eligibility when a different edit occurs. The older
proof for entirely non-ASCII keys still takes precedence.

## Reproduction

Build the profile bench as in DESIGN.md. Use the pinned evidence data.
For each panel repeat the same command with the two binaries swapped.

```bash
cells=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-{links,one-triple,all-range,range-33,range-129,wide-65}/match_ids_into)
flags=(--pairs 4 --blocks 4 --ms 6 --cpu 0)
python3 scripts/perf/native_pair.py "$base" "$new" ab.tsv "${cells[@]}" "${flags[@]}"
python3 scripts/perf/native_pair.py "$new" "$base" ba.tsv "${cells[@]}" "${flags[@]}"
python3 scripts/perf/native_report.py ab.tsv --reverse ba.tsv --baseline "$base"
```

Use the same CPU for both runs. The report checks schedules, units,
proofs, selectors and swapped executable digests. For older files
(including this round) omit `--baseline` and verify binary order in the
launch script.
Each clock uses the median log cost ratio within a worker pair,
then the median across pairs. Subtract the reverse estimate and
divide by two before converting to a relative cost. Weight each
fixture by the geometric mean of baseline CPU per document in the
two runs, for both clocks. These descriptive panels have no A/A
noise threshold. The earlier block-pooled estimates can differ.

* Mixed inputs zip English and Chinese articles per partition in that
  order, joined with one space. Write those lines to both long files.
* Other panels use three pairs, four blocks and 5 ms. Drop zh-sparse
  for batch IDs. For positions and Boolean queries also drop all-range
  and wide-65. Use find_all_into and is_match respectively.
* The edit control replaces 用, 文 and 网 with ⽤, ⽂ and ⽹ in zh-long
  with the same selectors as batch, using single IDs.
* Short and medium controls use evidence-holdout with bank-short,
  zh-short, bank-medium, zh-medium and en-medium. Replace wide-65 with
  mixed in the shape list. Test both single and batch IDs.

## Per-document changes

Each entry gives CPU and elapsed cost changes in percent. Negative
values are reductions. Repeated vocabularies on the same documents
deliberately vary rule structure. Traffic shares remain unknown.

| Input and contract | Development | Holdout |
| --- | ---: | ---: |
| Long IDs | −26.95 / −27.76 | −22.30 / −24.13 |
| Mixed IDs | −10.46 / −10.54 | −9.97 / −9.97 |
| Long positions | −17.65 / −17.69 | −13.44 / −12.78 |
| Mixed positions | −5.67 / −7.28 | −4.24 / −5.45 |
| Long Boolean | −1.92 / −1.31 | +0.67 / +0.43 |
| Mixed Boolean | −3.51 / −3.64 | −5.15 / −5.73 |
| Long batch IDs | −19.57 / −19.54 | −15.18 / −15.24 |
| Mixed batch IDs | −10.61 / −10.79 | −11.03 / −11.24 |
| Edit control IDs | −3.75 / −3.81 | −3.68 / −3.59 |
| Short and medium IDs | — | −0.17 / −0.17 |
| Short and medium batch IDs | — | −1.95 / −1.79 |

Callgrind instructions per document from five passes minus one,
divided by four passes of documents, confirm less work on development
zh-long range-33 (301575 to 149656) and mixed en-long links (411609
to 192354). Original en-long range-33 increases from 227870 to 229678.
Short ID and original Boolean results give little evidence of a gain.
Next test whether packed evidence can settle a Boolean query without
building individual rule nominations. Include independent raw witnesses
that could otherwise avoid processing the folded vocabulary.
