"""Run with Python 3.12 from the root of the validation tag checkout."""
import csv
import math
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

root = Path(__file__).parent
data = root / "first" if "--first" in sys.argv else root
sys.path.insert(0, str(Path("scripts/perf").resolve()))
import native_report as native

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

def ir(path):
    rows = read(path)
    out = {(r["suite"], r["case"], r["query"]): (r["units"], r["proof"], int(r["Ir"])) for r in rows}
    assert len(rows) == len(out) and rows
    return out

work = data / "work"
by_contract = defaultdict(list)
proofs = {}
for path in sorted(work.glob("*-base.tsv")):
    ref, new = ir(path), ir(work / path.name.replace("-base", "-final"))
    assert ref.keys() == new.keys()
    for key, (units, proof, before) in ref.items():
        assert (units, proof) == new[key][:2]
        name = "/".join(key)
        assert name not in proofs
        proofs[name] = units, proof
        api = key[-1]
        contract = "batch" if api.startswith("batch_") else "build" if api == "build" else "single"
        by_contract[contract].append(new[key][-1] / before)
assert len(proofs) == 2266
print("Callgrind cells and unweighted geometric mean Ir change")
for kind, values in sorted(by_contract.items()):
    print(kind, len(values), f"{st.geometric_mean(values) - 1:+.2%}")

external = root / "outside"
assert (external / "verified.tsv").read_bytes() == (external / "candidate.tsv").read_bytes()
other = {r["case"]: (r["docs"], r["comparison"]) for r in read(external / "verified.tsv")}
assert len(other) == 18
probes = {r["case"]: (r["docs"], r["comparison"]) for r in read(external / "short.tsv")}
assert len(probes) == 45
other.update(probes)

m = data / "measurements"
print("Native cost changes by panel, weighted equally by fixture")
print("panel cases cells CPU wall lower higher other CPU_AA_p90 wall_AA_p90")
for test in ["full","single","mixedtails","sizes","external","warmed","external-warmed","serial-batch","repeat","external-repeat","external-short","new-repeat"]:
    if test.endswith("new-repeat") and data != root:
        continue
    plan = {}
    for label in ["aa","ab"]:
        path = m / f"{test}-{label}.tsv"
        cells = native.read(path, plan=plan)
        suffix = "-control" if label == "aa" else ""
        selectors = (m / f"{test}{suffix}.txt").read_text().splitlines()
        assert list(cells) == selectors and all(len(c) == (3 if test.endswith("repeat") else 2) for c in cells.values())
        for r in read(path):
            name = r["cell"].partition("@")[0]
            signature = other[name.split("/")[1]] if name.startswith("external/") else proofs[name]
            assert signature == (r["units_per_pass"], r["proof"])
        if label == "aa":
            noise = native.drift(cells)
    count, n, cpu, wall, lo, hi = native.summarize(cells,noise)
    print(test,count,n,f"{cpu:+.2%}",f"{wall:+.2%}",lo,hi,n-lo-hi,*(f"{math.expm1(x):.2%}" for x in noise))
    if test == "full":
        assert set(cells) == {key for key in proofs if key.split("/")[-1].startswith("batch_")}
    if test in ("full", "external", "external-short"):
        for query in sorted({k.split("/")[-1] for k in cells}):
            group = {k:v for k,v in cells.items() if k.endswith("/" + query)}
            a,b,c,d,l,h = native.summarize(group,noise)
            print(" ",query,a,b,f"{c:+.2%}",f"{d:+.2%}",l,h,b-l-h)
    if test.endswith("repeat"):
        for cell, pairs in cells.items():
            c,w = map(st.median, zip(*pairs))
            if math.expm1(c) > 0.05:
                print(" ",cell, f"{math.expm1(c):+.2%}",f"{math.expm1(w):+.2%}")

alloc = defaultdict(dict)
for r in read(m / "allocations.tsv"):
    if r["phase"] == "reuse":
        alloc[r["label"]][r["cell"]] = int(r["alloc_or_realloc"])
assert len(alloc) == 3 and all(set(v) == set((m/"warmed.txt").read_text().splitlines()) for v in alloc.values())
for k,v in alloc.items():
    print(k, "repeated pass allocation calls", sum(v.values()), "zero-allocation cells", sum(x == 0 for x in v.values()))
