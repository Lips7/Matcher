"""Offline comparison from paired native TSVs, independent of native_report.py."""
import argparse
import csv
import hashlib
import math
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median

HERE=Path(__file__).resolve().parent
BASE_DIGEST='0469aeb386ae56092c7906250a1860fb6d822cc2150ced52f31bd6d96f3be2ac'


def read(p):
    with p.open() as f:
        yield from csv.DictReader(f,delimiter='\t')


def check_hash(path, expected):
    assert hashlib.sha256(path.read_bytes()).hexdigest()==expected,path


def measures(path, cells):
    blocks=defaultdict(list)
    for row in read(path):
        k=row['cell']
        w=cells[k]
        assert (w['cpu'],w['units'],w['proof'])==(row['cpu'],row['units_per_pass'],row['proof'])
        b=int(row['block'])
        assert int(row['pair'])==b//4 and 0<=b<8
        blocks[k,b].append(row)
    assert len(blocks)==len(cells)*8 and {k for k,b in blocks}==cells.keys()
    out={}
    for k in cells:
        logs=[[],[]]
        for b in range(8):
            entries=blocks[k,b]
            assert [r['slot'] for r in entries]==list('0123')
            assert len({r['passes'] for r in entries})==1 and int(entries[0]['passes'])>0
            assert ''.join(r['side'] for r in entries)==('0110' if (b+b//4)%2==0 else '1001')
            for i,clock in enumerate(('cpu_ns','wall_ns')):
                t=[0,0]
                for r in entries:
                    assert int(r[clock])>0
                    t[int(r['side'])]+=int(r[clock])
                logs[i].append(math.log(t[1]/t[0]))
        out[k]=tuple((median(v[:4]),median(v[4:])) for v in logs)
    return out


def drift(values):
    n=math.ceil(len(values)*.9)-1
    return [sorted(abs(median(v[i])) for v in values.values())[n] for i in (0,1)]


def classify(w, routes):
    _,name,api=w['cell'].split('/')
    batch=api.startswith('batch_')
    api=api.removeprefix('batch_').removesuffix('_into')
    suite=w['suite']
    p=w['panel']
    mode='batch' if batch else 'single'
    size='mixed' if suite=='software' else next(x for x in ('short','medium','long') if '-'+x+'-' in name)
    origin=name.split('-')[1 if suite in ('books','vocab','software') else 0]
    full=api in ('find_all','match_ids')
    groups=['all','api.'+api,'complete' if full else 'early','panel.'+p]
    if suite=='words' or name.endswith('-raw64'):
        groups+=['other_plan']
        return mode,size,origin,groups
    r=routes[name]
    assert int(r['docs'])==int(w['units'])
    family=r['family']
    table=int(r['table'])
    rows=int(r['through'])
    visits=int(r['reports'])
    if batch and api!='is_match':
        rows-=int(r['batch_overlap_rows'])
        visits-=int(r['batch_overlap_reports'])
    assert visits>=0 and rows>=0
    groups+=['table' if table else 'no_table','family.'+family]
    if family=='folded_case':
        groups+=['case.hold' if p.startswith('novel-hold') else 'case.dev']
        groups+=['case.'+name.split('-')[-1]]
    if p.startswith('novel'):
        groups+=['novel']
    else:
        groups+=['outside_novel']
    if p.startswith(('novel-hold','hold-')):
        groups+=['hold']
    if not table:
        route='no_table'
    elif api=='is_match':
        if r['witness_bound']=='0':
            route='remap_witness'
        elif family=='folded_case':
            route='possible'
        elif family=='folded_long' and size!='long':
            route='quads'
        else:
            route='unknown'
    elif not rows:
        if batch and int(r['through']):
            route='native'
        elif family=='folded_long':
            route='quads'
        else:
            route='other_skip'
    elif not visits:
        route='zero'
    elif api=='find' and size in ('long','mixed'):
        route='long_find'
    else:
        route='exposed'
    groups+=['route.'+route]
    if route not in ('unknown','long_find','possible','exposed'):
        groups+=['control']
    if route in ('long_find','possible','exposed'):
        groups+=['possible']
    if family=='folded_case' and (full or api=='find'):
        groups+=['case.'+api]
    if full:
        active=route=='exposed'
        scope='on' if active else 'off'
        groups+=['full.'+scope,'full.'+route,'full.'+scope+'.'+api]
        if family=='folded_case':
            assert active or batch
            groups+=['full.case','full.case.'+scope,
                     'full.case.'+('hold' if p.startswith('novel-hold') else 'dev'),
                     'full.case.'+name.split('-')[-1]]
            if active: groups+=['full.case.'+scope+'.'+('hold' if p.startswith('novel-hold') else 'dev')]
        if active:
            groups+=['full.on.'+family]
            if not p.startswith('novel'):groups+=['full.on.outside_novel']
            if rows==int(r['docs']) and int(r['cuts'])==0:
                groups+=['full.all_rows']
            else:
                groups+=['full.partial']
        if family=='folded_long':groups+=['full.quads_family']
        if p.startswith('hold-'):groups+=['full.hold']
        if suite in ('books','vocab','software'):
            groups+=['full.'+origin]
    assert len(groups)==len(set(groups)),groups
    return mode,size,origin,groups


def summaries(record):
    total=math.fsum(row[0] for row in record)
    n=len(record)
    def fixed(part,i,j=None):
        return math.fsum(row[0]*math.expm1(median(row[1][i]) if j is None else row[1][i][j])
                         for row in part)/math.fsum(row[0] for row in part)
    origins=sorted(set(r[4] for r in record))
    drop=[]
    if len(origins)>1:
        for origin in origins:
            drop.append(fixed([r for r in record if r[4]!=origin],0))
    c,w=map(lambda i:fixed(record,i),(0,1))
    geo=[math.expm1(math.fsum(median(r[1][i]) for r in record)/n) for i in (0,1)]
    ref=[math.fsum(r[0]*math.expm1(median(r[2][i])) for r in record)/total for i in (0,1)]
    pair=[fixed(record,i,j) for i in (0,1) for j in (0,1)]
    sig=Counter(r[3] for r in record)
    vals=[*geo,c,w,*ref,*pair,min(drop,default=None),max(drop,default=None)]
    return [n,len(origins),round(total,3),*('' if v is None else f'{100*v:+.3f}' for v in vals),sig[-1],sig[1]]


def analyze(root,name,panels,routes):
    archive={line.split()[1]:line.split()[0] for line in (root/'checksums.sha256').read_text().splitlines()}
    check_hash(root/'results/labels',archive['results/labels'])
    labels=(root/'results/labels').read_text().splitlines()
    by=defaultdict(list)
    workers=set()
    for panel,cells in panels.items():
        plan='plans/'+panel+'.txt'
        check_hash(root/plan,archive[plan])
        assert set((root/plan).read_text().splitlines())==cells.keys()
        pairs=[]
        for v in ('aa',name):
            cpus={w['cpu'] for w in cells.values()}
            assert len(cpus)==1
            worker='views11' if v=='aa' else v
            line=f'{cpus.pop()} {panel} {v} on-views11 on-{worker} 3 4 2'
            assert labels.count(line)==1,line
            f=f'runs/{panel}-{v}.tsv'
            check_hash(root/f,archive[f])
            a,b,c=[r.split()[0] for r in (root/f).with_suffix('.digests').read_text().splitlines()]
            assert a==BASE_DIGEST and c==archive[plan]
            if v=='aa':assert b==a
            else:workers.add(b)
            pairs.append(measures(root/f,cells))
        ref,actual=pairs
        noise=drift(ref)
        for k,w in cells.items():
            mode,size,origin,groups=classify(w,routes)
            sign=0
            for d in (-1,1):
                if all(d*x>noise[i] for i,pair in enumerate(actual[k]) for x in pair):sign=d
            for group in set(groups):
                for width in ('all',size):
                    by[w['suite'],mode,width,group].append((float(w['ns']),actual[k],ref[k],sign,origin))
    assert len(workers)==1
    print(name,workers.pop(),sum(len(c) for c in panels.values()),'cells verified')
    for key,record in sorted(by.items()):
        yield [name,*key,*summaries(record)]


def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('--root',type=Path,default=next((r for r in HERE.parents if (r/'heads/runs').is_dir()),HERE.parent))
    ap.add_argument('--first20',type=Path,help='optional completed inline-reports directory')
    ap.add_argument('--out',type=Path)
    a=ap.parse_args()
    panels=defaultdict(dict)
    for w in read(HERE/'weights.tsv'):
        panels[w['panel']][w['cell']]=w
    assert len(panels)==31 and sum(map(len,panels.values()))==4142
    routes={r['name']:r for r in read(HERE/'routes.tsv')}
    jobs=[('links15',a.root/'heads'),('evidence15',a.root/'subscribers'),('rows15',a.root/'subscribers')]
    if a.first20:jobs=[('first20',a.first20)]
    data=[]
    for name,root in jobs:
        data.extend(analyze(root,name,panels,routes))
    outfile=a.out or HERE/('first20.tsv' if a.first20 else 'summary.tsv')
    with outfile.open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow('variant suite mode width group cells origins ref_ns gCPU gWall CPU wall aaCPU aaWall CPU_0 CPU_1 wall_0 wall_1 drop_min_CPU drop_max_CPU lower higher'.split())
        w.writerows(data)


if __name__=='__main__':
    main()
