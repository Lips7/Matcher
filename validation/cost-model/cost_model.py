#!/usr/bin/env python3
"""Compare fixed-work Callgrind event counts in two suite executables.

Set MATCHER_BENCH_DATA to the prepared data. Use the same bench sources, build
profile and dependencies on each side. Run with BASE_SUITE FINAL_SUITE NEW_DIR.
All counts are simulated. No event is converted to cycles or added to Ir.
"""
import argparse
import csv
import hashlib
import io
import os
from pathlib import Path
import re
import subprocess
import tempfile

CASES = {
    "corpus-dev": [
        "mixed-medium-literal-2048", "en-long-normalize-1024",
        "zh-short-literal-4096", "bank-compound", "zh-long-literal-4096",
        "mixed-long-literal-8192",
    ],
    "varied": [
        "mixed-fold-2048", "han-fold-2048", "ascii-fold-2048",
        "mixed-literal-2048", "han-compound-2048",
    ],
    "batch": ["ascii-varied-512", "short-hit-512", "raw-direct-short-hit-512"],
    "mixed-rules": [
        "1024-t0-miss", "1024-t25-sparse", "8192-t25-dense", "32768-t100-sparse",
    ],
    "matrix": ["fanout-specialized-hit-256"],
}
SERIAL = "is_match find_any find match_ids find_all match_ids_into find_all_into".split()
BATCH = "batch_is_match batch_match_ids batch_find_any batch_find batch_find_all".split()
KEY = "suite case query units proof".split()
EVENTS = "Ir Dr Dw I1mr D1mr D1mw ILmr DLmr DLmw Bc Bcm Bi Bim".split()
OPTIONS = [
    "--tool=callgrind", "--cache-sim=yes", "--branch-sim=yes",
    "--I1=32768,8,64", "--D1=32768,8,64", "--LL=16777216,16,64",
    "--collect-atstart=no", "--toggle-collect=*suite::runner::count_unit*",
    "--dump-after=*suite::runner::trace_unit*",
]


def check(ok, message):
    if not ok:
        raise ValueError(message)


def decode(path, part, termination=False):
    body = path.read_text().splitlines()

    def one(tag):
        found = [line[len(tag):].strip() for line in body if line.startswith(tag)]
        check(len(found) == 1, f"{path} lacks a unique {tag}")
        return found[0]

    def counters(tag):
        # Callgrind elides trailing zero values in these records.
        values = [int(x) for x in one(tag).split()]
        check(0 < len(values) <= len(EVENTS) and min(values) >= 0, path)
        return values + [0] * (len(EVENTS) - len(values))

    trigger = "Program termination" if termination else "--dump-after=suite::runner::trace_unit"
    check(one("desc: Trigger:").startswith(trigger), path)
    check(one("part:") == str(part), path)
    check(one("events:").split() == EVENTS, path)
    values = counters("summary:")
    check(values == counters("totals:"), path)
    check(not any(values) if termination else values[0] > 0, path)
    return dict(zip(EVENTS, values))


def collect(binary, focus, root):
    queries = (["build"] + SERIAL if focus != "batch" else []) + (
        BATCH if focus != "matrix" else []
    )
    expected = {(focus, case, query) for case in CASES[focus] for query in queries}
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        events = Path(tmp) / "events"
        cmd = ["valgrind", *OPTIONS, f"--callgrind-out-file={events}", str(binary),
               "--fixed-work", "--focus", focus, *CASES[focus]]
        run = subprocess.run(cmd, capture_output=True, text=True)
        if run.returncode:
            raise RuntimeError(run.stderr)
        reader = csv.DictReader(io.StringIO(run.stdout), delimiter="\t")
        rows = list(reader)
        check(reader.fieldnames == KEY, focus)
        check(len(rows) == len(expected) == len(list(Path(tmp).glob("events.*"))), focus)
        check({tuple(row[k] for k in KEY[:3]) for row in rows} == expected, focus)
        decode(events, len(rows) + 1, termination=True)
        totals = {k: 0 for k in EVENTS}
        for i, row in enumerate(rows, 1):
            check(int(row["units"]) > 0 and re.fullmatch("[0-9a-f]{16}", row["proof"]), row)
            row.update(decode(Path(tmp) / f"events.{i}", i))
            for k in EVENTS:
                totals[k] += row[k]
        collected = re.findall(r"Collected\s*:\s*([0-9 ]+)", run.stderr)
        check(len(collected) == 1 and list(map(int, collected[0].split())) ==
              list(totals.values()), f"Event totals disagree for {focus}")
        return rows


def write(path, rows):
    with path.open("w", newline="") as f:
        writer = csv.DictWriter(f, rows[0].keys(), delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def compare(base, final):
    check(len(base) == len(final), "Unpaired rows")
    pairs = []
    for a, b in zip(base, final):
        key = {k: a[k] for k in KEY}
        check(key == {k: b[k] for k in KEY}, f"Different work: {a}, {b}")
        values = dict(key)
        for event in EVENTS:
            values["base_" + event] = a[event]
            values["final_" + event] = b[event]
        pairs.append(values)
    return pairs


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("base", type=Path)
    p.add_argument("final", type=Path)
    p.add_argument("out", type=Path)
    args = p.parse_args()
    args.out.mkdir(parents=True)
    for setting in ("MATCHER_BENCH_QUERY", "MATCHER_BENCH_SAMPLE_MS"):
        os.environ.pop(setting, None)
    bins = [args.base.resolve(), args.final.resolve()]
    with (args.out / "run.txt").open("w") as f:
        print(subprocess.check_output(["valgrind", "--version"], text=True).strip(), file=f)
        print(*OPTIONS, file=f)
        for name, path in zip(("base", "final"), bins):
            print(name, "sha256", hashlib.sha256(path.read_bytes()).hexdigest(), file=f)
    pairs = []
    for focus in CASES:
        rows = compare(*(collect(path, focus, args.out) for path in bins))
        print(focus, len(rows), "matched rows", flush=True)
        pairs.extend(rows)
    write(args.out / "events.tsv", pairs)


if __name__ == "__main__":
    main()
