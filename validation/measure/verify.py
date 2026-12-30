"""Independent raw-to-group check for the historical cases, plus simulation comparison."""
import csv
from collections import defaultdict
from pathlib import Path
import statistics as st
import math

D = Path(__file__).resolve().parent
O = D.parents[1]
if not __debug__:
    raise SystemExit("validation requires normal Python mode")


def table(p):
    with p.open() as f:
        yield from csv.DictReader(f, delimiter="\t")


def close(a, b):
    assert abs(float(a)-float(b)) < .0000015, (a,b)


def direct(path):
    samples = defaultdict(list)
    for r in table(path):
        samples[r["cell"]].append(r)
    results = {}
    for k, records in samples.items():
        assert len(records) == 32
        out = {}
        for clock in ("cpu", "wall"):
            pairs = []
            for proc in range(2):
                times = []
                for i in range(4):
                    first = 16 * proc + 4*i
                    group = records[first:first+4]
                    # Explicitly invert the inner and outer slots on BAAB.
                    a, b, c, d = [int(r[clock+"_ns"]) for r in group]
                    t = (b+c)/(a+d)
                    if (proc+i)%2:
                        t = 1/t
                    times.append(t)
                mid = sorted(times)
                pairs.append(math.sqrt(mid[1]*mid[2]))
            for suffix, t in zip(("", "0", "1"), (math.sqrt(pairs[0]*pairs[1]), *pairs)):
                out[clock+suffix] = 100*(t-1)
        results[k] = out
    return results


weights = {r["cell"]: float(r["ns"]) for r in table(O / "fifteenth/costs/weights.tsv")}
folders = dict(full13="translation", impact13="impacts", reuse13="recheck",
               batch13="packets", batchbudget13="packets")
keys = {m:(D/f"plan-{m}.txt").read_text().splitlines() for m in ("single","batch")}
sets = {}
for r in table(D/"raw.tsv"):
    if r["group"] != "all":
        continue
    role, mode, worker = (r[k] for k in ("role","mode","worker"))
    selected = [k for k in keys[mode] if (k.split("/")[1][:2] in {"ar","he","hi"}) == (role == "labels")]
    total = sum(weights[k] for k in selected)
    prefix = "natural-other" if role=="labels" else "natural-cjk"
    if mode == "batch":
        prefix += "-batch"
    for side in (worker, "aa"):
        data = direct(O/"thirteenth"/folders[worker]/"runs"/f"{prefix}-{side}.tsv")
        sets[role, mode, worker, side == "aa"] = data
        for clock in ("cpu","wall"):
            for suffix in ("","0","1"):
                i = clock+suffix
                actual = sum(data[k][i]*weights[k] for k in selected)/total
                close(actual,r[("aa_" if side=="aa" else "")+i])
print("Verified 10 comparisons and their A/A, both clocks, pooled and separate launches")
count = 0
for r in table(D/"contrasts.tsv"):
    if r["group"] != "all":
        continue
    role, mode, worker, clock, scenario = (r[k] for k in ("role","mode","worker","clock","scenario"))
    selected = [k for k in keys[mode] if (k.split("/")[1][:2] in {"ar","he","hi"}) == (role == "labels")]
    mass = sum(weights[k] for k in selected)
    other = scenario if scenario in folders else worker
    def control(k):
        if scenario in folders:
            return k
        return k.replace("-medium-","-short-").replace("-long-",f"-{scenario}-")
    assert len(set(map(control,selected))) == int(r["distinct_refs"])
    for aa in (True,False):
        sample = sets[role,mode,worker,aa]
        ref = sets[role,mode,other,aa]
        for suffix in ("","0","1"):
            i = clock+suffix
            gap = sum(weights[k]*(sample[k][i]-ref[control(k)][i]) for k in selected)/mass
            close(gap, r[("aa_gap" if aa else "gap")+suffix])
            count += 1
print("Verified",count,"clock/launch contrasts, including placebos")
cg = O / "fifteenth/label-work"
work = defaultdict(dict)
for r in table(cg/"totals.txt"):
    if r["event"] not in ("Ir","Dr","Dw","Bc","Bcm"):
        continue
    v = float(r["views11_per_pass"])
    close(float(r["full13_per_pass"])-v,r["delta"])
    work[r["cell"]][r["event"]] = 100*float(r["delta"])/v
assert len(work)==8
with (D/"simulation.tsv").open("w") as o:
    out=csv.writer(o,delimiter="\t",lineterminator="\n")
    out.writerow(("cell","cpu_pct","wall_pct","Ir_pct","Dr_pct","Dw_pct","Bc_pct","Bcm_pct"))
    for k,v in work.items():
        actual=sets["labels","single","full13",False][k]
        out.writerow((k,*(f"{x:+.3f}" for x in (actual["cpu"], actual["wall"], *[v[s] for s in ("Ir","Dr","Dw","Bc","Bcm")]))))
print("Joined 8 paired Callgrind records to the original full13 and views11 CPU/wall records")
