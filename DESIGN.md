# Matcher 2.0 design

How `matcher_rs` works, from a table of rules to a match in the original UTF-8 input. Construction compiles a dictionary into immutable indexes and evaluation plans. Each query chooses how much of the input to transform, which occurrences to visit, and how much evidence to retain.

The running example follows one dictionary through the compiler and all four public queries. The same rules drive the Rust, Python, Java and C APIs.

## Table of Contents

- [Source Map](#source-map)
- [Running Example](#running-example)
- [1. Construction](#1-construction)
- [2. Query](#2-query)
- [3. Fast Paths](#3-fast-paths)
- [4. Finding the Earliest Match](#4-finding-the-earliest-match)
- [5. Batch API and Bindings](#5-batch-api-and-bindings)
- [Why It's Fast](#why-its-fast)
- [Transform Pipeline](#transform-pipeline)
- [Feature Flags](#feature-flags)
- [Performance Evidence](#performance-evidence)

---

## Source Map

| Responsibility | Source | Start with |
| --- | --- | --- |
| Public API, construction, thread-local state and batch dispatch | [lib.rs](matcher_rs/src/lib.rs) | `SimpleMatcherBuilder::build`, `SimpleMatcher` |
| Operators, alternatives, repetition and boundaries | [syntax.rs](matcher_rs/src/syntax.rs) | `parse`, `insert_segment` |
| Rule identity, view groups, subscriptions and plan selection | [compiler.rs](matcher_rs/src/compiler.rs) | `Compiled::build`, `Group::build` |
| Literal search, overlapping automaton scans and prefix probes | [search.rs](matcher_rs/src/search.rs) | `Index::build`, `Index::occurrences` |
| General evaluation and positional evidence | [query.rs](matcher_rs/src/query.rs) | `search_inner`, `first`, `SegmentPosition` |
| Queries over unconditional literals | [query/literals.rs](matcher_rs/src/query/literals.rs) | `any_literal`, `all_literals`, `first_literal` |
| Reusable counter and result storage | [query/slots.rs](matcher_rs/src/query/slots.rs) | `Storage`, `Slots` |
| Transform tables and source coordinates | [build.rs](matcher_rs/build.rs), [views.rs](matcher_rs/src/views.rs) | `Mapping::replacement`, `Projected` |

## Running Example

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 10, "foo&baz~spam")
    .add_word(ProcessType::Delete, 20, "ab&a-b")
    .add_word(ProcessType::None, 30, "bar")
    .build()?;

let text = "中a-b foo bar baz";
let hit = matcher.find_first_match(text).unwrap();
assert_eq!((hit.result.word_id, hit.start, hit.end), (20, 3, 6));
assert_eq!(&text[hit.start..hit.end], "a-b");
# Ok::<(), matcher_rs::MatcherError>(())
```

| Rule | Required evidence | What can still disqualify it? |
| --- | --- | --- |
| R10 | One occurrence each of `foo` and `baz` | A single `spam` anywhere in the raw view |
| R20 | One occurrence each of `ab` and `a-b` | Either segment missing from both eligible views |
| R30 | One occurrence of `bar` | Nothing after the first occurrence |

The raw scan can prove R30 before the Delete scan even starts. R20 wins the position query because it starts earlier in the original text. Appending `" spam"` removes R10 from the exhaustive result without changing the earliest match.

---

## 1. Construction

### 1.1 Normalize Rule Identity

`SimpleMatcher::new(&table)` accepts a nested map keyed by `ProcessType` and `u32` ID, including maps with custom hashers. `SimpleTable` stores borrowed strings and `SimpleTableSerde` stores `Cow<str>`. The table constructor feeds the same builder as `add_word`. A builder can borrow expressions until `build`, after which the compiled rules own their original strings.

The compiler rejects zero and unknown process bits. `ProcessType::None` is the explicit raw-text bit. Combining it with another transformation drops the redundant bit. The normalized pair `(process_type, word_id)` identifies a rule. Registering the same pair twice through the builder replaces the earlier expression. Avoid conflicting keys that normalize to the same pair in a hash table because iteration order is unspecified.

A sorted map establishes canonical rule order. Each rule receives a dense internal index. Two process types may share a user ID, so deduplicating by `word_id` would silently lose valid matches. Only at output does `Rule::matching` borrow the original expression and produce `SimpleResult { word_id, word }`.

### 1.2 Parse and Canonicalize Segments

`syntax::parse` splits the expression at `&` and `~`. Inside each segment, `|` separates alternatives. A leading or trailing `\b` sets a boundary requirement on that alternative.

- `color|colour&bright` requires either spelling and the word `bright`.
- `x&x` becomes one positive segment with threshold two. Overlapping occurrences count, so `aa&aa` matches `aaa`.
- `x~bad~bad` tolerates one `bad`. The second occurrence vetoes the rule.
- `x|X` under Normalize becomes one literal. A single occurrence cannot count twice when alternatives normalize to the same text.

Each alternative carries a mask over four possible combinations of left and right boundaries. Identical transformed literals combine their masks with OR. The scanner checks the bytes adjacent to the hit in the current view. ASCII letters, digits, underscore and non-ASCII bytes are word bytes. An edge between two word bytes fails the boundary test.

Empty alternatives, expressions with no positive segment, and literals that become empty during transformation fail construction with `MatcherError::InvalidRule`. The error retains the user ID and a `RuleError`. An empty dictionary yields `EmptyPatterns`.

### 1.3 Build View Groups

A view is the text obtained by executing a particular sequence of transformations. A rule normally observes the final view of its pipeline. A rule containing Delete also observes the pipeline with Delete removed. The compiler transforms the pattern with this latter pipeline so that punctuation in a pattern remains searchable.

For the running example, construction produces two groups.

```text
Group          Rule subscriptions    Indexed literals
None           R10, R20, R30         a-b, ab, bar, baz, foo, spam
Delete         R20                   a-b, ab
```

R20 has one rule identity. Both groups refer to the same two canonical positive segments. Each group owns local counters for those segments. This separation lets different segments succeed in different views while keeping repeated-occurrence thresholds local to a view.

A group deduplicates its literals before building the index. For each pattern ID, a range in `dispatch` selects a contiguous slice of `subscribers`. Each subscriber names a local segment and its boundary mask. The segment points to a local rule, and `group.rules` resolves it to the global rule index. This layout lets the scanner dispatch a hit without looking up the matched string in a hash table.

### 1.4 Select the Search Index and Evaluation Plan

A group with one distinct literal uses an owned `memmem::Finder`. Its occurrence loop advances one byte from the previous start to include overlaps. Multiple literals use Aho-Corasick with standard match semantics and overlapping enumeration. The default backend lets the library choose the automaton representation.

The compiler also records what an index hit can prove. If every rule needs one unguarded occurrence from one positive segment, a hit can identify a satisfied rule directly. Alternatives are allowed. A repeated segment, a boundary or a veto can require more evidence. Individual groups may still qualify for a single-literal shortcut inside a mixed dictionary.

`Compiled` owns the rule table, groups, physical indexes and plan decisions. `SimpleMatcher` shares this immutable structure through `Arc`. Clones share the compiled dictionary and borrow no data from the caller's input table.

---

## 2. Query

### 2.1 Choose a Stopping Condition

| API | Return value | Earliest safe stopping point |
| --- | --- | --- |
| `is_match` | `bool` | Any conclusive proof, even if the index does not identify the rule |
| `find_match` | `Option<SimpleResult>` | Any conclusive proof with a rule identity |
| `find_first_match` | `Option<PositionedMatch>` | No remaining candidate can outrank or invalidate the selected proof |
| `process` | `Vec<SimpleResult>` | All satisfied rules are known, once each, in unspecified order |

Empty text returns false, None or an empty collection. `is_match` first asks the compiled existence plan. Its fallback shares `find_any` with `find_match`. Neither needs source coordinates. `process_into` appends to a supplied buffer, so callers can clear and reuse its capacity between queries.

### 2.2 Scan the Raw View

In the example, the raw text starts with the three-byte character `中`. The first relevant hit is `a-b` at bytes `3..6`. R20 has satisfied one of its two segments. Then `foo` at `7..10` satisfies the first segment of R10.

At `bar` (`11..14`), R30 has a complete proof with no veto. The general existence search can return immediately. Exhaustive evaluation continues to `baz` at `15..18`. R10 now has enough positive evidence, but the evaluator must retain it as a candidate until it has checked for `spam`.

### 2.3 Combine Evidence Across Views

In the Delete view, the hyphen disappears and `ab` supplies the second segment of R20. Only a segment that reaches its threshold in a single view contributes to the cross-view count. A set of canonical segment IDs prevents a segment from contributing again in another view.

| Delete rule | Input | Result | Reason |
| --- | --- | --- | --- |
| `ab&a-b` | `a-b` | Match | Each view proves a different segment |
| `x&x` | `x!` | Miss | Each view has only one occurrence |
| `x&x` | `x!x` | Match | A single view already contains two occurrences |
| `ab~a-b` | `a-b` | Miss | A raw-view veto defeats the deleted-view proof |

For rules with no veto, the existence search can stop when the last required segment succeeds. For rules with a veto, `Scratch::proof` records a candidate and a rule-level flag records any disqualifying evidence. The final iterator filters vetoed candidates regardless of which view arrived first.

### 2.4 Reuse Query State

`Scratch` separates a query epoch, a view epoch and a fact epoch. A result slot belongs to the query, a repetition counter belongs to the current view, and a shared literal counter belongs to one fact-enabled scan. On first access in a new epoch, a slot behaves as empty. When an epoch wraps, the corresponding storage is cleared.

Dense vectors grow to accommodate a dictionary and are reused on the calling thread. The candidate list limits final enumeration to rules that reached their positive thresholds. Cross-view sets and maps track the additional state needed by compound Delete rules. This design trades retained per-thread capacity for fewer allocations. A large dictionary used by many worker threads can still make scratch memory significant.

`for_each_match` shares general candidate collection and veto filtering with `process`. Returning true stops delivery after evaluation. The callback does not allocate a result vector. A thread-local guard rejects reentrant scans from a callback and resets during unwinding. Collect results first if the caller needs nested queries.

---

## 3. Fast Paths

### 3.1 Boolean Proofs

`Compiled::literal_exists` dispatches using the plan selected at construction.

| Plan | Eligibility and work |
| --- | --- |
| `OriginalLiteral` | One raw group and one literal with a sufficient unconditional subscription. Search the input directly. |
| `Views` | Each rule can be proved by one unguarded hit. Stop on the first successful group. |
| `FusedViews` | A qualifying multi-stage group can probe a bounded transformed prefix. Other groups retain their regular search. |
| `General` | Evaluate segment thresholds, boundary guards and vetoes through the shared arbitrary-match path. |

The running dictionary needs the general plan. A dictionary containing only `bar` can use the first path. A dictionary containing only `bar~spam` cannot, even when `bar` occurs at byte zero.

### 3.2 Literal Results and Deduplication

For eligible dictionaries, `any_literal` returns the first proven subscriber. `all_literals` must also suppress duplicate output from repeated hits, different alternatives and the two Delete views. Its `Seen` set stores the first eight distinct IDs inline. The ninth triggers a reusable bitmap with one bit per internal ID. Queries with only a few hits avoid initializing a dictionary-sized bitmap.

A group with a single unconditional literal and one required hit per rule can prove every subscriber with one search. The compiler distinguishes a direct proof from a short-input plan. The latter applies the shortcut through 64 input bytes and leaves longer inputs to the regular route. These cutoffs are implementation choices, independent of rule semantics.

### 3.3 High Fanout

Consider 10,000 rules that all subscribe to `sale`. Replaying the entire subscriber slice on every occurrence can cost more than searching the text.

For at least eight unconditional subscriptions, the compiler can assign a shared counter capped at the largest subscriber threshold. If the thresholds are one, two and three, the fourth occurrence cannot change any of those segment decisions. The general search bypasses this accounting on inputs shorter than 64 bytes, where repeated hits have less opportunity to amortize it.

Boundary requirements change the calculation. For an eligible single-literal group with at least eight subscriptions and a mixture of guards, the scanner accumulates observed boundary classes. Exhaustive evaluation intersects that mask with each rule's accepted classes. One occurrence with both boundaries satisfies every boundary combination. A hit in the middle of a word cannot justify the same shortcut.

### 3.4 Long Inputs and Selective Prefixes

The automatic multi-pattern index considers a shared prefix at 1,024 or more distinct literals. The common prefix must end on a UTF-8 boundary, contain a non-ASCII character and occupy at least three bytes. For inputs of at least 8 KiB the finder can skip everything before its first occurrence. If the prefix is absent, none of those patterns can match.

This filter has a different guarantee from a bounded transform probe. An absent mandatory prefix rules out all hits. An unsuccessful probe of the first few input bytes leaves the rest of the text unresolved.

---

## 4. Finding the Earliest Match

### 4.1 Define the Order in Original Bytes

`PositionedMatch { result, start, end }` describes a half-open UTF-8 byte range in the original input. The evaluator orders proofs by `(start, end, canonical process bits, word_id)`. A compound proof spans the evidence needed by its positive segments. A veto contributes no bytes to the proof.

| Running example | Original interval | Source text |
| --- | --- | --- |
| R20 | `3..6` | `a-b` |
| R10 | `7..18` | `foo bar baz` |
| R30 | `11..14` | `bar` |

R10 outranks R30 even though R30 was proved first. R20 outranks both. The evaluator compares internal identities before projecting the winner into the public result, so callers need no extra process-type field.

### 4.2 Bound the Evidence per Segment

For threshold one, `SegmentPosition` keeps the earliest interval and the smallest end offset. They can belong to different occurrences when alternatives have different lengths. For threshold *k* greater than one, a max-heap retains at most the *k* smallest ends. Its largest retained end is the earliest point by which *k* occurrences are available.

Keeping the earliest interval separately matters. An early long alternative can set the best start even when several later alternatives finish sooner. A proof anchored there must extend at least to the end of that interval. Across positive segments the evaluator takes the earliest anchor and the maximum required end. For a canonical segment visible in multiple views it compares only views that have independently reached the threshold. Finally, it removes vetoed candidates and selects the minimum ordering key.

### 4.3 Project Transformed Ranges

`Projected` carries text and a sequence of spans. An empty span list denotes identity coordinates. Copied runs preserve byte displacement. Replacement runs map back to the input character that generated them, including spaces inserted by romanization. Deletions emit no bytes. A hit straddling a deletion still covers the removed interval in the original string.

For an eligible single-stage literal, the resume plan projects a prefix of at most 64 input bytes, rounding down to a character boundary. A successful first hit is already the earliest hit in that view. On a miss, the plan extends the projection and searches the entire joined view so that a match crossing the cut is still visible.

---

## 5. Batch API and Bindings

Each `batch_*` method maps the corresponding single-text method over the input slice. Sequential iteration is the default. With `rayon`, indexed parallel iteration preserves input order and each worker uses its own scratch. The order of rules inside an exhaustive result remains unspecified.

| Binding | Source | Ownership boundary |
| --- | --- | --- |
| Python | [PyO3](matcher_py/src/lib.rs) | Convert borrowed rules to owned Python results |
| Java | [JNI](matcher_java/src/main/rust/lib.rs) | Construct Java result objects and pass byte offsets as longs |
| C | [FFI](matcher_c/src/lib.rs), [header](matcher_c/matcher_c.h) | Return allocated strings and result structures with matching release functions |

All bindings expose original UTF-8 byte offsets. Python string indices count Unicode code points and Java string indices count UTF-16 code units. For `中a-b`, the byte range `3..6` must be applied to the UTF-8 encoding before decoding the selected substring.

## Why It's Fast

The compiler chooses a search representation from dictionary shape. The evaluator chooses work from the requested output and the input it receives. The current cost model consists of measured eligibility rules and thresholds. It does not time competing plans on live requests.

| Cost | How the implementation limits it | When the cost remains |
| --- | --- | --- |
| Building indexes | Deduplicate literals within a group | Different eligible pipelines can index the same literal |
| Transforming long messages | Borrow unchanged input or prove a hit in a prefix | Ambiguous probes fall back to the complete view |
| Dispatching repeated hits | Saturate counters and share high-fanout facts | Positional queries still need source intervals |
| Producing results | Borrow expressions, reuse buffers, project only the winning identity for earliest match | Exhaustive queries must emit every satisfied rule |
| Initializing state | Reuse per-thread slots and track epochs | First use and larger dictionaries can grow storage |

## Transform Pipeline

### ProcessType Bitflags

Flags run in increasing bit order. The names `DeleteNormalize` and `VariantNormDeleteNormalize` combine existing bits.

| Bit | Flag | Operation |
| --- | --- | --- |
| 0 | `None` | Use the raw input |
| 1 | `VariantNorm` | Map character variants to their canonical forms |
| 2 | `Delete` | Remove configured characters |
| 3 | `Normalize` | Apply text and numeric normalization tables |
| 4 | `Romanize` | Insert space-prefixed transliterations |
| 5 | `RomanizeChar` | Use the same transliterations without the added spaces |
| 6 | `EmojiNorm` | Replace named emoji and remove configured modifiers |

`text_process` returns the final text. `reduce_text_process` retains the original and every changed intermediate form. `reduce_text_process_emit` overwrites the current form on replacement and appends a form when Delete changes the text. These helpers expose transformations independently of which terminal views a rule is allowed to search.

For example, Delete followed by EmojiNorm can remove 🔥 before the name is generated. The companion view skips Delete and can still prove the literal `fire`. A caller who only wants the output of the full transformation should use `text_process`.

### Compiled Tables and No-Op Transforms

[build.rs](matcher_rs/build.rs) reads [process_map](matcher_rs/process_map/) at build time. The top table indexes pages of 256 Unicode scalars. Unpopulated pages share a zero page. A page entry selects a replacement ID, and two offsets delimit its UTF-8 value in a contiguous string. ID zero means unchanged. An empty replacement with a nonzero ID represents deletion.

Stages without ASCII keys skip ASCII input. The build script verifies that every ASCII Normalize edit is exactly an uppercase-to-lowercase conversion and that all 26 letters are covered. Only then can the runtime use ASCII lowercase conversion and retain identity byte coordinates. The general transform allocates after finding its first edit, copying unchanged runs between replacements.

### Bounded Transform Probes

A single-stage literal probe can feed transformed bytes into a KMP state over a 64-byte input prefix. Failure links retain partial matches across replacement boundaries. A successful probe proves existence without allocating the full transformed string. For Delete alone, a missing final needle byte in the original input also proves absence because deletion cannot introduce bytes.

A fused multi-stage probe is more expensive. The current implementation considers inputs of at least 8 KiB with non-ASCII bytes in the first 16 bytes. It composes scalar mappings within bounded work and output budgets. A budget abort or inconclusive probe runs the exact materialized search. This preserves matches that start inside the probe and finish beyond it.

## Feature Flags

| Feature | Effect |
| --- | --- |
| `serde` | Numeric `ProcessType` serialization and deserialization, plus `SimpleResult` serialization |
| `rayon` | Parallel batch iteration |
| `perf`, `dfa`, `simd_runtime_dispatch` | Accepted for existing build configurations. These names do not force a particular 2.0 backend. |
| `_bench`, `_resources` | Internal controls for plan comparisons and allocation measurements |

## Performance Evidence

Check semantics before comparing timings. [The raw reference](matcher_rs/tests/test_reference.rs) enumerates small rule and input combinations. [The transformed reference](matcher_rs/tests/test_transformed_reference.rs) independently checks transformed evidence and its original byte ranges. [Contract tests](matcher_rs/tests/test_contract.rs) exercise the public queries, and [batch tests](matcher_rs/tests/test_batch.rs) compare indexed outputs with individual calls.

1. Run `just bench tiny-hit` to verify the harness, then `just bench` for the matrix. Separate construction, existence, exhaustive and earliest-position timings.
2. Use [run_paired_matrix.py](scripts/run_paired_matrix.py) to compare the default and fixed plans on identical inputs. Check the full result multiset and the earliest range. An arbitrary match need only belong to the result set.
3. Use [compare_rust_matrix.py](scripts/compare_rust_matrix.py) with a clean checkout of `57cbd7e` for comparable 0.15.5 workloads. Exclude cases where semantics differ. Record the toolchain, machine, input sizes and run order alongside per-case measurements.
4. Use [measure_rust_resources.py](scripts/measure_rust_resources.py) for allocation and retention experiments. `heap_bytes` estimates compiled storage shared by matcher clones. Thread-local scratch, caller-owned results and peak process RSS are separate costs.

A speedup on a frequently queried dictionary may justify a slower build. Estimate the break-even query count by dividing the added construction time by the saving per query for that workload. If the measured saving is within run-to-run noise, the break-even point remains unknown.

### Decisions from Earlier Measurements

Two experiments explain why the default routes have narrow eligibility checks. These measurements predate the public API migration. They describe particular Apple M4 fixtures and should be repeated before changing a threshold.

- **Bounding a multi-stage probe.** An early version probed 64 source bytes. It made early hits cheap, but the 95% paired time-ratio intervals for late hits and misses reached 1.0164–1.0220 and 1.0123–1.0170. The final probe visits characters starting in the first 16 source bytes and allows up to 96 work units and 128 emitted bytes. Mapping lookups and calls to the terminal consumer both consume work units. At `916a30b`, ten paired rounds on the mixed expansion fixture put the late-hit interval at 1.0012–1.0035 and the miss interval at 1.0051–1.0069. The early-hit time ratio was 0.00104. The full fallback is essential when the prefix expands beyond the budget.
- **Paying for compilation.** At `cf4d824`, the `fanout-dense-10000` fixture took 1.907 ms to build versus 1.068 ms at `57cbd7e`. An exhaustive query saved about 3.830 ms, enough to repay that difference in one call. The boolean-only workload needed roughly 30,500 calls at the measured medians. The same dictionary can justify different choices depending on the query mix and lifetime.

The fixed-plan comparison at `cf4d824` covered 37 fixtures and three query types. One ambiguous cell required alternating both build order and measurement order. Its balanced default-to-fixed interval was 0.9975–1.0013. When evaluating small changes, include a fixed-versus-fixed control and retain uncertain results alongside successful ones.
