"""Collect simulated instructions for the query panel or a fixed-work suite.

The panel runs three passes per cell. With a suite executable, add
--focus corpus-dev, matrix, decisions, mixed-rules, evidence, varied or batch for
a single pass per row. Use --holdout with corpus-dev, evidence or varied for a
separate partition. Each build counts once. Each query counts one pass over
all documents after warming the same output buffers once. Divide Ir by
units for instructions per document. Compare rows only when the suite,
case, query, unit count and result proof agree.

Run prepare_bench.py, build --profile bench --bench panel, then run
python3 scripts/perf/panel_ir.py PATH_TO_EXECUTABLE NEW_OUTPUT_DIRECTORY.
Requires Valgrind with Callgrind and an unstripped binary.
"""

import argparse
import csv
import re
import subprocess
from pathlib import Path


def instructions(path: Path, trigger: str) -> int:
    trace = path.read_text()
    total = re.search(r"^summary: (\d+)$", trace, re.MULTILINE)
    if (
        f"desc: Trigger: --dump-after={trigger}" not in trace
        or "events: Ir\n" not in trace
        or not total
        or int(total[1]) == 0
        or f"totals: {total[1]}\n" not in trace
    ):
        raise ValueError(f"Invalid Callgrind window in {path}")
    return int(total[1])


def summarize(out: Path, suite=False):
    with (out / "rows.tsv").open() as src:
        rows = list(csv.DictReader(src, delimiter="\t"))
    fields = ("suite", "case", "query") if suite else ("group", "source", "api")
    keys = {tuple(r[name] for name in fields) for r in rows}
    if (
        not rows
        or len(keys) != len(rows)
        or len(list(out.glob("events.*"))) != len(rows)
    ):
        raise ValueError("Expected distinct cells and one dump per cell")
    if not suite and len(rows) != 125:
        raise ValueError("Expected 125 panel cells")
    for i, row in enumerate(rows, 1):
        if suite:
            if int(row["units"]) <= 0:
                raise ValueError("Expected a nonempty workload")
            trigger = "suite::runner::trace_unit"
        else:
            del row["ns"]  # Simulated elapsed times are not native measurements.
            trigger = "panel::time_panel"
        row["Ir"] = str(instructions(out / f"events.{i}", trigger))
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
    parser.add_argument(
        "--focus",
        choices=["corpus-dev", "matrix", "decisions", "mixed-rules", "batch", "evidence", "varied"],
    )
    parser.add_argument("--holdout", action="store_true")
    args = parser.parse_args()
    if args.focus and args.reverse:
        parser.error("--reverse is only available on the panel")
    if args.holdout and args.focus not in ("corpus-dev", "evidence", "varied"):
        parser.error("--holdout requires --focus corpus-dev, evidence or varied")
    if args.focus:
        collect, dump = "suite::runner::count_unit", "suite::runner::trace_unit"
        workload = ["--fixed-work", "--focus", args.focus]
        if args.holdout:
            workload.append("--holdout")
    else:
        collect, dump = "measure_panel", "time_panel"
        workload = ["--repeat", "3"]
    args.out.mkdir(parents=True)
    cmd = [
        "valgrind",
        "--tool=callgrind",
        "--collect-atstart=no",
        f"--toggle-collect=*{collect}*",
        f"--dump-after=*{dump}*",
        f"--callgrind-out-file={args.out}/events",
        str(args.binary.resolve()),
        *workload,
    ]
    if args.reverse:
        cmd.append("--reverse")
    with (
        (args.out / "rows.tsv").open("w") as data,
        (args.out / "valgrind.log").open("w") as log,
    ):
        subprocess.run(cmd, check=True, stdout=data, stderr=log)
    summarize(args.out, bool(args.focus))


if __name__ == "__main__":
    main()
