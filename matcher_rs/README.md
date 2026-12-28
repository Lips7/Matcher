# matcher_rs

Compile a dictionary of Unicode literals and logical expressions once, then
search many UTF-8 documents with the same matcher. A rule can require several
terms, limit their counts, or reject a document when a veto appears. Each
rule chooses its own text transformations. Matches point back to the original
document, even after characters have been removed or expanded.

Use stable Rust 1.91 or newer and run `cargo add matcher_rs@1`. All Cargo
features are optional.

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

Here `dog` and `food` satisfy the two required segments of rule 8. The
word `spoiled` vetoes that rule anywhere in the same document. Rule 9
matches the full-width letter and skips the hyphen, but its source span
still covers `Ａ-b`.

## Choosing a query

| Question | Method | Result |
| --- | --- | --- |
| Does any rule match? | `is_match` | `bool` |
| Which rule can I use as a witness? | `find_any` | `Option<RuleId>` |
| Which rules matched? | `match_ids` | `Vec<RuleId>` |
| What should I highlight first? | `find` | `Option<Match>` |
| What should I highlight for each rule? | `find_all` | `Vec<Match>` |

A **proof** is a span covering the evidence needed to satisfy a rule.
`find` minimizes the tuple `(start, end, id)`. `find_any` can return a
different ID. Both exhaustive queries return each matching rule once in
unspecified order. Sort their results before comparing them across runs.

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_literal(10, Transform::NONE, "catalog")
        .add_literal(20, Transform::NONE, "cat")
        .add_literal(15, Transform::NONE, "cat")
        .build()?;

    let text = "📚 catalog, cat";
    let first = matcher.find(text).unwrap();
    // All three start together. The shorter span wins, then the smaller ID.
    assert_eq!(first.id, 15);
    assert_eq!(&text[first.range()], "cat");
    let mut ids = matcher.match_ids(text);
    ids.sort_unstable();
    assert_eq!(ids, [10, 15, 20]);
    Ok(())
}
```

A `Match` stores half-open **byte offsets** into the original UTF-8 string.
Slice the same document with `&text[hit.range()]`. An ID-only query avoids
computing these offsets. Each call evaluates a whole document. Splitting
one into separate calls can lose a match across a cut or hide a later veto.

## Rule identity and validation

The first valid rule for each ID wins across transforms. Invalid rules and
duplicates are skipped with one stderr warning showing up to ten examples.
Building fails if no valid rules remain. Both zero and `u32::MAX` are valid IDs.
Unknown bits and conflicting romanization modes invalidate that rule.
Rust builder methods require `Transform`. Use `Transform::checked(bits)` to
validate an external mask before passing it to the builder. `matcher.rule(id)`
returns the original `text`, `kind` (`RuleKind::Literal` or `RuleKind::Expression`),
ID and transform. Only the text is borrowed.

## Saving and loading a dictionary

With the optional `serde` feature, deserialize a list of rules into `Matcher`.
Each entry requires an ID, a transform and exactly one text field. Unknown
fields, duplicate fields, missing fields, wrong types and values outside the
`u32` ID or `u16` mask range reject the whole table. A well-formed row with
unknown mask bits, conflicting flags or an invalid expression is skipped with
the same warning as a builder rule.
Serialization writes the accepted rules in ascending ID order.

To handle decoding and compilation errors separately, deserialize into
`MatcherBuilder<'static>` and call `build()`. When importing rows directly
from a table, `add_raw(id, bits, kind, text)` defers mask validation until
`build()`, so a rejected row leaves its ID available to a later valid row.

```json
[
  {"id": 1, "transform": 4, "literal": "AT&T"},
  {"id": 2, "transform": 0, "expression": "无{2}&天"}
]
```

To round-trip the accepted source rules as JSON, enable `serde` and add a
format crate. Call `serde_json::to_vec(&matcher)` to save the table and
`serde_json::from_slice::<Matcher>(&bytes)` to load it. The matcher rebuilds
its indexes from those rules on each load.

```toml
[dependencies]
matcher_rs = { version = "1", features = ["serde"] }
serde_json = "1"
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

An expression consists of **segments** separated by `&` or `~`. Within a
segment, `|` separates **alternatives**. Each alternative is literal text
with optional word guards. There is no grouping syntax. Spaces are part of
the text. Use a literal rule to search for operator characters themselves.

| Expression | Requirement |
| --- | --- |
| `cat&food` | Both terms, in either order |
| `cat\|dog&food` | At least one animal and the term `food` |
| `food~spoiled\|expired` | Require `food` and veto either excluded term |
| `cat{2,3}` | Two or three occurrences of `cat` |
| `\bcat\b` | A word guard at each edge of `cat` |

### Combining conditions

A tilde introduces a document-wide veto. Equivalent conditions intersect
their limits after transformation, so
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
two. A limit shared by several alternatives counts once. For example,
`a|b|c{3}&a|b{0,1}&c{0,1}` allows at most one hit from `a|b` and one
from `c`.

Overlapping limits can also prove a conflict. In
`a|b|c|d{3}&a|b{0,1}&c|d{0,1}&a|c{0,1}`, the first two upper bounds
already allow at most two hits. Adding the last bound leaves that proof
intact. A rejected rule leaves its ID available to the next definition.

Validation groups alternatives covered by the same limits and accounts for
limits that must be used. For up to 12 remaining groups it checks the cheapest combination of covering upper bounds.
For larger sets it uses a bounded check that can miss a conflict. Validation
does not solve general satisfiability. An accepted rule can still have no
matching document and will reserve its ID. Use distinct IDs for independent
rules.
Word guards matter here. The rule `a~\ba\b` can match `cat` because the veto
applies only to standalone words.

### Counts, overlaps and views

A suffix on a segment specifies its count. `{n}` means exactly n, `{n,}` at
least n, and `{n,m}` an inclusive range. The suffix applies to all alternatives
in the segment. `a|b{2}` accepts `aa`, `ab` and `bb`, and rejects `aba`.
Use `x&y{0,2}` for at most two y occurrences and `x~y` for none.
Bounds are unsigned decimal `u32` values. A finite upper bound must leave
room for one more occurrence in a `u32`. Counts on vetoes, `{0,}`, reversed
ranges and rules with no required positive hit are invalid.

A **view** is one version of the document searched by a rule. Count distinct
intervals within one view. Overlaps count, so
`aa{2}` matches `aaa`. With `NORMALIZE`, `s{2}` matches `ß`. Different positive
segments can use different views. Exceeding a maximum in any eligible view
vetoes the entire rule. A proof covers the earliest evidence for required
minimums. Optional hits do not extend it.

```rust
use matcher_rs::{Matcher, Transform};

fn main() -> Result<(), matcher_rs::MatcherError> {
    let matcher = Matcher::builder()
        .add_expression(1, Transform::DELETE, "ab{2}&a-b")
        .build()?;
    // The stripped view contains two occurrences of "ab".
    // The companion view supplies the literal "a-b".
    assert!(matcher.is_match("ab a-b"));
    // The original spelling survives, but stripping yields only one "ab".
    assert!(!matcher.is_match("a-b"));
    // A third occurrence violates the upper bound in the stripped view.
    assert!(!matcher.is_match("ab a-b ab"));
    Ok(())
}
```

### Word guards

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
    let mut rows = matcher.batch_match_ids(&["猫", "", "小猫"]);
    assert_eq!(rows, [vec![7], vec![], vec![7]]);
    matcher.batch_match_ids_into(&["", "猫"], &mut rows);
    assert_eq!(rows, [vec![], vec![7]]);

    let mut ids = Vec::new();
    matcher.match_ids_into("猫", &mut ids);
    assert_eq!(ids, [7]);
    matcher.match_ids_into("", &mut ids);
    assert!(ids.is_empty());
    Ok(())
}
```

For single documents, `match_ids_into` and `find_all_into` clear the output
vector before writing results, including on empty input.

Batch queries return one row per document in input order. Rule order within
a row is unspecified. For repeated batches, `batch_match_ids_into` and
`batch_find_all_into` replace all rows and reuse retained row buffers.
Shrinking a batch drops the extra rows, including their allocations.

All five `batch_*` methods run on the calling thread. To use multiple cores,
share the matcher across your own workers. Give each worker a slice of
documents and combine results in slice order. Batching several documents
per worker lets the matcher interleave independent scans.

## Cargo features

All features are opt-in.

| Feature | Effect |
| --- | --- |
| `serde` | Serialize and deserialize `Matcher` and `Transform`. Deserialize `MatcherBuilder`. Serialize `Rule` and `Match`. |

## Execution and safety

The builder groups compatible rules and compiles search indexes. During
a query the matcher can share work across rules, including common prefixes
of transform pipelines. It can stop looking for a witness as soon as a rule
is proved. A rule with a veto or a finite maximum can require inspecting
the rest of the document.

Cloning a matcher shares its immutable dictionary. The matcher is `Send`
and `Sync`. Temporary state belongs to the querying thread and may retain
capacity between calls. For repeated queries, reuse the matcher and pass
your own output vectors to the `*_into` methods.

The public search API accepts safe Rust strings and slices. Internally,
vectorized scanning checks CPU support or uses instructions enabled for
the target. SIMD loads stay within initialized input. Output buffers expose
only initialized bytes. Mapping tables validate indexes and UTF-8 boundaries
before lookups use unchecked access.

## Migrating from 0.15.5

| Previous API | 1.0 API |
| --- | --- |
| `SimpleMatcherBuilder::new()` | `Matcher::builder()` or `MatcherBuilder::new()` |
| `add_word(process, id, word)` | `add_expression(id, transform, text)` for syntax or `add_literal` for plain text |
| `SimpleMatcher::process` and `process_into` | `match_ids` and `match_ids_into`, then `rule(id)` for metadata |
| `find_match` | `find_any` for a witness or `find` for the earliest source span |
| `SimpleResult::word_id` | A returned `RuleId` or `Match::id` |

In 0.15.5 a later `add_word` could replace a definition in the same
process-type bucket. IDs are now global. The first valid definition wins
across all transforms. Give rules distinct IDs if both must survive.

- **Output buffers.** The old `process_into` appended matches. Every
  `*_into` method now clears the destination first, even on a miss. To
  accumulate results, extend a separate vector.
- **Counts.** Repeated equivalent conditions now intersect their limits.
  Translate the old `a&a~b~b` to `a{2,}&b{0,1}` for at least two occurrences
  of `a` and fewer than two of `b`.
- **Parallelism.** Remove the `rayon` feature from your dependency.
  Schedule independent batches on your own workers if needed.
- **Tables.** Replace `SimpleTable` and `SimpleTableSerde` with the
  [flat rule sequence](#saving-and-loading-a-dictionary). Standalone text
  processing and the callback-based `for_each_match` API were removed.
  For repeated enumeration, reuse a vector with `match_ids_into`.

Rebuild saved tables from their original definitions. **Translate flags by
meaning.** The old `ProcessType::None` had value 1. In 1.0 that bit selects
`Transform::VARIANT`, and `Transform::NONE` is zero. Combining `NONE` with
another flag leaves that flag unchanged. Use separate IDs if you need
independent raw and transformed rules. Evidence never crosses rule IDs.

| 0.15.5 flag | Old mask | Corresponding 1.0 flag | New mask |
| --- | ---: | --- | ---: |
| `None` | 1 | `NONE` | 0 |
| `VariantNorm` | 2 | `VARIANT` | 1 |
| `Delete` | 4 | `DELETE` | 2 |
| `Normalize` | 8 | `NORMALIZE` | 4 |
| `Romanize` | 16 | `ROMANIZE` | 64 |
| `RomanizeChar` | 32 | `ROMANIZE_COMPACT` | 128 |
| `EmojiNorm` | 64 | `EMOJI` | 256 |

Translate a composite mask one flag at a time. For example, the old
`DeleteNormalize` mask was 12. Its replacement is
`Transform::DELETE | Transform::NORMALIZE` (6). Reusing 12 would silently
select `NORMALIZE | DIACRITIC`, which also passes mask validation.

In 0.15.5, `Normalize` included numeric substitutions. In 1.0,
`NORMALIZE` leaves `一` unchanged. Add `DIGIT` to match it as `1`.
Even with both flags, `Ⅳ` normalizes to `iv`, where 0.15.5 produced `4`.
Recheck rules that depend on numeric substitutions, pipeline order or
generated word boundaries.

See the [design guide](https://github.com/Lips7/Matcher/blob/v1.0.0/DESIGN.md)
for rule semantics, tie-breaking and execution plans.

Licensed under Apache-2.0 or MIT, at your option.
