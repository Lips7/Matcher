"""Rebuild the comparisons from the saved rows, or pass a fresh run directory."""

from contextlib import redirect_stdout
from pathlib import Path
import argparse
import csv
import io
import statistics
import sys

sys.path.insert(0, str(Path("scripts/perf").resolve()))
import work

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("folder", nargs="?", default=Path(__file__).parent, type=Path)
parser.add_argument("--tails", action="store_true")
args = parser.parse_args()
folder = args.folder
keys = [
    "panel",
    "reverse",
    "held",
    "corpus-dev",
    "holdout",
    "varied",
    "varheld",
    "decisions",
    "mixed-rules",
    "batch",
    "matrix",
]
sizes = [125, 125, 125, 273, 273, 312, 312, 130, 52, 250, 664]
development = []
details = []
for i, (key, size) in enumerate(zip(keys, sizes)):
    rows = work.compare(
        *(folder / "raw" / name / key / "ir.tsv" for name in ("base", "final")),
        held_panel=key == "held",
    )
    counted = [r for group in rows.values() for r in group]
    assert len(counted) == size, (key, len(counted))
    out = io.StringIO()
    with redirect_stdout(out):
        work.report(rows, False)
    if i == 0:
        print("run", out.getvalue().splitlines()[0], sep="\t")
    for line in out.getvalue().splitlines()[1:]:
        print(key, line, sep="\t")
    if key in ("batch", "matrix", "mixed-rules", "corpus-dev", "decisions"):
        development.extend(counted)
    details.extend((key, r) for r in counted if r.ratio > 1.05)


def proofs(path):
    with path.open() as src:
        rows = list(csv.DictReader(src, delimiter="\t"))
    result = {(r["suite"], r["case"], r["query"]): r["proof"] for r in rows}
    assert len(result) == len(rows) == 1427
    return result


assert proofs(folder / "base.standard") == proofs(folder / "final.standard")
for ext in ("verify", "holdout"):
    assert (folder / f"base.{ext}").read_bytes() == (
        folder / f"final.{ext}"
    ).read_bytes()

if args.tails:
    print("\nrun\tcase\tapi\tchange\tIr/unit delta")
    for key, r in details:
        print(
            key,
            r.case,
            r.api,
            f"{r.ratio - 1:+.2%}",
            f"{(r.after - r.before) / r.units:+.2f}",
            sep="\t",
        )
    print("\nHistorical census by API row, with aliases")
    for build in (False, True):
        ratios = [r.ratio for r in development if (r.mode == "build") == build]
        print(
            "build" if build else "query",
            len(ratios),
            f"median {statistics.median(ratios) - 1:+.2%}",
            sum(v < 0.95 for v in ratios),
            "down >5%",
            sum(v > 1.05 for v in ratios),
            "up >5%",
        )
