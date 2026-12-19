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
are unordered. `process_into` appends to a caller-owned buffer. Each batch
method calls its single-text counterpart and preserves input order. Positions
are half-open byte ranges in the original string.

## Rules

- `a|b` accepts either alternative within a segment.
- `a&b` requires both segments to be satisfied. Each can be satisfied in a
  different eligible text view.
- `a~b` requires `a` and is vetoed by `b` in any eligible view.
- `a&a` requires two distinct occurrences in one view. Occurrences can
  overlap; duplicate alternatives at the same interval count once.
- `\b` before or after an alternative requires the corresponding word edge.

Bitflags select ordered transformations. Delete adds a companion view that
omits Delete and applies all other selected transformations. The logical
contract and performance work are tracked in [DESIGN.md](DESIGN.md).

## Migrate Rust callers from 0.15

Keep using `SimpleMatcherBuilder::new().add_word(...).build()` or pass a
nested table directly to `SimpleMatcher::new(&table)`. The outer key is
`ProcessType`, the inner key is a `u32` rule ID, and the value is the
original expression. Use `SimpleTable` for borrowed strings or
`SimpleTableSerde` for borrowed or owned strings. Results remain
`SimpleResult { word_id, word }`. IDs may repeat across process types.

`text_process` returns the final transformation. `reduce_text_process` keeps
the input and each changed intermediate form. `reduce_text_process_emit`
overwrites replacement stages and preserves the split at a changed Delete
stage. These helpers expose transformation steps independently of which views
the matcher searches.

`for_each_match` stops when the callback returns true. `batch_find_match`
returns one optional result per input. The `rayon` feature parallelizes batch
queries and `serde` enables numeric flag serialization and result serialization.
The legacy `perf`, `dfa` and `simd_runtime_dispatch` feature names remain
accepted. The 2.0 planner chooses the search strategy independently of them.

Use `is_match` for a boolean and `find_match` when any one result is
sufficient. Use `find_first_match` when ordering matters. It returns the
earliest sufficient proof, ordered by the start and end of its original byte
range, followed by canonical process type and rule ID. Continue to use
`process_into` when reusing an output buffer.

- Recheck rules that relied on intermediate transformation stages. Each
  segment can use an eligible terminal view. With `Delete`, the original
  and deleted views of `a-b` can jointly satisfy `ab&a-b`. With `Delete | EmojiNorm`,
  the companion view can match `fire` in 🔥 even though Delete removes it
  in the full pipeline.
- Recheck repeated alternatives. `x|x&x|x` needs two occurrences. Canonical
  alternatives that describe the same match span contribute one occurrence.
- Handle invalid rule errors. Empty alternatives, rules without a positive
  segment and literals that transform to empty text return `MatcherError`.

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
| `just test` | Run the Rust and binding suites |
| `just lint-check` | Check formatting, lints and documentation |

The pinned [toolchain](rust-toolchain.toml) is shared across the workspace.
Local recipes prefer [Forge](https://forge.prismsdk.dev/) when installed
and put its Rust artifacts in `target/forge`. Set `MATCHER_BACKEND=llvm`
for plain Cargo or `MATCHER_BACKEND=forge` to require Forge. CI uses Cargo.

## Performance

Run `just bench tiny-hit` for a smoke test or `just bench` for the matrix.
The benchmark compares build time and the cost of existence, exhaustive and
position queries. Use the same toolchain, backend, inputs and query semantics
for comparisons. See [DESIGN.md](DESIGN.md) for how the compiler selects plans.
