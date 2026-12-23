# Matcher architecture

A matcher shares immutable indexes across threads. Each query borrows thread-local
scratch space and collects only the evidence its result requires.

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

[Matcher](matcher_rs/src/matcher/mod.rs) owns construction and query entry points.
[Syntax](matcher_rs/src/syntax/mod.rs) defines expressions and boundaries.
[Views](matcher_rs/src/views/mod.rs) can borrow input, stream transformed bytes
or materialize a projection that maps hits back to the original UTF-8 bytes.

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

The [compiler](matcher_rs/src/compiler/mod.rs) records which rules subscribe to
each term. It selects [existence and evaluation plans](matcher_rs/src/compiler/plan.rs)
separately. A packed index can coexist with a general plan for the remaining rules.

The [packed compiler](matcher_rs/src/compiler/plain/mod.rs) checks whether
any literal crosses an ASCII boundary before splitting the dictionary.
[Search planning](matcher_rs/src/search/plan.rs) uses dictionary shape and
table size to select a finder, DFA or double array. [Index construction](matcher_rs/src/search/mod.rs)
falls back to Aho-Corasick for the main scan and omits unsuitable auxiliary indexes.

## Execute for the requested result

```mermaid
flowchart TD
    Q{Query goal}
    Q -->|is_match or find_any| W[Stop at one proven rule]
    Q -->|match_ids| I[Deduplicate satisfied IDs]
    Q -->|find| F[Keep the earliest proof across competing views]
    Q -->|find_all| A[Keep the earliest proof per rule]
```

[Query execution](matcher_rs/src/query/mod.rs) checks counts and vetoes before
accepting a rule. Positions use half-open source byte ranges. Ties in `find`
are resolved by start, end, then rule ID. [Batch queries](matcher_rs/src/matcher/batch.rs)
preserve document order and can interleave independent scans.

[Stream selection](matcher_rs/src/compiler/stream.rs) uses the input to choose
between equivalent scans. A sample may favor one scan. Skipping input requires
proof that it cannot change the answer.
