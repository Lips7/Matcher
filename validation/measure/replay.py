"""Offline sensitivity analysis. No timing workers, source inputs or network."""
from collections import defaultdict
import csv
import hashlib
import math
from pathlib import Path
import statistics
import sys

D = Path(__file__).resolve().parent
O = D.parents[1]
T = O / "thirteenth"
sys.path.insert(0, str(O.parents[1] / "Matcher/scripts/perf"))
import native_report as n

GROUPS = {"labels": ("natural-other", ("long",), ("full13",)),
          "prefix": ("natural-cjk", ("medium", "long"), ("impact13", "reuse13"))}
FOLDERS = {"full13": "translation", "impact13": "impacts", "reuse13": "recheck",
           "batch13": "packets", "batchbudget13": "packets"}
CHALLENGES = ("batch13", "batchbudget13")
MODES = ("single", "batch")
CLOCKS = ("cpu", "wall")
SIZES = ("short", "medium", "long")
COMPLETE = ("match_ids_into", "find_all_into", "batch_match_ids", "batch_find_all")


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def rows(p):
    with p.open() as f:
        yield from csv.DictReader(f, delimiter="\t")


def dump(name, values):
    with (D / name).open("w") as out:
        wr = csv.DictWriter(out, fieldnames=list(values[0]), delimiter="\t", lineterminator="\n")
        wr.writeheader()
        for row in values:
            wr.writerow({k: f"{v:.6f}" if isinstance(v, float) else v for k, v in row.items()})


def ident(cell):
    _, fixture, api = cell.split("/")
    source, size, dictionary = fixture.split("-", 2)
    return source, size, dictionary, api


def size_key(s, width):
    src, _, shape = s.split("-", 2)
    return "-".join((src, width, shape))


def substitute(cell, width):
    source, _, shape, api = ident(cell)
    return f"external/{source}-{width}-{shape}/{api}"


def routes():
    d = O / "diagnosis/notes/final-activation.txt"
    assert digest(d) == "96f1d51c49ce08c880a31e09714a9daefb30427456c73a20ca358553f741f968"
    data = [line.split() for line in d.read_text().splitlines()[1:]]
    label = {r[0] for r in data if r[1:3] == ["stable", "leads"]}
    prefix = {r[0] for r in data if r[1] == "stable" and r[2].startswith("prefix-")}
    # For an empty impact table the length gate is bypassed. Check all tables are nonempty.
    assert prefix == {r["dictionary"] for r in rows(T / "impact/dicts.tsv") if int(r["impact"]) > 0}
    assert len(label) == 18 and len(prefix) == 15 and not (label & prefix)
    docs = defaultdict(dict)
    coverage = T / "coverage/documents.tsv"
    assert digest(coverage) == "d18d095a806dfbd1a032dfa00f23778c2694640a08d934d6bcdd33e6c37c6a69"
    for r in rows(coverage):
        if r["panel"] != "probe" or "-" not in r["dataset"]:
            continue
        fixture = r["dataset"]
        key = size_key(fixture, "medium")
        if key not in label and key not in prefix:
            continue
        width = r["size"]
        assert size_key(key, width) == fixture
        observed = int(r["bytes"]) >= (4096 if key in label else 128)
        assert observed == (width in GROUPS["labels" if key in label else "prefix"][1])
        if observed and key in prefix:
            assert r["input_nonascii"] == "1" and r["nonascii_fold_vbmi64_status"] == "no_key"
        ix = int(r["doc"])
        assert ix not in docs[fixture]
        docs[fixture][ix] = r["doc_sha256"]
    return {"labels": label, "prefix": prefix}, docs


def weights():
    p = O / "fifteenth/costs/weights.tsv"
    assert digest(p) == "3f1b221dc0c0dac426f078c36d5fa81f5ae2262b98f4db889b55e138bd7b8a07"
    w = {r["cell"]: r for r in rows(p)}
    assert len(w) == 3096 and all(int(r["draws"]) >= 2 for r in w.values())
    denom = {}
    for mode in MODES:
        subset = [r for k, r in w.items() if k.rsplit("/", 1)[1] in COMPLETE
                  and ("/batch_" in k) == (mode == "batch")]
        assert len(subset) == 774
        denom[mode] = math.fsum(float(r["ns"]) for r in subset)
    return w, denom


def measure(folder, panel, worker, layout, w):
    """Read the original panel A/A and A/B. Verify their common native_pair schedule."""
    index = {k: h for h, k in (s.split() for s in (folder / "checksums.sha256").read_text().splitlines())}
    plan = folder / "plans" / (panel + ".txt")
    frozen = plan.read_text().splitlines()
    assert digest(plan) == index["plans/" + plan.name]
    assert len(set(frozen)) == len(frozen)
    controls = {}
    result = {}
    for side in ("aa", worker):
        file = folder / "runs" / f"{panel}-{side}.tsv"
        assert file.with_suffix(".done").is_file()
        assert digest(file) == index["runs/" + file.name]
        digests = [ln.split() for ln in file.with_suffix(".digests").read_text().splitlines()]
        right = "views11" if side == "aa" else worker
        for (sha, name), key in zip(digests[:2], ("views11", right), strict=True):
            assert name.endswith("/profile-on-" + key) and layout[key]["binary_sha256"] == sha
        assert len(digests) == 3 and digests[-1][0] == digest(plan)
        clocks = {}
        data = n.read(file, plan=controls, clocks=clocks)
        assert list(data) == frozen
        expected = [(p, 4*p + b, ("0110", "1001")[(p+b) % 2]) for p in range(2) for b in range(4)]
        schedule, signatures = controls["schedule"]
        assert tuple(expected) == schedule
        for key, size, proof in signatures:
            assert not size and w[key]["panel"] == panel
            assert proof == tuple(w[key][x] for x in ("cpu", "units", "proof"))
        label = f"{w[frozen[0]]['cpu']} {panel} {side} on-views11 on-{right} 3 4 2"
        assert label in (folder / "results/labels").read_text().splitlines()
        result[side] = data, clocks
    return result


def metrics(pairs):
    return {c+rep: 100 * math.expm1(v)
            for c, logs in zip(CLOCKS, zip(*pairs), strict=True)
            for rep, v in zip(("", "0", "1"), (statistics.median(logs), *logs), strict=True)}


def sample(w, role, mode, worker, cells, layout):
    panel = GROUPS[role][0] + ("-batch" if mode == "batch" else "")
    original = measure(T / FOLDERS[worker], panel, worker, layout, w)
    aa, _ = original["aa"]
    ab, clocks = original[worker]
    noise = n.drift(aa)
    out = {}
    for k in cells:
        rate = metrics(ab[k])
        rate.update({"aa_"+name: v for name, v in metrics(aa[k]).items()})
        out[k] = dict(worker=worker, role=role, mode=mode, cell=k, ns=float(w[k]["ns"]),
                      units=int(w[k]["units"]), **rate,
                      aa_p90_cpu=100*math.expm1(noise[0]), aa_p90_wall=100*math.expm1(noise[1]),
                      both=n.direction(ab[k], noise),
                      cpu_lower=int(all(a < -noise[0] for a, _ in ab[k])),
                      cpu_higher=int(all(a > noise[0] for a, _ in ab[k])),
                      disagreement=math.exp(abs(statistics.median(g for _, _, g in clocks[k]))))
    return out


def summarize(role, mode, worker, group, cells, observed, denom, docs, layout):
    main = observed[worker]
    mass = math.fsum(main[k]["ns"] for k in cells)

    def avg(f):
        return math.fsum(main[k]["ns"] * f(k) for k in cells) / mass

    fixtures = {k.split("/")[1] for k in cells}
    distinct = {d for fixture in fixtures for d in docs[fixture].values()}
    base = dict(role=role, mode=mode, worker=worker, group=group, cells=len(cells), inputs=len(distinct),
                mass_pct=100 * mass / denom, max_cell_pct=100 * max(main[k]["ns"] for k in cells) / mass)
    real = dict(base)
    real.update(split_branches=int(layout[worker]["split_jne"]) + int(layout[worker]["split_jmp"]),
                visit_mod64=layout[worker]["visit_mod64"],
                cpu_lower=sum(main[k]["cpu_lower"] for k in cells),
                cpu_higher=sum(main[k]["cpu_higher"] for k in cells),
                both_lower=sum(main[k]["both"] < 0 for k in cells),
                both_higher=sum(main[k]["both"] > 0 for k in cells),
                discord_p90=sorted(main[k]["disagreement"] for k in cells)[math.ceil(0.9*len(cells))-1])
    scenarios = []
    # Evaluate the complete control set. No per-cell choice of a favorable control.
    controls = {width: (worker, width) for width in SIZES if width not in GROUPS[role][1]}
    if mode == "single" and worker not in CHALLENGES:
        controls.update({other: (other, None) for other in CHALLENGES})
    for clock in CLOCKS:
        real["g_"+clock] = 100 * math.expm1(statistics.mean(math.log1p(main[k][clock]/100) for k in cells))
        real["pass_"+clock] = avg(lambda k: main[k]["units"] * main[k][clock]) / avg(lambda k: main[k]["units"])
        for suffix in ("", "0", "1"):
            name = clock+suffix
            real[name] = avg(lambda k: main[k][name])
            real["aa_"+name] = avg(lambda k: main[k]["aa_"+name])
        real[clock+"_pp"] = real[clock] * mass / denom
        real["aa_p90_"+clock] = main[cells[0]]["aa_p90_"+clock]
        for label, (other, width) in controls.items():
            ref = observed[other]
            def control(k):
                return substitute(k, width) if width else k
            assert all(ident(k)[3] == ident(control(k))[3] for k in cells)
            r = dict(base, clock=clock, scenario=label, distinct_refs=len(set(map(control, cells))))
            for suffix in ("", "0", "1"):
                name = clock + suffix
                r["raw"+suffix] = real[name]
                r["ref"+suffix] = avg(lambda k: ref[control(k)][name])
                r["gap"+suffix] = r["raw"+suffix] - r["ref"+suffix]
                r["aa_gap"+suffix] = real["aa_"+name] - avg(lambda k: ref[control(k)]["aa_"+name])
            r["gap_pp"] = r["gap"] * mass / denom
            scenarios.append(r)
    return real, scenarios


def main():
    if not __debug__:
        raise SystemExit("validation requires normal Python mode")
    candidates, docs = routes()
    w, denom = weights()
    p = T / "impact-results/layout.tsv"
    assert digest(p) == "81fb7a453de01ee087aeee53a9a01e7545573e3b8d9e4409fe534e4eb6c8f90a"
    layout = {r["worker"]: r for r in rows(p)}
    raw, checks, details = [], [], []
    plans = defaultdict(set)
    for role, (panel, exposure, workers) in GROUPS.items():
        for mode in MODES:
            cohort = sorted(k for k, r in w.items()
                            if r["panel"] == panel + ("-batch" if mode == "batch" else "")
                            and ident(k)[-1] in COMPLETE
                            and size_key(k.split("/")[1], "medium") in candidates[role])
            targets = [k for k in cohort if ident(k)[1] in exposure]
            assert len(cohort) == 6 * len(candidates[role])
            assert len(targets) == (36 if role == "labels" else 60)
            assert all(set(docs[k.split("/")[1]]) == set(range(int(w[k]["units"]))) for k in cohort)
            plans[mode].update(targets)
            groups = {"all": targets}
            for source in sorted({ident(k)[0] for k in targets}):
                groups[source] = [k for k in targets if ident(k)[0] == source]
                groups["omit-"+source] = [k for k in targets if ident(k)[0] != source]
            for width in exposure:
                groups[width] = [k for k in targets if ident(k)[1] == width]
            for api in sorted({ident(k)[3] for k in targets}):
                groups[api] = [k for k in targets if ident(k)[3] == api]
            observed = {worker: sample(w, role, mode, worker, cohort, layout)
                        for worker in workers + (CHALLENGES if mode == "single" else ())}
            for worker, cells in observed.items():
                details.extend(cells.values())
                for group, selected in groups.items():
                    r, s = summarize(role, mode, worker, group, selected, observed, denom[mode], docs, layout)
                    raw.append(r)
                    checks.extend(s)
    dump("raw.tsv", raw)
    dump("contrasts.tsv", checks)
    dump("cells.tsv", details)
    for mode, cells in plans.items():
        assert len(cells) == 96
        # Fixed pseudorandom order. Same task sequence across all diagnostic runs.
        order = sorted(cells, key=lambda x: hashlib.sha256(x.encode()).digest())
        (D / f"plan-{mode}.txt").write_text("\n".join(order)+"\n")
    print("mode worker group n inputs cpu pair0 pair1 wall AA share% pp cpu_controls gaps")
    for r in raw:
        if r["group"] != "all":
            continue
        values = [x for x in checks if x["clock"] == "cpu"
                  and all(r[k] == x[k] for k in ("worker", "role", "mode", "group"))]
        print(*(r[k] for k in ("mode", "worker", "role", "cells", "inputs")),
              *(f"{r[k]:+.2f}" for k in ("cpu","cpu0","cpu1","wall","aa_cpu","mass_pct","cpu_pp")),
              *(f"{x['scenario']}={x['ref']:+.2f}({x['gap']:+.2f})" for x in values))


if __name__ == "__main__":
    main()
