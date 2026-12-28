"""Read archived worker samples, verify row layouts, and compare like contracts."""

import csv
from collections import defaultdict
from math import expm1, log
from pathlib import Path
from statistics import mean, median

H = Path(__file__).resolve().parent.parent
S = H.parent
arch = S / "architecture/archive/validation"
batch = S / "batchlab/archive/validation"
flow = S / "flow/archive/validation"


def read(path, npairs=1):
    samples = defaultdict(list)
    meta = {}
    with path.open() as src:
        for r in csv.DictReader(src, delimiter="\t"):
            cell = r["cell"]
            sign = (r["proof"], r["units_per_pass"], r["cpu"])
            assert meta.setdefault(cell, sign) == sign and int(r["units_per_pass"]) > 0
            samples[cell, int(r["block"])].append(r)
    assert len({v[2] for v in meta.values()}) == 1
    assert len(samples) % len(meta) == 0
    nb = len(samples) // len(meta)
    assert nb % npairs == 0
    perpair = nb // npairs
    schedule = {}
    values = {}
    for c in meta:
        pairs = []
        for pair in range(npairs):
            blocks = []
            for k in range(perpair):
                rows = samples[c, pair * perpair + k]
                assert [int(r["slot"]) for r in rows] == list(range(4))
                order = "".join(r["side"] for r in rows)
                assert (
                    order in ("0110", "1001")
                    and schedule.setdefault((pair, k), order) == order
                )
                assert (
                    len({r["passes"] for r in rows}) == 1 and int(rows[0]["passes"]) > 0
                )
                assert all(int(r.get("pair", pair)) == pair for r in rows)
                costs = []
                for clock in ("cpu_ns", "wall_ns"):
                    assert all(int(r[clock]) > 0 for r in rows)
                    t = [
                        sum(int(r[clock]) for r in rows if int(r["side"]) == s)
                        for s in (0, 1)
                    ]
                    costs.append(log(t[1] / t[0]))
                blocks.append(costs)
            pairs.append(tuple(map(median, zip(*blocks))))
        values[c] = tuple(map(median, zip(*pairs)))
    return values, {key: (meta[key], tuple(schedule.items())) for key in meta}


def summarize(run, group, values):
    if not values:
        return
    a, b = zip(*values)
    pc = lambda z: f"{100 * expm1(z):+.2f}"
    print(
        run,
        group,
        len(a),
        pc(mean(a)),
        pc(mean(b)),
        pc(median(a)),
        sum(v < log(0.95) for v in a),
        sum(v > log(1.05) for v in a),
        pc(min(a)),
        pc(max(a)),
        sep="\t",
    )


def groups(run, d, filtering=lambda c: True):
    part = defaultdict(list)
    for c, value in d.items():
        if filtering(c):
            part[c.split("/")[2].split("@")[0]].append(value)
    for key, values in sorted(part.items()):
        summarize(run, key, values)


print(
    "run",
    "api_or_partition",
    "cells",
    "cpu_geo_pct",
    "wall_geo_pct",
    "cpu_med_pct",
    "cpu_lt_minus5",
    "cpu_gt_plus5",
    "cpu_min",
    "cpu_max",
    sep="\t",
)
for name in ["unify", "base"]:
    d, _ = read(arch / f"native/idsets-{name}-idflow.tsv")
    for label in ["bank-normalize", "han-fold", "all"]:
        summarize(
            "idsets-" + name,
            label,
            [v for c, v in d.items() if label == "all" or label in c],
        )
for trial in ["duo", "race", "probe"]:
    d, _ = read(flow / f"single-log/{trial}.tsv")
    for cohort in ["corpus-dev", "varied"]:
        groups(
            trial + "-" + cohort, d, lambda c, cohort=cohort: c.startswith(cohort + "/")
        )
for trial in ["fresh-settle-ab", "fresh-identity-ab", "fresh-bulk-ab", "fresh-guarded"]:
    d, _ = read(flow / f"runs/{trial}.tsv", 3 if trial == "fresh-settle-ab" else 2)
    for cohort in ["short", "medium", "long"]:
        summarize(
            trial,
            cohort + "-norm",
            [
                v
                for c, v in d.items()
                if "-" + cohort + "-norm/" in c and "/batch_" not in c
            ],
        )
for name in ["independent", "risk", "small"]:
    d, _ = read(batch / f"experiments/filter/{name}-v7.tsv", 2)
    groups(name + "-v7", d)
    for suffix in ["natural", "early", "dense", "english"]:
        groups(name + "-v7-" + suffix, d, lambda c, suffix=suffix: suffix in c)

combined = {}
control = {}
for name in ["fresh", "confirm"]:
    runs = []
    for mode in ["rows", "batch"]:
        d, meta = read(H / f"runs/{name}-chunks-{mode}-joined.tsv", 2)
        key = lambda c: c.replace("@rows,rows", "@rows,batch")
        runs.append({key(c): m for c, m in meta.items()})
        (combined if mode == "batch" else control).update(
            {key(c): v for c, v in d.items()}
        )
    assert runs[0] == runs[1]
for name, d in [("pilot", combined), ("control", control)]:
    for cohort in [
        "short",
        "medium",
        "long",
        "medium-infrequent",
        "medium-frequent",
        "medium-midrank",
    ]:
        groups(name + "-" + cohort, d, lambda c, cohort=cohort: "-" + cohort in c)
for family, trial in [("fold", "n1"), ("reeval", "byrow"), ("notify", "one")]:
    samples = {}
    for panel in ["fresh", "confirm"]:
        aa, ma = read(H / f"runs/{panel}-{family}-aa.tsv", 2)
        ab, mb = read(H / f"runs/{panel}-{family}-{trial}.tsv", 2)
        assert ma == mb
        assert set(samples).isdisjoint(ab)
        samples.update(ab)
        for label, d in [("aa", aa), (trial, ab)]:
            for mode in [False, True]:
                values = [v for c, v in d.items() if ("/batch_" in c) == mode]
                summarize(
                    label + "-" + panel + "-" + family,
                    "batch" if mode else "single",
                    values,
                )
    groups(trial + "-all", samples)
    for cohort in ["short", "medium", "long"]:
        groups(
            trial + "-" + cohort, samples, lambda c, cohort=cohort: "-" + cohort in c
        )
        for mode in [False, True]:
            values = [
                v
                for c, v in samples.items()
                if ("/batch_" in c) == mode and "-" + cohort in c
            ]
            summarize(trial + "-" + cohort, "batch" if mode else "single", values)
    if family == "notify":
        for part in ["logic", "mixed", "mixed-small"]:
            for cohort in ["short", "medium", "long"]:
                for mode in [False, True]:
                    values = [
                        v
                        for c, v in samples.items()
                        if ("/batch_" in c) == mode
                        and "-" + cohort + "-" + part + "/" in c
                    ]
                    summarize(
                        trial + "-" + cohort + "-" + part,
                        "batch" if mode else "single",
                        values,
                    )
    if family == "fold":
        for lang in ["de", "en", "es", "fr", "it", "nl"]:
            for mode in [False, True]:
                values = [
                    v
                    for c, v in samples.items()
                    if ("/batch_" in c) == mode and "/" + lang + "-" in c
                ]
                summarize(trial + "-" + lang, "batch" if mode else "single", values)

aa, ma = read(H / "runs/norms-fold-aa.tsv", 2)
ab, mb = read(H / "runs/norms-fold-n1.tsv", 2)
assert ma == mb
for name, d in [("n1-built-in-aa", aa), ("n1-built-in", ab)]:
    for mode in [False, True]:
        values = [v for c, v in d.items() if ("/batch_" in c) == mode]
        summarize(name, "batch" if mode else "single", values)
aa, ma = read(H / "runs/regular-batch-aa.tsv", 2)
ab, mb = read(H / "runs/regular-batch-byrow.tsv", 2)
assert ma == mb
for name, d in [("byrow-built-in-aa", aa), ("byrow-built-in", ab)]:
    for suite in sorted({c.split("/")[0] for c in d}):
        values = [v for c, v in d.items() if c.startswith(suite + "/")]
        summarize(name, suite, values)
