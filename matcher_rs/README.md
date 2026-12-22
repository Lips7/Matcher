# matcher_rs

Build a matcher once and share it across threads. Choose a query based on
the evidence you need. `is_match` returns a boolean, `find_any` returns any
satisfied ID, and `match_ids` returns every satisfied ID once. Use `find` for
the earliest proof and `find_all` for one earliest proof per rule. Ranges
are half-open UTF-8 byte offsets in the original string. Earliest means the
smallest start, then the smallest end, then the smallest rule ID. Result lists
have no guaranteed rule order.

## Building and querying

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_expression(8, Transform::NONE, "cat|dog&food~spoiled")
        .add_expression(9, Transform::DELETE | Transform::NORMALIZE, "ab")
        .build()?;

    assert!(matcher.is_match("dog food"));
    assert!(!matcher.is_match("dog food is spoiled"));
    assert_eq!(matcher.rule(9).unwrap().text, "ab");
    assert_eq!(matcher.find("中Ａ-b").unwrap().range(), 3..8);
    Ok(())
}
```

The first valid rule for each ID wins across transforms. Invalid rules and
duplicates are skipped with one stderr warning showing up to ten examples.
Building fails if no valid rules remain. Both zero and `u32::MAX` are valid IDs.
Unknown bits and conflicting romanization modes invalidate that rule.
Rust builder methods require `Transform`. Use `Transform::checked(bits)` to
validate an external mask before passing it to the builder. `matcher.rule(id)`
returns the original `text`, `kind` (`RuleKind::Literal` or `RuleKind::Expression`),
ID and transform. Only the text is borrowed.

With the optional `serde` feature, deserialize a list of rules into `Matcher`.
Each entry requires an ID, a transform and exactly one text field. Unknown
fields, duplicate fields, missing fields, wrong types and values outside the
`u32` ID or `u16` mask range reject the whole table. A well-formed row with
unknown mask bits, conflicting flags or an invalid expression is skipped with
the same warning as a builder rule.
Serialization writes rules in ascending ID order. Loading rebuilds the indexes.

```json
[
  {"id": 1, "transform": 4, "literal": "AT&T"},
  {"id": 2, "transform": 0, "expression": "无{2}&天"}
]
```

## Literal text and rule expressions

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_literal(1, Transform::NORMALIZE, "AT&T")
        .add_expression(2, Transform::NORMALIZE, "phone|mobile&plan~cancel")
        .build()?;
    assert_eq!(matcher.match_ids("at&t"), [1]);
    assert!(!matcher.is_match("T ... AT"));
    assert!(matcher.is_match("mobile plan"));
    assert!(!matcher.is_match("phone plan cancel"));
    Ok(())
}
```

`add_literal` treats all characters literally, including braces and `\b`.
In expressions, `a|b&c` requires either a or b, plus c. A tilde introduces a
document-wide veto. Equivalent conditions intersect their limits after transformation, so
`a&a` means `a` and `x~A~a` under `NORMALIZE` means `x~a`.
Word boundaries next to nonword characters are always satisfied, so `\b!`
and `!` are equivalent. The compiler validates each bound before merging
equivalent conditions.
It skips rules with conflicting limits and rules where every alternative of
a required condition is explicitly forbidden. For example, `a|b~a~b` is
invalid, while `a|b~a` can match `b`. A required minimum cannot exceed
the maximum for a set covering all its remaining alternatives. Thus
`a{2}&a|b{0,1}` is invalid. Independent limits can also prove a conflict.
For example, `a|b{3}&a{0,1}&b{0,1}` requires three hits but permits at most
two. Validation only checks direct conflicts, not general satisfiability.
Word guards matter here. The rule
`a~\ba\b` can match `cat` because the veto applies only to standalone words.

A suffix on a segment specifies its count. `{n}` means exactly n, `{n,}` at
least n, and `{n,m}` an inclusive range. The suffix applies to all alternatives
in the segment. `a|b{2}` accepts `aa`, `ab` and `bb`, and rejects `aba`.
Use `x&y{0,2}` for at most two y occurrences and `x~y` for none.
Bounds are unsigned decimal `u32` values. A finite upper bound must leave
room for one more occurrence in a `u32`. Counts on vetoes, `{0,}`, reversed
ranges and rules with no required positive hit are invalid.

Count distinct intervals in a single transformed view. Overlaps count, so
`aa{2}` matches `aaa`. With `NORMALIZE`, `s{2}` matches `ß`. Different positive
segments can use different views. Exceeding a maximum in any eligible view
vetoes the entire rule. A proof covers the earliest evidence for required
minimums. Optional hits do not extend it.

A leading or trailing `\b` on an alternative rejects an edge between two
Unicode alphanumeric characters or underscores. Check edges in the searched
view. For example, `\bcat\b` accepts `猫，cat。` and rejects `猫cat`.

## Choosing transforms

Combine flags with `|`. The table lists the main stages in execution order. Numeric bit values are
stable identifiers in a `u16` mask. Use `NONE` (0, the default) for exact matching. Test for identity
with `flags == Transform::NONE`. Every mask contains the empty set of bits,
so `flags.contains(Transform::NONE)` always returns true.

| Flag | Value | Meaning |
| --- | ---: | --- |
| `DELETE` | 2 | Also search input with punctuation, marks, symbols and separators removed |
| `NORMALIZE` | 4 | Apply NFKC and case folding per scalar, such as Ａ → a and ß → ss |
| `VARIANT` | 1 | Unify configured CJK variants, such as 國 → 国 |
| `DIGIT` | 32 | Map individual digits, including 一 and 壹, to ASCII digits |
| `ROMANIZE` | 64 | Separate mapped syllables from adjacent text |
| `ROMANIZE_COMPACT` | 128 | Concatenate readings, such as 西安 → xian |
| `EMOJI` | 256 | Map emoji to spaced English names and strip configured modifiers |
| `DIACRITIC` | 8 | Strip Latin accents and combining marks in U+0300..U+036F |
| `CONFUSABLE` | 16 | Fold selected non-ASCII lookalikes to Latin letters |

`DELETE` applies only to input. It preserves a companion view with all other
selected transforms. Thus `ab` can match `a-b`, while the rule `a-b` still
requires punctuation. `EMOJI` protects mapped emoji during deletion and
normalization.

With `NORMALIZE | VARIANT`, both 車 (U+F902) and 車 map to 车.
With `EMOJI | DIACRITIC`, 🪅, `piñata` and `pinata` match each other.

Use `NORMALIZE | DIACRITIC` to match `cafe` against `CAFÉ`. Scalar normalization
cannot compose adjacent code points. `DIGIT` leaves units such as 十 and 京
intact. Explicit digit mappings take priority over `NORMALIZE` and `VARIANT`,
so `⑴` maps to `1` and `參` to `3`. Digit conversion also applies to their
output, so `⼀` becomes `一` and then `1`.

Flags compose in order. Adding a flag can change which strings match.
For example, `CONFUSABLE` alone maps `ſ` to `f`. With `NORMALIZE` enabled,
`ſ` first becomes `s` and the visual fold preserves that ASCII letter.
Choose at most one romanization mode. Readings are context independent.

`ROMANIZE` and `EMOJI` separate generated tokens from neighboring text with
one ASCII space. They reuse existing spaces, preserve repeated spaces and
never add spaces at the start or end of a view. With both flags enabled,
configured emoji modifiers disappear before syllable spacing is determined.
With `DIACRITIC`, combining marks are removed before inserting separators.
Latin accents in generated names are folded after tokenization.

- `中国` and `zhong guo` match in either direction. `中  国` retains two spaces.
- A generated token at a rule edge requires a word boundary. The rule `西`
  matches `xi` and misses `先` (`xian`). Plain ASCII rules match substrings.
- `🔥` matches `fire`. A literal space cannot match `🔥` alone. The text
  `a🔥b` yields `a fire b`, and a hit on `fire` maps back to the emoji.

## Batch and reusable buffers

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder().add_expression(7, Transform::NONE, "猫").build()?;
    let (mut ids, mut offsets) = (Vec::new(), Vec::new());
    matcher.batch_match_ids_into(&["猫", "", "小猫"], &mut ids, &mut offsets);
    assert_eq!(offsets, [0, 1, 1, 2]);
    assert_eq!(ids, [7, 7]);
    Ok(())
}
```

All `*_into` methods clear their output vectors before writing results,
including on empty input. Batch methods also reset the offsets vector.
Row `i` occupies `offsets[i]..offsets[i + 1]` in the result vector.
Offsets count results. An empty batch leaves offsets equal to `[0]`.
Rows preserve document order. Rule order within a row is unspecified.

All five queries have single-threaded `batch_*` methods. Enable `parallel`
and use `par_batch_*` to opt into the current Rayon pool. A caller can
select its own pool with `pool.install(|| matcher.par_batch_match_ids(&texts))`.

See the [design guide](https://github.com/Lips7/Matcher/blob/master/DESIGN.md)
for rule semantics, tie-breaking and execution plans.

Licensed under Apache-2.0 or MIT, at your option.
