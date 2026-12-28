"""Collect three batches of simulated query instructions per panel cell.

Run prepare_bench.py, build --profile bench --bench panel, then run
python3 scripts/perf/panel_ir.py PATH_TO_EXECUTABLE NEW_OUTPUT_DIRECTORY.
Requires Valgrind with Callgrind and an unstripped binary.
"""

import argparse
import csv
import re
import subprocess
from pathlib import Path


def instructions(path: Path) -> int:
    trace = path.read_text()
    total = re.search(r"^summary: (\d+)$", trace, re.MULTILINE)
    if (
        "desc: Trigger: --dump-after=panel::time_panel" not in trace
        or "events: Ir\n" not in trace
        or not total
        or int(total[1]) == 0
        or f"totals: {total[1]}\n" not in trace
    ):
        raise ValueError(f"Invalid Callgrind window in {path}")
    return int(total[1])


def summarize(out: Path):
    with (out / "rows.tsv").open() as src:
        rows = list(csv.DictReader(src, delimiter="\t"))
    keys = {(r["group"], r["source"], r["api"]) for r in rows}
    if len(keys) != 125 or len(rows) != 125 or len(list(out.glob("events.*"))) != 125:
        raise ValueError("Expected 125 distinct cells and one dump per cell")
    for i, row in enumerate(rows, 1):
        del row["ns"]  # Simulated elapsed times are not native measurements.
        row["Ir"] = str(instructions(out / f"events.{i}"))
    with (out / "ir.tsv").open("w", newline="") as dest:
        writer = csv.DictWriter(
            dest, rows[0].keys(), delimiter="\t", lineterminator="\n"
        )
        writer.writeheader()
        writer.writerows(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--reverse", action="store_true")
    args = parser.parse_args()
    args.out.mkdir(parents=True)
    cmd = [
        "valgrind",
        "--tool=callgrind",
        "--collect-atstart=no",
        "--toggle-collect=*measure_panel*",
        "--dump-after=*time_panel*",
        f"--callgrind-out-file={args.out}/events",
        str(args.binary.resolve()),
        "--repeat",
        "3",
    ]
    if args.reverse:
        cmd.append("--reverse")
    with (
        (args.out / "rows.tsv").open("w") as data,
        (args.out / "valgrind.log").open("w") as log,
    ):
        subprocess.run(cmd, check=True, stdout=data, stderr=log)
    summarize(args.out)


if __name__ == "__main__":
    main()
