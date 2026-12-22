# Matcher architecture

## Goals and constraints

Matcher compiles a dictionary into immutable indexes and evaluates UTF-8 input
against them. Queries do only the work needed to establish their result. The design
favors general workloads, bounded auxiliary indexes and predictable fallback paths.
The caller controls parallelism.

## Architecture

```mermaid
flowchart LR
    R[Rules and transform flags] --> C[Compiler]
    C --> G[View groups and subscribers]
    C --> A[Packed raw literals]
    A --> I[Search indexes]
    C --> P
    C --> Q[Query plans]
    Q --> E
    P -->|Proven miss| X[No results]
    G --> I
    T[UTF-8 input] --> P[Input plan]
    P -->|Eligible groups| V[Borrow or transform]
    V --> S[Scan]
    I --> S
    S --> E[Evaluate evidence]
    E --> O[Boolean, rule IDs or source ranges]
```

The [builder](matcher_rs/src/builder.rs) collects literal and expression rules.
With `serde`, [deserialization](matcher_rs/src/compiler/table.rs) collects flat
records into the same builder's rule vector. Each row has an ID, a transform and either
`literal` or `expression`. The compiler skips invalid rules and duplicate IDs, keeping the first valid
entry for each ID. It emits one stderr warning with up to ten examples and
fails if no valid rule remains. Unknown bits and conflicting romanization modes
make a rule invalid. JSON rejects the entire table for
unknown, duplicate or missing fields, invalid types or out-of-range integers.
Python pickle and Java serialization write rules in ascending ID order.
Restoring a matcher recompiles it.
Java rejects unpaired UTF-16 surrogates before encoding rules and input.

[Single-document methods](matcher_rs/src/matcher.rs) choose the evidence
needed for each query. [Batch execution](matcher_rs/src/batch.rs) owns
row layout, lane selection and optional parallel scheduling.

The [compiler](matcher_rs/src/compiler.rs) serves both builder and serialized list
construction. It groups rules by canonical transform flags, deduplicates literals
within each group and records subscribers. Plain dictionaries use a packed UTF-8
buffer with IDs and end offsets. General groups share each distinct literal among
its subscribers. Each rule has one globally unique caller-assigned `u32` ID.
General dictionaries support binary search by ID directly. Packed dictionaries
use a sorted index of four bytes per rule to map IDs to pattern order.
The ID path needs no string slicing. `rule(id)` borrows the text only
when requested. A `Match` owns its ID and two byte offsets.

The Rust builder accepts typed flags. The `bindings` feature provides an
internal adapter for raw masks and shared JSON encoding and decoding.
Bindings check language types and wire widths. Rust owns transform validation,
rule compilation, diagnostics, rule ordering and serialized field names.
The JSON visitor and Python dictionary adapter use the same typed `RuleField`
and `RuleFields` parser. Invalid input and failed index construction remain
distinct through native compilation. Each binding converts that result to its
language's exceptions.

The compiler separates local rule indices, dictionary indices, segment
indices and cross-view IDs. A group maps a local slot to a dictionary slot.
Only rule metadata supplies the caller's ID.

The [Rust interface](matcher_rs/src/lib.rs) owns an immutable compiled dictionary
shared through `Arc`. Python and Java bindings use the same Rust matcher. Adding
a scanner or changing an internal plan must preserve the public rule grammar, result
types and concurrency contract.

### Binding ownership

Python extracts dictionary entries while holding the GIL. Native compilation,
JSON parsing and pickle table serialization release it. Python borrows input
strings during queries with the GIL released. ID queries return
integers. Position queries create Python matches. Only a rule lookup copies
the associated text into a Python string.
The Java [codec](matcher_java/src/main/java/com/matcherjava/Codec.java) owns
UTF-8, packed input and match decoding. The matcher manages native lifetime
and holds its read lock during JNI calls. Java batches encode each string once. For batches up to 1 MiB including
four-byte big-endian lengths, JNI copies one byte array and borrows validated
UTF-8 slices from it. Larger batches retain the array-of-arrays path. Both
paths share result conversion.

Rust consumes the builder on build. Python and Java clear pending rules on
every build attempt. The Rust compiler checks global ID uniqueness.

## Rule compilation

The [public contract](matcher_rs/README.md#literal-text-and-rule-expressions)
defines the grammar and matching semantics. The [parser](matcher_rs/src/syntax.rs)
validates each condition's bounds before combining conditions. A condition
holds alternatives, an inclusive minimum and an optional inclusive maximum.

After transformation, redundant word guards on nonword edges are removed.
Alternatives with identical literals merge their allowed edge classes.
Equivalent conditions intersect their limits. The compiler also rejects a
required condition whose minimum exceeds a covering condition’s maximum. The
compiler rejects empty intersections and required conditions whose alternatives
are all forbidden. It unions the forbidden edge classes for each literal so
a guarded veto only rules out the edges it covers. When all remaining alternatives
have individual upper bounds covering their allowed edges, their sum must
reach the minimum. More complex combinations of overlapping limits are left
to query evaluation.

Execution uses positive and veto segments. The minimum sets the positive
threshold and a finite maximum sets a veto threshold one higher. A zero
minimum contributes no positive segment. Every rule needs a positive segment
for a source range. Counters operate within a view, while evidence from
different positive segments can combine across views. Any view can veto the
rule, so an upper bound requires checking the whole document.

## Compilation and plans

General rules are sorted by ID. A stable sort by literal keeps subscribers
in ID order, so equal source ranges choose the smallest ID. The packed
compiler stores original text and uses a bit per entry to distinguish literal
inputs from expressions, omitting the bitmap for expression-only dictionaries.

Compilation separates three decisions.

- The existence plan chooses the path for `is_match`, from an original literal check
  to shared or separate views.
- The evaluation plan chooses direct postings, a single veto, anchors, masks or
  general evidence collection.
- The input plan determines which views need scanning for a particular input.

[Query plan selection](matcher_rs/src/compiler/plan.rs) runs once at build time. In
priority order, the evaluator uses unconditional literal rules, a single group
without vetoes, a deferred single veto, anchors, rule masks or general evaluation. A
group containing only unconditional single-positive segments can point directly to
rules even when another group needs segment counters. Pattern IDs are local to an
index. Subscriber ranges map them to local rules or segments, and the group maps
local rules to dictionary-wide IDs.

A mixed group keeps one search index. A direct rule has one positive segment,
a threshold of one, and no guards or vetoes. Any of its alternatives can
satisfy the rule on its own. The compiler enables speculative
queries when direct rules form a majority. They require a single group with
identity offsets, including ASCII input searched by a folded index.

For `find`, the earliest indexed occurrence bounds every possible proof.
If its first subscriber is direct, no other proof can have an earlier start,
a shorter end at that start, or a better rule tie. Otherwise the general
evaluator decides. ID-only block scans can emit unordered pattern IDs.
Mixed groups stage direct hits in query scratch and restart with a fresh epoch
on any conditional subscriber. This keeps partial results out of caller buffers.
Position queries for all rules still evaluate all required evidence.

The [input plan](matcher_rs/src/compiler/input.rs) owns both view eligibility at
compile time and selection at query time. The [scanner
policy](matcher_rs/src/search/plan.rs) chooses a primary index per group. These
choices are independent of whether the caller needs source positions.

## Views and input reduction

```mermaid
flowchart LR
    T[Original UTF-8] --> D[Delete]
    D --> N[Normalize]
    N --> V[Variant]
    V --> B[Digit]
    B --> R[Romanize or RomanizeCompact]
    R --> E[Emoji]
    E --> A[Diacritic]
    A --> F[Confusable]
```

The [stage declarations](matcher_rs/src/views/flags.rs) define stable public
bit values and the stage order. Only enabled stages run. The two romanization
modes are mutually exclusive. Unchanged text can be borrowed.

Each mapping consumes one Unicode scalar. Normalize applies NFKC and case
folding to that scalar. It cannot compose adjacent scalars. Diacritic removes
Latin accents and combining marks in U+0300..U+036F. Confusable maps selected
non-ASCII lookalikes to lowercase Latin letters. Digit converts digit characters
and selected Chinese digits individually. It does no arithmetic on units.
When Digit is enabled, the pipeline also applies it before the first Normalize
or Variant stage. Explicit digits such as ⑴ and 參 retain their readings,
and the main Digit stage handles generated digits such as 一 from ⼀.
Normalize takes precedence over Confusable when they disagree, so ſ becomes
s with both flags enabled.

Scalar folds pass replacements through later stages in order. Queries
requiring source positions retain the staged projection.
The two romanization modes share a dictionary. Romanize and Emoji use the
same contextual edits for plain and projected text. A generated separator
belongs to the source scalar that emitted it. An existing space retains its
own source range. Generated tokens at rule edges contribute boundary guards.

Emoji protects its mapped characters during Delete and Normalize. Romanize
with Emoji drops invisible modifiers before deciding whether to emit a
separator. Diacritic removes combining marks before the first spaced stage,
then folds accents in the resulting text, including generated emoji names.
Prefix sharing and the necessary-substring filter account for these dependencies.

Delete also supplies a companion view without deletion, and literals are compiled without the
Delete stage so punctuation in rules remains searchable. For example, `ab&a-b` on
`中a-b` obtains `ab` from the deleted view and `a-b` from the original. Both project
to source bytes 3..6.

For pure Delete, unconditional literals unaffected by deletion retain all original
occurrences and endpoints. When all terms meet this condition, the deleted view can
prove thresholds, conjunctions and vetoes alone. Alternative-only queries retain the
raw early exit. A single literal containing a deleted character needs only the raw
view. Guards and combined pipelines require separate analysis.

For multiple groups, the input plan can build a necessary-substring filter for at
most 64 rules when a nonliteral group and romanization are present. The
[filter](matcher_rs/src/views/mapping/required.rs) selects one required positive
segment per rule and includes a two- or three-scalar substring of every alternative
in every eligible view. At most 32 distinct pipeline and substring pairs are
allowed. Keys containing spaces in Romanize or Emoji views bypass this filter
because adjacent characters determine separator placement. Composed scalar mappings update shared prefix masks in one source pass. A
miss proves no rule can match. A possible hit or non-BMP scalar falls back to exact
evaluation.

Otherwise, for distinct rule pipelines, an optional identity group indexes parsed
terms together, subject to a limit of 524,288 original postings. For inputs up to 64
bytes, a source transformation check can prove all views identical. One scan then
supplies the evidence without counting the same view twice. A possible change or
failed optional build keeps separate views.

With separate groups, a short source unchanged through Delete can skip a combined
Delete pipeline already covered by its companion. Pure Delete can own rules alone
and must remain eligible.

[Shared prefixes](matcher_rs/src/views/prefix.rs) cache the longest common ordered
prefix for each family of pipelines with the same first stage. Skipping unchanged
stages must preserve the cached prefix relationship. Position queries share only the
first projected stage. Bounded prefix probes can find an early literal hit before
materializing a full view. A miss must preserve matches crossing the cut. Eligible
Normalize indexes fold ASCII during search when the mapping guarantees equivalent
output.

## Search backends

| Shape | Preferred scanner |
| --- | --- |
| One literal | `memmem::Finder` |
| Small dictionary, up to 100 literals | Byte DFA when within budget |
| Eligible CJK literals with independent characters or dense starts and a common suffix | Character Daachorse |
| Large disjoint ASCII dictionary | Byte Daachorse |
| Other groups or failed specialized construction | Automatic Aho-Corasick |

Selection uses sorted UTF-8 literals. The DFA estimate counts trie states beyond
shared prefixes and uses byte classes to estimate transition stride. The primary
budget is 10 MiB of transitions and the pattern limit is 32,768. Folded estimates
include both ASCII letter cases. For plain ASCII dictionaries above the small
dictionary threshold, a selected DFA receives a longest pattern first. This
gives its greedy byte prefilter more choices than a short lexical first word.
The compiler applies the same swap to packed results before assigning offsets.
Rule IDs and position tie-breaking remain independent of construction order.

For an all-CJK-start dictionary, character scanning requires at least 128 literals
and each must be in the BMP with a CJK initial and at least half CJK scalars.
The planner first looks for four literals with disjoint byte sets. Unrelated
characters often share a leading UTF-8 byte, so a second greedy pass checks for
four literals with disjoint scalar sets. This heuristic only selects the index.
A common final non-ASCII scalar can also enable a character index for dense
initials. Mixed dictionaries outside the DFA budget can use character or
byte double arrays when the respective eligibility checks pass.

Character scanning may skip leading ASCII only when no pattern starts with ASCII. A
common final scalar can locate a candidate region in long input. The scan rewinds by
the longest pattern and rounds down to a UTF-8 boundary. The [NEON pair
filter](matcher_rs/src/search/pair.rs) on little-endian AArch64 can reject
impossible starts for up to 1,024 patterns beginning with two three-byte scalars.
Its 4,096-entry table permits collisions and the exact scanner verifies survivors.
It costs 8,320 bytes. A common final scalar takes priority.

Plain dictionaries use one index for every output shape. A primary DFA can
serve eligible exhaustive lanes and batches. Other backends enumerate
matches directly using the same index as early-exit queries.

## Query goals and evidence

| Query | Completion |
| --- | --- |
| `is_match` | One rule proven, including veto checks |
| `find_any` | One proven rule ID |
| `find` | No remaining proof can beat or invalidate the winner |
| `match_ids` / `match_ids_into` | Every satisfied ID delivered once |
| `find_all` / `find_all_into` | Earliest source interval for each satisfied rule |

The [query evaluator](matcher_rs/src/query.rs) separates candidates from final
proofs. A later veto can invalidate a candidate. ID queries skip position
projection and read IDs directly. Both paths count veto occurrences within
a view and apply a completed veto across the rule’s eligible views. Position
queries also retain the earliest interval and the threshold end separately.

Packed literals each have a fixed byte width. Their earliest end also gives
their earliest start, so ID and position enumeration share the same dense-index
deduplicator. For general rules the positional evaluator merges intervals by
rule across all eligible views before excluding vetoed candidates. A first-only
query may keep just the winner from a literal group. Full enumeration must
retain a proof for each of its subscribers. Neither query enumerates every
combination of occurrences.

Direct postings serve unconditional single-positive rules with threshold one,
including alternatives. General evaluation saturates occurrence counts at their
thresholds and merges satisfied segment IDs across views. Boundary guards are
checked in the searched view.

For high subscriber fanout with vetoes, an anchor plan selects the least-shared
required term per rule. It requires unconditional single-term segments with
threshold one. The scanner records terms once and checks all positive and negative
evidence for nominated rules. Non-positional queries keep
local nominations separate from verified dictionary IDs. Existence queries stop
at the first verified nomination. Neither path needs per-rule veto slots.

A [mask plan](matcher_rs/src/compiler/masked.rs) can
handle 4–64 rules in one view with up to three positive columns and one veto column.
Alternatives share a column and unused positive slots start satisfied. Intersecting
positive columns and removing vetoes yields the result. Guards, repeated thresholds,
wider conjunctions and position queries use other paths.

[Position proofs](matcher_rs/src/query/position.rs) are ordered by original `(start,
end, rule ID)`. A proof spans its required positive evidence. Earliest
ending alone does not guarantee earliest starting. For plain double arrays,
compilation marks earliest-ending hits within each literal that have a nonzero
start. An unmarked first hit cannot lose to an earlier containing match. Otherwise
the maximum pattern length bounds further scanning.
[Projection](matcher_rs/src/views/projection.rs) maps transformed spans to half-open
source byte ranges.

For a single raw rule with one unguarded, non-repeated literal veto and at least
4,096 input bytes, positive completion can trigger a separate veto scan starting at
the first possible veto position. Position queries finish the window that can
improve the range. A veto observed at its boundary still disqualifies the rule.

## Batch execution and concurrency

```mermaid
flowchart LR
    B[batch methods] --> K[Calling thread batch kernel]
    P[par_batch methods] --> R[Rayon pool]
    R --> A[Independent chunks]
    A --> K1[Batch kernels]
    K --> O[Ordered output slots]
    K1 --> O
```

[Independent DFA lanes](matcher_rs/src/search/lanes.rs) overlap dependent table
lookups on one core. Eligible exhaustive inputs of at least 4,096 bytes are
processed in blocks of up to 8,192 bytes. Four lanes scan each block, warming up
with at most one byte less than the longest pattern length. Each lane owns hits by
end offset. A bounded hit buffer overflow resumes ordinary overlapping iteration.

Batch lanes start each document at the initial state and refill when a lane
finishes. Existence and any-match queries retire a lane on its first hit. Exhaustive
queries track distinct rules per document. No match crosses document boundaries.
Long exhaustive inputs can use the single-document scanner.

`batch_match_ids_into` accepts the same string slices as `batch_match_ids` and
replaces the caller's result and row-offset vectors. Most scans append each
row directly to one reusable vector. Eligible DFA lanes finish out of order, so they stage up to 64 rows
and drain them in input order. Staging can allocate and nested output may be
faster for short DFA scans. Row offsets always count results.
`batch_find_all_into` uses the same layout for positional rows. It appends each
document's proofs directly, with a fresh evidence epoch for each document.

The optional `parallel` feature exposes `par_batch_*` through the current Rayon
pool. Ordinary batch calls remain single-threaded. Small batches below 16 documents
or a single-worker pool use the sequential kernel. Output slots preserve document
order. Applications can select a pool with `pool.install(...)`. Matcher creates no
private pool.

## Memory and performance

[Thread-local scratch](matcher_rs/src/query/scratch.rs) uses epochs to avoid
clearing all rule slots on each query. Deduplication compares four inline IDs. On the
fifth distinct ID it promotes to a bitmap with a generation per 32 IDs.
Promotion advances the generation, so a new document only resets the words
it touches. On wraparound it clears all retained words. At 100,000 IDs the
bitmap payload is 25,000 bytes per promoted set, excluding spare capacity. Successive transforms reuse two text
outputs, each retaining up to 32 KiB of text and 4,096 source spans per thread.
Exhaustive rule order is unspecified. All public `*_into` methods replace their
output, retaining vector capacity for reuse. Batch methods use internal
append helpers to build rows.

The optional Rust `diagnostics` feature exposes `heap_bytes()` for benchmarks. Measure construction peak and
per-thread scratch separately. More indexes and filters trade build time and memory
for lower query cost. Early-exit queries favor short probes and the primary scanner.
Exhaustive scans can exploit independent lanes. Input checks help most when they
avoid expensive transformations on misses.

Compare identical inputs, toolchains and settings with `just bench-quick`, `just
bench` or `just bench-full`. Check result fingerprints before interpreting timings.
`just bench-batch` separates single-query latency, single-thread throughput and
parallel scaling. Speedup is parallel throughput divided by single-thread batch
throughput. Efficiency divides speedup by worker count. `just profile CASE QUERY 3`
provides CPU samples. The [suite runner](matcher_rs/benches/suite/runner.rs)
shares fixtures, proof checks and query closures across timing and profiling.
All timed queries use the same calibrated sampler, including the separate batch
scaling report. Build and query validation happen outside timing intervals.

Every input ID, kind, transform and source text is checked against the built
dictionary. Synthetic mixed workloads also compare each document against
independently generated IDs for conjunctions, vetoes, counts and single terms.
They cross three dictionary sizes (1,024, 8,192 and 32,768), three normalized
fractions (0%, 25% and 100%) and three hit densities. The rotating suites use
eight independent copies of one dictionary. The distinct suites omit a different
eighth of its terms in each copy. Each iteration visits every document with
every dictionary, and the proof combines all eight validated fingerprints.

The separate `instrumentation` feature records plan choices and observed work.
Timing, CPU sampling and allocation profiling use builds without these counters.
`OverlapInputBytes`, `ProbeInputBytes` and `BlockInputBytes` are bytes presented
to the respective APIs. Calls can nest, skip prefixes or stop early, so their
sum cannot measure memory traffic. `VisitorStops` and `StopEndBytes` describe
callback exits and the sum of their end offsets within searched views.
`BatchTransitions` counts actual lane transitions. Transform counters distinguish
bypasses, individual materialized-stage attempts and changes, fused passes
and prefix probes. `Max*Slots` and `MaxBitmapWords` are maximum capacities
observed at those storage sites, not total thread memory. Mask, anchor and
general evidence counters represent separate execution paths.

A change to scan layout can affect workloads that never select the new path. Repeat
baseline and candidate in alternating order, include early and late hits, and
compare construction and memory separately. Check a mix of short and long documents,
single and rotating dictionaries, and both sparse and dense output.

## Extension guide

- Assign a new public bit and execution position in [flags.rs](matcher_rs/src/views/flags.rs).
  Preserve source projection for deletions and expansions.
- Update input identity checks and necessary-substring mappings whenever a
  transformation can change text. Unknown cases must fall back to exact evaluation.
- Add scanner selection only with explicit eligibility checks and a working general
  fallback. Preserve overlapping hits, lexical IDs and UTF-8 byte offsets.
- Keep evidence semantics independent of scanner order. Check explicit counts,
  guards, vetoes, cross-view evidence and positional ties when extending an
  evaluator.
