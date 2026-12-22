# Matcher Python Bindings

Python bindings for [Matcher](https://github.com/Lips7/Matcher). See the [public matching contract](../matcher_rs/README.md) and [type stubs](./matcher_py.pyi).

## Installation

```shell
pip install matcher_py
```

For a source build, use `just build-py` and `just test-py` from the repository root. Build a wheel with `uv run maturin build --release` from `matcher_py/`.

## Usage

```python
from matcher_py import MatcherBuilder, RuleKind, Transform

builder = MatcherBuilder()
builder.add_expression(1, Transform.NONE, "hello&world")
builder.add_literal(2, Transform.DELETE | Transform.NORMALIZE, "cat")
matcher = builder.build()

assert matcher.is_match("hello world")
assert matcher.find_any("ＣＡＴ") == 2
rule = matcher.rule(2)
assert rule.kind == RuleKind.LITERAL and rule.text == "cat"
```

IDs are globally unique unsigned 32-bit integers. Rule metadata contains the original text, kind and canonical transform. Matches use half-open UTF-8 byte offsets in the original input. Query results have unspecified rule order. `find_any` returns an ID or `None`.

## Rule tables

Construct from a list of dictionaries or JSON bytes using the same flat format.

```python
import json
from matcher_py import Matcher, Transform

rules = [
    {"id": 1, "transform": Transform.NONE, "expression": "color|colour"},
    {"id": 2, "transform": Transform.NORMALIZE, "literal": "AT&T"},
]
matcher = Matcher.from_rules(rules)
restored = Matcher(json.dumps(rules).encode())
```

Each rule requires `id`, `transform` and exactly one of `literal` or `expression`. Matchers support pickle. Building drains the builder even when compilation fails. Invalid expressions, duplicate IDs and invalid or conflicting transform masks are skipped at build time with a summarized warning on stderr. The first valid rule for an ID wins. An empty or entirely invalid rule set fails to build.

## Transforms and expressions

Combine `Transform` flags with `|`. Use `flags == Transform.NONE` to check for
exact matching. As with other empty `IntFlag` masks, `Transform.NONE in flags`
is always true. Use `add_literal` to treat operators as text and `add_expression`
to parse them. See the [expression and transform contract](../matcher_rs/README.md#literal-text-and-rule-expressions).

## Queries

`is_match`, `find_any`, `match_ids`, `find` and `find_all` release the GIL. Their `batch_` counterparts preserve input order. Queries can run concurrently on the same matcher.

Invalid JSON and out-of-range integers raise `ValueError`. IDs and transform masks must be integers, and booleans are rejected.

For type annotations, import `LiteralRule`, `ExpressionRule` or their union `RuleInput` from `matcher_py`. These describe the dictionaries accepted by `Matcher.from_rules`. Batch queries accept sequences of strings.
