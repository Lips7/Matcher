"""Describe distinct guarded spellings that project onto one key in the scalar screen."""
from collections import defaultdict
from count import args, parse, fold, roots
from pathlib import Path
import csv
path=Path(__file__).resolve().parent
print("panel case projectedAliases rawSourceHits projectedHits")
for row in csv.DictReader((path/"guard_bound.tsv").read_text().splitlines(),delimiter="\t"):
    if row["changedRaw"] != "1" or row["medianWide"] != "1" or row["dualProjectedKeys"] == "0":
        continue
    panel, name = row["panel"], row["case"]
    folder=args.scratch/roots[panel]/"external"
    docs=(folder/(name+".docs")).read_text().splitlines()
    table=parse((folder/(name+".rules")).read_text().splitlines(),"mixed")
    by_key=defaultdict(set)
    for k, values in table.items():
        for raw, guard, *_ in values:
            if any(guard):
                by_key[fold(k)].add((k,raw))
    for key, targets in by_key.items():
        if len({raw for _, raw in targets}) != 2:
            continue
        assert len({k for k,_ in targets}) > 1
        def count(items, pattern):
            return sum(s.startswith(pattern,i) for s in items for i in range(len(s)))
        source = sum(count(docs,k) for k,raw in targets if raw)
        projected = count(map(fold, docs),key)
        print(panel,name,len(targets),source,projected)
