"""Cost coverage of complete scans, one invocation per cell from prior saved joint9 side 1."""
from pathlib import Path
from collections import defaultdict
from statistics import median
from argparse import ArgumentParser
import csv
root=Path(__file__).resolve().parent
parser=ArgumentParser(description=__doc__)
parser.add_argument('--runs',type=Path,default=root.parents[1]/'ninth'/'integration'/'runs')
a=parser.parse_args()
active=dict(x.split('\t') for x in (root/'active.tsv').read_text().splitlines())
samples=defaultdict(list)
for panel in 'natural-other natural-cjk novel-s novel-hold-s language-s fresh-eval confirm-eval hold-eval rules-eval'.split():
    with (a.runs/f'{panel}-joint9.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            suite,fixture,method=row['cell'].split('/')
            if method.startswith('batch_') or row['side']!='1':continue
            lang,width,kind=fixture.split('-',2)
            samples[fixture,width,method].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
assert len(samples)==129*3*4 and {len(v) for v in samples.values()}=={16}
assert len(active)==81 and set(active)<=set(fixture for fixture,_,_ in samples)
print('width methods total_cells ns active_cells active_case active_other active_both')
for width in ('short','medium','long','all'):
    for contract in ('all','complete','match_ids_into','find_all_into'):
        groups=defaultdict(float)
        for (fixture,w,method),v in samples.items():
            if width!='all' and width!=w:continue
            complete=method in ('match_ids_into','find_all_into')
            if contract!='all' and (not complete or contract not in ('complete',method)):continue
            cost=median(v)
            groups['all']+=cost
            groups['count']+=1
            if complete and fixture in active:
                groups[active[fixture]]+=cost
                groups['both']+=cost
                groups['active']+=1
        print(width,contract,int(groups['count']),round(groups['all']),int(groups['active']),*(f'{groups[tag]/groups["all"]:.2%}' for tag in ('case','other','both')))
