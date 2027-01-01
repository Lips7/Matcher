# Small literal queries and prefix index space

Use 1f4c8d87 as the recovery point. Match raw, case-sensitive substrings
with `Transform::NONE`. Build each engine once. Check every row against
overlapping Aho-Corasick matches before timing. Compare existence against
aho-corasick 1.1.5 with automatic selection and regex 1.13.2 with an escaped
alternation. Deduplicate pattern IDs for all-ID comparisons. The external
comparisons cover literal queries only.

The core panel crosses 2, 4, 8, 12 and 16 terms with short and medium
banking requests, English prose and Chinese commands, on development and
holdout data. Short/medium means 1/5 requests, 8/64 words or 1/10 commands.
Keep the same terms across partitions. Check sparse cross-corpus queries,
shared prefixes and larger dictionaries separately. Pin each corpus to one
worker and run both engine orders in the same binary. Take median elapsed
ratios per order and geometric means across orders and cells. Measure thread
CPU and monotonic wall time separately. Batches have up to 64 rows.

## Scanner selection

A selective first-byte search can still return many false candidates,
especially for Chinese lead bytes. Test three bytes together and confirm
the original spelling. Remove the separate first 16-byte DFA probe and
the 64-byte minimum. Let the SIMD backend decide whether it can scan a
partial block. Keep the DFA for dense candidates and uncovered tails.

The following counterexamples determined the plan.

- Skipping the non-ASCII start check cost over 3× on Chinese dictionaries
  against long ASCII input. Preserve the skip and translate spans back to
  original byte offsets.
- With a shared three-byte prefix every bucket can survive together.
  Repeated false prefixes slowed the candidate by 39–122%. Keep the
  shared finder.
- A wildcard third byte admits two-byte words. This helped four-term
  prose, but displacing parallel DFA lanes cost 20–82% on medium prose
  with 8–16 terms. Admit these words only on byte-filtered DFAs.
- Reusing the ordered first match for existence saved 1,136 linked code
  bytes in screening but cost about 6% CPU overall. Keep the cheaper
  witness fallback.

## Large dictionaries

For a prefix index with N entries rounded up to a power of two, keep
32N tag bytes. Reducing the chain heads from 16N to 4N saves 48N bytes.
The auxiliary planner still charges the former budget. The 64-entry
chain limit can cause a different fallback on a collision-heavy input.

| Chinese terms | Baseline live heap (B) | Compact live heap (B) |
| ---: | ---: | ---: |
| 128 | 16,302 | 10,158 |
| 1,024 | 120,468 | 71,316 |
| 10,000 | 1,784,199 | 997,767 |
| 100,000 | 14,688,667 | 8,397,211 |

These are net requested bytes retained by the matcher, including metadata.
They exclude input, allocator slack and process overhead. At 100k the
weighted mean chain length rose from 1.131 to 1.274 and the maximum
remained 28. On the 128-character Chinese holdout, all-ID instructions
rose about 3% and simulated L1 data read misses rose from 110 to 120
per row. Smaller allocation alone does not imply fewer cache misses.

Reducing the English DFA budget from 32 to 10 MiB moved the 100k
dictionary to a bytewise double array. Live heap fell from 31,131,458
to 7,726,378 bytes and some all-ID queries improved. Single-document
existence cost 15–20% more CPU on banking and prose. Keep the dense DFA.

## Final comparison

Compare 2eedb784 against the fixed branch and the scanner-only commit
23064b9e. In the accompanying replay archive, use a fresh directory and
run the following commands on Linux with four available cores.

```sh
MATCHER_REPO=/path/to/Matcher bash setup_replay 1f4c8d87 2eedb784 23064b9e
bash full.sh paired
bash profile.sh paired
```

For single-document existence, use four pairs of 5 ms samples per
order. Each row below pools 12 cells. Entries are Matcher CPU time
divided by the column engine's CPU time. Lower is better.

| Terms | 1f4c8d87 | AC auto | Regex union |
| ---: | ---: | ---: | ---: |
| 2 | 0.578 | 0.764 | 1.189 |
| 4 | 0.456 | 0.379 | 1.192 |
| 8 | 0.634 | 0.568 | 1.061 |
| 12 | 0.863 | 0.693 | 0.770 |
| 16 | 0.884 | 0.745 | 0.731 |
| Overall | 0.662 | 0.611 | 0.967 |

Wall ratios were 0.664, 0.612 and 0.971 respectively. Against the fixed
branch, 54 of 60 cells used less CPU in both orders. None cost over 5%
more in both orders. Treat the pooled regex result as close. The direction
changes with dictionary width. Unchanged 26- and 128-term controls
measured 0.985 and 0.984 against the fixed branch.

The standalone release client's linked .text grew from 3,097,843 to
3,110,611 bytes. A shared dynamic callback saved 6,736 bytes on the
scanner-only build but raised natural query CPU by 9.9%. Caching the
start decision also looked faster, but unchanged controls moved by a
similar amount across layouts. Neither change shipped.

| Other natural small-dictionary queries | CPU / fixed | Wall / fixed |
| --- | ---: | ---: |
| First span | 0.690 | 0.691 |
| All IDs | 0.619 | 0.622 |
| Batch existence | 0.680 | 0.683 |
| Batch witness | 0.672 | 0.674 |
| Batch IDs | 0.640 | 0.640 |

The Chinese large-dictionary checks pool commands and passages, both
lengths and both partitions. At 10k and 100k terms, CPU ratios for
existence were 1.025 and 1.011. For all IDs they were 1.033 and 0.948.
The main reason to compact the index is retained space.

## Regression checks

Keep the four-lane batch prefix probe. Skipping it helped medium banking
requests with 8–16 terms, but more than doubled batch existence time when
each row began with a rotating dictionary term. The retained plan still
cost 8–14% on those natural medium batches. Different link layouts ranged
from near parity to 32–50% more CPU. The eight-term holdout instruction
count rose about 6% in screening. The extra work alone does not explain
the largest timing difference.

Medium Chinese all-ID queries with 12 and 16 terms cost 13% and 19%
more CPU in the final panel. Holdout instructions per row rose from
1,634 to 1,698 and from 2,053 to 2,164. The 12-term SIMD loop had the
same instruction count. The scanner now also checks the starting offset
and handles two-byte tails. A 10 ms rerun on a different core measured
0.968 and 1.032 times baseline. The extra instructions are repeatable,
but the timing penalty is sensitive to the execution environment.

The clearest tradeoff is single-document immediate hits. Forcing the
first word to match on every medium banking row with 8–16 terms cost
2.39–2.57× the original time. Medium Chinese commands with 12–16 terms
cost 2.71–2.92×. The previous scalar probe could stop after a few bytes.
For eight banking terms, instructions on the ordinary holdout fell from
503 to 454 per row, while forced initial matches rose from 177 to 388.

A bounded DFA probe that stopped on the first return to the root helped
at offset zero. When moved 1–15 bytes into the row the benefit failed to
generalize. It also cost 2–6% on natural queries across the four tested
widths. Keep the direct vector path and document this limit for callers
whose inputs consistently start with a match.

Native timing used an AMD EPYC 9V74 with AVX-512 VBMI. Callgrind 3.24
exposed AVX2. Use its counts for work attribution only. The archive
contains the final comparison, raw samples, profiles and verification
summary. The discarded variants above are screening observations.
