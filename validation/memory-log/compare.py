#!/usr/bin/env python3
"""Compare warmed allocation measurements from two memory benchmark executables."""
import argparse
import csv
import subprocess
from collections import Counter
from pathlib import Path

HEADER = ["phase", "alloc_or_realloc", "peak_extra_bytes", "net_bytes"]
OUT_HEADER = ["cell", "version", *HEADER]


def read_cells(path):
    cells = [line.strip() for line in path.read_text().splitlines() if line.strip()]
    if len(cells) != 102 or len(set(cells)) != len(cells):
        raise ValueError(f"expected 102 distinct hot cells, got {len(cells)} lines / {len(set(cells))} distinct")
    parsed = []
    for cell in cells:
        if "/" not in cell or "@reuse,reuse:" not in cell:
            raise ValueError(f"unexpected hot cell: {cell}")
        case, query = cell.rsplit("/", 1)
        api, size = query.split("@reuse,reuse:", 1)
        if not case or not api or not size.isdecimal():
            raise ValueError(f"malformed hot cell: {cell}")
        parsed.append((cell, case, f"{api}@reuse:{size}"))
    return parsed


def measure(exe, case, query):
    proc = subprocess.run([str(exe), case, query], text=True, capture_output=True)
    if proc.returncode:
        raise RuntimeError(f"{exe} failed for {case} {query} ({proc.returncode}):\n{proc.stderr}")
    lines = proc.stdout.splitlines()
    if not lines or lines[0].split("\t") != HEADER:
        raise ValueError(f"{exe}: unexpected output header for {case} {query}")
    rows = list(csv.DictReader(lines, delimiter="\t"))
    if [row.get("phase") for row in rows] != ["first", "reuse"]:
        raise ValueError(f"{exe}: expected first/reuse rows for {case} {query}, got {rows!r}")
    metrics = {}
    for row in rows:
        values = []
        for key in HEADER[1:]:
            try:
                value = int(row[key])
            except (KeyError, TypeError, ValueError) as exc:
                raise ValueError(f"{exe}: invalid {key} in {row!r}") from exc
            if value < 0 and key != "net_bytes":
                raise ValueError(f"{exe}: negative {key} in {row!r}")
            values.append(value)
        metrics[row["phase"]] = values
    return metrics


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path, help="baseline memory executable")
    parser.add_argument("candidate", type=Path, help="candidate memory executable")
    parser.add_argument("hot", type=Path, help="102-cell hot.txt")
    parser.add_argument("output", type=Path, help="output TSV path")
    args = parser.parse_args()
    cells = read_cells(args.hot)
    summary = {"baseline": {}, "candidate": {}}
    with args.output.open("w", newline="") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(OUT_HEADER)
        for cell, case, query in cells:
            for label, exe in (("baseline", args.baseline), ("candidate", args.candidate)):
                result = measure(exe, case, query)
                summary[label][cell] = result
                for phase in ("first", "reuse"):
                    writer.writerow([cell, label, phase, *result[phase]])

    print(f"cells: {len(cells)}; matched proofs: {len(cells)} on both executables (successful runner validation)")
    for label in ("baseline", "candidate"):
        vals = summary[label]
        for phase in ("first", "reuse"):
            columns = list(zip(*(vals[cell][phase] for cell, _, _ in cells)))
            calls, peaks, nets = columns
            print(f"{label} {phase}: allocation/reallocation calls={sum(calls)}; peak-extra-bytes={sum(peaks)}; net-bytes={sum(nets)}; zero-allocation-cells={sum(v == 0 for v in calls)}/{len(cells)}")
    changes = Counter()
    for cell, _, _ in cells:
        before = summary["baseline"][cell]["reuse"]
        after = summary["candidate"][cell]["reuse"]
        delta = tuple(a - b for a, b in zip(after, before))
        changes["lower" if delta[0] < 0 else "higher" if delta[0] > 0 else "same"] += 1
    print("reuse allocation-call changes: " + ", ".join(f"{key}={changes[key]}" for key in ("lower", "same", "higher")))
    for index, name in enumerate(("calls", "peak-extra-bytes", "net-bytes")):
        deltas = [summary["candidate"][cell]["reuse"][index] - summary["baseline"][cell]["reuse"][index] for cell, _, _ in cells]
        print(f"reuse {name} change distribution: " + ", ".join(f"{delta:+d}:{count}" for delta, count in sorted(Counter(deltas).items())))


if __name__ == "__main__":
    main()
