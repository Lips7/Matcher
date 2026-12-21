# Matcher

Matcher compiles a set of Unicode text rules once and runs them against UTF-8
messages or documents. The Rust core provides existence, exhaustive and
earliest-position queries. The workspace includes [Rust](matcher_rs/README.md),
[Python](matcher_py/README.md), [Java](matcher_java/README.md) and
[C](matcher_c/README.md). All four use the same compiled rules.

## Rust quick start

```rust
use matcher_rs::{Matcher, Transform};

let matcher = Matcher::builder()
    .add_rule(11, Transform::NONE, "foo&baz")
    .add_rule(12, Transform::DELETE, "ab")
    .build()?;

assert!(matcher.is_match("foo bar baz"));
assert_eq!(matcher.match_ids("foo bar baz"), [11]);
assert_eq!(matcher.rule(11).unwrap().expression, "foo&baz");

let hit = matcher.find("中a-b").unwrap();
assert_eq!((hit.id, hit.range()), (12, 3..6));
assert_eq!(matcher.find_all("中a-b"), [hit]);
assert_eq!(matcher.batch_find_any(&["", "a-b"]), [None, Some(12)]);
# Ok::<(), matcher_rs::MatcherError>(())
```

| Single text | Batch | Result per text |
| --- | --- | --- |
| `is_match` | `batch_is_match` | Whether any rule is satisfied |
| `find_any` | `batch_find_any` | Any satisfied rule ID, or none |
| `match_ids` | `batch_match_ids` | All satisfied rule IDs |
| `find` | `batch_find` | Earliest proof, or none |
| `find_all` | `batch_find_all` | One earliest proof per satisfied rule |

Each ID is a unique unsigned 32-bit integer within a matcher. Zero and
`u32::MAX` are valid. Reusing an ID, including under a different transform,
fails construction. Look up a rule with `matcher.rule(id)` to access its
original expression and canonical transform flags.

`Match { id, start, end }` uses half-open UTF-8 byte offsets in the original
text. A proof covers the required positive terms, including any gap between
them. The earliest proof minimizes start, then end, canonical transform bits
and ID. Repeated occurrences can establish a rule only once. All-result
queries leave rule order unspecified. Batch rows preserve input order.

Rust's `match_ids_into` and `find_all_into` append to a caller-owned buffer.
The corresponding `batch_*_into` methods replace flat results and row offsets.
The `batch_*` methods always use the calling thread. For eligible literal dictionaries,
`batch_is_match`, `batch_find_any` and `batch_match_ids` can scan four documents together on that
thread. Enable the optional `parallel` feature and call `par_batch_*` to
distribute independent documents across the current Rayon pool. If migrating from the earlier alpha,
replace the `rayon` feature with `parallel` and explicitly call `par_batch_*`.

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

Use `Matcher::builder().add_rule(id, transform, expression).build()` or
`Matcher::new(&table)`. A `RuleTable` groups rule IDs and expressions by
`Transform`. The optional `serde` feature provides `RuleTableSerde` for
deserializing nested maps with duplicate detection. It also supports numeric
flags and serialization of `Match` and `Rule`.

Empty alternatives, rules without a positive segment and literals that
transform to empty text return `MatcherError::InvalidRule`.
Transformations run inside the matcher according to each rule's flags.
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
The extra DFA has a 64 MiB budget. Early exits and earliest-position queries
keep the primary scanner. Dictionaries with multiple transformation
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
`just profile compound-dense find 1`. Recordings are saved as
`<target_dir>/profile-<UTC>-<PID>.json.gz`; open one with
`samply load <profile.json.gz>`. Profile a Rayon batch query with
`just profile transform-32 par_batch_match_ids 1`.
See the [corpus guide](data/README.md) and
[query plans](DESIGN.md#compilation-and-plans) for inputs and execution choices.
