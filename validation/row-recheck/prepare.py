"""Generate scanner-focused controls and independent English/business/multilingual panels."""

import random
import re
from collections import Counter
from pathlib import Path
from statistics import mean

R = Path(__file__).resolve().parent
H = R.parent
S = H.parent
src = S / "recover-panel/target/bench-data"
F = S / "flow"
out = R / "data/external"
out.mkdir(parents=True, exist_ok=True)
index = []
panels = {}


def add(panel, case, words, docs, sizes=(32,)):
    assert len(set(words)) == len(words) and min(map(len, words)) > 0
    assert docs and all(d and "\n" not in d for d in docs)
    for ext, lines in [("rules", words), ("docs", docs)]:
        (out / (case + "." + ext)).write_text("\n".join(lines) + "\n")
    index.append(f"{case}\tliteral\t{len(docs)}\t{len(words)}")
    apis = ["is_match", "find_any", "find", "match_ids", "find_all"]
    for n in sizes:
        for api in apis:
            panels.setdefault(panel, []).append(
                f"external/{case}/batch_{api}@batch,batch:{n}"
            )
    hits = [min([d.find(w) for w in words if w in d], default=-1) for d in docs]
    print(
        panel,
        case,
        len(words),
        len(docs),
        round(mean(len(d.encode()) for d in docs)),
        sum(p >= 0 for p in hits),
        sum(0 <= p <= 12 for p in hits),
        sep="\t",
    )


def texts(f):
    return f.read_text().splitlines()


def terms(rows, minlen=4):
    counts = Counter(
        w for row in rows for w in re.findall("[a-z]+", row.lower()) if len(w) >= minlen
    )
    return [w for w, n in counts.most_common()]


def spans(rows, n):
    return [r[i : i + n] for r in rows for i in range(0, len(r) - n + 1, n)][:96]


def read(split, tag):
    return texts(src / split / (tag + ".txt"))


for lang, root in [("es", F), ("fr", F / "confirm-log/work")]:
    ext = root / "data/external"
    for k, tag in [(24, "frequent"), (48, "midrank"), (80, "infrequent")]:
        words = texts(ext / f"{lang}-short-{tag}.rules")[:k]
        for length in ["short", "medium"]:
            docs = texts(ext / f"{lang}-{length}-{tag}.docs")
            add("size", f"{lang}-{length}-{k}", words, docs, (8, 32, 64))

en_docs = [d.lower() for d in read("holdout", "en-long")]
en_words = terms(read("dev", "en-long"))
bank_docs = [d.lower() for d in read("holdout", "bank")]
bank_words = terms(read("dev", "bank"))
zh_docs = read("holdout", "zh-short")
zh_words = list(
    dict.fromkeys(
        [w for d in read("dev", "zh-long") for w in re.findall("[\u4e00-\u9fff]{2}", d)]
    )
)
for k in [24, 48, 80, 128]:
    add("office", f"bank-chat-{k}", bank_words[:k], bank_docs)
    for n in [40, 128, 512]:
        add("office", f"en-{n}-{k}", en_words[:k], spans(en_docs, n))
    add("office", f"en-mid-{k}", en_words[256 : 256 + k], spans(en_docs, 347))
    mix = zh_words[: k // 2] + en_words[: k // 2]
    docs = [v for pair in zip(zh_docs, spans(en_docs, 80)) for v in pair]
    add("office", f"zh-en-{k}", mix, docs)
    add("office", f"zh-only-{k}", zh_words[:k], zh_docs)
    add(
        "office",
        f"en-triples-{k}",
        terms(read("dev", "en-long"), 3)[:k],
        spans(en_docs, 192),
    )
    add(
        "office",
        f"en-short-terms-{k}",
        terms(read("dev", "en-long"), 2)[:k],
        spans(en_docs, 192),
    )


def random_text(n):
    return "".join(gen.choices("abcdefghijklmnopqrstuvwxyz", k=n))


gen = random.Random(567895)
for k in [32, 128]:
    words = [random_text(gen.randrange(5, 10)) for _ in range(k)]
    for size in [21, 50, 389]:
        cases = {}

        def push(label, text, cases=cases):
            cases.setdefault(label, []).append(text)

        for i in range(64):
            word = words[i % k]
            row = random_text(size)
            push("plain", row)
            push("initial", word + row[len(word) :])
            push("dense", (word * size)[:size])
            if size == 389:
                push("end", row[: -len(word)] + word)
                push("skew", row if i % 8 == 0 else row[:18])
                push("mixed", row if i % 2 else (word * size)[:size])
                push("prefix", row[:96] + (word * size)[: size - 96])
                push(
                    "parallel",
                    (row if i % 3 else word + row)[:size][0 : 22 if i % 4 else size],
                )
                push("near", ((word[:-1] + "#") * size)[:size])
                push("cluster", row if i < 32 else (word * size)[:size])
                push("noise", word + row[len(word) :] if i % 16 else row)
        for label, docs in cases.items():
            add("edge", f"{label}-{size}-{k}", words, docs)
(out / "index.tsv").write_text("\n".join(index) + "\n")
for panel, lines in panels.items():
    if panel == "size":
        panel = "size64"
    random.Random(813).shuffle(lines)
    (H / "plans" / f"rr-{panel}.txt").write_text("\n".join(lines) + "\n")
