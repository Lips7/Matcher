"""Compare two suite binaries with six independent ABBA blocks per case."""

import argparse
from collections import defaultdict
import csv
import math
import os
from pathlib import Path
import statistics
import subprocess
import sys

from bench import ROOT, compare, configure_threads, parse, run


def paired(a, b, case, tier):
    baseline = None
    changes = defaultdict(list)
    env = dict(os.environ, MATCHER_BENCH_DATA=str(ROOT / "target/bench-data"))
    for _ in range(6):
        block = []
        for binary in (a, b, b, a):
            result = run(binary.resolve(), "--tier", tier, "--case", case,
                         env=env, stdout=subprocess.PIPE, text=True)
            rows = parse(result.stdout)
            if baseline is None:
                baseline = rows
            compare(rows, baseline, True)
            block.append(rows)
        for key in block[0]:
            left, right, right2, left2 = (rows[key][0] for rows in block)
            if not left + left2:
                if right + right2:
                    raise ValueError(f"Cannot compare a nonzero result to a zero baseline for {key}")
                changes[key].append(0.0)
            else:
                changes[key].append(100 * ((right + right2) / (left + left2) - 1))
    return changes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("cases", nargs="+")
    parser.add_argument("--tier", choices=("quick", "standard", "full"), default="standard")
    parser.add_argument("--fail-above", type=float, metavar="PERCENT",
                        help="Fail only if every block exceeds this regression threshold")
    args = parser.parse_args()
    if args.fail_above is not None and (not math.isfinite(args.fail_above) or args.fail_above < 0):
        parser.error("expected a finite nonnegative threshold")
    failures = []
    configure_threads()
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow(("suite", "case", "query", "median_pct", "low_pct", "high_pct", "signal", "blocks_pct"))
    for case in args.cases:
        for key, samples in paired(args.baseline, args.candidate, case, args.tier).items():
            # With six independent blocks the min/max interval covers a continuous
            # population median with probability 1 - 2*(1/2)^6 = 96.875%.
            low, high = min(samples), max(samples)
            signal = "uncertain" if low <= 0 <= high else ("higher" if low > 0 else "lower")
            writer.writerow((*key, statistics.median(samples), low, high, signal, samples))
            if args.fail_above is not None and low > args.fail_above:
                failures.append("/".join(key))
        sys.stdout.flush()
    if failures:
        raise SystemExit(f"Regressions above {args.fail_above}% in all six blocks: {', '.join(failures)}")


if __name__ == "__main__":
    main()
