"""Summarize matched ABBA pairs using the checkout's report methods."""

import csv, math, statistics, sys
from pathlib import Path
from collections import defaultdict

e = Path(__file__).resolve().parent
from paths import checkout

sys.path.insert(0, str(checkout / "scripts/perf"))
import native_report as nr

tag = sys.argv[1]
for scene in sys.argv[2:]:
    plan = {}
    a = e / f"aa-{scene}.tsv"
    b = e / f"{tag}-{scene}.tsv"
    if not a.is_file() or not b.is_file():
        continue
    control = nr.read(a, plan=plan)
    noise = nr.drift(control)
    data = nr.read(b, plan=plan)
    assert list(data) == (e / (scene + ".txt")).read_text().splitlines()
    units = {}
    for r in csv.DictReader(b.open(), delimiter="\t"):
        n = int(r["passes"]) * int(r["units_per_pass"])
        entry = units.setdefault(r["cell"], [[[], []], [[], []]])
        for j, k in enumerate(("cpu_ns", "wall_ns")):
            entry[j][int(r["side"])].append(int(r[k]) / n)
    output = []
    groups = defaultdict(dict)
    for c, pairs in data.items():
        m = [statistics.median(s) for x in units[c] for s in x]
        u, v = [math.expm1(statistics.median(s)) for s in zip(*pairs)]
        output.append((u, v, c, nr.direction(pairs, noise), *m))
        suite, case, api = c.split("/")
        keys = ["all", api]
        if suite == "external":
            language, length, family = case.split("-", 2)
            keys.extend([family, f"{length}/{api}"])
            if length in ("long", "medium", "short"):
                keys.extend([length, f"{length}/{family}"])
        else:
            keys.append(suite)
        for key in keys:
            groups[key][c] = pairs
    with (e / f"{tag}-{scene}-summary.tsv").open("w") as f:
        print(
            "cell",
            "cpu_delta",
            "wall_delta",
            "direction",
            "cpu0_ns",
            "cpu1_ns",
            "wall0_ns",
            "wall1_ns",
            sep="\t",
            file=f,
        )
        for u, v, c, d, *m in sorted(output, reverse=True):
            print(
                c,
                f"{u:+.2%}",
                f"{v:+.2%}",
                d,
                *[f"{x:.2f}" for x in m],
                sep="\t",
                file=f,
            )
    print(
        f"{scene} reference drift CPU {math.expm1(noise[0]):.2%} wall {math.expm1(noise[1]):.2%}"
    )
    print(
        "panel            / group                      fixtures cells     CPU     wall  low high"
    )
    for group, cells in sorted(groups.items()):
        n, k, cpu, wall, l, h = nr.summarize(cells, noise)
        print(
            f"{scene:16} / {group:24} {n:7} {k:5} {cpu:+7.2%} {wall:+7.2%} {l:4} {h:4}"
        )
