"""Check panel signatures and compare paired results.

python compare.py base-ir/ir.tsv opt-ir/ir.tsv ir-changes.tsv
python compare.py base-forward.tsv opt-forward.tsv forward-changes.tsv
python compare.py base-reverse.tsv opt-reverse.tsv reverse-changes.tsv
"""

import csv
import itertools
import statistics
import sys
from pathlib import Path

GROUPS = ["route", "route-t7", "route-t15", "alarm", "both"]
SOURCES = ["meal", "hotel", "request", "banking77", "paragraph"]
APIS = ["is_match", "find_any", "match_ids_into", "find", "find_all_into"]
KEYS = list(itertools.product(GROUPS, SOURCES, APIS))


def load(filename):
    with Path(filename).open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    metric = next(x for x in ("ns", "Ir") if x in rows[0])
    if metric == "Ir" and "ns" in rows[0]:
        raise ValueError("mixed metrics")
    proofs = {}
    samples = {k: {} for k in KEYS}
    repeats = set()
    for r in rows:
        k = (r["group"], r["source"], r["api"])
        proof = tuple(
            r[field]
            for field in (
                "rules",
                "docs",
                "bytes",
                "short",
                "matching",
                "hits",
                "signature",
            )
        )
        if proofs.setdefault(k[:2], proof) != proof:
            raise ValueError(("inconsistent proof", k, r))
        n = int(r["round"])
        if n in samples[k]:
            raise ValueError(("duplicate round", k, n))
        docs, repeat, value = map(int, (r["docs"], r["repeat"], r[metric]))
        if docs != 256 or repeat < 1 or value <= 0:
            raise ValueError(("bad measurement", r))
        repeats.add(repeat)
        samples[k][n] = value / (docs * repeat)
    rounds = len(samples[KEYS[0]])
    if (
        not rounds
        or len(repeats) != 1
        or any(sorted(v) != list(range(1, rounds + 1)) for v in samples.values())
    ):
        raise ValueError("expected a complete 125-cell panel with uniform repetition")
    return (
        metric,
        rounds,
        repeats.pop(),
        proofs,
        {k: statistics.median(v.values()) for k, v in samples.items()},
    )


def verify(paths):
    proofs = None
    for path in paths:
        metric, rounds, repeat, pr, _ = load(path)
        if proofs is not None:
            for key in proofs:
                if proofs[key] != pr[key]:
                    raise ValueError(("proof changed", path, key, proofs[key], pr[key]))
        proofs = pr
        print(
            f"{path} verified {len(KEYS)} cells × {rounds} rounds × {repeat} batches ({metric})"
        )
    return proofs


def compare(before, after, output):
    proofs = verify([before, after])
    metric, n0, r0, _, a = load(before)
    metric1, n1, r1, _, b = load(after)
    if (metric, n0, r0) != (metric1, n1, r1):
        raise ValueError("different measurement settings")
    changes = {k: 100 * (b[k] / a[k] - 1) for k in KEYS}
    with Path(output).open("w") as dest:
        print(
            "group",
            "source",
            "api",
            "signature",
            f"base_{metric}_per_doc",
            f"other_{metric}_per_doc",
            "change_pct",
            file=dest,
            sep="\t",
        )
        for k in KEYS:
            print(
                *k,
                proofs[k[:2]][-1],
                f"{a[k]:.6f}",
                f"{b[k]:.6f}",
                f"{changes[k]:+.5f}",
                sep="\t",
                file=dest,
            )
    print("Median change by source for each family and API (%)")
    print("group", *APIS, sep="\t")
    for group in GROUPS:
        print(
            group,
            *(
                f"{statistics.median(changes[group, s, api] for s in SOURCES):+.2f}"
                for api in APIS
            ),
            sep="\t",
        )
    for api in APIS:
        d = [v for k, v in changes.items() if k[-1] == api]
        print(
            f"{api}: median {statistics.median(d):+.2f}%, {sum(x < -5 for x in d)} reduced >5%, {sum(x > 5 for x in d)} increased >5%"
        )
    d = [v for k, v in changes.items() if k[-1] != "find_any"]
    print(
        f"Excluding find_any: median {statistics.median(d):+.2f}%, {sum(x < -5 for x in d)} reduced >5%, {sum(x > 5 for x in d)} increased >5%"
    )
    print(
        f"Absolute changes: median {statistics.median(map(abs, changes.values())):.3f}%, max {max(map(abs, changes.values())):.3f}%"
    )


if __name__ == "__main__":
    if sys.argv[1] == "--verify":
        verify(sys.argv[2:])
    else:
        compare(*sys.argv[1:])
