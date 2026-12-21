#!/usr/bin/env python3
"""Run a Matcher benchmark tier and compare it with its last successful run."""

import argparse
import csv
from datetime import datetime, timezone
import hashlib
import io
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
RECORDS = ROOT / "scripts/bench_records"
KEY = ("suite", "case", "query")
FIELDS = (*KEY, "ns", "proof")


def run(*args, **kwargs):
    return subprocess.run(args, cwd=ROOT, check=True, **kwargs)


def capture(*args):
    return run(*args, stdout=subprocess.PIPE, text=True).stdout.strip()


def digest(paths):
    h = hashlib.sha256()
    for path in sorted(set(paths)):
        h.update(str(path.relative_to(ROOT)).encode() + b"\0")
        h.update(path.read_bytes() + b"\0")
    return h.hexdigest()


def files(directory):
    return [p for p in (ROOT / directory).rglob("*") if p.is_file()]


def source_hash():
    manifests = [ROOT / p for p in ("Cargo.toml", "Cargo.lock", "matcher_rs/Cargo.toml", "matcher_rs/build.rs")]
    return digest(manifests + files("matcher_rs/src") + files("matcher_rs/process_map"))


def workload(runner):
    data = files("target/bench-data")
    if not data:
        raise ValueError("Benchmark data missing")
    inputs = {
        "benches_sha256": digest(files("matcher_rs/benches")),
        "data_sha256": digest(data),
        "prepare_sha256": digest([ROOT / "scripts/prepare_bench.py"]),
        "lock_sha256": digest([ROOT / "Cargo.lock"]),
        "rustc": capture("rustc", "-Vv"),
        "backend": runner,
        "backend_version": capture(runner, "--version"),
        "parallel": True,
        "rayon_threads": os.environ.get("RAYON_NUM_THREADS", "default"),
        "rustflags": os.environ.get("RUSTFLAGS", ""),
        "encoded_rustflags": os.environ.get("CARGO_ENCODED_RUSTFLAGS", ""),
        "platform": platform.platform(),
        "machine": platform.machine(),
        "cpu_count": os.cpu_count(),
    }
    return inputs


def parse(stdout):
    reader = csv.DictReader(io.StringIO(stdout), delimiter="\t")
    if tuple(reader.fieldnames or ()) != FIELDS:
        raise ValueError(f"Invalid benchmark header: {reader.fieldnames}")
    rows = {}
    for row in reader:
        key = tuple(row[k] for k in KEY)
        if not all(key) or key in rows or None in row or not row["proof"]:
            raise ValueError(f"Invalid benchmark row: {row}")
        value = float(row["ns"])
        if not math.isfinite(value) or value < 0 or (value == 0 and key[2] != "heap_bytes"):
            raise ValueError(f"Invalid measurement: {row}")
        rows[key] = (value, row["proof"])
    if not rows:
        raise ValueError("Empty benchmark results")
    return rows


def previous(directory, inputs=None):
    runs = sorted(p for p in directory.iterdir() if p.is_dir() and not p.name.startswith(".")
                  and (p / "metadata.json").is_file() and (p / "results.tsv").is_file())
    if not runs:
        return None, None, None
    for last in reversed(runs):
        metadata = json.loads((last / "metadata.json").read_text())
        if inputs is None or metadata.get("workload") == inputs:
            return last, metadata, parse((last / "results.tsv").read_text())
    return None, None, None


def compare(rows, prior, compatible):
    if prior is None or not compatible:
        return {}
    if rows.keys() != prior.keys():
        raise ValueError("Benchmark keys changed with the same workload; baseline not updated")
    for key, (_, proof) in rows.items():
        if proof != prior[key][1]:
            raise ValueError(f"Proof changed for {key}; baseline not updated")
    return {key: (value / prior[key][0] - 1) * 100 for key, (value, _) in rows.items()
            if prior[key][0] != 0}


def unit(query):
    if query == "heap_bytes":
        return "bytes"
    if query == "build":
        return "ns/build"
    return "ns/op" if query in {"text", "reduce", "emit"} else "ns/doc"


def write_report(out, rows, deltas, metadata, prior=None):
    with (out / "results.tsv").open("w", newline="") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(FIELDS)
        writer.writerows((*key, *rows[key]) for key in sorted(rows))
    with (out / "comparison.tsv").open("w", newline="") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow((*KEY, "unit", "value", "previous", "proof", "delta_pct"))
        for key, (value, proof) in sorted(rows.items()):
            writer.writerow((*key, unit(key[2]), value, prior[key][0] if prior else "", proof,
                             f"{deltas[key]:+.4f}" if key in deltas else ""))
    lines = [f"# Matcher benchmark · {metadata['tier']}", "", metadata["comparison"], "",
             "Positive deltas mean more time or memory than the previous run.", "",
             "## Median delta by suite and query", "", "| Suite | Query | Cases | Delta |",
             "|---|---|---:|---:|"]
    groups = {}
    for (suite, _, query), delta in deltas.items():
        groups.setdefault((suite, query), []).append(delta)
    for (suite, query), values in sorted(groups.items()):
        lines.append(f"| {suite} | {query} | {len(values)} | {statistics.median(values):+.2f}% |")
    if not groups:
        lines.append("| — | — | 0 | — |")
    lines += ["", "## Scenarios", "", "| Suite | Case | Query | Unit | Value | Previous | Delta |",
              "|---|---|---|---|---:|---:|---:|"]
    for key, (value, _) in sorted(rows.items()):
        delta = f"{deltas[key]:+.2f}%" if key in deltas else "—"
        old = f"{prior[key][0]:,.2f}" if prior else "—"
        lines.append(f"| {' | '.join(key)} | {unit(key[2])} | {value:,.2f} | {old} | {delta} |")
    (out / "report.md").write_text("\n".join(lines) + "\n")
    (out / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tier", choices=("quick", "standard", "full"), default="standard")
    parser.add_argument("--runner", default="cargo")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target")
    args = parser.parse_args()
    run("python3", "scripts/prepare_bench.py")
    source = source_hash()
    inputs = workload(args.runner)
    directory = RECORDS / args.tier
    directory.mkdir(parents=True, exist_ok=True)
    last, _, old_rows = previous(directory, inputs)
    compatible = old_rows is not None
    env = dict(os.environ, CARGO_TARGET_DIR=str(args.target_dir.resolve()),
               MATCHER_BENCH_DATA=str(ROOT / "target/bench-data"))
    stdout = run(args.runner, "bench", "-p", "matcher_rs", "--features", "parallel,diagnostics", "--bench",
                 "suite", "--", "--tier", args.tier, env=env, stdout=subprocess.PIPE, text=True).stdout
    rows = parse(stdout)
    if source != source_hash() or inputs != workload(args.runner):
        raise ValueError("Sources or workload changed during the run; baseline not updated")
    deltas = compare(rows, old_rows, compatible)
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%d_%H-%M-%S_%f")
    has_runs = any(p.is_dir() and not p.name.startswith(".") for p in directory.iterdir())
    label = f"Compared with {last.name}." if compatible else (
        "New baseline: no compatible workload." if has_runs else "New baseline: first successful run.")
    metadata = {"tier": args.tier, "timestamp_utc": stamp, "revision": capture("git", "rev-parse", "HEAD"),
                "dirty": bool(capture("git", "status", "--porcelain")), "source_sha256": source,
                "workload": inputs, "comparison": label}
    out = directory / stamp
    with tempfile.TemporaryDirectory(prefix=".pending-", dir=directory) as tmp:
        staging = Path(tmp)
        write_report(staging, rows, deltas, metadata, old_rows)
        staging.rename(out)
    print(f"{label} Report: {out / 'report.md'}")


if __name__ == "__main__":
    main()
