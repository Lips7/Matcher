"""Combine a compiler-only posting census with the isolated target layouts."""
import csv
import sys
from collections import Counter, defaultdict
from pathlib import Path

from layout_sizes import widths

path = Path(__file__).resolve().parent

fields = "dicts rows capacity one pairs many owners".split()
groups = defaultdict(Counter)
raw = list(csv.DictReader((path / "census.tsv").read_text().splitlines(), delimiter="\t"))
cases = [line.split("\t")[:2] for line in (path / "cases.tsv").read_text().splitlines()]
assert cases == [[row["family"], row["case"]] for row in raw]
for row in raw:
    family = row["family"]
    label = "extra" if family in ("scale", "logic", "shared") else "ordinary"
    n = Counter({k: int(row[k]) for k in fields})
    n["sets"] = 1
    n["single_table"] = int(n["rows"] > 0 and n["rows"] == n["one"])
    n["no_table"] = int(n["rows"] == 0)
    n[row["plan"]] = 1
    assert n["rows"] == n["one"] + n["pairs"] + n["many"]
    assert n["owners"] >= n["one"] + 2 * n["pairs"] + 3 * n["many"]
    for bucket in (label, family, label + "-" + row["plan"]):
        groups[bucket] += n
out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
columns = "sets joint combined identity other no_table single_table".split() + fields
out.writerow(["family", *columns, *"old_boxes new_boxes old64 new64 pct64 old32 new32 pct32".split()])
for key, n in sorted(groups.items()):
    data = [key, *(n[k] for k in columns), n["pairs"] + n["many"], n["many"]]
    for arch in ("x86_64-unknown-linux-gnu", "wasm32-unknown-unknown"):
        size, base, _, new = widths[arch]
        old = base * n["capacity"] + size * (n["owners"] - n["one"])
        candidate = new * n["capacity"] + size * (n["owners"] - n["one"] - 2 * n["pairs"])
        data.extend([old, candidate, f"{100*(candidate-old)/old:.2f}" if old else "-"])
    out.writerow(data)
