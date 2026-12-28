from collections import defaultdict
from math import exp,log
from statistics import median,mean
from pathlib import Path
import csv,sys
root=Path(__file__).parent
for k in sys.argv[1:]:
    rows=[]
    groups=defaultdict(list)
    for row in csv.DictReader((root/(k+'.log')).open(),delimiter='\t'):
        cell=row['cell'];_,name,api=cell.split('/')
        val=log(1+float(row['CPU/unit'].strip('%'))/100)
        groups[api].append(val)
        for g in name.split('-'):groups[g].append(val)
        groups['total'].append(val)
    print(k)
    for group,vals in sorted(groups.items()):
        print(f'{group:20s} {len(vals):4d} CPU {(exp(mean(vals))-1)*100:+6.2f}% Median {(exp(median(vals))-1)*100:+6.2f}% >5%/{sum(v>log(1.05) for v in vals)} <-5%/{sum(v<log(.95) for v in vals)}')
