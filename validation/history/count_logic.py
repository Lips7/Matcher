"""Characterize unguarded two-term logic fixtures using source substrings. Does not predict lane order."""

import re
from collections import Counter
from pathlib import Path
from statistics import median

cases = Path(__file__).resolve().parent.parent.parent / "flow"
print(
    "case\tterms\tmaxFanout\tmaxAnchor\tanchorAdmissible\tdocs\tanyMatch\tconj\tconj128\tconj512\tnegOnly\tnoMatch\tmedianConjEnd\tmedianConjCostFraction\tmaxNoVetoDegree\tconjAtLeastOneLateNominee"
)
for p in sorted((cases / "data/external").glob("*-logic.docs")) + sorted(
    (cases / "confirm-log/work").glob("**/*-logic.docs")
):
    rules = [
        tuple(re.split("([&~])", line))
        for line in p.with_suffix(".rules").read_text().splitlines()
    ]
    assert len(rules) == 256
    f = Counter(w for a, o, b in rules for w in (a, b))
    q = Counter(w for a, o, b in rules for w in (a, b) if o == "&")
    fp = Counter(a for a, o, b in rules)
    fp.update(b for a, o, b in rules if o == "&")
    anchor = Counter(
        a if o == "~" or (fp[a], a) <= (fp[b], b) else b for a, o, b in rules
    )
    docs = [s.encode() for s in p.read_text().splitlines()]
    noe = neg = late = 0
    matched = []
    fractions = []
    for s in docs:
        hits = {w: s.find(w.encode()) + len(w.encode()) for w in f if w.encode() in s}
        veto = any(a in hits and b not in hits for a, o, b in rules if o == "~")
        conj = [
            (hits[a], hits[b]) if (f[a], a) <= (f[b], b) else (hits[b], hits[a])
            for a, o, b in rules
            if o == "&" and a in hits and b in hits
        ]
        if conj:
            end = min(max(a, b) for a, b in conj)
            matched.append(end)
            fractions.append(end / len(s))
            if any(a >= b for a, b in conj):
                late += 1
        elif veto:
            neg += 1
        else:
            noe += 1
    print(
        p.stem,
        len(f),
        max(f.values()),
        max(anchor.values()),
        max(f.values()) // 4 >= max(anchor.values()),
        len(docs),
        len(docs) - noe,
        len(matched),
        sum(i <= 128 for i in matched),
        sum(i <= 512 for i in matched),
        neg,
        noe,
        median(matched) if matched else 0,
        round(median(fractions), 3) if fractions else 0,
        max(q.values()),
        late,
        sep="\t",
    )
