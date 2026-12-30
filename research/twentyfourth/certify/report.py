"""All repeated pairs are reported as dispatch24 divided by the indicated peer."""
from pathlib import Path
import hashlib, math, statistics, csv, sys
import native_report as n
root=Path(__file__).resolve().parent
def check(path):
    for r in path.read_text().splitlines():
        digest,name=r.split('  ',1)
        assert hashlib.sha256((root/name).read_bytes()).hexdigest()==digest
check(root/'preregistered')
manifest={key:(units,proof,float(cost)) for key,units,proof,cost in csv.reader((root/'cases.tsv').open(),delimiter='\t')}
assert len(manifest)==192
print('mode contrast peer class n equal_cpu fixed_cpu fixed_wall lower higher')
for mode in ('single','batch'):
    keys={k for k in manifest if ('/batch_' in k)==(mode=='batch')}
    plan={}
    runs={}
    for row in (root/'config').read_text().splitlines():
        tag,left,right=row.split()
        path=root/'runs'/(mode+'-'+tag+'.tsv')
        check(path.with_suffix('.sha256'))
        raw=n.read(path,plan=plan)
        assert raw.keys()==keys
        for r in csv.DictReader(path.open(),delimiter='\t'):
            assert manifest[r['cell']][:2]==(r['units_per_pass'],r['proof'])
            assert int(r['cpu'])=={'single':3,'batch':4}[mode]
        if tag=='aa':noise=n.drift(raw)
        peer=left if right=='dispatch24' else right
        s=1 if right=='dispatch24' else -1
        runs[tag]={k:[(s*a,s*b) for a,b in pairs] for k,pairs in raw.items()}
        groups={}
        for k,x in runs[tag].items():
            assert len(x)==3
            cpu,wall=[statistics.median(a) for a in zip(*x)]
            lang,width,words=k.split('/')[1].split('-')
            shape=words[:4]
            api=k.split('/')[-1].removeprefix('batch_').removesuffix('_into')
            kind='complete' if api in ('find_all','match_ids') else 'early'
            classes=['all',lang,lang+'-'+shape,lang+'-'+words]
            if lang!='ru':classes+=['target-sources',shape,kind,lang+'-'+kind,lang+'-'+shape+'-'+kind]
            for name in classes:
                groups.setdefault(name,[]).append((manifest[k][2],cpu,wall,n.direction(x,noise)))
            if '--cells' in sys.argv:
                print('cell',mode,tag,peer,k,f'{math.expm1(cpu):+.3%}',f'{math.expm1(wall):+.3%}')
        for name,z in sorted(groups.items()):
            equal=math.expm1(statistics.fmean(r[1] for r in z))
            weighted=[math.fsum(r[0]*math.expm1(r[i]) for r in z)/math.fsum(r[0] for r in z) for i in (1,2)]
            print(mode,tag,peer,name,len(z),*(f'{v:+.2%}' for v in [equal,*weighted]),*(sum(r[3]==v for r in z) for v in [-1,1]))
