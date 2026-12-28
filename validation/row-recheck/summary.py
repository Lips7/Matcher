"""Compact cross-panel robustness summary."""

from collections import defaultdict
from math import expm1
from statistics import mean, median

from results import H, load


def pc(v):
    return f"{expm1(v) * 100:+.2f}"


scores = defaultdict(list)
for width in ["native", "avx2"]:
    for path in sorted((H / "runs").glob(f"rr-*-select-{width}.tsv")):
        for row in load(path):
            cell, cpu, wall, quiet, loss, a, b = row
            api = cell.split("/")[2].split("@")[0].removeprefix("batch_")
            dataset = "UD" if "reeval" in path.name else path.name.split("-")[2]
            for category in [dataset, "all"]:
                for kind in [api, "all"]:
                    scores[width, category, kind].append((cpu, wall, quiet))
print(
    "backend",
    "panel",
    "api",
    "cells",
    "CPU",
    "wall",
    "medianCPU",
    "wins",
    "losses",
    "quietCells",
    "quietCPU",
    "sameCellCPU",
    sep="\t",
)
for k, v in sorted(scores.items()):
    a, b, c = zip(*v)
    good = [i for i, t in enumerate(c) if t is not None]
    print(
        *k,
        len(a),
        pc(mean(a)),
        pc(mean(b)),
        pc(median(a)),
        sum(expm1(t) < -0.05 for t in a),
        sum(expm1(t) > 0.05 for t in a),
        len(good),
        pc(mean(c[i] for i in good)),
        pc(mean(a[i] for i in good)),
        sep="\t",
    )
