# Early answers on a single literal view

Use 6c76edcc for the baseline and the [paired procedure](shared-alternatives.md)
on development and holdout. Measure three pairs of four blocks in each
binary order. Use 5 ms for single find and 4 ms otherwise. Aggregate
with native_report.swapped_runs and cost_mix(replay=False) for each API.
All pairs below report percentage change in CPU / wall time per input.
These are constructed dictionaries over pinned texts, with no assumed
business traffic distribution. Panels ran on separate vCPUs concurrently.
Wall times include scheduling delays.

The compiler already knows which dictionaries can use one original,
ASCII or scalar-label view for complete answers. Apply that proof to
the first three contracts too. Absence of ASCII spellings settles an
ASCII miss. An unavailable scanner delegates to general evaluation.
On a scalar requiring projection, a witness can keep an earlier success.
An unsettled leftmost result must compare projected ranges and public IDs.
For example, the spellings `fi` and `ffi` can tie on the source scalar `ﬃ`.

```bash
rows=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-{normalized-{direct,direct-256,shared-or-64,shared-or-256,disjoint-or-1024,or-25},raw-only-{or-4,or-25}}/{find,find_any,is_match})
mix=(evidence{,-holdout}/bank-short-{woven,expanded,alternating,mostly-ascii}/{is_match,find,find_any,batch_find,batch_is_match,batch_find_any})
guards=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{links,counted-edges,mixed-boundary}/{is_match,find_any,find})
full=(evidence{,-holdout}/{zh-short,bank-short,zh-medium,en-medium}-normalized-{disjoint-or-1024,shared-or-64,shared-or-256}/{match_ids_into,find_all_into})
```

| Input | find | find_any | is_match |
| --- | ---: | ---: | ---: |
| Chinese short | -9.2/-9.8 | -27.4/-30.3 | -13.5/-15.9 |
| Banking short | -22.6/-25.3 | -26.1/-29.9 | -18.7/-21.4 |
| Chinese medium | -2.4/-4.9 | -14.5/-16.7 | -8.5/-8.9 |
| English medium | -22.5/-25.4 | -29.1/-33.1 | -17.7/-19.5 |
| Rows combined | -15.1/-17.4 | -23.3/-26.5 | -14.3/-16.0 |
| Mixed rows | -18.9/-19.9 | -27.2/-28.1 | -21.1/-22.8 |
| Mixed batch | -19.4/-20.7 | -24.8/-26.9 | -25.0/-25.5 |
| Expression controls | -0.6/-0.9 | +0.7/0.0 | +0.5/+0.2 |

Complete ID and position controls moved -1.5/-1.4 and -1.2/-1.4.
Mostly ASCII batch find cost +2.4/-7.4. The mixed batch uses the
single-query path for fallback rows. The batch DFA is unchanged.

## Where to stop

An initial version used the exhaustive evidence cutoff (384 bytes).
It also checked the plan on every is_match call. Restrict that check
to the Views plan, share normalized pattern selection with general
witnesses and retain the original long-input strategies at 4096 bytes.
Compare these two builds on article fragments using the same command
with 4 ms blocks and a separate data root for each size.

```bash
slices=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-{normalized-direct,normalized-shared-or-256,normalized-disjoint-or-1024,raw-only-or-25}/{is_match,find_any,find})
```

Prepare each temporary MATCHER_BENCH_DATA root from target/bench-data.
Copy both language 1024-word lists. Within dev and holdout, split each
line of en-long.txt and zh-long.txt independently. While at least N
bytes remain, write the longest complete UTF-8 prefix of at most N bytes
as one line and advance by its byte length. Discard each final remainder.

| N | find | find_any | is_match |
| --- | ---: | ---: | ---: |
| 512 | -9.8/-11.4 | -8.3/-8.9 | -4.1/-4.2 |
| 2048 | -9.3/-11.4 | -5.6/-4.9 | -2.8/-1.7 |

Sparse Chinese is_match changed +0.2/+0.8 and -0.4/+0.8 respectively.
The main benefit is on earlier hits. Keep selective starts and the
block scanner available for full articles.

## Controls for leftmost matches

For the four row sources on holdout, use normalized-direct-256,
normalized-shared-or-256 and raw-only-or-25 with each single API.
Subtract one Callgrind pass from five and divide by four times the
row count. All 36 signatures agreed. Instructions fell 8.2–30.4% on
find, 11.1–40.7% on find_any and 4.5–24.0% on is_match.

The Chinese medium total combines improvements on raw and disjoint
rules with regressions on shared and direct normalized queries.
With 10 ms blocks in a separate rerun, normalized direct-256 find
cost +12.0/+3.4 despite instructions falling from 1100 to 1009.
Shared-256 cost +6.3/+6.3 and disjoint-1024 cost -7.8/-7.7.
Test invoking the aligned plan before entering general leftmost
evaluation, where the compiler otherwise reserves space for all views.

## Dispatch leftmost queries before the general scan

Only the packed matcher can have competing rules. The aligned plan
can return directly from find, before entering first_literal. Compare
to the same 6c76edcc baseline on the rows panel.

| Input | find CPU / wall |
| --- | ---: |
| Chinese short | -17.1/-18.4 |
| Banking short | -27.1/-27.6 |
| Chinese medium | -16.1/-16.6 |
| English medium | -26.7/-27.1 |
| Combined | -22.4/-23.0 |

Chinese medium normalized direct-256 now costs -9.9/-9.9 and shared-256
-14.3/-20.2. Against 42abead9 all twelve holdout find checks kept their
signatures and executed 3.0–7.0% fewer simulated instructions. Use the
same three dictionaries on both partitions as controls for find_any,
is_match, match_ids_into and find_all_into. English medium raw-only-or-25
IDs cost 4.9% more CPU. The change does not modify the ID collector.

## Testing the document cutoff

Baseline ea9b2d8b. Compare with the rows selectors above for witnesses
only (4 ms) and the following document selectors (5 ms). Keep the
same process counts and both partitions.

```bash
docs=(evidence{,-holdout}/{zh-long,zh-sparse,en-long}-{normalized-direct,normalized-direct-256,normalized-shared-or-256,normalized-disjoint-or-1024,raw-only-or-25}/{is_match,find_any})
```

For long aligned queries, try direct raw scanning or selective scalar
starts before general evaluation. Simply delegating on a projection
barrier duplicates the selective start search and the prefix scan.
Instead preserve the barrier offset, back up by the longest spelling
length minus one byte, round toward the previous scalar boundary and
project just that suffix. A long suffix still probes its initial 64
bytes before projecting the whole remainder. The word abcf crossing
the expansion in abcﬃ requires all three preceding bytes.

Against ea9b2d8b technical Chinese article CPU fell 11.0% for is_match
and 16.1% for find_any. Sparse Chinese changed +0.3% and -1.4%, English
-1.4% and -4.6%. Relative to 7fecb302 sparse CPU was still +10.0%
and +10.7%. On holdout sparse shared-256, simulated instructions were
0.5% and 0.7% below 7fecb302. Returning to the short panel against
ea9b2d8b, CPU rose 0.7% and 1.6% overall and 3.4% and 4.4% on Chinese
short. Defer this implementation. Test an independent document helper
that keeps tail projection outside the common short path.

## Separate document witnesses

Use the same docs and rows panels above against 823f269b. Move selective
starts, the projection retry with overlap, and the raw document lookup
to a separate helper. Keep the original scalar scan on short inputs.
Use the same binaries for both partitions.

| Panel | is_match CPU / wall | find_any CPU / wall |
| --- | ---: | ---: |
| Chinese technical | -12.1/-16.7 | -17.8/-19.0 |
| Chinese sparse | -9.6/-12.5 | -10.7/-17.3 |
| English documents | +2.0/+5.2 | -2.8/-0.6 |
| All documents | -9.1/-11.8 | -10.8/-16.4 |
| All shorter rows | 0.0/+1.6 | -3.5/-6.6 |
| Chinese short | +0.6/+0.7 | +0.6/0.0 |

Compare directly with 7fecb302 as well. Technical CPU changed by
-6.7% and -12.0%, sparse by -0.9% and -2.6%, English by +3.3% and
-3.7% respectively. English raw-only-or-25 find_any dropped 34.7%
while normalized English document witnesses rose between 1.5% and
5.6%. The folded dictionary has no scalar index to consult.

Callgrind on holdout normalized direct and shared-256 relative to
823f269b kept all 16 signatures. Simulated instructions changed by
less than 0.3% for Chinese short and medium, fell 11.1–17.3% for
technical articles and fell 0.8–2.7% on sparse articles.

### Folded ASCII prefix

For an ASCII-folded dictionary, probe 64 ASCII bytes before doing any
whole-text classification. With a hit the remaining document cannot
invalidate the witness. An initial prototype on a miss checked whether
the entire suffix only required ASCII case changes before resuming at
the last possible overlapping start. Against 823f269b on en-long with
normalized direct and shared-256 this cut CPU 34–39% and holdout
instructions 40–41%. However, an ASCII word crossing byte 64 followed
by a large non-ASCII tail could require classifying the entire document
where the streaming DFA would have stopped at byte 65. Drop this check.
Delegate on a prefix miss to preserve streaming.

Use the docs and rows selectors above. For a separate late-hit control
run the unmodified banking vocabulary against the same English articles.
With 26 words, 15 of 16 articles first match after the prefix.

```bash
late=$(mktemp -d)
for part in dev holdout; do
  mkdir -p "$late/$part"
  ln -s "$PWD/target/bench-data/$part/en-long.txt" "$late/$part/bank.txt"
done
ln -s "$PWD/target/bench-data/en-1024.txt" "$late/en-1024.txt"
bankdocs=(evidence{,-holdout}/bank-short-normalized-{direct,direct-4,direct-16,shared-or-256}/{is_match,find_any,batch_is_match,batch_find_any})
# Set MATCHER_BENCH_DATA="$late" for both orders, 6 ms blocks.
```

Prefix-only fast return against 823f269b put English document CPU at
-31.8% for is_match and -37.3% for find_any. The late control exposed
repeated prefix work. On a miss the general path could probe the same
prefix and then start the full lookup at zero. Banking direct took
+9.9% and +11.6%, shared-256 +17.7% and +17.6%. Returning to the first
prototype brought banking direct to -9.2% and -9.5% and shared-256 to
-10.0% and -12.0%. This motivates testing overlap with the original
streaming decision.

### Keep the document scanner eligible

Choose streaming on the original text. In the streaming case, scan
from the overlap. A trial also sliced the input for block scans. It
saved 7.6–9.6% CPU on banking direct late witnesses and 8.3–11.4%
on shared-256 against 823f269b. But shortening a document near the
block threshold can disable parallel scanning. At 4096 bytes banking
direct was 58–65% slower and four words were 137–206% slower.
At 4128 bytes the increases were 51–61% and 140–156%. At 4160 and
8192 bytes both dictionaries improved. Keep the complete document
for block lookup. This leaves a bounded reread of the initial prefix.

To exercise the transition independently of Unicode edits, replace
every byte outside ASCII letters and space by one space. Truncate
each line at the same byte count. Use 5 ms blocks and both orders.

```bash
cuts=$(mktemp -d)
for n in 4095 4096 4128 4160 8192; do
  for part in dev holdout; do
    mkdir -p "$cuts/$n/$part"
    LC_ALL=C sed 's/[^a-zA-Z ]/ /g' "target/bench-data/$part/en-long.txt" |
      cut -b1-"$n" > "$cuts/$n/$part/bank.txt"
  done
  ln -s "$PWD/target/bench-data/en-1024.txt" "$cuts/$n/en-1024.txt"
done
edge=(evidence{,-holdout}/bank-short-normalized-{direct,direct-4}/{is_match,find_any})
# Set MATCHER_BENCH_DATA="$cuts/$n" for both orders at each size.
```

With this change, 4096 and 4128 byte CPU deltas ranged from -3.6%
to -0.2% in the two banking dictionaries. On unmodified English
documents the corresponding is_match and find_any changes were
-31.9% and -36.6%. Banking late direct changed -1.6% and -1.2%,
shared-256 -5.5% and -4.7%. Shorter rows still show variation.
For example English medium is_match rose 6% while find_any fell
10.1%. The document path cannot run on those shorter rows.

One more compiler proof precedes the document probe. A folded
dictionary can require a non-ASCII scalar in every spelling.
For example, a猫, b狗, c牛 and d羊 support ASCII folding, but no
ASCII-only document can match. Preserve the input planner's
whole-group rejection for that case.

### Final comparison with the required-input filter

Compare adef1fc2 with 823f269b using the same selectors and schedule.
All percentages are CPU / wall changes per input.

| Panel | is_match | find_any |
| --- | ---: | ---: |
| Chinese technical | -10.7/-11.0 | -16.8/-17.9 |
| Chinese sparse | -7.2/-8.7 | -7.7/-8.1 |
| English documents | -31.5/-32.0 | -37.0/-35.6 |
| All documents | -8.8/-10.1 | -10.4/-10.7 |
| Chinese short | +2.0/+2.4 | +0.8/+0.6 |
| Banking short | -0.3/-1.2 | -1.6/-1.9 |
| Chinese medium | -4.8/-4.9 | -5.1/-5.8 |
| English medium | -0.5/+0.2 | -11.2/-11.0 |
| Banking on English documents, direct | -1.5/-7.6 | -1.9/+1.4 |
| Banking on English documents, shared-256 | -2.5/-2.3 | -4.8/-4.3 |

The two banking dictionaries at 4096 and 4128 bytes changed between
-2.8% and -0.2% CPU across both contracts. Holdout Callgrind runs
agreed on all 16 result signatures for direct and shared-256. Simulated
instructions fell 38.2–40.1% on English articles, 10.1–16.5% on
Chinese technical articles, 0.7–2.5% on sparse Chinese, and 1.4–4.4%
on the banking late control. The sparse disjoint-1024 dictionary had
a small native CPU increase (+1.5% is_match and +2.3% find_any).

### Folded witnesses below a full document block

For a single aligned literal view, try searching the original bytes
before classifying the row. Require both ASCII folding and the Stream
plan. The latter proves that every spelling is ASCII, even if the
input is multilingual. A matching run of ASCII bytes survives the
surrounding edits. A miss needs a scan from the first non-ASCII
normalization key with up to one maximum pattern length minus one
byte of overlap, rounded down to a scalar boundary. Keep the existing
document strategy from 4,096 bytes onward. This proof only applies
to witnesses. An earlier projected hit may win a position query.

Compare independently against 33508f17 using both orders, three
worker pairs of four 6 ms blocks, with the [paired procedure](shared-alternatives.md)
and replay disabled. Check both partitions.

```bash
rows=(evidence{,-holdout}/{zh-short,zh-medium,bank-short,en-medium}-normalized-{direct,direct-16,shared-or-256,disjoint-or-1024}/{is_match,find_any,find})
controls=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{direct,direct-16,shared-or-256,disjoint-or-1024}/{is_match,find_any})
```

A plan check showed that all four banking dictionaries and three prose
dictionaries use this path. The 16-term prose dictionary and all
Chinese dictionaries bypass it. All 96 ordinary and 128 additional
selectors agreed on signatures. Pool CPU / wall changes separately
for the eligible dictionaries. All 28 ordinary witness selectors in
this subset improved in both orders.

| Input | Banking is_match | Banking find_any | Prose is_match | Prose find_any |
| --- | ---: | ---: | ---: | ---: |
| Ordinary | -4.74/-4.60 | -3.25/-3.43 | -29.13/-29.38 | -35.69/-35.66 |
| Chinese | -22.07/-21.83 | -20.93/-21.08 | -1.91/-1.95 | -2.77/-2.45 |
| Mixed | -38.01/-37.98 | -37.16/-37.46 | -59.77/-59.83 | -58.31/-58.28 |
| Expanding | -55.08/-55.30 | -54.47/-54.45 | -68.58/-68.60 | -67.94/-67.97 |
| Late | -3.82/-3.78 | -3.64/-2.88 | -3.13/-3.35 | -4.36/-4.21 |

Use separate data roots for controls without changing the dictionaries.
Supply short Chinese rows alone, then joined with banking requests.
For expanding rows prepend “oﬃce ” to full-width banking requests.
For late rows prepend 640 x characters to banking requests. For prose
put 63 twelve-character x words before each sampled word from the
original English documents, taking every 64th word. The prose selector
always groups the resulting text in 64-word rows. A late row can miss.

The bypassed prose direct-16 is_match rose 16.26% / 17.03%, while
find_any changed -0.06% / -0.27%. Chinese short and medium find_any
CPU rose 2.66% and 2.82%. Keep these controls in the combined build.

On holdout, subtract one Callgrind pass from five and divide by four
times the row count. Banking is_match used 11.07–12.69% fewer
instructions and find_any 7.48–8.57% fewer. Eligible prose dictionaries
used about 41% and 34.61–35.21% fewer respectively. The direct-16
prose control changed -3.04% and +0.89%. On the additional controls,
measure direct and disjoint-1024. Across both APIs and vocabularies
the decreases ranged from 51.80% to 74.62% on mixed inputs and
63.32% to 82.25% on expanding rows.

### Combining the witness and mask changes

Start from a0896d88 with the [expression start filter](normalized-starts.md#separating-probes-with-shared-lead-bits).
Add the folded witness and bind its group once before dispatching by
length. Compare to the filter alone with both partitions, three
worker pairs of four 6 ms blocks in both orders. Check the following
four panels, using 512-byte article fragments only for the last.

```bash
english=(evidence{,-holdout}/{bank-short,en-medium}-normalized-{direct,direct-16,shared-or-256,disjoint-or-1024}/{is_match,find_any,find})
paired=(evidence{,-holdout}/{zh-long,en-long,bank-short,zh-short}-{paired-bank,paired-prose}/{is_match,find_any,batch_is_match,batch_find_any})
chinese=(evidence{,-holdout}/{zh-short,zh-medium}-normalized-{links-8,links-16,links,links-32,links-64,direct}/{is_match,find_any,match_ids_into})
fragments=(evidence{,-holdout}/{zh-long,zh-sparse}-normalized-{links-8,links-16,links,links-32,links-64}/{is_match,find_any,match_ids_into})
```

All 244 signatures agreed. All 28 eligible English witness selectors
improved in both orders. Banking is_match and find_any changed
-4.68% / -5.22% and -3.22% / -3.39%. On the three eligible prose
dictionaries they changed -29.31% / -29.32% and -36.57% / -36.65%.
The bypassed direct-16 case changed +2.45% / +2.50% for is_match
and -0.78% / -0.79% for find_any. Chinese short changed -0.62% /
-0.71%, Chinese medium -0.70% / -0.51%, fragments -0.57% / -0.38%.

Repeat against the original 33508f17 worker and a relink of the
same worker with 32 bytes of padding. The latter matches the
combined worker modulo 64 at the alias-aware next_report, the
contiguous scan and the ordered lane scan. All 244 selectors agreed
in each comparison. The following numbers are CPU / wall changes
in percent. Prose excludes the 16-term control.

| Source and contract | Original | Relinked baseline |
| --- | ---: | ---: |
| Prose is_match | -29.66/-29.68 | -30.64/-30.69 |
| Prose find_any | -35.25/-35.46 | -26.15/-26.13 |
| Prose direct-16 is_match | +1.06/+1.05 | -0.77/+0.34 |
| Prose direct-16 find_any | -2.46/-2.39 | +18.57/+18.60 |
| Chinese short normalized | +8.13/+8.08 | +0.16/+0.16 |
| Chinese medium normalized | +11.26/+11.32 | -4.60/-4.60 |
| Technical fragments | -2.94/-3.08 | -10.67/-10.71 |
| Sparse fragments | -49.34/-49.34 | -53.66/-53.80 |
| Paired Chinese articles | -27.23/-27.32 | -29.07/-29.47 |

The baseline relink removes the broad Chinese timing penalty but
introduces a large difference for the bypassed English direct-16
find_any. Matching three inner loops does not control placement of
the callers. Preserve both observations when comparing later builds.

### Isolating the folded retry

Starting from 92236daa, move the first-edit check and overlap scan to
one non-inlined method shared by is_match and find_any. Keep the same
source hit and suffix logic. Check both partitions of zh-short,
zh-medium, bank-short and en-medium on normalized direct, shared OR
256 and disjoint OR 1024 in both orders with three pairs and four
7 ms blocks. All four monitored entry offsets matched modulo 64.

| Input | is_match CPU / wall | find_any CPU / wall |
| --- | ---: | ---: |
| Chinese short | -1.78% / -1.72% | +2.50% / +2.50% |
| Chinese medium | -0.78% / -0.73% | +0.25% / +0.37% |
| Banking short | +0.15% / +0.11% | -2.71% / -2.74% |
| Prose medium | +0.12% / +0.21% | -4.36% / -4.21% |

Chinese short is_match saved three instructions per row on holdout.
Chinese find_any instruction counts changed at most 0.11%. On prose
medium the two APIs diverged, with is_match up 1.52–1.55% and
find_any down 4.09–4.26%. On a first-word hit is_match also used
1.75% more instructions while find_any used about 4.8% fewer. The
split alone does not consistently reduce dispatch work.

### Taking the source hit before checking leftmost order

In a separate trial against 92236daa, run earliest_pattern on the
source for short folded stream dictionaries. Limit the ASCII check
to competing_prefix. Resolve non-ASCII competition by projecting
that prefix. A check ending at the raw hit would be incorrect.
With terms abcde and b, the source abｃde has a raw b but the
normalized abcde starts earlier.

Use the previous four inputs on find with direct, direct-16,
shared OR 256 and disjoint OR 1024. Repeat both orders at 8 ms.
Chinese short and medium cost 6.43% / 6.72% and 6.75% / 7.13%
more CPU / wall, banking short 4.89% / 4.98% more. Prose medium
saved 3.14% / 2.91%. Excluding direct-16, holdout instructions rose
2.19–2.87%, 0.98–1.50% and 5.15–6.74% on the first three inputs
and fell 8.86–13.24% on the fourth.

Fullwidth edits exposed the cost of projecting even when the
existing scalar path can settle the answer early. On the direct
dictionary holdout instructions per row rose from 6,034 to 15,593
on banking short and from 2,208 to 69,939 on prose medium.
Across the three dictionaries these inputs cost 163.72% / 162.86%
and 2204.24% / 2213.53% more CPU / wall. A mixed prefix also
cost 15.89% / 16.58% more. Keep the existing leftmost lookup.

### Batch witnesses after a source miss

Try the folded stream retry in isolation on 92236daa. For short
eligible rows, run the batch DFA first. Revisit a missing row only
if it contains an edit, including the overlap before the first
change. Empty placeholders and long rows retain their original
answers. The default output is false or None, so Some(0) is a hit.
Keep the original checks for ordered and exhaustive queries, ASCII
subsets and other dictionaries.

Run batch_is_match and batch_find_any on the previous four inputs
and four dictionary shapes with both partitions, three pairs of four
7 ms blocks per order. For direct, shared OR 256 and disjoint OR
1024 the banking witnesses saved 8.04% CPU / 8.27% wall and prose
saved 44.16% / 44.06%. All twelve prose selectors improved in both
orders. Holdout instructions dropped by 7.95–9.08% on banking and
39.68–42.18% on prose.

Including direct-16, banking short changed -7.61% / -7.82% and prose
medium -28.69% / -28.58%. Direct-16 on prose alone changed +16.12% /
+16.26%. Chinese short changed +3.84% / +3.69% and medium +1.63% /
+1.65% across the four shapes. On the three Chinese shapes excluding
direct-16, batch_is_match used 0.23–0.73% fewer instructions and
batch_find_any stayed within 0.06%. Retain the bypassed paths as
independent controls.

Over the three English shapes, repeated first-word hits saved
45.59% / 45.72% and mixed prefixes saved 36.60% / 36.56%. The
second pass over the outputs has a cost when all rows miss. ASCII
misses rose 3.14% / 2.80%, with direct instructions up 1.06–5.40%.
Late hits changed -0.65% / -0.69% and fullwidth edits changed
-5.18% / -5.33%. Swapping prose rows into the banking vocabulary
cost 7.43% / 7.65%, while banking rows with the prose vocabulary
saved 48.42% / 48.75%. Check both early hits and misses in the
combined build.

### Looking up the stream DFA only on an edit

Keep the same four dictionaries, both partitions, both orders and
7 ms blocks as for the isolated retry. Check the compiled Stream
plan and folded flag first. Retrieve the DFA only after the source
misses and folded_parts reports an actual edit. The compiler
requires a DFA for that plan.

Against 92236daa all 24 holdout instruction comparisons for direct,
shared OR 256 and disjoint OR 1024 fell. For prose medium the
reduction was 1.82–1.90% on is_match and 8.56–8.78% on find_any.
For banking short it was 1.21–1.27% and 5.80–6.02%. Chinese short
and medium used about one to two fewer instructions per query.

Including direct-16, banking short CPU / wall changed -1.05% /
-1.90% and -2.79% / -3.06% respectively. Prose medium changed
-0.62% / -0.39% and -3.12% / -3.14%. Across the two APIs,
first-word hits, ASCII misses, mixed prefixes and fullwidth edits
changed -3.52% / -3.58%, -1.31% / -1.28%, -1.43% / -1.42% and
+0.19% / +0.20%.

Do not ship this build in isolation. The scalar report loop moved
from offset 32 to 0 modulo 64. Chinese short CPU rose 13.60% and
14.97%, medium 20.17% and 22.04%. Even find, outside the change,
rose 4.81% and 15.54% on short and medium inputs. Recheck natural
placement when sharing this helper with the batch API.
