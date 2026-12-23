"""Compare two suite binaries with six counterbalanced ABBA/BAAB blocks per case."""

import argparse
import csv
import filecmp
import math
import os
import statistics
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

from bench import ROOT, compare, parse, run


def paired(a, b, case, tier, query=None, sample_ms=None):
    baseline = None
    changes = defaultdict(list)
    env = dict(os.environ, MATCHER_BENCH_DATA=str(ROOT / "target/bench-data"))
    # Only command-line options may narrow a paired comparison.
    env.pop("MATCHER_BENCH_QUERY", None)
    env.pop("MATCHER_BENCH_SAMPLE_MS", None)
    if query:
        env["MATCHER_BENCH_QUERY"] = query
    if sample_ms:
        env["MATCHER_BENCH_SAMPLE_MS"] = str(sample_ms)
    for i in range(6):
        block = []
        for binary in (b, a, a, b) if i % 2 else (a, b, b, a):
            result = run(
                binary.resolve(),
                "--tier",
                tier,
                "--case",
                case,
                env=env,
                stdout=subprocess.PIPE,
                text=True,
            )
            rows = parse(result.stdout)
            if query and any(key[2] != query for key in rows):
                raise ValueError(
                    f"{binary} does not support focused measurement, rebuild the suite"
                )
            if baseline is None:
                baseline = rows
            compare(rows, baseline, True)
            block.append(rows)
        for key in block[0]:
            x, y, z, w = (rows[key][0] for rows in block)
            left, right = ((y, z), (x, w)) if i % 2 else ((x, w), (y, z))
            base, candidate = statistics.mean(left), statistics.mean(right)
            if not base and candidate:
                raise ValueError(
                    f"Cannot compare a nonzero result to a zero baseline for {key}"
                )
            delta = 100 * (candidate / base - 1) if base else 0.0
            gaps = [
                100 * abs(u - v) / mean if mean else 0.0
                for (u, v), mean in ((left, base), (right, candidate))
            ]
            changes[key].append((delta, base, candidate - base, gaps))
    return changes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("cases", nargs="+")
    parser.add_argument(
        "--tier", choices=("quick", "standard", "full"), default="standard"
    )
    parser.add_argument("--query", help="time only this query on a rebuilt suite")
    parser.add_argument(
        "--sample-ms", type=int, help="target milliseconds per timed query sample"
    )
    parser.add_argument(
        "--fail-above",
        type=float,
        metavar="PERCENT",
        help="Fail only if every block exceeds this percentage and the repeat noise",
    )
    args = parser.parse_args()
    if (
        args.baseline.is_file()
        and args.candidate.is_file()
        and filecmp.cmp(args.baseline, args.candidate, shallow=False)
    ):
        print(
            "Identical binaries: this is an A/A noise check. Rebuild before comparing revisions.",
            file=sys.stderr,
        )
    if args.sample_ms is not None and args.sample_ms <= 0:
        parser.error("--sample-ms must be positive")
    if args.fail_above is not None and (
        not math.isfinite(args.fail_above) or args.fail_above < 0
    ):
        parser.error("expected a finite nonnegative threshold")
    failures = []
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(
        (
            "suite",
            "case",
            "query",
            "median_pct",
            "low_pct",
            "high_pct",
            "signal",
            "blocks_pct",
            "base_value",
            "delta_value",
            "repeat_gap_pct",
        )
    )
    for case in args.cases:
        for key, blocks in paired(
            args.baseline, args.candidate, case, args.tier, args.query, args.sample_ms
        ).items():
            samples, values, differences, gaps = zip(*blocks)
            # Same-binary repeats measure local variability, not a confidence interval.
            noise = statistics.median(gap for pair in gaps for gap in pair)
            low, high = min(samples), max(samples)
            signal = (
                "higher" if low > noise else "lower" if high < -noise else "uncertain"
            )
            writer.writerow(
                (
                    *key,
                    statistics.median(samples),
                    low,
                    high,
                    signal,
                    list(samples),
                    statistics.median(values),
                    statistics.median(differences),
                    noise,
                )
            )
            if args.fail_above is not None and low > max(args.fail_above, noise):
                failures.append("/".join(key))
        sys.stdout.flush()
    if failures:
        raise SystemExit(
            f"Regressions above {args.fail_above}% in all six blocks: {', '.join(failures)}"
        )


if __name__ == "__main__":
    main()
