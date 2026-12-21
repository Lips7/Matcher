# Matcher

Matcher compiles a set of Unicode text rules once and runs them against UTF-8
messages or documents. The Rust core provides existence, exhaustive and
earliest-position queries. The workspace includes [Rust](matcher_rs/README.md),
[Python](matcher_py/README.md), [Java](matcher_java/README.md) and
[C](matcher_c/README.md). All four use the same compiled rules.

## Quick start

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_rule(42, Transform::DELETE, "ab")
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
`u32::MAX` are valid. Reusing an ID, including under a different transform,
fails construction. Look up a rule with `matcher.rule(id)` to access its
original expression and canonical transform flags.

`Match { id, start, end }` uses half-open UTF-8 byte offsets in the original
text. A proof covers the required positive terms, including any gap between
them. The earliest proof minimizes start, then end, canonical transform bits
and ID. Repeated occurrences can establish a rule only once. All-result
queries leave rule order unspecified. Batch rows preserve input order.

Batch calls run on the calling thread. Rust also supports
[reusable buffers and optional Rayon execution](matcher_rs/README.md).

## Rules

Use `add_literal` for dictionary entries such as `AT&T` and `a|b`. It applies
the selected transforms and treats the entire entry as text. Use `add_rule`
for expressions. A stored expression beginning with `|=` quotes everything
that follows, so `|=AT&T` matches the literal `AT&T`.

- `a|b` accepts either alternative within a segment.
- `a&b` requires both segments to be satisfied. Each can be satisfied in a
  different eligible text view.
- `a~b` requires `a` and is vetoed by `b` in any eligible view.
- `a&a` requires two distinct occurrences in one view. Occurrences can
  overlap; duplicate alternatives at the same interval count once.
- `\b` before or after an alternative requires the corresponding word edge.

The [transform flags](matcher_rs/README.md#choosing-transforms) select ordered transformations. Delete adds a companion view that
omits Delete and applies all other selected transformations. See [DESIGN.md](DESIGN.md)
for rule semantics, query execution and performance tradeoffs.

## Development

See [Contributing](CONTRIBUTING.md) for builds, testing, profiling and releases.
[Design](DESIGN.md) describes compilation, matching and position tracking.
The [changelog](CHANGELOG.md) covers migration from earlier APIs.
