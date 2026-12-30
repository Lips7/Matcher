"""Replay scope/measure.py. Never compare signatures across rule kinds."""
from pathlib import Path
from collections import defaultdict
from hashlib import sha256
import math, statistics as st, csv, random, sys
root=Path(__file__).resolve().parent
partial='--partial' in sys.argv
def lines(path):
    with path.open() as f:yield from csv.reader(f,delimiter='\t')
def named(path):
    with path.open() as f:yield from csv.DictReader(f,delimiter='\t')
def check(path):
    for row in path.read_text().splitlines():
        digest,name=row.split('  ',1)
        assert sha256((root/name).read_bytes()).hexdigest()==digest,name
def gmean(x):return math.exp(st.fmean(map(math.log,x)))
def data():
    check(root/'preregistered')
    if not partial:assert (root/'all.done').exists()
    cases={r[1]:r for r in lines(root/'prepared/cross.tsv')}
    variants=('literal','expression','normalize','mixed','literal')
    signatures={};seen=set()
    for path in sorted((root/'plans').glob('*.tsv')):
        raw=root/'runs'/path.name
        if partial and not raw.with_suffix('.tsv.sha256').exists():continue
        check(raw.with_suffix('.tsv.sha256'))
        cpu=path.stem.split('-')[0]
        it=iter(named(raw))
        for name,api,num in lines(path):
            family,fixture,src,length,scale,docs,size,nb=cases[name]
            assert fixture==name and num==docs and (name,api) not in seen
            seen.add((name,api))
            op=api.removeprefix('batch_').removesuffix('_into')
            assert op in ('find','find_all','is_match','match_ids')
            order=list(range(5))
            random.Random(sha256((name+'/'+api).encode()).digest()).shuffle(order)
            sample=defaultdict(list)
            for pair in (0,1):
                if pair:order.reverse()
                passes={}
                for slot,i in enumerate(order+order[::-1]):
                    r=next(it)
                    assert [r[j] for j in ('name','api','cpu','variant','docs')]==[name,api,cpu,variants[i],docs]
                    assert [int(r[j]) for j in ('pair','slot','side')]==[pair,slot,i]
                    count=int(r['passes'])
                    assert count>0 and passes.setdefault(i,count)==count
                    assert len(r['proof'])==16 and signatures.setdefault((name,variants[i]),r['proof'])==r['proof']
                    for clock in ['cpu','wall']:
                        val=int(r[clock+'_ns'])
                        assert val>0
                        sample[clock,pair,i].append(val/(count*int(docs)))
            mode='batch' if api.startswith('batch_') else 'single'
            for clock in ['cpu','wall']:
                costs=[[st.fmean(sample[clock,pair,i]) for i in range(5)] for pair in (0,1)]
                for i,kind in enumerate(['raw_control','expression','normalize','mixed']):
                    j=[4,1,2,3][i]
                    denom=[c[0] if j==4 else gmean([c[0],c[4]]) for c in costs]
                    changes=[c[j]/d for c,d in zip(costs,denom)]
                    yield dict(fixture=name,src=src,scale=scale,family=family,mode=mode,length=length,api=op,
                               clock=clock,variant=kind,raw=gmean(denom),ratio=gmean(changes),forward=changes[0],reverse=changes[1])
        assert next(it,None) is None
    if not partial:
        assert len(seen)==1152 and len(signatures)==576
        assert {p.name for p in (root/'plans').glob('*.tsv')}=={p.name for p in (root/'runs').glob('*.tsv')}
def fixed(v):return math.fsum(r['raw']*r['ratio'] for r in v)/math.fsum(r['raw'] for r in v)
def summarize(records):
    groups=defaultdict(list)
    for r in records:
        for group in ('all',r['length'],r['family'],r['api'],r['scale'],r['family']+'/'+r['length'],r['length']+'/'+r['api']):
            groups[group,r['mode'],r['variant'],r['clock']].append(r)
    print('group mode variant clock n sources equal_pct raw_weighted_pct forward_pct reverse_pct omit_min_pct omit_max_pct within10')
    for k,v in sorted(groups.items()):
        src={r['src'] for r in v}
        omitted=[fixed([r for r in v if r['src']!=s]) for s in src] if len(src)>1 else [math.nan]
        values=[gmean(r['ratio'] for r in v),fixed(v),gmean(r['forward'] for r in v),gmean(r['reverse'] for r in v),min(omitted),max(omitted)]
        print(*k,len(v),len(src),*(f'{100*(x-1):+.2f}' for x in values),sum(1/1.1<=r['ratio']<=1.1 for r in v))
if __name__=='__main__':
    if not __debug__: raise SystemExit('run with assertions enabled')
    rec=list(data())
    if '--cells' in sys.argv and rec:
        out=csv.DictWriter(sys.stdout,fieldnames=list(rec[0]),delimiter='\t',lineterminator='\n')
        out.writeheader();out.writerows(rec)
    else:summarize(rec)
