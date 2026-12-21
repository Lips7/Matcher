# Matcher

`matcher_rs` is the Rust core of Matcher 2.0, a compiled Unicode text-rule
matcher. This `2.0.0-alpha.1` release is experimental: the Rust API and rule
semantics may change before stable release. Python, Java, and C bindings are
not part of this crate.

## Quick start

```toml
[dependencies]
matcher_rs = "2.0.0-alpha.1"
```

```rust
use matcher_rs::{ProcessType, SimpleMatcherBuilder};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = SimpleMatcherBuilder::new()
        .add_word(ProcessType::None, 11, "foo&baz")
        .add_word(ProcessType::Delete, 12, "ab")
        .build()?;

    let text = "a-b foo bar baz";
    assert!(matcher.is_match(text));

    // `process` returns every matching rule once; result order is unspecified.
    let ids: Vec<_> = matcher.process(text).iter().map(|rule| rule.word_id).collect();
    assert!(ids.contains(&11));
    assert!(ids.contains(&12));

    // The earliest proof is reported in the original text's UTF-8 byte offsets.
    let first = matcher.find_first_match(text).unwrap();
    assert_eq!(first.result.word_id, 12);
    assert_eq!(first.start..first.end, 0..3); // "ab" matched across the deleted hyphen
    Ok(())
}
```

`ProcessType` flags can be combined with `|`, for
example `ProcessType::VariantNorm | ProcessType::Delete`. Rules use `|` for
alternatives, `&` for required segments, `~` for a veto, and `\b` for word
edges. Different positive segments can be satisfied in different eligible
views. A repeated segment reaches its threshold within a single view. With
`Delete`, both the full pipeline and the pipeline with `Delete` skipped are
eligible.

Use `is_match` when only a boolean is needed, `process` for all matching rules,
`find_match` for any one rule, and `find_first_match` when the earliest
original-text proof matters. Batch methods apply these queries in input order.

The `batch_*` methods always use one thread. For eligible raw literal dictionaries,
`batch_is_match`, `batch_find_match` and `batch_process` can interleave four documents on one
thread. Enable `parallel` to opt in to the separate `par_batch_*` methods.

```toml
[dependencies]
matcher_rs = { version = "2.0.0-alpha.1", features = ["parallel"] }
```

Call `par_batch_is_match`, `par_batch_process`, `par_batch_find_match` or
`par_batch_find_first_match` to use the current Rayon pool. A caller can choose
its own pool with `pool.install(|| matcher.par_batch_process(&texts))`.
Results preserve document order. Enabling the feature leaves ordinary
`batch_*` calls on the calling thread.

Enable the optional `serde` feature to serialize results and read or write
numeric process flags. See the [design guide](https://github.com/Lips7/Matcher/blob/master/DESIGN.md)
for rule evaluation and original-text offsets.

## Contiguous UTF-8 batches

`Utf8Batch` borrows non-null UTF-8 rows from Arrow-style values and signed
32-bit byte offsets. Validate once and reuse the view on the calling thread.
Check the validity bitmap upstream and reject or handle null rows separately.
Repeated offsets encode empty strings. A slice may start at a nonzero offset.

```rust
use matcher_rs::{ProcessType, SimpleMatcher, Utf8Batch};

let matcher = SimpleMatcher::builder()
    .add_word(ProcessType::NONE, 7, "猫")
    .build()?;
let batch = Utf8Batch::try_new("x猫y".as_bytes(), &[1, 4, 4, 5]).unwrap();
assert_eq!(batch.is_match(&matcher), [true, false, false]);
let (mut results, mut rows) = (Vec::new(), Vec::new());
batch.process_into(&matcher, &mut results, &mut rows);
assert_eq!(rows, [0, 1, 1, 1]);
assert_eq!(results[rows[0]..rows[1]][0].word_id, 7);
# Ok::<(), matcher_rs::MatcherError>(())
```

The view also supports `find_match`, `find_first_match` and `process`.
Positions are byte ranges relative to each row. The view's `process_into`
replaces both vectors on every call. Row offsets index results, with a final
offset equal to the result count. Scalar `SimpleMatcher::process_into` still
appends. For inputs beyond the i32 offset range, split at row boundaries
and rebase each chunk. No Arrow dependency is required.

## License

Licensed under either Apache-2.0 or MIT, at your option.
