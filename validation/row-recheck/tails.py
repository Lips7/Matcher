"""Recheck every guarded cell above a 10 percent CPU-time increase."""

import os
import subprocess
from collections import defaultdict
from math import log

from results import H, R, load, pc

for width in ["native", "avx2"]:
    all_cases = {}
    selection = defaultdict(list)
    for path in sorted((H / "runs").glob(f"rr-*-select-{width}.tsv")):
        dataset = path.name.split("-")[1]
        for row in load(path):
            cell, cpu, *_ = row
            assert cell not in all_cases
            all_cases[cell] = row
            if cpu > log(1.1):
                selection[dataset].append(cell)
    assert len(all_cases) == 800
    for dataset, cells in selection.items():
        label = f"{dataset}-rr-tails-{width}"
        plan = H / "plans" / f"{label}.txt"
        run = H / "runs" / f"check-{label}.tsv"
        if "RECORD" in os.environ:
            plan.write_text("\n".join(cells) + "\n")
            tool = R / "run" if dataset == "rr" else H / "run"
            base = "horizon-plain" if width == "native" else "horizon-rr-base-avx2"
            subprocess.run(
                [
                    tool,
                    "2",
                    label,
                    "check-" + label,
                    base,
                    f"horizon-rr-pick-{width}",
                    "8",
                    "4",
                    "2",
                ],
                check=True,
                stdout=os.sys.stderr,
            )
        assert plan.read_text().splitlines() == cells
        retry = list(load(run))
        assert [r[0] for r in retry] == cells
        for cell, cpu, wall, quiet, loss, ns0, ns1 in retry:
            _, original, _, _, oldloss, *_ = all_cases[cell]
            print(
                width,
                dataset,
                cell,
                pc(original),
                oldloss,
                pc(cpu),
                pc(wall),
                loss,
                round(ns0, 2),
                round(ns1, 2),
                sep="\t",
            )
