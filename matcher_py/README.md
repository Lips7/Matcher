# Matcher Python Bindings

Python bindings for [Matcher](https://github.com/Lips7/Matcher), a Rust engine for logical pattern matching and text transformation. See the [Rust design](../DESIGN.md) for the matching contract and [type stubs](./matcher_py.pyi) for the Python API.

## Installation

```shell
pip install matcher_py
```

To build from source with the stable Rust toolchain, `just` and `uv`:

```shell
just build-py
just test-py
```

To build a wheel, run `uv run maturin build --release` from `matcher_py/`.

## Usage

```python
from matcher_py import MatcherBuilder, Transform

builder = MatcherBuilder()
builder.add_rule(1, Transform.NONE, "hello&world")
builder.add_rule(2, Transform.DELETE_NORMALIZE, "cat")
matcher = builder.build()

assert matcher.is_match("hello world")
assert matcher.find_any("ＣＡＴ") == 2
ids = matcher.match_ids("hello world cat")
hit = matcher.find("ＣＡＴ")
if hit is not None:
    rule = matcher.rule(hit.id)
    print(rule.expression, hit.start, hit.end)
```

IDs must be globally unique across transformations. `rule(id)` returns the original expression and canonical transform, or `None`. `find` returns a match with an ID and half-open UTF-8 byte offsets in the original text. `find_all` returns one earliest proof per matching rule, in unspecified order. `match_ids` returns IDs in unspecified order; `find_any` returns any matching ID or `None`.

The batch methods `batch_is_match`, `batch_find_any`, `batch_match_ids`, `batch_find`, and `batch_find_all` return results in input order. Queries release the GIL and can run concurrently on the same matcher. `heap_bytes()` estimates compiled heap usage.

Construct directly from a nested dict or JSON bytes:

```python
import json
from matcher_py import Matcher, Transform

table = {Transform.NONE: {1: "color|colour", 2: r"\bcat\b"}}
matcher = Matcher.from_dict(table)
restored = Matcher(json.dumps(table).encode())
```

Matchers also support pickle. The builder drains its rules on every build attempt, including failed attempts. Add rules again before retrying. Expressions support `&` (AND), `|` (OR), `~` (NOT), and `\b` (word boundary). Repeated terms require repeated occurrences.

### Transform

* `NONE`: No transformation.
* `VARIANT_NORM`: CJK variant normalization. Based on [VARIANT_NORM](../matcher_rs/process_map/VARIANT_NORM.txt).
  * `測試` -> `测试`
  * `現⾝` -> `现身`
* `DELETE`: Delete all punctuation, special characters, separator characters, and configured control/format codepoints. Based on [TEXT_DELETE](../matcher_rs/process_map/TEXT-DELETE.txt).
  * `hello, world!` -> `helloworld`
  * `《你∷好》` -> `你好`
* `NORMALIZE`: Apply scalar NFKC normalization and case folding.
  * `ＡＢⅣ①℉` -> `abiv1°f`
  * `ⅠⅡⅢ` -> `iiiiii`
* `ROMANIZE`: Convert CJK characters to space-separated romanization (Pinyin, Romaji, RR). Based on [ROMANIZE](../matcher_rs/process_map/ROMANIZE.txt).
  * `你好` -> ` ni  hao `
  * `西安` -> ` xi  an `
* `ROMANIZE_CHAR`: Convert CJK characters to romanized form without boundary spaces. Based on [ROMANIZE](../matcher_rs/process_map/ROMANIZE.txt).
  * `你好` -> `nihao`
  * `西安` -> `xian`
* `EMOJI_NORM`: Convert emoji to English words (CLDR short names) and strip modifiers. Based on [EMOJI_NORM](../matcher_rs/process_map/EMOJI_NORM.txt).
  * `👍🏽` -> `thumbs_up`
  * `🔥` -> `fire`
* `DIACRITIC` (128), `CONFUSABLE` (256), and `NUMBER` (512): strip diacritics, map confusable characters, and normalize numbers respectively.

`Transform` is a Python `enum.IntFlag`. Combine flags with `|`. Values are validated when rules are added. `NONE` is removed from combinations containing other flags. Pre-defined combinations like `DELETE_NORMALIZE` and `VARIANT_NORM_DELETE_NORMALIZE` are provided for convenience.

When both romanization modes are set, `ROMANIZE` wins. See [transform order and limitations](../matcher_rs/README.md#choosing-transforms).

## Error Handling

- Construction raises `ValueError` for invalid JSON, transformations, expressions, or duplicate IDs.
- Queries operate on the compiled matcher and release the GIL.

## Contributing

Contributions to `matcher_py` are welcome! If you find a bug or have a feature request, please open an issue on the [GitHub repository](https://github.com/Lips7/Matcher). If you would like to contribute code, please fork the repository and submit a pull request.

## License

`matcher_py` is licensed under the MIT OR Apache-2.0 license.

## More Information

For more details, visit the [GitHub repository](https://github.com/Lips7/Matcher).

Use `MatcherBuilder.add_literal(id, transform, text)` to add text containing rule operators literally. Rule metadata exposes the encoded expression, such as `|=AT&T`.
