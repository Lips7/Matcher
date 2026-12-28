"""Reproduce allocation counts from two memory executables on standard output."""
import csv
import subprocess
import sys
from pathlib import Path

ref, candidate = sys.argv[1:]
cells = (Path(__file__).parent / "measurements/warmed.txt").read_text().splitlines()
w = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
w.writerow(["cell", "label", "phase", "alloc_or_realloc", "peak_extra_bytes", "net_bytes"])
for cell in cells:
    case, query = cell.rsplit("/", 1)
    api, size = query.split("@batch,reuse:")
    for label, mode, exe in [("base", "batch", ref), ("final", "batch", candidate),
                             ("final", "reuse", candidate)]:
        text = subprocess.check_output([exe, case, f"{api}@{mode}:{size}"], text=True)
        rows = [line.split("\t") for line in text.splitlines()[1:]]
        assert [r[0] for r in rows] == ["first", "reuse"]
        for r in rows:
            w.writerow([cell, label + "-" + mode, *r])
