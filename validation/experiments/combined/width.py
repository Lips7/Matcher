"""Generate a boundary diagnostic in a fresh MATCHER_BENCH_DATA directory."""
from itertools import product
import os
from pathlib import Path
from random import Random
from string import ascii_lowercase

folder = Path(os.environ["MATCHER_BENCH_DATA"]) / "external"
folder.mkdir(parents=True, exist_ok=False)
index, selectors = [], []
for size, tails, width in product([32, 512], [1, 2, 3], [32, 64, 65, 128]):
    rng = Random(22143)
    rules = ["".join(rng.choices(ascii_lowercase, k=9)) for _ in range(size - 1)]
    rules.append("q" * width)
    rng = Random(885)
    docs = ["".join(rng.choices(ascii_lowercase + "  ", k=k))
            for k in [41] * (16 - tails) + [8192] * tails]
    case = f"width-{size}-{tails}-{width}"
    for suffix, values in [("rules", rules), ("docs", docs)]:
        (folder / f"{case}.{suffix}").write_text("\n".join(values) + "\n")
    index.append(f"{case}\tliteral\t16\t{size}")
    selectors.extend(f"external/{case}/batch_{q}" for q in ("find_any", "is_match"))
(folder / "index.tsv").write_text("\n".join(index) + "\n")
Random(778).shuffle(selectors)
print("\n".join(selectors))
