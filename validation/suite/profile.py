"""Profile the standard suite's individual serial callbacks under Callgrind."""

import csv
import os
import re
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path


def measure(binary, case, query, directory):
    profile = directory / "trace"
    data = subprocess.check_output(
        [
            "valgrind",
            "--tool=callgrind",
            "--collect-atstart=no",
            "--toggle-collect=suite::runner::measure",
            f"--callgrind-out-file={profile}",
            binary,
            "--tier",
            "standard",
            "--case",
            f"matrix/{case}",
        ],
        text=True,
        env={
            **os.environ,
            "MATCHER_BENCH_SAMPLE_MS": "1",
            "MATCHER_BENCH_QUERY": query,
        },
    )
    (row,) = csv.DictReader(data.splitlines(), delimiter="\t")
    assert row["case"] == case and row["query"] == query
    trace = profile.read_text()
    function = re.search(
        r"c?fn=\((\d+)\) suite::runner::timing::serial::\{closure#\d+\}", trace
    )[1]
    calls = re.findall(r"cfn=\(" + function + r"\).*\ncalls=(\d+) 0 *\n0 (\d+)", trace)
    assert len(calls) >= 6
    return row["proof"], statistics.median(
        int(total) / int(count) for count, total in calls[-5:]
    )


def main(base, final):
    with tempfile.TemporaryDirectory() as tmp:
        for case, query in [
            ("state-dict-sparse", "is_match"),
            ("state-dict-miss", "is_match"),
            ("late-veto", "find"),
            ("late-veto", "is_match"),
        ]:
            (proof, a), (check, b) = (
                measure(binary, case, query, Path(tmp)) for binary in [base, final]
            )
            assert proof == check
            print(case, query, proof, a, b, f"{(b / a - 1) * 100:+.2f}%")


if __name__ == "__main__":
    main(*sys.argv[1:])
