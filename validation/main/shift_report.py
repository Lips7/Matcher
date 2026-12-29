#!/usr/bin/env python3
"""Summarize completed shift trial runs by length, API, rank, size, and language."""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path
import re
import sys

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "scripts/perf"))
import native_report as native  # noqa: E402

PANELS = ("short", "medium", "batch")
CASE = re.compile(r"^(?P<language>.+)-(?P<length>short|medium)-rank(?P<rank>\d+)n(?P<size>\d+)$")


@dataclass(frozen=True)
class Observation:
    cell: str
    panel: str
    pairs: list[tuple[float, float]]
    baseline: tuple[int, tuple[float, float]]
    noise: tuple[float, float]
    language: str
    length: str
    rank: str
    size: str
    api: str


def dimensions(cell: str, panel: str) -> dict[str, str]:
    query = cell.partition("@")[0]
    parts = query.split("/")
    if len(parts) != 3 or parts[0] != "external":
        raise ValueError(f"unexpected shift cell: {cell}")
    case, api = parts[1], parts[2]
    match = CASE.fullmatch(case)
    if not match:
        raise ValueError(f"unexpected shift case: {case}")
    result = match.groupdict()
    if panel != "batch" and result["length"] != panel:
        raise ValueError(f"{panel} panel contains {result['length']} case: {cell}")
    return {**result, "api": api}


def read_panel(root: Path, panel: str, variant: str, include_in_progress: bool) -> tuple[list[Observation], str]:
    runs = root / "runs"
    control_path = runs / f"shift-{panel}-aa.tsv"
    sample_path = runs / f"shift-{panel}-{variant}.tsv"
    control_done = control_path.is_file()
    sample_done = sample_path.is_file()
    if not control_path.is_file() or not sample_path.is_file():
        return [], "missing run or A/A control"
    if not (control_done and sample_done) and not include_in_progress:
        return [], "unmarked/in progress"

    control_base: dict = {}
    sample_base: dict = {}
    try:
        control = native.read(control_path, baselines=control_base)
        sample = native.read(sample_path, baselines=sample_base)
        noise = native.drift(control)
    except (OSError, ValueError, KeyError) as error:
        return [], f"invalid or partial TSV ({error})"
    common = control.keys() & sample.keys()
    if not common:
        return [], "no cells shared with A/A control"
    if control_done and sample_done and control.keys() != sample.keys():
        return [], "completed sample differs from A/A cell set"
    observations = []
    for cell in sorted(common):
        if len(control[cell]) != len(sample[cell]):
            if control_done and sample_done:
                return [], f"completed pair count differs for {cell}"
            continue
        if control_base[cell][0] != sample_base[cell][0]:
            return [], f"units_per_pass differs for {cell}"
        try:
            meta = dimensions(cell, panel)
        except ValueError as error:
            return [], str(error)
        observations.append(
            Observation(cell, panel, sample[cell], sample_base[cell], noise, **meta)
        )
    if not observations:
        return [], "no complete paired cells"
    state = "complete" if control_done and sample_done else "partial"
    return observations, state


def summarize(rows: list[Observation]) -> tuple[int, int, float, float, float, float, Counter]:
    samples = {row.cell: row.pairs for row in rows}
    baselines = {row.cell: row.baseline for row in rows}
    fixtures, cells, equal_cpu, equal_wall, _, _ = native.summarize(samples, (0.0, 0.0))
    weighted_cpu, weighted_wall, _, _ = native.cost_mix(samples, baselines, replay=False)
    flags = Counter(
        native.direction(row.pairs, row.noise)
        for row in rows
    )
    return fixtures, cells, equal_cpu, equal_wall, weighted_cpu, weighted_wall, flags


def render_group(variant: str, label: str, rows: list[Observation]) -> str:
    fixtures, cells, ecpu, ewall, wcpu, wwall, flags = summarize(rows)
    panels = ",".join(sorted({row.panel for row in rows}))
    return (
        f"{variant}\t{label}\t{panels}\t{fixtures}\t{cells}\t"
        f"{ecpu:+.2%}\t{ewall:+.2%}\t{wcpu:+.2%}\t{wwall:+.2%}\t"
        f"{flags[-1]}\t{flags[1]}\t{flags[0]}"
    )


def report(root: Path, include_in_progress: bool) -> None:
    runs = root / "runs"
    variants = set()
    for panel in PANELS:
        prefix = f"shift-{panel}-"
        for path in runs.glob(prefix + "*.tsv"):
            variant = path.stem.removeprefix(prefix)
            if variant and variant != "aa":
                variants.add(variant)

    print("variant\tstratum\tpanels\tfixtures\tcells\tequal_cpu\tequal_wall\tunit_cpu\tunit_wall\t-\t+\tother")
    if not variants:
        print("# no shift run TSVs found under", runs)
        return
    for variant in sorted(variants):
        all_rows: list[Observation] = []
        statuses = []
        for panel in PANELS:
            rows, state = read_panel(root, panel, variant, include_in_progress)
            if rows:
                all_rows.extend(rows)
                statuses.append(f"{panel}:{state}:{len(rows)}")
            elif (runs / f"shift-{panel}-{variant}.tsv").exists():
                statuses.append(f"{panel}:skipped:{state}")
        if not all_rows:
            print(f"# {variant}: no usable completed panels" + (" (" + "; ".join(statuses) + ")" if statuses else ""))
            continue
        print(render_group(variant, "all", all_rows))
        for dimension in ("panel", "length", "api", "rank", "size", "language"):
            values = defaultdict(list)
            for row in all_rows:
                values[getattr(row, dimension)].append(row)
            for value, rows in sorted(values.items()):
                prefix = "language/" if dimension == "language" else dimension + "/"
                print(render_group(variant, prefix + value, rows))
        if statuses:
            print(f"# {variant} panel status: " + "; ".join(statuses))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent,
                        help="trials directory containing runs/")
    parser.add_argument("--include-in-progress", action="store_true",
                        help="include parseable TSVs without .done markers")
    args = parser.parse_args()
    report(args.root.resolve(), args.include_in_progress)


if __name__ == "__main__":
    main()
