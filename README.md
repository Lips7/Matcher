# Matcher 2.0

Matcher compiles a set of Unicode text rules once and runs them against UTF-8
messages or documents. The Rust core provides existence, exhaustive and
earliest-position queries. The workspace includes [Rust](matcher_rs/README.md),
[Python](matcher_py/README.md), [Java](matcher_java/README.md) and
[C](matcher_c/README.md). All four use the same compiled rules.

## Rust quick start

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

let matcher = SimpleMatcherBuilder::new()
    .add_word(ProcessType::None, 11, "foo&baz")
    .add_word(ProcessType::Delete, 12, "ab")
    .build()?;

assert!(matcher.is_match("foo bar baz"));
assert_eq!(matcher.process("foo bar baz")[0].word_id, 11);

let hit = matcher.find_first_match("中a-b").unwrap();
assert_eq!((hit.result.word_id, hit.start..hit.end), (12, 3..6));
# Ok::<(), matcher_rs::MatcherError>(())
```

Use `find_match` if any qualifying rule is sufficient. Results from `process`
are unordered. `process_into` appends to a caller-owned buffer. Batch results
preserve input order. Positions are half-open byte ranges in the original string.
The `batch_*` methods always use the calling thread. For eligible literal dictionaries,
`batch_is_match`, `batch_find_match` and `batch_process` can scan four documents together on that
thread. Enable the optional `parallel` feature and call `par_batch_*` to
distribute independent documents across the current Rayon pool. If migrating from the earlier alpha,
replace the `rayon` feature with `parallel` and explicitly call `par_batch_*`.

For existing non-null UTF-8 values and 32-bit row offsets, use
[`Utf8Batch`](matcher_rs/README.md#contiguous-utf-8-batches) to borrow the
buffers and reuse flat result storage. Keep using `batch_*` for string slices
to avoid repacking them.

## Rules

- `a|b` accepts either alternative within a segment.
- `a&b` requires both segments to be satisfied. Each can be satisfied in a
  different eligible text view.
- `a~b` requires `a` and is vetoed by `b` in any eligible view.
- `a&a` requires two distinct occurrences in one view. Occurrences can
  overlap; duplicate alternatives at the same interval count once.
- `\b` before or after an alternative requires the corresponding word edge.

Bitflags select ordered transformations. Delete adds a companion view that
omits Delete and applies all other selected transformations. See [DESIGN.md](DESIGN.md)
for rule semantics, query execution and performance tradeoffs.

## Building a dictionary

Use `SimpleMatcherBuilder::new().add_word(...).build()` or pass a nested table
to `SimpleMatcher::new(&table)`. The outer key is `ProcessType`, the inner key
is a `u32` rule ID, and the value is the original expression. Use `SimpleTable`
for borrowed strings or `SimpleTableSerde` for borrowed or owned strings.
IDs can repeat across process types. The builder keeps the last registration
for each normalized process type and ID.

Empty alternatives, rules without a positive segment and literals that
transform to empty text return `MatcherError::InvalidRule`. The optional
`serde` feature enables numeric serialization and deserialization of
`ProcessType` and serialization of `SimpleResult { word_id, word }`.

## Query results and transforms

`find_first_match` orders proofs by start offset, end offset, process type
and rule ID. `for_each_match` stops delivering results when the callback
returns true.

`text_process` returns the final transformation. `reduce_text_process` keeps
the input and each changed intermediate form. `reduce_text_process_emit`
overwrites replacement stages and preserves the split at a changed Delete
stage. These helpers expose transformation steps independently of which
views the matcher searches.

For example, a Delete rule can prove `ab&a-b` from the deleted and original
views of `a-b`. With `Delete | EmojiNorm`, the companion view can match
`fire` in 🔥 even though Delete removes it in the full pipeline.

## Build and test

Install Rust via rustup, `just`, `uv`, JDK 21 and a C compiler. The Java
project includes its Maven wrapper. See [CONTRIBUTING.md](CONTRIBUTING.md)
for the development workflow.

| Command | Scope |
| --- | --- |
| `just check` | Type-check the workspace |
| `just build` | Build the native libraries for the bindings |
| `just build-native`, `just build-py` | Build C and JNI libraries together or stage the Python extension separately |
| `just test-quick` | Run the core Rust tests during development |
| `just test-rs` | Check the Rust core and doctests |
| `just test-py`, `just test-java`, `just test-c` | Test one language binding |
| `just test-scripts` | Verify the benchmark parser, comparisons and reports |
| `just test` | Run the Rust, binding and benchmark script suites |
| `just lint-check` | Check formatting, lints and documentation |
| `just bench-batch` | Measure single-query latency, batch throughput and parallel efficiency |

The pinned [toolchain](rust-toolchain.toml) is shared across the workspace.
Local recipes prefer [Forge](https://forge.prismsdk.dev/) when installed
and put its Rust artifacts in `target/forge`. Set `MATCHER_BACKEND=llvm`
for plain Cargo or `MATCHER_BACKEND=forge` to require Forge. CI uses Cargo.

## Performance

Build once and reuse the matcher across requests. Eligible mixed ASCII/CJK
literal dictionaries can retain a second byte DFA for exhaustive searches.
The extra DFA has a 64 MiB budget. Early exits, positions and callbacks
keep the character scanner. Dictionaries with multiple transformation
pipelines can also retain a combined index for short inputs that all
pipelines leave unchanged. Small rule sets with romanization may instead
use a table to rule out matches before transforming the input. These
plans trade construction time and memory for fewer scans. Use
`heap_bytes()` to estimate retained Rust heap storage
and measure peak memory separately during construction.

Run `just bench-quick` for a smoke run, `just bench` for the standard suite,
or `just bench-full` for extended coverage. The runner writes
`results.tsv`, `comparison.tsv`, `report.md`, and `metadata.json` under
`scripts/bench_records/<tier>/<UTC timestamp>/`. It compares against the
latest compatible run of the same tier. Positive deltas mean slower timings
or larger sizes. Use the same toolchain, backend and query semantics when
comparing revisions.

For focused diagnostics, use `just bench-matrix`, `just bench-corpus`
(including `--holdout`), `just bench-corpus-parallel`, or `just bench-batch`.
Install `samply` to run `just profile CASE [QUERY] [SECONDS]`, for example
`just profile compound-dense find_first_match 1`. Recordings are saved as
`<target_dir>/profile-<UTC>-<PID>.json.gz`; open one with
`samply load <profile.json.gz>`. Profile a transform with
`just profile variant-dense text 1` or a Rayon batch query with
`just profile transform-32 par_batch_process 1`.
See the [corpus guide](data/README.md) and
[query plans](DESIGN.md#compilation-and-plans) for inputs and execution choices.
