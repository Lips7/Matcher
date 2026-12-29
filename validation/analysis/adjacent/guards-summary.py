"""Summarize the independent syntax bound and complete projected lexical visits."""
from collections import Counter, defaultdict
from pathlib import Path
import csv
import sys

folder = Path(__file__).resolve().parent
read = lambda file: csv.DictReader((folder / file).read_text().splitlines(), delimiter="\t")
metadata = {(r["panel"], r["case"]):r for r in read("guard_bound.tsv")}
totals = defaultdict(Counter)
for r in read("guards.tsv"):
    key = r["panel"], r["case"]
    m = metadata[key]
    assert int(m["medianWide"]) * int(m["changedRaw"]) == int(r["remap"])
    assert r["rows"] == m["rows"]
    assert int(r["both"]) <= int(m["dualSyntax"])
    label = "extra" if r["panel"] in ("scale", "shared") else "ordinary"
    for band in (r["panel"], label):
        n = totals[band, r["remap"]]
        n["sets"] += 1
        for k in ("rows", "dual", "both", "visits", "dualVisits", "bothVisits", "bothPairVisits"):
            n[k] += int(r[k])

columns = "sets rows dual both visits dualVisits bothVisits bothPairVisits".split()
out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
out.writerow(["panel", "remap_candidate", *columns])
for (panel, flag), counts in sorted(totals.items()):
    out.writerow([panel,flag,*(counts[k] for k in columns)])
for (panel, name), m in metadata.items():
    if int(m["dualSyntax"]):
        assert m["asciiFold"] == "1"
        assert m["medianWide"] == "0"
        assert int(m["nonAsciiStart"]) < 1024
        assert int(m["nonAsciiStart"]) < int(m["rows"])
