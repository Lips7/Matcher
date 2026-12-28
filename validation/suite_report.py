"""Check the paired suite runs and print per-query medians."""

import csv
import statistics
from pathlib import Path

root = Path(__file__).parent / "suite"


def load(path):
    rows = {}
    with path.open() as src:
        for row in csv.DictReader(src, delimiter="\t"):
            key = row["suite"], row["case"], row["query"]
            if key in rows:
                raise ValueError(f"duplicate case {key}")
            rows[key] = row["proof"], float(row["ns"])
    if not rows:
        raise ValueError(f"empty run {path}")
    return rows


def main():
    for split in ["verify", "holdout"]:
        a = (root / f"base.{split}").read_bytes()
        b = (root / f"final.{split}").read_bytes()
        assert a == b and len(a.splitlines()) == 22
    before, after = [
        [load(root / f"{name}.standard.{n}") for n in (1, 2)]
        for name in ("base", "final")
    ]
    runs = before + after
    keys = sorted(before[0])
    changes = {}
    for run in runs:
        assert sorted(run) == keys
    for key in keys:
        assert len({run[key][0] for run in runs}) == 1, key
        a, b = [
            statistics.median(run[key][1] for run in pair) for pair in (before, after)
        ]
        changes[key] = (b / a - 1) * 100
    print(len(keys), "suite rows with identical proofs")
    for label in ["all", *sorted({k[2] for k in keys})]:
        values = [v for k, v in changes.items() if label == "all" or k[2] == label]
        print(label, len(values), f"{statistics.median(values):+.2f}%")
    for key in sorted(keys, key=changes.get, reverse=True)[:12]:
        print(*key, f"{changes[key]:+.2f}%")


if __name__ == "__main__":
    main()
