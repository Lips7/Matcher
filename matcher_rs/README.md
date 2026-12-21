# matcher_rs

Build a matcher once and share it across threads. Choose a query based on
the evidence you need. `is_match` returns a boolean, `find_any` returns any
satisfied ID, and `match_ids` returns every satisfied ID once. Use `find` for
the earliest proof and `find_all` for one earliest proof per rule. Ranges
are half-open UTF-8 byte offsets in the original string.

## Building and querying

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_rule(8, Transform::NONE, "cat|dog&food~spoiled")
        .add_rule(9, Transform::DELETE | Transform::NORMALIZE, "ab")
        .build()?;

    assert!(matcher.is_match("dog food"));
    assert!(!matcher.is_match("dog food is spoiled"));
    assert_eq!(matcher.rule(9).unwrap().expression, "ab");
    assert_eq!(matcher.find("中Ａ-b").unwrap().range(), 3..8);
    Ok(())
}
```

IDs must be unique across all transforms. Both zero and `u32::MAX` are
valid. Use `Transform::checked(bits)` to validate external flags. `NONE`
is discarded when combined with other flags. `Matcher::new(&table)`
accepts nested maps keyed by transform and ID. `matcher.rules()` iterates
over the compiled metadata without copying expressions.

With the optional `serde` feature, deserialize a nested map such as
`{"1":{"8":"cat|dog&food~spoiled"}}` directly into `Matcher`. Serializing
a matcher produces its canonical rule table. Reading that table rebuilds
the indexes. Duplicate keys in the input are rejected during deserialization.

## Batch and reusable buffers

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder().add_rule(7, Transform::NONE, "猫").build()?;
    let (mut ids, mut offsets) = (Vec::new(), Vec::new());
    matcher.batch_match_ids_into(&["猫", "", "小猫"], &mut ids, &mut offsets);
    assert_eq!(offsets, [0, 1, 1, 2]);
    assert_eq!(ids, [7, 7]);
    Ok(())
}
```

`match_ids_into` and `find_all_into` append. Their batch counterparts
replace both vectors. Row `i` occupies `offsets[i]..offsets[i + 1]` in
the result vector. Offsets count results. Empty input leaves `[0]`.
Rows preserve document order. Rule order within a row is unspecified.

All five queries have single-threaded `batch_*` methods. Enable `parallel`
and use `par_batch_*` to opt into the current Rayon pool. A caller can
select its own pool with `pool.install(|| matcher.par_batch_match_ids(&texts))`.

See the [design guide](https://github.com/Lips7/Matcher/blob/master/DESIGN.md)
for rule semantics, tie-breaking and execution plans.

Licensed under Apache-2.0 or MIT, at your option.
