# Reusing the three positive lanes

Control is 1aebe86a. Use the same locked bench profile and the checks
from [source-proof.md](source-proof.md). Keep the two partitions and
the workloads separate. In the mixed set, one in four rules requires a
second occurrence. That makes a useful stress test of plan admission.
Nothing in these results estimates how common those rules are in
production. The links and mostly sets have no counters.

```bash
for mode in ids bool; do
  if test "$mode" = ids; then
    shapes="mixed links"
    apis="match_ids_into batch_match_ids"
  else
    shapes="mixed mostly"
    apis="is_match batch_is_match"
  fi
  cells=()
  for split in evidence evidence-holdout; do
    for doc in bank-short bank-medium zh-short zh-medium en-medium en-long zh-long; do
      for shape in $shapes; do
        for api in $apis; do
          cells+=("$split/$doc-$shape/$api")
        done
      done
    done
  done
  python3 scripts/perf/native_pair.py "$before" "$after" "$out-$mode.tsv" \
    --pairs 5 --blocks 4 --ms 7 --cpu "$cpu" "${cells[@]}"
done
```

Repeat with reversed binaries and a different output prefix. Invert
the second cost ratio. Each run checks units and the result digest.
For single-query Callgrind use the five minus one pass procedure from
source-proof.md. These figures measure work and native costs separately.

## Competing implementations

- Caching the first nominated rule in query scratch changed short banking
  witness instructions from 1,241 to 1,246 per document. An extra
  per-fact direct rule reduced work by about 2.4%. Storing an optional
  rule index on each evidence entry reached 1,170 but doubled entry
  width on x86-64. Reusing the existing flag reached 1,175. On its own
  this saved 3.2 / 8.4% CPU on development and 14.0 / 6.9% on holdout.
  Other witness changes were smaller or inconsistent.
- The folded single-query prototype alone saved 25–30% CPU on banking
  messages and 55–58% on English paragraphs. It left counted batches
  on ordinary evidence and added work to Chinese short queries. Using
  the stable-label scanner recovered the latter cost.
- Dispatching between counted and ordinary updates inside each batch
  hit regressed holdout English links by 16% averaged across orders.
  This case contains no counts. Keep it as an explicit control.
- Choosing once per tile avoids that extra decision per occurrence.
  A second experiment also added one unconditional bitwise update
  to every ordinary mask scan. This extended counted scans to long
  stable inputs, but on the uncounted mostly set it raised short
  banking instructions from 2,264 to 2,362 and English paragraph
  instructions from 13,744 to 14,182. With the normalized-links
  control, banking CPU rose 8–10% in both orders and partitions.
  The selected version shares one counted visitor between scalar labels
  and buffered IDs and leaves the ordinary mask update unchanged.
  Before a long counted scan it checks for relevant edits so a retry
  does not pay for an entire provisional scan.

## Work per document

Development mixed IDs on Callgrind 3.24, rounded to whole instructions.
Check the negative control by substituting mostly for mixed. In that
control each change was below 0.02% in absolute value.

| Document | Before | After |
|---|---:|---:|
| Banking message | 1,923 | 1,315 |
| Five banking messages | 6,988 | 5,208 |
| Chinese command | 826 | 552 |
| Ten Chinese commands | 4,714 | 3,633 |
| English paragraph | 18,863 | 10,017 |
| English long | 204,874 | 185,518 |
| Chinese long | 122,931 | 112,900 |

The dense replay test places a single occurrence across byte 8192
before a suffix that fills the lane buffer. A false second delivery
changes the result. Separate tests cover true overlaps, suffix outputs,
case aliases, late vetoes, source edits and multiple row refills.

## Transfer across document types

Use 1aebe86a for both inputs. Set MATCHER_BENCH_DATA to a new directory.
Place the result of Python
`textwrap.wrap(" ".join(design.split()), 4096, break_long_words=False, break_on_hyphens=False)`
for DESIGN.md in dev/en-long.txt, one line per chunk. In holdout/en-long.txt
place one line per Rust file recursively under matcher_rs/src, in path order.
Collapse whitespace in each file with split and join before requiring
at least 4,096 UTF-8 bytes. This gives 16 design chunks and 49 source
files. Use en-medium and en-long with the unchanged mixed dictionary,
both ID contracts and both binary orders on CPU 4.

| Input | Single CPU change, forward / reverse |
|---|---:|
| Design, 64 words | −37.4 / −36.9% |
| Source, 64 words | −22.6 / −25.5% |
| Design, full chunks | −11.0 / −9.8% |
| Source, full files | −4.7 / −4.8% |

These inputs test sensitivity to vocabulary overlap and punctuation.
They do not establish production traffic weights or independent
validation of the dictionary choices.

## Native holdout

Percent change in CPU per row, forward / reverse, relative to 1aebe86a.
Negative values mean less work in CPU time. IDs used CPUs 2 and 3,
Boolean used 3 and 2. On the shared machine the orders sometimes
differ, particularly in wall throughput. The independent work counts
above make the large changes easier to interpret.

| Mixed rules | Single IDs | Batch IDs |
|---|---:|---:|
| Banking message | −32.4 / −34.9 | −23.7 / −24.1 |
| Five banking messages | −29.9 / −31.1 | −25.1 / −23.8 |
| Chinese command | −37.6 / −40.8 | −32.8 / −35.0 |
| Ten Chinese commands | −28.0 / −27.4 | −26.4 / −25.8 |
| English paragraph | −56.5 / −56.7 | −64.1 / −58.3 |
| English long | −8.4 / −10.6 | −10.7 / −11.1 |
| Chinese long | −7.2 / −7.6 | −8.8 / −8.6 |

Across 28 mixed ID cells (both partitions and APIs), average the
two oriented changes per cell, then take the median. CPU decreased
27.3% and wall throughput rose 38.6%. For links the median changes
were +0.13% CPU and +0.51% wall throughput. The highest two-order
average increase for links was 3.45% on short Chinese batch IDs.

As a separate cost check multiply each reported CPU ns/unit by its
units per pass, sum over the two partitions and seven document types,
then compare the two totals for each API and binary order. With one
pass per fixture the mixed reductions were 36.8 / 38.3% single and
44.6 / 49.3% batch. Links changed −1.5 / +0.3% single and +1.6 / +0.1%
batch. This weighting gives expensive paragraphs more influence.

Recheck zh-short, bank-short and en-medium with links and normalized-links
on CPU 4 using six pairs in each order. On holdout the Chinese links
batch changed −0.2 / −0.9%, English paragraph links batch −0.4 / +3.9%,
and normalized banking single +1.0 / +0.2%. These do not reproduce the
earlier consistent penalties. Small CPU changes remain uncertain.

For Boolean queries the median mixed CPU change was only −0.57%.
Banking single on development changed −3.1 / −2.7% and on holdout
−5.5 / −7.9%. Repeating bank-short-mixed on CPU 2 with eight pairs
of four blocks at 18 ms produced −7.5 / −4.3% and −5.8 / −21.1%.
The final reverse sample had 10% reported MAD. Use the 1,241 to 1,175
instruction reduction as evidence of less work. The reason for the
previous binary's timing shift remains unresolved.

The next admission question is how much a single counted condition
costs among otherwise ordinary rules, including in large dictionaries
that cannot use a single mask. Separate threshold frequency from
document density before extending the representation.
