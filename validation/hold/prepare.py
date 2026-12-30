import csv,hashlib
from pathlib import Path
src=Path('../reserve/prepared/data/external')
dst=Path('data/external')
dst.mkdir(parents=True,exist_ok=True)
def sha(x):return hashlib.sha256(x).hexdigest()
index=[];calls=[]
for name,family,rows,count in csv.reader((src/'index.tsv').open(),delimiter='\t'):
    assert family=='mixed' and name.endswith('-mixed')
    fixture=name[:-6]
    for kind in ['mixed','normalize']:
        label=fixture+'-'+kind
        for ext in ('.docs','.rules'):
            (dst/(label+ext)).write_bytes((src/(name+ext)).read_bytes())
        index.append('\t'.join((label,kind,rows,count)))
    calls.append(fixture)
assert len(calls)==len(set(calls))==30
(dst/'index.tsv').write_text('\n'.join(index)+'\n')
Path('generated.sha256').write_text(''.join(sha(p.read_bytes())+'  '+p.name+'\n' for p in sorted(dst.iterdir())))
for worker,scope in [('literal25','mixed'),('ordinal25','mixed'),('ready25','normalize')]:
    base=Path(worker)
    (base/'plans').mkdir(parents=True,exist_ok=True)
    (base/'runs').mkdir(exist_ok=True)
    for cpu in range(5):
        names=sorted(calls,key=lambda x:sha(x.encode()))[cpu::5]
        for i,prefix in enumerate(['','batch_']):
            keys=['external/'+k+'-'+scope+'/'+prefix+(q.removesuffix('_into') if prefix else q) for k in names for q in ('find_all_into','match_ids_into','find','is_match')]
            (base/'plans'/f'{cpu}-{i:02}.txt').write_text(''.join(k+'\n' for k in sorted(keys,key=lambda x:sha(x.encode()))))
