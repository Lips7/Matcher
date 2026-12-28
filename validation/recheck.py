"""Remeasure the panel cells that slowed in both traversal orders."""

import csv
import io
import statistics
import subprocess
import sys
from pathlib import Path


def higher(direction):
    path = Path(__file__).parent / "panel" / f"change-{direction}.tsv"
    with path.open() as src:
        return {
            (r["group"], r["source"], r["api"])
            for r in csv.DictReader(src, delimiter="\t")
            if float(r["change_pct"]) > 5
        }


def main(base, final):
    write = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n").writerow
    write(
        [
            "group",
            "source",
            "api",
            "block",
            "base_1",
            "base_2",
            "final_1",
            "final_2",
            "change_pct",
            "signature",
        ]
    )
    for group, source, api in sorted(higher("forward") & higher("reverse")):
        signature = None
        for block in range(6):
            samples = [[], []]
            for index in (0, 1, 1, 0) if block % 2 == 0 else (1, 0, 0, 1):
                run = subprocess.check_output(
                    [
                        [base, final][index],
                        "--group",
                        group,
                        "--source",
                        source,
                        "--api",
                        api,
                        "--rounds",
                        "7",
                        "--repeat",
                        "64",
                    ],
                    text=True,
                )
                rows = list(csv.DictReader(io.StringIO(run), delimiter="\t"))
                assert len(rows) == 7
                signature = signature or rows[0]["signature"]
                assert all(row["signature"] == signature for row in rows)
                ns = statistics.median(int(row["ns"]) / (256 * 64) for row in rows)
                samples[index].append(ns)
            a, b = samples
            write(
                [
                    group,
                    source,
                    api,
                    block + 1,
                    *a,
                    *b,
                    (sum(b) / sum(a) - 1) * 100,
                    signature,
                ]
            )


if __name__ == "__main__":
    main(*sys.argv[1:])
