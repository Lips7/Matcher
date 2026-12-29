"""Produce deterministic ASCII-only misses for the natural CJK head dictionaries."""
from pathlib import Path
import random
import string
import sys

source = Path(sys.argv[1]) / "external"
target = Path(sys.argv[2]) / "external"
target.mkdir(parents=True)
rng = random.Random(41301)
cells, index = [], []
alphabet = string.ascii_letters + string.digits + "   !? ,."
for size, width in [("short", 80), ("medium", 320), ("long",4096)]:
    texts = ["".join(rng.choices(alphabet, k=width+i)) for i in range(20)]
    docs = "\n".join(texts) + "\n"
    for language in ["ja","ko","zh"]:
        for n in [128, 512, 2048]:
            name = f"{language}-{size}-head{n}"
            rules = (source / f"{name}.rules").read_bytes()
            (target / f"{name}.rules").write_bytes(rules)
            (target / f"{name}.docs").write_text(docs)
            index.append(f"{name}\tmixed\t{len(texts)}\t{n}")
            cells.extend(f"external/{name}/{api}" for api in ["is_match", "find"])
(target / "index.tsv").write_text("\n".join(index) + "\n")
rng.shuffle(cells)
print(*cells,sep="\n")
