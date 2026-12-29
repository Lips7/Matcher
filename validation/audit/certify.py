"""Count full-scan events before and after retiring successful spellings.

This model is specific to the generated two-term rule grammar. All
thresholds are one. Alternative spellings share a single proof. Each
event is an overlapping literal match in the NORMALIZE projection and
retirement requires every linked guard and raw spelling check to pass.
Six-language totals must match independent instrumentation in the archive.
"""

from paths import archive as v, checkout, scratch as root
from collections import Counter, defaultdict
import re, csv


h = root / "horizon"

m = checkout / "matcher_rs/process_map/NORMALIZE.txt"
m = dict(row.split("\t", 1) for row in m.read_text().splitlines() if row)


def normalize(doc):
    return "".join(m.get(c, c) for c in doc)


def norm(doc):
    rev = []
    for i, c in enumerate(doc):
        rev.extend([i] * len(m.get(c, c)))
    return normalize(doc), rev


def parse(path):
    targets = defaultdict(set)
    for i, line in enumerate(path.read_text().splitlines()):
        for fact in re.split("[~&]", line):
            for t in fact.split("|"):
                assert "{" not in t
                w = t.replace(r"\b", "")
                original = w
                if i % 2:
                    w = normalize(w)
                assert w and w[0].isalnum() and w[-1].isalnum()
                targets[w].add(
                    (i % 2, original != t, normalize(fact) if i % 2 else fact)
                )
    return dict(sorted(targets.items()))


def word(c):
    return c.isalnum() or c == "_"


def edges(s, a, b):
    return (a == 0 or not word(s[a - 1])) and (b == len(s) or not word(s[b]))


def analyze(path):
    targets = parse(path)
    c = Counter()
    for doc in path.with_suffix(".docs").read_text().splitlines():
        s, rev = norm(doc)
        c["docs"] += 1
        c["bytes"] += len(doc.encode())
        events = []
        for pattern, (key, tg) in enumerate(targets.items()):
            idx = s.find(key)
            while idx != -1:
                events.append((idx + len(key), idx, pattern, key))
                idx = s.find(key, idx + 1)
        events.sort()
        yes = set()
        cache = set()
        last = -1
        tbl = [-1] * 32
        tbl2 = [-1] * 64
        tbl3 = [-1] * 16
        for b, a, p, key in events:
            c["events"] += 1
            origlo = rev[a]
            orighi = rev[b - 1] + 1
            goals = targets[key]
            count = 0
            for scope, guard, fact in goals:
                c["visits"] += 1
                if not scope:
                    c["rawcheck"] += 1
                    if doc[origlo:orighi] != key:
                        continue
                if guard:
                    c["guard"] += 1
                    if not (edges(s, a, b) if scope else edges(doc, origlo, orighi)):
                        continue
                count += 1
                if (scope, fact) in yes:
                    c["repeat_fact"] += 1
                yes.add((scope, fact))
            if p in cache:
                c["retired"] += 1
                c["retired_accepted"] += count
                c["retired_visits"] += len(goals)
                c["retired_guards"] += sum(guard for _, guard, _ in goals)
                c["retired_raw"] += sum(not scope for scope, _, _ in goals)
            if p == last:
                c["last"] += 1
            for tblx in [tbl3, tbl, tbl2]:
                if tblx[p % len(tblx)] == p:
                    c[f"wait{len(tblx)}"] += 1
            c["accepted"] += count
            if count == len(goals):
                cache.add(p)
                last = p
                for tblx in [tbl3, tbl, tbl2]:
                    tblx[p % len(tblx)] = p
    return c


work = {}
for source in ["ordinary", "fresh", "confirm"]:
    for r in csv.DictReader(
        (v / "results/work/char-tail" / f"{source}.tsv").open(), delimiter="\t"
    ):
        if r["query"] == "find":
            work[r["case"]] = r
allstats = defaultdict(Counter)
for source in (
    h / "scope-log/ordinary",
    root / "flow/data",
    root / "flow/confirm-log/work/data",
    h / "hold/data",
):
    for f in sorted((source / "external").glob("*.rules")):
        lang, shape, family = f.stem.split("-", 2)
        if family not in (
            "choices",
            "localized",
            "exceptions",
            "topics",
            "mixed",
            "mixed-small",
        ):
            continue
        c = analyze(f)
        if source != h / "hold/data":
            rec = work[f.stem]
            assert c["events"] == int(rec["reported_events"]) and c["accepted"] == int(
                rec["positions"]
            ), (f, c, rec)
        grouping = "ordinary" if not family.startswith("mixed") else "UD"
        if shape == "long":
            allstats[f.stem].update(c)
        for k in [
            f"{family}-{shape}",
            f"{grouping}-{shape}",
            f"{'held' if source == h / 'hold/data' else 'first'}-{grouping}-{shape}",
        ]:
            allstats[k].update(c)
for name, c in sorted(allstats.items()):
    print(
        f"{name:29s} Docs {c['docs']:4} events {c['events']:6}, accepted {c['accepted']:6}, repeat fact {c['repeat_fact'] / c['accepted']:6.1%}, retired {c['retired']:6} ({c['retired'] / c['events']:5.1%}) single/16/32/64 {c['last'] / c['events']:5.1%}/{c['wait16'] / c['events']:5.1%}/{c['wait32'] / c['events']:5.1%}/{c['wait64'] / c['events']:5.1%}, retired accepted {c['retired_accepted'] / c['accepted']:5.1%}, visits {c['retired_visits'] / c['visits']:5.1%}, raw={c['retired_raw'] / c['rawcheck']:5.1%}"
    )
