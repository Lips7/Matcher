"""Compare same-contract programs on registered workloads. Preserve every order and input."""
import csv,sys,math,statistics as st
from collections import defaultdict
from pathlib import Path
from hashlib import sha256
import native_report as n
def verify(file,base):
    for line in file.read_text().splitlines():
        digest,name=line.split('  ',1)
        assert sha256((base/name).read_bytes()).hexdigest()==digest,name
def load(root,partial):
    verify(root/'preregistered',root)
    if not partial:assert (root/'all.done').exists()
    seen=set()
    expected=tuple((p,p*4+i,('0110','1001')[(p+i)%2]) for p in range(2) for i in range(4))
    for plan in sorted((root/'plans').glob('*.txt')):
        files=[root/'runs'/(plan.stem+'-'+tag+'.tsv') for tag in ('aa','ab')]
        if partial and not all(f.with_suffix('.sha256').exists() for f in files):continue
        for f in files:verify(f.with_suffix('.sha256'),root)
        check={};weights={}
        aa=n.read(files[0],plan=check,cpu_weights=weights)
        ab=n.read(files[1],plan=check)
        cells=plan.read_text().splitlines()
        assert set(cells)==aa.keys()==ab.keys() and len(set(cells))==len(cells)
        layout,details=check['schedule']
        assert tuple(layout)==expected and all(str(k[2][0])==plan.stem.split('-')[0] for k in details)
        noise=n.drift(aa)
        for cell in cells:
            assert cell not in seen;seen.add(cell)
            _,name,api=cell.split('/')
            source,band,size,variant=name.split('-')
            mode='batch' if api.startswith('batch_') else 'single'
            op=api.removeprefix('batch_').removesuffix('_into')
            target=op=='find'
            units,cost=weights[cell]
            logs=ab[cell]
            assert len(logs)==len(aa[cell])==2
            cpu,wall=map(st.median,zip(*logs))
            yield dict(cell=cell,source=source,band=band,size=size,mode=mode,op=op,kind='target' if target else 'control',
                       ns=cost/units,ratio=math.exp(cpu),wall=math.exp(wall),forward=math.exp(logs[0][0]),reverse=math.exp(logs[1][0]),
                       aa=math.exp(st.median(c for c,w in aa[cell])),direction=n.direction(logs,noise))
def score(data):
    groups=defaultdict(list)
    for r in data:
        for label in ('all',r['size'][:-2] if r['size'].endswith('64') else r['size'][:-3],r['band'],r['size'],r['op'],r['op']+'/'+r['band']):
            groups[r['mode'],r['kind'],label].append(r)
    print('mode role group N sources equal_CPU fixed_CPU fixed_wall first second AA min_omit max_omit lower higher')
    for k,rows in sorted(groups.items()):
        def avg(z,key='ratio'):
            return math.fsum(x['ns']*x[key] for x in z)/math.fsum(x['ns'] for x in z)
        src=set(x['source'] for x in rows)
        omit=[avg([x for x in rows if x['source']!=s]) for s in src] if len(src)>1 else [math.nan]
        vals=[st.geometric_mean(x['ratio'] for x in rows),*(avg(rows,key) for key in ['ratio','wall','forward','reverse','aa']),min(omit),max(omit)]
        print(*k,len(rows),len(src),*(f'{100*(v-1):+.2f}' for v in vals),*(sum(x['direction']==d for x in rows) for d in [-1,1]))
if __name__=='__main__':
    if not __debug__:raise SystemExit('assertions required')
    data=list(load(Path(sys.argv[1]),'--partial' in sys.argv))
    if '--cells' in sys.argv and data:
        o=csv.DictWriter(sys.stdout,list(data[0]),delimiter='\t',lineterminator='\n');o.writeheader();o.writerows(data)
    else:score(data)
