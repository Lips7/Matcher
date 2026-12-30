#!/usr/bin/env python3
"""Validate archived held-panel proof TSVs without loading corpus text."""
from __future__ import annotations

import argparse
import csv
import hashlib
import re
import sys
from collections import defaultdict
from pathlib import Path
from typing import NoReturn

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "source"
SOURCES = ("git", "gtk", "vim", "pyo", "jni")
STAGE_VARIANTS = {
    "probe": ("aa","views11","bounds11","mask11"),
    "wider": ("aa","stream11","labels11"),
    "thresholds": ("aa","rank11"),
    "positions": ("aa","recipes11","compact11"),
    "scanner": ("aa","combined11"),
    "choice": ("aa","adaptive11"),
}
STAGE_SAMPLING = {k: (2, 4) for k in STAGE_VARIANTS}
RUN_RE = re.compile(r"^held-(git|gtk|vim|pyo|jni)-([a-z0-9]+)\.tsv$")
FIELDS = (
    "cell", "cpu", "passes", "units_per_pass", "proof", "block", "slot",
    "side", "cpu_ns", "wall_ns", "pair",
)


def fail(message: str) -> NoReturn:
    raise ValueError(message)


def check_source_manifest() -> None:
    manifest = SOURCE / "manifest.sha256"
    for line in manifest.read_text(encoding="utf-8").splitlines():
        digest, name = line.split("  ", 1)
        path = SOURCE / name
        if not path.is_file():
            fail(f"source manifest file missing: {path}")
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        if actual != digest:
            fail(f"source manifest hash mismatch: {path}")


def load_expected() -> dict[str, dict[str, tuple[int, str]]]:
    expected: dict[str, dict[str, tuple[int, str]]] = {f"held-{s}": {} for s in SOURCES}
    with (SOURCE / "expected.tsv").open(encoding="utf-8", newline="") as stream:
        rows = csv.DictReader(stream, delimiter="\t")
        if rows.fieldnames != ["panel", "cell", "units_per_pass", "proof"]:
            fail("unexpected expected.tsv header")
        for row in rows:
            panel, cell = row["panel"], row["cell"]
            if panel not in expected or cell in expected[panel]:
                fail(f"duplicate or unknown expected cell: {panel} {cell}")
            if not re.fullmatch(r"[0-9a-f]{16}", row["proof"]):
                fail(f"malformed expected proof: {panel} {cell}")
            expected[panel][cell] = (int(row["units_per_pass"]), row["proof"])
    if any(len(cells) != 40 for cells in expected.values()):
        fail("expected proof table must have 40 cells in each of five panels")
    all_cells = set().union(*(set(cells) for cells in expected.values()))
    if len(all_cells) != 200:
        fail(f"expected proof table has {len(all_cells)} unique cells, expected 200")
    return expected


def read_run(path: Path, panel: str, expected: dict[str, tuple[int, str]]):
    by_block: dict[tuple[str, int, int], list[dict[str, str]]] = defaultdict(list)
    signatures: dict[str, tuple[int, int, str]] = {}
    with path.open(encoding="utf-8", newline="") as stream:
        rows = csv.DictReader(stream, delimiter="\t")
        if rows.fieldnames != list(FIELDS):
            fail(f"{path}: unexpected TSV header")
        for row in rows:
            cell = row["cell"]
            if cell not in expected:
                fail(f"{path}: unregistered cell {cell}")
            try:
                cpu, passes = int(row["cpu"]), int(row["passes"])
                units, block, slot = int(row["units_per_pass"]), int(row["block"]), int(row["slot"])
                side, cpu_ns, wall_ns, pair = int(row["side"]), int(row["cpu_ns"]), int(row["wall_ns"]), int(row["pair"])
            except ValueError as error:
                fail(f"{path}: noninteger run field for {cell}: {error}")
            proof = row["proof"]
            if (units, proof) != expected[cell]:
                fail(f"{path}: expected proof/units {expected[cell]}, got {(units, proof)} for {cell}")
            if passes < 1 or side not in (0, 1) or min(cpu_ns, wall_ns) <= 0 or min(block, pair, slot) < 0:
                fail(f"{path}: invalid sample metadata for {cell}")
            signature = (cpu, units, proof)
            if cell in signatures and signatures[cell] != signature:
                fail(f"{path}: changing CPU, units or proof for {cell}")
            signatures[cell] = signature
            by_block[(cell, pair, block)].append(row)

    if set(signatures) != set(expected):
        missing = sorted(set(expected) - set(signatures))
        fail(f"{path}: expected exactly 40 cells; missing {missing[:4]}")

    schedules: dict[str, tuple[tuple[int, int, str], ...]] = {}
    for cell in expected:
        block_rows = sorted(
            ((pair, block, rows) for (name, pair, block), rows in by_block.items() if name == cell),
            key=lambda item: (item[0], item[1]),
        )
        if not block_rows:
            fail(f"{path}: no sample blocks for {cell}")
        pair_ids = sorted({pair for pair, _, _ in block_rows})
        if pair_ids != list(range(len(pair_ids))):
            fail(f"{path}: missing or noncontiguous pair ids for {cell}")
        blocks_per_pair = len([1 for pair, _, _ in block_rows if pair == 0])
        if blocks_per_pair < 2:
            fail(f"{path}: fewer than two blocks per pair for {cell}")
        layout = []
        for pair, block, rows in block_rows:
            expected_block = pair * blocks_per_pair + (block % blocks_per_pair)
            if block != expected_block or block // blocks_per_pair != pair:
                fail(f"{path}: inconsistent pair/block numbering for {cell}")
            if len(rows) != 4 or [int(row["slot"]) for row in rows] != [0, 1, 2, 3]:
                fail(f"{path}: incomplete block for {cell}, pair {pair}, block {block}")
            if len({row["passes"] for row in rows}) != 1:
                fail(f"{path}: changed passes within block for {cell}")
            order = "".join(row["side"] for row in rows)
            if order not in ("0110", "1001"):
                fail(f"{path}: invalid paired order for {cell}, block {block}")
            layout.append((pair, block, order))
        if len(block_rows) != len(pair_ids) * blocks_per_pair:
            fail(f"{path}: incomplete block schedule for {cell}")
        schedules[cell] = tuple(layout)

    if len({signature[0] for signature in signatures.values()}) != 1:
        fail(f"{path}: mixed CPU ids")
    if len(set(schedules.values())) != 1:
        fail(f"{path}: cells have different paired block schedules")
    return next(iter(signatures.values()))[0], next(iter(schedules.values())), signatures


def stage_variants(root: Path, explicit: str | None) -> tuple[str, ...] | None:
    stage = explicit or (root.parent.name if root.name == "runs" else root.name)
    if stage not in STAGE_VARIANTS:
        return None
    return STAGE_VARIANTS[stage]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--runs-root", type=Path, required=True, help="directory containing held-*.tsv files")
    parser.add_argument("--stage", choices=tuple(STAGE_VARIANTS), help="expected full role set; inferred from runs-root otherwise")
    parser.add_argument("--allow-partial", action="store_true", help="validate finished files and report absent panels/roles")
    args = parser.parse_args()
    root = args.runs_root.resolve()
    if not root.is_dir():
        fail(f"runs root is not a directory: {root}")

    check_source_manifest()
    expected = load_expected()
    variants = stage_variants(root, args.stage)
    stage = args.stage or (root.parent.name if root.name == "runs" else root.name)
    files: dict[str, dict[str, Path]] = defaultdict(dict)
    unfinished = []
    for path in sorted(root.glob("held-*.tsv")):
        match = RUN_RE.fullmatch(path.name)
        if not match:
            fail(f"unrecognized held TSV filename: {path.name}")
        source, variant = match.groups()
        done = path.with_suffix(".done")
        if not done.is_file():
            unfinished.append(path.name)
            continue
        panel = f"held-{source}"
        if variant in files[panel]:
            fail(f"duplicate run for {panel} {variant}")
        files[panel][variant] = path
    if unfinished and not args.allow_partial:
        fail(f"TSVs without completion markers: {', '.join(unfinished)}")
    if not any(files.values()):
        fail(f"no completed held TSVs under {root}")

    observed_variants = {variant for panel_runs in files.values() for variant in panel_runs}
    expected_variants = set(variants) if variants else observed_variants
    unknown = observed_variants - expected_variants if variants else set()
    if unknown:
        fail(f"unexpected run variants for this stage: {sorted(unknown)}")

    errors = []
    parsed: dict[tuple[str, str], tuple[int, tuple, dict[str, tuple[int, int, str]]]] = {}
    for panel, panel_expected in expected.items():
        for variant in sorted(expected_variants):
            path = files.get(panel, {}).get(variant)
            if path is None:
                errors.append(f"missing {panel}-{variant}.tsv")
                continue
            cpu, layout, signatures = read_run(path, panel, panel_expected)
            if stage in STAGE_SAMPLING:
                pairs, blocks = STAGE_SAMPLING[stage]
                actual_pairs = len({pair for pair, _, _ in layout})
                actual_blocks = len(layout) // actual_pairs
                if (actual_pairs, actual_blocks) != (pairs, blocks):
                    fail(f"{path}: expected {pairs} pairs × {blocks} blocks, got {actual_pairs} × {actual_blocks}")
            parsed[(panel, variant)] = (cpu, layout, signatures)
            print(f"OK {path.name}: 40/40 cells, cpu={cpu}, {len(layout)} blocks/cell")

    # Compare every candidate panel with the same panel's AA control.
    for (panel, variant), sample in parsed.items():
        if variant == "aa":
            continue
        control = parsed.get((panel, "aa"))
        if control is None:
            errors.append(f"unpaired {panel}-{variant}: AA control is missing")
            continue
        if sample != control:
            errors.append(f"{panel}-{variant} differs from its AA CPU/schedule/proofs")

    for variant in sorted(expected_variants):
        present = sum(variant in panel_runs for panel_runs in files.values())
        print(f"coverage {variant}: {present}/5 panels, {present * 40}/200 registered cells")

    if errors:
        if args.allow_partial:
            for error in errors:
                print(f"INCOMPLETE {error}", file=sys.stderr)
        else:
            for error in errors:
                print(f"ERROR {error}", file=sys.stderr)
            return 2
    elif variants:
        print(f"FULL {root}: {len(variants)} run variants each cover all 200 registered cells")
    else:
        print(f"PARTIAL OK {root}: all completed files match registered proofs and controls")
    if unfinished:
        print(f"ignored unfinished TSVs: {', '.join(unfinished)}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, KeyError) as error:
        print(f"ERROR {error}", file=sys.stderr)
        raise SystemExit(2)
