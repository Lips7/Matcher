# Position checks at the nominating fact

Start from `b986e22d`. The archived nominee24 experiment in
[the language review](language-review.md) stored checks on ID posting
lists. A position query often needs two further lookups after one
condition nominates a rule. The old experiment only covered up to one.
For example, the `links` rotation always has two requirements and a veto.

## Alternatives

Build each executable with `cargo build --locked -p matcher_rs --profile bench --bench profile`.
Use the same data and toolchain. Measure each executable against the
starting binary. Report CPU time changes using `native_report.read` and
`cost_mix(replay=False)` within each result contract and document size.
Negative values mean less time. The paragraph column includes banking,
Chinese and English. Each measurement includes both evidence partitions.

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" "$out" \
  --pairs 4 --blocks 4 --ms 6 --cpu 2 \
  evidence{,-holdout}/{bank-short,bank-medium,zh-short,zh-medium,en-medium,en-long}-{links,mostly,mixed}/{find,find_all_into}
```

| Prototype | Paragraphs, all positions | All lengths, all positions | All lengths, first position |
|---|---:|---:|---:|
| One loop over requirements and vetoes after the first fact | −1.3% | +0.9% | −0.9% |
| Read the next rule offset only after all requirements pass | −0.9% | −0.1% | +0.2% |
| Break fanout ties with the longest minimum spelling | −2.0% | −0.1% | −0.5% |
| Index bounds directly by fact with an epoch and active list | −2.8% | −1.2% | −1.7% |
| Per-rule remaining checks with machine-sized indices | −3.7% | −1.4% | −0.3% |
| Per-rule checks plus output ID with 32-bit indices | −3.0% | −1.6% | +0.6% |
| Per-fact checks for a unique nominee, initial version | −8.0% | −1.8% | −1.3% |

The two per-rule versions still require a dependent load for the
nominee index. The per-fact version skips that dependency. On compiled
dictionaries it trades 16 bytes per interned fact on this 64-bit build
for less work on each query. A fact without a nomination can still
provide evidence for another fact's candidate. A fact nominating
several rules retains its full posting list. Any threshold or word
boundary has already been checked before the fact enters the range set.

Do not read small changes as precise estimates. Some builds ran alongside
timing. Recheck medium `find_all_into` and `match_ids_into` in reverse order
on CPU 3. On CPU 1, check both `varied` partitions with
`{ascii,han,mixed}-compound-{32,2048}` and
`matrix/shared-anchor-{hit,late-veto,dense}` for both APIs. Anchor plans
can bypass the position emitter. Shared nominations are also covered by
explicit span tests in `matcher_rs/tests/unit/query/evaluate.rs`.

## Final checks

For the selected implementation, share the interval calculation between
the direct and general paths. A conjunction takes the latest required
completion. Alternative views of one fact take the earliest completion.
In either case, keep the entire interval supplying the earliest start.

Callgrind simulated instructions per development document for
`find_all_into`, rounded to the nearest instruction. Collect only
`*Paired*Profiler*query*` on the `--paired` runner, subtract one pass
from five passes and divide by four times the document count. Check
the digest and units before subtraction.

| Paragraphs | Links | Mixed | Mostly direct |
|---|---:|---:|---:|
| Banking | 7,821 → 7,587 | 7,452 → 7,320 | 11,097 → 10,954 |
| Chinese | 6,433 → 6,278 | 6,154 → 6,088 | 10,375 → 10,304 |
| English | 18,671 → 17,942 | 20,862 → 20,451 | 21,066 → 20,741 |

For a second document mix use the
[Universal Dependencies recipe](language-review.md#independent-document-check)
with English-EWT / en_ewt and Chinese-GSDSimp / zh_gsdsimp for dev,
English-GUM / en_gum and Chinese-PUD / zh_pud for holdout. In each
partition also put the English sentences, one per line, in `bank.txt`
to measure a sparse dictionary. Keep the same evidence rotations and
vocabularies. This changes documents, not rule distributions. The two
varied suites separately change dictionaries.

The selected version compiles directly from the finished nomination
heads and links. The initial 72-cell comparison above gives −6.1%
paragraph CPU for all positions, −2.5% across all lengths and −0.2%
across all lengths for the first position. The reverse medium run put
the baseline 4.8% above the candidate on all positions and 1.1% below
on IDs. Both the 32- and 2,048-rule controls showed no aggregate ID
penalty.

A second implementation built identical position descriptors through
the nomination iterator. On the isolated Chinese medium links ID control
it cost about 30% more CPU in both orders. The direct builder instead cost
+2.5% development and +1.6% holdout on CPU 2, six pairs of four blocks
at 10 ms. Reversing the binaries gave −3.0% and −1.6% for the baseline.
All versions executed 3,524.1 simulated instructions per development
document. The ID scanner had the same instruction sequence apart from
relocations and different placement in the binaries. This does not
establish the cause of the timing difference.

### Final single and batch comparison

Compare `b986e22d` and `d952d95d` with the same command, changing the
two APIs to `{find_all_into,batch_find_all}`. Use 5 pairs of 4 blocks at
8 ms on CPU 2 with the pinned documents, then 4 pairs of 4 blocks at
6 ms on CPU 3 with the second mix. No builds ran during this check.
Results are CPU cost changes for all positions. The two mixes use the
same dictionaries, so the second banking row measures sparse English
sentences against the banking vocabulary. Long documents dominate the
all-length cost weighted result.

| Documents | Pinned single | Pinned batch | Second single | Second batch |
|---|---:|---:|---:|---:|
| Banking short | −1.3% | −1.4% | −3.7% | −0.2% |
| Banking paragraphs | −3.9% | −1.4% | −0.9% | −1.1% |
| Chinese short | +0.5% | 0.0% | +0.7% | +2.4% |
| Chinese paragraphs | −0.6% | −0.2% | −1.2% | −1.1% |
| English paragraphs | −8.0% | −5.7% | −2.7% | −2.9% |
| English long | −1.3% | −0.6% | −1.1% | +0.3% |
| Paragraphs combined | −6.0% | −3.8% | −2.0% | −2.1% |
| All lengths | −2.1% | −1.1% | −1.3% | −0.1% |

The benefit concentrates in paragraph position queries. First-position
queries and sparse short inputs remain less conclusive. Next measure
work before the final candidate loop. In particular, count how often
position scans update a fact after both its start and its end are final.
Keep counted terms and cross-view proofs separate from threshold-one
terms in a single ordered view.
