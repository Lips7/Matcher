import csv
from collections import Counter
from pathlib import Path
def load(path): return list(csv.DictReader(open(path), delimiter='\t'))
probe=load('maskprobe.tsv')
for suite in ['corpus-dev','varied']:
    expected=[{k:v for k,v in row.items() if k!='Ir'} for row in load(f'../../raw/final/{suite}/ir.tsv')]
    actual=load(f'maskprobe-{suite}.tsv')
    assert actual==expected,(suite,len(actual),len(expected))
    print(suite, 'proofs verified',len(actual))
primary={'is_match','find','match_ids_into','find_all_into'}
measures=list(probe[0])[3:]
lookup={(r['suite'],r['case'],r['api']):[int(r[k]) for k in measures] for r in probe}
for (suite,case,api),data in lookup.items():
    if api.startswith('batch_'):
        assert data==lookup[suite,case,api[6:]],(suite,case,api)
print('batch counters agree with serial analogs')
print('\t'.join(['suite','group','apis','rows','rows_duplicating']+measures))
for suite in ['corpus-dev','varied']:
    for name,apis in [('primary',primary),('serial',None)]:
        rows=[r for r in probe if r['suite']==suite and not r['api'].startswith('batch') and (apis is None or r['api'] in apis)]
        for case in ['all']+sorted({r['case'] for r in rows if int(r['eligible'])}):
            some=[r for r in rows if case=='all' or r['case']==case]
            vals=[suite,case,name,len(some),sum(int(r['repeated'])>0 for r in some)]+[sum(int(r[k]) for r in some) for k in measures]
            print('\t'.join(map(str,vals)))
