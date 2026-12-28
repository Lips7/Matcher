"""Post hoc sensitivity to scheduling gaps in the archived ABBA/BAAB samples."""
import csv
import math
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path("scripts/perf").resolve()))
import native_report as native
root = Path(__file__).parent
if "--first" in sys.argv:
    root = root / "first"


def screen(path):
    original = native.read(path)
    blocks = defaultdict(list)
    with path.open() as f:
        for row in csv.DictReader(f, delimiter="\t"):
            blocks[row["cell"], row["pair"], row["block"]].append(row)
    kept = defaultdict(lambda: defaultdict(list))
    ok = 0
    for (cell, pair, _), rows in blocks.items():
        if any(int(r["wall_ns"]) > 1.15 * int(r["cpu_ns"]) for r in rows):
            continue
        cost = []
        for clock in ("cpu_ns", "wall_ns"):
            sides = [0, 0]
            for r in rows:
                sides[int(r["side"])] += int(r[clock])
            cost.append(math.log(sides[1] / sides[0]))
        kept[cell][pair].append(cost)
        ok += 1
    screened = {}
    for cell, pairs in kept.items():
        if len(pairs) == len(original[cell]) and min(map(len, pairs.values())) >= 2:
            screened[cell] = [tuple(map(st.median, zip(*blocks))) for blocks in pairs.values()]
    print(ok, len(blocks), len(screened), end=" ")
    if not screened:
        print("no complete pairs")
        return
    for data in ({k:original[k] for k in screened}, screened):
        _, _, cpu, wall, *_ = native.summarize(data, (0, 0))
        print(f"{cpu:+.2%}", f"{wall:+.2%}", end=" ")
    print()


print("Panel  side  kept_blocks  blocks  kept_cells  same_cells_CPU  wall  screened_CPU  wall")
for name in ("full", "external", "single", "mixedtails", "sizes", "serial-batch",
             "warmed", "external-warmed", "repeat", "external-repeat", "external-short", "new-repeat"):
    if name == "new-repeat" and "--first" in sys.argv:
        continue
    for side in ("aa", "ab"):
        print(name, side, end=" ")
        screen(root / "measurements" / f"{name}-{side}.tsv")
