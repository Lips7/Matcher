"""Check raw repetitions, proofs and work units. Print paired native ratios."""

import csv
import statistics as st
from collections import defaultdict
from pathlib import Path
import sys

folder = Path(__file__).parent
sys.path.insert(0, str(Path("scripts/perf").resolve()))
from native_pair import ratios


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def index(path):
    rows = read(path)
    d = {"/".join([r["suite"], r["case"], r["query"]]): r for r in rows}
    assert len(rows) == len(d)
    return d


def load_rows(path):
    paired = defaultdict(list)
    for r in read(path):
        paired[r["cell"]].append(r)
    return paired


def validate(rows):
    assert (
        len(set((r["cpu"], r["passes"], r["proof"], r["units_per_pass"]) for r in rows))
        == 1
    )
    assert len(rows) % 4 == 0 and len(rows) >= 8
    work = int(rows[0]["units_per_pass"]) * int(rows[0]["passes"])
    assert work > 0
    raw = []
    for n, r in enumerate(rows):
        b, slot = divmod(n, 4)
        side = (1, 0, 0, 1)[slot] if b % 2 else (0, 1, 1, 0)[slot]
        assert [int(r[k]) for k in ("block", "slot", "side")] == [b, slot, side]
        assert int(r["cpu_ns"]) > 0 and int(r["wall_ns"]) > 0
        raw.append((b, slot, side, int(r["cpu_ns"]), int(r["wall_ns"])))
    cpu = list(ratios(raw, 3))
    rate = [1 / v for v in ratios(raw, 4)]
    a, b = [st.median([r[3] / work for r in raw if r[2] == side]) for side in (0, 1)]
    return a, b, st.median(cpu), st.median(rate), sum(x < 1 for x in cpu), len(cpu)


def score(items):
    return [f"{f(items) - 1:+.2%}" for f in (st.geometric_mean, st.median)]


keys = [
    "corpus-dev",
    "holdout",
    "varied",
    "varheld",
    "matrix",
    "batch",
    "mixed-rules",
    "decisions",
]
src = folder.parent / "raw"
a, b = (
    {k: v for s in keys for k, v in index(src / name / s / "ir.tsv").items()}
    for name in ("base", "final")
)
if __name__ == "__main__":
    print(
        "trial\tsuite\tmode\tcells\tgeo_CPU\tmedian_CPU\tgeo_throughput\tmedian_throughput\tCPU<-5%\tCPU>5%\tall_blocks_lower\tall_blocks_higher"
    )
    for prefix in sys.argv[1:] or ("controls", "risks", "main", "held"):
        groups = defaultdict(list)
        measured = load_rows(folder / (prefix + ".tsv"))
        expect = (folder / (prefix.split("-")[0] + ".txt")).read_text().splitlines()
        assert list(measured) == expect, (prefix, len(measured), len(expect))
        for cell, rows in measured.items():
            suite, _, method = cell.split("/")
            assert a[cell]["proof"] == b[cell]["proof"] == rows[0]["proof"], cell
            assert a[cell]["units"] == b[cell]["units"] == rows[0]["units_per_pass"], (
                cell
            )
            av, bv, cpu, wall, lower, n = validate(rows)
            mode = (
                "batch"
                if method.startswith("batch_")
                else "build"
                if method == "build"
                else "serial"
            )
            groups[suite, mode].append((cpu, wall, lower, n))
        for (suite, mode), g in sorted(groups.items()):
            costs, rates, _, _ = zip(*g)
            print(
                prefix,
                suite,
                mode,
                len(g),
                *score(costs),
                *score(rates),
                sum(v < 0.95 for v in costs),
                sum(v > 1.05 for v in costs),
                sum(k == n for _, _, k, n in g),
                sum(k == 0 for _, _, k, n in g),
                sep="\t",
            )
