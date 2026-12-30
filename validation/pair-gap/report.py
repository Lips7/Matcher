"""Offline audit of mirrored batches. Negative cost changes favour the candidate."""
import argparse
import math
from collections import defaultdict
from itertools import combinations
from pathlib import Path
from statistics import fmean, median

from kit import COMPLETE, PROGRAMS, SIDES, check_kit, fixtures, load, need, settings, tsv

CLOCKS = ("cpu", "wall")


def pct(log_ratio):
    return 100 * math.expm1(log_ratio)


def p90(values):
    values = sorted(abs(v) for v in values)
    return values[(len(values) * 9 - 1) // 10]


def med(rows):
    return {k: median(r[k] for r in rows) for k in rows[0]}


def costs(block, clock):
    """Take the two visits per side together before contrasting."""
    side = defaultdict(float)
    scale = 2 * int(block[0]["passes"]) * int(block[0]["units_per_pass"])
    for r in block:
        side[r["worker"], r["mode"], int(r["replica"])] += int(r[clock + "_ns"]) / scale
    need(side.keys() == set(SIDES) and len(block) == 24, "incomplete block")
    result = {}
    for program in PROGRAMS:
        r0, r1, b0, b1 = [side[program, mode, j] for mode in ("rows", "batch") for j in (0, 1)]
        row, batch = (r0 + r1) / 2, (b0 + b1) / 2
        result[program] = dict(row_ns=row, batch_ns=batch, gap_ns=batch - row,
                               gap_log=(math.log(b0 / r0) + math.log(b1 / r1)) / 2,
                               aa_row_log=math.log(r1 / r0), aa_batch_log=math.log(b1 / b0))
    return result


def contrast(a, b):
    return dict(base_batch_ns=a["batch_ns"], base_gap_ns=a["gap_ns"], candidate_gap_ns=b["gap_ns"],
                diff_ns=b["gap_ns"] - a["gap_ns"], base_gap_log=a["gap_log"], candidate_gap_log=b["gap_log"],
                diff_log=b["gap_log"] - a["gap_log"], row_log=math.log(b["row_ns"] / a["row_ns"]),
                batch_log=math.log(b["batch_ns"] / a["batch_ns"]),
                aa_row_log=b["aa_row_log"] - a["aa_row_log"], aa_batch_log=b["aa_batch_log"] - a["aa_batch_log"])


def columns(values):
    return {(key[:-4] + "_pct" if key.endswith("_log") else key):
            (pct(v) if key.endswith("_log") else v) for key, v in values.items()}


def fixture_costs(r, raw, programs, pairs, entries):
    cells = defaultdict(lambda: defaultdict(lambda: defaultdict(list)))
    for row in raw:
        if int(row["block"]) >= 0:
            cells[row["api"]][int(row["pair"])][int(row["block"])].append(row)
    for api, series in cells.items():
        meta = {k: r[k] for k in ("fixture", "panel", "family", "width", "cpu", "docs", "accepted")}
        meta.update(api=api, contract="complete" if api in COMPLETE else "controls")
        for clock in CLOCKS:
            by_pair = {pair: [costs(block, clock) for block in blocks.values()] for pair, blocks in series.items()}
            for p in PROGRAMS:
                typical = med([med([block[p] for block in blocks]) for blocks in by_pair.values()])
                programs.append(dict(meta, worker=p, clock=clock, **columns(typical)))
            for base, candidate in combinations(PROGRAMS, 2):
                tag = dict(meta, base=base, candidate=candidate, clock=clock)
                # Difference first, within the same block. Never subtract group medians.
                metrics = [med([contrast(b[base], b[candidate]) for b in blocks]) for blocks in by_pair.values()]
                for pair, values in zip(by_pair, metrics, strict=True):
                    pairs.append(dict(tag, pair=pair, **columns(values)))
                entries.append((tag, med(metrics), metrics))


def mark(entries):
    # Separate thresholds by width, comparison, contract and clock. Both A/A contrasts are full-size.
    controls = defaultdict(list)
    keys = ("width", "contract", "base", "candidate")

    def key(meta):
        return tuple(meta[k] for k in keys) + (meta["clock"],)

    for meta, cell, _ in entries:
        controls[key(meta)].append(cell)
    limits = {k: [p90(c[f] for c in group) for f in ("aa_row_log", "aa_batch_log")] for k, group in controls.items()}
    flags = {}
    for meta, cell, fresh in entries:
        rows, batch = limits[key(meta)]
        margin = max(rows, batch)
        flag = next((s for s in (-1, 1) if all(s * p["diff_log"] > margin and s * p["diff_ns"] > 0
                                             for p in fresh)), 0)
        flags[key(meta) + (meta["fixture"], meta["api"])] = flag
        meta.update(aa_row_p90_pct=pct(rows), aa_batch_p90_pct=pct(batch), direction=flag)
    for meta, _, _ in entries:
        k = key(meta)
        other = "wall" if meta["clock"] == "cpu" else "cpu"
        twin = flags[k[:-1] + (other, meta["fixture"], meta["api"])]
        meta["both"] = twin if twin == meta["direction"] else 0


def summarize(entries):
    groups = defaultdict(list)
    for meta, cell, _ in entries:
        width = meta["width"]
        strata = [width, width + "/" + meta["panel"]]
        if width != "software":
            strata.extend(["ordinary", width + "/" + meta["family"]])
        for group in strata:
            for api in (meta["contract"], meta["api"]):
                groups[meta["base"], meta["candidate"], meta["clock"], group, api].append((meta, cell))
    summary = []
    for (base, candidate, clock, group, api), points in sorted(groups.items()):
        def mean(k):
            return fmean(c[k] for _, c in points)

        def total(k):
            return sum(c[k] * int(m["docs"]) for m, c in points)

        def count(k, sign):
            return sum(m[k] == sign for m, _ in points)

        summary.append(dict(base=base, candidate=candidate, clock=clock, group=group, api=api, cells=len(points),
                            fixtures=len({m["fixture"] for m, _ in points}),
                            row_pct=pct(mean("row_log")), batch_pct=pct(mean("batch_log")),
                            base_gap_pct=pct(mean("base_gap_log")), candidate_gap_pct=pct(mean("candidate_gap_log")),
                            relative_pct=pct(mean("diff_log")), median_pct=pct(median(c["diff_log"] for _, c in points)),
                            base_gap_ns=mean("base_gap_ns"), candidate_gap_ns=mean("candidate_gap_ns"),
                            diff_ns=mean("diff_ns"), unit_pct=100 * mean("diff_ns") / mean("base_batch_ns"),
                            docs_pct=100 * total("diff_ns") / total("base_batch_ns"),
                            aa_row_p90_pct=pct(p90(c["aa_row_log"] for _, c in points)),
                            aa_batch_p90_pct=pct(p90(c["aa_batch_log"] for _, c in points)),
                            lower=count("direction", -1), higher=count("direction", 1),
                            both_lower=count("both", -1), both_higher=count("both", 1)))
    return summary


def report(out, verbose=True):
    check_kit()
    cfg = settings(out)
    rows = fixtures(cfg)
    need(set(p.name for p in (out / "raw").iterdir()) == rows.keys(), "missing or extra fixtures")
    programs, pairs, entries = [], [], []
    for r in rows.values():
        fixture_costs(r, load(out, r, cfg), programs, pairs, entries)
    mark(entries)
    details = [dict(meta, **columns(cell)) for meta, cell, _ in entries]
    summary = summarize(entries)
    for name, data in (("programs", programs), ("pairs", pairs), ("details", details), ("summary", summary)):
        (out / (name + ".tsv")).write_text(tsv(data))
    if verbose:
        print("base -> candidate  group contract cells  row% batch%  oldGap% newGap%  relative% diff_ns unit% docs% lower higher")
        for s in summary:
            if s["clock"] == "cpu" and "/" not in s["group"] and s["api"] in ("complete", "controls"):
                print(s["base"], "->", s["candidate"], s["group"], s["api"], s["cells"],
                      *(f"{s[k]:+.2f}" for k in ("row_pct", "batch_pct", "base_gap_pct", "candidate_gap_pct",
                                                "relative_pct", "diff_ns", "unit_pct", "docs_pct")),
                      s["lower"], s["higher"])
    return summary


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    report(parser.parse_args().out)
