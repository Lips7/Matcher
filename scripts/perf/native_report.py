"""Summarize native_pair TSVs without weighting large fixtures by alias count.

Pass --control with a run of the same executable and mode on both sides.
Its 90th percentile absolute log drift is a descriptive reference per clock,
not a significance test. Use the same machine, sampling plan and case mix.
"""

import argparse
import csv
import math
import statistics
from collections import defaultdict
from pathlib import Path


def read(path, *, plan=None, baselines=None, clocks=None):
    blocks = defaultdict(list)
    proofs = {}
    with path.open() as f:
        for r in csv.DictReader(f, delimiter="\t"):
            cell = r["cell"]
            proof = (r["cpu"], r["units_per_pass"], r["proof"])
            if proofs.setdefault(cell, proof) != proof or int(r["units_per_pass"]) < 1:
                raise ValueError(f"inconsistent units, CPU or proof for {cell}")
            block = (cell, int(r.get("pair", 0)), int(r["block"]))
            blocks[block].append(r)

    pairs = defaultdict(list)
    schedules = defaultdict(list)
    times = defaultdict(list)
    ratios = defaultdict(list)
    for (cell, pair, block), rows in blocks.items():
        order = "".join(r["side"] for r in rows)
        if (
            order not in ("0110", "1001")
            or [int(r["slot"]) for r in rows] != list(range(4))
            or len({r["passes"] for r in rows}) != 1
            or int(rows[0]["passes"]) < 1
        ):
            raise ValueError(f"invalid paired block {block} in {cell}")
        schedules[cell].append((pair, block, order))
        costs = []
        reference = []
        readings = []
        for key in ("cpu_ns", "wall_ns"):
            totals = [0, 0]
            for r in rows:
                if int(r[key]) <= 0:
                    raise ValueError(f"nonpositive clock in {cell}")
                totals[int(r["side"])] += int(r[key])
            if clocks is not None:
                readings.append(totals)
            costs.append(math.log(totals[1] / totals[0]))
            if baselines is not None:
                reference.append(totals[0] / (2 * int(rows[0]["passes"])))
        if clocks is not None:
            # Use both visits to a side, even in a reversed block.
            a, b = (math.log(w / c) for c, w in zip(*readings))
            ratios[cell, pair].append((a, b, b - a))
        if baselines is not None:
            times[cell, pair].append(reference)
        pairs[cell, pair].append(costs)
    if not pairs:
        raise ValueError("no samples")

    layouts = {tuple(schedule) for schedule in schedules.values()}
    cpus = {signature[0] for signature in proofs.values()}
    if len(layouts) != 1 or len(cpus) != 1:
        raise ValueError("mixed CPUs or incomplete sampling plan")
    layout = layouts.pop()
    if [entry[1] for entry in layout] != list(range(len(layout))):
        raise ValueError("missing or duplicated blocks")
    if plan is not None:
        # Chunk modes can differ (e.g. batch,batch versus batch,reuse),
        # but the query contract, size, fixture and proof must agree.
        signatures = []
        for cell, signature in proofs.items():
            api, _, modes = cell.partition("@")
            size = modes.rpartition(":")[2]
            signatures.append((api, size, signature))
        current = layout, sorted(signatures)
        if plan.setdefault("schedule", current) != current:
            raise ValueError("control and sample differ in CPU, schedule or workload")

    # The process pair is the unit of replication. Keep the direction of
    # each pair to avoid claiming repeatability from a single fast process.
    cells = defaultdict(list)
    for (cell, _), values in pairs.items():
        cells[cell].append(tuple(map(statistics.median, zip(*values))))
    if clocks is not None:
        for (cell, _), values in ratios.items():
            clocks.setdefault(cell, []).append(tuple(map(statistics.median, zip(*values))))
    if baselines is not None:
        by_cell = defaultdict(list)
        for (cell, _), values in times.items():
            by_cell[cell].append(tuple(map(statistics.median, zip(*values))))
        for cell, values in by_cell.items():
            baselines[cell] = int(proofs[cell][1]), tuple(map(statistics.median, zip(*values)))
    return cells


def clock_summary(clocks):
    """Per-cell wall/CPU factors, independent of pass count and absolute cost."""
    values = [tuple(map(statistics.median, zip(*pairs))) for pairs in clocks.values()]
    a, b, gap = zip(*values)
    rank = math.ceil(0.9 * len(values)) - 1
    return (
        math.exp(statistics.median(a)), math.exp(sorted(a)[rank]),
        math.exp(statistics.median(b)), math.exp(sorted(b)[rank]),
        math.exp(sorted(map(abs, gap))[rank]),
    )


def drift(cells):
    # Give each case/API the same weight, even with different numbers of pairs.
    values = [tuple(map(statistics.median, zip(*pairs))) for pairs in cells.values()]
    rank = math.ceil(0.9 * len(values)) - 1
    return tuple(sorted(map(abs, column))[rank] for column in zip(*values))


def direction(pairs, noise):
    """Return -1 for a repeatable reduction, 1 for an increase and 0 otherwise."""
    if all(c < -noise[0] and w < -noise[1] for c, w in pairs):
        return -1
    if all(c > noise[0] and w > noise[1] for c, w in pairs):
        return 1
    return 0


def summarize(cells, noise):
    fixtures = defaultdict(list)
    faster = slower = 0
    for cell, pairs in cells.items():
        fixture = cell.rsplit("/", 1)[0]
        fixtures[fixture].append(tuple(map(statistics.median, zip(*pairs))))
        change = direction(pairs, noise)
        faster += change < 0
        slower += change > 0
    means = [tuple(map(statistics.mean, zip(*values))) for values in fixtures.values()]
    cpu, wall = map(statistics.mean, zip(*means))
    return len(fixtures), len(cells), math.expm1(cpu), math.expm1(wall), faster, slower


def cost_mix(cells, baselines, *, replay):
    """Estimate total cost change with one unit or one pass per fixture."""
    fixtures = defaultdict(list)
    for cell, pairs in cells.items():
        units, clocks = baselines[cell]
        cost = [ns / (1 if replay else units) for ns in clocks]
        relative = map(statistics.median, zip(*pairs))
        delta = [ns * math.expm1(ratio) for ns, ratio in zip(cost, relative)]
        fixtures[cell.rsplit("/", 1)[0]].append(cost + delta)
    # Average methods and chunk sizes within a fixture before summing.
    totals = {key: tuple(map(statistics.mean, zip(*v))) for key, v in fixtures.items()}
    cpu, wall, dc, dw = map(math.fsum, zip(*totals.values()))
    largest = max(totals, key=lambda key: totals[key][0])
    return dc / cpu, dw / wall, largest, totals[largest][0] / cpu


def report_costs(samples, baselines):
    groups = defaultdict(dict)
    for cell, pairs in samples.items():
        suite = cell.partition("/")[0]
        api = cell.rsplit("/", 1)[-1].partition("@")[0]
        kind = "batch" if api.startswith("batch_") else "build" if api == "build" else "single"
        groups[suite, kind][cell] = pairs
    print("suite\tkind\tweight\tCPU cost\twall cost\tlargest CPU share\tfixture")
    for (suite, kind), cells in sorted(groups.items()):
        for replay in (False, True):
            cpu, wall, name, share = cost_mix(cells, baselines, replay=replay)
            print(suite, kind, "pass" if replay else "unit", f"{cpu:+.2%}", f"{wall:+.2%}",
                  f"{share:.2%}", name, sep="\t")


def references(control, pilot):
    """Choose which base path a fresh batch run should try to beat."""
    if set(control) != {cell.replace("@rows,batch:", "@rows,rows:") for cell in pilot}:
        raise ValueError("expected a rows,rows control matching the rows,batch pilot")
    noise = drift(control)
    selected = []
    for cell, pairs in pilot.items():
        query, _, size = cell.partition("@rows,batch:")
        if (not query.rsplit("/", 1)[-1].startswith("batch_")
                or not size.isdecimal() or int(size) < 1 or len(pairs) < 2):
            raise ValueError("use batch queries @rows,batch:SIZE and at least two pairs")
        # Always retain the incumbent batch method when the pilot is inconclusive.
        mode = "rows" if direction(pairs, noise) > 0 else "batch"
        selected.append((f"{query}@{mode},{mode}:{size}", f"{query}@{mode},batch:{size}"))
    return selected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    parser.add_argument("--control", type=Path, required=True)
    parser.add_argument("--references", type=Path, metavar="NEW_DIR",
                        help="write control.txt and samples.txt for fresh measurements "
                             "against the preferred baseline path per cell")
    parser.add_argument("--costs", action="store_true",
                        help="also estimate total cost changes for equal units and full passes")
    parser.add_argument("--clocks", action="store_true",
                        help="show wall/CPU ratios and paired clock disagreement")
    args = parser.parse_args()
    plan = {}
    aa, ab = ({}, {}) if args.clocks else (None, None)
    control = read(args.control, plan=plan, clocks=aa)
    baselines = {} if args.costs else None
    samples = read(args.samples, plan=plan, baselines=baselines, clocks=ab)
    if args.references:
        selected = references(control, samples)
        args.references.mkdir()
        for name, column in zip(("control", "samples"), zip(*selected)):
            (args.references / f"{name}.txt").write_text("\n".join(column) + "\n")
    noise = drift(control)
    print(f"A/A p90 factors\tCPU {math.exp(noise[0]):.4f}\twall {math.exp(noise[1]):.4f}")
    groups = defaultdict(dict)
    for cell, pairs in samples.items():
        groups[cell.split("/", 1)[0]][cell] = pairs
    print("suite\tcases\tcells\tCPU cost\twall cost\tlower\thigher\tother")
    for suite, cells in sorted(groups.items()):
        n, count, cpu, wall, low, high = summarize(cells, noise)
        print(suite, n, count, f"{cpu:+.2%}", f"{wall:+.2%}", low, high,
              count - low - high, sep="\t")
    if args.costs:
        report_costs(samples, baselines)
    if args.clocks:
        print("wall/CPU\tleft p50\tleft p90\tright p50\tright p90\tdisagreement p90")
        for label, clocks in (("A/A", aa), ("A/B", ab)):
            print(label, *(f"{x:.4f}" for x in clock_summary(clocks)), sep="\t")


if __name__ == "__main__":
    main()
