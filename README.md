# Matcher 2.0

Matcher compiles a set of Unicode text rules once and runs them against UTF-8
messages or documents. The Rust core provides existence, exhaustive and
earliest-position queries.

```rust
use matcher_rs::{Matcher, ProcessType};

let matcher = Matcher::builder()
    .rule(ProcessType::NONE, 11, "foo&baz")
    .rule(ProcessType::DELETE, 12, "ab")
    .build()?;

assert!(matcher.is_match("foo bar baz"));
assert_eq!(matcher.process("foo bar baz")[0].id, 11);

let hit = matcher.find_first_match("中a-b").unwrap();
assert_eq!((hit.rule.id, hit.range), (12, 3..6));
# Ok::<(), matcher_rs::BuildError>(())
```

Use `find_match` if any qualifying rule is sufficient. Results from `process`
are unordered. `process_into` appends to a caller-owned buffer, and batch
methods preserve input order. Positions are half-open byte ranges in the
original string.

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
contract and performance work are tracked in [DESIGN-2.0.md](DESIGN-2.0.md).

## Migrate Rust callers from 0.15

| 0.15 | 2.0 |
| --- | --- |
| `SimpleMatcherBuilder::new().add_word(type, id, word)` | `Matcher::builder().rule(type, id, expression)` |
| `SimpleMatcher::new(&table)` | Register each table entry with the builder, then call `build()` |
| `ProcessType::None`, `ProcessType::VariantNorm` | `ProcessType::NONE`, `ProcessType::VARIANT_NORM` |
| Result `word_id` and `word` | `RuleMatch::id`, `expression` and `process_type` |

Standalone transformation helpers (`text_process`, `reduce_text_process`,
`reduce_text_process_emit`), `for_each_match`, and `batch_find_match` belong
to the 0.15 API. In 2.0, the matcher applies the configured transformations
when you pass the original text to a query.

Use `is_match` for a boolean and `find_match` when any one result is
sufficient. Use `find_first_match` when ordering matters. It returns the
earliest sufficient proof, ordered by the start and end of its original byte
range, followed by canonical process type and rule ID. Continue to use
`process_into` when reusing an output buffer.

- Recheck rules that relied on intermediate transformation stages. Each
  segment can use an eligible terminal view. With `DELETE`, the original
  and deleted views of `a-b` can jointly satisfy `ab&a-b`.
- Recheck repeated alternatives. `x|x&x|x` needs two occurrences. Canonical
  alternatives that describe the same match span contribute one occurrence.
- Handle invalid rule errors. Empty alternatives, rules without a positive
  segment and literals that transform to empty text return `BuildError`.
- The active workspace covers the Rust API. Python, Java and C migration
  follows the Rust core acceptance work.

## Test and measure

The repository pins `nightly-2026-11-13` with `rustfmt`, `clippy`, `rust-src`
and `llvm-tools-preview`. `just` uses Forge when installed, and Forge artifacts
go to `target/forge`. Set `MATCHER_BACKEND=llvm` to use plain Cargo and LLVM.
The default `auto` mode falls back to Cargo when Forge is unavailable. CI uses
direct Cargo and does not require Forge.

Run `just test` for Rust tests and `just lint-check` for formatting, Clippy
and documentation. The workspace currently contains the Rust core.

Run `just bench` for build, boolean, exhaustive and position timings. Pass case
name substrings, such as `just bench tiny-hit`, to limit the run.
Use `MATCHER_BACKEND=llvm just bench tiny-hit` for an LLVM run.

To compare the current engine with the pinned v1 baseline, use an independent
clean checkout of commit `57cbd7e`:

```sh
python3 scripts/compare_rust_matrix.py \
  --baseline /path/to/v1-checkout \
  --output target/matrix-paired \
  --rounds 5
```

The script builds both versions with the repo's active rustup toolchain and
Cargo's LLVM backend, then records raw alternating results and toolchain
metadata. This keeps the comparison reproducible even though the v1 adapter
lives in a temporary directory. The v2 crate has no dependency on v1.


Measure allocation counts, requested heap and concurrent retained state in a
fresh process with the optional resource probe:

```sh
cargo build --locked --release -p matcher_rs --example measure_resources --features _resources
target/release/examples/measure_resources dictionary build 100000 0 all
target/release/examples/measure_resources dictionary cold 100000 4 all
target/release/examples/measure_resources dictionary warm 100000 4 all
```

The probe measures allocations made during the selected phase. A warm run
prepares one query per worker before the measurement starts. A `tail` run
measures a long query followed by a short query and reports the heap retained
after both. Use `--adaptive`
to test the experimental proof selector. Use `--sparse-state` to force sparse
query state or `--adaptive-state` to select it for large dictionaries and
short inputs. The `dense-dictionary tail` fixture fills dense scratch before
measuring retained state after a short query. It drops the caller-owned
result buffer between queries. For whole-process peak RSS, invoke
the same binary with `--rss` under `/usr/bin/time -l` on macOS or
`/usr/bin/time -v` on Linux.
