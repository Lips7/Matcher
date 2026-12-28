"""Cross-check weighting and remeasurements independently of the main table."""
import sys
endpoint = sys.argv[1] if __name__=='__main__' and len(sys.argv)>1 else 'char-tail'
from check import changes,emit,load,n,root
from collections import defaultdict
from csv import DictReader
from statistics import median
from math import expm1

def reduced(groups):
    rows=defaultdict(list)
    for g in groups:
        cells,d=load(g,endpoint)
        for cell,pairs in cells.items():
            suite,case,api=cell.split('/')
            kind='batch' if api.startswith('batch_') else 'single'
            key=api.removeprefix('batch_')
            if key not in {'is_match','find','match_ids_into','find_all_into','match_ids','find_all'}:continue
            if kind=='single' and key in ('find_all','match_ids'):continue
            row=(cell,pairs,d)
            if suite!='external':
                rows[kind+' '+suite].append(row)
                if suite.startswith('corpus-'):rows[kind+' real corpus'].append(row)
                continue
            lang,length,family=case.split('-',2)
            rows[kind+' all'].append(row)
            rows[kind+' '+lang].append(row)
            rows[kind+' '+length].append(row)
            if not family.startswith('mixed'):rows[kind+' without mixed'].append(row)
            if family in ['frequent','midrank','infrequent','large']:rows[kind+' plain only'].append(row)
    print(' '.join(groups),'(one API per result contract)')
    for key in sorted(rows):emit(key,rows[key])

def repeat(groups):
    print('Retimed previously flagged cells only, selection is conditional')
    for g in groups:
        orig,d=load(g,endpoint)
        up={c for c in orig if n.direction(orig[c],d)>0}
        if not up:continue
        key=g+('-replicate' if endpoint=='key-ids' else '-retest')
        cells,dr=load(key,endpoint)
        assert up==cells.keys(),(key,len(up),len(cells))
        emit(key,[(c,pairs,dr) for c,pairs in cells.items()])
        costs=defaultdict(lambda:defaultdict(list))
        with (root/'runs'/(key+'-'+endpoint+'.tsv')).open() as f:
            for r in DictReader(f,delimiter='\t'):
                costs[r['cell']][r['side']].append(int(r['cpu_ns'])/int(r['passes'])/int(r['units_per_pass']))
        print('repeat A/A p90: CPU, wall',g,*(f'{expm1(x):.2%}' for x in dr))
        for c,pairs in sorted(cells.items()):
            both=n.direction(pairs,dr)>0
            if not both and not all(cpu>dr[0] for cpu,wall in pairs):continue
            t=[median(costs[c][k]) for k in ['0','1']]
            orig_cpu=expm1(changes(orig[c])[0])
            cpu,wall=map(expm1,changes(pairs))
            print('again' if both else 'cpu-only',g,c,f'initial {orig_cpu:+.2%}, repeat {cpu:+.2%} CPU {wall:+.2%} wall, marginal medians {t[0]:.2f} to {t[1]:.2f} ns/unit')

if __name__=='__main__':
    base=['singles','batch']
    ext=['fresh','confirm','fresh-more','confirm-more']
    hold=['hold-single','hold-batch']
    for group in [base,ext,hold,['unseen']]:reduced(group)
    repeat(base+ext+hold+['hold-build','rules-ordinary','scripts','matrix-direct','unseen'])
    from check import report
    for phase in dict.fromkeys(['delivery','offset','key-ids',endpoint]):
        rows=[]
        for name in ['hold-single','hold-batch']:
            values,d=load(name,phase)
            for c,v in values.items():
                if '-long-norm/' in c and c.endswith(('/find','/batch_find','/find_all_into','/batch_find_all')):
                    rows.append((c,v,d))
        emit(phase+' long normalized positions',rows)
    print('Ordinary tradeoffs, all languages in each indicated family')
    subgroups=defaultdict(list)
    for name in ('rules-ordinary','singles','fresh','confirm','batch'):
        values,d=load(name,endpoint)
        for c,v in values.items():
            suite,case,api=c.split('/')
            if case.endswith('-choices'):
                subgroups[case.split('-')[1]+' choices '+api].append((c,v,d))
            if case in ('zh-short-normalize','han-compound-32'):
                subgroups[case+' '+api].append((c,v,d))
            if case.endswith('-short-frequent') and api.startswith('batch_'):
                subgroups['frequent short '+api].append((c,v,d))
    for key,rows in sorted(subgroups.items()):emit(key,rows)
