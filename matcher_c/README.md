# Matcher C bindings

C11 bindings for [Matcher](https://github.com/Lips7/Matcher). See the
[matching contract](../DESIGN.md) and [header](matcher_c.h).

Build with `just build-native` and run the C tests with `just test-c`.
Include `matcher_c.h` and link with `-L/path/to/target/release -lmatcher_c -Wl,-rpath,/path/to/target/release`.
Forge builds use `target/forge/release` for both paths.

## Construction

```c
#include "matcher_c.h"

int main(void) {
    MatcherBuilder *builder = matcher_builder_new();
    if (!builder) return 1;
    if (!matcher_builder_add_rule(builder, 42, TRANSFORM_DELETE, "hello&world")) {
        matcher_builder_free(builder);
        return 1;
    }
    Matcher *matcher = matcher_builder_build(builder); // consumes builder
    if (!matcher) return 1;

    if (matcher_is_match(matcher, "hello, world")) {
        MatcherMatch hit;
        if (matcher_find(matcher, "hello, world", &hit)) {
            // hit.id and [hit.start, hit.end) identify the match
        }
    }
    matcher_free(matcher);
    return 0;
}
```

Alternatively, use `matcher_new("{\"1\":{\"42\":\"cat|dog\"}}")`.
The JSON maps transform bits to objects mapping IDs to expressions. IDs must
be globally unique, including across transforms. Construction returns NULL
for invalid rules or duplicate IDs. The builder copies expressions.

## Queries

| Function | Result |
| --- | --- |
| `matcher_is_match` | Whether any rule matches |
| `matcher_find_any` | Any matching ID through an output pointer |
| `matcher_match_ids` | All matching IDs |
| `matcher_find` | A match through an output pointer |
| `matcher_find_all` | One earliest proof per matching rule |
| `matcher_rule` | An owned copy of the rule expression and transform |

Results are unordered. Match ranges are half-open UTF-8 byte offsets in the
original text. ID zero and UINT32_MAX are valid. Single-result functions
return false when no match is found or input is invalid. List functions return
NULL on invalid input and an allocated empty list when nothing matches.



## Batch queries

Each batch function returns an array in input order. Pass the original count
to the corresponding free function. A zero count or invalid input returns
NULL. Each string must be valid NUL-terminated UTF-8.

| Function | Free function |
| --- | --- |
| `matcher_batch_is_match` | `matcher_bool_array_free` |
| `matcher_batch_find_any` | `matcher_optional_id_array_free` |
| `matcher_batch_find` | `matcher_optional_match_array_free` |
| `matcher_batch_match_ids` | `matcher_id_lists_free` |
| `matcher_batch_find_all` | `matcher_match_lists_free` |

Optional results use a separate `found` field. Free batch lists as a whole,
without freeing their individual elements.

Use `matcher_heap_bytes` to estimate owned matcher storage.

## Ownership

All input strings remain owned by the caller. Free allocated rules and lists
with the functions declared in the header. Free functions accept NULL.
The string returned by `matcher_version` is static. An unused builder must
be freed, and a builder passed to build must never be reused, even on failure.
Pointers must refer to valid objects of the indicated type. The library
cannot validate arbitrary pointers. Do not modify result fields or pointers
before freeing them. Input strings end at the first NUL byte. Invalid UTF-8
returns false or NULL, including when any batch input is invalid.

## Transform masks

`Transform` is a 16-bit unsigned mask. Recompile C clients against the updated header. The additional flags are `TRANSFORM_DIACRITIC` (128), `TRANSFORM_CONFUSABLE` (256), and `TRANSFORM_NUMBER` (512).

Use `matcher_builder_add_literal` to add text containing rule operators literally. Rule metadata exposes the encoded expression, such as `|=AT&T`.
