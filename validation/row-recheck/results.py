"""Paired block and split summaries for the row-level selector."""

import csv
import sys
from collections import defaultdict
from math import expm1, log
from pathlib import Path
from statistics import mean, median

R = Path(__file__).resolve().parent
H = R.parent


def load(file):
    rows = defaultdict(list)
    signature = {}
    for r in csv.DictReader(file.open(), delimiter="\t"):
        cell = r["cell"]
        assert r["cpu"] == "2" and int(r["units_per_pass"]) > 0
        assert signature.setdefault(cell, (r["proof"], r["units_per_pass"])) == (
            r["proof"],
            r["units_per_pass"],
        )
        rows[cell, int(r["pair"]), int(r["block"])].append(r)
    for cell in signature:
        sides = [[], []]
        time = [[], []]
        quiet = [[], []]
        ns = [[], []]
        for pair in (0, 1):
            for block in range(4):
                parts = rows[cell, pair, block + 4 * pair]
                assert [int(r["slot"]) for r in parts] == [0, 1, 2, 3]
                assert (
                    "".join(r["side"] for r in parts)
                    == ("0110", "1001")[(block + pair) % 2]
                )
                assert len({r["passes"] for r in parts}) == 1
                for r in parts:
                    ns[int(r["side"])].append(
                        int(r["cpu_ns"]) / int(r["units_per_pass"]) / int(r["passes"])
                    )
                for clock, dest in [("cpu_ns", sides), ("wall_ns", time)]:
                    a, b = [
                        sum(int(r[clock]) for r in parts if int(r["side"]) == s)
                        for s in (0, 1)
                    ]
                    dest[pair].append(log(b / a))
                if all(float(r["wall_ns"]) <= float(r["cpu_ns"]) * 1.15 for r in parts):
                    quiet[pair].append(sides[pair][-1])
        yield (
            cell,
            median(map(median, sides)),
            median(map(median, time)),
            median(map(median, quiet)) if min(map(len, quiet)) >= 2 else None,
            sum(x > 0 for row in sides for x in row),
            median(ns[0]),
            median(ns[1]),
        )


def pc(value):
    return f"{100 * expm1(value):+.2f}"


def analyze(path, detailed=False):
    label = path.stem[3:]
    parts = defaultdict(list)
    cases = defaultdict(dict)
    cols = ["is_match", "find_any", "find", "match_ids", "find_all"]
    for cell, cpu, wall, quiet, loss, a, b in load(path):
        _suite, case, query = cell.split("/")
        api = query.split("@")[0].removeprefix("batch_")
        cases[(case, query.split(":")[-1])][api] = cpu
        keys = ["all", api]
        if "reeval" in label:
            keys += case.split("-")[1:3]
            if case.endswith("-frequent"):
                keys += [case.split("-")[1] + "32"]
        if "rr-size" in label:
            keys += ["rows-" + query.split(":")[-1], "-".join(case.split("-")[1:])]
        if "rr-office" in label:
            keys += [case.rsplit("-", 1)[0], case.split("-")[-1]]
        if "rr-edge" in label:
            keys += [case.rsplit("-", 1)[0], case.split("-")[-1]]
        for key in keys:
            parts[key].append((cpu, wall, quiet))
        if detailed:
            print(
                label,
                cell,
                pc(cpu),
                pc(wall),
                pc(quiet) if quiet is not None else "-",
                loss,
                round(a, 2),
                round(b, 2),
                sep="\t",
            )
    if detailed:
        return
    for key, rows in parts.items():
        x, y, z = zip(*rows)
        q = [v for v in z if v is not None]
        print(
            label,
            key,
            len(x),
            pc(mean(x)),
            pc(mean(y)),
            pc(median(x)),
            sum(v < log(0.95) for v in x),
            sum(v > log(1.05) for v in x),
            pc(max(x)),
            len(q),
            pc(mean(q)) if q else "-",
            sep="\t",
        )
    if "--cases" in sys.argv:
        for key, row in sorted(cases.items()):
            print(
                label, key, *(pc(row[q]) if q in row else "-" for q in cols), sep="\t"
            )


if __name__ == "__main__":
    detailed = "--details" in sys.argv
    if detailed:
        print("panel\tcell\tCPU\twall\tquietCPU\tlosing_blocks\tbase_ns\ttrial_ns")
    else:
        print(
            "panel\tgroup\tcells\tCPU\twall\tmedian\twins\tlosses\tmax\tkept\tquietCPU"
        )
    for arg in sys.argv[1:]:
        if arg.startswith("--"):
            continue
        analyze(Path(arg), detailed)
