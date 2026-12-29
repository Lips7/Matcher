"""Summarize raw samples and show sensitivity to delayed process blocks.

Use the same pair medians, equal fixture weights and drift screen as the
main archive. Keep all samples in primary estimates. The second estimate
uses only blocks with all four wall/CPU ratios <= 1.15, requiring two
surviving blocks per pair. Both columns for that sensitivity analysis
refer to the same surviving cells.
"""

from collections import defaultdict
from pathlib import Path
from math import log
from statistics import median
import csv, sys

root = Path(__file__).resolve().parent
from paths import checkout

sys.path.insert(0, str(checkout / "scripts/perf"))
import native_report as n


def filtered(path):
    blocks = defaultdict(list)
    for r in csv.DictReader(path.open(), delimiter="\t"):
        blocks[r["cell"], r["pair"], r["block"]].append(
            (int(r["side"]), int(r["cpu_ns"]), int(r["wall_ns"]))
        )
    pairs = defaultdict(lambda: defaultdict(list))
    for (cell, pair, block), samples in blocks.items():
        totals = [0, 0]
        rows = pairs[cell][pair]
        if all(w <= 1.15 * c for _, c, w in samples):
            for i, c, _ in samples:
                totals[i] += c
            rows.append(log(totals[1] / totals[0]))
    return {
        k: median(median(pair) for pair in allpairs.values())
        for k, allpairs in pairs.items()
        if all(len(pair) >= 2 for pair in allpairs.values())
    }


def group(tag):
    panels = defaultdict(list)
    spans = {}
    if tag in ("shortcut", "adjacent"):
        for path in (root / "spans").glob("*.tsv"):
            for row in csv.DictReader(path.open(), delimiter="\t"):
                key = "/".join(row[x] for x in ("suite", "case", "api"))
                spans[key] = (
                    int(row["mapped"]),
                    int(row["same_copied"])
                    + int(row["same_edit"])
                    + (int(row["next_span"]) if tag == "adjacent" else 0),
                )
    for p in sorted(root.glob(f"{tag}-*.tsv")):
        name = p.stem.removeprefix(tag + "-")
        if name.endswith("-summary"):
            continue
        panel, _, kind = name.partition("-")
        schedule = {}
        aa = n.read(root / f"aa-{name}.tsv", plan=schedule)
        nr = n.drift(aa)
        ab = n.read(p, plan=schedule)
        assert list(ab) == (root / f"{name}.txt").read_text().splitlines()
        restricted = filtered(p)
        for cell, prs in ab.items():
            suite, case, api = cell.split("/")
            row = (cell, prs, nr, restricted.get(cell))
            if spans:
                mapped, same = spans[cell]
                if kind in ("long", "batch") and panel in ("ud1", "ud2", "hold"):
                    usage = "can skip" if same else "no skip"
                    panels[f"UD {kind} {usage}"].append(row)
                if kind == "long" and panel in ("ordinary", "variety"):
                    usage = "can skip" if same else "no skip"
                    panels[f"{panel} {kind} {usage}"].append(row)
                if panel in ("builtins", "matrix"):
                    panels[panel].append(row)
                    if panel != suite:
                        panels[f"{panel} {suite}"].append(row)
                    usage = "can skip" if same else "no skip"
                    panels[f"{panel} {usage}"].append(row)
                    continue
            lang, length, family = case.split("-", 2)
            if panel in ("ordinary", "variety"):
                panels[f"{panel} {kind}"].append(row)
                panels[f"{panel} {kind} {family}"].append(row)
            else:
                panels[f"UD {kind}"].append(row)
                panels[f"UD {kind} {api}"].append(row)
                if kind in ("long", "rest", "witness"):
                    panels["UD all single"].append(row)
                    panels[f"UD {kind} {family}"].append(row)
                    panels[f"UD {length} single"].append(row)
                    if kind == "long":
                        panels[f"UD {kind} {lang}"].append(row)
                    if kind in ("rest", "witness"):
                        panels[f"UD {kind} {length}"].append(row)
    print(tag)
    print(
        "subset                       cells   CPU    wall    low high  kept before after"
    )
    for key, rows in sorted(panels.items()):
        costs = {key: prs for key, prs, _, _ in rows}
        assert len(costs) == len(rows)
        nfix, ncells, c, w, _, _ = n.summarize(costs, (0, 0))
        downs = sum(n.direction(prs, d) < 0 for _, prs, d, _ in rows)
        ups = sum(n.direction(prs, d) > 0 for _, prs, d, _ in rows)
        ok = {key: prs for key, prs, d, f in rows if f is not None}
        fmt = "-"
        if ok:
            before = n.summarize(ok, (0, 0))[2]
            after = n.summarize(
                {key: [(f, 0)] for key, prs, d, f in rows if f is not None}, (0, 0)
            )[2]
            fmt = f"{before:+7.2%} {after:+7.2%}"
        print(
            f"{key:28} {ncells:4} {c:+7.2%} {w:+7.2%} {downs:4} {ups:4} {len(ok):4} {fmt}"
        )


if __name__ == "__main__":
    for label in sys.argv[1:] or ["v1", "v2", "shortcut", "adjacent"]:
        group(label)
