# Matcher architecture

Matcher compiles a dictionary once. A query borrows the immutable indexes,
chooses how much text to transform and stops when it has enough evidence.
The caller controls concurrency.

```mermaid
flowchart LR
    R[Rules] --> C[Compiler]
    C --> P[Packed literals]
    C --> G[View groups and subscribers]
    P --> I[Search indexes]
    G --> I
    T[UTF-8 input] --> V[Borrow or transform]
    V --> S[Scan]
    I --> S
    S --> E[Evaluate evidence]
    E --> O[Boolean, rules or source range]
```

## Compile the dictionary

The [builder](matcher_rs/src/lib.rs) and table constructor use the same
[compiler](matcher_rs/src/compiler.rs). A rule is identified by normalized
process flags and a user ID. The last registration wins for that pair.
Different pipelines may reuse an ID. Results borrow the original expression.

[Plain dictionaries](matcher_rs/src/compiler/plain.rs) store distinct raw
literals in a contiguous UTF-8 buffer with IDs and end offsets. Pattern IDs
index these records directly. For general rules the compiler groups literals
by transformation pipeline. Each distinct literal is indexed once per group.
A hit selects a range of subscribers, each with a segment and boundary mask.

[Selection](matcher_rs/src/search/plan.rs) uses dictionary shape and a memory
budget. Each group has one primary scanner.

| Dictionary | Preferred search | Why |
| --- | --- | --- |
| One literal | `memmem::Finder` | No automaton setup |
| Diverse CJK starts in BMP patterns, including eligible over-budget mixtures with ASCII | Character Daachorse | One transition per scalar |
| Diverse large ASCII or remaining eligible over-budget mixed dictionary | Byte Daachorse | Compact double array |
| Small dictionaries in any script, or larger ASCII-leading groups within budget | Byte DFA | Direct transitions and independent lanes |
| Other groups or failed specialized builds | Automatic Aho-Corasick | Retains prefilters and NFA fallback |

The compiler sorts literals by UTF-8 bytes. The first byte tells it whether
any literal starts with ASCII. For a requested DFA, the bytes beyond adjacent
common prefixes bound the number of new trie states. Byte classes determine
the transition stride, including both ASCII cases for folded searches.
The primary DFA allows 10 MiB of estimated transitions. Plain mixed
character dictionaries with patterns up to 64 bytes can also build a byte
DFA for exhaustive lanes. Its separate 64 MiB budget covers estimated
transitions before construction and reported index storage afterwards.
Both scanners use the same lexical pattern IDs and packed results.

Only long exhaustive searches and eligible exhaustive batches use the
second index. Early exits, positions, short individual searches and
callbacks keep the character scanner. If the optional table cannot be
built or uses a prefilter, the primary scanner handles all queries.

Character indexes skip leading ASCII only if every pattern starts with a
non-ASCII scalar. For diverse CJK dictionaries with a common final scalar,
long searches can start near its first occurrence. A byte filter locates
the first possible suffix, then a substring search verifies the scalar.
Rewinding by the longest pattern and rounding down to a UTF-8 boundary
preserves every possible start and the original offsets.

## Views and evidence

A view is the input after a sequence of [transformations](matcher_rs/src/views/pipeline.rs).
Flags run in bit order. `None` means raw input.

```text
VariantNorm → Delete → Normalize → Romanize → RomanizeChar → EmojiNorm
  variants    remove    fold       spaced      unspaced      emoji
```

Delete also creates a companion view that skips deletion. Patterns use that
companion pipeline so punctuation in a rule stays searchable. For example,
the Delete rule `ab&a-b` on `中a-b` uses two views.

```text
original     中a-b  ─── hit "a-b" ──┐
                                    ├─ both segments satisfied → bytes 3..6
deleted      中ab   ─── hit "ab"  ──┘
```

| Expression | Evidence |
| --- | --- |
| `a\|b&c` | Either alternative plus `c`. Different segments may use different views. |
| `x&x` | Two distinct occurrences in one view. Overlaps count. |
| `a~b` | A qualifying `b` in any eligible view vetoes the rule. |
| `a~b~b` | The second `b` in one view triggers the veto. |
| `\bcat\b` | Check both word edges in the searched view. |

For pure Delete, an unconditional literal unaffected by deletion retains
every original occurrence and both source endpoints. If all terms meet
this condition, the deleted view alone can prove counts, conjunctions
and vetoes. Alternative-only searches retain the raw early exit. A single
literal that contains a deleted character needs only its raw view.
Guards and combined pipelines require separate analysis.

The [parser](matcher_rs/src/syntax.rs) rejects empty alternatives and rules
without a positive segment. Equivalent alternatives at the same interval
count once. ASCII letters, digits, underscore and non-ASCII bytes are word
bytes. The evaluator saturates local occurrence counts at their thresholds
and merges satisfied segment IDs across views.

## Match only what the caller needs

| Query | Stopping condition |
| --- | --- |
| `is_match` | A rule is proven, including any veto checks. |
| `find_match` | A proven rule can be identified. |
| `find_first_match` | No remaining proof can beat or invalidate the winner. |
| `process` / `process_into` | Every satisfied rule has been delivered once. |

For a single group with vetoes and high subscriber fanout, the compiler
can select one [anchor](matcher_rs/src/compiler/anchors.rs) per rule.
Each segment must be one unconditional term with threshold one. The
least-shared required term nominates the rule. The scanner records each
term once, then checks all positive and negative evidence for nominated
rules. For positions, each fixed-width term's first occurrence minimizes both
source endpoints. The earliest start and latest end of the required terms
give the candidate interval.

For a single raw rule with one unguarded, non-repeated literal veto, a
long input may contain many redundant positive hits. Once the positive
proof is complete, the evaluator checks the entire input for the veto,
skipping bytes before its first possible start. Position queries finish
the window that can still improve the winning range. An observed veto
immediately disqualifies the rule, even at the window boundary. A scan
that reaches the end has already checked the veto.

Exhaustive result order is unspecified. `process_into` appends to the caller's
buffer. [Scratch](matcher_rs/src/query/scratch.rs) is thread local. Epochs
avoid clearing all rule slots on each call. [Seen](matcher_rs/src/query/seen.rs)
starts with an inline set and promotes to a bitmap for dense results.
Successive transforms alternate between two reusable outputs. Each can
retain up to 32 KiB of text and 4,096 source spans per thread.

[Position queries](matcher_rs/src/query/position.rs) compare proofs by original
`(start, end, process bits, word ID)`. A proof spans the required positive
evidence. The first hit by end offset can lose to a longer match starting
earlier. For plain double-array indexes the compiler scans each literal and
marks every earliest-ending hit inside it with a nonzero start. An unmarked
first hit cannot lose, since any earlier winner would contain that hit and
would have marked it during compilation. Otherwise the maximum pattern
length bounds the remaining search.
[Projection](matcher_rs/src/views/projection.rs) maps edits back to
half-open byte ranges in the original UTF-8 input.

The evaluator borrows unchanged text. For general queries the compiler finds
the longest ordered prefix shared by all pipelines with the same first stage.
Each call caches that prefix once. If unchanged leading stages are skipped,
the remaining pipeline must still start with the cached stages.
Existence and any-match queries on unconditional literals share a view
when all groups start with the same stage. Eligible groups probe for an
early hit before requesting the cached prefix. Position queries share
only the first projected stage.

Literal queries can probe a bounded prefix before materializing a full view. A failed
probe must preserve matches crossing the cut. Eligible Normalize dictionaries
can fold ASCII during search. [ASCII classification](matcher_rs/src/views/ascii.rs)
uses word operations for short inputs and dispatches to NEON, SVE, SSE2,
AVX2 or AVX-512BW where supported. SVE predicates the last load.

## One core first

Each DFA state depends on its previous state. [Four independent transitions](matcher_rs/src/search/lanes.rs)
let a core overlap table lookups. This works without SIMD or worker threads.

```text
One long document                  Independent batch documents
  [ A | B | C | D ]                 A       B       C       D
    ↓   ↓   ↓   ↓                   ↓       ↓       ↓       ↓
   s0  s1  s2  s3                  s0      s1      s2      s3
    ↓   ↓   ↓   ↓                   ↓       ✓       ↓       ✓
  ordered block results             A       E       C       F
```

**Long scans.** A lane reads up to one maximum pattern length minus one byte
before its quarter to catch boundary matches. It owns hits by end offset.
Overflow of the bounded hit buffer resumes the ordinary overlapping iterator.

**Batches.** For plain DFA dictionaries, `is_match` and `find_match` retire a
lane on its first hit. `process` tracks distinct rules per lane.
The [batch scanner](matcher_rs/src/search/inter.rs) starts each
document at the initial state. Finished lanes take new documents. Remaining
lanes drain from their current states. Each document has its own output slot
and deduplication state. A match cannot cross documents. Long exhaustive
inputs retain the single-document scan.

## Concurrency

```text
batch_*      → calling thread → one batch kernel
par_batch_*  → Rayon pool     → independent chunks → ordered output slots
                                 └─ same batch kernel per worker
```

The optional `parallel` feature exposes `par_batch_*` methods. It never
changes ordinary calls. [Scheduling](matcher_rs/src/batch.rs) uses the current
Rayon pool. Applications can choose a pool with `pool.install(...)` or
partition work themselves. Matcher creates no private pool or processes.
The optional `serde` feature handles numeric process flags and result serialization.

## Performance evidence

Run `just bench-quick`, `just bench` or `just bench-full` for progressively
broader coverage. Compare runs with identical [inputs](data/README.md),
toolchain and settings. Check result fingerprints before interpreting timing.

Use `just bench-batch` to separate single-query latency, single-thread batch
throughput and parallel scaling. For a fixed workload, speedup is parallel
throughput divided by single-thread batch throughput. Divide speedup by the
worker count for efficiency. Use `just profile CASE QUERY 3` to inspect CPU
samples. For parallel calls, inspect workers as well as the calling thread.
