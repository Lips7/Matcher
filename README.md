# Matcher

Matcher compiles a set of Unicode text rules once and runs them against UTF-8
messages or documents. The Rust core provides existence, exhaustive and
earliest-position queries. The [Rust core](matcher_rs/README.md) powers the
[Python](matcher_py/README.md), [Java](matcher_java/README.md) and
[JavaScript](matcher_node/README.md) bindings.

## Quick start

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_expression(42, Transform::DELETE, "ab")
        .build()?;
    assert_eq!(matcher.match_ids("中a-b"), [42]);

    let hit = matcher.find("中a-b").unwrap();
    assert_eq!(hit.range(), 3..6);
    Ok(())
}
```

| Single text | Batch | Result per text |
| --- | --- | --- |
| `is_match` | `batch_is_match` | Whether any rule is satisfied |
| `find_any` | `batch_find_any` | Any satisfied rule ID, or none |
| `match_ids` | `batch_match_ids` | All satisfied rule IDs |
| `find` | `batch_find` | Earliest proof, or none |
| `find_all` | `batch_find_all` | One earliest proof per satisfied rule |

Each ID is a unique unsigned 32-bit integer within a matcher. Zero and
`u32::MAX` are valid. The first valid rule for an ID wins, including across transforms.
Invalid rules and duplicates are skipped with one stderr warning showing up to
ten examples. Construction fails when no valid rules remain. Look up a rule with `matcher.rule(id)` to access its
original text, rule kind and transform flags.

`Match { id, start, end }` uses half-open UTF-8 byte offsets in the original
text. A proof covers the required positive terms, including any gap between
them. The earliest proof minimizes start, then end, then rule ID. Repeated occurrences can establish a rule only once. All-result
queries leave rule order unspecified. Batch rows preserve input order.

Batch calls run on the calling thread. Workers can share a matcher and
process independent batches. Rust also supports [reusable buffers](matcher_rs/README.md).

## Rules

Use `add_literal` for text such as `AT&T`, `a|b` or `x{2}`. Only `add_expression` parses
operators. Both preserve the original text and apply the selected transforms.

| Expression | Meaning |
| --- | --- |
| `a\|b&c` | Either a or b, plus c |
| `a~b` | Require a and veto the document if b occurs |
| `无{2}` | Exactly two occurrences, as in 无法无天 |
| `无{2,}` | At least two occurrences |
| `天&无{0,2}` | Require 天 and allow at most two occurrences of 无 |
| `苹果\|香蕉{2,3}` | Two or three occurrences of either fruit in total |
| `\bcat\b` | Match cat with both word edges, including in 猫，cat。 |

For count limits, word boundaries and transform behavior, see the
[matching contract](matcher_rs/README.md#literal-text-and-rule-expressions).

## Development

[Design](DESIGN.md) describes compilation, matching and position tracking.
The [changelog](CHANGELOG.md) covers releases and migrations.
For this checkout, read the [rule contract](matcher_rs/README.md#literal-text-and-rule-expressions)
and [Python type stubs](matcher_py/matcher_py.pyi) directly. Package pages
link to the corresponding release tag.

Run `just check-corpus` to verify the complete development and holdout
[benchmark data](data/README.md) without timing queries. The CI corpus job
runs this separately from `just verify`.

Run `just bench-baseline` on an idle machine to pin a standard reference.
It stores five independent runs and their per-row medians in
`scripts/bench_records`. Use `just bench-baseline full` for full coverage.
Both tiers include `decisions` for mixed dictionaries, evidence sharing and transformed scans.
Run `cargo bench -p matcher_rs --bench suite -- --focus decisions` to isolate those cases.
`just bench` compares with the latest compatible calibration, falling back
to the last compatible run. Both `MATCHER_BENCH_QUERY` and
`MATCHER_BENCH_SAMPLE_MS` affect compatibility.

Treat a single comparison as a screen. Check absolute time alongside percent
changes. For close calls run `just bench-pair BASE HEAD SUITE/CASE` with
explicit `--query` and `--sample-ms` options. Pass the same binary twice
to measure local noise. The paired runner alternates ABBA and BAAB for
six blocks. Rebuild both binaries when the benchmark changes.

Run `just test-quick` for the Rust core or `just test-rs` for the default,
Serde and all-feature workspace suites, including doctests. `just verify`
also checks the bindings, scripts and documentation. For JavaScript, install Bun
and Node.js, run `rustup target add wasm32-wasip1`, then `just test-node`. When `just-lsp` is
installed, `just lint-check` and the pre-commit hook treat its Justfile
diagnostics as errors. Run `just lint-just` to check task files alone.
For a filtered run, use `cargo test -p matcher_rs FILTER` directly. The test recipes take no
arguments so they can be combined with other recipes.

Local tests use `forge test --fast` when Forge is installed. Set
`MATCHER_BACKEND=llvm` to use Cargo. Cargo uses `cargo-nextest` when
available and falls back to `cargo test` if it is missing locally.
CI installs nextest and runs without retries. Doctests run separately.
