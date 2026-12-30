"""Diagnose reached and untouched sources using the panel manifest only."""
import csv,sys
from collections import Counter,defaultdict
from pathlib import Path
panel=Path(sys.argv[2])
families={r[1]:(r[0],r[2],r[4]) for r in csv.reader((panel/'cross.tsv').open(),delimiter='\t')}
stats=defaultdict(Counter)
roots=defaultdict(set)
words=defaultdict(set)
fields="rows hit miss raw_winner groups raw_views norm_views owned owned_bytes mapped mapped_bytes source steps raw_checks rejected reverse".split()
for row in csv.DictReader(Path(sys.argv[1]).open(),delimiter='\t'):
    name,mode=row['name'].rsplit('-',1)
    assert mode==row['mode']
    family,origin,scale=families[name]
    for split in ('all',family):
        key=(mode,row['class'],split)
        roots[key].add(origin)
        words[key].add((origin,scale))
        stats[key].update({k:int(row[k]) for k in fields})
print("mode class family origins vocabularies",*fields)
for mode in ('mixed','normalize'):
    for role in ('stream','fallback'):
        for split in ('all','novel','unseen'):
            key=mode,role,split
            print(*key,len(roots[key]),len(words[key]),*[stats[key][k] for k in fields])
