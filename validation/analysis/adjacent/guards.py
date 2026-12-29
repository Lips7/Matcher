"""Upper bounds for sharing raw and transformed boundary checks on the same indexed spelling."""
from collections import Counter, defaultdict
from count import args, fold, parse, events, roots

totals = defaultdict(Counter)
print("panel\tcase\tremap\trows\tdual\tboth\tmixedPairBoth\tvisits\tdualVisits\tbothVisits\tbothPairVisits",flush=True)
for panel, root in roots.items():
    folder = args.scratch / root / "external"
    for line in (folder / "index.tsv").read_text().splitlines():
        name, kind, n, m = line.split("\t")
        if kind != "mixed" or "-long-" in name:
            continue
        words = (folder / (name + ".rules")).read_text().rstrip("\n").split("\n")
        docs = (folder / (name + ".docs")).read_text().rstrip("\n").split("\n")
        table = parse(words, kind)
        keys = sorted(fold(k) for k in table)
        remap = any(k != fold(k) and any(raw for raw, *_ in targets) for k, targets in table.items())
        eligible = remap and not keys[len(keys)//2][0].isascii()
        dual = {k for k,t in table.items() if len({raw for raw, *_ in t})==2}
        both = {k for k in dual if len({raw for raw, g, *_ in table[k] if any(g)}) == 2}
        pairs = {k for k in both if len(table[k])==2}
        hits = Counter(k for items in events(table, docs, True) for k in items)
        print(panel,name,int(eligible),len(table),len(dual),len(both),len(pairs),hits.total(),sum(hits[k] for k in dual),sum(hits[k] for k in both),sum(hits[k] for k in pairs),sep="\t",flush=True)
