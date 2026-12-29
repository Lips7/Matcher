"""Estimate posting storage from the lexical model, with no active path assumption."""
from pathlib import Path

from layout_sizes import widths
import csv
import sys

path = Path(__file__).resolve().parent


def percent(x, n):
    return f"{100*x/n:.2f}" if n else "-"

rows = csv.DictReader((path / "count.txt").read_text().splitlines(), delimiter=" ")
out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
out.writerow("family width sets single_tables rows old_boxes new_boxes lexical_visits pair_visits pair_pct pair_of_shared_pct mixed_of_pair_pct old64 new64 delta_pct64 old32 new32 delta_pct32".split())
for row in rows:
    name = row.pop("group")
    band = row.pop("width")
    n = {k: int(v) for k, v in row.items()}
    R, one, pairs, many, owners = (n[k] for k in ("patterns", "one", "two", "many", "entries"))
    hits, two_hits, many_hits = (n[k] for k in ("hits", "double", "large"))
    assert R == one + pairs + many and hits == n["single"] + two_hits + many_hits
    assert owners >= one + 2 * pairs + 3 * many
    data = [
        name, band, n["sets"], n["singleSets"], R, pairs + many, many, hits, two_hits,
        percent(two_hits, hits), percent(two_hits, two_hits + many_hits), percent(n["mixedPair"], two_hits),
    ]
    for arch in ("x86_64-unknown-linux-gnu", "wasm32-unknown-unknown"):
        target, base, _, new = widths[arch]
        old = base * R + target * (owners - one)
        candidate = new * R + target * (owners - one - 2 * pairs)
        data.extend([old, candidate, percent(candidate - old, old)])
    out.writerow(data)
