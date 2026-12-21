# Matcher

`matcher_rs` compiles Unicode text rules for repeated single-text and batch
queries. The example targets this workspace's breaking API.

## Quick start

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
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
    Ok(())
}
```

`Transform` flags can be combined with `|`, for
example `Transform::VARIANT_NORM | Transform::DELETE`. Rules use `|` for
alternatives, `&` for required segments, `~` for a veto, and `\b` for word
edges. Different positive segments can be satisfied in different eligible
views. A repeated segment reaches its threshold within a single view. With
`Delete`, both the full pipeline and the pipeline with `Delete` skipped are
eligible.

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

The `batch_*` methods always use one thread. For eligible raw literal dictionaries,
`batch_is_match`, `batch_find_any` and `batch_match_ids` can interleave four documents on one
thread. Enable `parallel` to opt in to the separate `par_batch_*` methods.

Call `par_batch_is_match`, `par_batch_match_ids`, `par_batch_find_any`,
`par_batch_find` or `par_batch_find_all` to use the current Rayon pool.
A caller can choose its own pool with `pool.install(|| matcher.par_batch_match_ids(&texts))`.
Results preserve document order. Enabling the feature leaves ordinary
`batch_*` calls on the calling thread.

Enable the optional `serde` feature to serialize results and read or write
numeric transform flags. See the [design guide](https://github.com/Lips7/Matcher/blob/master/DESIGN.md)
for rule evaluation and original-text offsets.

## Reusing batch output

`matcher.batch_match_ids_into(&texts, &mut results, &mut offsets)` and
`matcher.batch_find_all_into(&texts, &mut matches, &mut offsets)` replace
both vectors on each call. Row `i` occupies `&results[offsets[i]..offsets[i + 1]]`.
Offsets count matches. Empty input produces `[0]`. The single-document
`match_ids_into` and `find_all_into` append to an existing vector.

## License

Licensed under either Apache-2.0 or MIT, at your option.
