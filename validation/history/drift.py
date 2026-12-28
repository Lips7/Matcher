"""Scheduling sensitivity on focused retests only. Discard whole blocks."""

import csv
from collections import defaultdict
from math import expm1, log
from pathlib import Path
from statistics import mean, median

runs = Path(__file__).resolve().parent.parent / "runs"


def schedule_stats(path):
    samples = defaultdict(list)
    with path.open() as src:
        for r in csv.DictReader(src, delimiter="\t"):
            key = (r["cell"], int(r["pair"]), int(r["block"]))
            samples[key].append(r)
    for mode in ("single", "batch"):
        blocks = defaultdict(list)
        kept = defaultdict(list)
        for (cell, pair, block), rows in samples.items():
            if ("/batch_" in cell) != (mode == "batch"):
                continue
            assert len(rows) == 4 and len({r["passes"] for r in rows}) == 1
            costs = [
                sum(int(r["cpu_ns"]) for r in rows if int(r["side"]) == s)
                for s in (0, 1)
            ]
            value = log(costs[1] / costs[0])
            blocks[cell, pair].append(value)
            if all(int(r["wall_ns"]) <= int(r["cpu_ns"]) * 1.15 for r in rows):
                kept[cell, pair].append(value)
        if not blocks:
            continue
        cells = {c for c, i in blocks}
        common = {c for c in cells if all(len(kept[c, i]) >= 2 for i in (0, 1))}

        def percent(values, selected):
            if not selected:
                return "NA"
            value = mean(median(median(values[c, i]) for i in (0, 1)) for c in selected)
            return f"{100 * expm1(value):+.2f}"

        print(
            path.stem,
            mode,
            len(cells),
            len(common),
            sum(map(len, blocks.values())),
            sum(map(len, kept.values())),
            percent(blocks, cells),
            percent(blocks, common),
            percent(kept, common),
            sep="\t",
        )


print(
    "run",
    "kind",
    "cells",
    "keptCells",
    "blocks",
    "keptBlocks",
    "cpuAll",
    "cpuCommon",
    "cpuKept",
    sep="\t",
)
for panel in ("fresh", "confirm"):
    for kind, trial in [("fold", "n1"), ("reeval", "byrow"), ("notify", "one")]:
        for version in ("aa", trial):
            schedule_stats(runs / f"{panel}-{kind}-{version}.tsv")
