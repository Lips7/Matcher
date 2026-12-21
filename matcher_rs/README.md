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

## Reusing batch output

`matcher.batch_process_into(&texts, &mut results, &mut offsets)` replaces
both vectors on each call. Row `i` occupies `&results[offsets[i]..offsets[i + 1]]`.
Offsets count matches. Empty input produces `[0]`. The single-document
`process_into` continues to append.

## License

Licensed under either Apache-2.0 or MIT, at your option.
