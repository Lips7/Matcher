# Early, late and absent literal proofs

Measure the effect of moving the first possible proof without changing
the dictionary, sentence count or the multiset of messages between
the early and late panels. Only the position of one message changes.
Use both pinned partitions from prepare_bench.py. The command vocabulary
comes from the Rust fixture. The first 16 terms define positives, all
64 define negatives. Picking positives from all 26 commands would leave
12 of 37 positive paragraphs without a 16-word witness.

Run from the workspace root after preparing the ordinary corpus.
The generated roots contain only the files read by these selectors.
Use a fresh directory so existing corpus files are never overwritten.

```bash
export POSITIONS=$(mktemp -d)
python3 - <<'PY'
import os
import re
from pathlib import Path

source = Path("target/bench-data")
out = Path(os.environ["POSITIONS"])
fixture = Path("matcher_rs/benches/suite/evidence.rs").read_text()
commands = re.search('const COMMANDS: &str = "(.*)";', fixture)[1].split()
extra = (source / "zh-1024.txt").read_text().split()
words = list(dict.fromkeys(commands + extra))[:64]
for kind in ["early", "late", "miss"]:
    root = out / kind
    root.mkdir()
    (root / "zh-1024.txt").symlink_to((source / "zh-1024.txt").resolve())
    for part in ["dev", "holdout"]:
        lines = (source / part / "zh-short.txt").read_text().splitlines()
        hits = [line for line in lines if any(w in line for w in words[:16])]
        misses = [line for line in lines if not any(w in line for w in words)]
        rows = []
        if kind == "miss":
            rows = misses[:len(misses) // 10 * 10]
        else:
            for i, hit in enumerate(hits[:len(misses) // 9]):
                group = misses[9*i:9*i+9]
                group.insert(0 if kind == "early" else 9, hit)
                rows.extend(group)
        (root / part).mkdir()
        (root / part / "zh-short.txt").write_text("\n".join(rows) + "\n")
PY
position=(evidence{,-holdout}/zh-medium-normalized-direct{,-16,-64}/{find,find_any,is_match})
ordinary=(evidence{,-holdout}/zh-medium-normalized-direct{,-4,-8,-16,-64,-256}/{find,find_any,is_match,batch_find,batch_find_any,batch_is_match})
controls=(evidence{,-holdout}/{zh-short,bank-short,en-medium}-normalized-{direct,direct-256,shared-or-64,shared-or-256}/{find,find_any,is_match})
```

Use MATCHER_BENCH_DATA="$POSITIONS/$kind" for position, 6 ms blocks,
with kind set to early, late or miss. Keep the normal data root for
ordinary and controls at 5 ms. Use the [paired procedure](shared-alternatives.md)
with three process pairs and four blocks per order. Each shape has
37 early and 37 late paragraphs, plus 33 independent negative paragraphs.
A paragraph joins ten source messages with a single space between them.
These are diagnostic controls without assumed production weights.

## Moving start filters to paragraphs

Compare the prefix-only folded candidate in [aligned answers](aligned-answers.md)
with a variant enabling the existing normalized SIMD start filter on
aligned early queries from 128 to 4095 bytes. In short_first, call
first_long_normalized when a starts table exists. In the witness path
call index.skip and query the suffix, retaining the original text on
projection. Leave complete answers unchanged. CPU / wall percentages
use native_report.cost_mix with replay disabled.

| Panel | find | is_match | find_any |
| --- | ---: | ---: | ---: |
| Early | +89.7/+100.8 | +85.8/+95.5 | +84.3/+100.5 |
| Late | -7.0/-7.4 | -38.2/-41.4 | -36.5/-39.0 |
| Miss | -13.8/-14.5 | -44.1/-45.3 | -40.1/-41.4 |
| Ordinary | +0.5/+0.7 | -30.4/-31.8 | -25.6/-29.4 |
| Ordinary batch | -1.4/-5.5 | -31.1/-33.7 | -27.2/-30.9 |
| Controls | +2.0/+1.5 | -0.5/-0.4 | -5.9/-8.9 |

The pooled ordinary witness improvement depends on the expensive
four- and eight-word rows. At 26 words single find, is_match and
find_any cost 28.3%, 15.3% and 13.6% more CPU even as holdout
Callgrind counts fell 12.1%, 16.3% and 15.8%. At 64 words, find
cost 94.2%, 19.0% and 27.6% more CPU on early, late and absent hits.
The 256-word control had no start filter and still rose 19.5% on
ordinary find with only 0.5% more simulated instructions. Do not
credit every timing change to the filter. Reject the blanket length
gate. Further candidates should separately address startup cost and
spurious scalar restarts when the next symbol is in the alphabet
but no second edge exists.
