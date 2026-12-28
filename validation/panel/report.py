"""Verify the two revisions across all result signatures before summarizing."""
import statistics
import contextlib
import sys
import compare

print("split", "group", "n", "median_pct", "down_gt5", "up_gt5", "max_pct", sep="\t")
for section in ("", "-reverse", "-held"):
    pairs = (f"base{section}.tsv", f"final{section}.tsv")
    with contextlib.redirect_stdout(sys.stderr):
        compare.verify(pairs)
    _, _, _, _, a = compare.load(pairs[0])
    _, _, _, _, b = compare.load(pairs[1])
    rows = {key: 100 * (b[key]/a[key] - 1) for key in a
            if key[2] != "find_any" and
            (section != "-held" or key[1] not in {"hotel", "meal"})}
    def summarize(name, data):
        label = section.strip('-') or 'dev'
        print(label, name, len(data), f"{statistics.median(data):+.2f}",
              sum(v < -5 for v in data), sum(v > 5 for v in data),
              f"{max(data):+.2f}", sep="\t")
    summarize("four", list(rows.values()))
    for dim in [2, 1, 0]:
        for part in sorted({k[dim] for k in rows}):
            summarize(part, [v for k, v in rows.items() if k[dim] == part])
