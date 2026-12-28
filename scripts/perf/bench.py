"""Run a Matcher benchmark tier and compare it with a compatible reference."""

import argparse
import csv
import hashlib
import io
import json
import math
import os
import platform
import statistics
import subprocess
import tempfile
from datetime import datetime, timezone
from pathlib import Path

import prepare_bench

ROOT = prepare_bench.ROOT
RECORDS = ROOT / "scripts/bench_records"
KEY = ("suite", "case", "query")
FIELDS = (*KEY, "ns", "proof", "samples")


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
    manifests = [
        ROOT / p
        for p in (
            "Cargo.toml",
            "Cargo.lock",
            "matcher_rs/Cargo.toml",
            "matcher_rs/build.rs",
        )
    ]
    return digest(manifests + files("matcher_rs/src") + files("matcher_rs/process_map"))


def cpu_model():
    if platform.system() == "Darwin":
        return capture("sysctl", "-n", "machdep.cpu.brand_string")
    if Path("/proc/cpuinfo").exists():
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                return line.partition(":")[2].strip()
    return platform.processor()


def workload(runner):
    data = files("target/bench-data")
    if not data:
        raise ValueError("Benchmark data missing")
    inputs = {
        "benches_sha256": digest(files("matcher_rs/benches")),
        "data_sha256": digest(data),
        "prepare_sha256": digest([Path(prepare_bench.__file__).resolve()]),
        "lock_sha256": digest([ROOT / "Cargo.lock"]),
        "rustc": capture("rustc", "-Vv"),
        "backend": runner,
        "backend_version": capture(runner, "--version"),
        "cpu_model": cpu_model(),
        "build_config": digest(
            [
                ROOT / "Cargo.toml",
                ROOT / "matcher_rs/Cargo.toml",
                Path(__file__).resolve(),
            ]
            + list((ROOT / ".cargo").glob("config*"))
        ),
        "cargo_env": {
            k: v
            for k, v in os.environ.items()
            if k.startswith("CARGO_PROFILE_") or k == "CARGO_BUILD_TARGET"
        },
        "query": os.environ.get("MATCHER_BENCH_QUERY"),
        "sample_ms": os.environ.get("MATCHER_BENCH_SAMPLE_MS"),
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
        if not math.isfinite(value) or value <= 0:
            raise ValueError(f"Invalid measurement: {row}")
        samples = json.loads(row["samples"])
        if (
            not isinstance(samples, list)
            or len(samples) != 5
            or not all(
                type(x) in (int, float) and math.isfinite(x) and x >= 0 for x in samples
            )
            or not math.isclose(value, statistics.median(samples), abs_tol=0.000051)
        ):
            raise ValueError(f"Invalid samples for {key}")
        rows[key] = (value, row["proof"], samples)
    if not rows:
        raise ValueError("Empty benchmark results")
    return rows


def previous(directory, inputs=None):
    runs = sorted(
        p
        for p in directory.iterdir()
        if p.is_dir()
        and not p.name.startswith(".")
        and (p / "metadata.json").is_file()
        and (p / "results.tsv").is_file()
    )
    fallback = None
    for last in reversed(runs):
        metadata = json.loads((last / "metadata.json").read_text())
        if inputs is None or metadata.get("workload") == inputs:
            if metadata.get("calibrated"):
                fallback = last, metadata
                break
            if fallback is None:
                fallback = last, metadata
    if fallback is None:
        return None, None, None
    last, metadata = fallback
    return last, metadata, parse((last / "results.tsv").read_text())


def compare(rows, prior, compatible):
    if prior is None or not compatible:
        return {}
    if rows.keys() != prior.keys():
        raise ValueError(
            "Benchmark keys changed with the same workload; baseline not updated"
        )
    for key, (_, proof, _) in rows.items():
        if proof != prior[key][1]:
            raise ValueError(f"Proof changed for {key}; baseline not updated")
    return {
        key: (value / prior[key][0] - 1) * 100
        for key, (value, _, _) in rows.items()
        if prior[key][0] != 0
    }


def calibrate(runs):
    """Keep one median per process so MAD measures run-to-run drift."""
    if len(runs) != 5:
        raise ValueError("Calibration requires five suite runs")
    first = runs[0]
    for rows in runs[1:]:
        compare(rows, first, True)
    result = {}
    for key, (_, proof, _) in first.items():
        samples = [rows[key][0] for rows in runs]
        result[key] = statistics.median(samples), proof, samples
    return result


def unit(query):
    if query == "build":
        return "ns/build"
    return "ns/op" if query in {"text", "reduce", "emit"} else "ns/doc"


def noise(row):
    median, _, samples = row
    return (
        statistics.median(abs(x - median) for x in samples) * 100 / median
        if median
        else 0
    )


def signal(key, rows, prior, deltas):
    if key not in deltas:
        return ""
    # Screen only disjoint observed ranges. These are not confidence intervals.
    current, reference = rows[key][2], prior[key][2]
    if min(current) > max(reference):
        return "check slower"
    if max(current) < min(reference):
        return "check faster"
    return "uncertain"


def write_report(out, rows, deltas, metadata, prior=None):
    with (out / "results.tsv").open("w", newline="") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(FIELDS)
        writer.writerows((*key, *rows[key]) for key in sorted(rows))
    with (out / "comparison.tsv").open("w", newline="") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(
            (
                *KEY,
                "unit",
                "value",
                "previous",
                "proof",
                "delta_ns",
                "delta_pct",
                "mad_pct",
                "signal",
            )
        )
        for key, (value, proof, samples) in sorted(rows.items()):
            mad = noise(rows[key])
            writer.writerow(
                (
                    *key,
                    unit(key[2]),
                    value,
                    prior[key][0] if prior else "",
                    proof,
                    f"{value - prior[key][0]:+.4f}" if prior else "",
                    f"{deltas[key]:+.4f}" if key in deltas else "",
                    f"{mad:.4f}",
                    signal(key, rows, prior, deltas),
                )
            )
    lines = [
        f"# Matcher benchmark · {metadata['tier']}",
        "",
        metadata["comparison"],
        "",
        "Positive deltas mean more time. Confirm flagged changes with `just bench-pair`.",
        "",
        "Pinned reference. MAD across five process medians."
        if metadata.get("calibrated")
        else "MAD within one process.",
        "",
        "## Median delta by suite and query",
        "",
        "| Suite | Query | Cases | Delta |",
        "|---|---|---:|---:|",
    ]
    groups = {}
    for (suite, _, query), delta in deltas.items():
        groups.setdefault((suite, query), []).append(delta)
    for (suite, query), values in sorted(groups.items()):
        lines.append(
            f"| {suite} | {query} | {len(values)} | {statistics.median(values):+.2f}% |"
        )
    if not groups:
        lines.append("| — | — | 0 | — |")
    lines += [
        "",
        "## Scenarios",
        "",
        "| Suite | Case | Query | Unit | Value | Reference | Δ ns | Delta | Signal |",
        "|---|---|---|---|---:|---:|---:|---:|---|",
    ]
    for key, (value, _, samples) in sorted(rows.items()):
        delta = f"{deltas[key]:+.2f}%" if key in deltas else "—"
        old = f"{prior[key][0]:,.2f}" if prior else "—"
        change = f"{value - prior[key][0]:+.3f}" if prior else "—"
        lines.append(
            f"| {' | '.join(key)} | {unit(key[2])} | {value:,.2f} | {old} | {change} | {delta} | {signal(key, rows, prior, deltas)} |"
        )
    (out / "report.md").write_text("\n".join(lines) + "\n")
    (out / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--tier", choices=("quick", "standard", "full"), default="standard"
    )
    parser.add_argument(
        "--calibrate",
        action="store_true",
        help="Pin a reference from five independent suite processes",
    )
    parser.add_argument("--runner", default="cargo")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target")
    parser.add_argument(
        "--baseline", type=Path, help="Compatible benchmark record directory"
    )
    args = parser.parse_args()
    prepare_bench.prepare()
    source = source_hash()
    inputs = workload(args.runner)
    directory = RECORDS / args.tier
    directory.mkdir(parents=True, exist_ok=True)
    if args.baseline:
        last = args.baseline.resolve()
        meta = json.loads((last / "metadata.json").read_text())
        if meta["workload"] != inputs or meta["tier"] != args.tier:
            raise ValueError("Baseline workload or tier mismatch")
        old_rows = parse((last / "results.tsv").read_text())
    else:
        last, _, old_rows = previous(directory, inputs)
    compatible = old_rows is not None
    env = dict(
        os.environ,
        CARGO_TARGET_DIR=str(args.target_dir.resolve()),
        MATCHER_BENCH_DATA=str(ROOT / "target/bench-data"),
    )
    outputs = []
    for _ in range(5 if args.calibrate else 1):
        result = run(
            args.runner,
            "bench",
            "--locked",
            "-p",
            "matcher_rs",
            "--bench",
            "suite",
            "--",
            "--tier",
            args.tier,
            env=env,
            stdout=subprocess.PIPE,
            text=True,
        )
        outputs.append(result.stdout)
    rows = (
        calibrate([parse(output) for output in outputs])
        if args.calibrate
        else parse(outputs[0])
    )
    if source != source_hash() or inputs != workload(args.runner):
        raise ValueError(
            "Sources or workload changed during the run; baseline not updated"
        )
    deltas = compare(rows, old_rows, compatible)
    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%d_%H-%M-%S_%f")
    has_runs = any(
        p.is_dir() and not p.name.startswith(".") for p in directory.iterdir()
    )
    label = (
        f"Compared with {last.name}."
        if compatible
        else (
            "New baseline: no compatible workload."
            if has_runs
            else "New baseline: first successful run."
        )
    )
    metadata = {
        "tier": args.tier,
        "timestamp_utc": stamp,
        "calibrated": args.calibrate,
        "revision": capture("git", "rev-parse", "HEAD"),
        "dirty": bool(capture("git", "status", "--porcelain")),
        "source_sha256": source,
        "workload": inputs,
        "comparison": label,
    }
    out = directory / stamp
    with tempfile.TemporaryDirectory(prefix=".pending-", dir=directory) as tmp:
        staging = Path(tmp)
        write_report(staging, rows, deltas, metadata, old_rows)
        if args.calibrate:
            for i, output in enumerate(outputs, 1):
                (staging / f"run-{i}.tsv").write_text(output)
        staging.rename(out)
    print(f"{label} Report: {out / 'report.md'}")


if __name__ == "__main__":
    main()
