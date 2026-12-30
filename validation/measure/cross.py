"""Offline supplement to crossover/analyze.py. Run only on a completed plan."""
from collections import defaultdict
import csv
import hashlib
import math
from pathlib import Path
import statistics
import sys

D = Path(__file__).resolve().parent
C = D.parent / "crossover"
sys.path.insert(0, str(D.parents[3] / "Matcher/scripts/perf"))
import native_report as n

CPUS = dict(ar=1, ko=1, he=2, ja=2, hi=4, zh=4)
APIS = ("match_ids_into", "find_all_into", "batch_match_ids", "batch_find_all")
MODES = ("single", "batch")
EXPECTED = tuple((p, p*4+b, ("0110", "1001")[(b+p) % 2]) for p in range(2) for b in range(4))


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def rows(p):
    with p.open() as f:
        yield from csv.DictReader(f, delimiter="\t")


def check_manifest(p):
    for line in p.read_text().splitlines():
        digest, name = line.split()
        assert sha(p.parent / name) == digest, name


def classify(key, prefix):
    suite, fixture, api = key.split("/")
    src, width, words = fixture.split("-")
    assert suite == "external" and api in APIS and src in CPUS
    role = "labels" if src in {"ar", "he", "hi"} else "prefix"
    mode = "batch" if api.startswith("batch_") else "single"
    category = "target"
    if role == "labels" and width != "long":
        category = "below"
    if role == "prefix":
        if f"{src}-medium-{words}" not in prefix:
            category = "other-route"
        elif width == "short":
            category = "below"
    return role, mode, category, src, api, width, words[:4]


def load(folder):
    check_manifest(D / "plan.sha256")
    check_manifest(folder / "preregistered")
    assert (folder / "all.done").exists(), "pending crossover"
    worker, name = (folder / "worker.sha256").read_text().split()
    assert len(worker) == 64 and Path(name).name == "profile-on-switch17"
    # Recheck bytes when available. Offline archives need only the recorded worker digest.
    if Path(name).is_file():
        assert sha(Path(name)) == worker
    weights = {r["cell"]: r for r in rows(folder / "weights.tsv")}
    assert len(weights) == 3096
    denominators = {}
    for mode in MODES:
        subset = [float(r["ns"]) for k, r in weights.items()
                  if k.split("/")[-1] in APIS and ("/batch_" in k) == (mode == "batch")]
        assert len(subset) == 774
        denominators[mode] = math.fsum(subset)
    prefix = {r["dictionary"] for r in rows(folder / "dicts.tsv") if int(r["impact"]) > 0}
    assert len(prefix) == 15
    outcome = {}
    for src, cpu in CPUS.items():
        keys = (folder / "plans" / (src + ".txt")).read_text().splitlines()
        assert len(set(keys)) == len(keys) == 72
        assert (folder / (src + ".done")).is_file()
        samples = []
        clocks = []
        common = {}
        for idx in range(3):
            p = folder / "runs" / f"{src}-{idx}.tsv"
            assert p.with_suffix(".sha256").read_text().split() == [sha(p), "runs/" + p.name]
            timer = {}
            measured = n.read(p, plan=common, clocks=timer)
            assert list(measured) == keys
            order, proof = common["schedule"]
            assert order == EXPECTED
            for k, size, sig in proof:
                assert not size and sig == (str(cpu), weights[k]["units"], weights[k]["proof"])
            samples.append(measured)
            clocks.append(timer)
        noise = n.drift(samples[0])
        for key in keys:
            role, mode, category, source, api, width, frequency = classify(key, prefix)
            assert source == src and key not in outcome
            active = 1 if role == "labels" else 2
            indices = (active, 3-active, 0)
            factors = tuple(samples[i][key] for i in indices)
            gaps = tuple(abs(statistics.median(delta for _, _, delta in clocks[i][key])) for i in indices)
            outcome[key] = dict(role=role, mode=mode, category=category, source=source, api=api,
                                width=width, frequency=frequency, factors=factors, gaps=gaps, noise=noise,
                                w=float(weights[key]["ns"]), units=int(weights[key]["units"]))
    assert len(outcome) == 432
    for mode in MODES:
        subset = {k for k, r in outcome.items() if r["mode"] == mode and r["category"] == "target"}
        assert subset == set((D / f"plan-{mode}.txt").read_text().splitlines())
    return outcome, denominators


def summary(data, denominator, clock):
    def avg(f):
        return math.fsum(r["w"]*f(r) for r in data)/weight

    weight = math.fsum(r["w"] for r in data)
    result = dict(cells=len(data), share_pct=100*weight/denominator)
    for i, side in enumerate(("T", "N", "A")):
        def log(r, rep=None):
            p = r["factors"][i]
            return p[rep][clock] if rep is not None else statistics.median(a[clock] for a in p)

        def less(r):
            return all(v[clock] < -r["noise"][clock] for v in r["factors"][i])

        def more(r):
            return all(v[clock] > r["noise"][clock] for v in r["factors"][i])

        for suffix, index in (("", None), ("0", 0), ("1", 1)):
            result[side+suffix] = 100 * avg(lambda r: math.expm1(log(r, index)))
        result[side+"_g"] = 100 * math.expm1(statistics.mean(log(r) for r in data))
        result[side+"_pass"] = 100 * avg(lambda r: r["units"] * math.expm1(log(r))) / avg(lambda r: r["units"])
        result[side+"_lower"] = sum(map(less, data))
        result[side+"_higher"] = sum(map(more, data))
        result[side+"_both_lower"] = sum(n.direction(r["factors"][i], r["noise"]) < 0 for r in data)
        result[side+"_both_higher"] = sum(n.direction(r["factors"][i], r["noise"]) > 0 for r in data)
        result[side+"_discord_p90"] = math.exp(sorted(r["gaps"][i] for r in data)[math.ceil(.9*len(data))-1])
    treatment = [result[k] for k in ("T", "T0", "T1")]
    ref = [0.0] + [result[k] for k in ("N", "N0", "N1", "A", "A0", "A1")]
    result.update(gap=result["T"]-result["N"], low=min(treatment)-max(ref),
                  high=max(treatment)-min(ref), contribution_pp=result["T"]*weight/denominator)
    return result


def groups(table, denominators):
    for role in ("labels", "prefix"):
        for mode in MODES:
            by = defaultdict(list)
            for r in table.values():
                if r["role"] != role or r["mode"] != mode:
                    continue
                category = r["category"]
                by[category].append(r)
                if category != "target":
                    continue
                for field in ("source", "api", "width", "frequency"):
                    by["target-"+r[field]].append(r)
            assert len(by["target"]) == (36 if role == "labels" else 60)
            assert len(by["below"]) == (72 if role == "labels" else 30)
            assert len(by.get("other-route", [])) == (0 if role == "labels" else 18)
            for src in sorted({r["source"] for r in by["target"]}):
                by["omit-"+src] = [r for r in by["target"] if r["source"] != src]
            for label, data in sorted(by.items()):
                for idx, clock in enumerate(("cpu", "wall")):
                    yield dict(role=role, mode=mode, group=label, clock=clock,
                               **summary(data, denominators[mode], idx))


def selftest():
    # Cases use synthetic ratios only. Check the interval over entire cohorts.
    def record(t, b, a, weight=1, units=1):
        factors = [tuple((math.log1p(x/100), 0) for x in pair) for pair in (t, b, a)]
        return dict(w=weight, units=units, factors=factors, noise=(0.0, 0.0), gaps=(0., 0., 0.))

    def bounds(data, expected):
        x = summary(data, 10, 0)
        assert math.isclose(x["low"], expected[0], abs_tol=1e-9)
        assert math.isclose(x["high"], expected[1], abs_tol=1e-9)
        return x
    z = record((-10,-10), (-1,-1), (2,2))
    x = bounds([z], (-12,-9))
    assert math.isclose(x["gap"], -9) and math.isclose(x["contribution_pp"], -1)
    assert summary([z], 10, 1)["gap"] == 0
    bounds([record((-6,-10),(-11,-1),(1,2))], (-12,5))
    bounds([record((4,7),(-1,1),(1,0))], (3,8))
    x = bounds([record((-5,-5),(-10,-10),(0,0),3,1),record((5,5),(30,30),(0,0),1,3)], (-2.5,-2.5))
    assert math.isclose(x["T_pass"], 0, abs_tol=1e-9)
    assert math.isclose(x["T"], -2.5)
    for key in ("ar-short-head128", "ja-short-tail512", "ko-long-head2048"):
        status = classify(f"external/{key}/find_all_into", {"ja-medium-tail512"})[2]
        assert status == ("below" if "-short-" in key else "other-route")
    assert classify("external/ar-long-head128/batch_match_ids", set())[:3] == ("labels","batch","target")
    assert classify("external/zh-medium-head512/find_all_into", {"zh-medium-head512"})[:3] == ("prefix","single","target")
    assert len(list((C / "plans").glob("*.txt"))) == len(CPUS)
    fakes = {}
    prefix = {r["dictionary"] for r in rows(C / "dicts.tsv")}
    for src in CPUS:
        for key in (C / "plans" / (src+".txt")).read_text().splitlines():
            classes = classify(key, prefix)
            fakes[key] = dict(z, **dict(zip(("role","mode","category","source","api","width","frequency"), classes)))
    results = list(groups(fakes, {m: 1000 for m in MODES}))
    assert len([r for r in results if r["group"]=="target"]) == 8 and len(fakes) == 432
    print("Synthetic contrasts, direction, cost weights, 432-cell plan and subgroup sizes verified")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("validation requires normal Python mode")
    if sys.argv[1:] == ["--selftest"]:
        selftest()
    else:
        assert not sys.argv[1:]
        report = list(groups(*load(C)))
        output = csv.DictWriter(sys.stdout, list(report[0]), delimiter="\t", lineterminator="\n")
        output.writeheader()
        for r in report:
            output.writerow({k: f"{v:.6f}" if isinstance(v, float) else v for k, v in r.items()})
