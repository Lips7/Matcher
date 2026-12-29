"""Select all observed built-in cells reaching nonidentity source projection."""

from pathlib import Path
from csv import DictReader
from random import Random
from collections import defaultdict

rng = Random(415215)
groups = defaultdict(list)
for t in sorted(Path("spans").glob("*.tsv")):
    for r in DictReader(t.open(), delimiter="\t"):
        suite, case, api = (r[k] for k in ("suite", "case", "api"))
        if api not in (
            "is_match",
            "find",
            "find_all_into",
            "match_ids_into",
        ) or not int(r["mapped"]):
            continue
        scenario = "builtins" if suite != "matrix" else "matrix"
        if suite == "external":
            if case.endswith("-norm"):
                scenario = t.stem + "-norm"
            else:
                continue
        groups[scenario].append(f"{suite}/{case}/{api}")
for selector, cells in groups.items():
    rng.shuffle(cells)
    print(selector, len(cells))
    Path(selector + ".txt").write_text("\n".join(cells) + "\n")
print("Other UD, ordinary, variety cells reuse the complete long and shorter panels.")
