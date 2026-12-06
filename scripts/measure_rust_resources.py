#!/usr/bin/env python3
"""Run the Rust resource probe with DHAT and separate process peak RSS."""

from __future__ import annotations

import argparse
from dataclasses import asdict, dataclass
import datetime as dt
import json
import os
import platform
import re
import shlex
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
from compare_rust_matrix import cargo_binary, selected_toolchain


@dataclass(frozen=True)
class Cell:
    plan: str
    scenario: str
    phase: str
    rules: int
    workers: int
    query: str


def run(
    command: list[str],
    *,
    cwd: Path = ROOT,
    env: dict[str, str] | None = None,
    check: bool = True,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=check)


def parse_probe(stdout: str) -> dict[str, int | None]:
    lines = [line.split("\t") for line in stdout.splitlines()]
    values = next((row for row in lines if len(row) == 5 and row[0].isdigit()), None)
    if values is None:
        raise ValueError(f"could not find five-column probe result in stdout: {stdout!r}")
    return {
        "index_heap_bytes": int(values[0]),
        "retained_bytes": None if values[1] == "NA" else int(values[1]),
        "peak_bytes": None if values[2] == "NA" else int(values[2]),
        "allocation_count": None if values[3] == "NA" else int(values[3]),
        "allocated_bytes": None if values[4] == "NA" else int(values[4]),
    }


def parse_rss(stderr: str, system: str) -> int:
    if system == "Darwin":
        match = re.search(r"^\s*(\d+)\s+maximum resident set size", stderr, re.M | re.I)
        if match:
            return int(match.group(1))
    match = re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)", stderr, re.I)
    if match:
        return int(match.group(1)) * 1024
    raise ValueError(f"peak RSS not found in /usr/bin/time output: {stderr!r}")


def check_parsers() -> None:
    sample = (
        "index_heap_bytes\tretained_bytes\tpeak_bytes\tallocation_count\tallocated_bytes\n"
        "4\t5\t6\t7\t8\n"
    )
    stats = parse_probe(sample)
    assert stats["allocation_count"] == 7
    assert parse_rss("\t12345  maximum resident set size\n", "Darwin") == 12345
    assert parse_rss("Maximum resident set size (kbytes): 12\n", "Linux") == 12288


def matrix(quick: bool) -> list[Cell]:
    if quick:
        return [
            Cell(plan, "dictionary", "build", 1_000, 0, "all")
            for plan in ("fixed", "default", "combined-literal")
        ] + [
            Cell(plan, "dictionary", "cold", 1_000, 1, "all")
            for plan in ("fixed", "default", "combined-literal")
        ]

    cells: list[Cell] = []
    for plan in ("fixed", "default", "combined-literal"):
        for rules in (10_000, 100_000):
            cells.append(Cell(plan, "dictionary", "build", rules, 0, "all"))
            for workers in (1, 4):
                for phase in ("cold", "warm"):
                    cells.append(Cell(plan, "dictionary", phase, rules, workers, "all"))
                cells.append(Cell(plan, "dense-dictionary", "tail", rules, workers, "all"))
                if rules == 100_000:
                    for phase in ("cold", "warm"):
                        for query in ("exists", "first"):
                            cells.append(Cell(plan, "dictionary", phase, rules, workers, query))
        if plan in ("fixed", "default"):
            for scenario in ("romanize-early", "romanize-late"):
                cells.append(Cell(plan, scenario, "cold", 1, 1, "first"))
        for rules in (10_000, 100_000):
            for workers in (1, 4):
                cells.append(Cell(plan, "delete", "warm", rules, workers, "all"))
    return cells


def probe_args(cell: Cell, rss: bool) -> list[str]:
    args = [str(getattr(cell, key)) for key in ("scenario", "phase", "rules", "workers", "query")]
    if cell.plan == "fixed":
        args.append("--fixed-plan")
    elif cell.plan == "combined-literal":
        args += [
            "--fixed-plan",
            "--adaptive",
            "--adaptive-state",
            "--literal-queries",
        ]
    if rss:
        args.append("--rss")
    return args


def time_command(executable: str, args: list[str]) -> list[str]:
    if platform.system() == "Darwin":
        return ["/usr/bin/time", "-l", executable, *args]
    if platform.system() == "Linux":
        return ["/usr/bin/time", "-v", executable, *args]
    raise RuntimeError(f"unsupported /usr/bin/time format on {platform.system()}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output",
        type=Path,
        help="result directory (default: target/resource-matrix/<UTC timestamp>)",
    )
    parser.add_argument("--quick", action="store_true", help="run a bounded 1,000-rule smoke matrix")
    parser.add_argument(
        "--dry-run", action="store_true", help="print representative commands without running them"
    )
    parser.add_argument("--self-test", action="store_true", help="check TSV and BSD/GNU time parsers")
    args = parser.parse_args()
    if args.self_test:
        check_parsers()
        print("parser checks passed")
        return 0

    cells = matrix(args.quick)
    stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    output = (args.output or ROOT / "target" / "resource-matrix" / stamp).resolve()
    toolchain = selected_toolchain()
    build_args = (
        "build",
        "--locked",
        "--release",
        "-p",
        "matcher_rs",
        "--example",
        "measure_resources",
        "--features",
        "_resources",
    )
    print(f"Cargo/LLVM toolchain: {toolchain}")
    if cells:
        print(shlex.join(["cargo", f"+{toolchain}", *build_args]))
        print(shlex.join(probe_args(cells[0], False)))
        print(shlex.join(time_command("<cargo-artifact>", probe_args(cells[0], True))))
    if args.dry_run:
        return 0

    env = os.environ.copy()
    env["LC_ALL"] = "C"
    output.mkdir(parents=True, exist_ok=False)
    exe = cargo_binary(toolchain, "measure_resources", *build_args)
    build_command = ["cargo", f"+{toolchain}", *build_args, "--message-format=json"]
    metadata = {
        "created_utc": stamp,
        "repository": str(ROOT),
        "toolchain": toolchain,
        "rustc": run(["rustc", f"+{toolchain}", "-Vv"]).stdout,
        "platform": {
            "system": platform.system(),
            "release": platform.release(),
            "machine": platform.machine(),
            "processor": platform.processor(),
        },
        "backend": "LLVM (Cargo default)",
        "executable": str(exe),
        "git_commit": run(["git", "rev-parse", "HEAD"]).stdout.strip(),
        "git_status": run(["git", "status", "--short", "--branch"]).stdout,
        "quick": args.quick,
        "build_command": build_command,
    }
    (output / "provenance.json").write_text(json.dumps(metadata, indent=2) + "\n")
    with (output / "raw.jsonl").open("w") as raw_file, (output / "results.jsonl").open("w") as result_file:
        total = len(cells) * 2
        run_index = 0
        for cell in cells:
            for mode, rss_only in (("dhat", False), ("rss", True)):
                run_index += 1
                command = (
                    time_command(str(exe), probe_args(cell, True))
                    if rss_only
                    else [str(exe), *probe_args(cell, False)]
                )
                started = time.monotonic()
                completed = run(command, env=env, check=False)
                elapsed = time.monotonic() - started
                record = {
                    "run": run_index,
                    "cell": asdict(cell),
                    "mode": mode,
                    "command": command,
                    "returncode": completed.returncode,
                    "elapsed_seconds": elapsed,
                    "stdout": completed.stdout,
                    "stderr": completed.stderr,
                }
                raw_file.write(json.dumps(record) + "\n")
                raw_file.flush()
                if completed.returncode:
                    raise subprocess.CalledProcessError(completed.returncode, command, completed.stdout, completed.stderr)
                metrics = (
                    parse_probe(completed.stdout)
                    if mode == "dhat"
                    else {"peak_rss_bytes": parse_rss(completed.stderr, platform.system())}
                )
                result_file.write(
                    json.dumps(
                        {
                            "run": run_index,
                            "cell": asdict(cell),
                            "mode": mode,
                            "elapsed_seconds": elapsed,
                            **metrics,
                        }
                    )
                    + "\n"
                )
                result_file.flush()
                print(
                    f"[{run_index}/{total}] {cell.plan} {cell.scenario} {cell.phase} "
                    f"{cell.rules} rules, {cell.workers} workers, {cell.query}, {mode}",
                    flush=True,
                )
    print(f"saved results to {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
