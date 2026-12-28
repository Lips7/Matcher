"""Query regressions relative to the shared candidate, 7541140."""
import csv
from statistics import median
from pathlib import Path

def read(name):
    with Path(name).open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    index = {tuple(r[k] for k in ("suite", "case", "query", "units", "proof")): int(r["Ir"]) for r in rows}
    assert len(index) == len(rows) == 1251
    return index

base=read("trial.tsv")
print("candidate", "median_pct","down_gt5","up_gt5","best_pct","worst_pct",sep="\t")
for name in ("skip","dyn","serial","four","maximum","predict"):
    other=read(name+".tsv")
    assert base.keys() == other.keys()
    changes=[100*(other[k]/a-1) for k,a in base.items()]
    print(name,f"{median(changes):+.2f}",sum(x<-5 for x in changes),
          sum(x>5 for x in changes),f"{min(changes):+.2f}",f"{max(changes):+.2f}",sep="\t")
