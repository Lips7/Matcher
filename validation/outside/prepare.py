"""Prepare external validation data. Standard library only, all inputs SHA-256 pinned."""

import argparse
import hashlib
import re
import urllib.request
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RAW = "https://raw.githubusercontent.com/"
SOURCES = {
    "releases": (
        "rust-lang/rust/1.90.0/RELEASES.md",
        "e7234f8c3f8e647c1c4fe8e09d7144a5330c9ef28780a993db8f49be3fcff386",
    ),
    "ja_gsd-ud-train.conllu": (
        "UniversalDependencies/UD_Japanese-GSD/r2.16/ja_gsd-ud-train.conllu",
        "7a64ebfde23f48c334157682ad9bdbbd2d12b3a95d5976dff24788a38b90f734",
    ),
    "ja_gsd-ud-test.conllu": (
        "UniversalDependencies/UD_Japanese-GSD/r2.16/ja_gsd-ud-test.conllu",
        "980d24fb9b245880454c088938b8417c13066b169b4f9246a060e2ef8be0c2ac",
    ),
    "tr_boun-ud-train.conllu": (
        "UniversalDependencies/UD_Turkish-BOUN/r2.16/tr_boun-ud-train.conllu",
        "373fe39e3acdba3219521f54fa5ae768851fbb4bf9a31079ad1ca6590410650c",
    ),
    "tr_boun-ud-test.conllu": (
        "UniversalDependencies/UD_Turkish-BOUN/r2.16/tr_boun-ud-test.conllu",
        "4f74fc0f9efdd1285d781f3efd1e98cbf39cf4433df9eb4dc14162e8ed36773b",
    ),
}
APIS = ("batch_is_match", "batch_find_any", "batch_find", "batch_match_ids", "batch_find_all")


def source(name, offline):
    path = ROOT / name
    url, expected = SOURCES[name]
    if path.exists():
        raw = path.read_bytes()
    elif offline:
        raise FileNotFoundError(path)
    else:
        with urllib.request.urlopen(RAW + url, timeout=90) as response:
            raw = response.read()
    if hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError(f"SHA-256 mismatch for {name}")
    if not path.exists():
        path.write_bytes(raw)
    return raw.decode("utf-8")


def order(text):
    return hashlib.sha256(text.encode()).digest(), text


def distinct(rows, count):
    chosen = sorted(set(rows), key=order)[:count]
    if len(chosen) != count:
        raise ValueError(f"Only {len(chosen)} distinct rows, need {count}")
    return chosen


def rust_sections(text):
    for block in re.split(r"\n\s*\n", text):
        bullets = []
        for line in block.splitlines():
            if line.startswith(("- ", "* ")):
                bullets.append(line[2:])
            elif bullets and line.startswith(" "):
                bullets[-1] += " " + line.strip()
        rows = []
        for bullet in bullets:
            line = re.sub(r"\[([^\]]+)\](?:\(.*?\)|\[.*?\])", r"\1", bullet)
            line = re.sub(r"https?://\S+|\[#?\d+\]", "", line)
            line = " ".join(line.replace("`", "").split())
            if line:
                rows.append(line)
        if rows:
            yield rows


def releases(offline):
    # Newest first. Everything up to and including 1.69.0 is training data.
    recent, old = source("releases", offline).split("\nVersion 1.69.0 ")
    train = [row for group in rust_sections(old) for row in group]
    terms = [
        [w for w in re.findall(r"[a-zA-Z][a-zA-Z0-9_]*", row) if len(w) >= 3]
        for row in train
    ]
    seen = {row.casefold() for row in train}
    groups = list(rust_sections(recent))
    # Whole consecutive groups from one section only. Reserve their constituents.
    paragraphs = {
        " ".join(group): group
        for group in groups
        if len(group) >= 4
        and len(" ".join(group).encode()) >= 196
        and all(row.casefold() not in seen for row in group)
    }
    long = distinct(paragraphs, 48)
    seen.update(row.casefold() for doc in long for row in paragraphs[doc])
    short = distinct(
        (
            row
            for group in groups
            for row in group
            if row.casefold() not in seen and 10 <= len(row.encode()) <= 100
        ),
        191,
    )
    return terms, short, long


def treebank(prefix, offline):
    train = source(f"{prefix}-ud-train.conllu", offline)
    test = source(f"{prefix}-ud-test.conllu", offline)
    terms = []
    for sentence in train.split("\n\n"):
        words = []
        for line in sentence.splitlines():
            if re.match(r"^\d+\t", line):  # Syntactic words only, omit ranges and empty nodes.
                word = line.split("\t")[1]
                if len(word) >= 2 and word.isalpha():
                    words.append(word)
        terms.append(words)
    texts = r"^# text = (.+)$"
    seen = {s.casefold() for s in re.findall(texts, train, re.MULTILINE)}
    rows = [s for s in re.findall(texts, test, re.MULTILINE) if s.casefold() not in seen]
    short = distinct((s for s in rows if 10 <= len(s.encode()) <= 100), 191)
    long = distinct((s for s in rows if len(s.encode()) >= 196), 48)
    return terms, short, long


def cases(language, terms, short, long):
    counts = Counter(word for row in terms for word in row)
    common = sorted(counts, key=lambda w: (-counts[w], w))
    rare = distinct((word for word, n in counts.items() if n == 1), 64)
    adjacent = Counter(
        (a, b) for row in terms for a, b in zip(row, row[1:]) if a != b
    )
    pairs = sorted(adjacent, key=lambda p: (-adjacent[p], p))
    logic = [a + ("&" if i % 2 == 0 else "~") + b for i, (a, b) in enumerate(pairs[:128])]
    conjunctions = [a + "&" + b for a, b in pairs[:1024]]
    large = 4096 if language == "rust" else 16384
    yield "short-common-8", "literal", short[:11], common[:8]
    yield "short-rare-64", "literal", short, rare
    yield "short-normalize-512", "normalize", short[:63], common[:512]
    yield "short-logic-128", "expression", short, logic
    yield "long-pairs-1024", "expression", long, conjunctions
    yield f"long-common-{large}", "literal", long, common[:large]


def write_lines(path, rows):
    if not rows or any(not r or "\n" in r or "\r" in r for r in rows):
        raise ValueError(f"Bad records for {path}")
    path.write_bytes(("\n".join(rows) + "\n").encode())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--out", type=Path, default=ROOT / "data")
    args = parser.parse_args()
    data = args.out / "external"
    data.mkdir(parents=True, exist_ok=True)
    index = []
    cells = []
    for language in ("rust", "ja_gsd", "tr_boun"):
        corpus = releases(args.offline) if language == "rust" else treebank(language, args.offline)
        for suffix, family, docs, rules in cases(language, *corpus):
            name = language.split("_")[0] + "-" + suffix
            if len(set(rules)) != int(suffix.split("-")[-1]):
                raise ValueError(f"Wrong unique rule count for {name}")
            write_lines(data / (name + ".docs"), docs)
            write_lines(data / (name + ".rules"), rules)
            index.append(f"{name}\t{family}\t{len(docs)}\t{len(rules)}")
            cells.extend(f"external/{name}/{api}" for api in APIS)
    write_lines(data / "index.tsv", index)
    write_lines(ROOT / "cases.txt", cells)
    print(f"{len(index)} cases, {len(cells)} selectors in {ROOT / 'cases.txt'}")
    print(f"MATCHER_BENCH_DATA={args.out.resolve()}")


if __name__ == "__main__":
    main()
