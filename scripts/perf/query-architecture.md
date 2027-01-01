# Query program architecture

See the [migration plan](../../QUERY-ARCHITECTURE.md) for the proof
required by each public operation. The fixed reference is 1ef40dba.
The adjacent comparison uses b20b88ed with the shared compiler and
query changes. Candidate 850fa20e adds the representation split. The
merge at dca4bc0d has the same tree. The extra test in 9ff4e85b leaves
the production code intact. The exhaustive collectors change at
d0649212. The follow-up at c20fc0e2 isolates ordered search.

## Representation

The old rule store discriminated packed and general rules inside an
object that always contained general evaluation plans, groups and
facts. The new enum owns exactly one program. A packed remainder can
only be general. General evaluation has a direct slice of rules and no
unchecked conversion. Only the dispatch boundary needs to distinguish
the two programs. The two families still share the proof obligations
for their outputs.

| x86-64 type | Fixed bytes | Split bytes |
| --- | ---: | ---: |
| Compiled | 432 | 264 |
| PackedRules | 216 | 216 |
| Matcher | 8 | 8 |
| Scratch | 976 | 976 |
| Group | 48 | 48 |
| Dictionary | 576 | 576 |

These are inline sizes from the Rust compiler for this build. GeneralRules
is 264 bytes. The program saves 168 bytes per compiled object, including
a separately boxed general remainder when present. Cloning a Matcher
shares the object. Index allocations, strings and allocator overhead
are outside these figures.

## Design limits

* Emitting every verified occurrence into an intermediate collection
  would charge a boolean query for results it never reads. Static
  callbacks keep the early exit inside the scan.
* A position nominee can carry interval metadata that an ID query
  never needs. Keep those final reductions separate. Share the
  coverage decision and the count update where both are identical.
* Batch selection depends on input length, the available DFA and the
  answer requested. Keep scalar fallback available for every row.
  The [earlier prebinding experiment](query-attribution.md) found
  opposite effects by order for an additional packed fallback.

## Intermediate experiments

The first split (850fa20e) compared with master across 750 measurements
gave +0.50% thread CPU and +0.40% wall. CPU changed by −0.42% in one
order and +1.43% in the other. The packed controls (180 cells) changed
by −1.92% CPU and −1.90% wall. Two effects warranted separate checks.

1. The compiler inlined the packed ID collector into the public entry.
   Even general queries saved registers, aligned the stack and reserved
   a 0x500-byte frame before calling the general collector. For short
   Chinese normalized literals this took 567 instructions per row,
   compared with 538 before the split. Keeping just the packed scanner
   out of line reduced this to 555 but still saved registers on both
   paths. At d0649212 the two exhaustive operations each dispatch once.
   The packed program owns its entire collection, including the decision
   to run the remainder after releasing the scratch borrow. The final
   normalized case takes 543 instructions. On short Chinese links,
   the corresponding counts are 584 before the split, 607 at the
   split and 583 with the final collector. The public entry now calls
   the general collector directly on that path.
2. On medium Chinese input, the initial split cost about 12% CPU on
   links and one-count rules against master. The held-out instructions
   changed by about +0.2%. A smaller stack alone cannot explain this.
   See the layout controls below and the [prior observation](ascii-links.md).

### How small can a raw query be?

For raw existence only, compare against a list of prebuilt
`memchr::memmem::Finder` instances with a short-circuiting loop. Check
every answer before timing. Use dictionaries of 4, 16 and 64 terms on
short and joined banking and Mandarin commands and on English prose,
with a development and a held-out partition. Reverse dictionary order
separately from benchmark execution order.

The split program (850fa20e) took 0.865 times the loop's CPU in the
original dictionary order and 0.261 times after reversal across the
same 30 cases. On high-hit prose the original loop won at all three
sizes. A frequent term late in the list can require many complete
negative scans even when every document matches. Input-independent
word order cannot guarantee an early witness. Keep the existing index.
This comparison says nothing about expressions, spans or exhaustive IDs.

## Validation at d0649212

Luna ran the release comparisons and all correctness checks. The
benchmark driver adds the same five expression shapes to each compared
revision. No benchmark instrumentation enters the shipped library.
The core panel uses ten 26-rule dictionaries, four workloads (banking
requests, English prose, short Mandarin commands and concatenated
Mandarin commands), development and holdout partitions, five single
queries and four batches. The other 30 cells measure compilation.
The separate packed panel exercises literal indexes and remainders.
Use both execution orders on pinned workers, median block ratios
within each order and geometric means across orders and cells. Negative
deltas mean less time or work. The mix gives each cell equal weight,
independent of deployment frequency.

Callgrind instructions use the difference between five passes and one
pass divided by four times the work units. These counts include loop
bookkeeping. The available SIMD path can differ under Valgrind. This
is a logical work comparison, not hardware cycle sampling.

| Operation | Cells | Instructions vs master | Worst increase |
| --- | ---: | ---: | ---: |
| is_match | 20 | −2.62% | none |
| match_ids_into | 20 | −1.21% | +0.91% |
| find_all_into | 20 | −1.07% | +0.38% |
| batch_match_ids | 20 | −0.75% | +0.48% |
| build | 20 | −0.12% | +0.06% |
| Overall | 100 | −1.16% | +0.91% |

Against 850fa20e, the 100-cell mean changed by −0.72%, including
−1.96% for IDs and −1.60% for batch IDs. The instrumented benchmark
executable's text section went from 3,396,886 bytes on master to
3,402,502 bytes on d0649212. Library consumers link different
subsets of the code.

The all-feature Rust suite passed 667 tests. The extended comparison
covered 205,738 cases. The compiler and query subsets passed 291 tests
each under AArch64 QEMU and WASI SIMD128. These emulated runs check
correctness only. Formatting and Clippy with warnings denied passed.

### Native results at d0649212

| Natural link placement vs 1ef40dba | Cells | Thread CPU | Wall |
| --- | ---: | ---: | ---: |
| Single | 400 | −2.68% | −2.82% |
| Batch | 320 | −2.95% | −2.93% |
| Build | 30 | +0.15% | +0.01% |
| Overall | 750 | −2.68% | −2.75% |
| Holdout queries within the above | 360 | −2.84% | −2.82% |
| Additional packed and mixed controls | 180 | −2.26% | −2.47% |

CPU by order was −3.45% and −1.91% overall. Among single calls,
`is_match` took 4.49% less CPU, `find_any` 4.59% less, `match_ids_into`
3.32% less and `find_all_into` 1.80% less. Ordered `find` took 0.90%
more CPU and 0.80% more wall. The extra 24 packed instruction controls
averaged −2.92%.

Against the initial representation split, the 272-cell focused panel
changed by −4.07% CPU and −3.96% wall. The extra 180 controls changed
by +0.11% and +0.10%. The focused panel overrepresents ID collection.
These native ratios include code placement effects.

### Layout controls

The alias-aware `Rows::next_report` began at offsets 48, 0 and 32
modulo 64 in the baseline, first split and d0649212 executables respectively.
Relink each at four placements, adding 0, 16, 32 and 48 bytes before
the code. Verify that the zero-padding binary reproduces the original.
Compare identical padding amounts and then match the entry offsets
across revisions. No source padding ships.

Across 92 selected cells the four equal-padding comparisons with master
gave −5.78%, −5.28%, +8.47% and −1.60% CPU for d0649212. On medium
Mandarin the natural link suggested about ten percent less CPU for
links, one-count and joint-or. Across all four placements those deltas
were −0.12%, +1.33% and +0.11%. The first split gave +0.83%, +1.91%
and +0.42%. The 28 medium Mandarin instruction checks averaged −0.65%
at d0649212, including −0.14% on links and −0.19% on one-count.
Do not extrapolate the large native swings to another consumer binary.

Over all 92 cells and four placements CPU and wall changed by
−1.21% and −1.14% with equal padding and −1.01% and −1.19% with
matched entry offsets. The four medium Mandarin joined shapes changed
by +0.41% on both metrics with matched offsets.

### Follow-up on ordered search

Longer trials across four placements failed to reproduce the original
large batch loss on the banking one-count workload. The short Mandarin
normalized literal `find` loss persisted in both partitions. Development
CPU increased by 10.8–23.6% and holdout by 12.5–23.3%. Callgrind
showed 406.37 instructions per query on master and 422.05 at d0649212.
The wrapper alone used 17 instructions per call. Before testing the
program tag, it saved six registers and reserved 0x128 bytes of stack,
then restored everything on the general route.

At c20fc0e2, dispatch directly to the selected program. Keep the empty
row check, competing normalized prefix and minimum original interval
inside the packed implementation. Both general and packed programs
retain their own first-match logic.

### Rejected final-spelling shortcut

In a separate experiment against 850fa20e, when a small packed filter
had only one spelling left to report, search directly for it starting
at the same byte. Replaying that start preserves longer words sharing
the prefix. Check exhaustive IDs and ranges against per-word substring
search. The repeated-word case with the other word absent saved 73.59%
CPU. Two early matches cost 55.25% more. Across 20 natural two-word
cells CPU rose 22.47% (+23.22% and +21.72% by order) and wall rose
22.70%. The 4, 8 and 16 word panels showed no compensating gain.
Keep the existing live mask and fallback. This decision applies to
exhaustive collection independently of the boolean experiment above.

## Final comparison at c20fc0e2

The full correctness suite above passed again, including 667 native
tests, 205,738 differential cases and 291 compiler/query tests on
each of AArch64 and WASI. The Rust formatting and lint checks passed.
The profile executable has 3,402,950 bytes of text and 4,281,945
bytes of read-only data.

| Native vs 1ef40dba | Cells | Thread CPU | Wall |
| --- | ---: | ---: | ---: |
| Single | 400 | −2.81% | −2.93% |
| Batch | 320 | −2.53% | −2.56% |
| Build | 30 | +0.16% | +0.16% |
| Overall | 750 | −2.58% | −2.65% |
| Holdout queries within the above | 360 | −2.72% | −2.81% |
| Additional packed and mixed controls | 180 | −2.49% | −2.54% |

Overall CPU changed by −3.41% and −1.73% in the two orders. Single
`find` changed by −1.73% CPU and −1.80% wall. Compared to d0649212,
100 ordered search cases changed by −1.89% and −2.53%. The 100 core
instruction comparisons with master averaged −1.16%, with a maximum
increase of 0.92%. The 24 packed comparisons averaged −2.80%.

The short Mandarin normalized literal case now takes 408.05 instructions
on holdout. CPU ranged from −11.9% to +9.4% across four placements on
holdout and −8.0% to +12.5% on development. The earlier loss across
every placement disappeared. In the 750-cell panel only the held-out
English prose normalized literal `find` was over 10% slower in both
orders (+20.4% combined). Longer trials across four placements gave
+14.8%, −3.0%, −1.0% and −8.6% on holdout and +13.3%, +0.5%, −0.8%
and −14.0% on development. A particular binary can still be slower.

Across the 92 layout-sensitive cells, equal padding gave −1.20% CPU
and −1.24% wall over all four layouts. Matching the report loop entry
offset gave −0.94% and −0.96%. The corresponding matched medium
Mandarin joined subset changed by +0.34% and +0.23%. These panels
measure different workload mixes. The evidence supports keeping the
smaller typed program and dispatch boundaries. It does not establish a
fixed speedup across binaries or architectures.
