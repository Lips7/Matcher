# Reusing exact evidence before normalization

Start with 7dee6533 and the evidence harness in this commit. Run both
engines with this harness, the same locked bench profile and the pinned
data. When running a worker outside its source tree set
`MATCHER_BENCH_DATA` to the absolute path to `target/bench-data`.

The old evidence suite measured normalization on Chinese commands and
groups of ten commands. Only one of 512 source rows had a non-ASCII
normalization key. The long Chinese literal fixture used no transform.
To exercise ordinary edits, the evidence suite now reads the same
eight technical articles per partition in two ways. Keep the existing
rotations. Both dictionaries have 26 entries.

| Fixture | Vocabulary | Raw proof on dev | Raw proof on holdout |
|---|---|---:|---:|
| zh-long-links | Technical terms | 7/8 | 8/8 |
| zh-sparse-links | Commands | 0/8 | 1/8 |

Count one proof per document if any even index i has both words i
and (i+7) mod 26 as exact substrings and lacks word (i+13) mod 26.
A rule with a veto needs the entire input. When an exact rule succeeds,
a Boolean query can skip checking for edits. Listing all IDs still needs
the other scope. A nonempty substitution consisting entirely of ASCII
can only separate keys when all bytes of every key are non-ASCII and
no transformed boundary guard needs the neighboring character.

These documents informed the design during the preceding cutoff trials.
Keep both partitions as regression tests. Use independent inputs for
transfer claims. The two dictionaries estimate sensitivity to raw proof
frequency and have no assigned traffic weights.

```bash
python3 scripts/perf/native_pair.py "$before" "$after" "$out" \
  --pairs 5 --blocks 4 --ms 7 --cpu 2 \
  evidence{,-holdout}/{zh-long,zh-sparse,zh-short,zh-medium,bank-medium,en-medium,en-long}-links/{is_match,match_ids_into,batch_is_match,batch_match_ids}
```

Repeat with binary order reversed on CPU 3 and invert the second
cost ratio. Each pair checks document count and digest.

## Alternative scans

- Extending the single-window route up to the normal block boundary
  and consulting scalar labels before growing windows reduced CPU on
  sparse groups of ten technical sentences by 31–35%. Groups of 32
  commands were inconsistent, with batch CPU up 31% on development.
  Keep progressive projection for a possible early witness.
- A separate ASCII trial required a combined dictionary without remapping,
  identical raw and combined spelling sets, an all-veto mask and less
  than a full block. Accumulate all mask bits from the raw scanner and
  return on a raw proof. Otherwise merge overlapping windows of radius
  maximum spelling length minus one around uppercase bytes. Feed those
  windows to the folded scanner for transformed subscribers only.
  The proof is valid because a new match must intersect a changed byte.
  The fixed English prose saw about 5.5% fewer simulated instructions on
  development. Swapping binaries gave single CPU changes of +1.3% and
  −1.5% on the two partitions. Using the two halves of DESIGN.md as prose
  gave roughly 5–6% lower CPU, but sorted Rust sources under matcher_rs/src
  gave about 8–11% higher CPU. Split on whitespace before halving and
  regroup by 64 words. The repeated small scanner calls make the reduced
  byte count a poor guide to the full cost. Drop the extra route.
- Calling the stable-label mask at every length reduced sparse article
  Boolean cost but lost the independent exact proof on the technical
  vocabulary. Narrowing just the normalization check also forces some
  successful source queries through an unnecessary preflight. Retain
  both exact-proof and ID measurements when evaluating these plans.

## Placement and label storage

The first source-proof worker made short Chinese links more expensive
despite little change in simulated work. On development paragraphs the
single Boolean estimate moved from 3,633 to 3,636 instructions. Use
`native_layout.py` as in [the position controls](positions.md#controls-and-placement).
Its strict byte identity check failed again. The generated workers with
offsets 0, 16, 32, 48 put the 758-byte scalar mask visitor at addresses
16, 32, 48, 0 modulo 64. Single CPU for dev zh-medium-links moved
+31.7%, 0.0%, −1.4%, −2.3% respectively against the same baseline.
Other functions move too. Do not infer a new algorithmic cost from
one native comparison or ship a fixed padding choice.

Two experiments tried to simplify the query loop. Growing the label
table through the last relevant supplementary scalar allowed a simple
bounds check. The two 26-word dictionaries needed only four or five
additional mappings each but nearly doubled their 128 KiB label arrays.
A separate out-of-line mapping lookup retained the original capacity.
The extended and out-of-line trials took about 3,846 and 3,942 simulated
instructions per development zh-medium-links Boolean query, respectively.
Neither fixed corpus includes supplementary code points, so these
numbers measure the regular path only.

## Independent transfer check

Fetch `vuejs-translations/docs-zh-cn` at
`8913dbccca4c5004f51d2f54c5e1c42e284b7cd9`. Read the Markdown files
under `src/guide/` recursively in path order as UTF-8. Join whitespace
tokens with single spaces, keeping the markup and code. Keep documents
with at least 4,096 UTF-8 bytes. Put even and odd zero-based indices
in separate `dev/zh-long.txt` and `holdout/zh-long.txt` files with
one document per line. There are 24 documents per partition (278,953
and 332,909 bytes excluding newlines). Point `MATCHER_BENCH_DATA` at
their parent. Run the same command for zh-long and zh-sparse only,
both orders on CPU 1. No vocabulary changes.

## Shared change mask

Iterate the existing normalization keys in scalar order to build the BMP
labels. For an out-of-table scalar consult the shared key bit, which
covers even those inputs whose replacements are entirely ASCII.
This keeps the per-dictionary array at 65,536 entries. The independent
views test compares key membership and order with replacement lookup
over all Unicode scalar values. The alternative expanded array and the
out-of-line mapping call are excluded.

For Callgrind, send five passes and zero, then one pass and zero in a
separate process to `profile evidence/<fixture> <method> --paired`.
Subtract the latter Ir summary and divide by four times the document
count after checking equal counts and proofs. Development Ir per
document, rounded, against 4eddab95 follow.

| Fixture | Boolean before → after | IDs before → after |
|---|---:|---:|
| zh-long-links | 95,682 → 85,385 | 127,907 → 112,255 |
| zh-sparse-links | 172,198 → 100,702 | 102,629 → 100,573 |
| zh-short-links | 700 → 707 | 576 → 583 |
| zh-medium-links | 3,633 → 3,738 | 3,521 → 3,624 |
| en-medium-links | 8,830 → 8,830 | 9,732 → 9,734 |

Use `native_report.cost_mix(replay=False)` separately per method and
vocabulary on both partitions, with each run's baseline costs. The tables
give forward and reversed CPU cost changes, inverting the reverse
ratio so negative values always favor the new engine. Compilations and
other workers shared the VM. Avoid interpreting small shifts as gains.

| Vue documents | is_match | match_ids_into | batch_is_match | batch_match_ids |
|---|---:|---:|---:|---:|
| Technical vocabulary | −16.7 / −17.3 | −10.6 / −8.0 | −18.5 / −15.5 | −8.0 / −10.3 |
| Commands | −45.1 / −46.3 | −4.1 / −2.3 | −44.8 / −45.0 | +2.0 / −3.4 |

On Vue the corresponding single Boolean wall costs were −19.5 / −17.8%
and −50.2 / −52.4%. Sparse batch ID timing changed sign. The Boolean
speedup cannot be extrapolated to all IDs or to positions.

## Pinned results at 956b3947

The default builds used the same harness in both trees. Percent CPU
change per document below follows the same forward / reversed convention.

| Vocabulary and source | is_match | match_ids_into | batch_is_match | batch_match_ids |
|---|---:|---:|---:|---:|
| Technical on articles | −6.3 / −8.4 | −15.5 / −16.2 | −4.6 / −4.7 | −14.2 / −14.7 |
| Commands on articles | −35.5 / −37.7 | −4.0 / −4.0 | −36.8 / −39.7 | −3.8 / −3.4 |
| Short commands | −3.2 / −0.7 | −1.1 / −1.4 | −4.0 / +1.2 | +0.3 / −1.7 |
| Command paragraphs | −3.9 / +1.7 | +0.3 / +0.4 | −2.8 / −0.4 | −1.2 / −1.1 |
| Banking paragraphs | +0.9 / +1.0 | −0.1 / −2.1 | +0.8 / −0.6 | +1.2 / +0.4 |
| English paragraphs | +0.8 / +0.6 | −3.4 / +1.2 | −0.2 / +0.7 | −0.7 / −4.5 |
| English long | −0.2 / −2.2 | −0.3 / +1.1 | −1.0 / −0.7 | +1.2 / −0.1 |

The main win is specific to reusing a stable exact proof. A source miss
with a relevant edit may still cost an extra raw pass. Command paragraphs
also show a small increase in simulated work. No language test or special
length threshold was introduced.

The same source-proof count on the Vue documents was 18/24 and 20/24
for technical terms versus 3/24 and 0/24 for commands. The independent
data supports the benefit when most queries have to consider both scopes.

A separate 102-cell screen covered both evidence partitions, the seven
families above except zh-sparse plus bank-short, crossed with mixed
and normalized-links, and corpus-{dev,holdout} bank-normalize,
zh-short-normalize and en-long-normalize. Use is_match, match_ids_into
and find_all_into, 4 pairs of 4 blocks at 6 ms on CPU 0. Follow up
the largest short banking concern with 8 pairs of 4 blocks at 18 ms on
CPU 1, both binary orders, both partitions of bank-short-mixed. Boolean
single CPU rose 4.8% / 4.3%, wall 5.0% / 2.8%, batch CPU +3.8% / −0.5%.
Development single Ir was 1,241.30 / 1,241.31. This regression remains
unattributed. It is outside the stable non-ASCII proof route.

A last variant tested the zero label before the projection sentinel
in the dense scalar walker. Both visitors were 694 bytes, placed 32
bytes apart modulo 64. Development zh-medium-links single Ir changed
from 3,737.62 to 3,737.10. Keep the original order. A future trial
should target a logical reduction in scalar transitions or avoid a
second traversal when the source misses and an edit is relevant.
