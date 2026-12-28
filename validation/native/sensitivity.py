"""Summarize CPU time, interference and breadth without discarding noisy rows."""
from collections import defaultdict
from statistics import geometric_mean, median
import sys

from analyze import a, b, folder, load_rows, validate


def delta(values):
    return f"{geometric_mean(values) - 1:+.2%}"


print("trial\tsuite\tn\tCPU\tmedian_CPU\twall_rate\twall>2xCPU\tsamples\tdisagree"
      "\tsubset_n\tsubset_CPU\tCPU_down_5\tCPU_up_5")
for name in sys.argv[1:] or ("main", "held"):
    rows = load_rows(folder / f"{name}.tsv")
    assert list(rows) == (folder / f"{name.split('-')[0]}.txt").read_text().splitlines()
    groups = defaultdict(list)
    for cell, samples in rows.items():
        suite, case, method = cell.split("/")
        assert a[cell]["proof"] == b[cell]["proof"] == samples[0]["proof"]
        assert a[cell]["units"] == b[cell]["units"] == samples[0]["units_per_pass"]
        _, _, cost, rate, _, n = validate(samples)
        stalls = sum(int(r["wall_ns"]) > 2 * int(r["cpu_ns"]) for r in samples)
        # Sensitivity only. Exclude mixed-script 2048 corpus dictionaries,
        # all mixed generator cases and both earliest-range APIs.
        mixed = case.startswith("mixed-") and (
            suite.startswith("varied") or case.endswith("-2048")
        )
        subset = not mixed and method not in ("find", "batch_find")
        groups[suite].append((cost, rate, stalls, n * 4, subset))
    for suite, items in sorted(groups.items()):
        costs, rates, stalls, totals, subset = zip(*items)
        other = [v for v, keep in zip(costs, subset) if keep]
        print(name, suite, len(costs), delta(costs), f"{median(costs)-1:+.2%}",
              delta(rates), sum(stalls), sum(totals),
              sum((x-1)*(y-1) > 0 for x, y in zip(costs, rates)),
              len(other), delta(other) if other else "-",
              sum(x < 0.95 for x in costs), sum(x > 1.05 for x in costs), sep="\t")
