"""Summarize completed tenth broad/AVX runs by length, contract and family."""
from collections import defaultdict
from pathlib import Path
from statistics import mean, median
import math
import sys

sys.path.insert(0, "/workspace/Matcher/scripts/perf")
import native_report as n

ROOT = Path("/workspace/scratch/ongoing/tenth")
OUT = Path(__file__).resolve().parent
STAGES = (("broad", "ends10", "joint9"), ("avx", "avxends10", "avxbase10"))
LENGTHS = {"short", "medium", "long"}


def family(panel: str) -> str:
    if panel.startswith("natural-"):
        return "natural"
    if panel.startswith("novel-"):
        return "novel"
    if panel.startswith("language-"):
        return "language"
    if panel.startswith("held-"):
        return "held"
    if panel.startswith(("fresh-", "confirm-", "hold-")):
        return "mixed-western"
    if panel.startswith("context-"):
        return "context"
    if panel.startswith("core-"):
        return "core"
    if panel.startswith("shift-"):
        return "shift"
    if panel.startswith("unseen"):
        return "unseen"
    if panel.startswith("real-"):
        return "real"
    if panel.startswith("vector-"):
        return "vector"
    if panel.startswith("outside-"):
        return "outside"
    return panel


def case_tags(cell: str):
    suite, case, api = cell.split("/", 2)
    case = case.partition("@")[0]
    toks = case.split("-")
    found = [token for token in toks if token in LENGTHS]
    length = "+".join(found) if found else "untyped"
    contract = "batch" if api.partition("@")[0].startswith("batch_") else "single"
    return suite, case, api, length, contract


def aggregate(rows):
    samples = {f"{panel}::{cell}": pairs for panel, cell, pairs, _ in rows}
    fixtures = defaultdict(list)
    for cell, pairs in samples.items():
        fixtures[cell.rsplit("/", 1)[0]].append(tuple(map(median, zip(*pairs))))
    means = [tuple(map(mean, zip(*values))) for values in fixtures.values()]
    cpu, wall = (math.expm1(mean(column)) for column in zip(*means))
    lows = highs = 0
    for _, _, pairs, noise in rows:
        d = n.direction(pairs, noise)
        lows += d < 0
        highs += d > 0
    return len(fixtures), len(rows), cpu, wall, lows, highs


def main():
    per_panel = []
    length_groups = defaultdict(list)
    family_groups = defaultdict(list)
    available = {}
    for stage, variant, control_name in STAGES:
        root = ROOT / stage
        runs = root / "runs"
        panels = sorted(
            p.name[:-(len(variant) + 6)]
            for p in runs.glob(f"*-{variant}.done")
            if (runs / f"{p.name[:-(len(variant) + 6)]}-aa.tsv").is_file()
            and (runs / f"{p.name[:-(len(variant) + 6)]}-{variant}.tsv").is_file()
        )
        available[stage] = panels
        for panel in panels:
            schedule = {}
            control = n.read(runs / f"{panel}-aa.tsv", plan=schedule)
            sample = n.read(runs / f"{panel}-{variant}.tsv", plan=schedule)
            if set(control) != set(sample):
                raise ValueError(f"{stage} {panel}: AA/candidate cells differ")
            noise = n.drift(control)
            rows = []
            for cell, pairs in sample.items():
                suite, case, api, length, contract = case_tags(cell)
                row = (panel, cell, pairs, noise)
                rows.append(row)
                length_groups[stage, length, contract].append(row)
                family_groups[stage, family(panel), contract].append(row)
            for contract in ("single", "batch"):
                chosen = [row for row in rows if case_tags(row[1])[-1] == contract]
                if chosen:
                    per_panel.append((stage, control_name, panel, contract, *aggregate(chosen)))

    with (OUT / "length-contract.tsv").open("w") as stream:
        stream.write("stage\tlength\tcontract\tfixtures\tcells\tcpu_delta\twall_delta\tnoise_down\tnoise_up\n")
        for key, rows in sorted(length_groups.items()):
            fixtures, cells, cpu, wall, low, high = aggregate(rows)
            stream.write(f"{key[0]}\t{key[1]}\t{key[2]}\t{fixtures}\t{cells}\t{cpu:+.2%}\t{wall:+.2%}\t{low}\t{high}\n")
    with (OUT / "dataset-families.tsv").open("w") as stream:
        stream.write("stage\tfamily\tcontract\tfixtures\tcells\tcpu_delta\twall_delta\tnoise_down\tnoise_up\n")
        for key, rows in sorted(family_groups.items()):
            fixtures, cells, cpu, wall, low, high = aggregate(rows)
            stream.write(f"{key[0]}\t{key[1]}\t{key[2]}\t{fixtures}\t{cells}\t{cpu:+.2%}\t{wall:+.2%}\t{low}\t{high}\n")
    with (OUT / "panel-contract.tsv").open("w") as stream:
        stream.write("stage\tbaseline\tpanel\tcontract\tfixtures\tcells\tcpu_delta\twall_delta\tnoise_down\tnoise_up\n")
        for row in per_panel:
            stage, baseline, panel, contract, fixtures, cells, cpu, wall, low, high = row
            stream.write(f"{stage}\t{baseline}\t{panel}\t{contract}\t{fixtures}\t{cells}\t{cpu:+.2%}\t{wall:+.2%}\t{low}\t{high}\n")
    with (OUT / "run-inventory.txt").open("w") as stream:
        for stage, variant, baseline in STAGES:
            stream.write(f"{stage}: {len(available[stage])} paired panels; candidate={variant}; control={baseline}\n")
            stream.write("  " + " ".join(available[stage]) + "\n")


if __name__ == "__main__":
    main()
