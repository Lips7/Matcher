"""Weight archival cell costs by equal document counts or one full replay.

The first four deltas use geometric mean, ratio of marginal median sums,
paired change weighted by baseline CPU per document, and the latter with
row counts included. Final columns are shares of endpoint CPU under both
workload models. Family, length and API subsets overlap.
"""

from collections import defaultdict
from paths import archive as v, checkout
import csv, sys
from math import exp
from statistics import mean, median

sys.path.insert(0, str(checkout / "scripts/perf"))
import native_report as n


def read(groups):
    allcells = {}
    for g in groups.split():
        p = v / "runs" / f"{g}-char-tail.tsv"
        pairs = n.read(p)
        costs = defaultdict(lambda: {0: [], 1: []})
        units = {}
        for r in csv.DictReader(p.open(), delimiter="\t"):
            cell = r["cell"]
            units[cell] = int(r["units_per_pass"])
            costs[cell][int(r["side"])].append(
                int(r["cpu_ns"]) / int(r["passes"]) / units[cell]
            )
        for cell, cp in costs.items():
            assert cell not in allcells
            allcells[cell] = (
                median(cp[0]),
                median(cp[1]),
                units[cell],
                median([c for c, w in pairs[cell]]),
            )
    return allcells


def weighted(data):
    for kind, apis in [
        ("single", {"is_match", "find", "find_all_into", "match_ids_into"}),
        (
            "batch",
            {"batch_is_match", "batch_find", "batch_find_all", "batch_match_ids"},
        ),
    ]:
        row = defaultdict(list)
        for key, vals in data.items():
            suite, case, api = key.split("/")
            if api not in apis:
                continue
            names = ["ALL", "by api " + api]
            if "find_all" in api or "match_ids" in api:
                names.append("exhaustive")
            if suite == "external":
                lang, length, family = case.split("-", 2)
                names += ["length " + length, "fam " + family]
                if (
                    family in ("mixed", "mixed-small")
                    and length == "long"
                    and "is_match" not in api
                ):
                    names.append("retirement candidates")
                if family.endswith("choices"):
                    names += ["choices " + length + " " + api]
                if family in ("frequent", "midrank", "infrequent", "large"):
                    names += ["plain only", "plain " + api]
                elif family in ("mixed", "mixed-small", "logic"):
                    names += ["expr all"]
            else:
                names += ["suite " + suite]
                if suite.startswith("corpus-"):
                    names += ["corpus", "dict " + case]
            for name in names:
                row[name].append(vals)
        if not row:
            continue
        print(
            kind,
            "N gmean(log) median-cost-ratio/doc weighted-paired/doc weighted-paired/by-row endpoint-share/doc endpoint-share/by-row",
        )
        for name, rs in sorted(
            row.items(), key=lambda x: sum(r[1] for r in x[1]), reverse=True
        ):
            a, b, units, logs = zip(*rs)
            w = sum(x * u for x, u in zip(a, units))
            print(
                f"{name:39s} {len(a):4d} {exp(mean(logs)) - 1:+7.1%} {sum(b) / sum(a) - 1:+7.1%} {sum(x * exp(d) for x, d in zip(a, logs)) / sum(a) - 1:+7.1%} {sum(x * u * exp(d) for x, d, u in zip(a, logs, units)) / w - 1:+7.1%} {sum(b) / sum(y for x, y, u, d in row['ALL']):7.1%} {sum(y * u for x, y, u, d in rs) / sum(y * u for x, y, u, d in row['ALL']):7.1%}"
            )


if __name__ == "__main__":
    for g in (
        "fresh fresh-more confirm confirm-more hold-single hold-batch",
        "rules-ordinary",
        "singles batch",
    ):
        print(g)
        weighted(read(g))
