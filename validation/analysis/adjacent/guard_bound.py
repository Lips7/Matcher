"""Count syntactically guarded spellings, even if the parser can drop an edge."""
from collections import defaultdict
import re
from count import args, fold, roots

print("panel\tcase\twidth\tchangedRaw\tmedianWide\tnonAsciiStart\trows\tdualSyntax\tdualProjectedKeys\tasciiFold")
for panel, root in roots.items():
    folder = args.scratch / root / "external"
    for line in (folder / "index.tsv").read_text().splitlines():
        name, kind, n, m = line.split("\t")
        if kind != "mixed":
            continue
        words = (folder / (name + ".rules")).read_text().splitlines()
        by_row, by_key = defaultdict(set), defaultdict(set)
        changed = False
        for i, word in enumerate(words):
            raw = i % 2 == 0
            for part in re.split(r"[~&]", word):
                for item in part.removesuffix("{2,}").split("|"):
                    literal = item.removeprefix(r"\b").removesuffix(r"\b")
                    assert literal and not set(literal).intersection("{}\\")
                    stored = literal if raw else fold(literal)
                    key = fold(stored)
                    assert raw or key == stored
                    changed |= raw and key != stored
                    by_row[stored]
                    if item != literal:
                        by_row[stored].add(raw)
                        by_key[key].add(raw)
        keys = sorted(fold(k) for k in by_row)
        can_fold = (len(keys) >= 4 and all(re.search("[a-z]", k) and not re.search("[A-Z]", k) for k in keys)
                    and (len(keys) > 64 or sum(len(k.encode()) for k in keys) <= 512)
                    and len({k[0] for k in keys if k[0].isascii()}) >= 4)
        print(panel, name, "long" if "-long-" in name else "shorter", int(changed),
              int(not keys[len(keys)//2][0].isascii()),
              sum(not k[0].isascii() for k in keys), len(keys),
              sum(len(v) == 2 for v in by_row.values()), sum(len(v) == 2 for v in by_key.values()),
              int(can_fold), sep="\t")
