# External batch validation

Freeze a candidate before running these holdout cases. Use the full list and keep
results at case level. The 18 cases share source data within each language and
repeat some documents with different dictionaries. The resulting 90 cells are
correlated. No throughput data was used to select the inputs.

## Reproduce the data

Use Python 3.12 (tested on 3.12.14), Bash, Git and the Matcher Rust toolchain.
Extract the validation kit outside both Matcher checkouts, then run these commands
from the kit directory.

```bash
set -euo pipefail
kit=$PWD
python3 prepare.py
sha256sum --check --quiet SHA256SUMS
export MATCHER_BENCH_DATA="$kit/data"
```

The preparation script checks all five raw source SHA-256 hashes in `SOURCES`
before parsing. It downloads missing inputs beside the script. Use
`python3 prepare.py --offline` to require cached copies. `SHA256SUMS` covers all
prepared inputs and `cases.txt`. The kit contains no raw or extracted corpus text.
Keep those files out of source control. The optional `--out PATH` argument replaces
the data directory. Set `MATCHER_BENCH_DATA` to that path if used.

## Apply the harness and verify both builds

Use a fresh worktree for each revision. The example assumes two clean worktrees
named `base` and `candidate` next to the kit. The reference is Matcher commit
`d134e04b2d537cfb72346f38d8ffcf1d5d5ab094`. The patch adds a qualified
`external/<case>` selector to the Rust runner and leaves the default suites alone.

```bash
for side in base candidate; do
  (
    cd "$kit/../$side"
    git apply --check "$kit/external.patch"
    git apply "$kit/external.patch"
    cargo build --locked --profile bench -p matcher_rs --bench profile \
        --message-format=json-render-diagnostics > "$kit/$side.json"
    exe=$(python3 -c 'import json,sys
print(next(r["executable"] for line in sys.stdin
           if (r := json.loads(line)).get("executable")
           and r["target"]["name"] == "profile"))' < "$kit/$side.json")
    cp "$exe" "$kit/profile-$side"
  )
  python3 smoke.py "./profile-$side" > "$side.tsv"
  diff -u verified.tsv "$side.tsv"
done
```

The smoke check requests zero timed passes from each paired worker. It checks all
five batch selectors and their serial peers, and compares their report records.
Every invocation checks accepted rule metadata using `Dictionary::verify`, then
runs `proof::validate` on the documents. This checks all batch contracts against
serial results, including the sorted ID sets, byte ranges, first hit and the
validity of any witness. A legal witness may differ across implementations.
`verified.tsv` pins the resulting counts and fingerprints from the reference
smoke run. Hits count matching rule IDs per document, once each. The last column
combines result and dictionary fingerprints for `native_pair.py`.

For an optional paired run on Linux after verification, keep the same exported
data path for both workers. Use a new output path for each run and record CPU,
compiler options and both revision IDs. Choose `--cpu` from the local affinity
mask if the default is unsuitable.

```bash
mapfile -t cells < "$kit/cases.txt"
python3 "$kit/../base/scripts/perf/native_pair.py" \
    "$kit/profile-base" "$kit/profile-candidate" "$kit/samples.tsv" "${cells[@]}"
```

## Sampling and dictionary construction

Each source uses the same six case designs. Sizes were chosen before inspecting
the matcher results. Terms, frequencies, adjacent pairs and vocabularies all
come exclusively from the training split. Evaluation rows keep naturally
occurring matches. No words were injected to force hits. Literal and expression
terms use Matcher substring semantics.

| Suffix | Documents | Rules |
| --- | ---: | --- |
| short-common-8 | 11 | Eight most frequent literal terms |
| short-rare-64 | 191 | 64 literals seen once in training, sampled by hash |
| short-normalize-512 | 63 | 512 frequent literals with `Transform::NORMALIZE` |
| short-logic-128 | 191 | 128 frequent pairs alternating `a&b` and `a~b` |
| long-pairs-1024 | 48 | 1,024 frequent pairs as `a&b` expressions |
| long-common-N | 48 | 4,096 frequent Rust literals or 16,384 Japanese or Turkish literals |

Pairs use consecutive retained terms within a single training record and omit
equal terms. A conjunction can match either order anywhere in an evaluation
document. Terms and pairs sort by descending count with lexical ties. Documents
sort by SHA-256 of their UTF-8 text with lexical ties. Short cases take prefixes
of the same 191 distinct documents of 10–100 bytes per language. Long cases
use the same 48 distinct documents of at least 196 bytes per language.

- Rust uses the changelog through 1.69.0 for training and releases 1.70–1.90
  for evaluation. Consecutive top-level bullets in a blank-line-delimited
  section form a paragraph when there are at least four bullets. Links retain
  their labels, backticks are stripped and whitespace is collapsed. Individual
  bullets supply short documents, excluding those reserved for paragraphs.
  Evaluation excludes bullets duplicated in training by case-insensitive
  comparison. Training terms are ASCII identifiers of at least three characters,
  beginning with a letter.
- Japanese and Turkish use the Universal Dependencies train and test files.
  Each document is one original test sentence from a `# text` field. Long
  examples keep one sentence intact. Test sentences duplicating training text
  after case folding are excluded. Training terms are alphabetic FORM fields of
  at least two characters on integer-ID token rows.

## Pinned sources and attribution

- [Rust 1.90.0 release notes](https://github.com/rust-lang/rust/blob/1.90.0/RELEASES.md),
  copyright The Rust Project Contributors. See [copyright and dual licensing](https://github.com/rust-lang/rust/blob/1.90.0/COPYRIGHT),
  [MIT](https://github.com/rust-lang/rust/blob/1.90.0/LICENSE-MIT) or
  [Apache 2.0](https://github.com/rust-lang/rust/blob/1.90.0/LICENSE-APACHE).
- [UD Japanese GSD r2.16](https://github.com/UniversalDependencies/UD_Japanese-GSD/tree/r2.16),
  Mai Omura and [contributors](https://github.com/UniversalDependencies/UD_Japanese-GSD/blob/r2.16/README.md),
  based on Google UDT. See the [treebank license](https://github.com/UniversalDependencies/UD_Japanese-GSD/blob/r2.16/LICENSE.txt).
- [UD Turkish BOUN r2.16](https://github.com/UniversalDependencies/UD_Turkish-BOUN/tree/r2.16),
  Büşra Marşan and [contributors](https://github.com/UniversalDependencies/UD_Turkish-BOUN/blob/r2.16/README.md).
  See the [treebank license](https://github.com/UniversalDependencies/UD_Turkish-BOUN/blob/r2.16/LICENSE.txt).

Both treebanks use [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
Keep the attribution, license and transformation description above with any
redistributed treebank adaptations, which retain CC BY-SA 4.0. Full raw URLs
and per-file SHA-256 values are fixed in `prepare.py`.
