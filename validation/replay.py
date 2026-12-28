"""Rerun one archived comparison on an available Linux CPU."""

import argparse
import csv
import subprocess
import sys
from pathlib import Path

root = Path(__file__).parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("panel")
parser.add_argument("reference", type=Path)
parser.add_argument("candidate", type=Path)
parser.add_argument("out_dir", type=Path)
parser.add_argument("--cpu", required=True, type=int)
args = parser.parse_args()

panel = args.panel
path = root / "measurements"
if panel == "width":
    path = root / "experiments" / "combined"

modes = panel in ("serial-batch", "warmed", "external-warmed")
if modes and args.reference.resolve() != args.candidate.resolve():
    parser.error("Use the same candidate executable for both sides of a mode comparison")
retry = panel.endswith("repeat")
ms = 12 if retry else 7 if panel in ("external-short", "width") else 6
plan = ["--cpu", str(args.cpu), "--pairs", "3" if retry else "2",
        "--blocks", "6" if retry else "4", "--ms", str(ms)]
args.out_dir.mkdir(parents=True, exist_ok=True)
for side, exe in (("aa", args.reference), ("ab", args.candidate)):
    suffix = "-control" if side == "aa" and panel != "width" else ""
    cells = (path / f"{panel}{suffix}.txt").read_text().splitlines()
    out = args.out_dir / f"{panel}-{side}.tsv"
    subprocess.run([sys.executable, "scripts/perf/native_pair.py",
                    args.reference.resolve(), exe.resolve(), out, *plan, *cells],
                   check=True)
    archived = path / (f"{panel}-bounded.tsv" if panel == "width" and side == "ab"
                       else f"{panel}-{side}.tsv")

    def signatures(p):
        with p.open() as f:
            return {(r["cell"], r["units_per_pass"], r["proof"])
                    for r in csv.DictReader(f, delimiter="\t")}

    if signatures(out) != signatures(archived):
        raise ValueError(f"work or result signature differs from {archived}")

subprocess.run([sys.executable, "scripts/perf/native_report.py",
                args.out_dir / f"{panel}-ab.tsv", "--control",
                args.out_dir / f"{panel}-aa.tsv"], check=True)
