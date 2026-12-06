# Matcher 0.15 design

This document describes the frozen 0.15 baseline. See [the 2.0 design](DESIGN-2.0.md) for the current Rust core.

How `matcher_rs` works, explained through a concrete example. The library is a three-phase pipeline: **Transform** text variants → **Scan** with Aho-Corasick automata → **Evaluate** rule satisfaction. Construction compiles rules into this pipeline; queries execute it.

## Table of Contents

- [Source Map](#source-map)
- [Running Example](#running-example)
- [1. Construction](#1-construction)
- [2. Query](#2-query)
- [3. `is_match` Fast Path](#3-is_match-fast-path)
- [4. Batch API](#4-batch-api)
- [Why It's Fast](#why-its-fast)
- [Transform Pipeline](#transform-pipeline)
- [Feature Flags](#feature-flags)
- [Performance Evidence](#performance-evidence)

---

## Source Map

This guide explains the design choices and observable behavior. Function-level call graphs live beside the implementation, avoiding a second copy here.

| Responsibility | Source |
| --- | --- |
| Public query and batch APIs | [simple_matcher/mod.rs](matcher_rs/src/simple_matcher/mod.rs) |
| Input normalization and rule compilation | [build.rs](matcher_rs/src/simple_matcher/build.rs) |
| Shared transformation prefixes | [tree.rs](matcher_rs/src/simple_matcher/tree.rs) |
| Query traversal and streaming decisions | [search.rs](matcher_rs/src/simple_matcher/search.rs) |
| Automata and density-based dispatch | [scan.rs](matcher_rs/src/simple_matcher/scan.rs) |
| Pattern encoding and rule evaluation | [pattern.rs](matcher_rs/src/simple_matcher/pattern.rs), [rule.rs](matcher_rs/src/simple_matcher/rule.rs) |
| Reusable per-thread state | [state.rs](matcher_rs/src/simple_matcher/state.rs) |
| Transform dispatch and data tables | [step.rs](matcher_rs/src/process/step.rs), [transform/](matcher_rs/src/process/transform/) |

## Running Example

Three rules, each using a different text transformation:

| Rule | ProcessType             | word_id | Pattern         |
| ---- | ----------------------- | ------- | --------------- |
| R1   | `None`                  | 1       | `"hello&world"` |
| R2   | `VariantNorm \| Delete` | 2       | `"你好"`        |
| R3   | `Romanize`              | 3       | `"zhongguo"`    |

Query text: `"Hello! 你好世界 china is cool"`

---

## 1. Construction

`SimpleMatcher::new` validates ProcessType keys and merges buckets that collide after normalization before the following stages. This ensures each `(ProcessType, rule_id)` is unique during parsing.

### 1.1 Parse Rules

Each rule string is split on `&` (AND), `~` (NOT), and `|` (OR within a segment):

**R1: `"hello&world"` under `ProcessType::None`** — two AND segments, both simple literals. Both sub-patterns emit unchanged since `None` has no transforms.

**R2: `"你好"` under `VariantNorm | Delete`** — single AND segment. Emitted under `VariantNorm` (Delete is subtracted from the indexing ProcessType — see below). Already in normalized form, so emits unchanged.

**R3: `"zhongguo"` under `Romanize`** — single AND segment. Emitted under `Romanize`. Pure ASCII, so emits unchanged.

**Why subtract Delete?** Delete has special matching semantics: patterns retain deletable characters (other selected transforms still apply), and the AC automaton scans **both** the original text and the delete-transformed text. This dual scan is necessary because patterns may contain deletable characters that only exist in the original text. Indexing patterns under `process_type - Delete` avoids applying Delete to the pattern itself.

**Operators:**

- **AND (`&`):** All segments must match for the rule to fire. `"hello&world"` requires both `"hello"` and `"world"` in the text.
- **NOT (`~`):** A NOT segment vetoes the rule when its required occurrence count is reached; repeated segments increase that count. `"hello~spam"` matches text with `"hello"` but not `"spam"`.
- **OR (`|`):** Alternatives within a segment. `"color|colour&bright"` means (color OR colour) AND bright. OR binds tighter than `&`/`~`.
- **Word boundaries (`\b`):** `"\bcat\b"` matches `"cat"` only at word boundaries. Checked at hit positions during scanning.

After deduplication, the flat pattern table is:

```
patterns: ["hello", "world", "你好", "zhongguo"]
```

Each pattern has metadata linking it back to its rule, segment offset, ProcessType index, and operator kind (AND or NOT).

### 1.2 Build Transform Trie

The three ProcessTypes — `{None, VariantNorm|Delete, Romanize}` — are decomposed into single-bit steps and merged into a shared-prefix trie:

```
[0] Root (None)  ← terminates: has rules under ProcessType::None
 ├─[1] VariantNorm
 │  └─[2] Delete ← terminates: has rules under VariantNorm|Delete
 └─[3] Romanize  ← terminates: has rules under Romanize
```

Each node caches a reference to a lazily-initialized transform step. The root applies no transformation. Shared prefixes reuse intermediate results: if both `VariantNorm` and `VariantNorm|Delete` exist, the VariantNorm output is computed once and shared.

### 1.3 Compile Scan Engines

Two Aho-Corasick engines are built from **all** deduplicated patterns:

- **Bytewise engine**: operates on raw bytes. With the `dfa` feature, uses a `dfa::DFA` accessed via the `Automaton` trait. When the DFA has a Teddy SIMD prefilter (considered for at most 100 patterns), the prefilter is exploited by materializing text first and using a stateful `try_find_overlapping` loop; otherwise, a custom `next_state` byte loop eliminates iterator overhead and runs directly over the transform stream without materialization. Falls back to DAAC without `dfa`.
- **Charwise engine**: operates on Unicode codepoints. CJK characters are 3 UTF-8 bytes — charwise does 1 state transition instead of 3, which can reduce scanning work on CJK-heavy text. Actual speed also depends on hits, dictionary shape, and prefilters.

Both engines are correct for any input. Engine selection is a pure speed optimization decided at runtime per text based on character density (codepoints / bytes, via `bytecount::num_chars`).

### 1.4 Assemble

The final `SimpleMatcher` holds: the transform trie, the dual scan engines with pattern metadata, the compiled rule set, and a flag indicating whether the `is_match` AC-direct fast path is available. Fast-path eligibility is described in [§3](#3-is_match-fast-path).

**Construction rejects invalid `ProcessType` keys:** any key that is either zero (`ProcessType::empty()`) or has bit 7 set (undefined) returns `MatcherError::InvalidProcessType`. `ProcessType::empty()` has no defined matching semantics — use `ProcessType::None` for raw-text matching.

---

## 2. Query

`process("Hello! 你好世界 china is cool")` walks the trie, transforming and scanning at each node.

### 2.1 Prepare State

A thread-local state buffer (`SIMPLE_MATCH_STATE`) bumps a generation counter. Existing entries with a stale generation are ignored. Ordinary resets avoid clearing the per-rule arrays; storage growth and generation wraparound still require work proportional to the allocated state.

**Re-entrancy:** a `ScanGuard` (TLS `Cell<bool>`) is acquired before `&mut SimpleMatchState` is taken and released on drop. Any attempt to start a nested scan on the same thread — for example, calling `process` or `for_each_match` from inside a `for_each_match` callback — panics immediately with a descriptive message. Do not call matcher methods from within scan callbacks.

### 2.2 Walk the Trie

Parents are processed before their descendants; sibling order is not part of the API. Nodes carry masks for ProcessTypes that pass through them, so intermediate variants can also be scanned. Hits update the rules selected by that mask. The numbered nodes below explain each variant, not a guaranteed execution order.

Leaf nodes use Delete dual-scan, fused streaming, or materialize-then-scan according to the [strategy table](#fused-transform-scan). Boundary checks require materialized text. Non-leaf nodes retain their output in a text arena for children to reuse, borrowing the parent text when unchanged.

---

**Node 0 — Root (None)**: no transformation.

```
text = "Hello! 你好世界 china is cool"
char_density = 25 / 33 ≈ 0.758 (≥ 0.55 threshold) → bytewise engine selected
```

The bytewise AC scans the full text. There are no applicable hits under the root's `None` mask: `"hello"` does not match `"Hello"`, and the `"你好"` hit belongs to a different ProcessType. No rule state is updated.

---

**Node 1 — VariantNorm**: normalizes CJK variant forms (Chinese T→S, Japanese Kyūjitai→Shinjitai, half-width katakana→full-width).

`"你好世界"` is already in normalized form → no change. This intermediate node carries the `VariantNorm|Delete` mask, so its unchanged text is scanned and `"你好"` already satisfies R2. This preserves matching against the pre-Delete variant.

---

**Node 2 — Delete** (child of VariantNorm): strips punctuation, symbols, and whitespace.

```
input:  "Hello! 你好世界 china is cool"
output: "Hello你好世界chinaiscool"    (inherited density estimate ≈ 0.758 → bytewise)
```

This node terminates (has rules under `VariantNorm|Delete`). The bytewise AC finds `"你好"` again in the deleted text. R2 remains satisfied and is returned only once.

---

**Node 3 — Romanize**: converts CJK to romanized form (Chinese Pinyin, Japanese Romaji, Korean Revised Romanization).

```
input:  "Hello! 你好世界 china is cool"
output: "Hello!  ni hao shi jie china is cool"
```

This node terminates. Both the inherited streaming density and the materialized density estimate select bytewise scanning for this input. The AC finds no match for `"zhongguo"` (the text contains `"ni hao shi jie"`, not `"zhongguo"`). No state update for R3.

---

### 2.3 Evaluate

After the tree walk, touched rules are checked for satisfaction. A rule is satisfied when all its AND segments have been matched and no NOT segment has vetoed it:

| Rule | All AND segments matched? | No NOT veto?          | Result                                         |
| ---- | ------------------------- | --------------------- | ---------------------------------------------- |
| R1   | No (0 of 2 matched)       | —                     | Not satisfied                                  |
| R2   | Yes (1 of 1)              | Yes (no NOT segments) | **Satisfied** → `{ word_id: 2, word: "你好" }` |

R3 was never touched (no hit). Final output: `[{ word_id: 2, word: "你好" }]`.

---

## 3. `is_match` Fast Path

When the transform trie has no children (`ProcessType::None` only), every deduplicated pattern maps to one immediate rule without NOT segments, and there are no word boundaries, `is_match` skips the full pipeline. A single positive OR segment may qualify; sharing a pattern between rules disables this shortcut. `is_match` delegates directly to the AC automaton — a single character-density-based engine dispatch returns a boolean. No thread-local state, no generation counters, no trie walking.

For exhaustive `process` searches, those same single positive literals use a direct-hit rule-state path. On the first hit it stamps the thread-local rule state and records the rule for collection; repeat hits only confirm the existing state. Rules with NOT segments, repeated segments, or matrix counters continue through the general evaluator so matching semantics are unchanged.

`process`, `process_into`, and `for_each_match` scan all applicable views. `find_match` can return any satisfied rule and stops scanning as soon as a rule without negative segments is satisfied. When there are no transforms the trie has only a root node, so a single scan handles everything.

## 4. Batch API

`batch_is_match`, `batch_process`, and `batch_find_match` are always available. When the `rayon` feature is enabled, they distribute texts across the Rayon thread pool; without `rayon`, they run sequentially — a convenience wrapper around the single-text API.

This works without locking because `SimpleMatcher` is `Send + Sync` (all fields are read-only after construction) and all mutable scan state lives in thread-local `SIMPLE_MATCH_STATE` — each rayon worker thread gets its own independent state. The dispatch is handled by a private `maybe_par_iter!` macro that selects `par_iter()` (rayon) or `iter()` (sequential) at compile time: `maybe_par_iter!(texts).map(|t| self.method(t)).collect()`.

Parallel speedup depends on text length, batch size, hit rate, and available workers. Small batches or short early-exit searches may not amortize scheduling overhead. Compare the sequential and batch benchmarks with `rayon` enabled before choosing it for a workload.

_Source: `simple_matcher/mod.rs` (batch methods in the main `impl SimpleMatcher` block, `maybe_par_iter!` macro)_

---

## Why It's Fast

### Density-Based Engine Dispatch

**Problem:** Bytewise DFA is often faster on miss-oriented ASCII workloads, while charwise DAAC can win on CJK and dense-hit workloads (one transition per character instead of up to three byte transitions). Daachorse 5's SOG prefilter further changes slice-based sparse-match behavior. No single engine wins everywhere.

**Solution:** `bytecount::num_chars` computes character density (codepoints / bytes) via SIMD. If the density is ≥ 0.55 (~40% CJK characters), the bytewise/DFA engine is used; below that, the charwise engine is used. Both engines are built from all patterns, so dispatch affects speed only, never matching semantics.

The 0.55 value came from a historical dispatch sweep. It is retained as a compatibility default, not claimed as a universal current crossover. A 2026-08 production-equivalent recalibration against daachorse 5.0 covered materialized, streaming, `is_match`, miss, sparse-hit, dense-hit, SOG-eligible, and SOG-ineligible paths. Hit density changed the winning engine at the same character density, and neither a replacement global threshold nor separate materialized/streaming thresholds kept every major scenario within the 3% regression guardrail. `scripts/analyze_dispatch.py` reproduces the threshold-regret calculation from characterization CSVs.

With `dfa` enabled, bytewise scans use the DFA for both materialized and streaming paths, so Matcher does not build a duplicate bytewise DAAC automaton. Teddy prefilter construction is considered only for dictionaries of at most 100 patterns; aho-corasick then applies its own selectivity heuristic. Without DFA, bytewise DAAC remains the fallback engine; charwise DAAC remains available in all builds. No-DFA bytewise and charwise builders keep daachorse's default SOG policy for their slice-based paths.

_Source: `simple_matcher/scan.rs`_

### Generation-Based State Reuse

**Problem:** Each `process()` call needs a clean per-rule state array. Zeroing N rule slots is O(N) — expensive at 100K+ rules.

**Solution:** A monotonic `u16` generation counter is bumped each call. A rule's state is "live" only when its stored generation matches the current one; stale entries are invisible. First touch initializes the slot and records its index in a touched-list. Evaluation iterates only touched rules.

Ordinary reset is O(1) once storage is allocated. At `u16::MAX` (about 65K scans), all allocated rule stamps are cleared in O(N). Growing the state for a larger matcher is also O(N); the amortized wrap cost depends on that high-water mark.

_Source: `simple_matcher/state.rs`_

### Direct-Rule Bypass

**Problem:** Every AC hit requires looking up the pattern's metadata (which rule, which segment, which ProcessType). The indirection adds a memory lookup on the hottest path.

**Solution:** For eligible single-entry patterns, the metadata is bit-packed directly into the 32-bit AC automaton value. The scan loop checks one bit — if set, it decodes the rule index, segment offset, and operator kind inline without touching the entry table.

Falls back to the indirect table for multi-entry patterns, matrix-mode rules, or rule indices exceeding the packed capacity.

_Source: `simple_matcher/pattern.rs`_

### Fused Transform-Scan

**Problem:** The normal path materializes a transformed `String`, then scans it — allocating memory and traversing the text twice.

**Solution:** A leaf transform can feed bytes directly into the scan loop, avoiding an intermediate `String`. Streaming dispatch uses the **parent's density**; materialized scans use the estimate returned by `TransformStep::apply`. Thus low-density CJK Romanize input can stream through charwise DAAC even though its output is ASCII. The transformed output is not rescanned to measure density.

`scan_leaf_child` applies the following conditions in order:

| Condition | Strategy | Reason |
| --- | --- | --- |
| Delete directly below root | Scan deleted and original text; scan once if unchanged | Patterns can contain characters removed by Delete |
| Any pattern requires a word boundary | Materialize, then scan | Match offsets must refer to the buffer used for boundary checks |
| DFA enabled, parent density ≥ 0.55, Teddy present | Materialize → bytewise DFA | Teddy needs a complete buffer |
| DFA enabled, parent density < 0.55, VariantNorm or Normalize | Materialize → charwise DAAC | The estimated density is retained; the slice API can use SOG |
| Otherwise, transform provides a byte iterator | Stream through the engine selected by parent density | Avoid the intermediate buffer |
| No byte iterator (for example, EmojiNorm) | Apply the transform, then scan | Materialized fallback |

Materialized paths borrow the parent buffer when the transform makes no change. Teddy is considered only for at most 100 patterns and is enabled only if aho-corasick's own heuristic selects it. Streaming DFA uses the custom `next_state` loop, which checks special states for matches or termination.

_Source: `simple_matcher/search.rs`, `process/step.rs`_

### No-Op Scan Folding

**Problem:** When text is pure ASCII, CJK-only transforms (VariantNorm, Romanize, RomanizeChar, EmojiNorm) produce identical output. Scanning the same text N times with different ProcessType masks wastes N−1 full AC traversals.

**Solution:** Before scanning, fold no-op children's masks into the parent's scan mask. The parent scans once with the merged mask; no-op children are skipped. Correctness holds because each pattern has a fixed ProcessType index, so hits route to the right rule regardless of which scan produced them.

For a matcher with ProcessTypes {None, VariantNorm, Romanize}, ASCII input needs one scan with the combined mask. Delete is handled separately because it can change ASCII input.

_Source: `simple_matcher/search.rs`_

### Split-Borrow State Access

**Problem:** Broad mutable borrows can make it harder for the compiler to prove which scan-state fields remain unchanged across calls.

**Solution:** `ScanState` borrows individual fields as separate mutable slices, making their disjointness explicit to the compiler. Per-variant metadata lives in a small `Copy` `ScanContext`; walk-level constants live in `WalkConfig`. This is intended to reduce repeated loads and context construction; register placement and speedup must be checked in the compiled workload.

_Source: `simple_matcher/state.rs`_

---

## Transform Pipeline

### ProcessType Bitflags

`ProcessType` is a `u8` where each bit selects a transformation step:

| Flag           | Bit | Effect                                                                                               | Data Source                   |
| -------------- | --- | ---------------------------------------------------------------------------------------------------- | ----------------------------- |
| `None`         | 0   | No transformation                                                                                    | —                             |
| `VariantNorm`  | 1   | CJK variant normalization (Chinese T→S, Japanese Kyūjitai→Shinjitai, half-width katakana→full-width) | OpenCC + Unihan + JIS         |
| `Delete`       | 2   | Remove punctuation/symbols/whitespace                                                                | Unicode categories            |
| `Normalize`    | 3   | NFKC casefold + numeric normalization                                                                | Unicode standard              |
| `Romanize`     | 4   | CJK → space-separated romanization (Pinyin, Romaji, Revised Romanization)                            | pypinyin + kana/hangul tables |
| `RomanizeChar` | 5   | CJK → concatenated romanization (no spaces)                                                          | Same as Romanize              |
| `EmojiNorm`    | 6   | Emoji → English words, strips modifiers                                                              | CLDR short names              |

Flags compose with `|` and execute in ascending bit order. `None` combined with another flag is stripped during normalization; it does not add a raw-text branch. Named aliases: `DeleteNormalize`, `VariantNormDeleteNormalize`.

**Gotcha:** `EmojiNorm | Delete` doesn't work — Delete removes emoji before EmojiNorm sees them. Use `EmojiNorm | Normalize` instead.

### Page-Table Lookup

VariantNorm, Romanize, EmojiNorm, and Normalize use a two-stage page table for O(1) codepoint lookup. The first stage indexes by `codepoint >> 8` (which 256-codepoint block); the second stage indexes within the block. Unmapped codepoints are passed through unchanged. Lookup checks the codepoint range, page presence, and table bounds before indexed access; unmapped entries yield no replacement.

Romanize and Normalize share a unified `StrReplaceFindIter<const CHECK_ASCII: bool>` iterator. When `CHECK_ASCII = false` (Romanize), ASCII runs are bulk-skipped via SIMD since all keys are non-ASCII CJK. When `CHECK_ASCII = true` (Normalize), each ASCII byte is checked individually since A–Z have casefold mappings. The const parameter lets the compiler specialize the two iterator paths.

Romanize and EmojiNorm string buffers store each replacement with a **build-time-prepended leading space** for word boundary separation (source data in `process_map/` is space-free). `RomanizeChar` adjusts the packed offsets once at construction via `trim_romanize_packed`, so scans reuse the same string buffer without those spaces.

_Source: `process/transform/page_table.rs`_

### SIMD Skip Functions

Transform iterators use SIMD to skip irrelevant ASCII byte runs:

| Transform             | Skip Function                | What It Skips                         |
| --------------------- | ---------------------------- | ------------------------------------- |
| VariantNorm, Romanize | `skip_ascii_simd`            | All ASCII bytes (only CJK keys exist) |
| Delete                | `skip_ascii_non_delete_simd` | ASCII bytes not in the delete bitset  |

Dispatch: AVX2 on x86-64 (runtime detection), NEON on AArch64 (compile-time), portable `std::simd` fallback.

_Source: `process/transform/simd.rs`_

### Compiled Tables

`build.rs` compiles transformation data from source files in `process_map/` into binary artifacts embedded via `include_bytes!`. At runtime, page tables are decoded lazily on first access.

---

## Feature Flags

| Flag                    | Default    | Effect                                                                                                                       |
| ----------------------- | ---------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `perf`                  | on         | Meta-feature enabling `dfa` + `simd_runtime_dispatch`                                                                        |
| `dfa`                   | via `perf` | Aho-Corasick DFA for the bytewise engine; speed and memory tradeoffs depend on the dictionary and scan path.                                                    |
| `simd_runtime_dispatch` | via `perf` | Enables optimized SIMD dispatch for transforms and `bytecount`; transform AVX2 uses runtime detection, AArch64 NEON uses compile-time selection.                       |
| `rayon`                 | off        | Enables parallel execution for batch methods (always available; sequential without this feature). Enabled by binding crates. |
| `serde` | off | Serialization support for ProcessType and results, plus JSON-related APIs. Enabled by binding crates. |

Without `simd_runtime_dispatch`, transforms retain the portable `std::simd` fallback; disabling it does not disable all SIMD. Internal `_profile_boundaries` and `_engine_characterization` features support measurement rather than the application-facing API. See [matcher_rs/Cargo.toml](matcher_rs/Cargo.toml) for exact dependencies.

## Performance Evidence

Performance claims require a workload, hardware, compiler/build settings, feature set, and reproducible measurements. Historical speedup ratios are not guarantees for other dictionaries or machines. Benchmark commands and output locations are maintained in [CONTRIBUTING.md](CONTRIBUTING.md#benchmarking).

For the current simplification work, compare baseline and candidate in alternating paired runs, verify equal matching results, and assess each scenario separately. Target a confidence bound no worse than 1% slowdown; any demonstrated search regression requires a separate tradeoff decision. Stop after ten paired rounds if uncertainty remains. Record construction time, memory, and the state or branches removed alongside search latency. A single quick run is smoke evidence only.
