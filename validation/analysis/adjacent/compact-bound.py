"""What if all-single-owner component tables could use one flat array of Evidence?"""
import csv
import sys
from pathlib import Path
from collections import Counter, defaultdict
from count import parse

root = Path(__file__).resolve().parent
cases = [line.split("\t") for line in (root / "cases.tsv").read_text().splitlines()]
actual = list(csv.DictReader((root / "census.tsv").read_text().splitlines(), delimiter="\t"))
totals = defaultdict(Counter)
for case, observed in zip(cases, actual, strict=True):
    family, name, kind, input_file = case
    assert observed["case"] == name and family == observed["family"]
    if family in ("logic", "scale", "shared"):
        continue
    table = parse(Path(input_file).read_text().splitlines(), kind)
    widths = [Counter(len(v) for v in table.values())]
    if observed["plan"] == "combined":
        for raw in (True, False):
            by_scope = Counter(sum(row[0] == raw for row in t) for t in table.values())
            by_scope.pop(0, None)
            widths.append(by_scope)
    else:
        assert observed["plan"] == "joint"
    assert len(widths) == int(observed["dicts"])
    n = Counter()
    for w in widths:
        assert w and min(w) > 0
        n["tables"] += 1
        n["rows"] += w.total()
        n["one"] += w[1]
        n["pairs"] += w[2]
        n["owners"] += sum(k*v for k,v in w.items())
        if len(w) == 1 and w[1]:
            n["compact"] += 1
            n["flat_rows"] += w[1]
    for field in ("rows", "one", "pairs", "owners"):
        assert n[field] == int(observed[field]), (name, n, observed)
    for bucket in ("ordinary", family, observed["plan"]):
        totals[bucket] += n
out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
out.writerow("group tables rows compact flat_rows pairs owners old64 new64 flat64 old32 new32 flat32".split())
for key, n in sorted(totals.items()):
    r, p, f = n["rows"], n["pairs"], n["flat_rows"]
    boxed = n["owners"] - n["one"]
    data = [key, n["tables"], r, n["compact"], f, p, n["owners"]]
    for size, old_stride, new_stride in [(16,24,32), (12,12,24)]:
        old = old_stride*r + size*boxed
        new = new_stride*r + size*(boxed-2*p)
        data.extend([old,new,new-(new_stride-size)*f])
    out.writerow(data)
