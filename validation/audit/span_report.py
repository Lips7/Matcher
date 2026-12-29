"""Render counters collected by a separate fixed-work build."""

from collections import Counter, defaultdict
from pathlib import Path
from csv import DictReader

root = Path(__file__).resolve().parent / "spans"
g = defaultdict(Counter)
names = ("all", "mapped", "same_copied", "same_edit", "next_span")
for t in sorted(root.glob("*.tsv")):
    group = t.stem
    raw = list(DictReader(t.open(), delimiter="\t"))
    recorded = {(x["suite"], x["case"], x["api"], x["units"], x["proof"]) for x in raw}
    expected = {
        tuple(r.split("\t"))
        for r in t.with_suffix(".rows").read_text().splitlines()[1:]
        if "\tbuild\t" not in r
    }
    assert len(recorded) == len(raw) and recorded == expected, (
        t,
        expected - recorded,
        recorded - expected,
    )
    for row in raw:
        api = row["api"]
        if api not in ("find", "find_all_into", "match_ids_into", "is_match"):
            continue
        vals = Counter({k: int(row[k]) for k in names})
        vals["cells"] = 1
        vals["nonzero"] = int(vals["mapped"] > 0)
        vals["same"] = vals["same_copied"] + vals["same_edit"]
        assert vals["same"] + vals["next_span"] <= vals["mapped"] <= vals["all"]
        case = row["case"]
        if group in ("ud1", "ud2", "hold", "ordinary", "variety"):
            lang, size, family = case.split("-", 2)
            label = (
                "mixed"
                if family.startswith("mixed")
                else ("norm" if family == "norm" else group)
            )
            tags = [
                label,
                f"{label} {size}",
                f"{label} {size} {api}",
                f"{label} {size} language {lang}",
            ]
        else:
            tags = [group, f"{group} {case}"]
        for tag in tags:
            g[tag].update(vals)
print(
    "subset                                            cells live    calls    mapped   same  same/mapped  next   same/calls"
)
for key, c in sorted(g.items()):
    if not c["all"]:
        continue
    print(
        f"{key:48} {c['cells']:4} {c['nonzero']:4} {c['all']:8} {c['mapped']:8} {c['same']:7} {c['same'] / max(c['mapped'], 1):10.2%} {c['next_span']:7} {c['same'] / c['all']:10.2%}"
    )
