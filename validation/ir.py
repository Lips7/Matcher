"""Equal-work Callgrind data. Keep construction separate from querying."""
from collections import defaultdict
from pathlib import Path
from csv import DictReader
from math import expm1,log
from statistics import mean,median
import sys
root=Path(__file__).resolve().parent/'ir'
def read(label):
    values={}
    for f in sorted((root/label).glob('*/ir.tsv')):
        for row in DictReader(f.open(),delimiter='\t'):
            k=(f.parent.name,*[row[c] for c in ('suite','case','query','units','proof')])
            assert k not in values
            values[k]=int(row['Ir'])
    return values
a=read('horizon-start');b=read(sys.argv[1] if len(sys.argv)>1 else 'horizon-char-tail')
assert a and a.keys()==b.keys(),(len(a),len(b),list(a.keys()^b.keys())[:3])
print(len(a),'matching rows including units and proofs')
groups=defaultdict(lambda:defaultdict(list))
for (panel,suite,case,api,n,proof),base in a.items():
    mode='build' if api=='build' else 'batch' if api.startswith('batch_') else 'single'
    for key in [(mode,'all'),(mode,panel)]:
        groups[key][(suite,case)].append(log(b[panel,suite,case,api,n,proof]/base))
for key,rows in sorted(groups.items()):
    values=[mean(v) for v in rows.values()]
    print(*key,len(values),sum(map(len,rows.values())),f'{expm1(mean(values)):+.2%}',f'{expm1(median(values)):+.2%}')
