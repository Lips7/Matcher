"""Census the source byte needed to complete each positive conjunction.

For a missing proof the scan length defaults to the document size. Prefix
counts at 128, 256, 384, 512, 1024 and 2048 use a strict upper bound. Rank
variants change the rule pairings while preserving document text and
vocabulary. Timings only describe the original rule set.
"""

from paths import checkout, scratch
from collections import defaultdict
from itertools import accumulate
from statistics import mean, median
import random
from weighting import read

m = checkout / "matcher_rs/process_map/NORMALIZE.txt"
m = dict(row.split("\t", 1) for row in m.read_text().splitlines() if row)
assert all(len(k) == 1 and len(v) for k, v in m.items())


def normalize(doc):
    norm = []
    src = []
    i = 0
    for c in doc:
        i += len(c.encode())
        x = m.get(c, c)
        norm.append(x)
        src.extend([i] * len(x))
    return "".join(norm), src


def earliest(heads, terms, firsts, scope):
    return min(
        (
            max(min(firsts[a], firsts[b]), firsts[t])
            for i, t in enumerate(terms)
            if (i % 2) == scope
            for a, b in [heads[i // 20]]
        ),
        default=INF,
    )


INF = 2**63
ordinary = scratch / "horizon/scope-log/ordinary/external"
stats = defaultdict(list)
costs = read("rules-ordinary")
for f in sorted(ordinary.glob("*-choices.rules")):
    lang, length, _ = f.stem.split("-")
    rows = f.read_text().strip().splitlines()
    heads = [s.split("&")[0].split("|") for s in rows[::20]]
    ts = [s.split("&")[1] for s in rows]
    assert all(
        f"{heads[i // 20][0]}|{heads[i // 20][1]}&{t}" == rows[i]
        for i, t in enumerate(ts)
    )
    vocab = set(ts)
    for a, b in heads:
        vocab.update([a, b])
    assert len(vocab) == 440
    assert all(all(m.get(c, c) == c for c in s) for s in vocab)
    rng = random.Random(323109)
    variants = {
        "base": ts,
        "swap": [ts[i ^ 1] for i in range(len(ts))],
        "rev": ts[::-1],
    }
    for repeat in range(8):
        p = ts.copy()
        rng.shuffle(p)
        variants[f"shuffle{repeat}"] = p
    for doc in f.with_suffix(".docs").read_text().splitlines():
        norm, src = normalize(doc)

        def starts(doc, src):
            firsts = {}
            for word in vocab:
                off = doc.find(word)
                firsts[word] = src[off + len(word) - 1] if off >= 0 else INF
            return firsts

        raw = starts(doc, list(accumulate(len(c.encode()) for c in doc)))
        normalized = starts(norm, src)
        for label, p in variants.items():
            r = earliest(heads, p, raw, 0)
            n = earliest(heads, p, normalized, 1)
            for pop in (length, f.stem):
                stats[pop, label].append((len(doc.encode()), r, n))


def describe(k, label, rs):
    ns = len(rs)
    rv = [min(r, length) for length, r, n in rs]
    nv = [min(n, length) for length, r, n in rs]
    allv = [min(r, n, length) for length, r, n in rs]
    rawwin = sum(r < n for length, r, n in rs)
    normwin = sum(n < r for length, r, n in rs)
    rawhit = sum(r < INF for length, r, n in rs)
    normhit = sum(n < INF for length, r, n in rs)
    anyhit = sum(min(n, r) < INF for length, r, n in rs)
    cuts = [
        sum(min(n, r) < cut for length, r, n in rs)
        for cut in (128, 256, 384, 512, 1024, 2048)
    ]
    cost = costs.get(f"external/{k}/is_match")
    tail = f"CPU {cost[0]:.1f}/{cost[1]:.1f}" if cost else ""
    print(
        f"{k:20} {label:8} N {ns:4} hits raw/norm/either {rawhit:4}/{normhit:4}/{anyhit:4} R/N earlier {rawwin:4}/{normwin:4} mean bytes raw/norm/either {mean(rv):4.0f}/{mean(nv):4.0f}/{mean(allv):4.0f}, union med {median(allv):5.0f} prefix {cuts} {tail}"
    )


for k in sorted(set(k[0] for k in stats)):
    describe(k, "base", stats[k, "base"])
    if "-" in k:
        continue
    for label in ("swap", "rev"):
        describe(k, label, stats[k, label])
    describe(k, "shuffled", sum((stats[k, f"shuffle{i}"] for i in range(8)), []))
