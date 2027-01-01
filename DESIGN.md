# Matcher architecture

A matcher shares immutable indexes across threads. Queries borrow thread-local
scratch space on demand and collect only the evidence their results require.

## Search engine dependencies

Matcher builds and queries its own search indexes. Commit `808cd346`
introduced the dense DFA, `2315688e` replaced the last external
Aho-Corasick fallback, and `0001c87a` replaced daachorse with byte
and scalar XOR double arrays. The `aho-corasick` crate still provides
an independent reference for overlapping matches in the search tests.
Cargo can compile development dependencies for tests and benchmarks
even when the measured code uses only Matcher.

Compare the production and development graphs from the workspace root.

```sh
cargo tree --locked -p matcher_rs --all-features -e normal,build
cargo tree --locked -p matcher_rs -e dev -i aho-corasick
```

## Data flow

```mermaid
flowchart LR
    R[Rules] --> B[Builder]
    B --> C[Compiler]
    C --> P[Query plans]
    C --> I[Search indexes]
    T[UTF-8 input] --> V[Select or transform views]
    P --> V
    V --> S[Scan]
    I --> S
    S --> E[Evaluate rule evidence]
    P --> E
    E --> O[Boolean, IDs or original ranges]
```

[Matcher](matcher_rs/src/matcher/mod.rs) owns the public builder and result containers.
[Query](matcher_rs/src/query/mod.rs) runs compiled plans and owns per-thread buffers.
[Syntax](matcher_rs/src/syntax/mod.rs) defines expressions and boundaries.
[Views](matcher_rs/src/views/mod.rs) can borrow input, stream transformed bytes
or materialize a projection that maps hits back to the original UTF-8 bytes.
[ASCII dispatch](matcher_rs/src/views/ascii/mod.rs) selects a supported kernel.
The transform map determines which bytes may be removed.

For a single transform bit, the compiler generates a prefix table keyed by
the UTF-8 lead byte and the upper three payload bits of its next byte. ASCII
keys cover every successor. AVX-512 VBMI, AVX2 and NEON use this table to skip
unchanged prefixes. Each candidate still gets an exact scalar lookup.
A dense block or unsupported backend resumes at the first untested character.

For masks with no ASCII keys, the remaining scan can skip eight bytes at
a time. Only a byte starting with two high bits set can begin a non-ASCII
scalar. A word with several such starts returns to ordinary UTF-8 iteration.
A lone start is decoded in the original text, even if it crosses the word.

For normalization, separate mask bits identify non-ASCII input keys and
non-ASCII output. For example, a fullwidth letter can map to an ASCII
letter. Once the first edit lowercases an ASCII letter, the absence of
non-ASCII keys in the remaining text proves that bulk ASCII lowercasing
preserves every source offset. This works even for mixed UTF-8 input.

For the first literal hit, streaming and shift scans can already stop
early. When normalization still requires a projection of a non-ASCII
document of 4–16 KiB, the scanner tries to settle the answer on the
first 64 bytes. The longest possible remaining match must lose on start
or end, including ties after expansion. Otherwise the full scan runs.
Longer inputs use the existing two-step prefix search.

## Compile once per dictionary

```mermaid
flowchart TD
    A{Can raw literals form a packed index?}
    A -->|Yes| B[Pack unique literals and derive covered rules]
    B -->|Remaining rules| C[Group by transform and deduplicate terms]
    A -->|No| C
    C --> D{What proves a match?}
    D -->|Unconditional literals| E[Literal subscribers]
    D -->|One group without vetoes| F[Direct evaluation]
    D -->|Counts, vetoes or shared evidence| G[Check veto, mask and anchor plans]
    G -->|No shortcut applies| H[General evaluation]
```

[Compiled](matcher_rs/src/compiler/mod.rs) owns either a packed dictionary
or a general program. A packed dictionary can own one general remainder.
The remainder cannot contain another packed dictionary. A main hit settles
a witness. For the earliest match, a competing remainder can improve the
original range or break a tie by ID. Exhaustive queries also need covered
rules after a main hit. They release the packed scratch borrow before
querying the remainder.

[General compilation](matcher_rs/src/compiler/build.rs) admits rules in
stable ID order, builds the indexes and then specializes literal plans.
A rejected joint index discards its fact numbering before independent
groups are built. A joint index that replaces those groups and an
auxiliary combined index can both cover folded input. Only the latter
keeps the separate indexes for early witnesses. Compilation, single
queries and batch planning share this distinction through
[`folded_proof`](matcher_rs/src/compiler/input.rs).

The parser appends accepted segments to one buffer and reuses its condition
and veto lists across expressions. A single alternative fits in the segment.
General rules share one string of original rule text, with an end offset per
rule. Keeping that text separate from transformed literals preserves the
spelling returned by `rule(id)`.

The [compiler](matcher_rs/src/compiler/mod.rs) interns equivalent segment
conditions as shared facts within compatible transform scopes. Each rule is
nominated from a positive fact with minimum posting fanout. The query
then checks the remaining positive and veto conditions, including their thresholds.
Occurrence counters saturate at their requested 32-bit threshold. Rules
sharing a nomination form a linked list. Dictionaries with unique nominations
need no link array. Shared facts let separate groups and merged views
contribute to the same proof without counting the same condition twice.

For positions, a fact with a single nominee can carry the output ID,
one remaining required fact and one veto. The query can then emit the
interval without loading the rule or following its term offsets. More
conditions or multiple nominees use the original lists. A fact with no
nominee still contributes to other proofs. ID queries keep their own
posting layout. See [position measurements](scripts/perf/positions.md).

The compiler selects
[existence and evaluation plans](matcher_rs/src/compiler/plan.rs) separately.

A single expression group on the original text can send hits directly
to the evaluator. The query checks local masks and anchor eligibility
before taking this path. Position queries reset their ranges, while
witness and ID queries reset their proof bits and nominations. Each
view still starts its own counts. Joined scans also settle their view
selection before the general projection loop.

For `is_match` and `find_any`, a rule with no veto can finish as soon as
its last fact arrives. A nomination with just one missing fact records
that fact and the rule in a small direct-mapped table. The query verifies
the full fact ID before returning. Collisions can delay a proof, so every
nomination still participates in the final check. One word tracks live
entries and clears them together when the query restarts.

Raw expressions and one scalar transform can share an index when the
transform preserves every raw term. Each original occurrence then survives
in the projection. The scanner verifies its source bytes before delivering
raw evidence, so a fold cannot invent a raw match. Guards use the neighbors
in the corresponding text. The two scopes retain separate counters.

A dictionary with independent raw and normalized expressions may keep
one combined index for complete results alongside the original indexes.
This also works when one scope consists entirely of direct matches.
A full query still needs results from both scopes. Keeping the original
indexes lets a witness stop on a direct hit. Replacing both originals
with one index requires expressions in both scopes. Two direct scopes
retain their literal plans. See [asymmetric scans](scripts/perf/asymmetric.md).
With stable spellings the combined index checks raw occurrences directly.
The witness query can still stop in the first scope. A completed raw
scan also settles its vetoes because each rule in this pair belongs to
one scope. A companion view can contribute more evidence to the same
rule, so it cannot make that decision independently.

For raw spellings changed by nondeleting normalization, full scans can
use the merged index budget for normalized keys. A hit must reproduce
the raw spelling in its original source range. A partial expansion cannot
pass because that exact source spelling produces only the matched bytes.
Equal normalized keys retain separate postings and guards. A normalized
key with too many distinct source spellings falls back to the independent
groups, using the existing fanout limit. A witness query can share the
remapped scan when the input fits in its first 128-byte window. A
source-aligned scalar index can instead probe up to 512 bytes, the same
whole-input budget as the ASCII case check. A contributing edit still
projects only the unprocessed suffix and its overlap. Longer inputs
keep independent early exits. Only stable raw words use the uppercase
shortcut.

Ordinary expression position scans retire a spelling in the current
view once an occurrence passes every subscriber's guard and each
required count has been reached. The existing position state and
per-view bitmap suffice. Other spellings remain eligible to improve
a fact's first span. See [retirement measurements](scripts/perf/retirement.md).

Complete mixed literal queries can retire each spelling independently.
When the first 64 bytes contain non-ASCII data and the input is shorter
than a block, an available normalized scalar index delivers source spans
directly. If an edit breaks alignment, replay the projected view from the
start with the same set of retired postings. This preserves hits crossing
the edit without counting a prefix twice. A failed raw spelling check
leaves that posting live for a later exact occurrence.

Single normalized expressions and joint dictionaries can use the
same position collector when the folded index preserves source offsets
and word boundaries. Keep the source spelling check for raw subscribers
and stop delivering a spelling only after its subscribers settle.
Direct proof and anchor plans keep their own stopping rules.
See [position measurements](scripts/perf/positions.md).

For short inputs the folded automaton can also prove a witness on
the source. Each transformed key must be stable. Raw subscribers
check the original spelling and raw boundaries. Transformed guards
look at the outer characters of the neighboring replacements. A rule
without vetoes can succeed as soon as its last positive fact arrives.
When only ASCII case changes, the scan has seen every occurrence and
can settle the remaining rules. Any other edit could supply a missing
term or a veto. An inconclusive scan then discards its evidence and
restarts with projection. The source attempt is limited to 512 bytes,
or 128 bytes if a raw spelling needs remapping.

When at least half the remapped keys start outside ASCII, we can fold
normalization into the scalar trie's label table. A transition preserves
the source byte width. A nonempty replacement containing no dictionary
symbols resets the state, even when it expands. A complete match therefore
has the same byte length in the source. Raw postings check those bytes
directly. Transformed guards inspect the adjacent replacements, including
the last or first character of an expansion.

An edit that could contribute a symbol while changing the alignment
switches to the projected view at the first such scalar. Keep the prefix
evidence and project only the suffix plus one maximum spelling width and
a left neighbor. Suppress hits ending in the prefix, so counts survive
the transition exactly once. Large inputs keep the interleaved byte DFA
when available.

For direct literal rules, `is_match` and `find_any` can use the same
scalar labels to answer a normalization query in one pass. A terminal
proves a rule immediately. Reaching the end without one proves absence.
A relevant expansion or width change sends the entire input to the
ordinary view search, preserving matches across the edit. A companion
that also deletes characters must still run its own pipeline.

This plan applies to multiple keys including non-ASCII text without
an ASCII-folded index. Entirely ASCII inputs and inputs starting with
64 ASCII bytes keep the byte filters. For inputs of 4096 bytes or more,
literal witnesses and earliest matches can still use labels to finish
early. A three-byte SIMD probe can skip an impossible prefix when the
word initials and their normalization preimages fit the filter.
When more than eight different lead bytes are needed, early answers
may [share filter bits](scripts/perf/normalized-starts.md#sharing-bits-across-initial-bytes)
if the table still rejects enough byte triples. Each candidate remains
a scalar boundary and is verified by the trie. With separate lead bits,
complete literal queries can reuse the suffix if it fits the projection cache.
A retry projects just that suffix and restores its source offset. Longer
residual views and expression queries retain their block plans. See
[normalized starts](scripts/perf/normalized-starts.md).
It adds a 128 KiB label table when a scalar trie is available, sharing
its transitions and pattern IDs. Otherwise the compiler tries to build
a scalar trie alongside the ordinary index. Unsupported keys retain
the ordinary search.

For aligned literal witnesses below 4096 bytes with only ASCII
spellings and an ASCII-folded DFA, a source hit already proves a
rule. With up to 16 spellings of at least three bytes and an
unfiltered DFA, a
[96-byte nibble table](matcher_rs/src/search/filter.rs) can skip to
the first possible source hit. Each letter admits both cases. Even
a shared bucket requires an ASCII first byte, so the suffix begins
on a UTF-8 boundary. The DFA verifies from that point, using
independent lanes only if the remaining input can accommodate the
overlap. Before splitting, probe up to the longest spelling so a
match at the first candidate can finish in one lane. A miss still
needs the original input because normalization can create an earlier
hit. See [query cost attribution](scripts/perf/query-attribution.md).

For complete ID and position results in one normalized literal view,
the compiler distinguishes rules with one spelling from rules with
alternatives. Below the lane threshold each spelling supplies its
first interval once. When every rule has one spelling this also
settles every alias. Use source offsets directly on aligned scans.
Classify the entire short row once so a late non-ASCII
character cannot be hidden by an ASCII prefix. If an expansion requires
a transformed view, reuse the spelling set across the retry. IDs only
need the transformed bytes. Positions map the first hit of each new
spelling back to its source range. See
[short normalized queries](scripts/perf/short-views.md).

For raw and normalized alternatives with at most 64 local rules,
[compile a subscription mask](scripts/perf/literal-masks.md) per spelling
within the table budget. Union the masks across hits and any projected
retry. IDs only need one expansion of the final word through the selected
view's rule map. Where first positions settle, expand only newly set bits
and project the interval once for those subscribers. Else compare original
intervals with the ordinary postings. A [literal subscription](scripts/perf/literal-subscribers.md)
stores the global ordinal used for membership alongside the public rule
ID. Both fit in 32 bits because rule IDs are unique. Queries can emit
a result without reading a separate rule record.

For other [short row membership](scripts/perf/short-membership.md),
keep the low 64 ordinals in one word. Higher ordinals use the sparse
set, so one isolated high hit does not grow a bitmap. The selected
view determines which keys are needed.

* Direct queries track spelling ordinals. A first hit delivers every
  subscriber of the spelling.
* When each spelling has exactly one subscriber, alternative IDs can
  track just global rule ordinals. Several spellings can prove the
  same rule. Positions can do the same when the first interval settles.
  Each new rule needs at most one projection. Keep visiting suffixes
  even when the current rule is already present.
* With shared spellings, alternative IDs track both spelling and rule
  ordinals to avoid repeating the subscriber walk. For positions that
  require comparison or have shared spellings, track spellings and use
  row offsets to locate results.

The sets survive retries on the projected view. With
[alternatives](scripts/perf/shared-alternatives.md), complete IDs
can stop as soon as every rule in the selected view has a witness.
An ASCII subset can have fewer rules than the dictionary but still
uses global rule ordinals. When positions can improve, compare the
original (start, end) pair for each distinct spelling. An alternative
that ends later may start earlier. Update the corresponding output in place
after checking both the current row boundary and the public ID. This
allows reuse of the row index without clearing it. Competing views and
single-rule alternatives keep their ordinary evaluation plans.

A single raw literal group with alternatives uses the same short
collectors. Select the original group before checking ASCII eligibility.
A reduced ASCII group can also use the identity pipeline, but omits
Unicode spellings needed on the original row. Raw queries can feed
the entire UTF-8 row directly to the index and use byte offsets as is.

For [early completion](scripts/perf/settled-alternatives.md), search
the strict interior of each spelling in the existing index.
A posting for the same rule prevents the proof. Limit visits to the
group posting count and keep comparing positions if the budget runs
out. Scans ordered by end visit longer ties first. Probes ordered by
start visit shorter ties first. In either order a later interval can
improve a previous one only through strict containment, since mapping
back to the source preserves the order of each endpoint. Once the
compiler rules out containment, positions can stop at the last missing
rule. Source probes still have to rule out relevant edits first.

When the initial filter needs shared bits or does not fit, stable
normalized literal groups
can instead compile a second index probing the first two scalars. For
complete results within the projection cache, a SIMD check excludes
edits capable of supplying a dictionary character. The remaining edits
are nonempty separators, so exact source ranges suffice. For ID queries
with alternatives the scanner may first deliver stable source hits. Only
an incomplete set needs the edit check and a possible normalized retry.
Positions require the check first because an edit may yield an earlier hit.
Short rows use the same source scan decision and feed the selected
collector directly. All three scans share spelling ordinals, so the
source probe need not restart the query or discard completed ID proofs.
The ordinary index stays in end order for projection and deletion scopes.
See [the source probe comparison](scripts/perf/normalized-starts.md#source-probes-for-complete-results).

Standalone normalized rule masks can check boundary guards on these
labels. Use the normalized edges of neighboring scalars for each hit.
A relevant projection invalidates an unfinished proof and triggers a
fresh scan of the prepared view. See [guarded masks and threshold
progress](scripts/perf/progress.md).

Independent normalized expressions with complete target tables can
also use these labels for positions and packed counts. Each guarded
count checks its neighbors in the normalized alphabet. A projection
barrier discards the temporary count row before retrying the whole
view. Positions keep their prefix and resume across the edit.
See [independent counts](scripts/perf/independent-counts.md).

The same labels support `find`, `match_ids` and `find_all`. For `find`,
the first report may come from a suffix. Follow the live prefix until
its start can no longer beat the current winner. A relevant edit during
that decision requires the projected search, even after a suffix hit.
For all results, the first occurrence of a spelling has its earliest
source range. Keep the bitmap of delivered spellings or rules across
the retry so that matches crossing the edit can still contribute.

A complete scan can benefit from independent byte lanes or a byte filter
even when the scalar trie wins on early hits. For dictionaries whose
initials all occupy two UTF-8 bytes, the compiler marks an existing
byte DFA as eligible if its longest key fits the lane overlap. At the
evidence block threshold, a dictionary-specific check can establish
that normalization preserves every possible occurrence. In that case
the query sends the original bytes directly to the DFA. Otherwise it
continues with normalized scalar labels. No additional table is built.

For a single transformed group of direct rules with multiple spellings,
the compiler checks whether each rule needs a non-ASCII character.
All supported transformations preserve the ASCII alphabet. If the
check succeeds, ASCII input needs no scan of the dictionary. The
proof uses the compiled alternatives, since a source spelling can
normalize to an ASCII key.

For a single normalized literal group, removing rules that require a
non-ASCII character may leave a dictionary eligible for ASCII case
folding. The compiler keeps that reduced index alongside the original
one. It retains global rule numbers and resolves case in the scanner.
No transformed view is needed once the input is known to be ASCII.
Long witness queries keep the original group so an early answer never
requires checking the whole document first. A batch checks each row
before using the reduced index. Non-ASCII and long rows use the
ordinary single-query path.
See [mixed dictionary measurements](scripts/perf/language-review.md).

The scalar walk can also finish a full query for stable spellings.
On long scans its bitmap of completed spellings stays live across the
switch to projection. Both scanners use the same pattern ordinals.
A later occurrence of the same spelling may be skipped only after
every subscriber has passed its own spelling, guard and count tests.
A failed check keeps the spelling live. Other alternatives retain
their own bits.

Joined scans that need a normalized view can also fold UTF-8 bytes in
parallel on x86 with AVX-512 VBMI, BW and F. Generated tables certify
two-byte case pairs whose scalar values differ by 32. Each accepted
pair flips bit five in the continuation and increments the lead if
needed. A pair spanning two blocks carries one continuation edit into
the next block. ASCII capitals fold in the same pass. Source offsets
remain valid. Any other possible mapping receives a scalar check.
A replacement that preserves scalar count and UTF-8 width owns its
entire source range, even across blocks. Its continuation bytes cannot
belong to a vectorized pair. A change to either count or width discards
the partial copy and runs the general projection before scanning.

The compiler checks each rule for a mandatory positive condition whose
alternatives all contain non-ASCII text. If every rule has one and the
pipeline preserves ASCII, both kinds of joined scan can dismiss an ASCII
input before building a view. Vetoes cannot provide this proof.

When every spelling is stable under normalization and contains only
non-ASCII characters, the compiler can ignore edits with nonempty ASCII
output. Neither the edited scalar nor its replacement can participate in
a spelling, and each separates the surrounding runs. The folded scanner
can keep original offsets and check raw guards on the source. A transformed
guard can observe even an ASCII substitution. For a standalone normalized
view, a generated mask marks non-ASCII replacements and substitutions
whose first or last word class differs from the original. If this bit is
absent throughout the input, the original boundaries also suffice.
See [long normalized queries](scripts/perf/long-normalization.md).

A shared expression index can probe six- or nine-byte UTF-8 prefixes
when every counted condition has just one spelling. The probes visit
starts in order, so the ends of each fixed spelling also advance in order.
Threshold-one alternatives take the minimum start and minimum end
independently. Multiple spellings that share a counter still need a
scanner that orders all ends. A selective SIMD pair filter can skip
the initial part of the text before the first possible prefix.

Standalone independent expressions can use the same start-ordered
index when a continuation filter is available. It verifies the four
continuation bytes of two leading three-byte scalars before comparing
the complete spelling. Direct position queries disable the end-based
cutoff on start-ordered scans because a later start can improve the
completion of an earlier conjunction. For short raw batch rows, the compiler can
retain an auxiliary dense DFA to interleave documents. The prefix
scanner still handles longer rows in the same batch.
See [independent prefix queries](scripts/perf/independent-prefix.md).

A stable prefix dictionary can sometimes rule out the entire
normalization pass. This requires nonempty replacements and no
transformed boundary guards. The compiler collects the source scalars
whose replacements contain any dictionary symbol. On backends with
at least 32 filter rows it tries to encode their first three UTF-8
bytes in the existing SIMD tables. A dictionary symbol outside the basic
multilingual plane, a key shorter than three bytes or too many distinct
lead bytes prevents that plan. With an empty set the original text
is always sufficient. Otherwise the filter probes inputs of at least
128 bytes. Only a complete negative scan can rule out projection.
Collisions, early exits and shorter inputs keep the ordinary check.

Eligible expression groups can also probe the first four bytes of each
spelling in parallel. The compiler assigns each prefix to
one of eight buckets. Twelve tables cover the ordered pairs of distinct
byte positions. A start survives only if one bucket admits all twelve
pairs. Clearing the ASCII case bit during lookup preserves both cases.
It can create false positives for punctuation and UTF-8, so the scanner
checks the whole spelling with the index's actual case policy. Raw guards
and exact source checks still run in the evaluator.

Every start reaches the evaluator at most once per spelling. Counts shared
by different spellings retain their end-ordered scanner. Position queries
disable the end-based stopping rule while using the prefix filter. Dense
candidate runs return to the regular index at the first unchecked start,
rounded forward to a UTF-8 boundary. On full blocks only sparse tables
with at most two spellings per table row retain this plan. Denser tables
switch to buffered lanes. Ordered evidence can also use all six lanes
when it has at least 128 bytes and two pattern widths per lane.

On long, full scans, projection preserves the order of each spelling's
starts and ends.
A bitmap lets the scan skip projection and delivery after one occurrence
passes every subscriber's spelling and boundary checks and satisfies
its threshold. Each alternative remains independent. A counted fact
sees every required occurrence.

An earliest range may start at any positive condition, including a
non-nominating term or the first occurrence of a count. For raw and
non-erasing normalization scopes the compiler can map each such fact
back to its owning rule. The index accepts a dictionary when at least
three quarters of the positive uses have a unique owner whose proof
needs at most one more literal lookup. Secondary spellings are interned
by fact. The existing shortcuts handle single rules, single spellings
and direct-majority dictionaries.

For a joined DFA scan, a verified positive fact that proves a rule on
its own bounds the start of the winning match. The scanner visits hits
in order of projected end. Once the earliest possible source start of
any remaining hit strictly exceeds that bound, every contender already
has a positive occurrence at or before the bound. Only those occurrences
need to extend the mask. A later start still contributes to counts and
vetoes, including when a longer spelling starts earlier but finishes
later. Preserve equal starts because a single source character may
expand to multiple matching spellings. A 63-bit spelling mask summarizes
these dependencies. Collisions keep extra work alive. An empty mask ends the
scan. Only `find` can discard this evidence. Complete results still need
rules that start later.

At 1,024 source bytes and above, the query can probe a 128-byte head.
Each participating index supplies a lower bound for unseen starts.
Subtract the maximum spelling width from the projected length, then
map that offset back to the source. The strict bound leaves room for
a right guard and excludes ties inside a scalar expansion. Unresolved
or discarded owners lower the bound to their own start. At most four
distinct owners are retained. All scopes contribute before any owner
can win.

The source start, provisional end and rule ID give a lower bound on
each candidate's result. A required term or second occurrence can only
increase the end. A veto can exclude a candidate. A secondary lookup
uses its own scope and permits overlaps. Only a transformed lookup
needs a full projected view. If no candidate wins strictly before the
unresolved bound, the regular evaluator runs with clean evidence.

A witness query can settle a positive rule before projecting the whole
document. The compiler records whether any rule in each expression
group can succeed early. When every rule in a group has a veto, the
witness scan can buffer hits and evaluate nominations after the scan.
Shared folds also skip partial projections in that case. A dedicated
single-veto plan can still check the veto separately.

For unguarded presence tests with ASCII folding, the scanner can consume
an unchanged prefix directly. It checks raw spelling on demand. The next
scan overlaps at most one pattern width, rounded to a scalar boundary.
A repeated fact is harmless here because no subscriber counts occurrences.
The scanner still needs both sides of a cut when any boundary is guarded.

An aligned folded scan shares each hit's interval and boundary class
across both scopes. Check raw spelling once per hit. A single visitor
handles position evidence and complete batch IDs. Short position scans
and aligned batch rows remember completed deliveries for the first 64
pattern ordinals. Later occurrences of the same spelling cannot improve
either endpoint in this ordered view. Only mark the spelling after every
subscriber passes its guard, raw check and threshold. Keep each alternative
live independently. Higher ordinals take the ordinary delivery path.

Threshold-one ID scans can also share this visitor. Keep the existing
long exhaustive scan and limit the extra input probe before a witness
to 512 bytes. First-position queries that still need a counted or
remapped proof horizon retain the projected scanner.

For stable joined keys the dictionary owns its normalized scalar labels.
Reuse an existing scalar trie where possible. Otherwise a non-ASCII
dictionary without a folded byte index can build a second trie. This
lets guarded and counted position scans use the same labels as rule masks.
The first relevant width or spelling edit switches to projection with
overlap. Ignore occurrences already owned by the unchanged prefix.

For bounded patterns and nondeleting normalization, the scanner
retains the evidence as it advances through successively larger windows.
It overlaps the source by a crossing pattern and its left neighbor. Each
window defers hits on its final scalar until the right neighbor is known.
Assigning hits by source end keeps every expansion and occurrence in a
single window. Other transforms and longer terms restart from the full
input after an inconclusive prefix. A veto can still arrive at the end.

For eligible normalization dictionaries, the automaton folds ASCII case
in its byte classes. If the input needs no other normalization edits, it
can be searched directly. ASCII case changes preserve boundaries and
offsets. A raw candidate still has to contain no uppercase ASCII, since
raw spellings are stable under normalization. A non-ASCII normalization
key requires a projected view even when its replacement is entirely ASCII.
The key check returns the suffix beginning at the first such scalar. The
projection lowercases the preceding bytes in place after copying them,
then applies the ordinary edit iterator to the suffix. The copied prefix
keeps its original offsets. Literal ID queries use the same split and
append the suffix directly to the text buffer without recording spans.
For a first match in a long normalized view,
the existing short prefix can settle the answer before that full check.
Streaming scans already check ASCII when deciding whether to run.

This plan excludes token spacing, companion views, direct-only groups and
long raw terms. For repeated terms, the compiler considers local anchors
before deciding whether to keep the shared index. When both groups
need shared evidence, several identical conditions can reduce to one
fact per scope. The compiler counts the distinct facts that a hit must
update. A long list of distinct updates still favors separate scans.
Very frequent transformed hits that fail raw verification can cost
more with a shared index. If a combined index cannot be built, the
compiler discards its partial evidence layout and builds the original
groups.

A self-contained expression group can use a [local anchor plan](matcher_rs/src/compiler/anchors.rs).
It nominates each rule from a low-frequency positive term, then checks its
remaining conditions. This plan is only available when the group has no
companion evidence and its postings are unguarded, single-owner conditions.
The compiler selects this plan before allocating shared evidence. Direct-hit
shortcuts and merged views still retain targets when they can bypass the
local plan. Position queries enumerate completed anchors in the sparse set of
active terms. The first occurrence and the occurrence reaching the threshold
already give both endpoints, so no second candidate list is needed.

For a witness query, the compiler selects when to deliver term counts.
A single positive condition can settle a rule immediately. A conjunction
without a veto can settle on nomination if the other counts are complete.
For those groups the buffered scanner delivers one small block early on
long inputs, then resumes full blocks with the same overlap ownership.
Pending nominations remain available for the final check, including rules
whose anchor appeared first. Groups with a veto on every rule and queries
that need all IDs keep the ordinary full blocks.

For eligible dictionaries, the [input plan](matcher_rs/src/compiler/input.rs)
merges all groups when a short input survives every transform unchanged.
On ASCII input, only deletion and case folding can act. The compiler checks
this against the generated maps and groups rules by those two flags. It keeps
the transformed terms and skips a rule if any required segment has no ASCII
alternative. Deletion and its companion still contribute separate evidence.
The [ASCII kernels](matcher_rs/src/views/ascii/mod.rs) detect uppercase
letters and compact alphanumeric runs on NEON, x86 and Wasm SIMD128. The
compaction kernel uses an eight-byte shuffle table and can report retained
runs with source offsets. Other mappings and short tails use the scalar
predicate.

The generated table stores a 16-bit mask for every Unicode code point.
It occupies 2.125 MiB of read-only data. A scalar lookup establishes exactly
which maps contain the character, including supplementary characters.
For compatible normalization pipelines, one walk applies deletion and the
first active fold at each edit. Only replacement text can require further
folding. Projection records the final output against the original input
scalar, even if a later fold expands or removes it. Context-sensitive stages
such as emoji naming still use the staged pipeline.

For Unicode input, reduced views keep romanization and digit pipelines
intact while collapsing compatible ASCII stages. The compiler retains a
reduced plan only when it removes a scan. Before using it, the query checks
that omitted stages cannot change the input. Normalization checks also account
for non-ASCII replacements. A fullwidth comma folds to ASCII and is safe. A
radical such as ⾒ folds to 見 and may need a subsequent variant fold. Early
queries defer the whole-input check on inputs of 4 KiB or more so a prefix
witness can still finish first.

When every group needs the same non-ASCII normalization check, one source
probe can select the pipelines for all groups. The compiler shares the
dictionaries and prepares both outcomes. An unchanged input can skip
normalization even on shorter prefixes. A potential edit retains the full
pipelines. At 4 KiB or more, keep the original groups for this check.
Even a query for every ID may finish within the first 64 bytes.

The [packed compiler](matcher_rs/src/compiler/plain.rs) derives simple rules
from main-index hits. A covered remainder needs evaluation only after a main
hit and only for exhaustive results. Other rules can compete independently.

## Choose a scanner

Packed scanners borrow literal bytes and offsets. Queries map pattern numbers
to rule IDs. A selective [prefix index](matcher_rs/src/search/prefix.rs) probes
six or nine bytes at UTF-8 starts and verifies candidates against the literals.
Eight adjacent hash slots share one chain head. The byte tags keep their
original resolution, so a negative probe never loads a chain. Positive
probes can require more comparisons. Chains retain literal order and the
planner rejects this index if a chain would exceed 64 entries.
The [split index](matcher_rs/src/search/split.rs) requires every literal to be
entirely ASCII or entirely non-ASCII. Exhaustive queries can scan runs, use a
joint DFA or make two passes when runs are fragmented. Each ID belongs to one
scanner, so two passes preserve its earliest occurrence.

Three filters share a [block scanner](matcher_rs/src/search/simd/mod.rs).
It visits candidates in order and hands the caller the first unchecked
start. x86 selects a supported backend at construction. Other builds use
the target features. Without SIMD the planner skips the optional filters.

| Backend | Starts per block | Byte-pair table rows | Literal count considered |
| --- | ---: | ---: | ---: |
| SSSE3 or Wasm SIMD128 | 16 | 16 | 17–48 |
| AVX2 | 32 | 16 or 32 | 17–48 or 17–96 |
| Little-endian AArch64 NEON | 16 | 64 | 17–192 |
| AVX-512 VBMI and BW | 64 | 64 | 17–192 |

[Independent windows](matcher_rs/src/search/window.rs) choose one anchor
per literal by trigram frequency and bucket size. For anchor `abcd`, the
[byte-pair filter](matcher_rs/src/search/window/pairs.rs) intersects bucket
masks for `ab`, `bc`, `ca`, `cd` and `db`. A match must keep its bucket bit
in every mask. Triples reserve a bit that accepts any fourth byte.
NEON indexes by `x + 13y`, AVX2 by `x + y`, VBMI by `x - 2y` and
SSSE3 and Wasm by `x - 3y`, modulo the row count. VBMI also tests `da`.
It assigns one anchor per available bucket each round, preferring
buckets where some of the required bits are already set. All eight
buckets are available when the dictionary has no triples. Collisions
only add candidates. The compiler sums the products of the mask
densities per bucket.
It requires an estimate below 1/48 and checks actual probe density
during the scan. The compiler counts entries as it chooses anchors, then
places them in contiguous buckets in a single pass. Scalar windows check
eight starts per block in source order, reusing each loaded key for exact
verification.

Dictionaries with no ASCII words can use the same vector anchors. They
still have to pass the mask and bucket density checks. If every literal
shares a UTF-8 lead byte, a vector-only plan caps the dictionary at the
detected backend's row count before trying smaller table layouts. A long
ASCII prefix still favors skipping whole blocks with the DFA. For batches
whose patterns all begin outside ASCII, the capped witness scan is only
useful when a long row has nearby non-ASCII input. Otherwise the full DFA
can reject ASCII rows directly.

AVX2 tries 16 rows first for up to 48 literals. Replicating the table
in both 128-bit halves gives one shuffle per pair. If the estimate is
too high or the dictionary is larger, the compiler tries 32 rows with
two shuffles and a blend per pair. Both loops test for an empty intersection
before extracting candidate positions. The CPU and table layout are fixed
before scanning.

For a short block, VBMI masks every load to the number of complete
starts and suppresses padding before visiting candidates. A pair filter
can use this path from 32 bytes when the first anchor is unlikely to
match. Other backends keep their full-block paths.

Boolean and arbitrary-ID queries can return on the first verified
anchor. The vector loop limits verification work in dense runs and
leaves only a possible final triple after a complete miss. An
earliest-match query also accounts for the largest anchor offset.
Exhaustive queries preserve the first span per ID.
Each entry caches the first and last four bytes, enough to verify literals
up to eight bytes without fetching the dictionary text. A dictionary sample
estimates verification cost. If local candidate density exceeds the budget,
the original scanner resumes at the first UTF-8 boundary at or after the
unchecked anchor minus the largest offset. The ID bitmap suppresses duplicates
in the overlap.

A contiguous [dense scan](matcher_rs/src/search/dense.rs) advances one
state chain four bytes at a time. It keeps all four states so that an
accepting block can report overlapping hits in end order. Candidate filters
can still skip unrelated runs when the cursor is at the root.

A byte prefilter can lose its advantage when most characters start with
one of its candidate bytes. For a sufficiently long slice, the dense
DFA checks a short leading sample and three samples distributed across
the input. Both halves of each later sample must contain a candidate
before it switches to ordered lanes. Queries that need only the first
accepting state can finish in the first 16 bytes before sampling farther
away. Sampling only chooses a scanner. Both paths check the full range
needed by the result contract.

An unfiltered dense DFA can deliver ID evidence from [four lanes](matcher_rs/src/search/lanes.rs)
as soon as a lane accepts. Presence queries and unguarded presence
masks keep this path below 384 bytes. Counted proofs and anchors can
still buffer a shorter block to keep updates out of the transition loop.
A local mask on an unfiltered DFA can use direct delivery on longer
rows too when every rule has a veto. The final veto then stops the
scan immediately. Each end belongs to one lane, including hits spanning
a split. When the caller needs ordered ranges, it drains hits in source
order instead. Earliest-start queries use the same ordered scan.
At the first accepting end, the lane still holds every live prefix needed
to refine the result. This keeps independent state chains in flight until
a hit, even when the query only needs one range.

When one DFA covers a long input, six lanes scan equal-width slices.
Exhaustive literal searches can use the same buffer on shorter inputs
from 128 bytes when each lane has room for two maximum-width patterns
and the dictionary is larger than the byte count of one ordered lane.
The latter condition keeps the ordered path for small dictionaries that
can finish after seeing all their terms near the start of the document.
Overlap covers at least the longest pattern minus
one byte and absorbs the division remainder. A witness can come from any
lane. Exhaustive queries assign each end to the first lane covering it.
The lanes buffer accepting states and end offsets within a shared 16 KiB
budget. Draining them in order defers suffix traversal until the block
fits. Consecutive identical states need one expansion for literal IDs
and first spans. Counted groups expand every visit. A full lane triggers
ordered replay before any result from that block has been delivered.
Earliest-start queries prefer available windows to avoid rescanning
positive blocks. Selective vector windows also handle long exhaustive
queries. A split dictionary builds a joint batch DFA only when it has
no window index. Otherwise all batch rows share the window index and
can resume with the split scanners.

[Search planning](matcher_rs/src/search/plan.rs) uses dictionary shape and
transition bytes to select a finder, DFA or double array. The DFA builder
counts distinct prefixes and budgets for a power-of-two alphabet. The actual
transition rows use the exact class count, rounded only to the block boundary
when sharing blocks.

Packed dictionaries of 2–16 literals of 3–64 bytes can use a
[three-byte candidate filter](matcher_rs/src/search/filter.rs) with a dense
DFA. A shared prefix finder takes precedence. When the DFA already uses
a selective byte search, the filter also admits two-byte words. These
accept any third byte in their bucket. The scanner checks exact spellings
and leaves the last possible two-byte start to the DFA. Other dictionaries
with two-byte words keep their parallel DFA lanes.

Each byte selects a mask of eight buckets. The first byte uses two
16-entry tables, one per nibble, so a digit such as `4` cannot stand
in for `t` in a dedicated bucket. For the next two bytes a 64-entry
backend (VBMI or NEON) indexes by the low six bits. Smaller backends
keep both nibbles throughout. Both layouts use 192 bytes per filter
and intersect all three masks. Bytes differing by 64 can still alias
in the later positions, and shared buckets can mix nibbles. Only a
full spelling comparison establishes a hit.

The filter skips an ASCII prefix when every word starts with a non-ASCII
byte. It preserves absolute byte offsets and starts vector scanning without
a separate scalar probe. If the backend cannot cover the input or too many
candidates survive, the DFA resumes at the first unchecked UTF-8 boundary.

For words beginning with two three-byte UTF-8 scalars,
the [prefix filter](matcher_rs/src/search/pair.rs) tests continuation-byte
pairs before checking the prefix tag. It considers up to 16 words per table row.
On SIMD backends with 64 rows (or 32 for up to 64 spellings),
a six-byte prefix can use the existing twelve
byte-pair probes on just the four continuation bytes. A real prefix
survives every probe in the same bucket. Final verification includes the
two lead bytes and the entire spelling. A dense run returns the first
unchecked start to the ordinary scanner. Immediate literal witnesses
keep the original lookup to avoid loading a block before an early hit.

For large dictionaries with non-ASCII initials, a scalar double array
can advance once per Unicode scalar instead of once per byte. Admission
depends on the share of non-ASCII characters, the BMP limit of the label
table, and the diversity of the spellings. If the words start with at
most three distinct UTF-8 lead bytes, a byte search skips unrelated
scripts and ASCII runs before the first possible start. A lead can never
match a continuation byte, so the returned offset is a scalar boundary.

When every initial occupies two bytes, a packed literal dictionary can
also keep a DFA with a 2 MiB transition budget. A short
query or one that can stop on the first hit still uses the scalar trie.
For complete scans of at least 256 bytes, the lead filter skips the
irrelevant prefix before the DFA scans the remaining bytes. Results
retain original byte offsets. Derived rules use the shared occurrence
stream and never allocate this extra table. The extra build cost is
paid once per compiled dictionary.

Small DFAs with many distinct initials can search for up to three interior
bytes if every literal contains one. The maximum selected offset bounds how
far to rewind. A shared non-ASCII initial also permits checking its last
UTF-8 byte. First-byte filters skip the rewind logic, and scans shorter than
16 bytes use direct transitions. First-match probes respect the same start
constraints as exhaustive scans, including skipping all-ASCII prefixes.
If a shared ASCII prefix is absent at the start of the text, a single-byte
search can reject a miss before the full prefix search. When a filtered DFA
also has vector windows, a nearby prefix or byte candidate favors the
windows. This sample only selects a scanner and never rules out a match.

The [DFA](matcher_rs/src/search/dense.rs)
copies completed failure rows and patches trie edges. Large fallback tables share
blocks of eight transitions. The [double array](matcher_rs/src/search/xor.rs)
places sibling edges by XOR and checks the parent on lookup. Its root children
are numbered by their byte or Unicode label. Both builders visit sorted prefix
ranges breadth first and link suffix outputs as each state is created.
For scalar alphabets the compiler can resolve every fallback in advance.
Each internal node gets one row. A leaf shares its failure row, since it
cannot extend a match. Ordinary transitions store the next row offset.
An accepting transition selects a report with the output chain and next
row. A direct terminal also stores the matched byte length. A first-match
query can then return without looking up the pattern and prefix depth.
An inherited output retains the original state so an earlier live prefix
can still win. The transition cells have a 2 MiB limit per scalar trie,
plus a 16-byte record for each accepting state on this build. Larger
tables keep the sparse walk. Both representations use the same input
labels, including the marker for a projection that changes offsets.

[First-match queries](matcher_rs/src/search/first.rs) use the live prefix depth
to stop once no earlier start can still win.

## Execute for the requested result

```mermaid
flowchart TD
    Q{Query goal}
    Q -->|is_match or find_any| W[Stop at one proven rule]
    Q -->|match_ids| I[Deduplicate satisfied IDs]
    Q -->|find| F[Keep the earliest proof across competing views]
    Q -->|find_all| A[Keep the earliest proof per rule]
```

For [packed literals](matcher_rs/src/query/literals/plain.rs), `is_match` and
`find_any` share a witness search. Only `find_any` translates the pattern to a
rule ID. Exhaustive queries share a scan because each literal has fixed width
and its first end gives its first start. When the scan owns a complete suffix
chain, it can stop at the first previously delivered pattern. Counted rules
still need every hit.

A [self-contained mask](matcher_rs/src/compiler/masked.rs) can settle a small
group without preparing shared evidence. When every term survives the
transform, a raw hit may already prove a rule without vetoes. A potential
veto still needs the transformed view unless the input was unchanged.
A dictionary folding ASCII case can also prove stable terms directly
when its local mask handles all subscriptions. Checking the mask already
accounts for conjunctions, so no separate first-pattern search is needed.
If the prefix contains non-ASCII bytes, resolve the view before scanning
to avoid replaying an entire document with normalization edits.
For a single normalized group the scalar trie can feed term IDs directly
into the same mask. A final witness may stop early. If an expansion needs
projection, discard the partial mask and replay on the complete view.
The scanner can return a retry signal without computing a source cut.
Position queries on these groups can use the same scalar labels with the
existing source-range scanner. It retains prefix evidence and resumes
with overlap at the first edit requiring projection. Keep the local anchor
plan when present because it can omit the shared target table.

For an unguarded, presence-only group with at most 64 spellings, the
compiler checks whether each spelling has exactly one target and its
fact ID equals the spelling ID. In that case the mask can also settle
positions on short aligned inputs. Save the first source span once per
spelling. After applying all vetoes, only surviving rules need the
minimum start and maximum end of their positive terms. A required
projection discards this local result before any emission and retries
the usual position path. See [position masks](scripts/perf/position-masks.md).

When neither group has a local anchor, an unguarded spelling can
feed both scopes in one pass if its distinct facts after sharing stay
below the anchor threshold. Many subscribers can consume a single
fact. Use this decision for complete scans independently of the ID
representation, including when the dictionary needs sparse counters.

For a source witness, the joined dictionary tries sufficient conditions
first. After checking the spelling and guard, a direct owner can return
its first subscribing rule immediately. Fact merging fixes ownership
before this ordering step. A later direct subscriber sharing an earlier
compound owner's condition still goes through normal rule evaluation.

For complete IDs, a joined raw and normalized dictionary can also use
four masks for up to 64 rules with at most three positive occurrences.
Each bit belongs to a single rule and scope.
Store one extra word identifying the raw rules. When folding ASCII case,
a spelling mismatch removes the raw bits from all four contributions,
including the veto lane. A later exact occurrence can still supply them.
Reordering the dictionary after normalization must move each spelling's
mask with its subscribers. For stable keys, a scalar label table can prove
the same conditions directly on the source. A relevant edit falls back
to ordinary joined evidence. Cache complete deliveries for the first 64
pattern ordinals in a separate word. A folded hit that fails a raw check
does not set its bit. Larger ordinals always update the masks.

A positive term requiring two occurrences can take the first two
lanes, leaving the third for a separate condition. One word marks
these rules. Advance the second lane from the previous first lane
before recording the current occurrence. This counts overlapping
matches and suffix alternatives independently. Only retire a spelling
after delivering every required occurrence in both scopes. Counted
vetoes, larger counts and multiple counted conditions in one rule
can instead use the packed blocks below. See [the measurements](scripts/perf/counts.md).

Stable unguarded spellings can sometimes use original offsets even
when normalization changes byte lengths. If every edited non-ASCII
scalar and its replacement both interrupt every spelling, retain the
source bytes and fold ASCII case alone. See the [separator proof and
controls](scripts/perf/separators.md).

When a spelling has guarded subscribers, compile the contributions
for all four combinations of left and right boundaries. An ASCII case
change preserves both boundaries. With stable scalar labels, use the
raw neighbors for exact rules and the transformed neighbors for
normalized rules. A later occurrence may have a different class, so
the spelling remains active.

For 65 to 128 rules with no counts or guards, the compiler can follow
the existing fact lists once to pack the contributions of each spelling
into eight words. Each four-bit field holds three requirements and a
veto. An inexact spelling contributes only the normalized fields.
The first 512 spellings have completion bits. Replaying higher ordinals
is safe because OR is idempotent. Larger rule sets keep the sparse
lists. See [fanout and boundary costs](scripts/perf/fanout.md).

The same eight words support unguarded counts for up to 128 rules
when the smaller masks cannot encode them. Each spelling contributes
its immediate row and selects a subset of up to 64 distinct counted
facts. Alternatives share a counter. A raw subscriber advances only
on an exact hit. Crossing a threshold delivers the fact to every
positive and veto subscriber and clears its live bit for the rest
of the document. A folded spelling can retire after an exact hit
once all its counters are complete. Scan every occurrence exactly
once until then. Each batch row starts with fresh counters. Larger
sets of counters use ordinary evidence. See [threshold costs](scripts/perf/thresholds.md).

A single raw or normalized group can also reuse packed counts.
Prepare its view once and treat all hits in that view as exact. This
input plan owns only the dense table. The temporary sparse lists
can be dropped after compilation. Unguarded counts outside the table
can consume every occurrence ID without reconstructing spans. Complete
ID queries emit the populated blocks directly. If a rule can win early,
Boolean queries retain the ordinary short-circuit evaluator. See
[independent counts](scripts/perf/independent-counts.md).

A single prepared view can resolve guarded presence conditions with
the four boundary classes above. Recheck neighbors on every occurrence.
For a witness, only a rule with no veto can be returned before the end.
For all IDs, evaluate the entire view unless every rule has been vetoed.
These boundary tables stay out of the ordinary aligned mask visitor,
which cannot check neighbors. See [single-view costs](scripts/perf/single-view.md).

When a counted view also has boundary checks, each guarded spelling
uses four contribution rows. Each row includes the unconditional
subscribers and the subscribers whose boundaries match that class.
The scanner selects one row per occurrence on the prepared text.
Rows share counter slots by fact, so aliases cannot double-count a
single occurrence. On long inputs only a completed class row can
retire. The same spelling may still matter with other neighbors.
The row budget applies after expansion. A joined view keeps guarded
facts in sparse lists because raw and transformed neighbors may
differ. See [counted boundary costs](scripts/perf/counted-edges.md).

When every rule has a veto, a complete packed row also answers
existence queries. Return any ready global slot, or conclude absence
if none is ready. Where an independent raw mask is cheaper, consult
it first. A raw success settles the query. After failure, two local
masks can finish independently. Otherwise try the packed row before
building a transformed view. A failed projection check leaves no
partial nominations. See [witness costs](scripts/perf/witness-costs.md).

A presence-only folded mask needs each scope's contribution only once. On full DFA
blocks without a start filter, deliver an ordered window at the beginning
and, if busy, at the end. These are actual proof updates. When each
384-byte window supplies at least 24 outputs, deliver the middle directly
from six parallel lanes. Otherwise buffer the remaining input in the
ordinary way. Repeat up to one maximum spelling width minus one byte
at each cut. The overlap can report duplicate hits because the masks
merge by OR. The raw check still uses the absolute source span of each
occurrence. Never use this unordered schedule for counts or ranges.
See [the scanner measurements](scripts/perf/scan-delivery.md) for
density changes within a document and the sparse controls.

A witness can use the same proof when every rule has a veto. A separate
exact index can still win after one scan, especially when common words
yield many folded hits. For stable folded byte dictionaries with such an
index, keep the exact scan unless a full ASCII block is available. That
block can amortize the joined scan and needs no Unicode normalization
probe. The block size is a scheduling heuristic. Ranges still need their
own evidence.

For stable non-ASCII keys with no transformed boundary checks, a
nonempty edit producing only ASCII cannot create a key or remove a
separator. Outside the short scalar scan, a tagged witness can scan
the source first and return the exact subset of a complete proof.
A normalized rule may still acquire a veto. If no exact rule succeeds,
reuse the source proof only after excluding relevant edits. Complete ID
queries check edits first because they need both scopes. See the
[paired tests](scripts/perf/source-proof.md).

When a combined index also has stable scalar labels, a witness shorter
than two prefix windows can use one scan for both scopes. The first
relevant normalization edit still hands off to the projected view.
At two windows the early witness path switches to progressive projection.
Keep the separate raw plan there so an early exact hit can finish first.

In a mixed expression query, a separate literal group can emit IDs as
soon as a distinct spelling appears if each rule has one posting and no
companion view. This includes multiple rules sharing a spelling. Rules
with alternatives or companions still use shared facts to deduplicate IDs.

A [shared scan](matcher_rs/src/query/joined.rs) can serve normalized and
deletion-tolerant rules together. A hit across a deletion proves only the
latter. For presence queries, a view with no relevant cuts needs only pattern
IDs. An ordinary scan still runs when a deleted scalar can contribute evidence,
as when ™ normalizes to tm. A split witness prefix retains enough source
information to replay the last partial word without splitting an expansion.

For `find_all`, two literal groups can reuse the ordinary dictionary on
a compact view if it contains every rule exactly once and no key needs a
deleted character. Check coverage before emitting any hits. Two bits per
spelling track ordinary and deletion-tolerant subscribers. A gapped hit
can precede a contiguous hit for the same key. Each subscriber receives
only the first valid occurrence, even when many rules share a key.
ID queries keep their existing scans, which can skip
repeated terms without inspecting gaps or reconstructing positions.

[Query execution](matcher_rs/src/query/mod.rs) nominates rules from shared
facts, then checks their remaining counts and vetoes before accepting a proof.
For complete literal results, a single active group with exactly one
posting per rule can emit the first occurrence directly. When a raw and
a normalized dictionary each have one spelling per rule, the compiler
can index their normalized keys together. Equal keys retain independent
postings. A raw posting checks the original source bytes before retiring,
so a normalized alias or part of an expansion cannot hide a later exact
match. Long inputs retain the existing tiled projection.

Position queries retain the earliest source span for each fact and combine the
spans needed by each rule. Positions use half-open source byte ranges. Ties in
`find` are resolved by start, end, then rule ID. Long transformed literal
queries can project scalar-local pipelines in overlapping tiles. One bitmap
covers the whole input so a literal is reported only at its earliest source
range. [Batch queries](matcher_rs/src/query/batch.rs) deduplicate hits per
document. [Search](matcher_rs/src/search/batch.rs) owns DFA state and
interleaves independent scans. For eligible literal batches with at least
four nonempty short rows, `batch_find` follows the first matching state only
while a later match could start earlier. Refilling a lane resets its state
and retains the same transition table. A single general literal group
can also use this scan with eight short rows when its dictionary accepts
raw bytes or folds ASCII case. Rows needing further normalization and
long rows use individual searches and keep their original output slots.
Pass a full tile of aligned rows to the DFA directly. Only tiles with a
fallback need a temporary slice of rows. For `batch_is_match` and
`batch_find_any`, a lane can retire on its first accepting state. Any
subscriber of that spelling supplies a valid witness.
For full output scans, keep the accepting state's suffix walk in a
[separate call](scripts/perf/literal-masks.md#where-does-an-empty-batch-row-spend-its-time)
to reduce register pressure in the four-lane transition loop.
When every rule has one spelling, the same aligned rows can interleave
complete ID and position scans. Deduplicate by pattern in each lane,
then emit every subscriber on the first occurrence. Reset the lane's
set at the first hit of a new document.
For alternatives, interleave IDs and any positions covered by the
compiler proof. Where subscription masks are available, keep one word
per row across lane refills. Retire a row once its word is full.
Otherwise each lane uses a bitmap with separate spelling and rule
keys. A repeated spelling can skip its entire suffix chain. A new
spelling of an already proved rule can still have a suffix that
supplies another rule. With [one subscriber per spelling](scripts/perf/short-membership.md#batch-suffix-delivery),
check the global rule first. Only record a spelling if the rule was
already present and the DFA has a suffix to visit. The first such
visit delivers the chain and subsequent visits can skip it. Shared
spellings still check spelling membership before walking subscribers.

Batches with at least eight nonempty short documents can also interleave
a self-contained expression DFA. The proof belongs to the row because
a lane may refill before the tile finishes. For a local unguarded
presence mask with up to 64 spellings, [batch IDs](scripts/perf/ascii-links.md)
record only the longest output at each accepting state in one word per
row. After scanning the tile, expand each recorded spelling and its
fixed suffix chain. A previously visited spelling ends the walk because
its entire suffix chain has already contributed. Stop a row as soon
as all spelling bits are set. If one spelling can veto every rule,
the compiler keeps immediate delivery so that the first such hit
can end the row.

The remaining local masks and scope-aware proofs update four masks as
each pattern arrives. A later spelling can still validate a raw suffix
after a folded-only hit. Visit all suffixes until every rule has been
vetoed or a veto-free local mask has proved every rule. Rows needing
projection return to the single-query evaluator and keep their output slots.

For positions or general evidence, each lane buffers accepting states
and end offsets in document order. The scanner holds up to 24 ends per
row in a 64-row tile. It delivers each suffix chain to the ordinary
counters and position tracker after the scan. On the 24th end the lane
retires. The consumer continues
from the saved DFA state and offset, preserving crossing terms without
scanning the prefix again. Documents needing projection or at least
384 bytes keep the individual plans. Independent prefix probes, local
anchors, direct-majority rules and witness-only calls retain their own
schedules. Shared raw spellings use the single-document position tracker
and its early stop bound. For presence-only IDs in a single view,
the same spelling needs one notification per row, even across the
transition from saved ends to the remaining input. Joined scopes retain
spelling checks because a folded match can precede an exact match.
Counts and guards still inspect individual occurrences.

For dictionaries with vectorized window filters, the planner samples one
row in each half of a batch. If both can use the vector scanner and their
first 32 candidate starts (or fewer on short rows) are clear, each row
uses its regular single-query path. Small vector dictionaries use the same
two sample positions for boolean and arbitrary-ID queries. If both rows
are long enough for a vector suffix and neither has a hit in the DFA
prefix, skip the batch prefix pass. Every row still starts at byte zero.

Boolean and arbitrary ID queries can stop anywhere. With a vector filter
on the interleaved path, the four cursors scan short rows completely and probe the first 16 bytes
of rows at least 128 bytes long. The result slots identify unresolved rows.
Their suffixes retain every possible crossing start and resume at a UTF-8
boundary. A final vector aligned to the right edge covers partial blocks.
Only previously untested candidates reach the verifier. Clustered false
positives make the verifier return control to the DFA.

Without a vector filter, a group that runs for 256 bytes without a refill
can finish long rows independently. The scanner checks the final 64 bytes
and then the interior with overlapping windows. It budgets the repeated
work against the row length and the progress already made. Wider patterns
keep the interleaved scan.

Once the batch runs out of new rows, one to three rows can remain. Each can use independent scans within that
document. Boolean and arbitrary ID queries split a tail only if the
ordinary split policy allows enough work after the probe. The probe
advances the current state by one maximum pattern width or 64 bytes,
whichever is greater. If no hit occurs, a six-lane scan can nominate a
suffix containing a witness. Ordered queries resume at most one pattern
width before the cut and ignore ends they have already delivered.

Exhaustive queries can also sample longer runs. The selector checks
up to two medium rows from the interior of each half of the batch. A clear
sample in both halves favors the per-document filter. Both plans run on the
complete inputs. Each new row starts with its first ID in the lane's inline
set. A fifth distinct ID activates a bitmap for that row. Each thread
retains its bitmaps across calls and shares the first lane's bitmap
with single-document queries. Each promotion starts a fresh generation.
Caller-owned output buffers are independent of this scratch.

[Stream selection](matcher_rs/src/query/stream.rs) chooses among the scans
allowed by the compiled plan. ID queries can skip source mapping. Position
queries map hits back to the input. Sampling can select a scan or reject
impossible views, but only a complete proof can stop a query early.

## Measure a fixed amount of work

Prepare the pinned data with `python3 scripts/perf/prepare_bench.py`.
Build the `panel` and `suite` benches with the same profile and toolchain for
each revision. Pass the unstripped executables to the Callgrind runner with
a fresh output directory for each run.

```sh
python3 scripts/perf/panel_ir.py "$PANEL" panel-dev
python3 scripts/perf/panel_ir.py "$SUITE" corpus-dev --focus corpus-dev
python3 scripts/perf/panel_ir.py "$SUITE" corpus-held --focus corpus-dev --holdout
python3 scripts/perf/panel_ir.py "$SUITE" mixed --focus mixed-rules
python3 scripts/perf/panel_ir.py "$SUITE" evidence --focus evidence
python3 scripts/perf/panel_ir.py "$SUITE" evidence-held --focus evidence --holdout
python3 scripts/perf/panel_ir.py "$SUITE" generated --focus varied
python3 scripts/perf/panel_ir.py "$SUITE" generated-held --focus varied --holdout
```

The panel reports three passes over each cell. The suite reports one build
or one pass over a document set with warmed buffers, excluding fixture setup,
validation, warmup and timers. It also supports `matrix`, `decisions` and
`batch`. Compare matching keys, proofs and unit counts in `ir.tsv`. Divide
suite `Ir` by `units` for cost per build or document. Instruction counts
describe work under Valgrind. Use native benchmarks separately for latency.

The opt-in [evidence suite](matcher_rs/benches/suite/evidence.rs) keeps
documents and vocabulary fixed while changing the rule structure. Compare
direct words, conjunctions with vetoes, a mixture with counts, and mostly
direct rules. These four shapes alternate raw and normalized spellings.
The `normalized-direct`, `normalized-links` and `normalized-mostly`
controls apply normalization to every rule in their respective shapes.
`compact-direct` also enables deletion on alternating normalized words.
Two further shapes reuse fixed normalized dictionaries on every input.
`commands` uses only the Chinese vocabulary, so ASCII documents measure
whole-group rejection. `bilingual` adds the banking vocabulary and
keeps those same documents eligible for matching. Compare these two
shapes separately from the four rule structures.
The six inputs cover short banking messages and Chinese commands, groups of
adjacent messages, chunks of up to 64 English words and whole prose
documents. The English chunks split a single token stream across document
boundaries. Count the chunks and whole documents as one source when
checking how well a result generalizes. Only the mixed shape combines
independent winners, repeated terms and vetoes in the joined scan.
Use `raw-only-` and `normalized-` with one-triple, all-range, bounded,
one-guard, mixed, mixed-range, boundary or mixed-boundary to isolate
a single pipeline with the same subscribers.
These generated combinations measure matching mechanics. Use `--focus evidence --holdout` to change the documents
without changing the dictionaries. Compare each shape to itself between
builds since the shapes return different answers.

For Chinese and English comparisons, report short messages and paragraphs
separately, with single queries before batches. Compare Chinese commands
and English banking messages at both lengths and check English prose for
a change in vocabulary. Give each language equal weight in the absence of
traffic estimates. Keep each language visible so an improvement in one
cannot hide a regression in the other. Other scripts check portability
and Unicode behavior. All scripts have the same correctness requirements.

The opt-in [varied suite](matcher_rs/benches/suite/varied.rs) crosses four
alphabets (ASCII, Cyrillic, Han and mixed Unicode), three rule families
(literal, folded and compound) and two dictionary sizes (32 and 2,048).
Each case interleaves three lengths with no injection, early, late and dense
injections. Accidental matches are allowed. Each set of 24 documents must
contain both misses and late hits. The held seed changes the dictionaries
and the documents. Both sets share the generator, so also check the pinned
corpora and structural stress cases.

Run the same harness against both engines, then compare the two outputs.

```sh
python3 scripts/perf/work.py before/ir.tsv after/ir.tsv
python3 scripts/perf/work.py before/ir.tsv after/ir.tsv --detail
python3 scripts/perf/work.py before/ir.tsv after/ir.tsv --profile mixed-fold-2048/find_all_into
```

The report pairs cells by name, checks metadata and proofs, and separates
construction, serial and batch results. The primary columns show the geometric
mean and median of candidate-to-baseline instruction ratios as percentage
changes. Each case has one vote per result contract (existence, earliest
proof, all IDs, all proofs). Serial collections use reusable outputs. The
tail counts and worst row include every API, including arbitrary witnesses
and allocating variants. A negative value means less work. There is no
assumed traffic mix. For held panel comparisons, pass `--held-panel` to
separate the repeated meal and hotel controls.

`--profile` uses the original adjacent `events.N` files and reports self
instructions per unit. It excludes inclusive call edges and checks the sum
against the recorded total. Inlining can move work between symbols, so check
the total alongside individual changes. Shared library work remains in the
total, including allocations made by APIs returning owned collections.

## Check time and throughput

Instruction counts cannot predict the cost of dependency chains, branch
misses or memory stalls. Cross-check material changes using the same
`--bench profile` driver built against each engine. For example, on Linux
with the pinned inputs installed, run

```sh
python3 scripts/perf/native_pair.py "$BASE_PROFILE" "$NEW_PROFILE" samples.tsv \
  corpus-dev/bank-normalize/find varied/mixed-fold-2048/find_all_into \
  batch/ascii-balanced-512/batch_find --blocks 8 --ms 20
```

The two workers share a CPU and keep fixtures and buffers alive. The faster
worker sets the common pass count during calibration. Blocks alternate ABBA
and BAAB. Each row records both the worker's process CPU time, including
pipe handling, and elapsed time inside the Rust loop. Queries count documents,
including every row of a batch. A native build sample includes destruction.
The script verifies units and proofs before writing any samples for the case.

The console reports the median change in CPU cost per unit, median absolute
deviation of the paired ratios, and the change in wall-clock throughput.
Lower CPU cost and higher throughput are favorable. Check both block counts.
Run the same executable on both sides to estimate local noise, especially
on shared hosts. Repeat inconsistent cases over longer windows before making
a performance decision.

The final columns show each worker's median CPU nanoseconds per unit and the 90th percentile
of elapsed time divided by CPU time across individual samples. Large ratios
can indicate scheduling delays. The two clocks cover slightly different
intervals, so this ratio can fall below one. The absolute medians show scale.
Use the paired ratios for comparisons because they preserve block order.
The raw TSV preserves pass counts and sample order.

For batch comparisons, keep the output lifetime identical on both sides.
This profiles every document in the case, including a partial last chunk.

```sh
python3 scripts/perf/native_pair.py "$NEW_PROFILE" "$NEW_PROFILE" chunks.tsv \
  corpus-dev/bank-normalize/batch_find@rows,batch:17 \
  varied/ascii-literal-32/batch_match_ids@rows,batch:8 --pairs 3
```

The two modes are selected as `batch_API@BASE,CANDIDATE:ROWS`.
`rows` collects single-document calls into a vector. `batch` uses the public
batch method. Both consume and drop one vector per chunk. Each worker also
checks the actual chunks against single-document results outside timing.
Use `batch,batch` for a revision comparison. Size must fit the case.
`--pairs` repeats calibration with fresh processes, reversing launch and
initial sampling order on alternate pairs. Each consecutive set of
`--blocks` blocks comes from one pair. Compare repeated process pairs as
well as individual blocks, since blocks share process state.

For either exhaustive API, `batch,reuse` compares fresh output with a
caller-owned vector of row buffers. To count allocations independently,
run the memory executable with a single mode, for example
`corpus-dev/bank-normalize batch_find_all@reuse:32`. The first measured pass
starts with an empty output vector. Fixture validation has already warmed
the matcher. The next pass retains the output buffers. A short final chunk
can discard some buffers, just as it does in an application.

To include the first allocation of thread-local matcher scratch, add
`--fresh-thread` after the query. For example, run
`memory corpus-dev/bank-normalize find_all_into --fresh-thread`.
Validation stays on the original thread. Both measured passes run on
one new thread. The `fresh` row includes the scratch and output buffers
needed for one pass through the fixture. The `reuse` row measures the
next pass with those buffers available. Thread creation and teardown
fall outside both measurements. The compiled matcher is shared and
the process has already loaded its tables.

For a summary, run the same selectors and options against an unchanged
binary, with identical modes on each side, and keep that run as a noise
control. Use a matching CPU and sampling plan for both files.

```sh
python3 scripts/perf/native_report.py samples.tsv --control unchanged.tsv
```

Each block compares equal work. The report takes the median log cost ratio
over blocks within a process pair, then the median across pairs. Within a
suite each fixture has equal weight in the geometric mean, even when some
fixtures have more queries or chunk sizes. Both columns report cost, so
negative values are favorable. A cell counts as lower or higher only when
all fresh pairs agree on both clocks beyond that clock's 90th percentile
absolute log drift in the control. This is a repeatability check. Related
rows, modes and dictionaries are correlated, and a new corpus can change
the conclusion. Review individual cells and scheduling delays as well.

Add `--clocks` to inspect the two clocks separately. Within each
four-slot block, sum the two visits to each side and divide elapsed time
by process CPU time. The report shows the median and 90th percentile of
these factors over cells after taking log medians over blocks and pairs.
The disagreement column compares the two factors within the same block,
then summarizes the absolute log difference as a multiplicative factor.
A value near one means that both clocks recorded similar relative changes.
Scheduling and differences in clock scope can move these ratios. The
diagnostic retains every block and leaves the cost estimates unchanged.

Add `--costs` to estimate how much total time changes when fixtures
differ in cost or size. The report separates single, batch and build
operations. It estimates the baseline time per pass from side zero,
taking the median over blocks and then over fresh process pairs. It
applies the paired cost ratio for each cell to that baseline. The `unit`
estimate divides each time by the fixture's units per pass. The `pass`
estimate replays each fixture once. Both average the selected APIs and
chunk sizes within each fixture before summing times across fixtures.
The largest baseline CPU share shows when one fixture drives a result.

To compare several candidates against a common workload mix, pass the same
frozen A/A files to each report. Keep the contemporaneous noise control
for each comparison.

```sh
python3 scripts/perf/native_report.py samples.tsv --control unchanged.tsv \
    --weights-from morning-aa.tsv --weights-from evening-aa.tsv
```

The reference runs must use the same fixture set, query contracts, chunk
sizes, CPU, sampling schedule, units and result proofs. Use the same
unchanged binary on both sides of every reference. The TSV format cannot
verify binary identity. This option implies `--costs` and takes median CPU
time per pass within each process, across processes in each file, and then
across distinct files. Byte-identical copies count once. The same CPU
weights apply to the CPU and wall cost ratios, so a preempted reference
worker cannot give its fixture extra weight through wall time alone. The
equal-fixture summary and the repeatability checks keep their usual meaning.
These two estimates describe sensitivity to the chosen workload mix.

For a quick instruction estimate on exactly the same unstripped
`profile` executable used by `native_pair.py`, count the warmed paired
query at two pass counts. For example, in a fresh output directory run

```sh
for passes in 1 5; do
  printf '%s\n0\n' "$passes" | valgrind --tool=callgrind \
    --collect-atstart=no --toggle-collect='*Paired*Profiler*query*' \
    --callgrind-out-file="ir.$passes" "$PROFILE" \
    evidence/bank-short-normalized-mostly is_match --paired
  grep -E '^(events|summary|totals):' "ir.$passes"
done
```

Check the same unit count and proof on each final output line and
positive, matching summary and totals for the Ir event in each file.
Subtract the one-pass total from the five-pass total and divide by
four times the unit count. This cancels the common warm-up and most
of the worker protocol. Timing output formatting can vary slightly.
Use the fixed-work suite above for isolated per-query counts.

Callgrind can expose a different instruction set to runtime dispatch. Check
the selected backend before interpreting an instruction delta as a change
to the native scan. For instance, hiding AVX-512 can affect filter eligibility
as well as the width of a vector.

### Checking placement sensitivity

Repeated trials of one executable keep its code layout fixed. When an
unrelated edit moves a hot loop and a control changes speed, try a second
control on x86-64 Linux. Pick a unique text symbol from `nm -CS` on the
profile worker, then run the following in each checkout with its own
Cargo target directory. Use a fresh output directory for each revision.

```sh
python3 scripts/perf/native_layout.py "$OUT" "$SYMBOL"
```

This uses a GNU-compatible `cc`, assembler, `nm` and `objdump`. It runs the
profile bench link four times on the same compiler output, inserting 0,
16, 32 or 48 bytes of unexecuted text before the Rust objects. Use the
workers only after the command succeeds and writes `layout.tsv`. It checks
that the entire selected function has identical bytes and shifts by the
requested amounts. Alignment or changed relocation bytes can prevent
that check from passing. Other code and data can move too, so the result
measures sensitivity to the overall layout.

When relocations outside the loop prevent whole-function verification,
inspect disassembly first. An explicit `--code-range START END` checks
only the half-open interval of symbol-relative byte offsets, in decimal
or hexadecimal. Select complete instructions covering the loop for
every worker, including the other revision. The manifest records
`verified_start` and `verified_end` for this narrower check. Function
length, name and address shift must still agree. A range match says
nothing about the excluded instructions or their relocation targets.
Check the byte interval across revisions separately before attributing
timing changes to placement.

Use `native_pair.py` first with `profile-0` against itself and then against
each of the three other workers. Keep the same cells, CPU and schedule.
For a revision comparison retain the original unpadded pair. Also pair
the four layouts by the selected function's address modulo 64 using
the two manifests. Report all four changes, their range and an equally
weighted mean of their log ratios. A sign change across layouts warrants
checking work counts and disassembly before attributing the timing change
to the algorithm.

### Comparing execution paths

A batch revision can improve on the previous batch method and still cost
more than collecting the same results row by row. To measure this gap,
first run a separate pilot with one baseline executable on both sides.
Use `@rows,batch:SIZE` and a matching `@rows,rows:SIZE` control with at
least two fresh pairs. Freeze a reference path per cell before measuring
a candidate.

```sh
python3 scripts/perf/native_report.py pilot.tsv --control pilot-aa.tsv --references plan
python3 scripts/perf/native_pair.py "$BASE_PROFILE" "$BASE_PROFILE" drift.tsv \
    --pairs 3 $(cat plan/control.txt)
python3 scripts/perf/native_pair.py "$BASE_PROFILE" "$NEW_PROFILE" results.tsv \
    --pairs 3 $(cat plan/samples.txt)
python3 scripts/perf/native_report.py results.tsv --control drift.tsv
```

The reference uses rows only where all pilot pairs show lower costs on
both clocks beyond control drift. Otherwise it uses the baseline batch
method. The candidate always uses batch. Only the new samples contribute
to the reported gap. The selection is specific to the pilot inputs. Keep
the ordinary batch comparison and evaluate on separate text as well.
