"""Interleave two Linux profile executables on one CPU using equal pass counts.

Example: native_pair.py BASE FINAL samples.tsv corpus-dev/bank-normalize/find
For a chunked comparison, use e.g. corpus-dev/bank-normalize/batch_find@rows,batch:32
with the same executable on both sides. Each pass processes the entire case.
CPU time includes the worker's pipe operations. Wall time covers the Rust loop
only. A query unit is a document. A build unit includes dropping the matcher.
"""

import argparse
import csv
import ctypes
import hashlib
import os
import statistics
import subprocess
import time
from contextlib import ExitStack, contextmanager
from pathlib import Path


@contextmanager
def worker(exe, case, api):
    with subprocess.Popen(
        [exe.resolve(), case, api, "--paired"],
        text=True,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
    ) as child:
        try:
            if child.stdout.readline().strip() != "ready":
                raise ValueError(f"Cannot start {exe} for {case}/{api}")
            clock = ctypes.c_int()
            err = ctypes.CDLL(None).clock_getcpuclockid(child.pid, ctypes.byref(clock))
            if err:
                raise OSError(err, os.strerror(err))

            def sample(passes):
                start = time.clock_gettime_ns(clock.value)
                print(passes, file=child.stdin, flush=True)
                elapsed = child.stdout.readline()
                cpu = time.clock_gettime_ns(clock.value) - start
                return cpu, int(elapsed)

            yield sample, child
        finally:
            if child.poll() is None:
                child.terminate()


def calibrate(workers, target):
    passes = 1
    while True:
        fastest = min(run(passes)[0] for run, _ in workers)
        if fastest >= target // 2:
            return max(1, round(passes * target / fastest))
        passes *= min(128, max(2, target // max(1, fastest)))


def queries(api):
    if "@" not in api:
        return (api, api)
    name, options = api.split("@")
    modes, size = options.split(":")
    base, candidate = modes.split(",")
    if not name.startswith("batch_") or int(size) <= 0:
        raise ValueError("expected batch_API@BASE,CANDIDATE:ROWS")
    return (f"{name}@{base}:{size}", f"{name}@{candidate}:{size}")


def measure(exes, selector, blocks, target, reverse=False):
    case, api = selector.rsplit("/", 1)
    with ExitStack() as stack:
        sides = list(zip(exes, queries(api), strict=True))
        if reverse:
            sides.reverse()
        workers = [stack.enter_context(worker(path, case, query)) for path, query in sides]
        if reverse:
            workers.reverse()
        passes = calibrate(workers, target)
        rows = []
        for block in range(blocks):
            order = (0, 1, 1, 0) if (block + reverse) % 2 == 0 else (1, 0, 0, 1)
            for slot, side in enumerate(order):
                cpu, wall = workers[side][0](passes)
                rows.append((block, slot, side, cpu, wall))
        proofs = []
        for _, child in workers:
            output, _ = child.communicate("0\n")
            if child.returncode:
                raise ValueError(f"Worker failed for {selector}")
            proofs.append(output.split())
        if proofs[0] != proofs[1] or len(proofs[0]) != 2:
            raise ValueError(f"Unpaired workload or proof for {selector}: {proofs}")
        units, proof = proofs[0]
        return passes, int(units), proof, rows


def ratios(rows, column):
    for start in range(0, len(rows), 4):
        pair = [0, 0]
        for row in rows[start : start + 4]:
            pair[row[2]] += row[column]
        yield pair[1] / pair[0]


def sample_scale(rows, work):
    # Separate absolute costs from the within-block ratios. An elevated
    # elapsed/CPU tail can reveal scheduling gaps on a shared machine.
    costs = [
        statistics.median(r[3] for r in rows if r[2] == side) / work
        for side in (0, 1)
    ]
    delays = sorted(r[4] / r[3] for r in rows)
    return costs[0], costs[1], delays[(9 * len(delays) - 1) // 10]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("cells", nargs="+", help="SUITE/CASE/API")
    parser.add_argument("--blocks", type=int, default=8)
    parser.add_argument("--pairs", type=int, default=1, help="fresh worker pairs, alternating launch and sampling order")
    parser.add_argument("--ms", type=int, default=20)
    parser.add_argument("--cpu", type=int, default=max(os.sched_getaffinity(0)))
    args = parser.parse_args()
    if args.pairs < 1 or args.ms < 1 or args.blocks < 2 or len(set(args.cells)) != len(args.cells):
        parser.error("use distinct cells, at least two blocks and positive duration/pair count")
    os.sched_setaffinity(0, {args.cpu})
    print(
        "cell\tCPU/unit\tCPU_MAD\tCPU_lower_blocks\twall_units/s\twall_higher_blocks"
        "\tbase_CPU_ns/unit\tcandidate_CPU_ns/unit\twall/CPU_p90"
    )
    digests = [hashlib.sha256(p.read_bytes()).hexdigest() for p in (args.base, args.candidate)]
    with args.out.open("x") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(
            [
                "cell",
                "cpu",
                "passes",
                "units_per_pass",
                "proof",
                "block",
                "slot",
                "side",
                "cpu_ns",
                "wall_ns",
                "pair",
                "base_sha256",
                "candidate_sha256",
            ]
        )
        for cell in args.cells:
            rows = []
            scales = []
            signature = None
            for pair in range(args.pairs):
                passes, units, proof, samples = measure(
                    [args.base, args.candidate], cell, args.blocks,
                    args.ms * 1_000_000, reverse=bool(pair % 2),
                )
                if signature is not None and signature != (units, proof):
                    raise ValueError(f"Workload changed between pairs for {cell}")
                signature = units, proof
                for block, *sample in samples:
                    row = (pair * args.blocks + block, *sample)
                    rows.append(row)
                    cpu, wall = sample[-2:]
                    work = passes * units
                    scales.append((*row[:3], cpu / work, wall / work))
                    writer.writerow([cell, args.cpu, passes, units, proof, *row, pair, *digests])
            out.flush()
            costs = list(ratios(rows, 3))
            rates = [1 / ratio for ratio in ratios(rows, 4)]
            mid = statistics.median(costs)
            mad = statistics.median(abs(x - mid) for x in costs)
            print(
                cell,
                f"{mid - 1:+.2%}",
                f"{mad:.2%}",
                f"{sum(x < 1 for x in costs)}/{len(costs)}",
                f"{statistics.median(rates) - 1:+.2%}",
                f"{sum(x > 1 for x in rates)}/{len(rates)}",
                sep="\t",
                *(f"{x:.2f}" for x in sample_scale(scales, 1)),
                flush=True,
            )


if __name__ == "__main__":
    main()
