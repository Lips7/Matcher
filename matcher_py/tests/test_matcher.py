import json
import pickle
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import TYPE_CHECKING

import pytest

from matcher_py import Matcher, MatcherBuilder, RuleKind, Transform

if TYPE_CHECKING:
    from matcher_py import ExpressionRule, LiteralRule, Match, Rule

    def check_public_types(literals: list[LiteralRule], expressions: tuple[ExpressionRule, ...]) -> None:
        matcher = Matcher.from_rules(literals)
        Matcher.from_rules(expressions)
        hits: list[Match | None] = matcher.batch_find(("a", "b"))
        rule: Rule | None = matcher.rule(0)
        if rule is not None:
            flags: Transform = rule.transform
            MatcherBuilder().add_literal(rule.id, flags, rule.text)
        assert len(hits) == 2
        Matcher.from_rules([{"id": 0, "transform": 0}])  # ty: ignore[invalid-argument-type]
        Matcher.from_rules([{"id": 0, "transform": 0, "literal": "x", "expression": "y"}])  # ty: ignore[invalid-argument-type]
        matcher.batch_find([1])  # ty: ignore[invalid-argument-type]


def test_rule_list_requires_named_fields():
    with pytest.raises(ValueError):
        Matcher(rules_bytes=b'[[1,0,"foo"]]')
    assert Matcher(rules_bytes=b'[{"id":1,"transform":0,"literal":"foo"}]').is_match("foo")


def test_transform_stub():
    root = Path(__file__).resolve().parents[2]
    stub = (root / "matcher_py/matcher_py.pyi").read_text()
    import re

    block = stub.split("class Transform(IntFlag):", 1)[1].split("class RuleKind", 1)[0]
    assert set(re.findall(r"^    ([A-Z_]+) = \.\.\.", block, re.MULTILINE)) == set(Transform.__members__)
    assert int(Transform.NONE) == 0
    assert int(Transform.EMOJI) == 256


def make_matcher():
    return Matcher.from_rules([
        {"id": 1, "transform": Transform.NONE, "expression": "hello&world"},
        {"id": 2, "transform": Transform.NONE, "expression": r"\bcat\b"},
        {"id": 3, "transform": Transform.DELETE | Transform.NORMALIZE, "literal": "abc"},
        {"id": 4, "transform": Transform.VARIANT, "literal": "测试"},
    ])


def test_queries_and_metadata():
    matcher = make_matcher()
    assert matcher.is_match("hello world")
    assert not matcher.is_match("hello")
    assert matcher.find_any("cat") == 2
    assert matcher.find_any("nothing") is None
    assert sorted(matcher.match_ids("cat hello world")) == [1, 2]
    rule = matcher.rule(3)
    assert rule is not None
    assert (rule.id, rule.text, rule.kind) == (3, "abc", RuleKind.LITERAL)
    assert rule.transform == Transform.DELETE | Transform.NORMALIZE
    assert matcher.rule(1).kind == RuleKind.EXPRESSION
    assert matcher.rule(99) is None


def test_positions_and_lifetime():
    matcher = make_matcher()
    hit = matcher.find("中Ａ-ＢＣ")
    rule = matcher.rule(3)
    del matcher
    assert hit is not None and (hit.id, hit.start, hit.end) == (3, 3, 13)
    assert rule is not None and rule.text == "abc"


def test_batches_and_threads():
    matcher = make_matcher()
    texts = ["cat", "miss", "Ａ-ＢＣ", "測試", "hello world"] * 100
    assert matcher.batch_is_match(texts) == [matcher.is_match(t) for t in texts]
    assert [sorted(row) for row in matcher.batch_match_ids(texts)] == [
        sorted(matcher.match_ids(t)) for t in texts
    ]
    def position(hit):
        return None if hit is None else (hit.id, hit.start, hit.end)
    assert list(map(position, matcher.batch_find(texts))) == [position(matcher.find(t)) for t in texts]
    assert [sorted(map(position, row)) for row in matcher.batch_find_all(texts)] == [
        sorted(map(position, matcher.find_all(t))) for t in texts
    ]
    assert matcher.batch_find_any(texts) == [matcher.find_any(t) for t in texts]
    assert matcher.batch_find_all([]) == []
    with ThreadPoolExecutor(max_workers=4) as pool:
        assert list(pool.map(matcher.is_match, texts)) == matcher.batch_is_match(texts)


def test_json_and_pickle():
    rules: list[LiteralRule | ExpressionRule] = [
        {"id": 0, "transform": Transform.NONE, "literal": "AT&T"},
        {"id": 2**32 - 1, "transform": Transform.NORMALIZE, "expression": "cat|dog"},
    ]
    original = Matcher.from_rules(rules)
    for matcher in (Matcher(json.dumps(rules).encode()), *(pickle.loads(pickle.dumps(original, protocol=p)) for p in range(pickle.HIGHEST_PROTOCOL + 1))):
        assert matcher.is_match("AT&T")
        assert not matcher.is_match("AT")
        assert matcher.is_match("ＣＡＴ")
        literal, expression = matcher.rule(0), matcher.rule(2**32 - 1)
        assert literal is not None and expression is not None
        assert literal.kind == RuleKind.LITERAL and literal.text == "AT&T"
        assert expression.kind == RuleKind.EXPRESSION


@pytest.mark.parametrize("expression,text,expected", [
    ("hello&world", "world,hello", True),
    ("color|colour", "colour", True),
    ("hello~helloo", "helloo", False),
    (r"\bcat\b", "the cat", True),
    (r"\bcat\b", "concatenate", False),
    ("a&a", "a", True),
    ("a{2,}", "aa", True),
    ("a{2,}", "a", False),
    ("a{2}", "aa", True),
    ("a{2}", "aaa", False),
    ("b&a{0,2}", "baa", True),
    ("b&a{0,2}", "baaa", False),
    (r"\b猫\b", " 猫 ", True),
    (r"\b猫\b", "小猫", False),
])
def test_expressions(expression, text, expected):
    matcher = Matcher.from_rules([{"id": 1, "transform": Transform.NONE, "expression": expression}])
    assert matcher.is_match(text) is expected
    assert matcher.match_ids(text) == ([1] if expected else [])
    assert [hit.id for hit in matcher.find_all(text)] == ([1] if expected else [])


@pytest.mark.parametrize("transform,rule,text,expected", [
    (Transform.VARIANT, "测试", "測試", True),
    (Transform.VARIANT, "測試", "测试", True),
    (Transform.DELETE, "你好", "你！好", True),
    (Transform.NORMALIZE, "abc", "ＡＢＣ", True),
    (Transform.NORMALIZE, "abiv1°f", "ＡＢⅣ①℉", True),
    (Transform.ROMANIZE, "西安", "洗按", True),
    (Transform.ROMANIZE, "西安", "现", False),
    (Transform.ROMANIZE_COMPACT, "西安", "洗按", True),
    (Transform.ROMANIZE_COMPACT, "西安", "现", True),
    (Transform.ROMANIZE_COMPACT, "xian", "西安", True),
    (Transform.EMOJI, "fire", "🔥", True),
    (Transform.DIACRITIC, "cafe", "café", True),
    (Transform.CONFUSABLE, "a", "а", True),
    (Transform.DIGIT, "1", "一", True),
])
def test_transforms(transform, rule, text, expected):
    rules: list[LiteralRule | ExpressionRule] = [{"id": 1, "transform": transform, "literal": rule}]
    for matcher in (Matcher.from_rules(rules), Matcher(json.dumps(rules).encode())):
        assert matcher.is_match(text) is expected
        metadata = matcher.rule(1)
        assert metadata is not None and metadata.transform == transform


def test_builder_and_validation():
    builder = MatcherBuilder()
    builder.add_literal(1, Transform.NONE, r"\bAT&T\b")
    builder.add_expression(2, Transform.NONE, "a&a")
    matcher = builder.build()
    assert matcher.is_match(r"\bAT&T\b")
    rule = matcher.rule(1)
    assert rule is not None and rule.text == r"\bAT&T\b"
    assert rule.kind == RuleKind.LITERAL
    with pytest.raises(ValueError):
        builder.build()
    builder.add_expression(1, Transform.NONE, "a{0,2}")
    with pytest.raises(ValueError):
        builder.build()
    builder.add_expression(1, Transform.NONE, "ok")
    assert builder.build().is_match("ok")
    for bits in (512, 65535, Transform.ROMANIZE | Transform.ROMANIZE_COMPACT):
        builder.add_expression(1, bits, "abc")
        with pytest.raises(ValueError):
            builder.build()


def test_invalid_rules():
    for rules in ([], [{}], [{"id": 1, "transform": 0}],
                  [{"id": 1, "transform": 0, "literal": "x", "expression": "y"}]):
        with pytest.raises(ValueError):
            Matcher.from_rules(rules)  # ty: ignore[invalid-argument-type]
        with pytest.raises(ValueError):
            Matcher(json.dumps(rules).encode())
    for data in (b"", b"invalid", b"{}", b"123"):
        with pytest.raises(ValueError):
            Matcher(data)
    with pytest.raises(TypeError):
        Matcher("not bytes")  # ty: ignore[invalid-argument-type]


def test_duplicate_ids_across_transforms():
    builder = MatcherBuilder()
    builder.add_expression(1, Transform.NONE, "cat")
    builder.add_literal(1, Transform.NORMALIZE, "dog")
    matcher = builder.build()
    assert matcher.is_match("cat") and not matcher.is_match("dog")
    assert matcher.rule(1) is not None
    restored = Matcher.from_rules([
        {"id": 1, "transform": Transform.NONE, "literal": "cat"},
        {"id": 1, "transform": Transform.NORMALIZE, "expression": "dog"},
    ])
    assert restored.is_match("cat") and not restored.is_match("dog")


@pytest.mark.parametrize("value", [1, "", [], {}, None])
def test_constructor_rejects_non_bytes(value):
    with pytest.raises(TypeError):
        Matcher(value)


@pytest.mark.parametrize("data", [
    b"", b"123", b"invalid", b"[]", b"{}", b'[{"id":1}]',
    b'[{"id":1,"transform":512,"literal":"hello"}]',
    b'[{"id":1,"transform":0,"literal":3}]',
    b'[{"id":1,"transform":0,"expression":"a&"}]',
])
def test_invalid_json(data):
    with pytest.raises(ValueError):
        Matcher(data)


def test_large_batch_ids():
    matcher = Matcher.from_rules([
        {"id": 0, "transform": Transform.NONE, "literal": "aa"},
        {"id": 42, "transform": Transform.NONE, "literal": "aaa"},
        {"id": 2**32 - 1, "transform": Transform.NONE, "literal": "猫"},
    ])
    assert matcher.batch_match_ids([]) == []
    texts = ["aaaa", "", "猫猫", "miss", "aa猫"] * 53
    expected = [[0, 42], [], [2**32 - 1], [], [0, 2**32 - 1]] * 53
    assert [sorted(row) for row in matcher.batch_match_ids(texts)] == expected


def test_batch_ids_agree_with_proofs():
    matcher = Matcher.from_rules([
        {"id": 1, "transform": Transform.NONE, "expression": "a&a~x"},
        {"id": 2, "transform": Transform.NONE, "expression": r"\bcat\b"},
        {"id": 3, "transform": Transform.NONE, "expression": "色|猫"},
        {"id": 4, "transform": Transform.DELETE, "literal": "你好"},
        {"id": 5, "transform": Transform.NORMALIZE, "literal": "abc"},
    ])
    texts = ["a", "a a", "aax", "你好", "你-好", "cats", "cat 猫色", "ＡＢＣ", ""]
    expected = [sorted(hit.id for hit in matcher.find_all(t)) for t in texts]
    assert [sorted(row) for row in matcher.batch_match_ids(texts)] == expected


def test_backslashes_and_rule_lifetime():
    text = r"It's /\/\y duty"
    matcher = Matcher.from_rules([{"id": 1, "transform": Transform.NONE, "literal": text}])
    rule = matcher.rule(1)
    hit = matcher.find(text)
    del matcher
    assert rule is not None and rule.text == text
    assert hit is not None and (hit.id, hit.start, hit.end) == (1, 0, len(text.encode()))


def test_original_utf8_offsets():
    matcher = Matcher.from_rules([
        {"id": 2, "transform": Transform.NONE, "literal": "b"},
        {"id": 1, "transform": Transform.DELETE, "literal": "ab"},
    ])
    hit = matcher.find("中a-b")
    assert hit is not None and (hit.id, hit.start, hit.end) == (1, 3, 6)
    assert matcher.find("missing") is None


def test_query_argument_errors():
    matcher = make_matcher()
    with pytest.raises(TypeError):
        matcher.is_match(None)
    with pytest.raises(TypeError):
        matcher.batch_find(["hello", 42])
    with pytest.raises(TypeError):
        MatcherBuilder().add_expression(1, "invalid", "hello")  # ty: ignore[invalid-argument-type]


@pytest.mark.parametrize("expression", ["", "a&", "|a", "a~"])
def test_invalid_expression_and_builder_reuse(expression):
    builder = MatcherBuilder()
    builder.add_expression(1, Transform.NONE, expression)
    with pytest.raises(ValueError):
        builder.build()
    builder.add_expression(2, Transform.NONE, "ok")
    matcher = builder.build()
    assert matcher.rule(1) is None
    assert matcher.is_match("ok")


def test_from_rules_argument_errors():
    with pytest.raises(TypeError):
        Matcher.from_rules("not a rule sequence")  # ty: ignore[invalid-argument-type]
    with pytest.raises((OverflowError, ValueError)):
        Matcher.from_rules([{"id": -1, "transform": 0, "literal": "hello"}])
    with pytest.raises(TypeError):
        Matcher.from_rules([{"id": 1, "transform": 0, "literal": 3}])  # ty: ignore[invalid-argument-type]


def test_transform_flags_and_pickle_metadata():
    from enum import IntFlag

    assert issubclass(Transform, IntFlag)
    flags = Transform.DELETE | Transform.NORMALIZE | Transform.NONE
    assert isinstance(flags, Transform)
    assert flags & Transform.DELETE
    original = Matcher.from_rules([{"id": 1, "transform": flags, "literal": "abc"}])
    for protocol in range(pickle.HIGHEST_PROTOCOL + 1):
        restored = pickle.loads(pickle.dumps(original, protocol=protocol))
        assert restored.is_match("Ａ-ＢＣ")
        rule = restored.rule(1)
        assert rule is not None
        assert isinstance(rule.transform, Transform)
        assert (rule.text, rule.kind, rule.transform) == ("abc", RuleKind.LITERAL, flags)


def test_extended_transform_pickle():
    matcher = Matcher.from_rules([{"id": 1, "transform": Transform.DIGIT, "literal": "1"}])
    restored = pickle.loads(pickle.dumps(matcher))
    assert restored.is_match("一")
    assert restored.rule(1).transform == Transform.DIGIT


def test_literal_syntax_and_metadata():
    builder = MatcherBuilder()
    builder.add_literal(1, Transform.NONE, "AT&T")
    builder.add_literal(2, Transform.NONE, r"\bword\b")
    builder.add_literal(3, Transform.NONE, "plain")
    matcher = builder.build()
    assert matcher.is_match("AT&T")
    assert matcher.is_match(r"\bword\b")
    assert not matcher.is_match("AT")
    assert not matcher.is_match("word")
    first, third = matcher.rule(1), matcher.rule(3)
    assert first is not None and first.text == "AT&T"
    assert third is not None and third.text == "plain"
    assert pickle.loads(pickle.dumps(matcher)).is_match("AT&T")


def test_mixed_invalid_rules_and_values(capfd):
    builder = MatcherBuilder()
    builder.add_expression(1, Transform.NONE, "a&")
    builder.add_literal(1, Transform.NONE, "valid")
    builder.add_literal(1, Transform.NONE, "duplicate")
    builder.add_literal(2, 512, "badmask")
    builder.add_literal(3, Transform.ROMANIZE | Transform.ROMANIZE_COMPACT, "conflict")
    for i in range(4, 3004):
        builder.add_literal(i, Transform.NONE, f"word{i}")
    matcher = builder.build()
    assert matcher.is_match("valid") and not matcher.is_match("duplicate")
    assert matcher.rule(2) is None and matcher.rule(3) is None
    assert matcher.find_any("word3003") is not None
    assert matcher.rule(3003) is not None
    assert "skipped 4 rules" in capfd.readouterr().err


def test_value_objects():
    matcher = make_matcher()
    rule = matcher.rule(3)
    assert rule is not None
    other = matcher.rule(3)
    assert rule == other and hash(rule) == hash(other)
    assert "abc" in repr(rule)
    hit = matcher.find("abc")
    other_hit = matcher.find("abc")
    assert hit is not None and hit == other_hit and hash(hit) == hash(other_hit)
    assert "Match" in repr(hit)
    from enum import Enum, IntEnum
    assert issubclass(RuleKind, Enum) and not issubclass(RuleKind, IntEnum)


@pytest.mark.parametrize("value", [True, False])
def test_bool_ids_and_flags_rejected(value):
    builder = MatcherBuilder()
    with pytest.raises(TypeError):
        builder.add_literal(value, Transform.NONE, "x")
    with pytest.raises(TypeError):
        builder.add_expression(1, value, "x")
    with pytest.raises(TypeError):
        Matcher.from_rules([{"id": value, "transform": 0, "literal": "x"}])
    with pytest.raises(TypeError):
        make_matcher().rule(value)


@pytest.mark.parametrize("value", [-1, 2**32])
def test_numeric_width_errors(value):
    builder = MatcherBuilder()
    with pytest.raises(ValueError):
        builder.add_literal(value, Transform.NONE, "x")
    for bits in (-1, 2**16):
        with pytest.raises(ValueError):
            builder.add_expression(1, bits, "x")


def test_warning_is_bounded_for_many_invalid_rules(capfd):
    builder = MatcherBuilder()
    for i in range(1000):
        builder.add_expression(i, Transform.NONE, "a&")
    builder.add_literal(1000, Transform.NONE, "valid")
    matcher = builder.build()
    assert matcher.is_match("valid")
    warning = capfd.readouterr().err
    assert "skipped 1000 rules" in warning
    assert warning.count("WARN") == 1
    assert len(warning.splitlines()) == 11
    assert "rule 0: empty rule alternative" in warning


def test_no_legacy_api():
    assert not hasattr(MatcherBuilder, "add_rule")
    assert not hasattr(Matcher, "from_dict")


def test_rule_fallback_and_generated_boundaries(capfd):
    mask = Transform.ROMANIZE | Transform.EMOJI
    assert Transform.NONE in mask
    rows: list[LiteralRule | ExpressionRule] = [
        {"id": 1, "transform": 0, "expression": "a|b~a~b"},
        {"id": 1, "transform": mask, "literal": "西安"},
        {"id": 2, "transform": 0, "expression": "x{0,4294967295}&x{1}"},
        {"id": 2, "transform": mask, "literal": " fire "},
    ]
    for m in (Matcher.from_rules(rows), Matcher(json.dumps(rows).encode())):
        assert m.batch_match_ids(["西\ufe0f安", "xi an", "🔥", " 🔥 "]) == [[1], [1], [], [2]]
        hit = m.find("!西\u200d安")
        assert hit is not None and (hit.start, hit.end) == (1, 10)
        assert pickle.loads(pickle.dumps(m)).rule(1) == m.rule(1)
    warnings = capfd.readouterr().err
    assert warnings.count("skipped 2 rules") == 2
    assert "rule 1: conflicting occurrence limits" in warnings
    assert "rule 2: invalid occurrence count" in warnings


def test_public_rule_types_and_batch_sequences():
    from typing import Any, cast

    from matcher_py import ExpressionRule, LiteralRule, Match, Rule, RuleInput

    assert set(LiteralRule.__annotations__) == {"id", "transform", "literal"}
    assert set(ExpressionRule.__annotations__) == {"id", "transform", "expression"}
    assert RuleInput is not None
    matcher = make_matcher()
    assert matcher.batch_is_match(("hello world", "")) == [True, False]
    for value_type in (Match, Rule):
        with pytest.raises(TypeError):
            cast(Any, value_type)()


def test_mask_stability_and_composed_inputs():
    from matcher_py import ExpressionRule, LiteralRule, RuleInput

    rules: list[RuleInput] = [
        ExpressionRule(id=1, transform=0, expression=r"!~\b!"),
        LiteralRule(id=1, transform=5, literal="车"),
        ExpressionRule(id=2, transform=0, expression="a{2}&a|b{0,1}"),
        LiteralRule(id=2, transform=264, literal="pinata"),
        LiteralRule(id=3, transform=72, literal="xi an"),
    ]
    for m in (Matcher.from_rules(rules), Matcher(json.dumps(rules).encode())):
        assert m.batch_match_ids(("\uf902", "🪅", "西\u0301安")) == [[1], [2], [3]]
        first, second = m.rule(1), m.rule(2)
        assert first is not None and first.transform == Transform.VARIANT | Transform.NORMALIZE
        assert second is not None and second.transform == Transform.EMOJI | Transform.DIACRITIC


def test_typed_sequences_and_binding_round_trips() -> None:
    from matcher_py import ExpressionRule, LiteralRule, RuleInput

    literals: list[LiteralRule] = [LiteralRule(id=1, transform=Transform.NORMALIZE | Transform.DIGIT, literal="⑴")]
    expressions: tuple[ExpressionRule, ...] = (ExpressionRule(id=1, transform=0, expression="a|b{3}&a{0,1}&b{0,1}"),)
    rows: tuple[RuleInput, ...] = (*expressions, *literals)
    single = Matcher.from_rules(literals)
    mixed = Matcher.from_rules(rows)
    for m in (single, mixed, Matcher(json.dumps(rows).encode()), pickle.loads(pickle.dumps(mixed))):
        assert m.rule(1) == single.rule(1)
        assert m.batch_find_any(("1", "⑴", "x")) == [1, 1, None]
    for query in (single.batch_is_match, single.batch_find_any, single.batch_match_ids, single.batch_find, single.batch_find_all):
        with pytest.raises(TypeError):
            query("abc")


def test_rule_transport_errors_fail_the_whole_table() -> None:
    from matcher_py import RuleInput

    for bits in (-1, 65536):
        rows: list[RuleInput] = [
            {"id": 1, "transform": 0, "literal": "valid"},
            {"id": 2, "transform": bits, "literal": "bad"},
        ]
        with pytest.raises(ValueError):
            Matcher.from_rules(rows)
        with pytest.raises(ValueError):
            Matcher(json.dumps(rows).encode())
