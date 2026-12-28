# Independent language panel

This panel uses the same fixture generator as `../kit/prepare.py`. Only
the three source names and their six SHA-256 hashes differ. All source files
come from the r2.16 releases of Universal Dependencies. The dictionaries
come from training sentences. The input sentences come from test splits
after case-insensitive deduplication against training and earlier test rows.
No matcher outputs or timings entered fixture selection.

Each language contributes 24 fixtures. Each row size uses the same input
across eight dictionaries. There are 32 frequent literals, 128 midrank
literals, 128 rare literals, 4,096 frequent literals, 256 normalized words,
256 two-term expressions, and two mixed dictionaries of 256 and 32 rules.
The same source sentences can recur across sizes. Comparisons using these
fixtures share documents and rules.

| Treebank | Short rows | Medium rows | Long rows | Terms |
| --- | ---: | ---: | ---: | --- |
| [French GSD](https://github.com/UniversalDependencies/UD_French-GSD/tree/r2.16) | 127 | 75 | 12 | [CC BY-SA 4.0](https://github.com/UniversalDependencies/UD_French-GSD/blob/r2.16/LICENSE.txt) |
| [Italian ISDT](https://github.com/UniversalDependencies/UD_Italian-ISDT/tree/r2.16) | 127 | 75 | 12 | [CC BY-NC-SA 3.0, research use](https://github.com/UniversalDependencies/UD_Italian-ISDT/blob/r2.16/LICENSE.txt) |
| [Dutch Alpino](https://github.com/UniversalDependencies/UD_Dutch-Alpino/tree/r2.16) | 127 | 75 | 15 | [CC BY-SA 4.0](https://github.com/UniversalDependencies/UD_Dutch-Alpino/blob/r2.16/LICENSE.txt) |

Short rows contain 12–110 UTF-8 bytes. Medium and long rows combine
successive sentences until reaching 300 and 4,096 bytes respectively.
The generator discards the incomplete final group. The long-row count
depends on the available test text.

For Italian ISDT, see Cristina Bosco, Simonetta Montemagni and Maria Simi,
*Converting Italian Treebanks: Towards an Italian Stanford Dependency
Treebank*, 7th Linguistic Annotation Workshop & Interoperability with
Discourse, Sofia, August 2013, and the [ISDT project](http://medialab.di.unipi.it/wiki/ISDT/).

## Reproduction

Run the following commands from this directory with Python 3.12 and a
fresh work directory. On the validation host, setup ran on logical CPU 2.
The script downloads six source files and checks their hashes before
building the index, 72 document files and 72 rule files. Existing inputs
are reusable. Keep the input corpora and generated data under `work/`
outside the archive.

    mkdir -p work
    taskset -c 2 python3 prepare.py work > work/recheck.sha256
    cmp generated.sha256 work/recheck.sha256
    (cd work && sha256sum --check --quiet ../inputs.sha256)
    export MATCHER_BENCH_DATA="$PWD/work/data"

The external workload index is `$MATCHER_BENCH_DATA/external/index.tsv`.
The panel has 72 distinct selectors and is compatible with `../kit/verify.py`.
