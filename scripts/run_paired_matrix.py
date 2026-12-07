#!/usr/bin/env python3
"""Run the opt-in, same-process default/fixed paired latency matrix.

Use after reviewing the selected cells with:
  python3 scripts/run_paired_matrix.py --help
The default input is target/direct-exists-fixed-paired/summary.json. The output
must be a new directory. Each cell gets 10 rounds of 8 AB/BA pairs; each side
uses one shared iteration count calibrated to at least 15 ms on the slower
plan. Construction order alternates by round. Raw block timings and metadata
  are retained. The sweep is intentionally not part of routine benchmark CLIs.
Rerun with `python3 scripts/run_paired_matrix.py --output target/paired-default-fixed-<new-run-name>` and choose a fresh output directory.
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
import platform
from pathlib import Path
import statistics
import subprocess
from typing import TypedDict

from compare_rust_matrix import cargo_binary, command, relative_interval, selected_toolchain

ROOT = Path(__file__).resolve().parents[1]
SUMMARY = ROOT / "target/direct-exists-fixed-paired/summary.json"


class CellSummary(TypedDict):
    left_median_ns: float
    right_median_ns: float
    left_over_right_median: float
    left_over_right_interval95: list[float]
    left_over_right_round_medians: list[float]


CONTROLS = [
    ("tiny-hit", "exists", "default", "default"),
    ("tiny-hit", "first", "fixed", "fixed"),
    ("tiny-hit", "all-reuse", "default", "default"),
    ("tiny-miss", "exists", "fixed", "fixed"),
    ("normalize-long-ascii-miss", "exists", "fixed", "fixed"),
    ("romanize-early", "first", "fixed", "fixed"),
    ("ascii-dict-1000", "first", "fixed", "fixed"),
    ("cjk-sparse", "first", "default", "default"),
]


def inconclusive_cells(summary_path: Path) -> list[tuple[str, str, str, str]]:
    summary = json.loads(summary_path.read_text(encoding="utf-8"))
    matrix = summary["default"]
    cells = []
    for identity, result in sorted(matrix.items()):
        interval = result.get("paired_ratio_interval95")
        if "/" in identity and interval and interval[1] > 1.01:
            case, query = identity.rsplit("/", 1)
            if query in {"exists", "first", "all-reuse"}:
                cells.append((case, query, "default", "fixed"))
    return cells


def run_cell(binary: Path, cell: tuple[str, str, str, str]) -> str:
    return subprocess.run(
        [str(binary), *cell], cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True
    ).stdout


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def summarize(raw: str) -> CellSummary:
    samples: dict[tuple[int, int], dict[str, float]] = {}
    order = {}
    iterations_seen = set()
    blocks_seen = {}
    for row in csv.DictReader(io.StringIO(raw), delimiter="\t"):
        round_no, pair_no = int(row["round"]), int(row["pair"])
        if row["case"] == "" or int(row["iterations"]) <= 0:
            raise RuntimeError("raw row has invalid case or iteration count")
        key = (round_no, pair_no)
        side = row["side"]
        block = int(row["block"])
        if side not in {"left", "right"} or side in samples.setdefault(key, {}):
            raise RuntimeError("raw pair has a duplicate or invalid side")
        if block not in {1, 2} or block in blocks_seen.setdefault(key, set()):
            raise RuntimeError("raw pair has an invalid or duplicate block")
        blocks_seen[key].add(block)
        iterations_seen.add(int(row["iterations"]))
        samples[key][side] = float(row["elapsed_ns"]) / int(row["iterations"])
        order.setdefault(key, []).append(side)
    if set(samples) != {(r, p) for r in range(1, 11) for p in range(1, 9)}:
        raise RuntimeError("raw output does not contain exactly 10 rounds of 8 pairs")
    if len(iterations_seen) != 1:
        raise RuntimeError("iteration count changed within a cell")
    round_ratios = []
    round_left = []
    round_right = []
    for round_no in range(1, 11):
        ratios, left_ns, right_ns = [], [], []
        for pair_no in range(1, 9):
            key = (round_no, pair_no)
            pair = samples[key]
            expected_order = ["left", "right"] if (round_no + pair_no) % 2 == 1 else ["right", "left"]
            if set(pair) != {"left", "right"} or order[key] != expected_order:
                raise RuntimeError(f"invalid paired order at round {round_no}, pair {pair_no}")
            left_ns.append(pair["left"])
            right_ns.append(pair["right"])
            ratios.append(pair["left"] / pair["right"])
        round_ratios.append(statistics.median(ratios))
        round_left.append(statistics.median(left_ns))
        round_right.append(statistics.median(right_ns))
    ratio = statistics.median(round_ratios)
    return {
        "left_median_ns": statistics.median(round_left),
        "right_median_ns": statistics.median(round_right),
        "left_over_right_median": ratio,
        "left_over_right_interval95": relative_interval(round_ratios),
        "left_over_right_round_medians": round_ratios,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--summary", type=Path, default=SUMMARY, help="prior paired-matrix summary JSON")
    parser.add_argument("--output", type=Path, required=True, help="new directory for raw timings and metadata")
    parser.add_argument("--skip-controls", action="store_true", help="omit A/A noise controls")
    args = parser.parse_args()
    summary_path = args.summary.resolve()
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    toolchain = selected_toolchain()
    binary = cargo_binary(
        toolchain,
        "paired",
        "bench",
        "-p",
        "matcher_rs",
        "--bench",
        "paired",
        "--features",
        "_bench",
        "--locked",
        "--no-run",
    )
    targets = inconclusive_cells(summary_path)
    if not targets:
        raise RuntimeError("the summary contains no eligible throughput cells")
    positive = ("romanize-early", "first", "default", "fixed")
    separate_positive = positive not in targets
    cells = targets + ([positive] if separate_positive else []) + ([] if args.skip_controls else CONTROLS)
    metadata = {
        "summary_source": str(summary_path),
        "summary_sha256": hashlib.sha256(summary_path.read_bytes()).hexdigest(),
        "candidate": command("git", "rev-parse", "HEAD").strip(),
        "candidate_status": command("git", "status", "--porcelain", "--untracked-files=normal"),
        "build": {
            "command": ["cargo", f"+{toolchain}", "bench", "-p", "matcher_rs", "--bench", "paired", "--features", "_bench", "--locked", "--no-run"],
            "binary": str(binary.resolve()),
            "binary_sha256": sha256(binary),
            "source_sha256": {
                str(path.relative_to(ROOT)): sha256(path)
                for path in [
                    ROOT / "Cargo.toml",
                    ROOT / "Cargo.lock",
                    ROOT / "rust-toolchain.toml",
                    ROOT / "matcher_rs/Cargo.toml",
                    ROOT / "matcher_rs/benches/paired.rs",
                    ROOT / "matcher_rs/benches/matrix.rs",
                    ROOT / "matcher_rs/benches/matrix/fixtures.rs",
                    ROOT / "matcher_rs/benches/matrix/outcome.rs",
                    ROOT / "scripts/run_paired_matrix.py",
                ]
            },
        },
        "toolchain": toolchain,
        "rustc": command("rustc", f"+{toolchain}", "--version", "--verbose").strip(),
        "llvm": command("rustc", f"+{toolchain}", "--version", "--verbose").split("LLVM version: ")[-1].strip(),
        "hardware": platform.processor(),
        "platform": platform.platform(),
        "protocol": {"rounds": 10, "pairs_per_round": 8, "target_ms_per_side": 15,
                     "order": "alternating AB/BA pairs", "construction_order": "alternates by round"},
        "selected_cells": [list(cell) for cell in targets],
        "selection_rule": "default entries for exists/first/all-reuse with prior 95% interval upper bound > 1.01",
        "positive_control": list(positive),
        "controls": [] if args.skip_controls else [list(cell) for cell in CONTROLS],
    }
    (out / "metadata.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")
    results = {}
    for index, cell in enumerate(cells, 1):
        name = "__".join(cell)
        print(f"{index}/{len(cells)} {name}", flush=True)
        raw = run_cell(binary, cell)
        reader = csv.DictReader(io.StringIO(raw), delimiter="\t")
        actual_rows = list(reader)
        for row in actual_rows:
            expected_query = f"{cell[1]}:{cell[2]}:{cell[3]}"
            if row["case"] != cell[0] or row["query"] != expected_query or row["plan"] != (cell[2] if row["side"] == "left" else cell[3]):
                raise RuntimeError(f"unexpected case/query/plan in {name}")
        (out / f"{name}.tsv").write_text(raw, encoding="utf-8")
        result = summarize(raw)
        classification: str
        medians: dict[str, float] = {}
        if cell[2] == "default":
            medians["default_median_ns"] = result["left_median_ns"]
            medians["fixed_median_ns"] = result["right_median_ns"]
        else:
            medians["fixed_median_ns"] = result["left_median_ns"]
            medians["default_median_ns"] = result["right_median_ns"]
        if cell in targets:
            low, high = result["left_over_right_interval95"]
            if cell[2:] == ("fixed", "default"):
                low, high = 1 / high, 1 / low
            classification = "regression" if low > 1.01 else "pass" if high <= 1.01 else "inconclusive"
        elif cell == positive and separate_positive:
            classification = "positive-control"
        else:
            classification = "noise-control"
            medians = {}
        results[name] = {"cell": list(cell), **result, **medians, "classification": classification}
    metadata["classification_counts"] = {
        category: sum(value["classification"] == category for value in results.values())
        for category in ("pass", "inconclusive", "regression")
    }
    (out / "metadata.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")
    (out / "summary.json").write_text(json.dumps(results, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
