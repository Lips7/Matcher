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


def read(path, *, plan=None):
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
        for key in ("cpu_ns", "wall_ns"):
            totals = [0, 0]
            for r in rows:
                if int(r[key]) <= 0:
                    raise ValueError(f"nonpositive clock in {cell}")
                totals[int(r["side"])] += int(r[key])
            costs.append(math.log(totals[1] / totals[0]))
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
    return cells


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
    args = parser.parse_args()
    plan = {}
    control = read(args.control, plan=plan)
    samples = read(args.samples, plan=plan)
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


if __name__ == "__main__":
    main()
