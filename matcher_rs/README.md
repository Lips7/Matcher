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
accepts nested maps keyed by transform and ID. `matcher.rule(id)` borrows
the stored expression and returns the canonical transform for that ID.

With the optional `serde` feature, deserialize a nested map such as
`{"1":{"8":"cat|dog&food~spoiled"}}` directly into `Matcher`. Serializing
a matcher produces its canonical rule table. Reading that table rebuilds
the indexes. Duplicate keys in the input are rejected during deserialization.

## Literal text and rule expressions

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_literal(1, Transform::NORMALIZE, "AT&T")
        .add_rule(2, Transform::NORMALIZE, "phone|mobile&plan~cancel")
        .build()?;
    assert_eq!(matcher.match_ids("at&t"), [1]);
    assert!(!matcher.is_match("T ... AT"));
    assert!(matcher.is_match("mobile plan"));
    assert!(!matcher.is_match("phone plan cancel"));
    Ok(())
}
```

`add_literal` treats operators and leading or trailing `\b` as text. When the
text would otherwise be parsed as syntax, the stored expression starts with
`|=`. Rebuild from metadata with `add_rule` to decode this prefix exactly once.
For example, the literal `|=x` is stored as `|=|=x`.

In expressions, `a|b&c` requires either `a` or `b`, plus `c`. Repeating a
segment raises its occurrence threshold. A qualifying negative segment
vetoes the whole document, even when it appears after all positive terms.
`\b` checks edges in the transformed view. ASCII letters, digits, underscore
and every non-ASCII byte count as word bytes, including non-ASCII punctuation.

## Choosing transforms

Combine flags with `|`. The table follows execution order. Flags use a
`u16` mask. Use `NONE` (1) for exact matching.

| Flag | Value | Meaning |
| --- | ---: | --- |
| `VARIANT_NORM` | 2 | Unify configured CJK variants, such as 國 → 国 |
| `DELETE` | 4 | Also search a view with punctuation, marks, symbols and separators removed |
| `NORMALIZE` | 8 | Apply NFKC and case folding per scalar, such as Ａ → a and ß → ss |
| `DIACRITIC` | 128 | Strip Latin accents and combining marks in U+0300..U+036F |
| `CONFUSABLE` | 256 | Fold selected non-ASCII lookalikes to Latin letters |
| `NUMBER` | 512 | Map individual digits, including 一 and 壹, to ASCII digits |
| `ROMANIZE` | 16 | Surround each mapped syllable with spaces |
| `ROMANIZE_CHAR` | 32 | Concatenate readings, such as 西安 → xian |
| `EMOJI_NORM` | 64 | Map individual emoji to English names and strip configured modifiers |

For example, use `NORMALIZE | DIACRITIC` to match `cafe` against `CAFÉ`.
`NORMALIZE` alone preserves the accent. Scalar normalization cannot compose
adjacent code points. `NUMBER` leaves units such as 十 and 京 intact.
`ROMANIZE` takes precedence over `ROMANIZE_CHAR` when both are selected.
Its spaces distinguish 西 from 先 when the rule contains 西. Literal ASCII
substrings still match inside readings. Readings are context independent.
With `EMOJI_NORM`, Delete and Normalize preserve mapped emoji for expansion.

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
