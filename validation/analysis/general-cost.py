"""One call per ordinary expression API cell using side 1 in previously saved joint9 samples."""
from pathlib import Path
from collections import defaultdict
from statistics import median
from argparse import ArgumentParser
import csv
root=Path(__file__).resolve().parent
parser=ArgumentParser(description=__doc__)
parser.add_argument('--runs',type=Path,default=root.parent/'ninth'/'integration'/'runs')
parser.add_argument('--coverage',type=Path,default=root/'general-coverage.txt')
a=parser.parse_args()
gate={}
with a.coverage.open() as f:
    for row in csv.DictReader(f,delimiter=' '):
        if row['family']=='all':continue
        assert row['case'] not in gate
        gate[row['case']]=row
samples=defaultdict(list)
for panel in 'natural-other natural-cjk novel-s novel-hold-s language-s fresh-eval confirm-eval hold-eval rules-eval'.split():
    with (a.runs/f'{panel}-joint9.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            suite,fixture,method=row['cell'].split('/')
            if method.startswith('batch_') or row['side']!='1':continue
            loc,width,kind=fixture.split('-',2)
            case=loc+'-short-'+kind
            assert case in gate
            samples[case,width,method].append(int(row['cpu_ns'])/int(row['passes'])/int(row['units_per_pass']))
assert len(samples)==129*3*4 and {len(v) for v in samples.values()}=={16}
print('width methods cells ns VBMI/NEON AVX2 SSSE3/Wasm caseFamily')
for width in ('short','medium','long','all'):
    for contract in ('all','complete'):
        by_group=defaultdict(float)
        for (case,w,method),v in samples.items():
            if width!='all' and width!=w:continue
            if contract=='complete' and method not in ('match_ids_into','find_all_into'):continue
            cost=median(v)
            by_group['all']+=cost
            by_group['count']+=1
            for k,t in enumerate((('sparse128','sparse64','sparse32') if w=='long' else ('eligible512','eligible96','eligible48'))):
                by_group[k]+=cost*int(gate[case][t])
            if gate[case]['family']=='case':
                by_group['case']+=cost
        print(width,contract,int(by_group['count']),round(by_group['all']),*(f'{by_group[tag]/by_group["all"]:.2%}' for tag in (0,1,2,'case')))
