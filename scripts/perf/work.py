"""Compare two complete fixed-work TSVs from panel_ir.py.

Within each suite and mode, weight each case and each of four result
contracts equally. Audit all public API rows, including allocating aliases.
Use --held-panel to separate repeated controls from new panel inputs.
"""

import argparse
import csv
import re
import statistics
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path

SERIAL = {"is_match", "find", "match_ids_into", "find_all_into"}
BATCH = {"batch_is_match", "batch_find", "batch_match_ids", "batch_find_all"}
PRIMARY = SERIAL | BATCH | {"build"}


@dataclass(frozen=True)
class Change:
    suite: str
    case: str
    api: str
    units: int
    before: int
    after: int
    traces: tuple[Path, Path]

    @property
    def mode(self):
        if self.api == "build":
            return "build"
        return "batch" if self.api.startswith("batch_") else "serial"

    @property
    def ratio(self):
        return self.after / self.before


def load(path, held_panel):
    rows = {}
    with path.open() as src:
        reader = csv.DictReader(src, delimiter="\t")
        panel = "signature" in (reader.fieldnames or ())
        if held_panel and not panel:
            raise ValueError("--held-panel requires panel results")
        for i, row in enumerate(reader, 1):
            if not all(row.values()) or None in row:
                raise ValueError(f"Missing or extra fields in {path}")
            if panel:
                suite = "panel"
                if held_panel:
                    control = row["source"] in {"hotel", "meal"}
                    suite = "panel-control" if control else "panel-held"
                key = (suite, row["group"] + "/" + row["source"], row["api"])
                units = int(row["docs"]) * int(row["repeat"])
            else:
                key = (row["suite"], row["case"], row["query"])
                units = int(row["units"])
            ir = int(row.pop("Ir"))
            if (
                key in rows
                or ir <= 0
                or units <= 0
                or not row.get("signature" if panel else "proof")
            ):
                raise ValueError(f"Invalid or duplicate row {key} in {path}")
            rows[key] = row, units, ir, path.with_name(f"events.{i}")
    if not rows:
        raise ValueError(f"No observations in {path}")
    return rows


def expected_apis(suite):
    serial = SERIAL | {"find_any"}
    if suite.startswith("panel"):
        return serial
    batch = BATCH | {"batch_find_any"}
    if suite == "batch":
        return batch
    serial |= {"build", "match_ids", "find_all"}
    return serial if suite == "matrix" else serial | batch


def compare(before, after, held_panel=False):
    a, b = load(before, held_panel), load(after, held_panel)
    if a.keys() != b.keys():
        raise ValueError(f"Unpaired rows: {sorted(a.keys() ^ b.keys())[:3]}")
    groups = defaultdict(list)
    cases = defaultdict(set)
    for key, (metadata, units, ir, trace) in a.items():
        if metadata != b[key][0]:
            raise ValueError(f"Different workload or result for {key}")
        change = Change(*key, units, ir, b[key][2], (trace, b[key][3]))
        groups[change.suite, change.mode].append(change)
        cases[change.suite, change.case].add(change.api)
    for (suite, case), apis in cases.items():
        missing_or_extra = apis ^ expected_apis(suite)
        if missing_or_extra:
            raise ValueError(
                f"Unexpected API set for {suite}/{case}: {missing_or_extra}"
            )
    return groups


def report(groups, detail):
    print(
        "suite\tmode\tprimary\tgeomean\tmedian\tall\tdown>5%\tup>5%\tworst\tworst_case/api\tworst_delta_Ir/unit"
    )
    for (suite, mode), rows in sorted(groups.items()):
        ratios = [r.ratio for r in rows if r.api in PRIMARY]
        avg = statistics.geometric_mean(ratios)
        mid = statistics.median(ratios)
        down = sum(r.ratio < 0.95 for r in rows)
        up = sum(r.ratio > 1.05 for r in rows)
        worst = max(rows, key=lambda r: r.ratio)
        print(
            suite,
            mode,
            len(ratios),
            f"{avg - 1:+.2%}",
            f"{mid - 1:+.2%}",
            len(rows),
            down,
            up,
            f"{worst.ratio - 1:+.2%}",
            f"{worst.case}/{worst.api}",
            f"{(worst.after - worst.before) / worst.units:+.2f}",
            sep="\t",
        )
    if detail:
        print(
            "\nsuite\tcase\tapi\tprimary\tunits\tbefore_Ir/unit\tafter_Ir/unit\tchange"
        )
        for key in sorted(groups):
            for r in sorted(groups[key], key=lambda r: -r.ratio):
                print(
                    r.suite,
                    r.case,
                    r.api,
                    int(r.api in PRIMARY),
                    r.units,
                    f"{r.before / r.units:.2f}",
                    f"{r.after / r.units:.2f}",
                    f"{r.ratio - 1:+.2%}",
                    sep="\t",
                )


def self_costs(path, total):
    """Read Callgrind line positions, excluding inclusive callee costs."""
    names, objects, costs = {}, {}, Counter()
    current = obj = None
    called = False
    with path.open() as trace:
        for line in trace:
            if match := re.fullmatch(r"(c?)ob=\((\d+)\)(?: (.+))?\n?", line):
                callee, index, name = match.groups()
                if name:
                    objects[index] = Path(name).name
                if not callee:
                    obj = index
            elif match := re.fullmatch(r"(c?)fn=\((\d+)\)(?: (.+))?\n?", line):
                callee, index, name = match.groups()
                if name:
                    names[index] = name
                if not callee:
                    current = index
            elif line.startswith("calls="):
                called = True
            elif match := re.fullmatch(r"(?:[+-]?\d+|\*) (\d+)\s*", line):
                if not called:
                    costs[obj, current] += int(match[1])
                called = False
    if sum(costs.values()) != total:
        raise ValueError(f"Self costs do not sum to measured Ir in {path}")
    result = Counter()
    for (obj, key), cost in costs.items():
        name = names.get(key, "???")
        if name == "???" or name.startswith("0x"):
            # Raw addresses shift between builds. Keep shared libraries
            # separate so their work cannot be attributed to the engine.
            image = objects.get(obj, "")
            name = f"??? ({image})" if ".so" in image else "???"
        result[name] += cost
    return result


def profile(groups, selector):
    hits = [
        r for rows in groups.values() for r in rows if f"{r.case}/{r.api}" == selector
    ]
    if len(hits) != 1:
        raise ValueError(f"Expected one case/API for {selector}")
    row = hits[0]
    a = self_costs(row.traces[0], row.before)
    b = self_costs(row.traces[1], row.after)
    print("before_Ir/unit\tafter_Ir/unit\tdelta_Ir/unit\tfunction")
    for name in sorted(a.keys() | b.keys(), key=lambda k: (-abs(b[k] - a[k]), k)):
        print(
            f"{a[name] / row.units:.2f}",
            f"{b[name] / row.units:.2f}",
            f"{(b[name] - a[name]) / row.units:+.2f}",
            name,
            sep="\t",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--held-panel", action="store_true")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--detail", action="store_true")
    mode.add_argument(
        "--profile",
        metavar="CASE/API",
        help="compare self Ir using adjacent events.* files",
    )
    args = parser.parse_args()
    paired = compare(args.before, args.after, args.held_panel)
    if args.profile:
        profile(paired, args.profile)
    else:
        report(paired, args.detail)
