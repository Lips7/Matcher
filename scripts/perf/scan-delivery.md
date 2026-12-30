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
