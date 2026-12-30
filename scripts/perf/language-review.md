# Rechecking archived decisions on Chinese and English

Use single queries first. Report short texts, ordinary paragraphs and long
documents separately. Language is a workload dimension. A sparse dictionary
can lose on any language, so include both high and low hit rates. Preserve
the same correctness requirements for every script.

## Archived measurements

The numbers below are CPU cost changes in percent, single / batch.
Negative means less time. These are historical fixture mixes, with no
claim about production language shares.

| Trial | All Chinese and English | Excluding English case templates | Case templates alone |
|---|---:|---:|---:|
| adaptive11 | −8.00 / −7.76 | +0.85 / −0.08 | −18.64 / −19.14 |
| links15 | −1.62 / −1.25 | −1.66 / −1.64 | −1.56 / −0.66 |

To reproduce, take the 180 selectors per mode starting with
`external/en-` or `external/zh-` in
`5a5f5d43:validation/costs/weights.tsv`. For each panel read only its
assigned cells from `<panel>-<trial>.tsv` in
`989173b5:validation/choice/runs` or `76ba9be6:validation/heads/runs`.
A cell may also appear in a different panel. Verify CPU, units and proof.
Use `native_report.read` and `cost_mix(replay=False)` with frozen per-pass
cost equal to ns times units. The 36 case selectors contain `-case`.

- The adaptive state log cost +9.89 / +9.14 on sparse French, German and
  Spanish book dictionaries (round 11, `validation/density/strata.txt`).
  Short blocks could enter the dense log without observing any hits.
- Packing pattern, width and suffix link together in links15 raised a
  similar concern. Sixteen sparse Boolean controls rose +15.57 / +11.16
  despite bypassing the table (round 15, `validation/analysis/after/README.md`).
  Attribution to the table is weak.
- The dispatch24 preflight decision used only Arabic, Hebrew, Hindi and
  Russian. Both orders regressed by 3–4% on average, with no measurement
  of Chinese or English in `41c490fe:research/certify/cases.tsv`.
- Regressions did not automatically veto changes. Round 11 adopted
  views11 despite two Japanese runs above +7%. The horizon prefix trials
  also lost on English or medium inputs. See `989173b5:validation/README.md`
  and `d43214a7:validation/{architect/REVIEW,critical/END}.md`.

## Fresh trials against 14aadda7

Each candidate ran alone. Use the archived adaptive11 and links15 patches in
`validation/analysis`, adapting the latter to the current dictionary
constructor and projected evidence callback. Apply dispatch24 from
`research/dispatch/dispatch24-all.patch` separately.

Use `native_pair.py` with 3 pairs, 4 blocks and 5 ms per slot on
`evidence{,-holdout}/{bank-medium,zh-medium,en-medium,en-long}-{mixed,links,mostly}`.
The table combines single `match_ids_into` and `find_all_into` by baseline
per-document CPU cost. The second number swaps binary order and uses
4 pairs of 4 blocks at 7 ms on a second pinned CPU. Orient both results
as candidate relative to baseline, using the first run's baseline weights.

| Trial | English banking | Chinese paragraph | English prose | English long |
|---|---:|---:|---:|---:|
| adaptive11 | +13.01 / +14.94 | +18.57 / +19.67 | −10.43 / −8.46 | −6.45 / −1.14 |
| adaptive11 with observed density only | −1.57 / −2.50 | +0.54 / +0.23 | +0.22 / +1.70 | −2.69 / −2.20 |
| links15 | −1.99 / −0.58 | −1.50 / 0.00 | +1.41 / +2.08 | −1.11 / +0.48 |

The density variant calls `buffered_ends` first at every length. Only a
full lane or an average of at least one accepting end per 16 bytes can
then select the dense log. It eliminates the large paragraph losses.
The strongest remaining signal was `en-long-links/is_match` (conjunctions
with vetoes), about 32% lower CPU in both orders. The development fixture
fell from 244,804 to 150,349 instructions per document. Long mixed and
mostly-direct Boolean queries did not share that gain. Keep the existing
scanner until the extra state buffer and SIMD paths pay off more broadly.

On an additional sparse English check, the banking dictionary searched
groups of five sentences from UD English GUM and EWT test sets (r2.17,
256 distinct sentences per partition after skipping the first 256).
Adaptive11 cost +19.57%, links15 −1.02%. On the pinned Chinese mixed
paragraph fixture, Callgrind instructions per document for `find_all_into`
went from 6,154 to 6,676 and 6,140 respectively. On long English mixed
prose they went from 208,826 to 190,131 and 203,018. Instruction counts
alone would overstate the benefit of both trials.

The dispatch24 preflight also ran on both evidence partitions with
`{zh-short,zh-medium,en-medium}-{mixed,links,mostly,normalized-links}`,
3 pairs of 4 blocks at 6 ms. Complete single queries cost +1.05%,
+1.60% and +2.47% respectively. For six Chinese `find_all_into` samples
(short mixed and links, medium mixed, links, mostly and normalized-links),
instructions moved by at most 0.1 per document. Synthetic Han compound
dictionaries with 32 and 2,048 rules changed by two and zero instructions
respectively. These paths give no evidence of work removed. They cannot
establish a penalty on inputs that actually switch scanners.

## Cumulative query check from 17022220 to 0e128e94

Use the same profile build and pinned datasets described in DESIGN.md for
both revisions. With `base` and `candidate` pointing to the two binaries,
the full 240-cell panel is reproducible in Bash.

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" total.tsv \
  --pairs 3 --blocks 4 --ms 6 --cpu 3 \
  evidence{,-holdout}/{zh-short,zh-medium,bank-short,bank-medium,en-medium,en-long}-{mixed,links,mostly,normalized-links,normalized-mostly}/{is_match,match_ids_into,find_all_into,batch_match_ids}
```

Read the TSV with `native_report.read` and retain its measured baselines.
For each row and method, apply `cost_mix(replay=False)` to both partitions
together. The aggregate assigns one document to each fixture. Long texts
therefore have more influence than short ones. Values are CPU / wall time
changes in percent. Other compiler and test jobs ran concurrently during
part of this panel.

| Documents | is_match | match_ids_into | find_all_into | batch_match_ids |
|---|---:|---:|---:|---:|
| All | −1.3 / −1.1 | −6.4 / −6.9 | +1.5 / +0.7 | −5.0 / −4.9 |
| Chinese short | −0.3 / +7.4 | −16.3 / −17.0 | −1.0 / −0.8 | −13.4 / −18.4 |
| Chinese paragraph | −3.7 / −2.7 | −13.6 / −13.9 | −0.5 / +1.2 | −12.9 / −12.7 |
| Banking short | −0.2 / −0.2 | −5.5 / −6.0 | −0.3 / −0.3 | −0.6 / −0.6 |
| Banking paragraph | −0.4 / −0.5 | −8.8 / −9.0 | −2.9 / −2.8 | −2.1 / −2.1 |
| English paragraph | −0.6 / −1.2 | −12.2 / −12.2 | +0.3 / +0.2 | +0.7 / +0.8 |
| English long | −1.3 / −1.3 | −5.6 / −6.1 | +1.9 / +1.0 | −5.4 / −5.1 |

A second run reversed the binaries on CPU 2 with 5 pairs, 4 blocks and
8 ms on both partitions of en-long-{mostly,normalized-links},
en-medium-{links,mixed} and zh-medium-normalized-{links,mostly}.
The earlier +4.7% on en-long-normalized-links positions changed direction.
The +8.1% on en-medium-mixed IDs also disappeared. In contrast, English
medium links and mixed positions were about 5–6% slower in this run.
Callgrind reported identical development instructions for both versions
(18,671 and 20,862 per document respectively). Native attribution remains
open. For Chinese medium normalized links and mostly, the old witnesses
again cost more than the new ones (+11.3% and +8.5%).

The strongest gain came from checking rule scope once per spelling
instead of visiting each subscriber in joined ID queries. See the commit
messages for 67aaaafa, faab3a0a and 0e128e94 for independent controls and
rejected variants. A stress input with width-changing edits in nearly
every paragraph made retries cost 7–15% on two ID fixtures. Retain this
as a fallback check. Prioritize workloads where the single-query scope
masks helped but the batch evaluator still delivers individual facts.

## Two additional archived controls

Apply the same frozen panel assignments and cost weighting as above to
`5d90696c:validation/automata/runs` and `5a5f5d43:validation/matrix/runs`.
These results describe the archived binaries. Both experiments have
counterexamples inside the Chinese and English panels.

- columns12 lowered CPU by 3.45% single and 1.25% batch. Removing the
  case templates gives −0.11% and +0.60%. English long exceptions
  `find_all` alone rose 15.71%.
- nominee24 cached the result and remaining condition at the nominating
  fact. Position calls fell 3.04% single and 3.80% batch but ID calls
  rose 1.34% and 1.31%. Chinese short head2048 `match_ids_into` rose
  17.93%. The broader `validation/analysis/nominee-strata.txt` in the
  same snapshot also shows a penalty for shared conditions. A future
  position-only trial should preserve the ID subscriber layout.

## Sharing proof across result contracts

Use `ebbe78d1` as the starting point and `ab89d34a` to isolate the
interleaved ID change. Build each checkout with the same locked bench
profile and retain its `profile` executable. The cumulative comparison
uses the following Bash expansion, with paths to those binaries and
an unused TSV path.

```bash
python3 scripts/perf/native_pair.py "$base" "$candidate" "$out" \
  --pairs 5 --blocks 4 --ms 8 --cpu 1 \
  evidence{,-holdout}/{bank-short,bank-medium,en-medium,en-long,zh-short,zh-medium}-links/{is_match,batch_is_match,match_ids_into,batch_match_ids,find_all_into}
```

The word lists and rotations are fixed in `matcher_rs/benches/suite/evidence.rs`.
Every rule in this panel has a veto. A separate exact dictionary alone
already proves a witness in 314 of 387 English paragraphs, but in none
of the 16 long documents. Unconditionally sharing the complete mask
raised paragraph witness CPU by 23.5% despite saving 28–80% elsewhere.
Remembering complete spellings cut that penalty to 7.4%. Testing all
four lanes for outstanding raw subscriptions instead raised batch costs
by 3–4% on both banking and prose paragraphs.

For a transfer check set `MATCHER_BENCH_DATA` to a copy of the corpus
directory. Replace `en-long.txt` with the first and second halves of the
whitespace-separated words in `ab89d34a:DESIGN.md`, one space-joined
line per partition, assigning the middle word to holdout for odd counts.
Replace newlines in `data/corpus/kubernetes-zh-cn.txt` with spaces,
split after each 。 and trim and discard empty pieces. Use the first
and last 256 pieces as the two `zh-short.txt` files, one per line.
The English halves each contain a normalization edit. After using this
check to refine the plan, treat it as a regression fixture.

### Independent document check

After freezing the candidate, use the Universal Dependencies r2.17 test
splits from `https://raw.githubusercontent.com/UniversalDependencies/UD_<treebank>/r2.17/<prefix>-ud-test.conllu`.
Use every `# text = ` line in file order. Write one Chinese sentence per
line in `zh-short.txt`. Split English sentences on whitespace and join
each 1,536 consecutive words with spaces, including a final partial
group, one line per group in `en-long.txt`. Keep the bank files unchanged.

| Partition | English treebank and prefix | Chinese treebank and prefix |
|---|---|---|
| dev | English-LinES / en_lines | Chinese-GSD / zh_gsd |
| holdout | English-ParTUT / en_partut | Chinese-PUD / zh_pud |

Run the same comparison with 4 pairs, 4 blocks, 7 ms and CPU 3. Exclude
banking and positions. These are CPU cost changes from `ebbe78d1` with
`native_report.cost_mix(replay=False)` within each row. The documents
are independent of tuning. The dictionaries are the same, including
the simplified Chinese command vocabulary on traditional Chinese text.
A sparse result does not establish throughput on dense dictionaries.

| Documents | Single witness | Single IDs | Batch witness | Batch IDs |
|---|---:|---:|---:|---:|
| Chinese sentences | −68.5% | −1.9% | −68.7% | +0.5% |
| Chinese paragraphs | −58.8% | −0.9% | −58.3% | −1.4% |
| English paragraphs | +1.8% | −10.3% | −2.9% | −50.5% |
| English long | −11.6% | −19.1% | −8.1% | −18.2% |

### Cumulative pinned results

The 60-cell run above compares `ebbe78d1` to `9de2a633`. Each entry is
percent change in CPU / wall time per document. Negative means lower cost.
These results are specific to the linked conditions. Positions use
`find_all_into`. The two witness columns use `is_match` and `batch_is_match`.

| Documents | Single witness | Single IDs | Batch witness | Batch IDs | Positions |
|---|---:|---:|---:|---:|---:|
| Banking short | −32.3 / −32.4 | −0.5 / −1.7 | −34.3 / −35.2 | −27.9 / −28.2 | +1.4 / +1.6 |
| Banking paragraphs | −26.9 / −26.8 | −1.2 / −1.2 | −25.2 / −25.1 | −22.0 / −22.0 | +2.9 / +2.9 |
| Chinese short | −76.0 / −76.0 | −4.4 / −4.2 | −76.5 / −76.5 | −6.3 / −6.3 | −0.5 / −0.5 |
| Chinese paragraphs | −56.1 / −56.1 | −1.2 / −1.3 | −56.6 / −56.7 | 0.0 / 0.0 | +2.2 / +2.3 |
| English paragraphs | −0.4 / −0.3 | −10.1 / −10.1 | +1.2 / +1.2 | −57.1 / −57.2 | −4.0 / −3.9 |
| English long | −39.3 / −39.4 | −14.4 / −13.8 | −39.8 / −39.4 | −13.7 / −13.7 | −0.6 / −0.6 |

Reversing the binaries on CPU 2 with the same timing settings across
medium links, mostly and mixed positions gave approximately +1.4%,
+0.5% and −2.0% candidate CPU for banking, Chinese and English links.
Callgrind reported identical development instructions per document in
both binaries (7,821, 6,433 and 18,671). The small native difference
remains unexplained. No additional position work was observed.

Next test storing a remaining condition for binary position candidates while
leaving ID lookup unchanged. Require a win across different vocabularies
and levels of subscriber sharing before adopting another table.

## Second archive audit

Reweight performance only. Keep proof equality, source ranges, guards
and occurrence counts mandatory for every script. In particular S2 in
`archive/matcher-horizon:validation/scope-log/README.md` missed German matches. That experiment cannot
be recovered by changing benchmark weights.

### State logging

In `989173b5:validation/README.md`, stream11 wrote a state for each byte
and found accepting states in a second pass. On sparse French, German
and Spanish books its single / batch CPU cost rose 12.70 / 13.10%.
Combined11 included the adopted views11 change. Compare the two against
the same baseline to isolate what the state log adds.

Using the frozen Chinese and English weights above on the same revision
of the archive, read stream11 from `validation/{wider,exposure}/runs`,
views11 from `validation/{probe,exposure}/runs`, and combined11 from
`validation/scanner/runs`. Select only panels with measurements. Combined
lacks fresh-eval, fresh-batch and rules-batch. Values are percent CPU
changes relative to 32351e04, with single / batch shown together.

| Trial | All | Without case templates | Case templates |
|---|---:|---:|---:|
| stream11 | −7.60 / −6.57 | +3.83 / +1.27 | −21.32 / −18.17 |
| views11 | −4.81 / −3.54 | −5.86 / −4.64 | −3.54 / −1.92 |
| combined11, 156 / 108 cells | −12.35 / −12.19 | −1.61 / +1.16 | −23.01 / −21.78 |

On the combined11 subset excluding templates, views11 alone achieved
−5.18 / −0.12%. The English templates drive the ranking reversal.

Apply `989173b5:validation/analysis/stream11.patch` to the shared position
visitor revision `0f3de640` described in [positions.md](positions.md). Run this once
on the pinned split and once on the UD split described there, with CPU 3
for the second run. Both runs check the same result digests within pairs.

```bash
python3 scripts/perf/native_pair.py "$visitor" "$stream" "$out" \
  --pairs 4 --blocks 4 --ms 6 --cpu 2 \
  evidence{,-holdout}/{bank-medium,zh-medium,en-medium,en-long}-{mixed,links,mostly}/{is_match,match_ids_into,find_all_into,batch_find_all}
```

| Documents | Single positions, pinned / UD | Batch positions, pinned / UD | Single IDs, pinned / UD |
|---|---:|---:|---:|
| Banking paragraphs | +12.0 / +19.3 | +11.7 / +15.8 | +16.8 / +30.5 |
| Chinese paragraphs | +8.6 / +33.7 | +9.8 / +34.8 | +12.4 / +25.7 |
| English paragraphs | −8.7 / −13.4 | −7.0 / −7.3 | −8.1 / −20.2 |
| English long | −12.2 / −7.8 | −11.4 / −8.3 | −5.5 / −10.0 |

The banking dictionary stays fixed on UD English sentences. Even within
English, unconditional dense logging trades prose gains for sparse losses.
The same issue applies to interleaved batch results. Use the observed
density results above when considering any future crossover policy.

### Other candidates with language-sensitive decisions

- `72148d77:validation/probes/README.md` reports two prefix projections.
  BMI2 version 8 and portable version 9 saved 13.74% and 11.21% single
  CPU in development. On eight further languages the savings shrank to
  3.28% and 0.32%. Construction rose 20.05% and 22.56%. Neither accepts
  an ASCII-leading key. I ported `validation/probes/9.patch` by retaining
  the extra quads module declaration. A constructor counter immediately
  after successful admission stayed at zero for `corpus-dev/zh-short-literal-{128,4096}`,
  `corpus-dev/zh-long-literal-{1024,4096}` and `varied/han-literal-2048`.
  The existing prefix index has first choice. No timing claim for either
  projection follows from these controls. Version 8 remains untested here.
- `908977da:validation/main/results/vocab-route-signal.txt` reports
  9.08% lower CPU on 18 Arabic, Greek, Hebrew and Russian position
  cells with some sparse paragraphs up 17–26%. The auxiliary byte DFA
  requires exclusively two-byte initial scalars. Ordinary ASCII and
  three-byte Han initials cannot enter this selector.
- `d8e48f74:validation/unstable/README.md` measured merged and compact
  dictionaries on Greek and Russian. The adopted third index had the
  best overall single CPU (−26.70%) and witness CPU (−1.56%). Compact
  saved 42.53% on builds but increased witness CPU by 12.96%. Retain
  the separate early witness route for reused dictionaries.
- Portuguese prompted a mask14 investigation. The independent Vim
  English help repeats in `c4191998:validation/replay/extra.txt` also
  rose over 90%. Similarly, `archive/matcher-ongoing-01:validation/diagnosis/diagnosis.md` records
  handoff-trial gains on Korean and Japanese alongside a 9.50% Chinese
  loss. Neither rejection depends solely on secondary languages.

## Force the archived projections to compete with the current prefix index

The zero admissions above leave a question open. Can either archived
index displace today's first choice? In separate exports of f2b8dee6
apply `72148d77:validation/probes/{8,9}.patch` individually. Keep the quads
module in search/mod.rs, place the new Probes constructor immediately
before PrefixIndex in compiler/plain.rs and print the word count on
successful construction. Keep the original eligibility, collision and
capacity checks. Build each bench with a separate target directory and
verify admission on the final executable. Use 7feeb267 as the control
(the change to f2b8dee6 was documentation only).

Run native_pair.py on CPUs 2 and 1 in opposite binary orders. Use
`corpus-{dev,holdout}/zh-{short-literal-128,short-literal-4096,long-literal-1024,long-literal-4096}`
and `varied/han-literal-2048` crossed with `is_match`, `match_ids_into`
and `find_all_into`. Use four blocks per pair, five pairs at 7 ms for
BMI2 and four at 5 ms for portable. Invert the second CPU ratio so each
pair of figures is forward / reversed candidate cost relative to current.
These are native screens on a shared VM. Each cell validates its digest.

BMI2 admitted all five dictionaries. All 24 corpus comparisons increased
CPU in both orders. Development short Boolean CPU rose 34.4% / 40.7%
at 128 keys and 77.8% / 77.7% at 4,096 keys. Even the smaller increases
on long 1,024-key ID scans were positive in both partitions. The varied
dictionary saved 4.7% / 2.9% on IDs and 4.3% / 5.0% on positions but
raised Boolean CPU 6.6% / 9.4%.

The portable version admitted the 128, 1,024 and 2,048-key sets. The
4,096-key controls fell back to PrefixIndex and give no evidence for
the projection. On development, short Boolean CPU rose 55.9% / 52.6%
and long Boolean CPU rose 66.1% / 74.2%. The other two APIs increased
in both partitions and orders too. Keep the existing prefix index.
The archived gains preceded changes in its competitor. Today's decision
holds on Chinese inputs alone, even if build cost has zero weight.

See [the scalar witness follow-up](scan-delivery.md#scalar-witnesses-after-7feeb267)
for a case where reconsidering a separate early witness plan did pay off.

## Distinguishing rejected variants from shipped mechanisms

Three more archive leads mention losses on secondary languages. Each
has a production successor. Check ancestry with
`git merge-base --is-ancestor <commit> 1aebe86a`.

- `archive/matcher-horizon:validation/critical/REVIEW.md` reports slower
  French and German witnesses under S1. The decision to count targets
  after fact sharing shipped in 3b78ea2e. The corrected non-ASCII key
  check for folded scans followed in 102a6ccf. Do not reapply the
  earlier S2 patch. Its German failure involved missing matches.
- `archive/matcher-ongoing-06:validation/analysis/miss-holdout.md`
  separates Guard6 from Stack6. On the exposed Boolean calls the former
  increased single / batch CPU 6.25 / 5.24%, concentrated on two-byte
  dictionaries. Stack6 reduced it 7.81 / 8.07%. The root reset on
  absent labels shipped in 9b9fdadf.
- `archive/matcher-ongoing-08:validation/analysis/edge-review.md`
  identifies two low-frequency Arabic and Hebrew dictionaries with
  higher geometric CPU and lower cost-weighted CPU. The shared
  boundary table shipped in 2b1cf62e. Its guard checks remain necessary
  even when a query can settle on the first eligible occurrence.

The [counted mask experiments](counts.md) revisit delivery after fact
sharing. Evaluate multiplicity and raw spelling separately from the
number of languages in a panel.

## Batch output handling

The scanner drain in
`6c0156f0:validation/experiments/scan/README.md` moved result delivery
out of the scan loop. On 512 dense rows it reduced Boolean and arbitrary-ID
CPU by 43.59% and 37.21%. On eight **English** documents arbitrary-ID CPU
rose 8.05% and 12.48% at 16,384 and 32,768 rules. All 15 paired blocks
agreed at each size. Dense find and balanced find_all cost 13.07% and
17.84% more. Lowering the priority of other languages does not remove
these losses. Keep the result contracts separate when evaluating batch
changes. The [packed proof path](fanout.md) reduces ID evidence after a
row is delivered and leaves range delivery alone.

## Mixed dictionary folding

The 52 distinct terms in the bilingual fixture combine Chinese commands
and English banking words. A term containing no ASCII letter prevents
the entire dictionary from using ASCII folding. Check both partitions
with all eight document groups and the bilingual dictionary, using
is_match, find, match_ids_into, find_all_into, batch_match_ids and
batch_find_all. Use swapped binaries, three process pairs, four blocks
and four milliseconds per block. Results below are CPU cost changes
against 3e075d75, with independent signature checks for all 96 cells.

* Removing the per-term ASCII requirement and counting only alphabetic
  ASCII starts cut bank-short cost by 23–53%. However this displaced
  the scalar normalization index. Chinese long is_match cost rose
  1310% and find rose 1081%. Chinese short queries also regressed.
* Restricting admission to a single normalized literal dictionary with
  at least four distinct ASCII letter starts and retaining normalized
  labels recovered most of the loss. Bank-short still saved 22–52%.
  Long Chinese find_all_into and match_ids_into saved 38% and 31%.
  However Chinese long is_match cost 16% more, find cost 12% more
  and medium Chinese match_ids_into cost 13% more.

Keep the existing admission criteria pending an alternative that can
reuse scalar labels without penalizing common non-ASCII queries.
These tests use a mixed dictionary. They do not establish performance
on code-switched documents.

A follow-up paired against f9b578dc kept the scalar labels and
excluded scalar-preferred rows from the interleaved batch DFA.
With three milliseconds per block the bank-short batch APIs saved
50–51%, while zh-short cost 1–3% more and zh-medium cost 8–10%
more. Chinese long find still cost 29.5% more. The apparent differences
between builds on witness queries merit checking the actual scan route
and simulated work before changing admission. The stream plan requires
all-ASCII spellings, so changing its priority cannot fix this dictionary.
A next comparison should hold the scalar index fixed, include mixed
documents and measure whether a second ASCII-only index can bypass
view preparation without affecting scalar traversal.

## A separate ASCII input plan

The previous experiments changed the shared dictionary. Instead keep
the original group and reuse reduced_groups to build an optional
ASCII subset from compiled spellings. Only admit it if the existing
case-folded index builder succeeds. The subset is a complete answer
on ASCII, including any aliases and global rule IDs. The input group
needs no further normalization. The extra index has a build and memory
cost, even though the full Unicode dictionary remains unchanged.

An initial whole-batch test lost interleaving as soon as one row
contained a currency symbol. Sampling the first 64 rows recovered
most of the English gains but made performance depend on ordering.
On the same 512 messages per partition, English first saved 37.9%
batch_find_all CPU, Chinese first only 13.4%. The final experiment
checks each row independently, retaining its slot in the batch and
skipping tiles with no eligible rows.

### Reproduction

Use the evidence driver from this revision for both builds. Keep
the ordinary bilingual cases and include these synthetic selectors
on both evidence and evidence-holdout. They combine corresponding
Banking77 and MASSIVE rows within each partition and retain the exact
same dictionary. They test routing and are not a production distribution.

| Case suffix after bank-short- | Document layout |
| --- | --- |
| alternating | English then Chinese, one document per row |
| en-first, zh-first | Same rows clustered in opposite orders |
| mostly-ascii | Replace every eighth banking row with a Chinese command |
| woven | Both messages in one row, swapping the leading source |
| expanded | Same sources separated by ﬃ or ㍿ and full-width CARD |

bank-medium-woven groups five woven rows per document. The two woven
cases and expanded exercise fallback. A witness can finish before
the expansion, so its presence does not imply a projection retry.

Use a separate diagnostic build to isolate routing from code placement.
In compiler/input.rs, inside the single transformed literal group
branch, immediately after the NeedsNonAscii check, temporarily add

```rust
if std::env::var_os("MATCHER_DISABLE_SUBSET").is_some() {
    return Self::Separate;
}
```

Build the profile driver once. Compare it to a wrapper that sets
MATCHER_DISABLE_SUBSET=1 and execs the same file with the original
arguments. Leave the variable unset in the parent. Both processes
build before timing. Run native_pair.py in both orders with three
process pairs, four blocks and 4 ms per block. The wrapper hash
identifies the control, not a second Rust binary. This diagnostic
switch is absent from the shipped library.

### Ordering check

A separate run against 9471f158 used five milliseconds per block,
both partitions, the original driver and the identical 512 rows in
each order. CPU time changed as follows in percent. Negative means
less time.

| Input order | batch_is_match | batch_find | batch_match_ids | batch_find_all |
| --- | ---: | ---: | ---: | ---: |
| English first | -56.3 | -55.7 | -40.7 | -38.8 |
| Chinese first | -55.3 | -55.6 | -38.7 | -40.6 |
| Alternating | -55.4 | -56.1 | -39.1 | -38.6 |

Each row still needs an ASCII check before admission. The scalar
fallback may check it again. Skipping the interleaved scan of an
empty tile does not eliminate that cost.

For the bilingual holdout, Callgrind instruction changes against
9471f158 were as follows. Subtract a one-pass run from a five-pass
run and divide by four times the row count. All 20 signatures agreed.
The simulated backend does not reproduce VBMI execution.

| Source | is_match | find | match_ids_into | batch_find_all |
| --- | ---: | ---: | ---: | ---: |
| bank-short | -54.3% | -37.1% | -25.8% | -42.7% |
| en-medium | -24.8% | -17.6% | -14.4% | -27.9% |
| zh-short | +3.2% | +2.1% | +2.0% | +4.5% |
| zh-medium | +2.1% | +1.5% | +0.5% | +1.4% |
| zh-long | +0.04% | -0.02% | +0.01% | +0.01% |

### Native checks

Two 168-cell runs used both partitions, seven document sources and
six APIs. The cross-build comparison used 9471f158 and f43d1f95
with the ordinary bilingual dictionary and normalized-direct as a
control. The same-executable comparison used the seven bilingual
sources plus the seven synthetic cases above. Signatures matched.
The entries below are CPU / elapsed changes in percent for the
same-executable bilingual comparison at equal document frequency.

| Source | is_match | find | match_ids_into | find_all_into | batch_match_ids | batch_find_all |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| bank-short | -50.1/-50.3 | -35.4/-39.6 | -26.3/-27.1 | -20.8/-20.8 | -49.9/-54.8 | -56.0/-56.0 |
| en-medium | -15.5/-15.7 | -21.2/-24.4 | -14.0/-14.0 | -15.6/-14.9 | -38.3/-42.5 | -27.4/-27.7 |
| zh-short | +1.6/+1.7 | -0.6/+0.4 | -0.9/+1.6 | +1.9/+2.0 | -5.5/-7.6 | +1.5/+1.6 |
| zh-medium | +3.3/+4.1 | +1.3/+0.9 | +0.3/+2.0 | +2.1/+2.0 | +2.9/+2.6 | +0.6/+1.0 |
| zh-long | -0.3/+0.5 | 0.0/+1.7 | -2.2/-2.9 | +1.0/+1.9 | +1.1/+1.5 | -0.1/+0.6 |

Cross-build bank-short CPU fell 21.7–50.3% for single queries and
51.1–52.9% for complete batch queries. Chinese paragraph CPU rose
3.0–11.8%. Even normalized-direct, which cannot select the subset on
that source, moved -1.6% to +7.5%. The same-executable control helps
isolate routing but does not explain away all cross-build variation.

The benefit is conditional on whole rows being ASCII. Alternating
documents saved 38.9–39.3% CPU on complete batch queries in the
same executable. Short woven documents instead changed -1.6% to
+5.1%. A next experiment should share input classification with the
scalar fallback and measure its cost on entirely non-ASCII batches.

### Reusing classification in the scalar fallback

At 688633c8, a private plan marked dictionaries where the input dispatcher
had already excluded ASCII. For inputs up to 64 bytes this let the scalar
scanner omit its own prefix check. In 132 paired cells, medium mixed
dictionaries improved about 9–11% for complete positions but regressed
8–11% for IDs. Even long witnesses outside the shortcut moved 13–21%.
The extra plan had no reliable general payoff. Keep classification local
until a scanner can consume the same proof across several operations.
