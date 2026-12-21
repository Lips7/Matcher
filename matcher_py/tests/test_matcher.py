import json
import pickle
import re
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest

from matcher_py import Matcher, MatcherBuilder, Transform


def test_binding_transform_constants():
    root = Path(__file__).resolve().parents[2]
    header = (root / "matcher_c/matcher_c.h").read_text()
    java = (root / "matcher_java/src/main/java/com/matcherjava/extensiontypes/Transform.java").read_text()
    stub = (root / "matcher_py/matcher_py.pyi").read_text()
    expected = {name: int(flag) for name, flag in Transform.__members__.items()}
    assert {k: int(v, 0) for k, v in re.findall(r"#define TRANSFORM_(\w+) (\w+)", header)} == expected
    assert {k: int(v, 0) for k, v in re.findall(r"^  ([A-Z_]+)\((\w+)\)", java, re.MULTILINE)} == expected
    assert set(re.findall(r"^    ([A-Z_]+) = \.\.\.", stub, re.MULTILINE)) == set(expected)


def make_matcher():
    return Matcher.from_dict({
        Transform.NONE: {1: "hello&world", 2: r"\bcat\b"},
        Transform.DELETE_NORMALIZE: {3: "abc"},
        Transform.VARIANT_NORM: {4: "测试"},
    })


def test_queries():
    matcher = make_matcher()
    assert matcher.is_match("hello world")
    assert not matcher.is_match("hello")
    assert matcher.find_any("cat") == 2
    assert matcher.find_any("nothing") is None
    assert sorted(matcher.match_ids("cat hello world")) == [1, 2]
    rule = matcher.rule(3)
    assert rule is not None
    assert (rule.id, rule.expression, int(rule.transform)) == (3, "abc", Transform.DELETE_NORMALIZE)
    assert matcher.rule(99) is None
    assert matcher.heap_bytes() > 0


def test_positions():
    matcher = Matcher.from_dict({Transform.DELETE_NORMALIZE: {7: "ab"}})
    hit = matcher.find("中Ａ-Ｂ")
    assert hit is not None
    assert (hit.id, hit.start, hit.end) == (7, 3, 10)
    assert matcher.find("miss") is None
    hits = matcher.find_all("中Ａ-Ｂ ab")
    assert len(hits) == 1
    assert (hits[0].id, hits[0].start, hits[0].end) == (7, 3, 10)


def test_batches():
    matcher = make_matcher()
    texts = ["cat", "miss", "Ａ-ＢＣ", "測試", "hello world"] * 10
    assert matcher.batch_is_match(texts) == [matcher.is_match(t) for t in texts]
    assert matcher.batch_find_any(texts) == [matcher.find_any(t) for t in texts]
    assert [sorted(row) for row in matcher.batch_match_ids(texts)] == [
        sorted(matcher.match_ids(t)) for t in texts
    ]
    def positions(hit):
        return None if hit is None else (hit.id, hit.start, hit.end)
    assert list(map(positions, matcher.batch_find(texts))) == [
        positions(matcher.find(t)) for t in texts
    ]
    assert [sorted(map(positions, row)) for row in matcher.batch_find_all(texts)] == [
        sorted(map(positions, matcher.find_all(t))) for t in texts
    ]
    assert matcher.batch_find_all([]) == []


def test_builder_and_pickle():
    builder = MatcherBuilder()
    builder.add_rule(1, Transform.NONE, "hello")
    builder.add_rule(2, Transform.DELETE, "你好")
    matcher = builder.build()
    restored = pickle.loads(pickle.dumps(matcher))
    assert restored.is_match("你！好")
    rule = restored.rule(1)
    assert rule is not None and rule.expression == "hello"


def test_duplicate_ids():
    builder = MatcherBuilder()
    builder.add_rule(1, Transform.NONE, "cat")
    builder.add_rule(1, Transform.NORMALIZE, "dog")
    with pytest.raises(ValueError):
        builder.build()
    with pytest.raises(ValueError):
        Matcher.from_dict({Transform.NONE: {1: "cat"}, Transform.NORMALIZE: {1: "dog"}})
    with pytest.raises(ValueError):
        Matcher(json.dumps({Transform.NONE: {1: "cat"}, Transform.NORMALIZE: {1: "dog"}}).encode())


def test_json():
    matcher = Matcher(json.dumps({Transform.NONE: {1: "hello"}}).encode())
    assert matcher.is_match("hello")
    for data in (b"", b"invalid", b"[]"):
        with pytest.raises(ValueError):
            Matcher(data)


def test_threading():
    matcher = make_matcher()
    texts = ["測試", "cat", "miss", "Ａ-ＢＣ"] * 100
    with ThreadPoolExecutor(max_workers=4) as pool:
        assert list(pool.map(matcher.is_match, texts)) == list(map(matcher.is_match, texts))


@pytest.mark.parametrize("value", [1, "", [], {}, None])
def test_constructor_rejects_non_bytes(value):
    with pytest.raises(TypeError):
        Matcher(value)


@pytest.mark.parametrize("data", [
    b"", b"123", b"invalid", b"[]", b"{}", b'{"1":{}}',
    b'{"a":1}', b'{"a":{"b":1}}', b'{"1":[]}', b'{"1":{"2":3}}',
    b'{"1024":{"1":"hello"}}',
])
def test_constructor_rejects_invalid_tables(data):
    with pytest.raises(ValueError):
        Matcher(data)


@pytest.mark.parametrize(("transform", "expression", "text", "matches"), [
    (Transform.VARIANT_NORM, "测试", "測試", True),
    (Transform.VARIANT_NORM, "測試", "测试", True),
    (Transform.DELETE, "你好", "你！好", True),
    (Transform.NORMALIZE, "abiv1°f", "ＡＢⅣ①℉", True),
    (Transform.ROMANIZE, "西安", "洗按", True),
    (Transform.ROMANIZE, "西安", "现", False),
    (Transform.ROMANIZE_CHAR, "西安", "洗按", True),
    (Transform.ROMANIZE_CHAR, "西安", "现", True),
    (Transform.ROMANIZE_CHAR, "西安", "xian", True),
    (Transform.EMOJI_NORM, "fire", "🔥", True),
    (Transform.DIACRITIC, "cafe", "café", True),
    (Transform.CONFUSABLE, "a", "а", True),
    (Transform.NUMBER, "1", "一", True),
])
def test_transformations(transform, expression, text, matches):
    table = {transform: {1: expression}}
    for matcher in (Matcher.from_dict(table), Matcher(json.dumps(table).encode())):
        assert matcher.is_match(text) is matches
        rule = matcher.rule(1)
        assert rule is not None
        assert (rule.id, rule.expression, int(rule.transform)) == (1, expression, transform)


def test_backslashes_and_rule_lifetime():
    expression = r"It's /\/\y duty"
    matcher = Matcher(json.dumps({Transform.NONE: {1: expression}}).encode())
    assert matcher.is_match(expression)
    rule = matcher.rule(1)
    hit = matcher.find(expression)
    del matcher
    assert rule is not None and rule.expression == expression
    assert hit is not None and (hit.id, hit.start, hit.end) == (1, 0, len(expression.encode()))


@pytest.mark.parametrize(("expression", "text", "expected"), [
    ("hello&world", "world,hello", True),
    ("color|colour", "colour", True),
    ("hello~helloo", "helloo", False),
    (r"\bcat\b", "the cat", True),
    (r"\bcat\b", "concatenate", False),
    ("无&法&无&天", "无无法天", True),
    ("无&法&无&天", "无法天", False),
    ("a&a~x", "a a", True),
    ("a&a~x", "aax", False),
])
def test_logical_expressions(expression, text, expected):
    matcher = Matcher.from_dict({Transform.NONE: {1: expression}})
    assert matcher.is_match(text) is expected
    assert matcher.match_ids(text) == ([1] if expected else [])
    assert [hit.id for hit in matcher.find_all(text)] == ([1] if expected else [])


def test_large_batch_ids():
    matcher = Matcher.from_dict({Transform.NONE: {0: "aa", 42: "aaa", 2**32 - 1: "猫"}})
    assert matcher.batch_match_ids([]) == []
    texts = ["aaaa", "", "猫猫", "miss", "aa猫"] * 53
    expected = [[0, 42], [], [2**32 - 1], [], [0, 2**32 - 1]] * 53
    assert [sorted(row) for row in matcher.batch_match_ids(texts)] == expected


def test_batch_ids_agree_with_proofs():
    matcher = Matcher.from_dict({
        Transform.NONE: {1: "a&a~x", 2: r"\bcat\b", 3: "色|猫"},
        Transform.DELETE: {4: "你好"},
        Transform.NORMALIZE: {5: "abc"},
    })
    texts = ["a", "a a", "aax", "你好", "你-好", "cats", "cat 猫色", "ＡＢＣ", ""]
    expected = [sorted(hit.id for hit in matcher.find_all(t)) for t in texts]
    assert [sorted(row) for row in matcher.batch_match_ids(texts)] == expected


def test_from_dict_errors():
    with pytest.raises(ValueError):
        Matcher.from_dict({})
    for table in ("not a dict", {Transform.NONE: []}, {Transform.NONE: {1: 3}}):
        with pytest.raises(TypeError):
            Matcher.from_dict(table)  # ty: ignore[invalid-argument-type]
    with pytest.raises((OverflowError, ValueError)):
        Matcher.from_dict({Transform.NONE: {-1: "hello"}})


def test_stats_and_repr():
    matcher = Matcher.from_dict({Transform.NONE: {1: "hello"}, Transform.DELETE: {2: "world"}})
    assert matcher.stats() == {"rule_count": 2, "transforms": sorted([Transform.NONE, Transform.DELETE])}
    assert "Matcher" in repr(matcher)
    assert matcher.heap_bytes() > 0


def test_builder_errors_and_reuse():
    builder = MatcherBuilder()
    with pytest.raises(ValueError):
        builder.build()
    builder.add_rule(1, Transform.VARIANT_NORM, "测试")
    matcher = builder.build()
    assert matcher.is_match("測試")
    with pytest.raises(ValueError):
        builder.build()
    builder.add_rule(2, Transform.NONE, "world")
    assert builder.build().is_match("world")


@pytest.mark.parametrize("expression", ["", "a&", "|a", "a~"])
def test_invalid_expression(expression):
    builder = MatcherBuilder()
    builder.add_rule(1, Transform.NONE, expression)
    with pytest.raises(ValueError):
        builder.build()


def test_pickle_preserves_rules_and_transforms():
    builder = MatcherBuilder()
    builder.add_rule(1, Transform.NONE, "hello")
    builder.add_rule(2, Transform.DELETE, "你好")
    builder.add_rule(3, Transform.NORMALIZE, "abc")
    original = builder.build()
    for protocol in range(pickle.HIGHEST_PROTOCOL + 1):
        restored = pickle.loads(pickle.dumps(original, protocol=protocol))
        assert restored.stats() == original.stats()
        for text in ["hello", "你！好", "ＡＢＣ", "miss"]:
            assert sorted(restored.match_ids(text)) == sorted(original.match_ids(text))
        for id in (1, 2, 3):
            rule = restored.rule(id)
            source = original.rule(id)
            assert rule is not None and source is not None
            assert (rule.expression, int(rule.transform)) == (source.expression, int(source.transform))


def test_original_utf8_offsets():
    matcher = Matcher(json.dumps({Transform.NONE: {2: "b"}, Transform.DELETE: {1: "ab"}}).encode())
    hit = matcher.find("中a-b")
    assert hit is not None
    assert (hit.id, hit.start, hit.end) == (1, 3, 6)
    assert matcher.find("missing") is None


def test_results_outlive_matcher():
    word = "天气🙂"
    matcher = Matcher.from_dict({Transform.NONE: {7: word, 8: "other"}})
    rule = matcher.rule(7)
    hits = [
        matcher.find(word),
        matcher.find_all(word)[0],
        matcher.batch_find([word])[0],
        matcher.batch_find_all([word])[0][0],
    ]
    del matcher
    assert rule is not None and rule.expression == word
    for hit in hits:
        assert hit is not None
        assert (hit.id, hit.start, hit.end) == (7, 0, len(word.encode()))


def test_transform_flags():
    flags = Transform(Transform.DELETE) | Transform(Transform.NORMALIZE)
    assert int(flags) == Transform.DELETE_NORMALIZE
    assert int(flags & Transform(Transform.DELETE)) == Transform.DELETE
    matcher = Matcher.from_dict({flags: {1: "abc"}})
    assert matcher.is_match("Ａ-ＢＣ")


def test_query_argument_errors():
    matcher = make_matcher()
    with pytest.raises(TypeError):
        matcher.is_match(None)
    with pytest.raises(TypeError):
        matcher.batch_find(["hello", 42])
    with pytest.raises(TypeError):
        MatcherBuilder().add_rule(1, "invalid", "hello")  # ty: ignore[invalid-argument-type]


def test_transform_intflag_and_canonical_metadata():
    from enum import IntFlag

    assert issubclass(Transform, IntFlag)
    flags = Transform.NONE | Transform.DELETE | Transform.NORMALIZE
    assert isinstance(flags, Transform)
    matcher = Matcher.from_dict({flags: {1: "abc"}})
    rule = matcher.rule(1)
    assert rule is not None
    assert isinstance(rule.transform, Transform)
    assert rule.transform == Transform.DELETE_NORMALIZE
    assert matcher.stats()["transforms"] == [int(Transform.DELETE_NORMALIZE)]
    assert pickle.loads(pickle.dumps(matcher)).rule(1).transform == rule.transform


def test_invalid_transform_groups_and_failed_build_drain():
    for bits in (0, 1024, 65535):
        with pytest.raises(ValueError):
            MatcherBuilder().add_rule(1, bits, "abc")
        table = {bits: {}, 1: {1: "ok"}}
        with pytest.raises(ValueError):
            Matcher.from_dict(table)
        with pytest.raises(ValueError):
            Matcher(json.dumps(table).encode())
    assert Matcher.from_dict({8: {}, 1: {1: "ok"}}).is_match("ok")
    with pytest.raises(ValueError):
        Matcher.from_dict({Transform.NONE: {}})
    builder = MatcherBuilder()
    builder.add_rule(1, Transform.NONE, "a&")
    with pytest.raises(ValueError):
        builder.build()
    builder.add_rule(2, Transform.NONE, "ok")
    matcher = builder.build()
    assert matcher.rule(1) is None
    assert matcher.is_match("ok")


def test_pickle_extended_transform():
    matcher = Matcher.from_dict({Transform.NUMBER: {1: "1"}})
    restored = pickle.loads(pickle.dumps(matcher))
    assert restored.is_match("一")
    assert restored.rule(1).transform == Transform.NUMBER


def test_literal_rules():
    builder = MatcherBuilder()
    builder.add_literal(1, Transform.NONE, "AT&T")
    builder.add_literal(2, Transform.NONE, r"\bword\b")
    builder.add_literal(3, Transform.NONE, "plain")
    matcher = builder.build()
    assert matcher.is_match("AT&T")
    assert matcher.is_match(r"\bword\b")
    assert not matcher.is_match("AT")
    assert not matcher.is_match("word")
    quoted, plain = matcher.rule(1), matcher.rule(3)
    assert quoted is not None and quoted.expression == "|=AT&T"
    assert plain is not None and plain.expression == "plain"
    restored = pickle.loads(pickle.dumps(matcher))
    assert restored.is_match("AT&T")
