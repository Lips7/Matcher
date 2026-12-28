"""Compare build allocator traffic on standard, sparse and generated cases."""
import csv
import subprocess
import sys
from pathlib import Path

root = Path(__file__).parent


def builds(path):
    with path.open() as src:
        for row in csv.DictReader(src, delimiter="\t"):
            if row["query"] == "build":
                yield row["suite"], row["case"]


def counters(binary, selector):
    result = subprocess.check_output([binary, selector, "build"], text=True)
    values = result.strip().splitlines()[-1].split("\t")
    assert values[0] == "build" and len(values) == 4
    return [int(n) for n in values[1:]]


cases = [*builds(root / "base.standard"), ("mixed-rules", "8192-t25-sparse")]
cases.extend(builds(root / "raw/base/varied/ir.tsv"))
assert len(set(cases)) == len(cases) == 149
with (root / "memory.tsv").open("w") as f:
    print("suite", "case", "base_alloc", "base_peak", "base_net", "final_alloc",
          "final_peak", "final_net", sep="\t", file=f)
    for suite, name in cases:
        selector = f"{suite}/{name}"
        print(suite, name, *counters(sys.argv[1], selector),
              *counters(sys.argv[2], selector), sep="\t", file=f, flush=True)
