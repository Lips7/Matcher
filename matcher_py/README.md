# Matcher Python Bindings (PyO3)

![PyPI - Version](https://img.shields.io/pypi/v/matcher_py)
![PyPI - Python Version](https://img.shields.io/pypi/pyversions/matcher_py)
![PyPI - License](https://img.shields.io/pypi/l/matcher_py)

Python bindings for the [Matcher](https://github.com/Lips7/Matcher) library — a high-performance matcher designed to solve **LOGICAL** and **TEXT VARIATIONS** problems in word matching, implemented in Rust via PyO3.

For the matching contract, see the [Rust design](../DESIGN.md).

## Features

- **Text Transformation**:
  - **VariantNorm**: CJK variant normalization.
    Example: `測試` -> `测试`
  - **Delete**: Remove specific characters.
    Example: `*Fu&*iii&^%%*&kkkk` -> `Fuiiikkkk`
  - **Normalize**: Normalize special characters to identifiable characters.
    Example: `ＡＢⅣ①℉` -> `ab41°f`
  - **Romanize**: Convert CJK characters to space-separated romanized form (Pinyin, Romaji, RR) for fuzzy matching.
    Example: `西安` -> ` xi an`, matches `洗按` -> ` xi an`, but not `先` -> ` xian`
  - **RomanizeChar**: Convert CJK characters to romanized form without boundary spaces.
    Example: `西安` -> `xian`, matches `洗按` and `先` -> `xian`
  - **EmojiNorm**: Convert emoji to English words (CLDR short names) and strip modifiers.
    Example: `👍🏽` -> `thumbs_up`, `🔥` -> `fire`
- **AND OR NOT Word Matching**:
  - Takes into account the number of repetitions of words.
  - `&` (AND): `hello&world` matches `hello world` and `world,hello`
  - `|` (OR): `color|colour` matches `color` and `colour`
  - `~` (NOT): `hello~helloo~hhello` matches `hello` but not `helloo` and `hhello`
  - `\b` (word boundary): `\bcat\b` matches "the cat" but not "concatenate"
  - Repeated segments: `无&法&无&天` matches `无无法天` (because `无` is repeated twice), but not `无法天`
  - Combined: `color|colour&bright~dark` matches "bright color" but not "dark colour"
- **Pickle Support**: `SimpleMatcher` instances can be pickled and unpickled for serialization.

## Installation

### Use pip

```shell
pip install matcher_py
```

### Build from source

Requires the Rust **nightly** toolchain.

```shell
git clone https://github.com/Lips7/Matcher.git
cd Matcher
just build-py  # build and stage the release extension
just test-py   # run the Python tests against that extension
```

These commands require `just` and `uv`. To build a distributable wheel, run
`uv run maturin build --release` from `matcher_py/`.

## Usage

All relevant types are defined in [matcher_py.pyi](./matcher_py.pyi).

### Text Process Usage

Here’s an example of how to use the `reduce_text_process` and `text_process` functions:

```python
from matcher_py import ProcessType, reduce_text_process, text_process

# Combine and reduce multiple transformations
print(reduce_text_process(ProcessType.DELETE_NORMALIZE, "hello, world!"))
# Perform a single transformation
print(text_process(ProcessType.DELETE, "hello, world!"))
```

### Simple Matcher — Builder (recommended)

```python
from matcher_py import ProcessType, SimpleMatcherBuilder

builder = SimpleMatcherBuilder()
builder.add_word(ProcessType.NONE, 1, "hello&world")
builder.add_word(ProcessType.NONE, 2, "word&word~hello")
builder.add_word(ProcessType.DELETE, 3, "hallo")
matcher = builder.build()

assert matcher.is_match("hello^&!#*#&!^#*()world")
result = matcher.process("hello,world,word,word,hallo")
print(result)
hit = matcher.find_first_match("hello,world")
if hit is not None:
    print(hit.result.word, hit.start, hit.end)  # half-open UTF-8 byte offsets
```

### Simple Matcher — JSON constructor

You can also construct from JSON bytes if you already have them:

```python
import json

from matcher_py import ProcessType, SimpleMatcher

matcher = SimpleMatcher(
    json.dumps(
        {
            ProcessType.NONE: {
                1: "hello&world",
                2: "word&word~hello"
            },
            ProcessType.DELETE: {
                3: "hallo"
            }
        }
    ).encode()
)
assert matcher.is_match("hello^&!#*#&!^#*()world")
```

### Batch word IDs

Use `batch_ids` when the next step only needs word IDs. It releases the GIL
once and skips Python result objects and word strings. Rows follow input order.
Each row contains one ID per matching rule in unspecified order. If two
matching rules use the same ID under different processing flags, the ID
appears twice.

```python
from matcher_py import ProcessType, SimpleMatcher

matcher = SimpleMatcher.from_dict({ProcessType.NONE: {7: "cat", 9: "dog"}})
assert matcher.batch_ids(["cat cat", "", "dog"]) == [[7], [], [9]]
```

### OR, NOT, and Word Boundary

```python
from matcher_py import ProcessType, SimpleMatcherBuilder

builder = SimpleMatcherBuilder()
builder.add_word(ProcessType.NONE, 1, "color|colour")                     # OR
builder.add_word(ProcessType.NONE, 2, "banana~peel")                      # NOT
builder.add_word(ProcessType.NONE, 3, r"\bcat\b")                         # word boundary
builder.add_word(ProcessType.NONE, 4, r"bright&color|colour~\bdark\b")    # combined
matcher = builder.build()

assert matcher.is_match("nice colour")            # OR
assert matcher.is_match("banana split")            # NOT (no veto)
assert not matcher.is_match("banana peel")         # NOT (vetoed)
assert matcher.is_match("the cat sat")             # word boundary
assert not matcher.is_match("concatenate")         # "cat" is substring
assert matcher.is_match("bright colour")           # combined: AND + OR
assert not matcher.is_match("bright dark color")   # combined: vetoed by \bdark\b
assert matcher.is_match("bright darken color")     # "darken" ≠ \bdark\b
```

## Explanation of the configuration

* `SimpleMatcher`'s configuration is defined by the `SimpleTable = Dict[ProcessType, Dict[int, str]]` type, the value `Dict[int, str]`'s key is called `word_id`, use globally unique IDs to identify rules from `batch_ids` alone.

### ProcessType

* `NONE`: No transformation.
* `VARIANT_NORM`: CJK variant normalization. Based on [VARIANT_NORM](../matcher_rs/process_map/VARIANT_NORM.txt).
  * `測試` -> `测试`
  * `現⾝` -> `现身`
* `DELETE`: Delete all punctuation, special characters, separator characters, and configured control/format codepoints. Based on [TEXT_DELETE](../matcher_rs/process_map/TEXT-DELETE.txt).
  * `hello, world!` -> `helloworld`
  * `《你∷好》` -> `你好`
* `NORMALIZE`: Normalize all English character variations and number variations to basic characters. Based on [NORM](../matcher_rs/process_map/NORM.txt) and [NUM_NORM](../matcher_rs/process_map/NUM-NORM.txt).
  * `ＡＢⅣ①℉` -> `ab41°f`
  * `ⅠⅡⅢ` -> `123`
* `ROMANIZE`: Convert CJK characters to space-separated romanization (Pinyin, Romaji, RR). Based on [ROMANIZE](../matcher_rs/process_map/ROMANIZE.txt).
  * `你好` -> ` ni hao`
  * `西安` -> ` xi an`
* `ROMANIZE_CHAR`: Convert CJK characters to romanized form without boundary spaces. Based on [ROMANIZE](../matcher_rs/process_map/ROMANIZE.txt).
  * `你好` -> `nihao`
  * `西安` -> `xian`
* `EMOJI_NORM`: Convert emoji to English words (CLDR short names) and strip modifiers. Based on [EMOJI_NORM](../matcher_rs/process_map/EMOJI_NORM.txt).
  * `👍🏽` -> `thumbs_up`
  * `🔥` -> `fire`

You can combine these transformations as needed. Pre-defined combinations like `DELETE_NORMALIZE` and `VARIANT_NORM_DELETE_NORMALIZE` are provided for convenience.

Be careful combining `ROMANIZE` and `ROMANIZE_CHAR`: they preserve different word boundaries, so the same input can behave like `xi` + `an` in one pipeline and `xian` in the other.

## Error Handling

- **Construction** (`SimpleMatcher(bytes)`): raises `ValueError` if the JSON is malformed or contains invalid `ProcessType` values. This is the only operation that can fail.
- **Matching** (`is_match`, `process`, `batch_*`): infallible once the matcher is built. These methods never raise exceptions.

## Contributing

Contributions to `matcher_py` are welcome! If you find a bug or have a feature request, please open an issue on the [GitHub repository](https://github.com/Lips7/Matcher). If you would like to contribute code, please fork the repository and submit a pull request.

## License

`matcher_py` is licensed under the MIT OR Apache-2.0 license.

## More Information

For more details, visit the [GitHub repository](https://github.com/Lips7/Matcher).
