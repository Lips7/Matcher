"""Rebuild the flow validation panels with Python 3.12 and pinned UD data."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
from urllib.request import urlopen
import re
import sys

sources = {
    "de_gsd": ("German-GSD",
               "b01561c37fafa1b505630f69d173ca0c015a91e444a2cfe7aeca67288b1c77f2",
               "bceb8e867ba3ee7f1449d44fb31538d63a514f07e6763e7d9a5ffe794407bed4"),
    "es_ancora": ("Spanish-AnCora",
                  "79e7463700e75bdf921c85b6e04495af118462a2b032bbff590fb82aa6ad8d5d",
                  "2a24316503a56e171f07b38cf2ec13c22e3b62a337c6dbf2d9d1a54ada2b012b"),
    "en_ewt": ("English-EWT",
               "3fb78e2b55482c8ee00caa653af436c88c9e5bc9a73ce26e4ae3ddc79d2b7e7b",
               "e266e515a0a7547657ed3d90d9ba46487d6bd251f27ad4269d4e8a427c8555cd"),
}
root = Path(sys.argv[1])
dst = root / "data" / "external"
dst.mkdir(exist_ok=True, parents=True)
src = root / "inputs"
src.mkdir(exist_ok=True)


def documents(name, project, split, checksum):
    path = src / f"{name}-ud-{split}.conllu"
    if not path.is_file():
        url = f"https://raw.githubusercontent.com/UniversalDependencies/UD_{project}/r2.16/{path.name}"
        with urlopen(url, timeout=90) as f:
            path.write_bytes(f.read())
    data = path.read_bytes()
    assert sha256(data).hexdigest() == checksum
    return [" ".join(line[9:].split()) for line in data.decode().splitlines()
            if line.startswith("# text = ") and line[9:].strip()]


def words(doc):
    return [t for t in re.findall(r"[^\W\d_]{4,}", doc) if t.isalpha()]


def packs(docs, cutoff):
    buf = []
    for doc in docs:
        buf.append(doc)
        if len(" ".join(buf).encode()) >= cutoff:
            yield " ".join(buf)
            buf.clear()


def digest(text):
    return sha256(text.encode()).hexdigest()


index = []
for code, (project, train, test) in sources.items():
    training = documents(code, project, "train", train)
    counts = Counter()
    pairs = Counter()
    for doc in training:
        ts = words(doc)
        counts.update(ts)
        pairs.update((a,b) for a,b in zip(ts,ts[1:]) if a != b)
    common = sorted(counts, key=lambda t:(-counts[t], digest(t)))
    rare = sorted((w for w in common if counts[w] == 1), key=digest)
    terms = sorted(pairs, key=lambda t:(-pairs[t],t))
    expr = [a + ("&" if i % 2 == 0 else "~") + b for i,(a,b) in enumerate(terms[:256])]
    mixed = []
    chosen = set()
    for a,b in terms:
        a,b=a.lower(),b.lower()
        if not (a.isascii() and b.isascii() and a != b) or (a,b) in chosen:
            continue
        chosen.add((a,b))
        kind=len(mixed)%4
        mixed.append([rf"\b{a}\b~{b}", f"{a}&{b}", f"{a}~{b}", rf"\b{a}\b&{b}"][kind])
        if len(mixed)==256:
            break
    unique = set(t.casefold() for t in training)
    docs = []
    for t in documents(code, project, "test", test):
        if t.casefold() not in unique:
            unique.add(t.casefold())
            docs.append(t)
    sets = {
        "short": sorted((d for d in docs if 12 <= len(d.encode()) <= 110),key=digest)[:127],
        "medium": list(packs(docs, 300))[:75],
        "long": list(packs(docs, 4096))[:24],
    }
    for shape, rows in sets.items():
        assert len(rows) >= 8
        for tag, kind, rules in (
            ("frequent", "literal", common[:32]),
            ("midrank", "literal", common[512:640]),
            ("infrequent", "literal", rare[:128]),
            ("large", "literal", common[:4096]),
            ("norm", "normalize", common[:256]),
            ("logic", "expression", expr),
            ("mixed", "mixed", mixed),
            ("mixed-small", "mixed", mixed[:32]),
        ):
            name = f"{code[:2]}-{shape}-{tag}"
            assert len(rules)==len(set(rules)) and len(rules)>=32
            for ext,data in (("docs",rows),("rules",rules)):
                (dst/f"{name}.{ext}").write_text("\n".join(data)+"\n")
            index.append(f"{name}\t{kind}\t{len(rows)}\t{len(rules)}")
(dst/"index.tsv").write_text("\n".join(index)+"\n")
for path in sorted(dst.iterdir()):
    print(sha256(path.read_bytes()).hexdigest(), path.relative_to(root))
