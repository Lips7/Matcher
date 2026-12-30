"""Offline cross-check only. All ratios follow native_report paired logs and each panel's own A/A."""
from pathlib import Path
import csv, sys, hashlib, math, statistics as st
from collections import defaultdict
from functools import lru_cache
here=Path(__file__).resolve().parent
root = Path(sys.argv[1]) if len(sys.argv)>1 else here.parents[1]
sys.path.insert(0,'/workspace/Matcher/scripts/perf')
import native_report as n
@lru_cache(maxsize=None)
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def verify(p):
    for row in p.read_text().splitlines():
        digest, key=row.split('  ',1)
        assert sha((p.parent/key).resolve())==digest, (p,key)
ref={}
weights={}
for k,u,proof,w in csv.reader((root/'sixteenth/repeats/cases.tsv').open(),delimiter='\t'):
    ref[k]=u,proof
    weights[k]=float(w)
table={}
def add(tag,path,mode,reverse=False,diag=False):
    data=table.setdefault(tag,{})
    if diag:
        pre=path.parent.parent
        refpath=path.with_name(path.stem[:-1]+'0.tsv')
        verify(pre/'worker.sha256')
        for f in [refpath,path]:
            for row in f.with_suffix('.sha256').read_text().splitlines():
                digest, key=row.split('  ',1)
                assert sha(pre/key)==digest
    else:
        refpath=path.with_name('natural-other'+mode+'-aa.tsv')
        for f in [refpath,path]:
            verify(f.with_suffix('.digests'))
    plan={}
    noise=n.drift(n.read(refpath,plan=plan))
    raw=n.read(path,plan=plan)
    for row in csv.DictReader(path.open(),delimiter='\t'):
        k=row['cell']
        if k in ref:assert ref[k]==(row['units_per_pass'],row['proof'])
    for k in raw.keys() & ref.keys():
        assert k not in data
        v=raw[k]
        if reverse:v=[(-a,-b) for a,b in v]
        data[k]=(*map(st.median,zip(*v)),n.direction(v,noise))
for tag,study,v,reverse in [('s12','twelfth/contracts','source12',False),('s12rev','twelfth/reverse','views11',True),('seg12','twelfth/contracts','segments12',False),('ext12','twelfth/shifted','extended12',False),('f13','thirteenth/translation','full13',False),('w13','thirteenth/translation','weave13',False),('s16','sixteenth/fusion','solid16',False)]:
    for mode in ['','-batch']:
        path=root/study/'runs'/('natural-other'+mode+'-'+v+'.tsv')
        add(tag,path,mode,reverse)
for i in (1,2):
    for lang in ['ar','he','hi']:
        path=root/'seventeenth/crossover/runs'/f'{lang}-{i}.tsv'
        add('sw'+str(i),path,'',diag=True)
for tag,d in table.items():assert len(d)=={'s12rev':48,'sw1':72,'sw2':72}.get(tag,192)
def group(k):
    _,fixture,api=k.split('/')
    lang,width,shape=fixture.split('-')
    batch=api.startswith('batch_')
    api=api.removeprefix('batch_').removesuffix('_into')
    cat='complete' if api in ('find_all','match_ids') else api
    return lang,shape,'B' if batch else 'S',cat
groups=defaultdict(list)
for k in sorted(ref):
    lang,sh,mode,cat=group(k)
    for source in [lang]+(['target'] if lang!='ru' else []):
        for w in ['all',sh[:4],sh]:
            for m in [mode,'SB']:
                for c in [cat,'selected' if cat!='is_match' else 'witness']:
                    groups[(source,w,m,c)].append(k)
def summary(tag,cells):
    d=table[tag]
    if any(k not in d for k in cells):return ['']*6
    total=math.fsum(weights[k] for k in cells)
    out=[math.expm1(st.mean(d[k][i] for k in cells)) for i in range(2)] + [math.fsum(weights[k]*math.expm1(d[k][i]) for k in cells)/total for i in range(2)]
    return [f'{q*100:+.3f}' for q in out]+[sum(d[k][2]==sgn for k in cells) for sgn in (-1,1)]
with (here/'bygroup.tsv').open('w') as f:
    writer=csv.writer(f,delimiter='\t',lineterminator='\n')
    writer.writerow(['source','shape','mode','query','n','weight']+[tag+'_'+m for tag in table for m in ['cpu','wall','fixed_cpu','fixed_wall','down','up']])
    print('Equal-API CPU geomean %, only complete contracts S+B. s12 source12/views11. s12rev witnesses only. f13/views11. s16/source12.')
    print('source shape n',*table)
    for g,cells in sorted(groups.items()):
        rows=[summary(tag,cells) for tag in table]
        writer.writerow([*g,len(cells),sum(weights[k] for k in cells)]+sum(rows,[]))
        if g[2:] == ('SB','complete'):print(g[0],g[1],len(cells),*(z[0] for z in rows))
with (here/'bycell.tsv').open('w') as f:
    writer=csv.writer(f,delimiter='\t',lineterminator='\n')
    writer.writerow(['cell','units','proof','weight']+[tag+'_'+m for tag in table for m in ['cpu','wall','direction']])
    for k in sorted(ref):
        writer.writerow([k,*ref[k],weights[k]]+sum([([f'{100*math.expm1(t[k][i]):+.3f}' for i in range(2)]+[t[k][2]]) if k in t else ['', '', ''] for t in table.values()],[]))
print('Single and batch by source, CPU/wall fixed weights %, counts beyond noise in all pairs')
for g,cells in sorted(groups.items()):
    if g[0] in ('ar','he','hi','ru','target') and g[1] in ('head','tail') and g[2] in ('S','B') and g[3]=='selected':
        print(g[:3],len(cells),*(summary(tag,cells)[2:] for tag in ('s12','s12rev','f13','s16')))
