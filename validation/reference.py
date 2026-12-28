"""Match all panel rules by scalar projection and substring search.

Run from the repository root after preparing dev inputs. Use the existing
text mappings, independent of the Rust compiler, match engine and counters.
Only the fixture subset (threshold one, unguarded alternatives) is supported.
"""

import csv
import re
import sys
from functools import cache
from pathlib import Path
from struct import pack

root = Path("matcher_rs")
fixtures = (root / "benches/panel/fixtures.rs").read_text()


def text(name):
    return re.search("const " + name + ': &str = "([^"]*)"', fixtures)[1].strip()


def data(name):
    return (root / "process_map" / (name + ".txt")).read_text().split("\n")


stages = {
    2: {chr(int(line.removeprefix("U+"), 16)): "" for line in data("DELETE") if line},
    **{
        mask: dict(line.split("\t", 1) for line in data(name) if line)
        for mask, name in [(4, "NORMALIZE"), (1, "VARIANT"), (8, "DIACRITIC")]
    },
}


def corpus(holdout):
    for name in ["meal", "hotel"]:
        starts = text(name.upper()).splitlines()
        ends = text(name.upper() + "_NOTES").splitlines()
        yield (
            name,
            [
                prefix + ends[(i + row) % 16]
                for row in range(16)
                for i, prefix in enumerate(starts)
            ],
        )
    for name, f in [
        ("request", "massive-zh-cn-sample.csv"),
        ("banking77", "banking77-sample.csv"),
    ]:
        with (Path("data/corpus") / f).open() as src:
            yield (
                name,
                [
                    r["text"]
                    for r in csv.DictReader(src)
                    if r["split"] == ("holdout" if holdout else "dev")
                ],
            )
    docs = []
    for line in (
        Path("data/corpus/kubernetes-zh-cn.txt")
        .read_text()
        .splitlines()[int(holdout) :: 2]
    ):
        sentences = re.findall("[^。]*。|[^。]+$", line)
        docs.extend(
            "".join(
                sentences[len(sentences) * i // 32 : len(sentences) * (i + 1) // 32]
            )
            for i in range(32)
        )
    yield "paragraph", docs


@cache
def project(c, flags):
    for bit, table in stages.items():
        if flags & bit:
            c = "".join(table.get(x, x) for x in c)
    return c


def view(doc, flags):
    original = []
    offset = 0
    value = []
    for c in doc:
        mapped = project(c, flags)
        width = len(c.encode())
        original.extend([(offset, offset + width)] * len(mapped))
        value.append(mapped)
        offset += width
    return "".join(value), original


def rules(family):
    if family != "alarm":
        mode = {"route": 5, "route-t7": 7, "route-t15": 15, "both": 4}[family]
        for rid, expression in enumerate(text("ROUTE").split(), 1):
            yield rid, mode, expression
    if family in ("both", "alarm"):
        for rid, expression in enumerate(text("ALARM").split(), 1001):
            yield rid, 6, expression


def match(doc, table):
    @cache
    def get_view(flags):
        return view(doc, flags)

    def intervals(choices, flags):
        for alt in choices.split("|"):
            for scope in {flags, flags & ~2}:
                value, source = get_view(scope)
                idx = value.find(alt)
                if idx >= 0:
                    yield source[idx][0], source[idx + len(alt) - 1][1]

    for rid, flags, expr in table:
        positive, *veto = expr.split("~")
        if any(list(intervals(segment, flags)) for segment in veto):
            continue
        required = [list(intervals(segment, flags)) for segment in positive.split("&")]
        if all(required):
            start, end = min(min(s) for s in required)
            completion = max(min(b for a, b in s) for s in required)
            yield rid, start, max(end, completion)


def fnv(payload, start=0xCBF29CE484222325):
    for byte in payload:
        start = ((start ^ byte) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return start


def reference(family, docs):
    table = list(rules(family))
    dictionary = bytearray(pack("<Q", len(table)))
    metadata = {}
    for rid, mode, rule in table:
        for literal in re.split("[~&|]", rule):
            assert literal and all(
                c not in m for c in literal for bit, m in stages.items() if bit & mode
            )
        metadata[rid] = pack("<HBQ", mode, 1, len(rule.encode())) + rule.encode()
        dictionary.extend(pack("<I", rid) + metadata[rid])
    proof = bytearray()
    matching = hits = 0
    for doc in docs:
        results = list(match(doc, table))
        matching += bool(results)
        hits += len(results)
        proof.extend(
            pack("<Q", len(doc.encode())) + doc.encode() + pack("<Q", len(results))
        )
        for rid, start, end in results:
            proof.extend(pack("<IQQ", rid, start, end) + metadata[rid])
    digest = fnv(pack("<Q", fnv(proof)), fnv(dictionary))
    return (
        len(table),
        len(docs),
        sum(len(d.encode()) for d in docs),
        sum(len(d.encode()) <= 128 for d in docs),
        matching,
        hits,
        f"{digest:016x}",
    )


def main(path):
    rows = {}
    for source, docs in corpus("--holdout" in sys.argv[2:]):
        assert len(set(docs)) == len(docs) == 256
        for family in ["route", "route-t7", "route-t15", "alarm", "both"]:
            rows[family, source] = reference(family, docs)
    checked = set()
    with Path(path).open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            k = row["group"], row["source"]
            actual = tuple(
                int(row[field])
                for field in ["rules", "docs", "bytes", "short", "matching", "hits"]
            ) + (row["signature"],)
            assert rows[k] == actual, (k, rows[k], actual)
            checked.add((*k, row["api"]))
    assert len(checked) == 125
    print(
        "Independent scalar reference matched all 25 rule / source signatures (6,400 document cases, 125 API cells)."
    )


if __name__ == "__main__":
    main(sys.argv[1])
