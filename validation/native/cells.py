"""Generate a balanced query list before sampling. No instruction thresholds."""

from pathlib import Path
import csv
import random

here = Path(__file__).parent
serial = ("is_match", "find", "match_ids_into", "find_all_into")
batch = ("batch_is_match", "batch_find", "batch_match_ids", "batch_find_all")


def cells(key):
    with (here.parent / "raw/base" / key / "ir.tsv").open() as src:
        for r in csv.DictReader(src, delimiter="\t"):
            if r["query"] in serial + batch:
                yield "/".join((r["suite"], r["case"], r["query"]))


# All primary contracts over both corpora and generated development cases.
for name, keys in [
    ("main", ["corpus-dev", "varied"]),
    ("held", ["holdout", "varheld"]),
]:
    group = [row for key in keys for row in cells(key)]
    assert len(group) == len(set(group)) == 360
    random.Random(739681).shuffle(group)
    (here / f"{name}.txt").write_text("".join(row + "\n" for row in group))
