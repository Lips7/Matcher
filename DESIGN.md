# Matcher architecture

## Goals and constraints

Matcher compiles a dictionary into immutable indexes and evaluates UTF-8 input
against them. Queries do only the work needed to establish their result. The design
favors general workloads, bounded auxiliary indexes and predictable fallback paths.
The caller controls parallelism.

## Architecture

### Where decisions belong

| Question | Owner |
| --- | --- |
| What do the rules prove about legal scans? | [Group compilation](matcher_rs/src/compiler/group.rs) |
| Which evidence can settle this query? | [Query plans](matcher_rs/src/compiler/plan.rs) |
| Can transformed groups share a scan on this input? | [Stream selection](matcher_rs/src/compiler/stream.rs) |
| Which index and scan kernel suit these literals? | [Search](matcher_rs/src/search/plan.rs) |
| How do packed literals produce IDs and ranges? | [Packed queries](matcher_rs/src/query/literals/plain.rs) |
| How do transformed groups combine evidence? | [Literal IDs](matcher_rs/src/query/literals.rs) and [positions](matcher_rs/src/query/position.rs) |

Keep a decision with the module that has the facts to make it. Compile
dictionary facts once. Defer input-dependent costs to the point of use.
A sample may choose between equivalent scans. Only a proof may skip work
that could change the result. Keep shared choices behind one function and
keep goal-specific stopping and output rules with their consumers.

Use a parent Rust file for the shared types and entry points. Split out a
child module when it owns a cohesive decision or algorithm. Keep tests of
observable behavior in `matcher_rs/tests` and private invariant tests local.

Tune on development inputs and freeze the candidate before checking holdout.
Both splits reuse dictionaries and long-text sources. To assess generalization,
reserve a new source and independently chosen rules. Report short messages and
long documents separately. Synthetic edits and concatenated messages exercise
specific costs without implying a frequency in production.

### Data flow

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
The packed store owns its search plan directly. Its main index has one
pattern per distinct raw literal.

For dictionaries with unique IDs and at least 128 rules, the compiler
can keep the packed index with up to 20% exceptions by total rule count.
The compiler partitions these exceptions in place. Rules fully derivable
from raw hits stay with the main index even if other rules need a scan.
Only the remaining rules count toward the scan budget. Normalize literals
alone can use the full allowance. Other remainders have a smaller budget
of one rule per 512 inputs because they can require a second full scan.
Repeated raw literals leave the smallest ID in the main index.
Each positive alternative of a
raw exception must also have a lower-ID literal in that index. A proof
starts at one of these occurrences, so a literal always beats or ties
its span and wins any ID tie. Independent raw expressions retain the
shared general scanner. Transformed rules can compete from a separate view.

When each condition has one unguarded indexed term and a threshold
of one, including all vetoes, the compiler stores
pattern indices instead of building another scanner. Each rule is linked
to its least shared positive term. An exhaustive query records the output
slot of each first hit and nominates the linked rules. It checks nominees
after the scan so late vetoes still apply. Slot lookup verifies the rule ID
in the current output row, allowing reuse across documents and dictionaries
without clearing the slot table. ID queries need no source intervals.

For a separate general remainder whose positives are all covered, only
exhaustive queries with a main hit need that plan. Otherwise each plan
can supply a witness and
`find` compares their winners. For an unguarded Normalize literal group
without deletions, each output byte can consume at most four source bytes.
The main winner's start plus four times the maximum pattern length then
bounds the competing scan. At start zero, the winner's end suffices.
Disjoint rule IDs allow appending both result sets after releasing each
scratch borrow. Batch queries use this same per-document path for both
derived results and separate remainders. One sorted ID index covers all metadata.

Compilation separates three decisions.

- The existence plan chooses the path for `is_match`, from an original literal check
  to shared or separate views.
- The evaluation plan chooses direct postings, a single veto, anchors, masks or
  general evidence collection.
- The input plan determines which views need scanning for a particular input.

[Query plan selection](matcher_rs/src/compiler/plan.rs) runs once at build time. In
priority order, the evaluator uses unconditional literal rules, a single group
without vetoes, a deferred single veto, rule masks with optional positional
anchors, standalone anchors or general evaluation. In a mixed dictionary each
group whose rules have no companion view can choose masks for IDs and anchors
for positions independently. Groups with shared rules keep the general
evaluator so a later view can still contribute a positive or a veto. A
group containing only unconditional single-positive segments can point directly to
rules even when another group needs segment counters. Pattern IDs are local to an
index. Subscriber ranges map them to local rules or segments, and the group maps
local rules to dictionary-wide IDs.

A general group mixing direct and conditional rules keeps one search index. A direct rule has one positive segment,
a threshold of one, and no guards or vetoes. Any of its alternatives can
satisfy the rule on its own. The compiler enables speculative
queries when direct rules form a majority. They require a single group with
identity offsets, including ASCII input searched by a folded index.

For `find`, the earliest indexed occurrence bounds every possible proof.
If its first subscriber is direct, no other proof can have an earlier start,
a shorter end at that start, or a better rule tie. Otherwise the general
evaluator decides. For raw rules it resumes at the scalar immediately before
the earliest occurrence to preserve left-boundary checks. No positive or
veto term can start earlier. Block scans emit overlapping hits in end-byte order.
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
bytes, a source transformation check can prove all views identical. If shared
prefix processing already computed the source mask, this check reuses it.
The merged group contains each rule once. All positive and negative evidence
then belongs to the same view, so the compiler can omit cross-view segment
IDs and select masks and anchors directly on the merged postings. A possible
change or failed optional build keeps the original groups and their shared
evidence.

With separate groups, a short source unchanged through Delete can skip a combined
Delete pipeline already covered by its companion. Pure Delete can own rules alone
and must remain eligible.

Before grouping, the compiler removes a trailing Variant stage when every
term is unguarded ASCII and the mapping preserves ASCII runs. It can also
remove spaced Romanize when no replacement can contain any of the rule's
space-free ASCII terms. This proof includes vetoes. The compiler limits
these checks to 64 replacement-pool searches per dictionary and keeps the
declared transforms in rule metadata.

For Emoji alone or after an ASCII-preserving Variant stage, a group of
up to 64 unguarded, space-free ASCII terms can also rule out hits inside
replacement names. Unlike Romanize, Emoji can delete scalars and join
two runs. The group searches raw bytes only after excluding deletions in
the input and, where applicable, in Variant outputs. The build extracts
the third UTF-8 bytes of deleted scalars to avoid probing the shared
lead bytes of common emoji. When all deletions have a third byte and
there are three distinct values, `memchr3` filters candidates before
boundary checks and exact table lookups. Other tables use scalar lookup.

[Shared prefixes](matcher_rs/src/views/prefix.rs) cache the longest common ordered
prefix for each family of pipelines with the same first stage. Skipping unchanged
stages must preserve the cached prefix relationship. Position queries share only the
first projected stage. Local anchor plans use that projection too, so they can
recover source ranges without repeating the first transform. Bounded prefix probes
can find an early literal hit before
materializing a full view. A miss must preserve matches crossing the cut.
Appending text can add a separator belonging to the last source scalar.
For spaced transforms, a prefix settles the winner only when the earliest
possible unseen start is strictly later than the winning start. Eligible
Normalize indexes fold ASCII during search when the mapping guarantees equivalent
output.

## Search backends

| Shape | Preferred scanner |
| --- | --- |
| One literal | `memmem::Finder` |
| Small dictionary, up to 100 literals | Byte DFA when within budget |
| Plain dictionary with selective three-byte scalar pairs | Prefix index |
| Disjoint ASCII and prefix-eligible non-ASCII word sets | Per-alphabet scanners and an optional joint batch DFA |
| Other eligible CJK literals with independent characters or dense starts and a common suffix | Character Daachorse |
| Large disjoint ASCII dictionary | Byte DFA within budget, otherwise byte Daachorse |
| Other groups or failed specialized construction | Automatic Aho-Corasick |

The [prefix index](matcher_rs/src/compiler/plain/prefix.rs) takes 128 through
1,048,576 unique plain literals of 6–64 bytes, each starting with two
three-byte UTF-8 scalars. For N entries rounded up to a power of two it uses
32N filter bits, 16N bucket heads and one link per literal. Heads and links
are 32-bit indices. Construction falls back to the ordinary planner when
a chain would exceed 64 entries or all words end in the same scalar.
The six-byte filter requires at least min(1024, floor(count / 4)) distinct
first scalars. When fewer initials occur, a nine-byte filter can still
qualify with at least 128 initials, enough distinct first scalar pairs to
meet that same target and no literal shorter than nine bytes. It checks
only the nine-byte bucket, rejecting common two-scalar prefixes earlier.

Four adjacent starts can probe the six-byte filter independently. A possible
hit checks the six-byte bucket for short words and the nine-byte bucket for
longer words. Equal buckets are visited once. Each candidate must match the
original bytes exactly. Starts are visited in order and chains in lexical
order, so a matching prefix wins before any of its extensions. This supports
both first and exhaustive queries without building a second automaton.

Selection uses sorted UTF-8 literals. The DFA estimate counts trie states beyond
shared prefixes and uses byte classes to estimate transition stride. The primary
budget is 10 MiB of transitions and the pattern limit is 32,768. Disjoint
ASCII dictionaries of at least 16,384 patterns can use up to 32 MiB of
transitions to keep four-lane scans available. Each scan reuses an 8 KiB
stack buffer for up to 512 packed hits per lane. Folded estimates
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

### Early queries on large ASCII dictionaries

The [early index](matcher_rs/src/search/first.rs) supplements a plain ASCII
DFA when the built automaton exceeds 1 MiB and has no prefilter. The cutoff
separates a roughly 0.8 MB English case with inconclusive gains from a
roughly 3 MB case with faster first-position queries. It is a planner
estimate. The original DFA remains available for exhaustive scans and
interleaved batches. If either auxiliary build fails, all queries use the
original scanner.

* Existence and arbitrary ID share a compact double array. The compiler
  scans each word with the complete index and drops it if another word
  finishes strictly earlier inside it. That earlier hit always suffices,
  even if it is itself dominated by another hit. Suffix ties remain.
* Earliest position uses a leftmost-first double array. Words enter in
  lexical order so a prefix wins at the same start. The compiler reverses
  the DFA seed swap for insertion priority while preserving packed IDs.
  An earlier start can win even when another word ends first, so this
  scanner keeps the containing words.

On a long input the scanner tries the first 512 bytes serially. A miss
lets existence and arbitrary ID use [four interleaved DFA walks](matcher_rs/src/search/lanes.rs)
on the remaining bytes. Each window overlaps its neighbor by at least
the maximum pattern width minus one. An occurrence crossing a cut is
therefore fully present in a window. Any lane may return a valid ID.
No lane needs an output buffer or a worker thread.

Earliest position uses the same walks to skip empty 1 KiB blocks in order.
A probe result is final only when no word crossing the cut can start
earlier. The leftmost scanner resumes at the first block with a possible
hit, retaining the overlap and the original byte offset. Short inputs
and dictionaries with overlap at least a quarter block use the serial
leftmost scanner throughout.

### Planning for separate alphabets

The [split plan](matcher_rs/src/compiler/plain/split.rs) requires at least
two ASCII literals and a non-ASCII subset eligible for the prefix index.
Every byte of each word must belong to the same alphabet. Sorted UTF-8
makes ASCII ordinals a contiguous prefix. The compiler writes global ordinals
into the prefix chains, trading four bytes per ASCII word for direct access
to packed rules. A change of alphabet is a UTF-8 boundary and no
literal can cross it. A single mixed word invalidates the proof.

The compiler selects an ASCII scanner independently. It also retains a
joint DFA when the combined transition estimate fits the existing budget
and the DFA can interleave documents without a prefilter. This trades
construction time and memory for lower latency on batches of short texts.
Without a joint DFA, the ASCII side uses the same early-index selection
as a plain ASCII dictionary. If the joint DFA is available, long
exhaustive queries also use it when all four
initial 64-byte windows contain both alphabets. This avoids repeated
scanner setup on finely interleaved text. A failed ASCII existence probe
keeps the last maximum-width minus one bytes for crossing matches.

| Query | Work selected |
| --- | --- |
| Existence or any ID | Try an initial 512-byte ASCII probe on longer input, then stop at the first proven run hit |
| Earliest position | Accept a probe hit only if no longer word crossing the cut could start earlier, otherwise search whole runs in order |
| All IDs or positions | Use the local scanner on each run, adding the original byte offset for positions |
| Interleaved batch | Use the joint DFA for eligible batches with short documents. Long exhaustive rows use the single-document plan |

General-rule batches for existence and arbitrary ID queries borrow scratch
once per serial batch or Rayon chunk. Each document still starts its own
query. Literal batches keep their specialized early-exit paths.

If splitting fails, a mixed character index may still use the existing
auxiliary ASCII DFA for long runs when no word crosses alphabets. This
path also supports non-ASCII words too short for the prefix index.

Single-rule position queries use the same first-proof search for `find_all`
and `find`.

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

When each rule belongs to one group and each group has one unconditional
literal, one earliest interval per group supplies every subscriber.
The evaluator can skip the cross-view merge. With multiple literals, the
position evaluator expands a high-fanout posting list only on its first
occurrence per view. For a fixed literal, source ranges advance monotonically.
Other alternatives and views can still improve a rule's interval.

For a single space-free ASCII literal under spaced romanization, the compiler
marks the interned replacements containing the literal in a bitmap. Spaces
isolate replacements and ASCII passes through unchanged. An existence query
can accept a raw hit immediately. A first-position query also checks mapped
scalars before that hit. A substring inside a replacement covers its entire
source scalar. For 2–64 such literals, a 64-bit mask per replacement
identifies all matching terms. First-position queries break same-scalar
ties by rule ID. Exhaustive queries merge raw hits and first mapped hits in
source order. Guarded terms, phrases and compact romanization keep the
ordinary view evaluator.

For a literal group using only Delete or only Normalize, the compiler can
pack two or more distinct ASCII terms into one [Shift-And word](matcher_rs/src/views/mapping/shift.rs).
The terms may total up to 63 bytes. The spare bit lets an all-ones mask
represent a deletion. Each source scalar advances the active prefixes
directly, including every byte of a Unicode expansion. Only a term's first
hit needs a reverse lookup to recover its source interval. First-position
queries finish the scalar and check for surviving prefixes before stopping.
All-position and all-ID queries can advance two adjacent eligible groups
during one UTF-8 traversal. ID collection skips reverse lookups and keeps
the ASCII compaction path for Delete. ASCII Normalize inputs, existence
and arbitrary-ID queries keep the existing scanner.

For ASCII Delete inputs of at least 128 bytes, AArch64 NEON packs eight
bytes at a time after the first deletion. A 2 KiB shuffle table preserves
the order of retained bytes. The compiler checks that the generated map
keeps exactly ASCII letters and digits before enabling this path. Other
targets, incompatible maps and partial blocks use scalar compaction.
When input offsets still match the source, position queries reuse the
same compaction pass. Each contiguous run of retained bytes contributes
one source span, even when it crosses a vector boundary. Queries without
positions omit run tracking.

When the terms exceed one word, eligible ASCII literal groups can
[feed transformed bytes directly to their existing DFA](matcher_rs/src/views/mapping/stream.rs).
An unmapped non-ASCII scalar resets the search. A deletion preserves its
state. First-position queries finish the matching scalar and allow one
maximum pattern length for an earlier start or a tie. All-position queries
recover a source range once per distinct pattern. When one streaming
group covers every rule and each rule has exactly one posting, its first
occurrence settles all subscribers of that pattern. They can be emitted
directly without reserving one result slot per rule. Rules with multiple
alternatives still compare proofs before returning a range.
On long inputs, an ASCII sample in the middle favors the existing parallel
lanes for exhaustive Normalize queries and for Delete when the sample
contains no deletions. Sampling affects only plan selection.

For standalone Normalize scans on inputs at least one block long, existence,
`find_any` and all-ID queries share one 128-byte midpoint sample. A non-ASCII
byte favors streaming. The stream needs neither a normalized buffer nor
source ranges. A witness query can stop within an expansion.

Adjacent Delete and Normalize groups with streaming DFAs can share
one UTF-8 traversal. A deleted byte leaves the Delete state unchanged
and cannot re-emit its previous match. The query goal determines when
the two scans run together.

* All positions share the traversal for non-ASCII input. Each view owns
  a disjoint range in the pattern bitmap. On long ASCII input, compact
  Delete while recording source spans and search each view separately
  so eligible DFAs can use lanes. Short ASCII input keeps the individual
  stream decisions to avoid paying for a full source map.
* All IDs share the traversal for non-ASCII input. This avoids materializing
  transformed buffers even if a single edit falls outside a sampled region.
  ASCII input retains fast compaction and independent lane scans. Each
  group has disjoint fact slots, so repeated hits of a heavily shared
  literal walk the postings only once.
* With just these two groups on long input, existence and `find_any`
  can stop at the first hit. An ASCII prefix gets a joint 64-byte probe
  before checking the rest of the input. After a miss, restart at byte zero
  to retain crossing matches. Use the joint traversal for non-ASCII input.
  For all-ASCII input, search each view separately. When the existing
  four-lane scan is eligible, the first matching lane supplies the witness
  immediately, without buffering or ordering the other matches.

For the earliest position, the same two groups share one traversal on
long input, including ASCII. After the first match, finish both views of
its source scalar. Count a subsequent scalar only when it advances or
resets both searches, or when
Delete has no pending prefix. Once the longest pattern length is covered,
no later match can start early enough to win. Two root states settle
the result immediately. This requires non-erasing Normalize mappings.

When scanning views separately after a prior hit, a non-erasing Normalize
view only needs the bytes through the best start plus four times its
longest pattern length. Each source
scalar contributes at least one byte and occupies at most four. Delete
can skip arbitrarily long gaps, so this bound does not apply to it.

Direct postings serve unconditional single-positive rules with threshold one,
including alternatives. General evaluation saturates occurrence counts at their
thresholds and merges satisfied segment IDs across views. Boundary guards are
checked in the searched view.

For high subscriber fanout, an anchor plan selects the least-shared required
term per rule. Every rule in the group must belong to exactly one view.
The busiest term must have at least eight subscribers and the busiest
anchor must have at most a quarter of that fanout.
Segments have one unguarded term, with a common threshold across
subscribers of that term. The scanner counts once per term, nominates rules
when an anchor reaches its threshold and verifies all positives and vetoes.
A single positive with no veto can answer an existence query immediately.
The compiler puts such a witness first among its anchor subscribers and
records whether any term can finish the scan on nomination. When none can,
even existence queries may use exhaustive lanes. Each group decides separately.
Positions use the first start and the end that reached the threshold.
The projection preserves their order, so the evaluator translates just the
two endpoints of each accepted rule back to the source.
For `find` on long views with identity offsets, an exact-byte anchor plan
with at most eight shared, single-hit secondary terms can first try a
256-byte prefix. It checks at most eight nominations, looking up each
secondary term once across the whole view, including late vetoes. A
secondary term in the competing prefix, an unsupported count or a winner
too close to the cut sends the query back to exhaustive evaluation.
Rules with companion views retain general evidence aggregation.

A [mask plan](matcher_rs/src/compiler/masked.rs) can
handle 4–64 rules in one view with up to three positive columns and one veto column.
Alternatives share a column and unused positive slots start satisfied.
Unused rule bits start vetoed, so an all-ones veto column ends the current
group immediately. Other groups can still produce matches. Intersecting
positive columns and removing vetoes yields the result. Guards, repeated thresholds,
wider conjunctions and position queries use other paths. Only existence
queries with a veto-free rule need serial early exit. Other mask scans
consume pattern IDs from the same lane planner as anchor scans.
Masks and positional anchors use the same scanner when both apply.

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
end offset. Each buffered word packs a 16-bit pattern ID and 16-bit end within
the block. Position consumers retrieve the width from the DFA. ID-only
consumers can read just the pattern ID, including direct postings and
packed dictionaries above the 64-rule inline mask limit. Both use one
ordered scanner. On overflow, ordinary overlapping
iteration replays the warmup and skips ends already delivered.
For exhaustive group scans with a DFA prefilter, sample four successive
64-byte windows at the start. If this fails, sample four windows evenly
spaced across the second half to catch a dense tail after a sparse prefix.
Candidates in every window of either sample enable lanes, including when
most partial matches ultimately fail. The probe publishes no hits. Plain
dictionaries retain their prefilter because they can stop once all IDs
have been found.

For existence and `find_any`, a long literal view with an eligible DFA
can instead use four overlapping lanes across the whole view. Return
the first witness from any lane without buffering hits. Selective
prefilters retain serial search. A dedicated early index, when present,
still probes the start before splitting the remaining input. Queries
that need the earliest source position never use a lane's arbitrary
witness as their result. For an eligible DFA, they skip empty 1 KiB
blocks while retaining the longest pattern length minus one byte of
overlap. At the first positive block, ordered search resumes at its
start and includes the entire suffix. This preserves earlier starts
even when a shorter match finishes first.

Batch lanes start each document at the initial state and refill when a lane
finishes. Existence and any-match queries retire a lane on its first hit. Exhaustive
queries track distinct rules per document. No match crosses document boundaries.
Long exhaustive inputs can use the single-document scanner.

`batch_match_ids_into` accepts the same string slices as `batch_match_ids` and
replaces the caller's result and row-offset vectors. Most scans append each
row directly to one reusable vector. Eligible DFA lanes finish out of order, so they stage up to 64 rows
and drain them in input order. Staging can allocate and nested output may be
faster for short DFA scans. Row offsets always count results.
`batch_find_all_into` uses the same layout and staging policy for positional
rows. Lane offsets include any skipped ASCII prefix.

The optional `parallel` feature exposes `par_batch_*` through the current Rayon
pool. Ordinary batch calls remain single-threaded. Small batches below 16 documents
or a single-worker pool use the sequential kernel. For existence and any-ID
queries on raw packed or direct-majority plans, up to 64 documents totaling
at most 8 KiB also run serially. Output slots preserve document
order. Applications can select a pool with `pool.install(...)`. Matcher creates no
private pool.

## Memory and performance

[Thread-local scratch](matcher_rs/src/query/scratch.rs) uses epochs to avoid
clearing all rule slots on each query. The result vector grows through the
highest internal rule index touched by a proof or veto. A scan with neither
can leave the vector empty even for a large dictionary.
Deduplication compares four inline IDs. On the
fifth distinct ID it promotes to a bitmap with a generation per 32 IDs.
Promotion advances the generation, so a new document only resets the words
it touches. On wraparound it clears all retained words. At 100,000 IDs the
bitmap payload is 25,000 bytes per promoted set, excluding spare capacity.

Position evidence uses a [sparse set](matcher_rs/src/query/slots.rs). Each
thread retains a vector of entries and an index up to the largest touched
local ID. Entries contain the ID, so lookup can reject stale indices after
clearing the entries. This avoids hashing and keeps iteration proportional
to the number of distinct hits. A first hit with a high local ID can grow
the index even when few other terms match. Cross-view positive segments
have dense internal IDs. The same sparse storage merges their positions
and counts, while query epochs reject duplicate evidence across views.

Successive transforms reuse two text
outputs, each retaining up to 32 KiB of text and 4,096 source spans per thread.
Exhaustive rule order is unspecified. All public `*_into` methods replace their
output, retaining vector capacity for reuse. Batch methods use internal
append helpers to build rows.

The optional Rust `diagnostics` feature exposes `heap_bytes()` for benchmarks. Measure construction peak and
per-thread scratch separately. More indexes and filters trade build time and memory
for lower query cost. Early-exit queries can use short probes and compact indexes.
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
Both schedules measure existence, arbitrary ID, earliest position and the
two exhaustive queries with reused output buffers. Use the
[paired comparison](CONTRIBUTING.md) to isolate a query and report
same-binary variation alongside the candidate delta.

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
