# Held-out western expressions

The dictionaries are new. The text is the existing ordinary panel, so this is a holdout by rule construction and by language relative to scale. Do not count these as fresh documents relative to ordinary. The generator takes learned vocabulary only from the ordinary training-derived rules, with no inspection of evaluation results, performance or document contents to choose terms. It copies test documents unchanged. The Latin kit's `core.py` prepared UD 2.16 German GSD, English EWT and Spanish AnCora from separate training and test splits. Its `ordinary.py` generated the source used here.

## Reproduction

Pass the directory named `ordinary` that contains `external/` and a fresh destination. No worker or compiler is needed to prepare the data.

```sh
python3 -B generate.py "$ordinary" "$dest"
(cd "$dest" && sha256sum --quiet --check blind.sha256)
cmp blind.sha256 "$dest/blind.sha256"
```

With an extended worker, export `MATCHER_BENCH_DATA="$dest/data"` and supply the lines of the corresponding plan under `$dest/plans`. The plan order is fixed by Python's random shuffle using seeds 218409 through 218412, respectively.

| Plan | Worker API | Cells |
| --- | --- | ---: |
| blind-ids.txt | match_ids_into | 72 |
| blind-batch.txt | batch_match_ids | 72 |
| blind-bool.txt | is_match | 72 |
| blind-all.txt | find_all_into | 72 |

## Coverage

Each language contributes two unchanged document pools of 127 short messages and 75 paragraphs. Each pool has four dictionary families at 16, 56 and 128 rules. Smaller dictionaries are prefixes of the larger dictionary for that family. The same rules appear at both text lengths. Treat these cells as paired controls, with six underlying document pools.

The worker's mixed family alternates raw and NORMALIZE rules in each consecutive pair. Four pairs per block use four common training words and four less frequent partners. Each scope includes shared and independent terms. Within each scope, half of rules contain a veto, half a conjunction and one quarter also contain alternatives.

* Plain uses lowercase ASCII keys without boundaries or counts.
* Guarded adds whole-word boundaries to the common terms in every rule.
* Counted uses lower bounds of two occurrences on positive terms in half the rules. One quarter use an upper bound of one occurrence, which vetoes a second hit. The remaining quarter have ordinary vetoes. An upper-bound clause is classified as a veto in the validation table.
* Folded capitalizes selected raw terms and uppercases selected normalized terms. This varies raw alias checks while leaving source sentences intact.

`validation.tsv` records the per-case shape counts. Shared counts refer to literal spellings used more than once in a scope before transformation. The rule grammar, scope balance, row counts and complete API plan coverage were checked independently. Regeneration from a separately prepared ordinary panel reproduced all 150 hashes. All 72 dictionaries also passed worker startup and proof validation with the existing profile-on-polish binary. No timed blocks were requested. To repeat from this directory with an extended worker, use the command below. The zero sent to the paired worker stops it after loading the dictionary and proof data.

```sh
python3 -B check-load.py "$worker" > /tmp/blind-loads.tsv
cmp loads.tsv /tmp/blind-loads.tsv
```

This version supersedes the first generator, where a counted term appeared directly after the veto operator. The parser rejects that spelling. The corrected upper bound uses `x&y{0,1}` and is the only change to the rule sets. All 18 counted files changed. The 54 remaining rule files, all documents and all plan lists are identical.
