# Matcher architecture

## Compile once, share across queries

```mermaid
flowchart TD
    B[MatcherBuilder] --> C[Validate rules and classify patterns]
    C --> P[Pack distinct raw literals]
    C --> G[Group remaining rules by transform]
    P --> I[Search indexes]
    G --> S1[Order subscriptions by spelling]
    S1 --> I
    S1 --> E[Shared conditions and rule constraints]
    I --> M[Immutable Matcher]
    E --> M
    M --> Q[Query]
    T[UTF-8 input and requested result] --> Q
    S[Thread-local scratch] <--> Q
```

- **Compact dictionaries.** Packed literals share a text buffer with end offsets
  and rule IDs. If an expression can reuse those hits, the compiler records
  the terms it needs. Other rules keep a separate evaluation plan.
- **Pattern order.** Masks, anchors and evidence use the same stable ordering
  of spellings. If normalization maps several spellings to one key, the index
  keeps their evidence and raw checks separate. For example, a normalized
  `ab` hit alone cannot prove a raw `AB` rule.
- **Shared terms.** Equal conditions in the same views can share a counter.
  A common unguarded spelling can stop delivering hits after the largest
  threshold among its subscribers. For conjunctions, a less common required
  term can nominate candidates for a final check.
- **Combined scans.** A single index can replace two expression groups when
  the raw spellings are stable. The compiler can also keep independent indexes
  for early witnesses and add a normalized index for whole-document queries.
  That index can verify changed spellings against the original input.
- **Reusable state.** Threads share read-only indexes. Each thread reuses
  counters, bitmaps and projection buffers. Epochs let a query reset counters
  as it touches them, avoiding a pass over the whole dictionary.

## Scan only plausible starts

```mermaid
flowchart TD
    T[Input] --> V{Does the transform change the text?}
    V -->|No| B[Borrow original bytes]
    V -->|Yes| X[Stream edits or materialize a view]
    B --> S[Scan with the compiled index]
    X --> S
    S --> F{Selective SIMD filter available?}
    F -->|Yes| C[Check candidate bytes exactly]
    F -->|No| D[Direct search]
    C -->|Dense candidates or short tail| D
    C -->|Verified hit| H[Pattern and byte range]
    D --> H
```

- **Index selection.** A single literal can use substring search. A dense DFA
  replaces failure walks with table lookups. The builder estimates table size
  from shared prefixes and the compressed alphabet before allocating rows.
  Prefix indexes and byte or Unicode scalar double arrays cover dictionaries
  where a dense table would be expensive.
- **Vector filtering.** NEON, x86 SIMD and Wasm SIMD test multiple starts
  together. Byte-pair hashes can collide, so a positive mask still requires
  verification. When candidates become dense, the scanner resumes at the first
  unchecked start. This also covers tails and matches crossing a vector edge.
- **Shared transforms.** Pipelines with a common prefix can reuse its output.
  `DELETE` searches both the view with separators removed and its companion
  with separators intact. This lets `ab` and `a-b` both match the input `a-b`.
- **Source offsets.** Deletions and expansions can change byte lengths.
  Position queries project hits back to the original UTF-8 range. In the
  example above, `ab` spans `0..2` in the shorter view and `0..3` in the source.
  ID-only queries can skip that mapping.

## Stop when the requested result is final

```mermaid
flowchart TD
    H[Verified occurrences] --> R[Apply boundaries, counts and vetoes]
    R --> G{Requested result}
    G -->|is_match or find_any| W[One confirmed rule]
    G -->|match_ids| I[Distinct rule IDs]
    G -->|find| F[Minimum source tuple]
    G -->|find_all| A[One source range per matching rule]
```

- **Early exit.** A hit on `a` settles a literal witness. For `a~b`, a later
  `b` can still veto it. An upper count bound likewise stays open until excess
  occurrences are ruled out. A shared term can retire only when none of its
  subscribers need more hits.
- **Ordered results.** `find` minimizes `(start, end, id)` in the source.
  The first hit reported by a scanner may finish earlier but start later.
  Competing views can stop once none can improve the best tuple.
- **Batch execution.** Compatible rows can advance independent DFA states
  together. Each row keeps its own evidence and output slot. Other inputs
  use the single-document path. The `_into` methods reuse caller-owned buffers.
