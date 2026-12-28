from pathlib import Path
from random import Random
from csv import DictReader
import os
F=Path('/workspace/scratch/flow')
B=F.parent/'batchlab'
D=F/'plans'
def write(name,cells):
    seq=list(dict.fromkeys(cells))
    Random(82879).shuffle(seq)
    (D/(name+'.txt')).write_text(''.join(s+'\n' for s in seq))
    if '@' in seq[0]:
        control=[s.split(',')[0]+','+s.partition('@')[2].split(',')[0]+':'+s.split(':')[-1] for s in seq]
        (D/(name+'-control.txt')).write_text(''.join(s+'\n' for s in control))
ref=[cell for part in ['corpus-dev','holdout','varied','varheld'] for cell in (F/('ref-'+part)/'samples.txt').read_text().splitlines()]
write('paths', ref)
write('slower',[s for s in ref if '@rows,batch:' in s])
source=[]
for path in sorted((B/'raw/checked').glob('*/ir.tsv')):
    with path.open() as file:
        source.extend(DictReader(file,delimiter='\t'))
def cell(r):
    return '/'.join(r[k] for k in ('suite','case','query'))
write('batch',[cell(r) for r in source if r['query'].startswith('batch_')])
write('singles',[cell(r) for r in source if r['query']!='build' and not r['query'].startswith('batch_') and r['suite'] not in ('matrix','batch')])
write('compound',[cell(r) for r in source if 'compound' in r['case']])
write('fresh',[f"external/{l.split()[0]}/{api}" for l in (F/'data/external/index.tsv').read_text().splitlines() for api in ('batch_is_match','batch_find_any','batch_match_ids','batch_find','batch_find_all','is_match','find','match_ids_into','find_all_into')])
write('shapes',(B/'revised/results/mixedtails.txt').read_text().splitlines()+(B/'revised/results/sizes.txt').read_text().splitlines())
write('control',[(cell(r)) for r in source if r['query'] in ('batch_is_match','batch_find','find','is_match','batch_find_all','batch_match_ids') and r['suite'] in ('batch','corpus-dev','varied')][::4])
