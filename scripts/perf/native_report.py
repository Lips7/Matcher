"""Summarize native_pair TSVs without weighting large fixtures by alias count.

Pass --control with a run of the same executable and mode on both sides.
Its 90th percentile absolute log drift is a descriptive reference per clock,
not a significance test. Use the same machine, sampling plan and case mix.
"""

import argparse
import csv
import hashlib
import math
import statistics
import warnings
from collections import defaultdict
from pathlib import Path


def query_contract(cell, *, reference=False):
    """Identify a fixture, API and chunk size independently of the paired modes."""
    api, sep, options = cell.rpartition("/")[2].partition("@")
    if not sep:
        return cell, ""
    modes, _, size = options.partition(":")
    pair = modes.split(",")
    if (not api.startswith("batch_") or len(pair) != 2 or not all(pair) or "@" in modes
            or not size.isdecimal() or int(size) < 1):
        raise ValueError(f"invalid chunked selector {cell}")
    if reference and pair[0] != pair[1]:
        raise ValueError("reference requires identical modes on both sides")
    return cell.rpartition("@")[0], size


def read(path, *, plan=None, baselines=None, clocks=None, cpu_weights=None,
         baseline_side=0, binaries=None):
    blocks = defaultdict(list)
    proofs = {}
    with path.open() as f:
        for r in csv.DictReader(f, delimiter="\t"):
            if binaries is not None:
                binaries.add((r.get("base_sha256"), r.get("candidate_sha256")))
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
    per_worker = defaultdict(list)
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
        if cpu_weights is not None:
            for r in rows:
                per_worker[cell, pair, r["side"]].append(int(r["cpu_ns"]) / int(r["passes"]))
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
                reference.append(totals[baseline_side] / (2 * int(rows[0]["passes"])))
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
            api, size = query_contract(cell)
            signatures.append((cell if binaries is not None else api, size, signature))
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
    if cpu_weights is not None:
        medians = defaultdict(list)
        for (cell, _, _), values in per_worker.items():
            medians[cell].append(statistics.median(values))
        for cell, values in medians.items():
            cpu_weights[cell] = int(proofs[cell][1]), statistics.median(values)
    return cells


def fixed_weights(paths, samples, plan):
    """Use both workers in each reference and give each distinct file equal weight."""
    targets = {query_contract(cell): cell for cell in samples}
    if len(targets) != len(samples):
        raise ValueError("ambiguous reference for the same API and chunk size")
    seen = set()
    values = defaultdict(list)
    for path in paths:
        digest = hashlib.sha256(path.read_bytes()).digest()
        if digest in seen:
            continue
        seen.add(digest)
        costs = {}
        read(path, plan=plan, cpu_weights=costs)
        for ref, (units, cost) in costs.items():
            target = targets[query_contract(ref, reference=True)]
            values[target].append((units, cost))
    if not seen:
        raise ValueError("no weight references")

    # Apply the same CPU mix to both clocks. Off-CPU delays in a reference
    # must not inflate the relative weight of a fixture.
    return {cell: (rows[0][0], (statistics.median(c for _, c in rows),) * 2)
            for cell, rows in values.items()}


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


def swapped_runs(forward, reverse, *, baseline=None):
    """Compare B/A and A/B runs in the original candidate's cost direction."""
    if forward.read_text() == reverse.read_text():
        raise ValueError("expected distinct forward and reverse runs")
    plan, left, right = {}, {}, {}
    first, second = set(), set()
    ab = read(forward, plan=plan, baselines=left, binaries=first)
    ba = read(reverse, plan=plan, baselines=right, baseline_side=1, binaries=second)
    if len(first) != 1 or second != {(b, a) for a, b in first}:
        raise ValueError("expected one pair of binaries in opposite orders")
    a, b = next(iter(first))
    if baseline is not None and a != hashlib.sha256(baseline.read_bytes()).hexdigest():
        raise ValueError("forward side 0 does not identify the requested baseline")
    if a is None and b is None:
        warnings.warn("legacy TSV lacks binary digests, verify swapped order manually")
    elif not a or not b or a == b:
        raise ValueError("expected two distinct binary digests")
    samples, weights = {}, {}
    for cell in ab:
        query_contract(cell, reference=True)
        # Reduce blocks within workers (read), then workers within each order.
        # cost_mix averages the two central log ratios with equal order weight.
        samples[cell] = [tuple(map(statistics.median, zip(*ab[cell]))),
                         tuple(-statistics.median(x) for x in zip(*ba[cell]))]
        units, (cpu, _) = left[cell]
        weight = math.sqrt(cpu * right[cell][1][0])
        weights[cell] = units, (weight, weight)
    return samples, weights


def order_counts(group, clock):
    """Count strict improvements and regressions common to both binary orders."""
    faster = slower = 0
    for forward, reverse in group.values():
        faster += forward[clock] < 0 and reverse[clock] < 0
        slower += forward[clock] > 0 and reverse[clock] > 0
    return faster, slower, len(group) - faster - slower


def report_swapped(forward, reverse, baseline):
    samples, weights = swapped_runs(forward, reverse, baseline=baseline)
    print(f"Candidate cost relative to {baseline or 'forward side 0'} (negative is faster)")
    groups = defaultdict(dict)
    print("cell", "CPU forward", "CPU reverse", "wall forward", "wall reverse", sep="\t")
    for cell, (a, b) in sorted(samples.items()):
        print(cell, *(f"{math.expm1(x):+.2%}" for x in (a[0], b[0], a[1], b[1])), sep="\t")
        api = cell.rsplit("/", 1)[-1]
        groups["(pooled)", api][cell] = samples[cell]
        groups[cell.partition("/")[0], api][cell] = samples[cell]
    print("suite", "API", "cells", "CPU cost/unit", "wall cost/unit", sep="\t")
    for (suite, api), group in sorted(groups.items()):
        cpu, wall, _, _ = cost_mix(group, weights, replay=False)
        print(suite, api, len(group), f"{cpu:+.2%}", f"{wall:+.2%}", sep="\t")
    # A cost-weighted win can hide regressions in inexpensive cases.
    # Report direction separately, without treating it as significance.
    print("suite", "API", "clock", "faster both", "slower both", "split or tie", sep="\t")
    for (suite, api), group in sorted(groups.items()):
        for clock, name in enumerate(("CPU", "wall")):
            print(suite, api, name, *order_counts(group, clock), sep="\t")
    report_costs(samples, weights)


def references(control, pilot):
    """Choose which base path a fresh batch run should try to beat."""
    expected = {f"{query}@rows,rows:{size}" for query, size in map(query_contract, pilot)}
    if set(control) != expected:
        raise ValueError("expected a rows,rows control matching the rows,batch pilot")
    noise = drift(control)
    selected = []
    for cell, pairs in pilot.items():
        query, size = query_contract(cell)
        if cell != f"{query}@rows,batch:{size}" or len(pairs) < 2:
            raise ValueError("use batch queries @rows,batch:SIZE and at least two pairs")
        # Always retain the incumbent batch method when the pilot is inconclusive.
        mode = "rows" if direction(pairs, noise) > 0 else "batch"
        selected.append((f"{query}@{mode},{mode}:{size}", f"{query}@{mode},batch:{size}"))
    return selected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("samples", type=Path)
    comparison = parser.add_mutually_exclusive_group(required=True)
    comparison.add_argument("--control", type=Path)
    comparison.add_argument("--reverse", type=Path, metavar="BA_TSV",
                            help="report costs using a second run with binaries swapped "
                                 "(same modes, no A/A drift estimate)")
    parser.add_argument("--baseline", type=Path, metavar="BINARY",
                        help="verify the original baseline executable for --reverse")
    parser.add_argument("--references", type=Path, metavar="NEW_DIR",
                        help="write control.txt and samples.txt for fresh measurements "
                             "against the preferred baseline path per cell")
    parser.add_argument("--costs", action="store_true",
                        help="also estimate total cost changes for equal units and full passes")
    parser.add_argument("--weights-from", type=Path, action="append", metavar="AA_TSV",
                        help="estimate costs with fixed CPU weights from matching A/A files "
                             "(repeatable, implies --costs)")
    parser.add_argument("--clocks", action="store_true",
                        help="show wall/CPU ratios and paired clock disagreement")
    args = parser.parse_args()
    if args.reverse:
        if args.references or args.weights_from or args.clocks:
            parser.error("--references, --weights-from and --clocks require --control")
        report_swapped(args.samples, args.reverse, args.baseline)
        return
    if args.baseline:
        parser.error("--baseline requires --reverse")
    plan = {}
    aa, ab = ({}, {}) if args.clocks else (None, None)
    control = read(args.control, plan=plan, clocks=aa)
    baselines = {} if args.costs and not args.weights_from else None
    samples = read(args.samples, plan=plan, baselines=baselines, clocks=ab)
    if args.weights_from:
        baselines = fixed_weights(args.weights_from, samples, plan)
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
    if args.weights_from:
        print("Fixed CPU weights for both clocks")
    if baselines is not None:
        report_costs(samples, baselines)
    if args.clocks:
        print("wall/CPU\tleft p50\tleft p90\tright p50\tright p90\tdisagreement p90")
        for label, clocks in (("A/A", aa), ("A/B", ab)):
            print(label, *(f"{x:.4f}" for x in clock_summary(clocks)), sep="\t")


if __name__ == "__main__":
    main()
