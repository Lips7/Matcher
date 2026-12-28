"""Check all benchmark result keys. Report full suite distributions."""
from report import read, Path, statistics

def changes(base, final):
    assert base.keys()==final.keys()
    for key, a in base.items():
        b=final[key]
        assert a["proof"]==b["proof"] and a["units"]==b["units"]
        yield key, 100*(int(b["Ir"])/int(a["Ir"])-1)

def run(suites):
    rows={}
    for suite in suites:
        base, final = (read(Path(f"{v}-{suite}/ir.tsv")) for v in ("base","final"))
        rows.update(changes(base,final))
    for group in ["build","query"]:
        d=[change for k,change in rows.items() if (k[2]=='build')==(group=='build')]
        print("+".join(suites),group,len(d),f"{statistics.median(d):+.2f}",
              sum(x<-5 for x in d),sum(x>5 for x in d),f"{max(d):+.2f}",sep="\t")

baseline=read(Path("base.standard"))
final=read(Path("final.standard"))
assert len(final)==1427 and final.keys()==baseline.keys()
assert all(r["proof"]==baseline[k]["proof"] for k,r in final.items())
for suffix in ["verify", "holdout"]:
    assert Path("base."+suffix).read_bytes()==Path("final."+suffix).read_bytes()
print("suite","group","rows","median_pct","down_gt5","up_gt5","max_pct",sep="\t")
run(["corpus-dev","matrix","mixed-rules","decisions","batch"])
run(["corpus-dev"])
run(["holdout"])
