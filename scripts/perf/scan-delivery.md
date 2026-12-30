# Ordered evidence delivery

Start at `adfd6567` and use the same locked profile build, data and
per-document weighting as [the position checks](positions.md). Compare
one change at a time. Each pair checks the units and result digest.
Negative values mean lower cost. Other compiles and paired workers shared
the VM, so these are screens. Evaluate active plans separately from
controls that dispatch to a different scanner.

## Where a batch stops interleaving

The old 64-row tile assigned 24 accepting ends to each row. The 24th
accepting state already contained all suffixes at that offset. A full
row left the scanner and resumed from that state in the consumer. It did
not replay the entire row. The cost was loss of parallel transitions on
the remaining bytes. The final fewer than four live rows can also use a
bounded overlap when switching to the ordered single-row scanner.

For a census in `BatchDfa::evidence`, keep counting past 24 by returning
false from the hit callback. Save only the first 24 entries, pass their
capped count to the original consumer and keep the ineligible sentinel
separate. For each active row sum the original length, count the row
once, and add length minus end at events 24 and 48. Report one pass,
excluding warmups. A zero remainder contributes no serial work. Both
links and mixed gave the following results on `batch_find_all`.

| Documents | Eligible rows | Bytes | Nonempty tails at 24 | Tail bytes at 24 | Nonempty tails at 48 | Tail bytes at 48 |
|---|---:|---:|---:|---:|---:|---:|
| English prose dev | 187 | 63,581 | 186 | 21,053 | 3 | 63 |
| English prose holdout | 190 | 63,726 | 189 | 21,878 | 5 | 118 |
| Banking paragraphs dev | 49 | 12,485 | 0 | 0 | 0 | 0 |
| Banking paragraphs holdout | 46 | 11,917 | 0 | 0 | 0 | 0 |

No banking short row filled the log. Chinese and mostly-direct rows
did not enter this path. Their timings cannot demonstrate a benefit
from changing the log. Some ID plans also deliver masks directly.

## Single query experiments

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" "$out" \
  --pairs 4 --blocks 4 --ms 5 --cpu 2 \
  evidence{,-holdout}/{en-medium,en-long,bank-medium,zh-medium}-{links,mixed,mostly}/{find_all_into,match_ids_into,is_match}
```

1. On any accepting column, speculatively store all six states and
   advance each count by its acceptance and ownership bit. English
   paragraphs cost +22.0% CPU for positions and +28.9% for IDs. Long
   prose cost +53.3% and +64.5%. Banking positions cost +28.0%.
2. Start sparse. When each lane fits its buffer and six of the first
   sixteen columns after overlap have accepted, resume all six cursors
   at the next column. Write each remaining state and end to its column,
   then compact accepted states after the sparse prefix in each lane.
   No prefix replay or extra state buffer is necessary. English paragraph
   positions cost +8.0% CPU, IDs +16.5% and Boolean +31.2%. Banking
   positions moved −1.2%. A dense column often contains just one
   accepting state. Storing and compacting all six adds work even when
   the density estimate correctly identifies a busy paragraph.
3. Reapply `archive/matcher-ongoing-12:validation/analysis/polar12.patch`
   and include the same OR of four states in the batch advance function.
   Flat tables rotate accepting rows before the root and use negative
   offsets, so a single sign check detects any accepting lane. On long
   English prose CPU changed by −1.0% for positions, −1.9% for IDs and
   −5.3% for Boolean queries. On paragraphs it changed by +5.8%, +4.1%
   and −1.8%. With the batch commands below, English paragraph positions
   on links and mixed cost +7.0% on the pinned set and +7.1% on UD.
   This does not justify the change to row addressing and construction.

## Batch experiments

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" "$out" \
  --pairs 4 --blocks 4 --ms 5 --cpu 3 \
  evidence{,-holdout}/{bank-short,zh-short,bank-medium,zh-medium,en-medium}-{links,mixed,mostly}/{batch_find_all,batch_find,batch_match_ids}

MATCHER_BENCH_DATA="$ud" python3 scripts/perf/native_pair.py "$candidate" "$base" "$out2" \
  --pairs 4 --blocks 4 --ms 6 --cpu 1 \
  evidence{,-holdout}/{bank-short,bank-medium,en-medium}-{links,mixed}/{batch_find_all,batch_find,batch_match_ids}
```

Use the [UD recipe](positions.md#shared-position-visitor) with the banking
vocabulary applied to the English sentences. For the reverse run negate
each paired log ratio before `cost_mix(replay=False)` and retain that
run's reference weights. Summarize links and mixed only. Both sizes of
banking queries exercise low-density inputs. Prose is the dense case.

- Packed stores each end in the low nine bits of a u32 with the state
  above it. Check the maximum state and row length before use. Capacity
  rises to 48 per row without changing the tile's 12 KiB.
- Lane starts with `2be7831c:validation/analysis/strip17.patch`. Limit
  eligibility to fewer than 384 bytes in the scanner, then remove the
  serial continuation entirely. Each of the four lanes has space for
  every possible accepting end. A lane flushes the previous nonempty
  row when the next one first accepts. The caller writes by row index.
- Wide doubles the per-row limit to 48 without changing the number of
  rows. This initializes 24 KiB on entry.
- Lazy initializes only the slots it publishes. Compare both 24 and
  48 ends per row. Stack reservation is unchanged at a given capacity.

Percent CPU change for batch all positions, pinned / UD.

| Variant | Banking short | Banking paragraphs | English prose |
|---|---:|---:|---:|
| Packed | +5.9 / +9.8 | +5.4 / +3.2 | −7.7 / −3.6 |
| Lane | +6.6 / +4.8 | +6.5 / +4.1 | −6.0 / −3.3 |
| Wide | +2.2 / +6.2 | +4.9 / +2.2 | −8.9 / −3.1 |
| Lazy 24 | +0.6 / +3.9 | +0.5 / +2.3 | +3.0 / +2.6 |
| Lazy 48 | +0.2 / +4.2 | −0.5 / +0.6 | −7.2 / −3.4 |

A further 32-row by 48-end lazy variant retained the 12 KiB stack
budget. It moved pinned prose by −5.1% and short banking by +0.2%.
On UD with the original binary order (5 pairs at 7 ms on CPU 3),
those became −0.8% and +4.6%. In the same order the 64-row lazy
variant moved UD prose by −3.9% and short banking by +2.5%.
Some overlapping runs showed substantial CPU versus wall divergence.
The repeated short-query penalty is more useful than the exact ranking.

Warmed development Callgrind instructions per document on batch
positions, using the same 5 minus 1 method as for single positions.

| Links | Original | Lazy 24 | Lazy 48 |
|---|---:|---:|---:|
| Banking short | 1,566 | 1,569 | 1,569 |
| Banking paragraphs | 5,944 | 5,986 | 5,986 |
| English prose | 12,827 | 13,021 | 12,751 |

Keep the existing tile. Wider rows buy parallelism on busy text, but
initializing slots only on demand fails to remove all the costs. The
trial also requires an unsafe proof about the initialized prefix.

For another control keep all buffer sizes unchanged. Bind a checked
cursor to the saved state once instead of checking each next byte in
the serial tail, literal replay and earliest-start refinement. On active
English prose batches, all positions changed by −3.7% CPU, first by
−3.1% and IDs by +2.7%. Short banking positions moved +3.8% while ID
cost fell 0.5%. These small, mixed timing changes include unaffected
callers. The tail work reduction needs independent confirmation.

## When can the scanner skip ordering?

A folded rule mask has no occurrence counters or boundary guards.
Positive conditions and vetoes accumulate by OR. The proof can accept
overlapping hits and process lanes in any order, provided it still
checks raw subscribers against the corresponding source span. A folded
hit alone cannot retire a spelling with a pending raw subscriber.

The first trial kept independent prefix filters and passed the other
eligible tagged ID scans directly to six overlapping DFA lanes. It sent
every output and suffix directly to the existing mask visitor. Unlike
`9473bf05:experiments/direct21.patch`, this consumer does not need an
ownership test on the overlapping columns. This is safe only for an
idempotent proof. The ordinary ordered paths still handle counts and
positions.

Measure the two partitions of `links` separately from other plans.
The first screen uses the single command above. For reverse order use
5 pairs at 6 ms on CPU 0 with the two ID and Boolean methods, adding
bank-short and dropping zh-medium. Take the reciprocal of the combined
cost ratio to orient it toward the candidate. For UD use forward order
and 4 pairs at 7 ms on CPU 1. Include the same links, mixed and mostly
rotations in both runs. The first screen had concurrent compiler and
test jobs. Wall time diverged significantly on some cells.

| Direct delivery, links | Pinned ID CPU | Reversed ID CPU | UD ID CPU |
|---|---:|---:|---:|
| Banking paragraphs | +24.8% | +30.9% | +41.4% |
| English paragraphs | +5.4% | −1.3% | +4.1% |
| English long | −35.4% | −40.6% | −12.9% |

Callgrind Ir/document for development `match_ids_into` changed from
5,108 to 5,164 on banking paragraphs, 9,730 to 8,353 on English
paragraphs and 148,301 to 91,233 on English long. Fewer instructions
on paragraphs did not consistently save CPU.

### Equal-length controls

Build another data directory from the same two sources. For each split,
read each of the pinned and UD bank.txt files, split on whitespace,
then join consecutive complete groups of 1,000 words and separately
2,000 words with spaces. Keep one group per line, concatenating results
in source order. Repeat with en-long.txt. Copy through zh-short.txt.
Select `bank-short` to read each banking row verbatim despite its new
length. Both dictionaries now see 5–13 KiB documents. This is a
synthetic length control. The 1,000 and 2,000 word samples overlap.

```bash
MATCHER_BENCH_DATA="$long" python3 scripts/perf/native_pair.py \
  "$base" "$candidate" "$out" --pairs 5 --blocks 4 --ms 7 --cpu 0 \
  evidence{,-holdout}/{bank-short,en-long}-{links,mixed,mostly}/{match_ids_into,is_match}
```

Direct unordered delivery moved banking links by +39.9% CPU for IDs
and +29.3% for Boolean queries. Prose moved −14.8% and −10.0%.
Length alone is insufficient to choose the scanner.

### Reuse evidence from buffered windows

Restrict streaming to full, unfiltered DFA scans of at least 4,096
bytes where the ordinary independent start plan is absent. Other
queries keep the previous route. Process 384 bytes in the existing
ordered scanner and deliver them to the actual proof. At 24 outputs
or more (one per 16 bytes, as in the historical density control),
allow direct delivery on the rest. The count includes aliases and
suffixes. Retain one maximum pattern width minus one byte at the cut.
All scan offsets remain relative to the original input.

On development links, ID instructions per document for banking
paragraphs, English paragraphs and English long were 5,110, 9,732
and 95,029. On native pinned links, ID CPU changed by −0.7%, +1.4%
and −32.8%. The reverse-order check gave −2.4%, +1.2% and −30.0%.
On UD prose long it saved 15.7%.

Check for misleading prefixes with two additional inputs.

1. For a diagnostic pair, take the dev long groups above, adding
   exactly 384 bytes at the beginning of every row. Use 23 occurrences
   of `card ` for banking and `it ` for prose, padded with periods on
   the right. Use the same bodies and 24 occurrences for holdout.
   Run links only with 6 pairs at 8 ms. The sparse banking body went
   from −0.2% to +46.5% ID CPU. The busy prose body went from +1.6%
   to −16.3%. This pair isolates the decision boundary. It does not
   estimate the frequency of such headers.
2. Use the Rust sources in the locked dependencies aho-corasick 1.1.5
   for dev and serde_json 1.0.157 for holdout. Sort `src/**/*.rs` by
   path and join each file's whitespace-separated tokens with spaces,
   retaining files of at least 4,096 bytes. Put the same 24 / 23 files
   into both bank.txt and en-long.txt. Repeat the long command on CPU 3.
   On this input a single prefix made prose-dictionary IDs cost 8.9%
   more and Boolean queries 8.0% more. The banking dictionary moved
   +0.7% and +0.6%.

A second version processes the final 384 bytes too if the first
window qualifies. Both windows must qualify for direct delivery.
The middle scan overlaps both cuts. A veto from the trailing window
can finish a proof before the middle is read.

### Selected schedule at 7feeb267

On the development links ID tests, instructions per document moved to
5,110 on banking paragraphs, 9,732 on English paragraphs and 83,000
on long English prose. The comparable baseline was 5,108, 9,730 and
148,301. The two windows can sometimes prove all vetoes early.

The reverse controls below use 6 pairs of 4 blocks at 8 ms on CPU 2,
running the candidate first and taking the reciprocal of the cost
ratio. They use only links and the two methods shown. The second
long-text directory and source code were measured after the original
high-contention screens. An unrelated single-job compilation could
still run on another core. Percentages are CPU / wall changes.

| Documents and dictionary | IDs | Boolean |
|---|---:|---:|
| Long groups, banking | −0.2 / −0.2 | +1.0 / +1.4 |
| Long groups, prose | −13.0 / −13.0 | −10.7 / −10.4 |
| Rust sources, banking | −0.7 / −0.7 | −0.3 / −0.1 |
| Rust sources, prose | +5.3 / +5.4 | +6.6 / +6.8 |

The UD forward check on long English links measured −15.5% CPU for
IDs and −8.8% for Boolean queries. The initial source screen measured
+3.3% / +3.4% CPU with the prose dictionary. The source regression
persists in both orders. Keep this tradeoff visible. No code checks
for a language, corpus, file type or particular vocabulary.

The 24-event banking header diagnostic cost +1.1% ID CPU and +0.7%
Boolean on CPU 3. Repeating the same 384-byte header at the end too
(5 pairs, 4 blocks, 8 ms, CPU 0) cost +32.2% and +33.9%. Two dense
ends can still mispredict a sparse middle. Treat this as a counterexample
to perfect classification. Do not tune another cutoff to this synthetic
case. A future design could reassess delivery using evidence from
successive blocks, provided it avoids extra scans and reduces total cost
on independently sourced documents with changing density.

## Reproduce per-method totals

Use a paired TSV with the baseline first. The last output column gives
the largest share of baseline CPU in that group. Include `links` only for
the isolated mask comparisons, or `links mixed mostly` for all rotations.
This is a descriptive cost estimate. It does not measure significance.

```bash
PYTHONPATH=scripts/perf python3 - "$out" links mixed mostly <<'PY'
from collections import defaultdict
from pathlib import Path
import sys
from native_report import cost_mix, read

cost = {}
samples = read(Path(sys.argv[1]), baselines=cost)
groups = defaultdict(dict)
for cell, pairs in samples.items():
    suite, case, api = cell.split("/")
    if suite not in {"evidence", "evidence-holdout"}:
        raise ValueError(cell)
    family, size, shape = case.split("-", 2)
    if shape in sys.argv[2:]:
        groups[family + "-" + size, api][cell] = pairs
for (docs, api), cells in sorted(groups.items()):
    cpu, wall, _, share = cost_mix(cells, cost, replay=False)
    print(docs, api, len(cells), f"{cpu:+.1%}", f"{wall:+.1%}", f"{share:.1%}")
PY
```

### Two-window measurements

With two windows, the corresponding development ID instruction counts
were 5,110, 9,732 and 83,000. On long English links the original order
measured −31.9% / −32.0% CPU / wall for IDs and −33.6% / −33.7% for
Boolean queries. The reverse order gave −33.7% and −35.8% CPU.
These results apply to the conjunction and veto rotation. Other
rotations take different paths.

The tables below report percent CPU / wall changes per document.
The three rotations are included in each table.

### From adfd6567 to 7feeb267

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" "$out" \
  --pairs 5 --blocks 4 --ms 8 --cpu 2 \
  evidence{,-holdout}/{en-long,en-medium,bank-short,bank-medium,zh-short,zh-medium}-{links,mixed,mostly}/{match_ids_into,is_match,find_all_into}
```

| Documents | is_match | match_ids_into | find_all_into |
|---|---:|---:|---:|
| bank-short | +1.1 / +1.1 | -0.6 / -0.6 | -0.5 / -0.5 |
| zh-short | +0.5 / +0.4 | -0.5 / -0.6 | -0.4 / -0.4 |
| bank-medium | +0.7 / +0.7 | -0.1 / -0.8 | +0.4 / +0.4 |
| zh-medium | -0.0 / +0.0 | -1.3 / -0.5 | -1.3 / -1.1 |
| en-medium | +0.8 / +0.7 | -3.1 / -3.1 | -0.3 / -0.6 |
| en-long | -33.2 / -33.2 | -7.1 / -7.2 | +0.7 / +0.6 |

### From c85ef090 to 7feeb267

Use a temporary export of `c85ef090` and replace only its
`matcher_rs/benches` with that directory from `adfd6567`. The old
revision predates the evidence harness. Compile with the same locked
bench profile. Set `MATCHER_BENCH_DATA` to the absolute path of the
same pinned directory for both programs. Some runs overlapped with
the incremental comparison on another CPU.

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" "$out" \
  --pairs 4 --blocks 4 --ms 6 --cpu 1 \
  evidence{,-holdout}/{bank-short,bank-medium,zh-short,zh-medium,en-medium,en-long}-{links,mixed,mostly}/{is_match,match_ids_into,find_all_into,batch_match_ids,batch_find_all}
```

| Documents | is_match | match_ids_into | find_all_into | batch_match_ids | batch_find_all |
|---|---:|---:|---:|---:|---:|
| bank-short | -20.0 / -19.8 | -25.6 / -25.7 | -38.3 / -38.3 | -35.6 / -35.6 | -41.3 / -41.3 |
| zh-short | -4.6 / -4.6 | -40.4 / -40.3 | -45.5 / -45.5 | -38.6 / -38.6 | -44.4 / -44.4 |
| bank-medium | -15.7 / -15.6 | -26.9 / -26.8 | -36.7 / -36.7 | -35.6 / -35.6 | -35.5 / -35.5 |
| zh-medium | -21.7 / -21.7 | -37.6 / -37.6 | -41.7 / -41.7 | -36.1 / -36.6 | -39.2 / -39.3 |
| en-medium | +1.9 / +2.9 | -18.3 / -17.2 | -42.1 / -42.8 | -16.7 / -17.1 | -36.8 / -36.9 |
| en-long | -59.0 / -59.0 | -37.1 / -37.1 | -39.3 / -39.3 | -37.1 / -37.2 | -40.2 / -40.2 |

### Scalar witnesses after 7feeb267

The aggregate short Chinese Boolean result hid a regression. In the
mixed cell alone, CPU per query rose 36.4% on development and 35.4%
on holdout from c85ef090. The separate raw plan could leave a second
scan for normalized evidence. For a combined index with stable scalar
labels, let the existing single-window scan handle both scopes before
progressive projection starts. The selector uses the existing window
size and dictionary properties. It does not inspect the language.

Use the same native pairs with 5 pairs of 4 blocks at 7 ms per slot.
Select both evidence partitions, the six document families above,
`{links,mixed,mostly,normalized-links}/{is_match,batch_is_match}`.
Each entry below compares just the mixed short Chinese cells, in
development / holdout order. CPU is per document.

| Candidate compared with | Single | Batch |
|---|---:|---:|
| 7feeb267 | −57.2% / −66.2% | −67.8% / −67.7% |
| c85ef090 | −42.4% / −54.8% | −55.1% / −55.9% |
| 7feeb267 on UD, swapped binaries | −59.1% / −63.5% | −61.3% / −64.3% |

On pinned inputs all four incremental comparisons improved in 20 of
20 blocks. Single wall throughput rose 134% / 196%. For the development
single cell, Callgrind Ir per document (five passes less one, divided by
four times 256 documents) moved from 1,353 to 1,696 to 813 across
c85ef090, 7feeb267 and the bounded scan. Proof stayed `54b8256ae841c8e5`.

Removing the length bound raised mixed single CPU by 93% / 104% on
ten-message groups relative to the bounded scan. Replacing zh-short.txt
with zh-long.txt in each partition raised it by 401% / 126%. With only
veto-bearing links those articles instead saved 44% / 32%. Grouping
64 consecutive commands per line gave essentially flat links results.
Keep early exit available on long inputs. The longer all-veto path merits
a separate experiment with more than one dictionary and edit density.

### Can every rule having a veto justify a joined scan at any length?

Compare f93221e0 with gating the length check in joined_proofs on
`group.early_witness`. All-veto rules still need to exclude a late veto
but the exact dictionary may finish the query without projecting any
normalized text. With stable labels the large-input fallback can also
switch to byte scanning, so the short-input result need not transfer.

For a dictionary control, replace COMMANDS in both evidence harnesses
with the following fixed vocabulary and use zh-long.txt as zh-short.txt
in both partitions. Keep the original rotations and transformations.

```text
创建 使用 配置 更新 服务 集群 用户 网络 应用 存储 节点 文件 资源 管理 访问 数据 系统 运行 指定 容器 空间 支持 默认 设置 请求 对象
```

Compare `evidence{,-holdout}/zh-short-{links,mixed}/{is_match,batch_is_match}`
in both orders with five pairs, four blocks and 7 ms. With the original
links rules the joined variant cost 16.9% / 71.6% more single CPU on
development / holdout. Reversing the order gave 18.6% / 69.8% more.
These same articles favored the command dictionary's joined scan above.
Mixed is an unchanged control because some rules can settle early.

A mask can finish the links query before it reaches this selector. To
exercise the fallback directly, keep the same technical dictionary but
replace the two shapes by `a{2,}&b~c` and `a{2,}~b` respectively for
**every** rotation. Counted terms cannot use a presence mask. On whole
holdout articles the first shape rose 42.1% and 46.4% in the two orders
with the unbounded change. Raw rules alone can prove all eight documents.

For a shorter control, join all lines of each partition with single spaces,
then repeatedly take the longest UTF-8 prefix of at most 320 bytes while
at least 320 bytes remain. Use each prefix as a separate zh-short.txt row.
Repeat with the UD and command short files. These are controlled length
experiments. They do not estimate how often applications use such rules.
A complete proof has no progressive early-exit windows. One possible
cutoff is the first byte block (`MIN_EVIDENCE_BYTES`, currently 384).
Keep the two-window cutoff for queries that can settle early.

The first pass used the unrestricted all-veto variant. The reverse pass
compared the **bounded** variant against f93221e0, with the baseline
second. Both choose the same scan for these 318–320 byte chunks. Ranges
below are CPU changes over four cells (both counted shapes and partitions)
for the bounded experiment after inverting the ratios.

| Input chunks | Single | Batch |
|---|---:|---:|
| Technical articles | −47.0% to −24.9% | −48.0% to −24.1% |
| UD sentences | −58.2% to −55.9% | −58.3% to −53.0% |
| Commands | −56.3% to −54.7% | −56.4% to −55.5% |

All twelve single cells improved in the initial screen as well. On the
unchunked technical articles the bounded control measured +0.9% to
+2.7% single and +1.7% to +4.1% batch. The long path is unchanged.
The cost of the extra decision and code placement can matter even on
inputs which do not switch scanners. The broader panel below decided whether to keep the change.

**Decision.** Keep f93221e0's single-window limit. Run the original
unmodified six-family evidence panel on both partitions with links,
mixed and mostly, single and batch Boolean queries. Use CPU 2 (five
pairs at 7 ms) and reverse on CPU 1 (four pairs at 5 ms), four blocks
per pair. With the longer all-veto limit, single CPU rose 1.0% / 1.1%
on short banking, 1.9% / 0.8% on short commands and 2.5% / 0.3% on
English paragraphs. Other single families changed direction. On short
Chinese links the instruction estimate rose from 700 to 707 per query.
The small shifts alone are weak evidence. The original panel gave no
repeatable gain to offset them, and the stronger result required both
a particular rule structure and a narrow input interval. Keep the extra
boundary tests. For future work, measure whether exact rules already
prove the result and whether projecting an edited suffix can be deferred
until that proof fails, without another full scan or an extra preflight.

### Continuing four overflowing rows

Keep the 64 by 24 tile. If four consecutive rows have all filled
their logs and have bytes remaining, resume the four saved DFA states
in parallel. Buffer up to 24 additional accepting ends per row until
one fills or reaches its end. Retain each cursor and its exact byte
offset, then visit each row in order and finish any remaining tail.
A regression panel checked suffix chains, UTF-8 cuts and exact fills.

Compared to the shared-update prototype in [single-view](single-view.md),
both orders of the following 40 cells showed little aggregate benefit.

```bash
cells=(evidence{,-holdout}/{bank-short,zh-short,bank-medium,zh-medium,en-medium}-{links,mixed}/{batch_find_all,batch_match_ids})
```

CPU / wall changes were -0.8% / +1.8% for all positions and +0.6% /
+1.2% for IDs. On held-out documents these were +3.8% / +7.4% and
+1.3% / +2.6%. English paragraphs alone saved 3.5% position CPU but
cost 3.1% more ID CPU. Keep the single saved cursor per overflowing
row. Extra logs and scheduling do not earn their cost on this panel.
