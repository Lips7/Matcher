"""Reweight individual cells to test sensitivity to the tails of the distribution."""
import math
import statistics as st
import sys
from pathlib import Path

sys.path.insert(0, str(Path("scripts/perf").resolve()))
import native_report as native

root = Path(__file__).parent


def summary(cells):
    result = []
    for i in (0, 1):
        values = sorted(st.median(row[i] for row in pairs) for pairs in cells.values())
        skip = len(values) // 10
        for x in (st.median(values), st.mean(values[skip:len(values) - skip])):
            result.append(f"{math.expm1(x):+.2%}")
    return result


print("Panel  comparison  cells  CPU_median  CPU_trimmed  wall_median  wall_trimmed")
for name in ["full", "external", "single", "mixedtails", "external-short"]:
    for side in ("aa", "ab"):
        cells = native.read(root / "measurements" / f"{name}-{side}.tsv")
        print(name, side.upper(), len(cells), *summary(cells))

print("Alternative against candidate  cells  CPU  wall")
for alt in ["inline", "boolean", "dispatch", "adaptive"]:
    for subset in ("external-short", "external", "extra"):
        stem = (f"{subset}-{alt}" if subset != "extra"
                else "boolean-risks" if alt == "boolean" else f"{alt}-coverage")
        path = root / "experiments" / "combined" / f"{stem}.tsv"
        cells = native.read(path)
        for api in ("all", "is_match", "find_any", "find", "match_ids", "find_all"):
            group = {k:v for k,v in cells.items()
                     if api == "all" or k.partition("@")[0].endswith("/batch_" + api)}
            if group:
                _, count, cpu, wall, _, _ = native.summarize(group, (0, 0))
                print(stem, api, count, f"{cpu:+.2%}", f"{wall:+.2%}")

print("Width diagnostic against base  cells  CPU  wall  lower  higher")
plan = {}
path = root / "experiments" / "combined"
drift = native.drift(native.read(path / "width-aa.tsv", plan=plan))
for label in ("ab", "new", "bounded"):
    cells = native.read(path / f"width-{label}.tsv", plan=plan)
    assert list(cells) == (path / "width.txt").read_text().splitlines()
    for size in ("all","short","wide"):
        for tails in ("all", "1", "2", "3"):
            group = {}
            for k,v in cells.items():
                _, _, tail, width = k.split("/")[1].split("-")
                category = "wide" if int(width) > 64 else "short"
                if size in ("all", category) and tails in ("all", tail):
                    group[k] = v
            _, count, cpu, wall, low, high = native.summarize(group, drift)
            print(label, size, tails, count, f"{cpu:+.2%}", f"{wall:+.2%}", low, high)

print("Panel  omission  cells  CPU  wall")
for panel, omission, keep in [
    ("full", "both_varied_suites", lambda key: not key.startswith("varied")),
    ("external", "batch_match_ids", lambda key: not key.endswith("/batch_match_ids")),
]:
    cells = native.read(root / "measurements" / f"{panel}-ab.tsv")
    group = {k:v for k,v in cells.items() if keep(k)}
    _, count, cpu, wall, _, _ = native.summarize(group, (0, 0))
    print(panel, omission, count, f"{cpu:+.2%}", f"{wall:+.2%}")
